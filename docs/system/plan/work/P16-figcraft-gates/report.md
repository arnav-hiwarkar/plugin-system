# P16 · FigCraft FG062 converted under X66 and X67

## Round 9 (P16i, 13 December 2026, 22:57–23:01 UTC)

FG062 closes [RB195](../RB195-fg-review.md)'s two findings in case 12. The decoder is now checked at two points: the straight bytes that enter `premultiplied_rgba` and, separately, the associated bytes it returns. The three decoder cube files are fixed by an exact writer configuration and their SHA-256 hashes. Nothing else in the row changed. The proposed row hash is **`510bf6679ef7fd3d`**. FG1/FG-C1 and FG2/FG-C1 each require `RB215-fg-review.md` as the correctness review and `RB216-fg-review.md` as the recomputation review on this hash. Only FG062's acceptance field (52,833 → 54,179 characters) and its evidence note changed. Admission, the generator, the eight draws and every figure [RB196](../RB196-fg-review.md) reproduced are unchanged. [FG062](figcraft.tsv#L58), [gate manifest](gates-figcraft.tsv).

### RB195 findings and the decisions

| RB195 item | Round 9 decision | Hashed-line wording (case 12) |
|---|---|---|
| Finding 1: a decoder that delivers straight `[0,255,0,1]` for `[1,255,0,1]` gives 0 associated mismatches over 50,331,648 cube inputs, because both associate to `[0,1,0,1]`. It passes with p = 1. | **Straight credit kept and bound.** The straight bytes at the actual `premultiplied_rgba` call (FigCraft `3edf3755897f` `crates/render/src/images.rs:209-211`, function at `565-580`) are compared exactly with the runner's original straight tuple. The associated output is compared separately with the pinned formula. | "Every decoder sample, cube and seeded, is checked at two points with separate exact comparisons: the straight RGBA8 bytes the actual decoder passes into premultiplied_rgba (crates/render/src/images.rs:209-211,565-580 at 3edf3755897f) must equal the runner's original straight tuple, and the associated bytes premultiplied_rgba returns must equal (c x a + 127) / 255 of that original tuple with alpha unchanged." It names both mutants: the straight-stage one and the alpha 1 truncation (below). |
| Finding 2: "one contiguous IDAT run" allows several IDAT chunks, and the stored-block layout is not named. | **One IDAT chunk, one writer configuration and three exact hashes.** | "exactly IHDR, sRGB, one IDAT chunk and a final IEND ..., IHDR 4,096 x 4,096 ...". "Its IDAT data is one zlib stream with header bytes 78 01, then 1,025 stored DEFLATE blocks holding the 67,112,960 scanline bytes in order, each 65,535 bytes except the final 5,120-byte block, the last flagged final, then the big-endian Adler-32 of the scanline bytes." The sentence gives the file size (67,118,161 bytes) and the three SHA-256 hashes below, and says "the runner refuses to start a draw with any other cube file". The residual now reads "files with more than one IDAT chunk, and other zlib headers, block sizes or compressed blocks". |

**Cube files (measured, probe).** The probe writes the three files from the stated layout and configuration. Each is 67,118,161 bytes, with 67,118,091 bytes of IDAT data in one chunk, zlib header `78 01` and 1,025 stored blocks (1,024 × 65,535 + 5,120). The 67,112,960 scanline bytes are 4,096 rows × (1 filter byte + 16,384 bytes). Its own decoder checks every CRC, every block's NLEN, the Adler-32 and filter 0 on every row. It returns the original straight bytes exactly.

| Pair | SHA-256 |
|---|---|
| RG | `246a03ebb40d3cb80840a2e12b6deffe6ae240cd17726b33077778473a4ca3fb` |
| RB | `f1ec61744ee3c5184ffb51d7a403a62f5ae4c58c2eaf5557b89a120843005903` |
| GB | `aff23aa962d9bda2f896577bd846da47cf3b25ac16051e8f84622c0ad7f0d495` |

The three hashes match the files RB195 wrote on its own in `~/.cache/rb195-1213/` (`rg.png`, `rb.png`, `gb.png`, `sha256sum`). I compared hashes only and did not reuse RB195's code.

### Hard counterexample (exact straight bytes, truncated premultiply at alpha 1)

**Caught by the associated comparison (measured).** The decoder delivers exact straight bytes and returns (c × 1) / 255 truncated at alpha 1. That is 0 for every c below 255. The pinned (c + 127) / 255 gives 1 for c from 128 to 255. The two differ for c from 128 to 254 (127 codes). In each pair cube at a = 1 (rows 16 to 31), a sample differs when either drawn colour is in that range: 65,536 − 129² = 48,895 samples per pair. The probe counts 48,895 associated mismatches and 0 straight mismatches in each of RG, RB and GB. Witness: RG pixel 116,736 (row 28, column 2,048), straight `[200,0,0,1]`, delivered `[0,0,0,1]`, expected `[1,0,0,1]`. The same fault also fails the single-channel controls.

### Ablations (each new clause removed lets its mutant pass)

| Mutant | Both comparisons | Associated only (round 8) | Straight only |
|---|---|---|---|
| Straight stage: `[1,255,0,1]` → `[0,255,0,1]` | **fails**, 1 straight mismatch in RG (pixel 66,047, row 16, column 511), 0 in RB and GB | passes, 0 associated mismatches in all three cubes | fails |
| Truncated premultiply at a = 1 | **fails**, 48,895 associated mismatches per pair | fails | passes, 0 straight mismatches |

For the file clause the probe adds a mutant decoder that applies the straight-stage fault only when the first stored block holds 65,535 bytes.

| File | Size, IDAT chunks, blocks | Straight bytes | Meets the bound configuration | Block-keyed mutant |
|---|---|---|---|---|
| Bound RG file | 67,118,161 B, 1, 1,025 | original | yes | **fails** (1 mismatch) |
| RG with 32,767-byte stored blocks | 67,123,281 B, 1, 2,049 | original | no (SHA-256 `42be5c91…`) | passes (0) |
| RG split over two IDAT chunks | 67,118,173 B, 2, 1,025 | original | no (`40f62a7f…`, as RB195's `rg-split-2.png`) | fails (1) |

Under round 8's wording a runner could legally pick the 32,767-block file, and the block-keyed mutant then passed. Under round 9 the runner refuses to start without the bound file, so the mutant fails every draw. A mutant keyed on the other layouts passes the bound file. The row declares that uncredited by name.

### Rounds 1–8 faults and RB196's figures

- I copied round 8's probe source unchanged to `~/.cache/p16i-1213/r8copy/main.rs` (SHA-256 `6fb8a7deed60c9f0e63fcd24606709e0b3afc5cf956ebe2e1a6e98b84466c65b`, the same as P16h's `r8/src/main.rs` and P16g's `r7/src/main.rs`), compiled it and ran it. Its output differs from P16h's `round8.txt` only in line 94: `elapsed 52.9 s` against `elapsed 49.6 s` (measured, `diff`). Every earlier reference and mutant result holds. The case 12 wording kept for the encoder, screen, seeded tuples and three-colour residual is unchanged.
- Round 8's checks compared associated decoder output only. Adding the straight comparison can only add failures for a faulty decoder. The pinned decoder passes both (0 straight and 0 associated mismatches over all 50,331,648 cube samples, probe). No reference or kill figure moves.
- No plate count changed: decoder 50,528,515, encoder 16,974,595 and screen 16,974,595 inputs per draw. The straight comparison reuses the decoder inputs.
- The generator, admission and the eight admitted draws are round 6's, repeated below.

### Probe

`~/.cache/p16i-1213/src/main.rs` (SHA-256 `76516de6e89f94858f7adcb70e1109d6527da094df01240fb22f35e787971462`) is dependency-free Rust. It writes the cube files, decodes them with its own PNG and stored-DEFLATE reader, and runs the reference and the three mutants above. Its output `round9.txt` has 11 lines (SHA-256 `71000463e3e29b6a51387b698cc46926fc6599bf9a14bc4701d5a1414683651d`, run 8.1 s). A second run after a warning-only source fix gave byte-identical output.

```sh
cd ~/.cache/p16i-1213
TMPDIR="$PWD/tmp" rustc --edition 2024 -O -C codegen-units=3 src/main.rs -o target/p16i-r9
target/p16i-r9 cubes > round9.txt
sha256sum cubes/rg.png cubes/rb.png cubes/gb.png
TMPDIR="$PWD/tmp" rustc --edition 2024 -O -C codegen-units=3 r8copy/main.rs -o target/r8copy
target/r8copy | diff - ~/.cache/p16h-1213/round8.txt
```

The cube layout is case 12's: sample index i = a × 65,536 + x × 256 + y at pixel (i mod 4,096, i / 4,096) of the pair's image, with x and y in the pair's two channels and the third colour 0. The row was edited on a copy of the round 8 table with three exact replacements, each occurring once: the case 12 comparison and encoding sentences, the encoding residual, and the evidence note.

### Reference and draws

The pinned integer conversions agree with an independent f64 rounding at every input of every draw: decoder 50,528,515, encoder 16,974,595 and screen 16,974,595 inputs per draw, 0 mismatches (probe). The decoder reference is (c × a + 127) / 255. The encoder is (c × 255 + a / 2) / a capped at 255, 0 at a = 0. The screen pack is the identity on premultiplied sRGB codes.

The eight draws and their admission are those of Round 6, repeated here so this section replays alone. The seeded conversion tuples follow case 12 of the row: for each mode the stream starts at attempt seed xor 0x19D080EFB36BCC11 (encode), 0x39AD63784D6020E9 (decode) or 0x56F1BD078EC39A41 (screen). Each word is mix of the previous word. For cardinality n, words below 2⁶⁴ mod n are rejected and the rest taken mod n. Alpha is drawn over 0..255, then each colour over 0..255 (decode) or 0..a (encode, screen).

**Generator.** Attempt seeds are 1613 + index for index 0..7. For each attempt, `Rng` state x starts at mix(attempt seed xor 0x5BE0CD19137E2179), with mix the row's SplitMix64. `next()` sets x = x + 1 (wrapping) and returns mix(x × 0xD1B54A32D192ED03). `micro(lo, hi)` returns lo + (next() mod (round((hi − lo) × 10⁶) + 1)) / 10⁶. `below(n)` returns next() mod n. One try draws, in this order:

1. Baseline: seed = next(), main r micro(0.2, 0.95), main S micro(24, 80), gap micro(4, 30), I1 r micro(1.2, 1.9), no I1 S override, P micro(300, 560).
2. Walk then third seed, two next() calls.
3. Walk then third for main r (0.2, 1.9), main S (16, 100), gap (0, 40), I1 r (0.2, 1.9), I1 S override (16, 100) and P (240, 640), each pair drawn walk first.
4. Order: start from 0..6 in class-list order. For i = 6 down to 1, swap position i with below(i + 1).
5. Origins: for each class in list order, remote if below(2) = 1.

A rejected try draws again from the same stream. The start change from round 5 (which started x at the attempt seed itself) matters once tries are short. With x starting at the attempt seed, consecutive attempts read the same stream shifted by one word. Under the round 6 admission four attempts then admit at try 1, and draw 1620's baseline seed equals draw 1614's walk seed. With the mixed start the 24 drawn seeds of the eight draws are pairwise distinct (probe).

**Admission, in order** ("visible" means a change above 2e-3 units and at least 0.5 units over M, I1 and I2 on the canvas, and over I1 and I2 on the player):

1. Between 2 and 5 remote origins.
2. Baseline, walk and third pairwise distinct per class: seeds unequal, lengths at least 1 unit apart, randomness at least 0.05 apart.
3. Both I1 S override values at least 1 unit from each main S value.
4. An I1 radius factor below −0.05 at baseline.
5. All values are finite.
6. In all 128 states, every G is at least 24 units wide, the reseed is visible and every one-class transition is visible.
7. Every fixed witness from the baseline is visible.
8. Every covering-array step stays in range, keeps G at least 24 wide and is visible.
9. The three seed pairs are visible on the canvas.
10. The Undo and third steps are visible.
11. Every return step is visible.

Round 5's items 4, 5, 7 and 8 (binary16 and 0.01-grid distance, reduced-precision visibility, SVG truncation, split and tie, coordinate grid) are gone.

**Rejected tries.** 1613: origins, then randomness too close (try 3 admitted). 1614: no anchor past the centre, gap too close, covering step out of range, I1 S near main S, covering step out of range, I1 randomness too close, I1 S near main S, main S too close, I1 S near main S (try 10). 1615: main S too close (try 2). 1616: gap too close (try 2). 1617: main r too close, I1 r too close, main r too close (try 4). 1618, 1619 and 1620: try 1.

**Admitted draws.** The walk order lists class(origin), L = local, R = remote. Values are exact at 10⁻⁶. The Walk and Third columns of the I1 S row are I1 S override values.

| Draw (tries) | Class | Base | Walk | Third |
|---|---|---|---|---|
| 1613 (3) | main seed | 0xea8d10f3e891f7a5 | 0xff1171b2eacabaab | 0x1d76f6b69b170498 |
| | main r · main S · gap | 0.422110 · 39.496209 · 5.071709 | 0.590689 · 56.521214 · 27.903153 | 0.953210 · 17.951462 · 19.088460 |
| | I1 r · I1 S · P | 1.580247 · none · 550.183012 | 0.422077 · 46.248695 · 311.146441 | 1.836042 · 53.066474 · 434.457544 |
| | order | main.gap(L), main.sibling_width(R), main.seed(L), i1.randomness_override(R), frame_p.width(L), i1.sibling_size_override(L), main.randomness(R) | | |
| 1614 (10) | main seed | 0x40443263aae7398e | 0x263f035e811deffd | 0x2816be72d3a99b1d |
| | main r · main S · gap | 0.786616 · 65.226485 · 27.069425 | 0.451715 · 57.450725 · 6.042365 | 0.875760 · 82.909337 · 17.643413 |
| | I1 r · I1 S · P | 1.851579 · none · 354.097378 | 0.395817 · 18.014527 · 478.556400 | 0.678378 · 91.504402 · 569.203091 |
| | order | main.sibling_width(R), frame_p.width(R), main.seed(R), i1.sibling_size_override(R), i1.randomness_override(L), main.randomness(L), main.gap(L) | | |
| 1615 (2) | main seed | 0xc235416c168e45ea | 0x866c81c7f3674217 | 0x5a1b031a6520bf45 |
| | main r · main S · gap | 0.910667 · 71.125348 · 15.890558 | 1.453942 · 62.562541 · 31.636751 | 1.671334 · 92.112544 · 37.841058 |
| | I1 r · I1 S · P | 1.441177 · none · 317.018843 | 0.750277 · 94.399667 · 568.309799 | 0.994574 · 69.633795 · 516.534985 |
| | order | i1.sibling_size_override(R), main.gap(L), main.seed(L), frame_p.width(L), main.sibling_width(R), main.randomness(R), i1.randomness_override(L) | | |
| 1616 (2) | main seed | 0x84fe7a320edd8f63 | 0xeea9af462a212b7f | 0x17beaebf7d6f5c45 |
| | main r · main S · gap | 0.797481 · 46.790539 · 9.287467 | 1.595015 · 98.672193 · 13.241756 | 1.074474 · 44.186111 · 35.996434 |
| | I1 r · I1 S · P | 1.254973 · none · 369.085904 | 1.597969 · 24.644215 · 337.463033 | 0.367542 · 51.801391 · 328.386582 |
| | order | main.gap(R), frame_p.width(L), i1.randomness_override(L), main.seed(L), main.sibling_width(L), main.randomness(L), i1.sibling_size_override(R) | | |
| 1617 (4) | main seed | 0xd33a3ba98e4d8d80 | 0x03485ee58c97b250 | 0x8847cb737cc11571 |
| | main r · main S · gap | 0.227192 · 72.896784 · 7.477445 | 1.401781 · 91.221518 · 15.922079 | 0.517482 · 84.619098 · 3.738791 |
| | I1 r · I1 S · P | 1.267068 · none · 366.903107 | 0.921645 · 93.887492 · 342.830249 | 0.348192 · 51.159160 · 482.589427 |
| | order | main.seed(R), main.randomness(L), i1.randomness_override(L), main.sibling_width(L), main.gap(L), i1.sibling_size_override(R), frame_p.width(R) | | |
| 1618 (1) | main seed | 0x98d979640e746963 | 0xe1f191895b9705d2 | 0xb5f0cc4cc7d28c36 |
| | main r · main S · gap | 0.922453 · 31.862284 · 29.532176 | 1.156456 · 16.956734 · 18.641794 | 1.579054 · 58.470554 · 22.911262 |
| | I1 r · I1 S · P | 1.405500 · none · 439.414247 | 0.420638 · 26.234787 · 338.325902 | 1.526187 · 71.071908 · 413.994422 |
| | order | i1.sibling_size_override(R), main.gap(R), i1.randomness_override(L), frame_p.width(L), main.sibling_width(R), main.seed(L), main.randomness(L) | | |
| 1619 (1) | main seed | 0xca7c013c29265d3a | 0x9c1bd476ada7f781 | 0x2389632ab4b5ab5c |
| | main r · main S · gap | 0.605286 · 70.577252 · 21.899551 | 0.687347 · 27.052082 · 4.274019 | 0.285242 · 46.053722 · 38.995689 |
| | I1 r · I1 S · P | 1.849617 · none · 429.487050 | 0.558014 · 69.192396 · 553.353962 | 1.533031 · 43.116710 · 301.933664 |
| | order | main.randomness(R), i1.sibling_size_override(R), main.seed(L), i1.randomness_override(R), main.sibling_width(L), main.gap(R), frame_p.width(L) | | |
| 1620 (1) | main seed | 0x46de8c73f6b6648d | 0x026f60d94fef10f2 | 0xa0bf5faf945cf192 |
| | main r · main S · gap | 0.695440 · 39.499799 · 10.905431 | 1.409592 · 67.099727 · 29.775503 | 1.675246 · 63.943853 · 20.317659 |
| | I1 r · I1 S · P | 1.470177 · none · 329.794240 | 1.145196 · 88.012574 · 559.150035 | 0.572661 · 55.599728 · 323.249130 |
| | order | main.randomness(L), main.gap(R), main.sibling_width(R), main.seed(L), frame_p.width(R), i1.randomness_override(R), i1.sibling_size_override(L) | | |


**Changed figures (old → new).** Row hash `401f920d26682523` → `510bf6679ef7fd3d`. Acceptance length 52,833 → 54,179 characters. Manifest reviews RB195/RB196 → RB215/RB216. Evidence note gains "round 9 by P16i". New measured figures: three cube SHA-256 hashes, 67,118,161 bytes per file, 1 straight-stage mismatch in RG, 48,895 truncation mismatches per pair. No earlier figure changed.

### Join and gate validation

- The study table has 100 rows plus a header and 12 columns in every row. FG062 is the only row that differs from the round 8 copy. The acceptance field keeps 22 semicolons, and the new wording adds none.
- On a copy of `docs/system/plan/joins` and `gates` under `~/.cache/p16i-1213/validation`, with the row and manifest installed, `xtask joins docs` passed. Its report differs from the installed report only in FigCraft seam totals: FG-02 61→62, FG-03 65→66, FG-04 68→69, FG-08 18→19 and FG-29 21→22, as in rounds 3 to 8.
- `xtask seams <copy>/joins ..` reported 780 verified.
- `--gates figcraft` rejected the copy with no reviews present (RB215 and RB216 missing). It accepted one row per gate with two stand-ins holding only `Verdict FG062: accept 510bf6679ef7fd3d`. It rejected stand-ins carrying round 8's hash `401f920d26682523`. The stand-ins were deleted.
- `xtask joins docs --hash figcraft FG062` gives `510bf6679ef7fd3d` on the study folder and on the copy.
- The installed `joins` and `gates` folders had no uncommitted edits when copied.

### Verification limits

The cube files, their decode by my own reader and the mutants are measured. No FigCraft session, `png` 0.18.1 decoder, encoder, screen pack, guest or runner ran. Whether the pinned decoder accepts the bound files is paper: RB195's source reading of the `png` decoder path and the size limits (64 MiB plane against 512 MiB, 4,096 against 16,384 pixels). How a runner reads the straight bytes at `images.rs:211` is not specified beyond the call site (owner seam, unverified). The `images.rs:239` call (`StraightImage::paint`) is a second `premultiplied_rgba` consumer. The cube path through `decode_within` does not use it, and the row does not credit it. That the alpha 1 truncation also fails the single-channel controls is paper. Owner question 13 is still open. The row stays `paper+converted`, and RB215 and RB216 are owed.

---

## Round 8 (P16h, 13 December 2026, 22:43–22:46 UTC)

FG062 closes [RB175](../RB175-fg-review.md)'s findings by wording alone. Case 12 now states the decoder cube file's PNG encoding, says one image per pair, limits its kill claim to faults that depend only on a pixel's own value, and declares two residuals uncredited on the hashed line: conversion faults that depend on pixel position, row or image length or neighbouring pixels, and decoder faults keyed on any other file encoding. Nothing else in the row changed. The proposed row hash is **`401f920d26682523`**. FG1/FG-C1 and FG2/FG-C1 each require `RB195-fg-review.md` as the correctness review and `RB196-fg-review.md` as the recomputation review on this hash. Only FG062's acceptance field (51,732 → 52,833 characters) and its evidence note changed. Every figure [RB176](../RB176-fg-review.md) reproduced is unchanged, and the probe output is byte-identical to round 7 apart from its elapsed-time line. [FG062](figcraft.tsv#L58), [gate manifest](gates-figcraft.tsv).

### RB175 findings and the decisions

| RB175 item | Round 8 decision | Hashed-line wording (case 12) |
|---|---|---|
| F1: each cube value sits at one fixed pixel of a 4,096-wide row, so a decoder wrong only in the row remainder loop or in SIMD lanes 0 to 2 passes with probability at least 0.969, while case 12 said such a departure "fails every draw" | **Declared uncredited; claim corrected.** Enumerating positions would cost about 64 times the decoder cube (RB175's estimate, not measured here), so the row declares the axis instead (amended X70). | "Each sample is delivered once, at one fixed pixel of one image." The claim now reads "a conversion whose output depends only on the pixel's own value and departs from the pinned function at any input with at least one colour 0 fails every draw at that input's cube pixel". New sentence: "Conversion faults that depend on a pixel's position (its column, row, image, SIMD lane or row remainder), on its row's or image's length or on its neighbouring pixels rather than on its own value are uncredited, for example a decoder wrong only in an image's first row or only in the last width mod 8 pixels of a row." |
| F2: the decoder cube PNG encoding is not fixed, and the pin treats an `sRGB` chunk, no colour chunk and `gAMA` 1/2.2 alike as sRGB | **One form stated; the others declared uncredited.** The stated form is case 5's export form plus a scanline filter rule. Running all three forms was not chosen: it would triple the decoder plates to 150,994,944 cube samples per draw with no change to what a value-only fault can show. | "Each decoder cube image is one PNG file with a valid signature, lengths and CRCs and exactly IHDR, sRGB, one contiguous IDAT run and a final IEND in that order, IHDR depth 8, colour type 6 and compression, filter and interlace 0, sRGB intent 0, and scanline filter type 0 (None) on every row." Then: "Decoder faults keyed on a file encoding other than the one above are uncredited: a file without the sRGB chunk, a gAMA 1/2.2 file (both sRGB to the pin), other scanline filter types, other IDAT splits and other zlib block layouts." |
| N1: say "one image per pair" | **Done.** | "packed row-major into one image per pair and conversion, 4,096 pixels wide, with each image's last row padded by [0,0,0,0] (4,096 x 4,096 for a decoder pair and 1,374 rows for an encoder or screen pair)" |
| Three-colour residual could be narrower (optional) | **Not changed.** Narrowing it adds a sampled-share claim (RB175's 1.46e-3 threshold) that this round did not measure. The residual stays honest and wider than needed. | unchanged |
| N2, N3 | **Not changed.** N2 is about image filters the fixture does not use; N3's entry point wording is a clarity note with no reject ground. | unchanged |

The encoder and screen cubes are pixmaps passed to `encode_export_with` and the screen pack, not files, so the encoding statement covers only the decoder cubes.

### Hard counterexample (a decoder wrong only on an image's first row)

**Uncredited, declared by name.** Row position is in the new position residual ("its column, row, image ..."), and the sentence gives "a decoder wrong only in an image's first row" as its example. The row makes one claim about scanline filter types and no other: every cube row uses type 0 (None), and other filter types are uncredited. A row-0 edge case in Up, Average or Paeth reconstruction (the missing prior row) never runs on a type 0 file, and it is a file-encoding fault, declared uncredited by the encoding sentence.

What the cubes still show at row 0 (paper, from the stated layout): row 0 of each decoder pair image holds a = 0, x = 0 to 15 and every y, with the pair's third colour 0. The pinned output there is (0, 0, 0, 0). A decoder that writes any other value at every row-0 pixel fails at that pixel, but the row claims no credit for that, and a row-0 fault keyed on a value that sits in another row passes.

The case 5 sentence "compression, filter and interlace 0" names the IHDR filter method field, not scanline filter types. It is unchanged.

### What did not change

- The probe is round 7's source, copied unchanged: `~/.cache/p16h-1213/r8/src/main.rs` has SHA-256 `6fb8a7deed60c9f0e63fcd24606709e0b3afc5cf956ebe2e1a6e98b84466c65b`, the same as P16g's `r7/src/main.rs`. Its output `round8.txt` (94 lines, SHA-256 `e69f3acd…`) differs from P16g's `artifacts/round7.txt` (`bfc09a3b…`) only in line 94, `elapsed 49.6 s` against `elapsed 48.1 s` (measured, `diff`). So the reference and every mutant give the same results as round 7: F1, the 8,128 pair mutants, the alpha 1 equal-channel faults, the mirror encoder and screen faults and the three-colour fault, with and without the cubes.
- No encoding forms were added, so no plate count moved: decoder 50,528,515, encoder 16,974,595 and screen 16,974,595 inputs per draw.
- The draw generator, admission, the eight admitted draws, the seeded conversion tuples and every figure RB176 checked are unchanged. They are repeated below so this section replays alone.

### Reference and draws

The pinned integer conversions agree with an independent f64 rounding at every input of every draw: decoder 50,528,515, encoder 16,974,595 and screen 16,974,595 inputs per draw, 0 mismatches (probe). The decoder reference is (c × a + 127) / 255. The encoder is (c × 255 + a / 2) / a capped at 255, 0 at a = 0. The screen pack is the identity on premultiplied sRGB codes.

The eight draws and their admission are those of Round 6, repeated here so this section replays alone. The seeded conversion tuples follow case 12 of the row: for each mode the stream starts at attempt seed xor 0x19D080EFB36BCC11 (encode), 0x39AD63784D6020E9 (decode) or 0x56F1BD078EC39A41 (screen). Each word is mix of the previous word. For cardinality n, words below 2⁶⁴ mod n are rejected and the rest taken mod n. Alpha is drawn over 0..255, then each colour over 0..255 (decode) or 0..a (encode, screen).

**Generator.** Attempt seeds are 1613 + index for index 0..7. For each attempt, `Rng` state x starts at mix(attempt seed xor 0x5BE0CD19137E2179), with mix the row's SplitMix64. `next()` sets x = x + 1 (wrapping) and returns mix(x × 0xD1B54A32D192ED03). `micro(lo, hi)` returns lo + (next() mod (round((hi − lo) × 10⁶) + 1)) / 10⁶. `below(n)` returns next() mod n. One try draws, in this order:

1. Baseline: seed = next(), main r micro(0.2, 0.95), main S micro(24, 80), gap micro(4, 30), I1 r micro(1.2, 1.9), no I1 S override, P micro(300, 560).
2. Walk then third seed, two next() calls.
3. Walk then third for main r (0.2, 1.9), main S (16, 100), gap (0, 40), I1 r (0.2, 1.9), I1 S override (16, 100) and P (240, 640), each pair drawn walk first.
4. Order: start from 0..6 in class-list order. For i = 6 down to 1, swap position i with below(i + 1).
5. Origins: for each class in list order, remote if below(2) = 1.

A rejected try draws again from the same stream. The start change from round 5 (which started x at the attempt seed itself) matters once tries are short. With x starting at the attempt seed, consecutive attempts read the same stream shifted by one word. Under the round 6 admission four attempts then admit at try 1, and draw 1620's baseline seed equals draw 1614's walk seed. With the mixed start the 24 drawn seeds of the eight draws are pairwise distinct (probe).

**Admission, in order** ("visible" means a change above 2e-3 units and at least 0.5 units over M, I1 and I2 on the canvas, and over I1 and I2 on the player):

1. Between 2 and 5 remote origins.
2. Baseline, walk and third pairwise distinct per class: seeds unequal, lengths at least 1 unit apart, randomness at least 0.05 apart.
3. Both I1 S override values at least 1 unit from each main S value.
4. An I1 radius factor below −0.05 at baseline.
5. All values are finite.
6. In all 128 states, every G is at least 24 units wide, the reseed is visible and every one-class transition is visible.
7. Every fixed witness from the baseline is visible.
8. Every covering-array step stays in range, keeps G at least 24 wide and is visible.
9. The three seed pairs are visible on the canvas.
10. The Undo and third steps are visible.
11. Every return step is visible.

Round 5's items 4, 5, 7 and 8 (binary16 and 0.01-grid distance, reduced-precision visibility, SVG truncation, split and tie, coordinate grid) are gone.

**Rejected tries.** 1613: origins, then randomness too close (try 3 admitted). 1614: no anchor past the centre, gap too close, covering step out of range, I1 S near main S, covering step out of range, I1 randomness too close, I1 S near main S, main S too close, I1 S near main S (try 10). 1615: main S too close (try 2). 1616: gap too close (try 2). 1617: main r too close, I1 r too close, main r too close (try 4). 1618, 1619 and 1620: try 1.

**Admitted draws.** The walk order lists class(origin), L = local, R = remote. Values are exact at 10⁻⁶. The Walk and Third columns of the I1 S row are I1 S override values.

| Draw (tries) | Class | Base | Walk | Third |
|---|---|---|---|---|
| 1613 (3) | main seed | 0xea8d10f3e891f7a5 | 0xff1171b2eacabaab | 0x1d76f6b69b170498 |
| | main r · main S · gap | 0.422110 · 39.496209 · 5.071709 | 0.590689 · 56.521214 · 27.903153 | 0.953210 · 17.951462 · 19.088460 |
| | I1 r · I1 S · P | 1.580247 · none · 550.183012 | 0.422077 · 46.248695 · 311.146441 | 1.836042 · 53.066474 · 434.457544 |
| | order | main.gap(L), main.sibling_width(R), main.seed(L), i1.randomness_override(R), frame_p.width(L), i1.sibling_size_override(L), main.randomness(R) | | |
| 1614 (10) | main seed | 0x40443263aae7398e | 0x263f035e811deffd | 0x2816be72d3a99b1d |
| | main r · main S · gap | 0.786616 · 65.226485 · 27.069425 | 0.451715 · 57.450725 · 6.042365 | 0.875760 · 82.909337 · 17.643413 |
| | I1 r · I1 S · P | 1.851579 · none · 354.097378 | 0.395817 · 18.014527 · 478.556400 | 0.678378 · 91.504402 · 569.203091 |
| | order | main.sibling_width(R), frame_p.width(R), main.seed(R), i1.sibling_size_override(R), i1.randomness_override(L), main.randomness(L), main.gap(L) | | |
| 1615 (2) | main seed | 0xc235416c168e45ea | 0x866c81c7f3674217 | 0x5a1b031a6520bf45 |
| | main r · main S · gap | 0.910667 · 71.125348 · 15.890558 | 1.453942 · 62.562541 · 31.636751 | 1.671334 · 92.112544 · 37.841058 |
| | I1 r · I1 S · P | 1.441177 · none · 317.018843 | 0.750277 · 94.399667 · 568.309799 | 0.994574 · 69.633795 · 516.534985 |
| | order | i1.sibling_size_override(R), main.gap(L), main.seed(L), frame_p.width(L), main.sibling_width(R), main.randomness(R), i1.randomness_override(L) | | |
| 1616 (2) | main seed | 0x84fe7a320edd8f63 | 0xeea9af462a212b7f | 0x17beaebf7d6f5c45 |
| | main r · main S · gap | 0.797481 · 46.790539 · 9.287467 | 1.595015 · 98.672193 · 13.241756 | 1.074474 · 44.186111 · 35.996434 |
| | I1 r · I1 S · P | 1.254973 · none · 369.085904 | 1.597969 · 24.644215 · 337.463033 | 0.367542 · 51.801391 · 328.386582 |
| | order | main.gap(R), frame_p.width(L), i1.randomness_override(L), main.seed(L), main.sibling_width(L), main.randomness(L), i1.sibling_size_override(R) | | |
| 1617 (4) | main seed | 0xd33a3ba98e4d8d80 | 0x03485ee58c97b250 | 0x8847cb737cc11571 |
| | main r · main S · gap | 0.227192 · 72.896784 · 7.477445 | 1.401781 · 91.221518 · 15.922079 | 0.517482 · 84.619098 · 3.738791 |
| | I1 r · I1 S · P | 1.267068 · none · 366.903107 | 0.921645 · 93.887492 · 342.830249 | 0.348192 · 51.159160 · 482.589427 |
| | order | main.seed(R), main.randomness(L), i1.randomness_override(L), main.sibling_width(L), main.gap(L), i1.sibling_size_override(R), frame_p.width(R) | | |
| 1618 (1) | main seed | 0x98d979640e746963 | 0xe1f191895b9705d2 | 0xb5f0cc4cc7d28c36 |
| | main r · main S · gap | 0.922453 · 31.862284 · 29.532176 | 1.156456 · 16.956734 · 18.641794 | 1.579054 · 58.470554 · 22.911262 |
| | I1 r · I1 S · P | 1.405500 · none · 439.414247 | 0.420638 · 26.234787 · 338.325902 | 1.526187 · 71.071908 · 413.994422 |
| | order | i1.sibling_size_override(R), main.gap(R), i1.randomness_override(L), frame_p.width(L), main.sibling_width(R), main.seed(L), main.randomness(L) | | |
| 1619 (1) | main seed | 0xca7c013c29265d3a | 0x9c1bd476ada7f781 | 0x2389632ab4b5ab5c |
| | main r · main S · gap | 0.605286 · 70.577252 · 21.899551 | 0.687347 · 27.052082 · 4.274019 | 0.285242 · 46.053722 · 38.995689 |
| | I1 r · I1 S · P | 1.849617 · none · 429.487050 | 0.558014 · 69.192396 · 553.353962 | 1.533031 · 43.116710 · 301.933664 |
| | order | main.randomness(R), i1.sibling_size_override(R), main.seed(L), i1.randomness_override(R), main.sibling_width(L), main.gap(R), frame_p.width(L) | | |
| 1620 (1) | main seed | 0x46de8c73f6b6648d | 0x026f60d94fef10f2 | 0xa0bf5faf945cf192 |
| | main r · main S · gap | 0.695440 · 39.499799 · 10.905431 | 1.409592 · 67.099727 · 29.775503 | 1.675246 · 63.943853 · 20.317659 |
| | I1 r · I1 S · P | 1.470177 · none · 329.794240 | 1.145196 · 88.012574 · 559.150035 | 0.572661 · 55.599728 · 323.249130 |
| | order | main.randomness(L), main.gap(R), main.sibling_width(R), main.seed(L), frame_p.width(R), i1.randomness_override(R), i1.sibling_size_override(L) | | |


**Changed figures (old → new).** Row hash `69579fc92ac67c67` → `401f920d26682523`. Acceptance length 51,732 → 52,833 characters. Manifest reviews RB175/RB176 → RB195/RB196. Evidence note gains "round 8 by P16h". No measured figure changed.

### Join and gate validation

- The study table has 100 rows plus a header, 12 columns in every row. FG062 is the only row that differs from the round 7 copy. The acceptance field keeps 22 semicolons, as in round 7. A first draft with a semicolon inside a parenthesis split case 12 and `xtask joins docs` rejected it ("converted acceptance needs case: <input> => <expected output>"); the installed wording uses "and" instead.
- On a copy of `docs/system/plan/joins` and `gates` under `~/.cache/p16h-1213/validation` with the row and manifest installed, `xtask joins docs` passed. Its report differs from the installed report only in FigCraft seam totals: FG-02 61→62, FG-03 65→66, FG-04 68→69, FG-08 18→19 and FG-29 21→22, as in rounds 3 to 7.
- `xtask seams <copy>/joins ..` reported 780 verified.
- `--gates figcraft` rejected the copy with no reviews present (RB195 and RB196 missing). It accepted one row per gate with two stand-ins holding only `Verdict FG062: accept 401f920d26682523`. It rejected stand-ins carrying round 7's hash. The stand-ins were deleted.
- `xtask joins docs --hash figcraft FG062` gives `401f920d26682523` on the study folder and on the copy.
- The installed `joins` and `gates` folders had no uncommitted edits when copied.

**Reproduce** from `/home/ash/.cache/p16h-1213`:

```sh
cp figcraft.round7.tsv figcraft.tsv && python3 -I scripts/edit_row.py figcraft.tsv
TMPDIR="$PWD/tmp" rustc --edition 2024 -O -C codegen-units=3 r8/src/main.rs -o target/p16h-r8
target/p16h-r8 > round8.txt
diff round8.txt ~/.cache/p16g-1213/artifacts/round7.txt
```

The row edit is `scripts/edit_row.py` (SHA-256 `a5eb7289a2eaebe5b405390a0403acddc5183ce2716aae4c934c633877c4b2d7`): two exact replacements in the acceptance field and one in the evidence note, each asserted to occur once. `figcraft.round7.tsv` is the round 7 study table as committed.

### Verification limits

Paper only. No FigCraft session, PNG file, decoder, encoder, screen pack, guest or runner ran. The cube PNG files were not written, so file sizes, the stated encoding's decode path at the pin and runner time are unmeasured. I did not rerun RB175's lane and tail probes; the position residual declares them uncredited rather than killing them. The row-0 layout statement is arithmetic from the stated order, not a probe. Owner question 13 is still open. The row stays `paper+converted`, and RB195 and RB196 are owed.

---

## Round 7 (P16g, 13 December 2026, 22:21–22:27 UTC)

FG062 closes [RB152](../RB152-fg-review.md)'s F1, the red-by-green PNG decoder escape, by enumerating each conversion's two-colour axis completely under amended X70(3). Case 12 gains fixed **pair cubes**: for each colour pair (R,G), (R,B) and (G,B), every value of both colours at every alpha 0 to 255, with the third colour 0. They go into the actual PNG decoder, the actual PNG encoder and the sRGB screen pack. The proposed row hash is **`69579fc92ac67c67`**. FG1/FG-C1 and FG2/FG-C1 each require `RB175-fg-review.md` as the correctness review and `RB176-fg-review.md` as the recomputation review on this hash. Only FG062's acceptance field and its evidence note changed (acceptance 50,414 → 51,732 characters). The draw generator, admission, the eight admitted draws, the seeded conversion tuples and every figure [RB153](../RB153-fg-review.md) reproduced are unchanged. [FG062](figcraft.tsv#L58), [gate manifest](gates-figcraft.tsv).

### RB152 finding and the decision

| RB152 item | Round 7 decision | Measured (probe) |
|---|---|---|
| F1: a decoder that sets associated green to 0 when straight red is 1 and straight green is 255 passes all eight draws | **Closed by enumeration.** The (R,G) decoder cube holds (1,255,0,a) for every a. | Fails 8/8, first at input [1,255,0,1]: reference [0,1,0,1], fault [0,0,0,1]. Cubes ablated (round 6 plates): passes 8/8. |
| The 8,128-mutant family (R ≥ 1, G − R ≥ 128, green zeroed); some member passes with probability at least 0.496 | **Closed.** Every member's trigger is in the (R,G) cube at an alpha where the reference green is nonzero. | Round 7: 8,128 of 8,128 fail on each draw. Round 6 plates: 24, 37, 21, 26, 33, 38, 29 and 25 fail per draw (1613 to 1620), and 7,899 pass all eight. That leaves 229 killed in some draw, RB152's 229. |
| Pairs (R,B), (G,B) and each colour with alpha | **Enumerated.** (R,B) and (G,B) have their own cubes. Each colour with alpha was already complete (65,536 straight or 32,896 legal pairs per channel, others 0) and is also a slice of each cube. | Coverage of (pair, a, x, y) with the third colour 0: decoder 50,331,648 of 50,331,648, encoder and screen 16,875,648 of 16,875,648 each, on every draw. Round 6 plates: 392,449 to 392,453 (decoder) and 196,616 to 196,626 (encoder, screen). |
| Encoder and screen pack (not raised by RB152; the same hole) | **Enumerated** over legal premultiplied inputs, c ≤ a. | Mirror fault (premultiplied R 1, G 255 → green 0): fails 8/8 in round 7, passes 8/8 with the cubes ablated, for both the encoder and the screen pack. Mirror family of 8,128: round 6 plates leave 8,072 (encoder) and 8,067 (screen) passing all eight draws; round 7 leaves 0. |
| Three-colour faults | **Declared uncredited on the hashed line.** Every cube input has one colour at 0. | A decoder wrong only at straight (1,255,7,a) passes 8/8 with and without the cubes. |

**Plate sizes.** Per draw run, fixed (not drawn):

| Conversion | Inputs per pair | Cubes (3 pairs) | Round 6 plates | Round 7 total |
|---|---:|---:|---:|---:|
| PNG decoder, straight (x,y,a), 0 ≤ x,y,a ≤ 255 | 16,777,216 | 50,331,648 | 196,867 | 50,528,515 |
| PNG encoder, premultiplied, 0 ≤ x,y ≤ a | 5,625,216 | 16,875,648 | 98,947 | 16,974,595 |
| sRGB screen pack, premultiplied, 0 ≤ x,y ≤ a | 5,625,216 | 16,875,648 | 98,947 | 16,974,595 |

Round 6 plates are the single-channel enumeration (196,608 decoder; 98,688 encoder or screen), the three controls and 256 seeded tuples. 5,625,216 = Σ (a + 1)² for a = 0..255. Order: pair (R,G), (R,B), (G,B), then a, then x, then y, packed row-major into images 4,096 pixels wide with the last row padded by [0,0,0,0]. Each decoder pair is one 4,096 × 4,096 image; each encoder or screen pair is 1,374 rows. The probe runs all three conversions on all eight draws in 48 s on this machine.

**Factorisation rejected.** The reference conversion is per channel, but a fault need not be, so no proof that factors the reference closes a two-channel fault. The cubes enumerate instead.

### Hard counterexample (red equals green at alpha 1)

**Credited and killed.** The cubes include every alpha, so alpha 1 is in the credited class. At alpha 1 the pinned decoder gives (c × 1 + 127) / 255, so 0 for c ≤ 127 and 1 for c ≥ 128. Two forms were probed:

| Fault | Round 7 | Cubes ablated |
|---|---|---|
| Decoder truncates red and green to 0 when R = G at alpha 1 | fails 8/8, first at [128,128,0,1]: reference [1,1,0,1], fault [0,0,0,1] | passes 8/8 |
| Decoder rounds red and green up when R = G at alpha 1 | fails 8/8, first at [1,1,0,1]: reference [0,0,0,1], fault [1,1,0,1] | passes 8/8 |
| Decoder zeroes blue when R = B or G = B (≥ 128) at alpha 1 | fails 8/8, first at [128,0,128,1] | passes 8/8 |
| Decoder zeroes red at (R 200, G 201, alpha 1) only | fails 8/8 | passes 8/8 |

Round 6 plates miss these because the single-channel slices have R = G only at 0, the three grey controls sit at alpha 128, 2 and 6, and none of the 2,048 seeded decoder tuples has R = G at alpha 1 or (R,G) = (1,255) (probe, per draw).

### Earlier faults

The round 2 to 6 probes were rebuilt unchanged from P16f's sources (SHA-256 identical, listed below) and rerun with `FG062_ADMISSION=round6`. Every output (`r6-all`, `fixtures`, `all`, `r4-fixtures`, `r4-all`, `r4-seeds`, `r5-fixtures`, `r5-all` and round 2 `all`) matches P16f's artifacts with 0 differing lines. So every earlier fault still fails 8/8 and the reference still passes. The round 3 conversion faults also fail on the cubes alone: skip reassociation at [0,1,0,0], premultiplied-as-straight at [0,1,0,1], ties to even at [0,1,0,6] and screen round trip at [0,1,0,1].

### X71 section

**(a) History.** Unchanged.

**(b) Axis pairs.** Round 6's table stands, plus one row.

| Pair | Round 6 | Round 7 | Argument |
|---|---|---|---|
| colour channel × colour channel × alpha at the PNG decoder, PNG encoder and screen pack | U for two nonzero colours (single-channel enumeration plus 256 seeded tuples) | **E** with the third colour 0 | Pair cubes, every legal (x, y, a). Three nonzero colours stay U. |

### Reference and draws

The pinned integer conversions agree with an independent f64 rounding at every input of every draw: decoder 50,528,515, encoder 16,974,595 and screen 16,974,595 inputs per draw, 0 mismatches (probe). The decoder reference is (c × a + 127) / 255. The encoder is (c × 255 + a / 2) / a capped at 255, 0 at a = 0. The screen pack is the identity on premultiplied sRGB codes.

The eight draws and their admission are those of Round 6, repeated here so this section replays alone. The seeded conversion tuples follow case 12 of the row: for each mode the stream starts at attempt seed xor 0x19D080EFB36BCC11 (encode), 0x39AD63784D6020E9 (decode) or 0x56F1BD078EC39A41 (screen). Each word is mix of the previous word. For cardinality n, words below 2⁶⁴ mod n are rejected and the rest taken mod n. Alpha is drawn over 0..255, then each colour over 0..255 (decode) or 0..a (encode, screen).

**Generator.** Attempt seeds are 1613 + index for index 0..7. For each attempt, `Rng` state x starts at mix(attempt seed xor 0x5BE0CD19137E2179), with mix the row's SplitMix64. `next()` sets x = x + 1 (wrapping) and returns mix(x × 0xD1B54A32D192ED03). `micro(lo, hi)` returns lo + (next() mod (round((hi − lo) × 10⁶) + 1)) / 10⁶. `below(n)` returns next() mod n. One try draws, in this order:

1. Baseline: seed = next(), main r micro(0.2, 0.95), main S micro(24, 80), gap micro(4, 30), I1 r micro(1.2, 1.9), no I1 S override, P micro(300, 560).
2. Walk then third seed, two next() calls.
3. Walk then third for main r (0.2, 1.9), main S (16, 100), gap (0, 40), I1 r (0.2, 1.9), I1 S override (16, 100) and P (240, 640), each pair drawn walk first.
4. Order: start from 0..6 in class-list order. For i = 6 down to 1, swap position i with below(i + 1).
5. Origins: for each class in list order, remote if below(2) = 1.

A rejected try draws again from the same stream. The start change from round 5 (which started x at the attempt seed itself) matters once tries are short. With x starting at the attempt seed, consecutive attempts read the same stream shifted by one word. Under the round 6 admission four attempts then admit at try 1, and draw 1620's baseline seed equals draw 1614's walk seed. With the mixed start the 24 drawn seeds of the eight draws are pairwise distinct (probe).

**Admission, in order** ("visible" means a change above 2e-3 units and at least 0.5 units over M, I1 and I2 on the canvas, and over I1 and I2 on the player):

1. Between 2 and 5 remote origins.
2. Baseline, walk and third pairwise distinct per class: seeds unequal, lengths at least 1 unit apart, randomness at least 0.05 apart.
3. Both I1 S override values at least 1 unit from each main S value.
4. An I1 radius factor below −0.05 at baseline.
5. All values are finite.
6. In all 128 states, every G is at least 24 units wide, the reseed is visible and every one-class transition is visible.
7. Every fixed witness from the baseline is visible.
8. Every covering-array step stays in range, keeps G at least 24 wide and is visible.
9. The three seed pairs are visible on the canvas.
10. The Undo and third steps are visible.
11. Every return step is visible.

Round 5's items 4, 5, 7 and 8 (binary16 and 0.01-grid distance, reduced-precision visibility, SVG truncation, split and tie, coordinate grid) are gone.

**Rejected tries.** 1613: origins, then randomness too close (try 3 admitted). 1614: no anchor past the centre, gap too close, covering step out of range, I1 S near main S, covering step out of range, I1 randomness too close, I1 S near main S, main S too close, I1 S near main S (try 10). 1615: main S too close (try 2). 1616: gap too close (try 2). 1617: main r too close, I1 r too close, main r too close (try 4). 1618, 1619 and 1620: try 1.

**Admitted draws.** The walk order lists class(origin), L = local, R = remote. Values are exact at 10⁻⁶. The Walk and Third columns of the I1 S row are I1 S override values.

| Draw (tries) | Class | Base | Walk | Third |
|---|---|---|---|---|
| 1613 (3) | main seed | 0xea8d10f3e891f7a5 | 0xff1171b2eacabaab | 0x1d76f6b69b170498 |
| | main r · main S · gap | 0.422110 · 39.496209 · 5.071709 | 0.590689 · 56.521214 · 27.903153 | 0.953210 · 17.951462 · 19.088460 |
| | I1 r · I1 S · P | 1.580247 · none · 550.183012 | 0.422077 · 46.248695 · 311.146441 | 1.836042 · 53.066474 · 434.457544 |
| | order | main.gap(L), main.sibling_width(R), main.seed(L), i1.randomness_override(R), frame_p.width(L), i1.sibling_size_override(L), main.randomness(R) | | |
| 1614 (10) | main seed | 0x40443263aae7398e | 0x263f035e811deffd | 0x2816be72d3a99b1d |
| | main r · main S · gap | 0.786616 · 65.226485 · 27.069425 | 0.451715 · 57.450725 · 6.042365 | 0.875760 · 82.909337 · 17.643413 |
| | I1 r · I1 S · P | 1.851579 · none · 354.097378 | 0.395817 · 18.014527 · 478.556400 | 0.678378 · 91.504402 · 569.203091 |
| | order | main.sibling_width(R), frame_p.width(R), main.seed(R), i1.sibling_size_override(R), i1.randomness_override(L), main.randomness(L), main.gap(L) | | |
| 1615 (2) | main seed | 0xc235416c168e45ea | 0x866c81c7f3674217 | 0x5a1b031a6520bf45 |
| | main r · main S · gap | 0.910667 · 71.125348 · 15.890558 | 1.453942 · 62.562541 · 31.636751 | 1.671334 · 92.112544 · 37.841058 |
| | I1 r · I1 S · P | 1.441177 · none · 317.018843 | 0.750277 · 94.399667 · 568.309799 | 0.994574 · 69.633795 · 516.534985 |
| | order | i1.sibling_size_override(R), main.gap(L), main.seed(L), frame_p.width(L), main.sibling_width(R), main.randomness(R), i1.randomness_override(L) | | |
| 1616 (2) | main seed | 0x84fe7a320edd8f63 | 0xeea9af462a212b7f | 0x17beaebf7d6f5c45 |
| | main r · main S · gap | 0.797481 · 46.790539 · 9.287467 | 1.595015 · 98.672193 · 13.241756 | 1.074474 · 44.186111 · 35.996434 |
| | I1 r · I1 S · P | 1.254973 · none · 369.085904 | 1.597969 · 24.644215 · 337.463033 | 0.367542 · 51.801391 · 328.386582 |
| | order | main.gap(R), frame_p.width(L), i1.randomness_override(L), main.seed(L), main.sibling_width(L), main.randomness(L), i1.sibling_size_override(R) | | |
| 1617 (4) | main seed | 0xd33a3ba98e4d8d80 | 0x03485ee58c97b250 | 0x8847cb737cc11571 |
| | main r · main S · gap | 0.227192 · 72.896784 · 7.477445 | 1.401781 · 91.221518 · 15.922079 | 0.517482 · 84.619098 · 3.738791 |
| | I1 r · I1 S · P | 1.267068 · none · 366.903107 | 0.921645 · 93.887492 · 342.830249 | 0.348192 · 51.159160 · 482.589427 |
| | order | main.seed(R), main.randomness(L), i1.randomness_override(L), main.sibling_width(L), main.gap(L), i1.sibling_size_override(R), frame_p.width(R) | | |
| 1618 (1) | main seed | 0x98d979640e746963 | 0xe1f191895b9705d2 | 0xb5f0cc4cc7d28c36 |
| | main r · main S · gap | 0.922453 · 31.862284 · 29.532176 | 1.156456 · 16.956734 · 18.641794 | 1.579054 · 58.470554 · 22.911262 |
| | I1 r · I1 S · P | 1.405500 · none · 439.414247 | 0.420638 · 26.234787 · 338.325902 | 1.526187 · 71.071908 · 413.994422 |
| | order | i1.sibling_size_override(R), main.gap(R), i1.randomness_override(L), frame_p.width(L), main.sibling_width(R), main.seed(L), main.randomness(L) | | |
| 1619 (1) | main seed | 0xca7c013c29265d3a | 0x9c1bd476ada7f781 | 0x2389632ab4b5ab5c |
| | main r · main S · gap | 0.605286 · 70.577252 · 21.899551 | 0.687347 · 27.052082 · 4.274019 | 0.285242 · 46.053722 · 38.995689 |
| | I1 r · I1 S · P | 1.849617 · none · 429.487050 | 0.558014 · 69.192396 · 553.353962 | 1.533031 · 43.116710 · 301.933664 |
| | order | main.randomness(R), i1.sibling_size_override(R), main.seed(L), i1.randomness_override(R), main.sibling_width(L), main.gap(R), frame_p.width(L) | | |
| 1620 (1) | main seed | 0x46de8c73f6b6648d | 0x026f60d94fef10f2 | 0xa0bf5faf945cf192 |
| | main r · main S · gap | 0.695440 · 39.499799 · 10.905431 | 1.409592 · 67.099727 · 29.775503 | 1.675246 · 63.943853 · 20.317659 |
| | I1 r · I1 S · P | 1.470177 · none · 329.794240 | 1.145196 · 88.012574 · 559.150035 | 0.572661 · 55.599728 · 323.249130 |
| | order | main.randomness(L), main.gap(R), main.sibling_width(R), main.seed(L), frame_p.width(R), i1.randomness_override(R), i1.sibling_size_override(L) | | |


**Changed figures (old → new).** Row hash `c801b6593306a2fd` → `69579fc92ac67c67`. Acceptance length 50,414 → 51,732 characters. Manifest reviews RB152/RB153 → RB175/RB176. Fixed conversion inputs per draw: decoder 196,867 → 50,528,515, encoder 98,947 → 16,974,595, screen pack 98,947 → 16,974,595. No figure RB153 checked changed: the draws, seeds, words per attempt, twins, rounding net, fixed witnesses and the 0.791017-unit movement are untouched, because the row change touches only case 12, its residual sentence and the X71 product list.

### Join and gate validation

- The study table has 100 rows plus a header. FG062 is the only row that differs from the round 6 copy. It has 12 columns.
- On a copy of `docs/system/plan/joins` and `gates` under `~/.cache/p16g-1213/validation` with the row and manifest installed, `xtask joins docs` passed. Its report differs from the installed report only in FigCraft seam totals: FG-02 61→62, FG-03 65→66, FG-04 68→69, FG-08 18→19 and FG-29 21→22, as in rounds 3 to 6.
- `xtask seams <copy>/joins ..` reported 780 verified.
- `--gates figcraft` rejected the copy with no reviews present. It accepted one row per gate with two stand-ins holding only `Verdict FG062: accept 69579fc92ac67c67`. It rejected stand-ins carrying round 6's hash. The stand-ins were deleted.
- `xtask joins docs --hash figcraft FG062` gives `69579fc92ac67c67` on the study folder and on the copy, and `c801b6593306a2fd` on a copy of the round 6 table.
- The installed `joins` and `gates` folders had no uncommitted edits when copied.

**Reproduce** from `/home/ash/.cache/p16g-1213`:

```sh
TMPDIR="$PWD/tmp" rustc --edition 2024 -O r7/src/main.rs -o target/p16g-r7
target/p16g-r7
cd prev
TMPDIR="$PWD/../tmp" rustc --edition 2024 -O probe/src/main.rs -o ../target/p16f
TMPDIR="$PWD/../tmp" rustc --edition 2024 -O round2/probe/src/main.rs -o ../target/p16probe-r2
for m in r6-all fixtures all r4-fixtures r4-all r4-seeds r5-fixtures r5-all; do FG062_ADMISSION=round6 ../target/p16f $m; done
FG062_ADMISSION=round6 ../target/p16probe-r2 all
```

Probe SHA-256: `r7/src/main.rs` `6fb8a7deed60c9f0e63fcd24606709e0b3afc5cf956ebe2e1a6e98b84466c65b` (standalone, no dependencies). The inherited sources are byte-identical to P16f's: `main.rs` `4d430611…`, `round3.rs` `68e7533b…`, `round4.rs` `de642cc1…`, `round5.rs` `c3a29c62…`, `round6.rs` `8f917d4f…`, round 2 `b7ac2aa9…`. The row edit is `scripts/edit_row.py` (`c5e512e3…`), four exact replacements each asserted to occur once. [Round 7 results](/home/ash/.cache/p16g-1213/artifacts/round7.txt), [inherited suites](/home/ash/.cache/p16g-1213/artifacts/r7env/), [hashes](/home/ash/.cache/p16g-1213/artifacts/sha256.txt).

### Verification limits

Everything here is a paper model. No FigCraft session, PNG file, decoder, encoder, screen pack, guest or runner ran. The conversions are the pinned formulas as modelled in rounds 3 to 6 (`crates/render/src/images.rs:206–211,564–580` at `plugins-figcraft@3edf3755897f` per RB152), not captured output. The cube images (three 4,096 × 4,096 decoder images and six 1,374-row encoder or screen images per run; the decoder images alone hold about 201 MB of straight samples) were not written as PNG files, so file size and runner time are unmeasured. The pair-family counts model each mutant by its kill condition (a plate input with the trigger pair and a nonzero reference green), not by running 8,128 separate binaries; the named faults run directly. The probe did not model ordinary exports as decoder input, so the round 6 ablation counts are a lower bound on what round 6 killed beyond the seeded tuples (RB152's paper bound says ordinary exports never reach G − R ≥ 128 with R ≥ 1). Owner question 13 is still open. The row stays `paper+converted`, and RB175 and RB176 are owed.

---

## Round 6 (P16f, 13 December 2026, 21:47–22:06 UTC)

FG062 closes [RB135](../RB135-fg-review.md)'s decisive escape with width-preserving PNG twins and takes round 5's admission clauses (5) to (8) out of admission, as [AX1](../AX1-admission-audit.md) asked under amended X70(7). Each of those clauses is now a fixed witness that every draw carries, or a comparison rule that reads only B. The proposed row hash is **`c801b6593306a2fd`**. FG1/FG-C1 and FG2/FG-C1 each require `RB152-fg-review.md` as the correctness review and `RB153-fg-review.md` as the recomputation review on this hash. Only FG062's acceptance field and its evidence note changed (acceptance 47,666 → 50,414 characters). Removing admission clauses changes which try each attempt admits, so the eight draws are new (printed below). Every figure [RB136](../RB136-fg-review.md) checked is draw-independent and unchanged. [FG062](figcraft.tsv#L58), [gate manifest](gates-figcraft.tsv).

### RB135 findings

| Finding | Round 6 closure | Measured discriminator (probe) |
|---|---|---|
| Decisive: PNG premultiplied-as-straight at a white right-edge sample only when an exported G is exactly 64 units wide and P's edge is at phase 0.25, 0.5 or 0.75 px | New width-preserving twins: P width and the gap move together by 0.125, 0.25 or 0.375 units, so every G keeps its plate width. Round 5's twins stay. | At w 64: P 240.125, gap 32.125, I1 S 120, I1 64 units, I2 144, PNG 481 px wide, column 480, raster code 64 64 64 64 (RB135's tiny-skia measurement), correct straight 255 255 255 64, wrong 64 64 64 64. Fails 8/8 at each phase. Removing the new twins lets it pass 8/8. |
| Extrema 56 and 608 units cannot keep G width at a fractional P | Declared on the hashed line: those six width-by-phase cells are infeasible and uncredited | w 56 has P 240 (minimum), I1 S 120 (maximum) and gap 40 (maximum). w 608 has P 640 (maximum), I1 S 8 (minimum) and gap 0 (minimum). Any width-preserving move of P must push one of them out of range. Probe: exact-width faults at 204 of 210 cells fail 8/8; the 6 cells at 56 and 608 pass 8/8. |
| SVG +1 below 64 units only at a positive odd-lower-digit x half tie | Declared on the hashed line: width by SVG sign and parity earns credit only at case 9 (positive even tie, G 405.9375 units) and case 10 (four cells, G 640 units); the RB135 writer is named as uncredited | Not modelled further; RB135's control +62.1875 at a 56-unit G (62.188 versus 63.188) is never reached. |
| Off-phase PNG fault at 0.375 px below 64 units | Declared on the hashed line, with RB135's example (P 240.1875) | Probe: passes 8/8, as declared. |
| Round 5's 191-code model at phase 0.75 | The probe now uses RB135's measured tiny-skia 0.12.0 codes 64, 128 and 192 | The row never required 191. |

### Width by sink and edge phase (X71 b)

**Round 5 twins kept.** They move P alone, so they change I1's width by the same 0.125 to 0.375 units. They are what catches a fault keyed to the band below 64 units at a fractional edge (the 56.125-unit twin). Without them that round 5 fault passes 8/8, because the only G below 64 units after round 6's change sits at the infeasible 56-unit cell.

**Width-preserving twins added.** For each width plate (seed 7, main r 0.5, I1 r 1.5, the crossed-guest rule) and each offset δ in 0.125, 0.25 and 0.375 units: if P + δ ≤ 640 and gap + δ ≤ 40, add δ to both; otherwise, if P − δ ≥ 240 and gap − δ ≥ 0, subtract δ from both; otherwise the cell is infeasible. The guest width is P − 24 − S − gap for I1 and P − 64 − gap for I2, so both stay at their plate values (probe asserts this for all 204 twins). Phase = frac(2P). Adding δ gives phases 0.25, 0.5 and 0.75. Subtracting (w 568 to 600, P 640) gives 0.75, 0.5 and 0.25.

| w | P | I1 S | gap | Twin rule | Phases reached at exactly w |
|---:|---:|---:|---:|---|---|
| 56 | 240 | 120 | 40 | none fits | none (infeasible) |
| 64 | 240 | 120 | 32 | add | 0.25, 0.5, 0.75 |
| 88 | 240 | 120 | 8 | add | 0.25, 0.5, 0.75 |
| 408 | 480 | 40 | 8 | add | 0.25, 0.5, 0.75 |
| 560 | 632 | 40 | 8 | add | 0.25, 0.5, 0.75 |
| 568 | 640 | 40 | 8 | subtract | 0.75, 0.5, 0.25 |
| 600 | 640 | 8 | 8 | subtract (P 639.625, gap 7.625 at δ 0.375) | 0.75, 0.5, 0.25 |
| 608 | 640 | 8 | 0 | none fits | none (infeasible) |

Every other width from 72 to 552 uses the add rule. In total the 70 levels give 204 width-preserving twins and 6 infeasible cells. With round 5's 210 twins the PNG sink gets 414 twins per draw.

**Residuals on the hashed line.** A sink fault confined to a width band shorter than 8 units with no level inside, to exactly 56 or 608 units at a fractional phase, to phases other than 0.25, 0.5 and 0.75 px (RB135's example: below 64 units at 0.375 px, P 240.1875), or to rasterized coverage errors of at most 2 codes.

### Admission clauses (5) to (8) moved out of admission

Round 5's clauses (5) to (8) selected draws by properties chosen to expose rounding faults (AX1 class c). Round 6 deletes them. Admission now has five clauses: round 5's (1) to (4), and (9) renumbered (5). The row adds: "Admission reads only B and the legal ranges. The randomness rounding, SVG truncation and tie, coordinate grid and split-rounding witnesses are fixed cases above and never condition the draw."

| Round 5 clause (AX1 class c) | Round 6 home (fixed, every draw) | Value (probe) | Ablation |
|---|---|---|---|
| (5) randomness off binary16 and the 0.01 grid, and rounding it changes B | Case 7's fixed I1 randomness 1.6 (binary16 1.599609375) plus a new **rounding net** in the X70 randomness clause: r = n/20 + 0.0436 for n = 0..39 on the main and on I1's override, from case 1 | 1.6 moves I1's control points by 0.030302 units. Every net value is 0.0036 from the 0.01 grid; grid rounding at any net value moves some control point by at least 0.169747 units. Binary16 rounding at a net value moves B by at least 0.002167 units, except at 0.0436 (0.000746), 0.1936 and 0.4436 (0.000273 each). | Without the net, a binary16 rounding confined to one of 8 bands of width 0.05 (those whose only older fixed values are binary16-exact or inside tolerance, such as [0.25, 0.30)) passes on 5 to 8 of the 8 draws, and a 0.01-grid rounding confined to any of 39 bands passes on 4 to 8 of 8. With the net each fails every draw. |
| (6) some SVG operand has a thousandths fraction in [0.6, 0.9], none within 1e-6 of a tie | Truncation: case 5's I1 local 248.388799 (num 248.389, truncation 248.388), already fixed in round 5. Ties: a comparison rule in case 5. Where B's unrounded operand lies within 1e-6 units of a num rounding boundary, either adjacent token is accepted. The case 9 and case 10 operands, whose bits are verified at ingress, stay exact. | 248.388799 has thousandths fraction 0.799 | The truncation witness was already fixed. The tie rule reads only B (class b). It accepts a token only where round 5 never admitted a draw. |
| (7) some anchor coordinate 0.0025 to 0.005 from the 0.01 grid | Case 1's M anchor 0 x 277.013809, already fixed in round 5, now named as the witness | 0.003809 from the grid | Already fixed |
| (8) some c, t with num(c) + num(t) ≠ num(c + t) | Case 9's SVG export (M gap 10.0625), now named as the witness; case 10 also holds such operands | I1 local x 258.783952 under translation 62.0625: 258.784 + 62.063 = 320.847, num(c + t) = 320.846. 29 of the case 9 I1 and I2 operands split this way; case 10 has 162 over its 12 translations. | Draw 1613 with every length snapped to a whole unit is admitted. Its 128 states, fixed witnesses and third values then have 0 split operands, so without cases 9 and 10 a round-after-add writer would pass there. |

**Hard counterexample (binary16 guest on binary16-exact draws).** Draw 1613 with every drawn randomness snapped to the nearest multiple of 1/64 is legal (multiples of 1/64 lie on the generator's 1e-6 grid and are binary16-exact) and is admitted by the round 6 rule. On it, a guest that rounds every randomness to binary16 matches B at every baseline, walk and third value. Case 7's fixed 1.6 still moves I1's control points by 0.030302 units, more than 30 times the 1e-3 tolerance, on every draw whatever the drawn values. The per-attempt X70 supplemental samples also catch it there, but they are drawn, so the row does not rely on them. **Residual:** binary16 rounding confined to randomness below 0.05 is uncredited. The net point 0.0436 moves B by 0.000746 units, inside tolerance, and no fixed value in that band moves B by more than 1e-3.

**AX1 class of each round 6 admission clause.** (1) every reachable one-edit transition changes B visibly: b. (2) each fixed witness, covering step, Undo-then-third, return step, reseed and seed pair changes B visibly: b. (3) every G at least 24 units wide: a. (4) I1 has an anchor with radius factor below −0.05: b (reads B's radius factors). (5) every small step stays inside the credited ranges: a. "Otherwise every choice is redrawn": a/b. The generator's own legality rules (2 to 5 remote origins, distinct values, I1 S at least 1 unit from each main S, finite values): a. No clause evaluates a fault, a rounding variant or the catalogue.

### X71 section

**(a) History.** Unchanged from round 5.

**(b) Axis pairs.** Round 5's table stands except these rows.

| Pair | Round 5 | Round 6 | Argument |
|---|---|---|---|
| guest width × PNG edge phase | E (claimed) | **E except 6 cells** | Width-preserving twins reach each of 68 width levels at phases 0.25, 0.5 and 0.75 with G width exact. At 56 and 608 units the cells are infeasible inside the credited P, S and gap ranges and are declared. Round 5's twins still cover the bands next to them. |
| guest width × SVG sign and parity | E at case 9 and case 10 (read as covering) | **E only at the named cells, else U** | Case 9: positive even tie at G 405.9375 units. Case 10: four cells at G 640 units. RB135's narrow positive-odd writer is named uncredited. |
| randomness × rounding (binary16, 0.01 grid) | held by admission | **E by the rounding net, except binary16 below 0.05 (U)** | One net point in every 0.05 band on both targets. |

Triples beyond the guest design stay uncredited, as in round 5.

### Probe results

The model reuses the round 3 to 5 sources unchanged and adds `round6.rs`. The round 2 source gains one switch, `FG062_ADMISSION=round6`, which drops round 5's clauses (5) to (8) and starts the generator state at mix(attempt seed xor 0x5BE0CD19137E2179). Without the switch the binary reproduces round 5 exactly: every inherited output matches P16e's artifacts line for line, apart from timing lines.

| Wrong implementation | Round 5 | Round 6 | Ablation that lets it pass |
|---|---:|---:|---|
| PNG premultiplied-as-straight at a partial-alpha edge, only when a G is exactly 64 units, at phase 0.25, 0.5 or 0.75 (RB135 decisive; each phase separately) | passes 8/8 | fails 8/8 | width-preserving twins removed: passes 8/8 |
| Same fault keyed to any other exact width level 64 to 600 at any of the three phases (204 cells) | not checked | fails 8/8 each | — |
| Same fault keyed to exactly 56 or 608 units (6 cells) | — | passes 8/8 | declared infeasible |
| PNG premultiplied-as-straight below 64 units at phase 0.25 (round 5's hard counterexample) | fails 8/8 | fails 8/8 | round 5 twins removed: passes 8/8 |
| PNG premultiplied-as-straight below 64 units only at 0.375 px | passes | passes 8/8 | declared uncredited |
| Guest rounds every randomness to binary16 | fails (drawn values and case 7) | fails on every draw (case 7) | — |
| Guest rounds randomness in one 0.05 band to binary16 or the 0.01 grid | admission-dependent | fails 8/8 | rounding net removed: passes on 4 to 8 of 8 draws (8 binary16 bands, 39 grid bands) |
| Writer rounds after adding the translation | fails | fails 8/8 (cases 9 and 10) | cases 9 and 10 removed: passes on the admitted whole-unit draw |
| All 7 round 5 sink faults, the Redo-scope hosts and the stale first paint | fail 8/8 | fail 8/8 | as round 5 |
| Round 4 faults (`r4-all`), round 3's 154 mutants (1,232/1,232 runs rejected) and round 2's 22 wrong implementations | fail 8/8 | fail 8/8 on the new draws | as before |

The reference passes the round 5 plan of 240,126 modelled sink plates on the new draws, the 33 history commands and the coverage check for every |L| from 16 to 144. On the new draws the smallest I1 or I2 width any round 4 six-sink plate reaches is 168.000000, 123.704090, 128.984094, 159.921994, 135.625771, 154.605540, 123.523197 and 165.594770 units (1613 to 1620). So no draw-dependent plate reaches the 56 to 64 band either. The width-preserving twins are checked in the model for exact width preservation and for which faults they trigger. Their reference images are B by construction, not a separate measurement.

### Draws, generator and fixed values (replayable from this file)

**Generator.** Attempt seeds are 1613 + index for index 0..7. For each attempt, `Rng` state x starts at mix(attempt seed xor 0x5BE0CD19137E2179), with mix the row's SplitMix64. `next()` sets x = x + 1 (wrapping) and returns mix(x × 0xD1B54A32D192ED03). `micro(lo, hi)` returns lo + (next() mod (round((hi − lo) × 10⁶) + 1)) / 10⁶. `below(n)` returns next() mod n. One try draws, in this order:

1. Baseline: seed = next(), main r micro(0.2, 0.95), main S micro(24, 80), gap micro(4, 30), I1 r micro(1.2, 1.9), no I1 S override, P micro(300, 560).
2. Walk then third seed, two next() calls.
3. Walk then third for main r (0.2, 1.9), main S (16, 100), gap (0, 40), I1 r (0.2, 1.9), I1 S override (16, 100) and P (240, 640), each pair drawn walk first.
4. Order: start from 0..6 in class-list order. For i = 6 down to 1, swap position i with below(i + 1).
5. Origins: for each class in list order, remote if below(2) = 1.

A rejected try draws again from the same stream. The start change from round 5 (which started x at the attempt seed itself) matters once tries are short. With x starting at the attempt seed, consecutive attempts read the same stream shifted by one word. Under the round 6 admission four attempts then admit at try 1, and draw 1620's baseline seed equals draw 1614's walk seed. With the mixed start the 24 drawn seeds of the eight draws are pairwise distinct (probe).

**Admission, in order** ("visible" means a change above 2e-3 units and at least 0.5 units over M, I1 and I2 on the canvas, and over I1 and I2 on the player):

1. Between 2 and 5 remote origins.
2. Baseline, walk and third pairwise distinct per class: seeds unequal, lengths at least 1 unit apart, randomness at least 0.05 apart.
3. Both I1 S override values at least 1 unit from each main S value.
4. An I1 radius factor below −0.05 at baseline.
5. All values are finite.
6. In all 128 states, every G is at least 24 units wide, the reseed is visible and every one-class transition is visible.
7. Every fixed witness from the baseline is visible.
8. Every covering-array step stays in range, keeps G at least 24 wide and is visible.
9. The three seed pairs are visible on the canvas.
10. The Undo and third steps are visible.
11. Every return step is visible.

Round 5's items 4, 5, 7 and 8 (binary16 and 0.01-grid distance, reduced-precision visibility, SVG truncation, split and tie, coordinate grid) are gone.

**Rejected tries.** 1613: origins, then randomness too close (try 3 admitted). 1614: no anchor past the centre, gap too close, covering step out of range, I1 S near main S, covering step out of range, I1 randomness too close, I1 S near main S, main S too close, I1 S near main S (try 10). 1615: main S too close (try 2). 1616: gap too close (try 2). 1617: main r too close, I1 r too close, main r too close (try 4). 1618, 1619 and 1620: try 1.

**Admitted draws.** The walk order lists class(origin), L = local, R = remote. Values are exact at 10⁻⁶. The Walk and Third columns of the I1 S row are I1 S override values.

| Draw (tries) | Class | Base | Walk | Third |
|---|---|---|---|---|
| 1613 (3) | main seed | 0xea8d10f3e891f7a5 | 0xff1171b2eacabaab | 0x1d76f6b69b170498 |
| | main r · main S · gap | 0.422110 · 39.496209 · 5.071709 | 0.590689 · 56.521214 · 27.903153 | 0.953210 · 17.951462 · 19.088460 |
| | I1 r · I1 S · P | 1.580247 · none · 550.183012 | 0.422077 · 46.248695 · 311.146441 | 1.836042 · 53.066474 · 434.457544 |
| | order | main.gap(L), main.sibling_width(R), main.seed(L), i1.randomness_override(R), frame_p.width(L), i1.sibling_size_override(L), main.randomness(R) | | |
| 1614 (10) | main seed | 0x40443263aae7398e | 0x263f035e811deffd | 0x2816be72d3a99b1d |
| | main r · main S · gap | 0.786616 · 65.226485 · 27.069425 | 0.451715 · 57.450725 · 6.042365 | 0.875760 · 82.909337 · 17.643413 |
| | I1 r · I1 S · P | 1.851579 · none · 354.097378 | 0.395817 · 18.014527 · 478.556400 | 0.678378 · 91.504402 · 569.203091 |
| | order | main.sibling_width(R), frame_p.width(R), main.seed(R), i1.sibling_size_override(R), i1.randomness_override(L), main.randomness(L), main.gap(L) | | |
| 1615 (2) | main seed | 0xc235416c168e45ea | 0x866c81c7f3674217 | 0x5a1b031a6520bf45 |
| | main r · main S · gap | 0.910667 · 71.125348 · 15.890558 | 1.453942 · 62.562541 · 31.636751 | 1.671334 · 92.112544 · 37.841058 |
| | I1 r · I1 S · P | 1.441177 · none · 317.018843 | 0.750277 · 94.399667 · 568.309799 | 0.994574 · 69.633795 · 516.534985 |
| | order | i1.sibling_size_override(R), main.gap(L), main.seed(L), frame_p.width(L), main.sibling_width(R), main.randomness(R), i1.randomness_override(L) | | |
| 1616 (2) | main seed | 0x84fe7a320edd8f63 | 0xeea9af462a212b7f | 0x17beaebf7d6f5c45 |
| | main r · main S · gap | 0.797481 · 46.790539 · 9.287467 | 1.595015 · 98.672193 · 13.241756 | 1.074474 · 44.186111 · 35.996434 |
| | I1 r · I1 S · P | 1.254973 · none · 369.085904 | 1.597969 · 24.644215 · 337.463033 | 0.367542 · 51.801391 · 328.386582 |
| | order | main.gap(R), frame_p.width(L), i1.randomness_override(L), main.seed(L), main.sibling_width(L), main.randomness(L), i1.sibling_size_override(R) | | |
| 1617 (4) | main seed | 0xd33a3ba98e4d8d80 | 0x03485ee58c97b250 | 0x8847cb737cc11571 |
| | main r · main S · gap | 0.227192 · 72.896784 · 7.477445 | 1.401781 · 91.221518 · 15.922079 | 0.517482 · 84.619098 · 3.738791 |
| | I1 r · I1 S · P | 1.267068 · none · 366.903107 | 0.921645 · 93.887492 · 342.830249 | 0.348192 · 51.159160 · 482.589427 |
| | order | main.seed(R), main.randomness(L), i1.randomness_override(L), main.sibling_width(L), main.gap(L), i1.sibling_size_override(R), frame_p.width(R) | | |
| 1618 (1) | main seed | 0x98d979640e746963 | 0xe1f191895b9705d2 | 0xb5f0cc4cc7d28c36 |
| | main r · main S · gap | 0.922453 · 31.862284 · 29.532176 | 1.156456 · 16.956734 · 18.641794 | 1.579054 · 58.470554 · 22.911262 |
| | I1 r · I1 S · P | 1.405500 · none · 439.414247 | 0.420638 · 26.234787 · 338.325902 | 1.526187 · 71.071908 · 413.994422 |
| | order | i1.sibling_size_override(R), main.gap(R), i1.randomness_override(L), frame_p.width(L), main.sibling_width(R), main.seed(L), main.randomness(L) | | |
| 1619 (1) | main seed | 0xca7c013c29265d3a | 0x9c1bd476ada7f781 | 0x2389632ab4b5ab5c |
| | main r · main S · gap | 0.605286 · 70.577252 · 21.899551 | 0.687347 · 27.052082 · 4.274019 | 0.285242 · 46.053722 · 38.995689 |
| | I1 r · I1 S · P | 1.849617 · none · 429.487050 | 0.558014 · 69.192396 · 553.353962 | 1.533031 · 43.116710 · 301.933664 |
| | order | main.randomness(R), i1.sibling_size_override(R), main.seed(L), i1.randomness_override(R), main.sibling_width(L), main.gap(R), frame_p.width(L) | | |
| 1620 (1) | main seed | 0x46de8c73f6b6648d | 0x026f60d94fef10f2 | 0xa0bf5faf945cf192 |
| | main r · main S · gap | 0.695440 · 39.499799 · 10.905431 | 1.409592 · 67.099727 · 29.775503 | 1.675246 · 63.943853 · 20.317659 |
| | I1 r · I1 S · P | 1.470177 · none · 329.794240 | 1.145196 · 88.012574 · 559.150035 | 0.572661 · 55.599728 · 323.249130 |
| | order | main.randomness(L), main.gap(R), main.sibling_width(R), main.seed(L), frame_p.width(R), i1.randomness_override(R), i1.sibling_size_override(L) | | |

**Unchanged per-attempt values.** The class seed lists and the X70 supplemental randomness values depend only on the attempt seed, so they are exactly those printed under Round 4 (seed lists, `r4-seeds` output identical) and Round 3 (supplemental table). The conversion plates likewise use the attempt seed.

**Fixed values added this round.** The 204 width-preserving twins (rule above). The rounding net r = n/20 + 0.0436, n = 0..39, on the main and on I1's override from case 1 (80 plates per draw on every sink and from both editor origins, like the rest of the X70 net). The named fixed witnesses for the former clauses: case 7's 1.6, case 5's 248.388799, case 1's 277.013809 and case 9's 258.783952 under 62.0625.

**Changed figures (old → new).** Row hash `7eb75f73025b59f9` → `c801b6593306a2fd`. Acceptance length 47,666 → 50,414 characters. Manifest reviews RB135/RB136 → RB152/RB153. PNG twins per draw 210 → 414. Draw-dependent row figures: Redo-keeps-Undo-key smallest change in draw 1613 0.596641 → 0.791017 units; LIFO-violating Redo minimum over the eight draws 29.860341 → 18.479179 units; draw 1613 state 1100110 I1 width 67.525905 → 46.248695, restored I1 x −249.457197 → −228.900595, wrongly cleared −252.729252 → −229.847405. Every draw's baseline, walk, third, order, origins and try count (tables above versus Round 4). RB112's replayed tries for 1613 and 1614 and their values no longer describe the admitted draws.

**Figures kept.** All of RB136's checks: 70 widths and 420 width-by-sink plates; the w 56 and w 608 frames, G boxes, SVG x 172 and anchor −494.407420; the |L| 16 to 144 design-row counts and complete pair sets; the |L| = 75 counterexample; anchors −392.111201, −327.613104 and −333.592615. RB112's figures that do not depend on draw values: inverse round trips and the 144 class representatives, both class seed lists, design rows 2,940 (1613) and 2,870 (1614) with their pair counts, the length array (5,858 rows, 19,457 pairs), saturation u₀ 0.465192451 and margin 0.030221132, S 10 delta 0.782408, cross-axis −540.830663 vs −551.235718.

### Join and gate validation

- The study table has 100 rows plus a header. FG062 is the only row that differs from the installed table and from the round 5 copy. It has 12 columns.
- On a copy of `docs/system/plan/joins` and `gates` under `~/.cache/p16f-1213/validation` with the row and manifest installed, `xtask joins docs` passed. Its report differs from the installed report only in FigCraft seam totals: FG-02 61→62, FG-03 65→66, FG-04 68→69, FG-08 18→19 and FG-29 21→22, as in rounds 3 to 5.
- `xtask seams <copy>/joins ..` reported 780 verified.
- `--gates figcraft` rejected the copy with no reviews present. It accepted one row per gate with two stand-ins holding only `Verdict FG062: accept c801b6593306a2fd`. It rejected a stand-in carrying round 5's hash. The stand-ins were deleted.
- `xtask joins docs --hash figcraft FG062` gives `c801b6593306a2fd` on the study folder and on the copy. The same command on a copy of the round 5 table gives `7eb75f73025b59f9`.
- The installed `joins` and `gates` folders had no uncommitted edits when copied. Other writers' study folders (P07, P08, P15) had uncommitted edits; they do not touch FigCraft.

**Reproduce** from `/home/ash/.cache/p16f-1213`:

```sh
TMPDIR="$PWD/tmp" rustc --edition 2024 -O probe/src/main.rs -o target/p16f
TMPDIR="$PWD/tmp" rustc --edition 2024 -O round2/probe/src/main.rs -o target/p16probe-r2
FG062_ADMISSION=round6 target/p16f r6-all
for m in fixtures all r4-fixtures r4-all r4-seeds r5-fixtures r5-all; do FG062_ADMISSION=round6 target/p16f $m; done
FG062_ADMISSION=round6 target/p16probe-r2 all
target/p16f r6-admit
```

Without `FG062_ADMISSION` the same binaries reproduce round 5. Probe SHA-256: `probe/src/round6.rs` `8f917d4fdb96318e203e23870fbb4f369a855dd51da24d8bfa36bd8e3c050c5a`, `probe/src/main.rs` `4d430611b6213057bb842329ab5806a4a4acca0dfee28ccc40a3e2f16c832cc0`, `round2/probe/src/main.rs` `b7ac2aa9fa57914746fce2506a731d6b18dc01ce20420b1db042c5cde913307b` (round 5's copy plus the switch). `round3.rs`, `round4.rs` and `round5.rs` are byte-identical to P16e's (`68e7533b…`, `de642cc1…`, `c3a29c62…`). Each run takes under 0.5 s. [Round 6 results](/home/ash/.cache/p16f-1213/artifacts/round6-all.txt), [inherited suites on the new draws](/home/ash/.cache/p16f-1213/artifacts/r6env/), [same suites on round 5's draws](/home/ash/.cache/p16f-1213/artifacts/r5env/), [hashes](/home/ash/.cache/p16f-1213/artifacts/sha256.txt).

### Verification limits

Everything here is a paper model. No FigCraft session, guest, export, reader, history command or paint ran. The edge codes 64, 128 and 192 are RB135's tiny-skia 0.12.0 primitive measurements, not a FigCraft export. The rounding-net magnitudes are B's control-point changes at case 1's widths (M 248, I1 and I2 408 units) with seed 7. The band-pass counts use the drawn baseline, walk, third and supplemental randomness values of each draw. A band fault passes a draw when none of those values lies in the band. The near-tie token rule assumes the reference guest agrees with B to within 1e-6 units; that is unmeasured. The RB135 SVG sign-and-parity writer and the off-phase fault are declared, not closed. Owner question 13 is still open for the randomness clear. The row stays `paper+converted`, and RB152 and RB153 are owed.

---

## Round 5 (P16e, 13 December 2026, 21:17–21:30 UTC)

FG062 now crosses the resolved G width with every sink and adds a two-page Redo scope fixture. The proposed row hash is **`7eb75f73025b59f9`**. FG1/FG-C1 and FG2/FG-C1 each require [RB135](../RB135-fg-review.md) as the correctness review and [RB136](../RB136-fg-review.md) as the recomputation review on this hash. Only FG062's acceptance field and its evidence note changed (acceptance 42,206 → 47,666 characters). The fixture, oracle B, draw generator, admission rule, eight admitted draws, class seed lists, guest design and length array are unchanged, so every figure [RB112](../RB112-fg-review.md) reproduced still holds (list below). [FG062](figcraft.tsv#L58), [gate manifest](gates-figcraft.tsv), [RB111](../RB111-fg-review.md).

### RB111 findings

| Finding | Round 5 closure | Measured discriminator |
|---|---|---|
| Decisive: SVG writer adds 1 to the path's x translation only when G is narrower than 64 units | New held clause "X71 width by sink": the 70 guest widths 56 + 8i, each delivered on all six sinks, SVG by case 5's full tree and import | At w 56 (P 240, I1 S 120, gap 40) I1's matrix x is 172; the wrong writer writes 173. Passes round 4 on 8/8 draws, fails round 5 on 8/8. |
| Same width-conditioned 1-unit shift on the player, PNG, enabled reader or fallback reader | Same plates | Each passes round 4 on 8/8 and fails round 5 on 8/8 (delta 1.000000 units at I1, w 56). The canvas variant already failed round 4 through the canvas guest design. |
| Redo routed to file scope whatever the scope asked | Two-page fixture: A seed 7 → 8, B rectangle, two file Undos, select B, page Redo, page Redo, file Redo | First page Redo must restore B's rectangle and keep A at seed 7 (I1 x −392.111201); the scope-blind host reapplies A's seed (−327.613104) and leaves no rectangle. |
| Redo entry tagged with its Undo's scope; a Redo of the other scope refused | Same fixture, plus one mixed-scope cycle on case 1 (seed 7 → 8, file Undo, page Redo, page Undo, file Redo) | The tagged host answers `redone: false` at the first page Redo of the fixture, and at the page Redo of the mixed cycle. |
| Page Redo with B's own entry absent | Second page Redo in the fixture | Must report `redone: false`, `elsewhere: A`, nothing changed. |
| Echo released before the first paint (RB111 history table, row 3) | Added to the X70 pending replay as "Paint order" | Correct first paint and repeat show seed 9 (I1 x −333.592615); the stale-first-paint client shows seed 7 (−392.111201) first. Passes round 4's order, fails round 5. |
| Fine split within a seed bin; seed bits outside u₀–u₈; width × randomness masked by a third value | Named uncredited in the row, each with RB111's reason | The masked example: at w 56 and r 0.35 every draw takes list index 7, whose anchor 0 bin is 7, so a fault needing bin 15 there is never reached. |
| The design's coverage argument needs a bound on \|L\| | Bound proved in the row, design size rule tightened, runner checks coverage directly | Round 4's M = max(41, \|L\|) misses a (randomness, seed) pair for \|L\| in 71–81 and 112–122. The round 5 rule M = max(41, \|L\|) for \|L\| ≤ 70, else 41·⌈\|L\|/41⌉, covers every pair for all \|L\| in 16–144 (probe). All eight draws have \|L\| 37–42, so their designs are unchanged. |

### Width by sink (X71 b, decisive)

**Why the factorisation fails.** Round 4 credited "each sink against guest inputs" as factorised, because every sink consumes the same request and result bytes. RB111 showed the SVG writer applies its own matrix after that (`crates/svg/src/lib.rs:166–172,639–645` at `plugins-figcraft@3edf3755897f`, read by `git show`). A correct result can still be serialized at the wrong place. Round 5 credits no pair as factorised.

**The plates.** From case 1 hold seed 7, main randomness 0.5 and I1 randomness 1.5. For i = 0..69 reach w = 56 + 8i with the crossed-guest rule: P = min(640, max(240, w + 72)), gap 8, I1 S override P − 32 − w, with any excess over 120 or shortfall under 8 moved into the gap. Deliver each state cold and then by repeat on the canvas, the player, SVG and PNG (case 5) and both fresh readers (case 6). That is 420 plates per draw. They do not depend on the draw, but the runner repeats them in each draw's sink run. Over the eight draws, the smallest I1 or I2 width any round 4 six-sink plate reached (on a modelled superset of those plates) was 158.574629, 136.194743, 153.125764, 138.607309, 135.027872, 109.368948, 131.936054 and 133.504289 units. So no round 4 export, player frame or reader saw a G narrower than 109 units.

| w | P | I1 S | gap | I1 width | I2 width | I1 SVG matrix x | I1 anchor 0 x |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 56 | 240 | 120 | 40 | 56 | 136 | 172 | −494.407420 |
| 64 | 240 | 120 | 32 | 64 | 144 | 164 | −497.537051 |
| 408 | 480 | 40 | 8 | 408 | 408 | 60 | −392.111201 |
| 600 | 640 | 8 | 8 | 600 | 568 | 28 | −307.222354 |
| 608 | 640 | 8 | 0 | 608 | 576 | 20 | −310.351985 |

The w 408 plate is exactly case 1. The w 56 values match RB111 (matrix x 172, anchor −494.407420).

**Hard counterexample: a PNG fault only below 64 units, only at a fractional pixel edge.** Inside P every pixel is opaque, because P is filled white. With an integer P width at scale 2 no pixel has partial alpha, so a PNG fault that writes the premultiplied code as straight only at partial-alpha pixels never triggers. Round 5 adds three fractional twins of each width plate on the PNG sink only. P moves by 0.125, 0.25 and 0.375 units (added while P stays at most 640, otherwise subtracted; I1 moves with P). P's right edge then falls at device phase 0.25, 0.5 or 0.75 of a pixel. That is 210 twins per draw.

| Twin | P | I1 width | PNG size | Edge column | Premultiplied (modelled) | Correct straight | Wrong straight |
|---|---:|---:|---|---:|---|---|---|
| w 56, +0.125 | 240.125 | 56.125 | 481 × 512 | 480 | 64 64 64 64 | 255 255 255 64 | 64 64 64 64 |
| w 56, +0.25 | 240.25 | 56.25 | 481 × 512 | 480 | 128 128 128 128 | 255 255 255 128 | 128 128 128 128 |
| w 56, +0.375 | 240.375 | 56.375 | 481 × 512 | 480 | 191 191 191 191 | 255 255 255 191 | 191 191 191 191 |
| w 608, −0.125 | 639.875 | 607.875 | 1280 × 512 | 1279 | 191 … | 255 255 255 191 | not triggered (wide) |

The decoded straight bytes are compared exactly with `to_rgba8` of the captured pixmap, so the wrong encoder fails at the first twin on all eight draws. Removing the twins lets it pass on 8/8. Removing only the integer width plates does not. The premultiplied codes are a model, round(255 × coverage). tiny-skia's exact edge codes are unverified, so the row requires the positive control to show that writing a partial-alpha white code as straight changes some code by more than 2. The blob outline also gives fractional-coverage pixels in every width plate, but they are opaque. Encoder errors there are caught exactly. Rasterizer errors there are caught when they exceed 2 codes.

**Detection bound (uncredited in the row):** a sink fault confined to a width band shorter than 8 units with no level inside, to edge phases other than 0.25, 0.5 and 0.75 pixel, or to rasterized coverage errors of at most 2 codes.

### Redo scope (X71 a)

The pinned selector is `crates/engine/src/session/undo.rs:207–218` (`travel`) and `:498–527` (`PagePick`, `pick_for_page`). The live route calls the same `pick_for_page` through `live_pick` (`crates/engine/src/sharing/live/sync.rs:94–162`). The command answers `{redone}` and, for a page refusal, `elsewhere` (`crates/engine/src/cmd/edit.rs:126–151`). The pin already tests a cross-page Redo (`crates/engine/src/page_undo_tests.rs:92–109`). I read all four at `3edf3755897f` with `git show`.

Two-page fixture. Page A holds case 1. Page B holds one independent native 8 × 8 rectangle. Every command is compared on every sink, and the live session settles after each Undo.

| Step | Command | Result (reference) | A's seed | B's rectangle changed | I1 anchor 0 x |
|---:|---|---|---:|---|---:|
| 0 | on A, M seed 7 → 8 | done | 8 | no | −327.613104 |
| 1 | select B | | 8 | no | −327.613104 |
| 2 | on B, rectangle width 8 → 16 | done | 8 | yes | −327.613104 |
| 3 | file Undo | undone true | 8 | no | −327.613104 |
| 4 | file Undo | undone true | 7 | no | −392.111201 |
| 5 | select B | | 7 | no | −392.111201 |
| 6 | page Redo | redone true | 7 | yes | −392.111201 |
| 7 | page Redo | redone false, elsewhere A | 7 | yes | −392.111201 |
| 8 | file Redo | redone true | 8 | yes | −327.613104 |

At step 6 the scope-blind host shows seed 8 (−327.613104) and no rectangle. The scope-tagged host answers `redone: false`. The mixed cycle on case 1 goes seed 8, 7, 8, 7, 8 with every command done. The tagged host refuses its page Redo. Probe: both hosts pass round 4's one-page, one-scope sequences. Without the two-page fixture the scope-blind host passes and the tagged host still fails through the mixed cycle.

### X71 section

**(a) History.** Unchanged from round 4, plus the scope fixture and the mixed cycle above. The pin has no multi-step command. Out-of-turn page Undo (`undo_at` across pages) and page Redo across pages beyond this fixture stay uncredited. So does history while a batch is pending.

**(b) Axis pairs.** Round 4's table stands except the rows below. No pair is credited as factorised any more. Each former F is now E or U.

| Pair | Round 4 | Round 5 | Argument |
|---|---|---|---|
| guest width × sink | E (via F) | **E** | 70 widths × 6 sinks, plus 3 PNG edge phases × 70. |
| seed class × sink | E / F | **E** | Each seed of L on all six sinks (round 4 plate). The F half is dropped. |
| seed class × editor origin | F | **E** | Each seed of L entered as a local command and as a peer batch, compared on canvas and player (2\|L\| = 74–84 plates per draw). |
| anchor × queue, grouping, history, sink | F | **E** | Every comparison covers all 27 points of each compared placement, so anchor is crossed with every compared state. |
| anchor × SVG sign/parity | F | **E** | Same reason, at the case 9 and case 10 cells. |
| randomness × SVG sign/parity | F | **U** | The writer sees local coordinates, which randomness moves. Untested beyond case 9 (r 1.5 and 0.5) and case 10 (r 0). |
| seed class × SVG sign/parity | F | **U** | As above, seed 7 only. |
| presence × SVG sign/parity | F | **E / U** | E at case 9 (I1 present, I2 absent, cell +62.0625). U for the other three cells. |
| queue, grouping, history × SVG sign/parity | F | **U** | No tie state is reached through a queue, a grouping or a history command. |
| history scope × page × sink (new axis) | none | **E** | Two-page fixture and mixed cycle on every sink. |
| echo-to-paint order × direct edit (new axis) | none | **E** | Both orders at depth 1 with Q's seed 9. |

Triples beyond the guest design stay uncredited. RB111's three seed residuals are now named in the row.

### Probe results

The model reuses the round 2–4 sources unchanged and adds `round5.rs`. "Round 4" means a modelled superset of every state round 4 delivers on that sink. That is round 3's 95,222-state superset, the 237 single-level plates and the per-seed plates on all six sinks, plus the canvas-only guest design and length array. Passing that superset implies passing round 4.

| Wrong implementation | Round 4 | Round 5 | Ablation that lets it pass on 8 of 8 draws |
|---|---:|---:|---|
| SVG +1 x translation when G < 64 (RB111 decisive) | 8/8 pass | 8/8 fail | Width plates removed |
| Player +1 x when G < 64 | 8/8 pass | 8/8 fail | Width plates removed |
| PNG geometry +1 x when G < 64 | 8/8 pass | 8/8 fail | Width plates and twins removed |
| Enabled reader +1 x when G < 64 | 8/8 pass | 8/8 fail | Width plates removed |
| Fallback reader +1 x when G < 64 | 8/8 pass | 8/8 fail | Width plates removed |
| Canvas +1 x when G < 64 | 8/8 fail | 8/8 fail | none (the canvas guest design already catches it) |
| PNG premultiplied-as-straight at a partial-alpha edge when G < 64 (hard counterexample) | 8/8 pass | 8/8 fail | Fractional twins removed |
| Every Redo routed to file scope | pass | fail | Two-page fixture removed |
| Redo refused across scopes | pass | fail | Two-page fixture and mixed cycle both removed |
| Stale first paint when the echo arrives first | pass | fail | Echo-first order removed |

The reference passed every width plate and twin against oracle B at all 27 points of each placement. It stayed in the credited ranges, with every G at least 56 units wide. It passed all 240,126 modelled sink plates of the round 5 plan over the eight draws and the 33 history commands. The coverage check passed for every \|L\| from 16 to 144.

The inherited runs are unchanged. `r4-fixtures` plus `r4-all` match P16d's round 4 output line for line. `r4-seeds` matches the class seed lists. Round 3's 154 faults on 1,232 runs and round 2's 22 faults match P16d's copies of those outputs apart from timing. No clause was removed, so the RB93, RB55, RB68 and RB69 closures stand and their modelled faults still fail.

### Draws, generator and fixed values (replayable from this file)

The generator, admission rule, eight admitted draws and class seed lists are exactly those printed under Round 4 below. They are unchanged, and RB112 replayed draws 1613 and 1614 and both seed lists. The new plates are fixed, with no drawn input. They are the 70 width states in the width-by-sink rule above (seed 7, main r 0.5, I1 r 1.5), the 210 twins (P ± 0.125, 0.25, 0.375), the two-page fixture and mixed cycle (seeds 7 and 8), and the paint-order run (seed 9). The design size rule is M = max(41, |L|) when |L| ≤ 70, otherwise 41·⌈|L|/41⌉. For the eight draws M is 42, 41, 41, 41, 41, 41, 41 and 41, as in round 4.

**RB112 figures kept unchanged:** inverse round trips and all 144 representatives (`(0,15)` → `3e3327d4e9687c52`, `(4,8)` → `4ceecae36d94961f`); design rows 2,940 (1613) and 2,870 (1614) with 10,080, 2,870 and 5,904 pairs; length array 5,858 rows and 19,457 pairs (5,757, 5,858, 2,121, 3,306, 1,197, 1,218); both replayed tries and their values; both class seed lists; saturation u₀ 0.465192451 and margin 0.030221132; S 10 delta 0.782408; cross-axis −540.830663 vs −551.235718. **Changed figures:** row hash `4bd2d49b244b4af9` → `7eb75f73025b59f9`; acceptance length 42,206 → 47,666 characters; manifest reviews RB111/RB112 → RB135/RB136.

**Added cost per draw:** 420 width plates, 210 PNG twins, 74–84 origin plates, 9 two-page commands and 5 mixed-cycle commands on six sinks (84 comparisons), and 2 paint-order comparisons.

### Join and gate validation

- The study table has 100 rows plus a header. FG062 is the only row that differs from the installed table and from the round 4 copy. It has 12 columns.
- On a copy of `docs/system/plan/joins` and `gates` under `~/.cache/p16e-1213/validation` with the row and manifest installed, `xtask joins docs` passed. Its report differs from the installed report only in FigCraft seam totals: FG-02 61→62, FG-03 65→66, FG-04 68→69, FG-08 18→19 and FG-29 21→22, as in rounds 3 and 4.
- `xtask seams <copy>/joins ..` reported 780 verified.
- `--gates figcraft` rejected the copy with no reviews present. It accepted one row per gate with two stand-ins holding only `Verdict FG062: accept 7eb75f73025b59f9`. It rejected a stand-in carrying round 4's hash. The stand-ins were deleted.
- `xtask joins docs --hash figcraft FG062` gives `7eb75f73025b59f9` on the copy.
- The copied joins came from the working tree, which also held other writers' uncommitted VectorCraft and GridCraft edits. They do not touch FigCraft.

**Reproduce** from `/home/ash/.cache/p16e-1213`:

```sh
TMPDIR="$PWD/tmp" rustc --edition 2024 -O probe/src/main.rs -o target/p16e
target/p16e r5-fixtures; target/p16e r5-all
target/p16e r4-fixtures; target/p16e r4-all; target/p16e r4-seeds; target/p16e all; target/p16e fixtures
TMPDIR="$PWD/tmp" rustc --edition 2024 -O round2/probe/src/main.rs -o target/p16probe-r2; target/p16probe-r2 all
```

Probe SHA-256: `probe/src/round5.rs` `c3a29c62e3c074b0c884a83574ae68b6bb674440601f106c32e97e94e06cad3b`, `probe/src/main.rs` `0abbf6cc6abeb3b4853ef14e1c1dfdeb7a7dbe05f959f255fac250eba39ba586`. The round 2–4 sources are unchanged (`round4.rs` `de642cc1…76d9d0`, `round3.rs` `68e7533b…f2b6d`, round 2 `11e43a65…78213`). The round 5 run takes under 0.3 s. [Round 5 results](/home/ash/.cache/p16e-1213/artifacts/round5-all.txt), [fixtures](/home/ash/.cache/p16e-1213/artifacts/round5-fixtures.txt), [hashes](/home/ash/.cache/p16e-1213/artifacts/sha256.txt).

### Verification limits

Everything here is a paper model. No FigCraft session, guest, export, reader, history command or paint ran. The sink faults are modelled as a 1-unit x shift of a narrow placement in that sink's output, or as a wrong edge-column code. Real sink faults may differ. The PNG edge codes are round(255 × coverage), not measured tiny-skia output. The two-page history model implements `pick_for_page` for steps on different pages, which are always independent. It omits the `After` refusal and live settling. RB111's independent probe used the pinned function body. Whether the pinned SVG writer keeps paths that leave the viewBox is not needed here, because every width plate's paths stay inside P. Owner question 13 is still open for the randomness clear. The row stays `paper+converted`, and RB135 and RB136 are owed.

---

## Round 4 (P16d, 13 December 2026, 20:33–20:51 UTC)

FG062 now crosses the axes that interact instead of adding single witnesses. The proposed row hash is **`4bd2d49b244b4af9`**. FG1/FG-C1 and FG2/FG-C1 each require RB111 and RB112 on this hash. Only FG062's acceptance field and its evidence note changed. The fixture, oracle B, draw generator, admission rule and the eight admitted draws are unchanged. All 59 figures that RB94 reproduced therefore still hold. The round 3 fixture printout from the copied probe matches round 3 byte for byte. [FG062](figcraft.tsv#L58), [gate manifest](gates-figcraft.tsv), [RB93](../RB93-fg-review.md), [RB94](../RB94-fg-review.md).

### RB93 and RB94 findings

| Finding | Round 4 closure | Measured discriminator (case 1 unless named) |
|---|---|---|
| RB93 decisive 1: anchor 0 saturates at min(r × u₀, 0.1) below r = 0.2 | Seed classes per anchor crossed with the randomness net and guest widths (X71 crossed guest inputs) | Seed 15 (u₀ 0.964057319), I1 r 0.15: x −310.860111 expected, −304.308000 seen. Fails on 8 of 8 draws. |
| RB93 decisive 2: main S snapped from (8, 12) to 8 | Length net at 2 units in a strength-2 covering array (X71 length net) | S 10: I1 x −403.847318 expected, −404.629726 seen. Fails on 8 of 8. |
| RB93: reverse replay of commuting pending writes | Repeated-key lists [seed Q, seed Q+1] and [seed Q, randomness, seed Q+1] | Peer 8 relayed first, Q holds 9 then 10: Q shows 10 (x −457.761033). Reverse replay shows 9 (−333.592615). Fails on 8 of 8. |
| RB93: confirmed data installed when one poll holds an echo and a relay | Every contiguous poll grouping, observed per poll | R seed 8 and Q seed 9 in one poll, Q r 1.6 pending: x −336.524123 expected, −333.592615 seen. Fails on 8 of 8. |
| RB93: clear copies the main value into a live cache | Parent change, compare and Undo in the continuing session at every override checkpoint, on its own branch | After clear, main r 1.925: x −421.150374 expected, −323.783734 seen. Fails on 8 of 8. |
| RB93: negative ties rounded toward zero | Already failed in round 3. The row now names it. | −62.0625 written as −62.062 instead of −62.063. |
| RB94 note 3: bit order of state `1100110` | Named in the row: main seed, main randomness, main S width, main gap, I1 randomness, I1 S size, P width, 1 for the walk value | RB94's inferred order is correct. |

RB94's note 4 also holds: gap is a drawn class, and case 1's gap 8 is only the fixture value.

### X71 section

**(a) History.** The pin exposes two history commands, `edit.undo` and `edit.redo`. Each takes scope `page` (default) or `file` and no step count (`crates/engine/src/cmd/edit.rs:126–151`, `session/undo.rs:153–200`, measured by grep at `plugins-figcraft@3edf3755897f`). `collab/src/client.rs:369–376` also has out-of-turn `undo_at` and `redo_at` for page-scoped steps on other pages. No command undoes several steps at once, so multi-step history is a sequence of single commands. The row now credits Undo and Redo in both scopes:

- Every fixed witness runs edit, Undo, Redo and Undo, with the first delivery compared after each.
- After the walk, the last step's author issues Undo, Undo, Redo, Redo and Undo, comparing after each. This ends at the state round 3 reached with one Undo, so the third value and admission rule are unchanged.
- The override suite issues Redo and Undo after every Undo.

Two history faults pass round 3 and fail round 4. One host restores the document on Redo but serves the cached picture of the Undo state. It fails on all 38 fixed witnesses of every draw (smallest change 0.596641 units, draw 1613). The other host's Redo reapplies the older of two undone steps. It fails by at least 29.860341 units (draw 1616). Out-of-turn page Undo needs steps on two pages and stays uncredited. History while a batch is pending also stays uncredited, because the client holds an Undo whose own edit is unconfirmed (`collab/src/client.rs:305–310`).

**(b) Axis pairs.** The 10 axes give 45 pairs. E means the product or a proven strength-2 covering array is enumerated, F means factorised by the checker, and U means declared uncredited in the row.

| Pair | | One-line argument |
|---|---|---|
| randomness × seed class | E | Guest design: all 41 × 144 = 5,904 pairs per draw. |
| randomness × anchor | E | A class is (anchor, bin), so the same 5,904 pairs cover every anchor. |
| randomness × width | E / U | Guest width: all 70 × 41 = 2,870 pairs. Host lengths with randomness beyond the design's realising lengths: U. |
| randomness × presence | E | X70 net on both targets: I1 has the override, I2 inherits. Override masks carry fixed values. |
| randomness × queue | U | Queue runs use r 1.6 and the drawn walk value only. |
| randomness × poll grouping | U | Same values as the queue. |
| randomness × history | E / U | E at endpoints 0 and 2, walk, third and override values. U for other values. |
| randomness × sink | E | X70 net on all six sinks. |
| randomness × SVG sign/parity | F | Tie operands are layout translations (padding + S + gap). Randomness moves only local coordinates, and admission (6) keeps those off ties. |
| seed class × anchor | E | All 144 classes. |
| seed class × width | E | Guest design: all 70 × 144 = 10,080 pairs. |
| seed class × presence | E | Each design row compares M (main), I1 (override present) and I2 (absent). |
| seed class × queue | U | Fixed seeds 7, 8, 9, 10 and drawn seeds only. |
| seed class × poll grouping | U | Same seeds. |
| seed class × history | U | Endpoint, walk and third seeds only. |
| seed class × sink | E | Each seed of L runs from case 1 at I1 r 0.15 on all six sinks. The guest side is also F: every sink gets the same request bytes, bound by SHA-256. |
| seed class × SVG sign/parity | F | As for randomness: tie operands do not depend on the seed. |
| anchor × width | E | The (width, class) pairs include every anchor. |
| anchor × presence | E | Design rows compare all three placements. |
| anchor × queue | F | Queue writes are document fields. Every comparison checks all 27 points of each placement. |
| anchor × poll grouping | F | Same reason. |
| anchor × history | F | Same reason. |
| anchor × sink | F | Every sink comparison covers all 27 points. |
| anchor × SVG sign/parity | F | Translations are shared by all anchors. Local operands stay off ties by admission (6). |
| width × presence | E | The length array has I1 S absent as a 58th level, crossed with every other length. |
| width × queue | U | I1 S 64 and drawn width only. |
| width × poll grouping | U | Same values. |
| width × history | E / U | E at the width endpoints and ±1, ±2, ±3 steps. U elsewhere. |
| width × sink | E | Each of the 237 length levels runs once on all six sinks. |
| width × SVG sign/parity | E / U | E at case 9 gap 10.0625 and the case 10 frames. Other tie magnitudes are U (already declared). |
| presence × queue | E / U | Queued writes set I1 S from absent and replace I1 r. Clear inside a queue is U. |
| presence × poll grouping | E / U | As for the queue. |
| presence × history | E | All four masks × set, replace and clear × Undo and Redo. |
| presence × sink | E | The override suite runs on every sink. |
| presence × SVG sign/parity | F | The writer sees only the resolved transform. Which value resolves is checked by the presence suite. |
| queue × poll grouping | E | Every grouping × depth 1–3 × position × role × five key lists. |
| queue × history | U | History while a batch is pending. |
| queue × sink | E | Canvas and player at every poll. SVG, PNG and native snapshots while work is pending. |
| queue × SVG sign/parity | F | The writer formats the installed view. How the view was installed does not reach it. |
| poll grouping × history | U | Declared. |
| poll grouping × sink | E | First pictures at every poll boundary, and FG2 snapshots while work is pending. |
| poll grouping × SVG sign/parity | F | As for the queue. |
| history × sink | E | Fixed witnesses run Undo and Redo on every sink. |
| history × SVG sign/parity | F | Formatting does not depend on how the state was reached. Redo on the SVG sink is E (history × sink). |
| sink × SVG sign/parity | E | Only the SVG writer formats decimals. All four sign/parity cells and both neighbours run there. |

Triples beyond the guest design stay uncredited, and so do guest faults that read seed bits other than through u₀ to u₈.

### Seed classes (RB93's hard counterexample)

The guest sees the request. B reads the seed only through u_j for anchor j. A **seed class** is (j, k), with j in 0..8 and k in 0..15, holding every seed with u_j in [k/16, (k+1)/16), that is, top four bits of mix(s xor mix(j+1)) equal to k.

- **Finite.** There are 9 × 16 = 144 classes.
- **Reachable.** SplitMix64's finaliser is a bijection on 64-bit words. Its inverse is unmix(y) = unshift30(unshift27(unshift31(y) × 0x319642B2D24D8EC3) × 0x96DE1B173F119089) − 0x9E3779B97F4A7C15. The two odd constants are the inverses modulo 2⁶⁴ of 0x94D049BB133111EB and 0xBF58476D1CE4E5B9. unshiftk inverts z xor (z >> k). The probe checked mix(unmix(z)) = z and unmix(mix(z)) = z on 100,000 chained words. So s = unmix((k << 60) | t) xor mix(j+1) puts u_j in class k for any 60-bit t. With t = 0 this gives u_j = 15/16 exactly for k = 15 at every anchor.
- **How the runner draws one.** Start the stream at attempt seed xor 0x6A09E667F3BCC909. For j = 0..8, then k = 0..15: if no seed in L yet has u_j in class k, apply mix to the stream to get word v, and append unmix((k << 60) | (v >> 4)) xor mix(j+1). The list is drawn after freeze, never filtered, and recorded. The eight draws gave 42, 37, 41, 37, 40, 37, 37 and 37 seeds.

**Guest design.** Guest widths are 56 + 8i for i = 0..69 (56 to 608 units, the range of I1 and I2 over the credited lengths). Randomness levels are n/20. Row (i, m), for m < max(41, |L|), has I1 r (m mod 41)/20 and seed L[(m + i) mod |L|]. Width w is reached from case 1 with P = min(640, max(240, w + 72)), gap 8 and I1 S size P − 32 − w, moving any excess over 120 or shortfall under 8 into the gap.

Exhaustive enumeration shows that every (width, randomness), (width, class) and (randomness, class) pair occurs. The general argument: for fixed i, m runs over at least max(41, |L|) values, so all randomness levels and all of L appear. For fixed n, i runs over 70 ≥ |L| values, so (m + i) mod |L| covers L. The cost is 2,940 rows for draw 1613 and 2,870 for each other draw, 23,030 canvas plates in all.

**Length array.** Row (i, k), for i < 101 and k < 58, has P = 240 + 4i, main S 8 + 2(k mod 57), I1 S level (i + k) mod 58 (level 57 absent) and gap 2((i + 2k) mod 21). Exhaustive enumeration found all 19,457 level pairs over the four lengths in 5,858 rows. Every G is at least 56 units wide. The 237 single-level plates on six sinks make 1,422 sink checks.

### Probe results

The model reuses the round 2 and round 3 sources unchanged (SHA-256 `11e43a65…78213` and `68e7533b…f2b6d`). It adds `round4.rs`. "Round 3" below means a superset of every state the round 3 row visits on that draw: the X70 net and supplements, case variants, all 128 lattice states with third values and reseeds, fixed witnesses, covering steps, queue documents and override documents (95,222 states plus rows in all). Passing that superset implies passing round 3.

| Wrong implementation | Round 3 | Round 4 | Ablation that lets it pass on 8 of 8 draws |
|---|---:|---:|---|
| Anchor 0 saturation (RB93 decisive 1) | 8/8 pass | 8/8 fail | Seed classes replaced by seed 7 |
| Main S snap (8, 12) → 8 (RB93 decisive 2) | 8/8 pass | 8/8 fail | Length array removed |
| **New cross-axis fault:** anchor 4 displacement dropped when 0 < r < 0.2 and w > 540 | 8/8 pass | 8/8 fail | Guest width fixed at 408 (case 1) |
| Reverse replay of pending writes | 8/8 pass | 8/8 fail | Repeated-key lists removed |
| Confirmed data installed on a mixed poll | 8/8 pass | 8/8 fail | Poll groupings removed |
| Clear copies main into a live cache | 8/8 pass | 8/8 fail | Continuing-session parent change removed |
| Redo serves the cached Undo-state picture | passes (no Redo) | 8/8 fail | Redo removed |
| Redo reapplies the older undone step | passes (no Redo) | 8/8 fail | Multi-step sequence removed |
| Negative ties rounded toward zero | fails | fails | Case 10 tie cells removed |

The new cross-axis fault needs both axes. At seed 7, r 0.1 and width 552 (P 624), anchor 4 x should be −540.830663 units and becomes −551.235718. No modeled round 3 state combines 0 < r < 0.2 with a guest width above 540. Its small-randomness plates use widths 248 and 408, and its widest P witnesses keep r at least 0.2.

Each ablation lets only its own fault through. The other faults still fail on every draw. The reference passed every modeled state, all 23,030 design rows and all 5,858 length rows on all eight draws. It also passed 19,584 queue views with all groupings and repeated keys (2,432 single-message views, as in round 3), and 160 live-clear checks. In every draw, 8 to 17 class seeds at I1 r 0.15 expose the saturation on I1, which appears on all six sinks.

The inherited catalogues ran unchanged from the copy. Round 2 rejected all 22 historical wrong implementations, and round 3 rejected 154 of 154 on 1,232 of 1,232 runs. Both outputs match P16c's files line for line, apart from timing.

### Draw generator and admitted draws (replayable from this file)

**Generator.** Attempt seeds are 1613 + index for index 0..7. For each, `Rng` state x starts at the attempt seed. `next()` sets x = x + 1 and returns mix(x × 0xD1B54A32D192ED03), with wrapping arithmetic. `micro(lo, hi)` returns lo + (next() mod (round((hi − lo) × 10⁶) + 1)) / 10⁶. `below(n)` returns next() mod n. One try draws, in this order:

1. Baseline: seed = next(), main r micro(0.2, 0.95), main S micro(24, 80), gap micro(4, 30), I1 r micro(1.2, 1.9), no I1 S override, P micro(300, 560).
2. Walk then third seed, two next() calls.
3. Walk then third for main r (0.2, 1.9), main S (16, 100), gap (0, 40), I1 r (0.2, 1.9), I1 S override (16, 100) and P (240, 640), each pair drawn walk first.
4. Order: start from 0..6 in class-list order. For i = 6 down to 1, swap position i with below(i + 1).
5. Origins: for each class in list order, remote if below(2) = 1.

A rejected try draws again from the same stream. The tries counter is the attempt's count of tries.

**Admission, in order** ("visible" means a change above 2e-3 units and at least 0.5 units over M, I1 and I2 on the canvas, and over I1 and I2 on the player):

1. Between 2 and 5 remote origins.
2. Baseline, walk and third pairwise distinct per class: seeds unequal, lengths at least 1 unit apart, randomness at least 0.05 apart.
3. Both I1 S override values at least 1 unit from each main S value.
4. Baseline and walk/third randomness at least 1e-5 from binary16 and 0.001 from the 0.01 grid.
5. Rounding the baseline randomness to binary16 or the 0.01 grid changes B by more than 2e-3, both together and for each class alone on the player.
6. An I1 radius factor below −0.05 at baseline.
7. Among baseline I1 and I2 SVG operands, some thousandths fraction lies in [0.6, 0.9], some local and translation pair rounds differently split than summed, and no operand lies within 1e-6 units of a tie.
8. Some local coordinate lies 0.0025 to 0.005 from the 0.01 grid.
9. All values are finite.
10. In all 128 states, every G is at least 24 units wide, the reseed is visible and every one-class transition is visible.
11. Every fixed witness from the baseline is visible.
12. Every covering-array step stays in range, keeps G at least 24 wide and is visible.
13. The three seed pairs are visible on the canvas.
14. The Undo and third steps are visible.
15. Every return step is visible.

**Admitted draws.** The walk order lists class(origin), L = local, R = remote. Values are exact at 10⁻⁶. All eight draws are unchanged from round 3.

| Draw (tries) | Class | Base | Walk | Third |
|---|---|---|---|---|
| 1613 (16) | main seed | 0x35b6de1131894bfa | 0x74e993a298166d86 | 0x8030affe54aef744 |
| | main r · main S · gap | 0.575513 · 44.732006 · 12.693365 | 1.074468 · 92.725103 · 4.775810 | 1.407208 · 32.147292 · 18.853882 |
| | I1 r · I1 S · P | 1.881654 · none · 523.185190 | 1.108745 · 67.525905 · 365.780842 | 1.588593 · 57.283532 · 428.601214 |
| | order | I1 r(L), seed(L), I1 S(R), main r(R), gap(R), P(L), main S(R) | | |
| 1614 (14) | main seed | 0x93e1b3be40a693de | 0x3e69f5002718fa2b | 0x02e8c20a90d9a8d0 |
| | main r · main S · gap | 0.793331 · 74.053146 · 5.752111 | 1.768309 · 50.395639 · 17.564576 | 1.131605 · 35.037804 · 36.137055 |
| | I1 r · I1 S · P | 1.431497 · none · 455.311536 | 0.964451 · 63.477321 · 339.728896 | 0.811980 · 93.673682 · 594.880519 |
| | order | main r(L), I1 r(R), main S(R), I1 S(L), seed(R), gap(L), P(R) | | |
| 1615 (67) | main seed | 0x94c43c724aea9867 | 0xfb723689a7818626 | 0x7a17ea01884a69c0 |
| | main r · main S · gap | 0.923064 · 43.139003 · 19.735233 | 0.492145 · 27.885205 · 5.783282 | 0.583945 · 38.975114 · 35.869333 |
| | I1 r · I1 S · P | 1.448728 · none · 555.568678 | 0.433121 · 76.522747 · 634.910948 | 1.138908 · 82.430660 · 459.895983 |
| | order | I1 r(L), seed(L), main S(R), gap(L), P(L), I1 S(R), main r(R) | | |
| 1616 (12) | main seed | 0x130a73316af64716 | 0xe707f6be1181571b | 0xa3535dd15b1ff4f4 |
| | main r · main S · gap | 0.822440 · 48.696418 · 28.696273 | 1.097470 · 36.587144 · 31.044602 | 1.217879 · 69.434400 · 38.379994 |
| | I1 r · I1 S · P | 1.772892 · none · 519.873587 | 0.623502 · 52.987754 · 485.972938 | 1.057447 · 46.195970 · 351.879792 |
| | order | main r(L), main S(L), seed(L), I1 S(R), gap(L), I1 r(L), P(R) | | |
| 1617 (17) | main seed | 0x9f39a0e87ed7a20c | 0xc45878cc63772c6c | 0x5d0b9e91d837b651 |
| | main r · main S · gap | 0.284647 · 67.395191 · 13.576937 | 1.884917 · 22.902326 · 19.390126 | 1.308250 · 30.092647 · 3.348257 |
| | I1 r · I1 S · P | 1.897038 · none · 544.313196 | 0.885800 · 49.148389 · 610.249945 | 0.233558 · 79.296526 · 335.951091 |
| | order | main S(L), main r(L), seed(R), P(R), gap(L), I1 S(L), I1 r(L) | | |
| 1618 (4) | main seed | 0x63249c454f78d6a5 | 0x0583b651712423a0 | 0x98556377b609fa3e |
| | main r · main S · gap | 0.586148 · 76.726891 · 29.904161 | 1.673679 · 21.028228 · 19.860587 | 0.828402 · 51.927038 · 38.633683 |
| | I1 r · I1 S · P | 1.561879 · none · 330.312216 | 1.453553 · 82.748948 · 465.845996 | 0.963966 · 22.479682 · 438.241191 |
| | order | main S(R), seed(R), P(R), main r(R), I1 r(L), I1 S(L), gap(R) | | |
| 1619 (9) | main seed | 0x333739fd3043ef66 | 0x70a5432a3424b71e | 0x0389b2739a624c79 |
| | main r · main S · gap | 0.581519 · 74.811263 · 9.252683 | 1.014771 · 69.011617 · 5.447266 | 0.411822 · 22.454673 · 3.226345 |
| | I1 r · I1 S · P | 1.632896 · none · 488.974844 | 0.774119 · 83.850833 · 626.090075 | 1.126039 · 87.091509 · 431.525965 |
| | order | main S(R), seed(L), I1 S(L), gap(R), P(R), main r(R), I1 r(R) | | |
| 1620 (8) | main seed | 0xec9ede113cc48663 | 0xa832a16352b5ddd1 | 0xadc0058326040435 |
| | main r · main S · gap | 0.727798 · 78.368663 · 4.127048 | 1.117002 · 52.083343 · 9.953930 | 1.316097 · 41.485379 · 20.656766 |
| | I1 r · I1 S · P | 1.632880 · none · 502.316296 | 0.903778 · 96.321889 · 575.286641 | 1.518115 · 90.873482 · 442.524388 |
| | order | P(L), main S(L), I1 S(L), I1 r(L), seed(R), gap(R), main r(R) | | |


The X70 supplemental randomness values for these draws are in the Round 3 table below. Their generator is specified in the row.

**Class seed lists** (hex, in list order, from `p16d r4-seeds`):

```
1613 (42): 288a9a2713ae06af 8b5c18bf3c2eb4cf 7f522f7694c4f6f0 afd09b0caf578dd4 4ecbadd80d18a41c d2b20ef239f75a56 115d617c88a46e55 91defe7856c1727c 4165543533335193 106053cfbc5b4b10 cb09ba84e28b5fe5 8185ac7b63c49c94 e7da84d5a68fb209 7b109128690c2f72 6a8dfb30f79d7bdf 800c184d0477393a 6929ed51d8be3b7c aaec99885771f150 79410d60c4d54a2c 8c563153ec6a9e8b 222128dff849b779 46f5cb365b2dc2aa 2ec4cc792323c43a b7f93832bbd46cf7 d24e700d595aaacc e2a8ae6c550ffc5a 455c39c1deb83216 a857e7ccd730709c b5b446ab26c244f0 4d0277f5b8985426 225d095fdd80d2b4 2f9614ed02b985c9 f328bde7c93623ff a85738cf281cdffc 288b92cfb291ffe7 7d0c759647049262 1d3582d08bdb3db0 750ef996cf8f6382 923b537d620693ba e08da77e40167a86 c7591eff875a4914 eca7864a54e5282d
1614 (37): 1db9e1b209676454 8172da3d6a5123bc f179901a014ce26e d446fc572af915d6 d5fda29ea0a802f5 fb05751cbdeb982e fcb3d187bf5e9182 08921ba5cbc4ce3c 9264e26d5f2fecca 33dff8b5e909a7a7 2f6b2d6ecc13f8d7 e1d0f60155c4501c 3721c7c3d79bab7f b9b2e10dbc5b84c8 07bb9ba0e806066a dad8b8be693d729e 995fec654e7bb29c b18cb42dfbf56f74 664ad4d2791a4dbf 98675b600b8fc9af a69928e2633f599d edb4af4d5cf13c5f f1149a31db97fce8 a397e40acfb57199 258a94b5bb3fc795 51110f3961c41658 6f3035d43b77a311 f692e77ab1ed6520 a400d570b514b129 d6cdb49e6d480081 a7a98c66a5bc014a b952c767e283914b 58a104778711aed0 83a6b8c67d3a2c18 c70354d1019e6dad a098026954d3f2bc 48de42a54ae26ef2
1615 (41): ecb20e06aa803777 4b8f0beffc4ec2db 1339208ad1b92571 23579f9d4410be2f 64e99982d3749637 1c2720b4cac7d84d 76cc57956781f912 5b6e6d65b0086e4d 998110723a667bb6 8e97b23103898eaa 065ff45528d865c4 5e1faefc132a7aa6 ef1f578f4a003ad4 5f4f761d6915eac5 8ed4781fec57ab52 04e55eb0145a36f1 5823b48051e65dd9 839e92851007af55 33a5985bb7790bb9 faab0e7ac0b33d8a 4035d5ba5424e909 e15bd2037d4fa8b5 bf1ea481c931ba7d 63e002ad4a9b17d2 79656eb531a0454e b7791894c382ad5e fd21f4e8b74c35f0 9cc59952d76e2276 7958597d70163a47 7ba5ec79755714e4 b0fb5a704e49e10e 4d5bd6bb0f4d659b 62d319e13bc7d36a 7c5f54a2f9389622 3e7273a6c6f0709a 82fff4d06376cdec 37164c5e5906385b 4adf334210dc37b5 fc510b8d728f8276 891d1335e798ffa8 f8f76776abd4c73a
1616 (37): 39852c465364b449 27839cb442128ba6 397173b41f28761a a6d6d79a73b4cdb5 fc97b341da620c79 cc2f35ea64cd2d25 61f868862128b3fe 5e9552021a98ddeb 3543002603fd357c 166058b37d23b737 781931bd76e02c60 da661b1ba400eb89 f0bd358ea910445b e957a4e7f25425a0 a86b61b5d445d76d c659280c1efde0cd 42161c2b1dcf782c 85c16575af67d207 3ab5f79813c08cd8 622d6da259766996 9cc01acc492a1182 8102697a7bd009cd 160ce67443840e17 6b2527681c8b2485 103146ab5fbf98b5 62cf8be4c175210b b9863c81f2a89ef7 8810fee3f40b7eed 47d6cc9006714dc2 6f7544b8866cf7b8 59089fe5fd3bab30 b85e37da788819f0 26f8d4b59857b824 b6a695857ec9bf87 adfff1b2014593a8 448b71415e8c4b72 e1de450ffc79ade6
1617 (40): a007042166a211f9 c90fdc1a53c1eb45 4ee3ebac4632a700 9c17a1d4c33ca060 4b0ef2d826a77666 d4c207edebf2a293 be68a4f02e440249 1a345fd2cbeb690f 5a1294bdeb6d565a 1a226e36d4a6f86e 4bcd4e0e5bab8fa7 8fca023db27895b7 d09bed14e5f49b7b 7c5b585a51895749 5c85b58659316765 a3ca5d71e90ae14a 73151c016a8d29f3 968a00330bfc2603 d4919e304a867783 2f817a0ba158119b c7507ca5e8420f67 4a8827a55367f9ae bdea202024e7cea6 7eae3a5a26caa84e 280540f519db9869 fb1abb00d87bbe74 b28ef7a23f9439c3 a4867d8478e0362e 73a0178a8a3ef048 8800db7374ca4fe2 6a3282bed744c045 c182230907df2d9c baed0200603a7876 de07005afb199c07 ac8b04b690f517b7 d6f54811b11a3a76 ac5949c77ab43065 f95ac4455cba3be2 0e340ea3c00367a0 b1b28ff63dc99e76
1618 (37): 6955abff1252b87e e5a97594e4682b1f 8df3fdf169e79e43 771e04e4308923d4 390de0e0457616ed 846772e47938677c 3c4b759ac2762db5 671478496a4dc189 b7a20139356a4f70 b4faa1ac7b80c58f ac04f7dd6390a10f 5332af599b11b453 4979a1cfb2d16337 fedb2a294fbcfbb7 c1d2d89b0a52bc27 6cbf593e7d35df70 2cfee1ba2881ff77 86a3d501bf513c2f 9b8292796aaa2390 f74a099473a4eb58 37488b5f3a5e144b 5b5cb62556082584 522d3ae3a8301048 3c2a9a6d6dd423d4 6b82da2b7ec14946 643dc127687ae8a9 7ccca10aa0d54180 65c1015355828135 c93b6973f0b4741c 248af31474e1acff a2be1f91a055308d ac44f69bc347af5b b5f4ca89fb87838e 8b059708a84f2faf f565552a208d063a 09b7f7279ebbccab 55eb1c2513dd57ef
1619 (37): 5859de82f31e7e2f 93cfd3e42625e2d8 001d574100c9a0b0 003814a9256bc729 afc4d4ceff982dc1 51c70ac1790ef811 6e93a433c00053e0 7ff6f8311a57c05f 215d3cce05846092 a8635602a0171a04 9e943425d540e2be e00e4e8780e788fc ce2485218c59cb3e 263c5b5d101241a3 4b3ab1e0f0a5f17a dc28588cf76ccd9e 19b71e3f6a6ec147 c42de1fe93497857 7277ef9765c407fa 38d855749213a62c 3228fab285d85650 0a380fb4529eb69b b2c6873dfbe3c7d6 99ae2eda7436535e 6eeb4421f8969066 074080f3d6ef4e86 d5e105708313a7b6 e2e0e7ee6417ae15 77b59c1503f642cc b31cdd2f477c61c6 11f99ef624bd4edb 0ca788f401fae2db e3ea4ea8af21c8be a2b64fe523e28812 6c9bfae5ac529476 03011a4849b230df 88fff5dbdde906d8
1620 (37): 6e40d622ad2398fa 6161ce0a335dad65 702a75d7f9e2cad2 9b5c65b1c731baa0 085bf4c291119a37 c3625ed23ef8c9ba 4f1e4afcdae9ba72 470f2083dfa98f18 6c366d66bf8245f9 91b5f933384efab4 c3540e8620e056f0 c2d7b8141e9f83be eb7eb4b7b0fae5d6 a7860faf4084d72f d568cd05803eb109 c8bad7abc0a672c7 f8ee785c1d190b2e 42c41de763d83711 e7ce8bc0e52671bb 960fd0f1b30b86d1 5e459cec5684b405 76ec144e6c96f964 899f0797ff8f60c0 440ba06c8d4362c4 203575f7b4c95325 ec566a5b27980cd2 4b1639a6cd1e6096 80722b5b0b464c9c 4573a46c7ca49155 cc34e5e4992fd545 62e97f28cedc6b59 d44b5b2cff80166f 8e696d40845ce772 bb5d91ac272c13cd 448e9d139ff38762 c81db689592fb171 6a78732aafefaa99

```

### Join and gate validation

- The study table has 100 rows plus a header. FG062 is the only row that differs from the installed table and from the committed round 3 copy. It has 12 columns.
- On a copy of `docs/system/plan/joins` and `gates` with the row and manifest installed, `xtask joins docs` passed. Its report differs from the installed report only in FigCraft seam totals: FG-02 61→62, FG-03 65→66, FG-04 68→69, FG-08 18→19 and FG-29 21→22, as in round 3. The figcraft study line is unchanged.
- `xtask seams <copy>/joins ..` reported 780 verified.
- `--gates figcraft` rejected the copy with no reviews present. It accepted one row per gate with two stand-ins that each held only `Verdict FG062: accept 4bd2d49b244b4af9`. It rejected a stand-in with the wrong hash. The stand-ins were deleted.
- `xtask joins docs --hash figcraft FG062` gives `4bd2d49b244b4af9` both on this folder and on the installed copy.
- The copied joins came from the working tree, which also held other writers' uncommitted EffectCraft and FilmCraft edits. They do not touch FigCraft.

**Reproduce** from `/home/ash/.cache/p16d-1213`:

```sh
TMPDIR="$PWD/tmp" rustc --edition 2024 -O probe/src/main.rs -o target/p16d
target/p16d r4-fixtures; target/p16d r4-all; target/p16d r4-seeds
target/p16d all; target/p16d fixtures
TMPDIR="$PWD/tmp" rustc --edition 2024 -O round2/probe/src/main.rs -o target/p16probe-r2; target/p16probe-r2 all
```

Probe SHA-256: `probe/src/round4.rs` `de642cc10eb71d26c80092690acb34da3d3fe2cfd10b4fb8144e4976a076d9d0`, `probe/src/main.rs` `5e2b2d5e6c308a17a6c78134291ab158f4e9aaf28fa18a0bbbacbbf5eaae21cd`. The round 4 run takes about 5 s, and round 3's about 8 s. [Round 4 results](/home/ash/.cache/p16d-1213/artifacts/round4-all.txt), [class seeds](/home/ash/.cache/p16d-1213/artifacts/class-seeds.txt), [hashes](/home/ash/.cache/p16d-1213/artifacts/sha256.txt).

### Verification limits

Everything here is a paper model. No FigCraft session, guest, live poll, history command, codec, renderer, archive or reader ran. The pin facts on history commands come from source reading only. The poll-grouping control assumes the runner can queue a group before one `live_poll`. A time-budget split is observed and reported, not prevented. Wall-clock splits stay uncredited under X70 (4). The design and length arrays add about 23,030 canvas plates and 5,858 length rows over the eight draws, plus 1,422 sink checks. X71r has not yet judged whether that cost is acceptable. Owner question 13 is still open for the randomness clear. The row stays `paper+converted`, and the two independent reviews are still owed.

---

## Round 3 (P16c, 13 December 2026 UTC)

FG062 now specifies checks for all four RB68 findings. The proposed row hash is **`b320f57723d16b25`**. FG1/FG-C1 and FG2/FG-C1 each require RB93 and RB94 on this hash. RB69 accepted the round 2 row and independently reproduced the nine admissions for draws 1613–1615. Its original cases, admits, walk draws and rejection checks still apply. The new fixtures branch from case 1 and restore it before the round 2 cases. [FG062](figcraft.tsv#L58), [gate manifest](gates-figcraft.tsv), [RB68](../RB68-fg-review.md), [RB69](../RB69-fg-review.md).

The task is to edit a component and see the resolved blobs in its instances, both pictures, exports and the reopened document. Source `plugins-figcraft@3edf3755897f` exposes native `vector.create` in `crates/engine/src/cmd/create.rs:107–111`. The proposed SDK slot is `vector.generator`, permission `none`. The host owns the native writes. The null is empty, inherited or stale G content after a legal edit, an unconfirmed edit lost on delivery, or a file showing such content. Placement records and the randomness override and clear still require the adapter and an answer to owner question 13. [FigCraft seams](../../../apps/figcraft.md), [generator operation](../../../kinds.md#vectorgenerator1), [question 13](../../README.md#open-questions-for-the-owner).

### RB68 findings and X70 coverage

| Axis | Deciding check | Remaining scope |
|---|---|---|
| Small positive randomness | Test `n/20` for `n = 0…40` separately on M and I1. Include 0.1 and 1.95 on each target. Preserve the old endpoint and author refusals. Two independent drawn millionth values cover the interior distribution without changing walk admission. I1 at 0.1 has anchor 0 x −296.452747 units. A zero shortcut gives −289.620000 units. | A band of width at most δ = 0.05 with no interior net point and an error within the comparator bounds are uncredited. |
| Multi-batch optimistic replay | For each queued role, interleave the other editor's seed write at every position around one, two or three queued edits. Run fixed and held versions, inspect all pending IDs and both live views, and compare first canvas and player delivery after each event. FG2 takes SVG, PNG and a native archive while the view is still pending. With B first at depth two, A's seed 9 and I1 randomness 1.6 give x −336.524123 units. Applying only the newest local batch gives seed 8 and x −330.145978. | More than two editors, depth above three, other key combinations, illegal reorder on an author link and repair payload variants are uncredited. |
| Override presence | Test all four presence masks of I1 randomness and S size, then set or replace each independently, clear each present key, and Undo each operation. Check all sinks and typed save, both fresh readers and the effect of changing the main in the enabled reopen. Clearing case 1 I1 randomness gives x −323.783734 units. A sticky override gives −392.111201. Undo in draw 1613 state `1100110` restores width 67.525905 units and x −249.457197. An incorrect clear gives −252.729252. | Seed overrides, overrides on I2, other native override groups, clear on an absent key and Redo are uncredited. |
| SVG ties | With case 1 gap 10.0625 units, the x translation 62.0625 writes as `62.063`. A separate generated-path fixture runs both signs and both retained-digit parities with a binary64 neighbor on each side. Compare the exact transform token, the full tree from independent inputs and both import notes lists. | Other tie magnitudes, scale and shear coefficients are uncredited. |
| PNG alpha and screen bytes | Separate the premultiplied CPU capture, exact straight encoded bytes and premultiplied reader bytes. Force a fractional PNG edge at width 482.25 units and test three exact byte operands at the encoder. Enumerate every legal per-channel byte pair and run 256 separately drawn four-channel tuples each for encode, read and managed screen input. | Other profiles, formats, raster seams, padding modes and device delivery are uncredited. |

**Two editors reach depth three.** Three normal command transactions can leave one author's client before any acknowledgement. `engine/src/sharing/live/sync.rs:41–75` sends the active document's changes. `collab/src/client.rs:272–296,436–475` appends and sends each ordinary edit while older batches remain pending. The server accepts valid changes based on earlier sequences and relays the accepted batch in server order at `collab/src/server.rs:703–721,841–883`. A peer confirmation rebuilds the optimistic view from every pending batch at `collab/src/client.rs:634–667,791–813`. The runner enqueues seed, randomness and S width as separate field writes on distinct nodes and preserves each author's FIFO. Native diff breaks document edits down by node and field at `collab/src/diff.rs:30–48`. Scripted LiveLinks already support one event per `live_poll` at `engine/src/collab_live_tests.rs:75–129`. Pending save uses the live document held by `FileSnapshot::of` and the existing `file.saveAs` data route at `engine/src/cmd/file/save.rs:65–107,224–240,458–466`. Export reads the live session document at `engine/src/cmd/file/export.rs:119–138`. Every source path in this section is under the pinned app's `crates/`.

**Existing consumer paths.** Case 1 makes the player's Actual viewport and one-device-pixel scale explicit. The canvas compares the live `Retained` full, reuse and partial branches at `render/src/retained.rs:310–330,380–424,705–757`. The player observes same-revision reuse and same-picture reuse across a revision at `ui-egui/src/present/actions.rs:454–482,509–552`. A rename on a far-away rectangle drives the latter without changing P. Canvas and player compare the final resolved managed paint input to sRGB `screen_pixels` at `ui-egui/src/canvas/render_worker.rs:131–148`. The egui pin `c4550042e06a` `crates/epaint/src/image.rs:128–141` passes each RGBA tuple to `crates/ecolor/src/color32.rs:118–124`, which copies the four codes. The row withholds credit for other cache tiers and spatial orientations. X69 requires the real producer and consumer, including actual damage and paint, exclusive sink custody and fresh reads. [X67–X70](../../README.md#decision-log), [runner contract](../RN2-runner-contract.md), [checklist](../MX3-x67-checklist.md).

**SVG source and measured precision.** `doc/src/props.rs:1323–1327` stores gap as binary64. `layout/src/lib.rs:115–121,276–282,704–733` places the second child at padding plus first fixed width plus gap for this fixture. The terms 12, 40 and 10.0625 are dyadic. Relative to P, export subtracts its dyadic world origin and composes the identity-linear transforms using kurbo `Affine`. The probe compiled pinned kurbo 0.13.1 and ran that composition. The input to `num` was `0x404f080000000000`, and its product by 1000 was exactly `0x40ee4dd000000000`. Actual export uses `svg/src/lib.rs:108–114,166–172,543,644,1393–1424`. The runner checks the operand bits before comparing the token. All 12 modeled serialization operands passed.

| Binary64 tie (units) | Predecessor | Tie | Successor |
|---:|---:|---:|---:|
| +62.0625 | `62.062` | `62.063` | `62.063` |
| +62.1875 | `62.187` | `62.188` | `62.188` |
| −62.0625 | `-62.063` | `-62.063` | `-62.062` |
| −62.1875 | `-62.188` | `-62.188` | `-62.187` |

The independent SVG starts from the frozen fixture, accepted edit sequence, expected bounds and B's local points. Providing the geometry this way avoids the origin shift of `vector.create` at `engine/src/cmd/create.rs:278–300,441–448`. The candidate and the pinned bypass each run through `import_svg_with_notes` at `svg/src/import.rs:796–800,819–830`. The wrapper at :791 returns the frame alone. The native reader reseed is `s + 1` modulo 2^64, including the fixed maximum. Package-absent substitution requires zero guest calls and has no executing backend.

**PNG source and measured edge.** `render/src/lib.rs:552–555` gives 965 × 512 at 2×. The standalone primitive used tiny-skia 0.12.0 with the three white frame rectangles on the exact case coordinates and antialiasing from `render/src/draw.rs:239–258`. Pixel (964,256), in the inter-instance gap, was premultiplied white `[128,128,128,128]`. The source arithmetic at `render/src/lib.rs:598–615,648–652,713–727` gives straight white code 255. `render/src/images.rs:206–211,564–580` returns premultiplied code 128. Writing code 128 directly returns 64, a 64-code difference. At alpha 2 straight codes 127 and 128 both read as 1. At alpha 6 straight codes 42 and 43 both read as 1, so the straight-byte check catches ties-to-even. The closed file still requires sRGB intent 0 and density 1. [Measured pinned primitives](/home/ash/.cache/p16c-1213/artifacts/pinned-primitives.txt).

### Probe results

The reference passed all eight draws. The unchanged round 2 probe rejected all 22 historical wrong implementations on every draw. The round 3 probe rejected 154 additional wrong implementations on every draw, 1,232 of 1,232 runs. Those include RB68's four primary faults. The positive model checked 2,432 queue views across 288 schedules, 384 override checkpoints before the reopen legs and 96 SVG operands. The conversion arithmetic covered 32,896 premultiplied input pairs and 65,536 straight input pairs, plus the recorded tuple plates. [Round 2 rerun](/home/ash/.cache/p16c-1213/artifacts/round2-all.txt), [round 3 results](/home/ash/.cache/p16c-1213/artifacts/round3-all.txt), [fixed coordinates](/home/ash/.cache/p16c-1213/artifacts/fixture.txt).

| Removed check in the model | Wrong implementations that passed on all eight draws |
|---|---:|
| Randomness net and its low/high and independent draw controls | 79. Small randomness treated as zero, plus 39 misplaced-band faults per target. |
| Independent optimistic view formula at all consumers | 13. Newest-only replay, plus each possible dropped slot at depths 1–3 for each queued role. The remaining file checks still require the writer to consume the installed view. |
| Optimistic SVG, PNG or native snapshot source, tested separately | 6 per writer. Each combination of queued role and exact local depth can read confirmed state. |
| Override presence, Undo and reopen suite | 24. Twelve transition or persistence faults for each property. |
| Signed SVG ties and adjacent inputs | 13. Ties-to-even, four sign/parity cases rounding toward zero and eight wrong-side neighbor samples. |
| Independent SVG tree or notes check, tested separately | 1 per check. Candidate-derived reference or discarded import notes. |
| Exact PNG straight samples | 2. Premultiplied bytes written unchanged and ties-to-even. |
| PNG reader alpha, PNG sRGB intent or screen RGBA bytes, tested separately | 1 per check. Lost alpha multiplication, intent 1 or a screen pack that emits straight bytes. |

In each of the 13 removals the reference still passed, and every mutant outside the removed check still failed on all eight draws. The random probes ran alongside the fixed controls. Admission never used a fault result. The plate-specific faults are killed by fixed values. Replay, native persistence, destination custody and retained consumer faults are historical controls for the future runner. The SVG and native model compares fields and geometry. Its file values stand for the actual bytes and readers.

### Replay evidence

The baseline, walk, third values, edit order, origins and request hashes for all eight draws match the byte-for-byte round 2 witness, SHA-256 `523162060b979ceab31bae37309084f691868840f0279cfa201a85cb553cfd86`. Draw 1613 has 448 reachable edges with minimum change 5.455081 units. RB69 independently obtained 0.596641 units over its 120 covering steps. Its replays of 1614 and 1615 also pass all nine admissions. [Inherited complete witness](/home/ash/.cache/p16c-1213/artifacts/round2-witness.txt), [RB69](../RB69-fg-review.md).

| Draw seed | Admitted on try | Additional M randomness | Additional I1 randomness |
|---:|---:|---:|---:|
| 1613 | 16 | 1.983574 | 1.487347 |
| 1614 | 14 | 0.287712 | 1.235435 |
| 1615 | 67 | 0.278540 | 1.163416 |
| 1616 | 12 | 1.924487 | 1.778285 |
| 1617 | 17 | 1.406608 | 1.889557 |
| 1618 | 4 | 1.189035 | 1.606771 |
| 1619 | 9 | 0.927999 | 1.145509 |
| 1620 | 8 | 1.733035 | 0.102747 |

The additional randomness file records all 16 binary64 values and each request hash using the inherited probe's stand-in package bytes. The conversion file records 24 plates of 256 RGBA tuples, with exact input bytes and SHA-256. [Randomness witness](/home/ash/.cache/p16c-1213/artifacts/additional-draws.txt), [conversion plates](/home/ash/.cache/p16c-1213/artifacts/additional-plates.txt).

Run from `/home/ash/.cache/p16c-1213` with the existing Rust toolchain and offline caches.

```sh
round2/target/release/p16probe all
TMPDIR="$PWD/tmp" rustc --edition 2024 -O probe/src/main.rs -o target/p16c
target/p16c all
target/p16c fixtures
target/p16c draws
target/p16c plates
target/p16c ablate-Replay
CARGO_HOME="$PWD/cargo-home" TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target/primitives" \
  cargo run --manifest-path pinned/Cargo.toml --offline -j 3
```

The copied round 2 source matches SHA-256 `11e43a65c26f34e6a0341fa3ffd13c5b7a152e38ef5518a4b78cd6a700878213`. [Round 3 model](/home/ash/.cache/p16c-1213/probe/src/round3.rs), [kurbo and tiny-skia probe](/home/ash/.cache/p16c-1213/pinned/src/main.rs).

### Join and gate validation

- The scratch FigCraft table has 100 rows. FG062 is the sole changed row and has 12 columns.
- `xtask joins docs <copy>/joins` passed. Its report differs from the installed report only in FigCraft seam totals FG-02 61→62, FG-03 65→66, FG-04 68→69, FG-08 18→19 and FG-29 21→22. The study totals match.
- `xtask seams <copy>/joins ..` verified all 780 seams.
- `xtask joins docs --gates figcraft <copy>/joins` rejected missing reviews and a mismatched hash. It accepted exactly one row for each gate with the two matching stand-ins. Each stand-in contained one verdict line. Both stand-ins were deleted.
- `tools/xtask/target/debug/xtask joins docs --hash figcraft FG062 docs/system/plan/work/P16-figcraft-gates` returned `b320f57723d16b25`. The hash from the scratch join matches. [Validation output](/home/ash/.cache/p16c-1213/artifacts/validation.txt).

### Verification limits

The probe ran the arithmetic, protocol and mutation models plus the pinned affine and raster primitives. Full FigCraft sessions, actual guest dispatch and cache custody, native SVG tree/import notes, the PNG codec, live delivery and native save/reopen are unverified. The plugin-bearing v2 format, per-key placement and override records, randomness range enforcement, retained node marking and X69 recorder still need implementation and live control runs. Case 1 and the signed fixtures must reproduce their observed writer operands through that runner. The row stays `paper+converted`, with the two independent reviews still owed.

---

## Round 2 (P16b, 13 December 2026, 19:31–19:50 UTC)

**Writer P16b (Opus High).** Proposal only, not committed. Only FG062 changed: [figcraft.tsv](figcraft.tsv) differs from the installed join in one row (2 diff lines). FG062's refusal, saved, acceptance and evidence cells changed. Its operations, scopes, seams, compute, comparison and status cells did not. [gates-figcraft.tsv](gates-figcraft.tsv) proposes **FG1/FG-C1** and **FG2/FG-C1** at hash **`10221cea8a4eb60c`**, reviews RB68-fg-review.md and RB69-fg-review.md. Round 1's hash `5bcbf5e5ba63c1a3` is replaced.

**Answer.** Yes. All five RB54 findings close as row text. Each new requirement is either a fixed value or an observation already named in X69 (`obs.file_fields@1` and the seven others at version 1). None needs a new runner observable. Every value RB55 recomputed is unchanged: the six case numbers, draw 1613's 448 transitions (smallest change 5.455081 units), the covering array and the typed refusal. Round 2 adds five things:

- two new fixed cases, the native reopen (6) and the two-client blind writes (8);
- one new held clause, the blind writes repeated with drawn seeds;
- a frozen `mix` with test vectors;
- two admission rules, (8) and (9);
- revised rules (2) and (6).

The row stays executable against plugins-figcraft `3edf3755897f`. Every symbol it cites exists at that pin, checked with `git --no-lazy-fetch show`. It still needs the adapter work listed under "Not verified".

### RB54 findings → deciding clause

| RB54 finding | Deciding clause in the round 2 row | Observable | Probe wrong (exits 1) |
|---|---|---|---|
| **1. No winner for concurrent edits.** | **Case 8.** Two writable Sessions join one Server through scripted LiveLinks (`crates/engine/src/collab_live_tests.rs:47-69,208-227`). A writes seed 9 and B writes seed 8 blind, and both echoes are withheld. With B ordered first, A must show 9 before and after B's confirmation, and everyone settles at 9. With A ordered first, B must show 8 until its own echo, and everyone settles at 8. **Held 1** repeats this with the drawn walk and third seeds in both orders, credited independently of the adjacency exclusion. **Held 2** gives the serial driver: one ordered Sync at a time through `live_poll` (`events.rs:171`); author, batch, server sequence, pending IDs, installed document and first consumer recorded before the next message; confirmations and repairs drained; both views and the server equal the expected state; Undo on the author only. | `obs.first_delivery@1`, `obs.handoff@1`, `obs.native_state@1` | `LatestOverPending`, `NoReplay` (the hard counterexample) |
| **2. SVG rounds local numbers and the translation separately; a fill-only writer passed.** | **Case 5.** The blob is written as a path in G's local space under `matrix(1 0 0 1 tx ty)`, and `num` rounds each operand on its own (`crates/svg/src/lib.rs:108,130,166-172,644`). I1 has translation 60 12 and local start 248.389,48, which composes to 308.389,60. The full ordered SVG tree must equal FigCraft's own export of the bypass scene with B as a native path. The tree covers viewport, groups, transforms, IDs, path commands and closure, fill paint and rule, stroke, clipping, masks, filters, visibility, order, opacity, blend and no extra node. `import_svg` must report no warnings. Admission (6) now runs on the serialized operands. New admission (8) requires an operand where num(c) + num(t) differs from num(c + t). | `obs.file_fields@1` | `SumRounding`, `FillOnly`, plus round 1's `SvgTruncate` |
| **3. pHYs at 5,669 px/m halves default placement.** | **Case 5.** The PNG must have exactly IHDR (960 × 512, depth 8, type 6, compression, filter and interlace 0), then sRGB intent 0, then one contiguous IDAT run, then a final IEND. Signature, lengths and CRCs must be valid. On reimport with no sizing arguments the file must be sRGB at density 1 and placed at 960 × 512 units (`crates/format/src/density.rs:6-20`). | `obs.file_fields@1` | `PhysWriter`, plus round 1's `PngNoSrgb` |
| **4. Explicit-override saver; fallback-only enabled reader; NativeReopen exempted from the hit check; guest run on NativeFallback.** | **Case 6.** The file must be the plugin-bearing v2 envelope with exact archive members and image index. Its complete typed document comes after native save preparation, with no repairs. I1's override set holds randomness 1.5 only, I2's override set is empty, and no seed override appears anywhere. The enabled reader must run cold wasm evaluation and serve a warm repeat hit in the same process. In a disposable enabled reopen, only M's seed changes to 8, and I1 and I2 must follow (case 2's numbers) while I1 keeps 1.5. The package-absent reader must make zero guest calls, emit an explicit substitution receipt and draw the stored fallback; it is exempt from the hit rule. **Held 2** saves every native state from the continuing live session and repeats the reseed with s + 1. | `obs.file_fields@1`, `obs.route_trace@1`, `obs.native_state@1` | `ExplicitOverrideSaver`, `FallbackOnlyEnabled`, plus round 1's `FallbackFromMain` |
| **5. Frozen fixture; live retained consumers; frozen mix; four invalid pairs; refusals counted as witnesses.** | **Case 1** freezes P height 256, padding 0, S 40 × 96, the instances at height 120, start alignment, no wrap, no size limits, all paints, clipping off, visibility and the canvas and player at one pixel per unit. **Case 5** freezes the export settings (`contentsOnly` and `includeBoundingBox` true, the three SVG options false). **Cases 2 and 4** and **held 2** keep one `Retained` (`retained.rs:296`) and one `Presenter` (`present.rs:320`) alive for the whole sink run. The runner observes node values, damage, texture selection and the first committed full-resolution picture, and tracks held previews separately. **Held 2** defines `mix` as SplitMix64 with three test vectors and u_0…u_8 for seed 7. **Case 7** and **held 2** test all four invalid target and value pairs at each editor: refusal at the author, no history, no outbound change, no dispatch and no store. Admission (2) counts only successful witnesses. New rule (9) keeps every small step inside the credited ranges. An I1 size step starts from the effective width, and its Undo clears the override. | `obs.first_delivery@1`, `obs.presented_frame@1`, `obs.delivered_plane@1`, `obs.compositor_branch@1`, `obs.handoff@1` | `StaleRetained`, `MainOnlyNegativeClamp` |

**RN1r.** Every bound observable must read an operand on the normal path. A host label is diagnostic only. The row says this once, in held 2, for all eight observables. The PNG and SVG field checks and the closed-file typed document are runner-side as written. The other seven depend on RN2's frozen recorder (RN1r §1), so FG1 credit waits for that recorder. This is the same status as every other X69 row.

### Probe (measured)

**Source.** `~/.cache/p16b-1213/probe/src/main.rs`:

- copied from the round 1 probe, which is unchanged in `~/.cache/p16-1213/`;
- 1,578 lines of dependency-free Rust with no comments;
- SHA-256 `11e43a65c26f34e6a0341fa3ffd13c5b7a152e38ef5518a4b78cd6a700878213`.

**Build.** `TMPDIR=~/.cache/p16b-1213/tmp CARGO_TARGET_DIR=~/.cache/p16b-1213/target cargo build --release --offline -j 3`. `p16probe selftest` passes the SHA-256 "abc" vector.

**What changed from round 1.** The model now covers:

- the SVG tree with operands rounded separately;
- the PNG chunk sequence and its reimport density (a port of `density_from_pixels_per_meter`);
- the typed native records with per-instance override sets;
- a fresh reader process per native check, with cold, warm and reseed reads;
- fallback drawn from the live session's save, with no guest call;
- one retained picture per placement on the canvas and player, kept across the run;
- all four refusal pairs, checked for no state, history or depth change;
- a two-client last-writer-wins model, checked at every delivery.

**`p16probe all` exits 0** (`all.txt`, SHA-256 `7a638755…556cc7`):

- the reference passes all 8 draws, with 20,592 compared steps, 60,431 warm hits and 1,345 misses;
- each of the **22** wrong implementations fails all 8 draws.

`p16probe <name>` exits 1 for each of the nine new names below and 0 for `reference`.

| New wrong implementation | First failure on draw 1613 |
|---|---|
| `LatestOverPending`: installs the latest received value over a pending edit, then recovers at the echo | Fixed blind writes, B first. After server sequence 1, A shows seed 8 instead of 9. I1's anchor 0 x is −327.613104 instead of −333.592615 units. |
| `NoReplay` (hard counterexample): as above, but takes its own echo as acknowledgement only | Same first failure. With per-delivery checks ablated it still fails at settle in **both** orders: A settles at 8 with B first, and B settles at 9 with A first (`settled-only.txt`). |
| `SumRounding`: bakes the translation into the coordinates and rounds the sum | SVG first delivery: `transform matrix(1 0 0 1 0 0)` instead of `69.425 12`. On draw 1613, 10 of 54 I1 operands and 13 of 54 I2 operands round differently split than summed. Example: local 243.851233336 + 69.425371 gives 313.276 split and 313.277 summed. |
| `FillOnly`: right coordinates, wrong fill colour | SVG first delivery: fill `#e8731a` instead of `#1a73e8` |
| `PhysWriter`: adds pHYs 5669 5669 1 | PNG first delivery: an extra chunk. The reimport is placed at 523.5 × 256 instead of 1047 × 512 on this draw, and at 480 × 256 instead of 960 × 512 at case 5. |
| `ExplicitOverrideSaver`: saves each instance's effective seed and randomness as overrides | NativeReopen first delivery: the typed record has `i1_seed: Some(..)`. With field checks ablated, the disposable reseed still fails it, off by 173.70 units. |
| `FallbackOnlyEnabled`: the enabled reader draws the stored fallback | NativeReopen first delivery: route `cold wasm false`. With field checks ablated, the reseed fails it, off by 173.70. |
| `StaleRetained`: marks only M's owner node on main seed and randomness edits | Canvas, fixed main seed 0 (local): off by 162.76 |
| `MainOnlyNegativeClamp`: refuses −0.25 on M but stores I1's −0.25 as 0 | The fourth refusal pair stores a value |

All 13 round 1 wrong implementations still fail all 8 draws, with the same first failures (`all.txt`).

**Ablations.** `P16B_ABLATE=<name> p16probe all` removes one clause. Each removal lets exactly the expected wrong implementation pass. Every other wrong one still fails all 8 draws, and the reference still passes, except where noted.

| Ablation | Removed clause | Now passes |
|---|---|---|
| `settled` | Per-delivery view check in cases 8 and held 1 | `LatestOverPending`. `NoReplay` still fails in both orders. |
| `fresh` | One `Retained` and one `Presenter` alive across the run | `StaleRetained`. RB54's "a fresh player per comparison hides that defect" is reproduced. |
| `three-refusals` | Fourth invalid pair (I1, −0.25) | `MainOnlyNegativeClamp` |
| `numbers-svg` | Full SVG tree | `FillOnly` |
| `header-png` | Chunk sequence and reimport density (IHDR and sRGB only, as in round 1) | `PhysWriter` |
| `native-geometry` | Typed document, route and reseed (geometry only) | `ExplicitOverrideSaver`, `FallbackOnlyEnabled` |
| `native-fields-only`, `native-edit-only` | Either the reseed or the typed document and route | Nothing. Each of the two native wrongs is caught twice, independently. |
| `sum-reference` | Round 1's sum-rounded SVG reference | **The reference fails all 8 draws.** RB54's "a correct writer fails" is reproduced, and admission (8) guarantees a split-rounding witness on every draw. |

**Walk-only** (`P16_WALK_ONLY=1`, `walkonly.txt`): `PlayerLag`, as in round 1, and `MainOnlyNegativeClamp` pass. All 20 others fail all 8 draws. The refusals are fixed witnesses, which is why the fixed refusal set is required.

**Draws.** Six of the eight baselines are the round 1 baselines: draw seeds 1613 and 1616–1620, admitted after 16, 12, 17, 4, 9 and 8 tries. The new rules rejected round 1's draws for seeds 1614 and 1615. They are redrawn after 14 and 67 tries instead of 8 and 8. In 2,000 sampled raw draws, rule (8) was the first rejection reason 8 times and rule (9) 15 times. `witness.txt` (SHA-256 `52316206…dcfd86`) lists every drawn value, every baseline request hash and the split-rounding count per placement. Rule (8) held on every draw: on draw 1619, I1 has 0 split-rounding operands and I2 has 2.

**Fixed values** (`fixture.txt`, SHA-256 `3a8eb2b8…a7a4b1`):

- `mix` vectors: mix(0) = `0xe220a8397b1dcdaf`, mix(1) = `0x910a2dec89025cc1`, mix(7) = `0x63cbe1e459320dd7`.
- u_j for seed 7: 0.465192451, 0.107775733, 0.908213199, 0.263163697, 0.557207501, 0.168960066, 0.227477799, 0.809739497, 0.524069486.
- I1 anchor 0 x: −392.111201 at seed 7, −327.613104 at seed 8, −333.592615 at seed 9 (RB54's numbers).
- I1 with randomness 0: anchor 0 x = −289.62.
- Case 5 SVG: I1 translation (60, 12), raw local (248.388799278, 48), written (248.389, 48).

### Validation (measured, 19:41–19:43 UTC)

The installed `docs/system/plan/joins` and `gates` were copied to `~/.cache/p16b-1213/plan/`, with this row and manifest installed in the copy. The prebuilt `tools/xtask/target/debug/xtask` was used and not rebuilt.

- **`joins docs <copy>/joins`.**
  - Exits 1 with no manifest ("converted rows need a gate manifest naming them").
  - Exits 0 once the manifest is installed.
  - Its report differs from the installed joins only in five FigCraft seam lines: FG-02 61→62, FG-03 65→66, FG-04 68→69, FG-08 18→19 and FG-29 21→22. These are round 1's changes, since round 2 changes no seam. The figcraft summary line is unchanged.
- **`--hash figcraft FG062`** prints `10221cea8a4eb60c`, for the copy and for this folder.
- **`--gates figcraft`.**
  - Exits 1 with no reviews ("No such file").
  - Exits 0 with two stand-ins in `<copy>/work/` holding `Verdict FG062: accept 10221cea8a4eb60c` (FG1/FG-C1 1, FG2/FG-C1 1).
  - Exits 1 when one stand-in holds a one-digit-changed hash ("does not accept").
  - The stand-ins were deleted.
- **`seams <copy>/joins ..`** prints `seams 780 verified`.

### MX1 classes (round 2 changes in bold)

| MX1 class | Closed by | Residual |
|---|---|---|
| Known fixtures admit a lookup | Held draws, 8 per run, replayed from recorded values. **Held 1 draws the blind-write seeds.** | A lookup of cases 1–8 still fails the draws |
| Key omits a dependency | Closed list of 7 classes plus origin, on every sink | Held inputs stay uncredited |
| Partial refresh or one direction | Steps of ±1 to ±3 from the baseline and 5 covering states. **Live `Retained` and `Presenter`, with first committed picture and repeat.** | Damage inside one anti-aliased band is not modelled |
| Undo counter collision | Undo after every witness, then Undo plus a third value. **Undo on the author only.** | Redo is not exercised |
| History boundaries or failed draft | **A refusal adds no history, outbound change or dispatch. Confirmations and repairs are drained before the next step.** | No failed-batch retry |
| Damaged hit hidden by the final mix | Consumed geometry is compared, not only pixels | — |
| Legal edit with no effect | Admission (1) and (2). **Refusals are excluded from (2).** | — |
| Value on the rounding grid | Admission (5)–(7). **(6) on serialized operands, and (8) split versus summed rounding.** | Errors below 1e-3 |
| Wrong arithmetic within tolerance | Tolerance 1e-3 against changes of at least 0.5 | Sub-tolerance arithmetic |
| Missing side, endpoint or boundary | Every endpoint is fixed. **All four invalid pairs. (9) keeps steps in range.** | Renderer tile seams |
| Declaration stands in for consumption | **Cold wasm in the fresh reader through `obs.route_trace@1`. Fallback with zero guest calls and a substitution receipt. Every hit followed to its cold producer.** | Seven observables wait for RN2's recorder |
| A guard ignores a field | **Typed refusal at the author on all four pairs. The typed document includes override absence.** | No writer refusal case |
| Wrong sink or missing positive run | Six sinks, each restored. **Two clients' canvas and player in cases 8 and held 1.** | Clipboard, PDF and other formats uncredited |
| Header or canonical field unchecked | **Full SVG tree. Exact PNG chunk sequence and reimport density. v2 envelope, members and complete typed document.** | Display P3 is held out |
| Operation outside the declared surface | Only `vector.generator` reading frame bounds | Override group and range refusal are adapter work |
| Obligations outside the row | **`mix`, its vectors, the fixture paints and sizes, and the export settings are now in the row.** | — |
| No replayable joint witness | `witness.txt` lists every value. **`mix` is defined in the row, not a stand-in.** | — |
| Ambiguous expectation or units | **Server-order last-writer-wins with pending replay, stated with expected views at each delivery** | The override rule waits on owner question 13 |
| Fixtures cannot separate algorithms | Admission separates the binary16, grid, clamp, truncation **and sum-rounding** variants | Other blob algorithms may coincide on some draws |

### Not verified (hypothesis)

- **Nothing ran in FigCraft.** No adapter, guest, live session, renderer, SVG import, PNG codec or native reopen ran. The probe models what each sink consumes or writes, and its two clients model last-writer-wins with pending replay as `crates/collab/src/client.rs:626-667` describes it. It is not the Room harness.
- **The SVG tree.** The probe's tokens stand for the tree. They are not FigCraft's writer output. The row compares against FigCraft's own export of the bypass scene, so it does not depend on the probe's token spelling.
- **Adapter work still needed.**
  - the `vector.generator` slot;
  - per-key placement records (FG-04);
  - an instance override set for placement parameters, which needs owner question 13, still open;
  - the typed range refusal;
  - node marking for record changes;
  - the v2 envelope writer (`crates/figcraft-format` writes v1 today, per RB54).
- **The runner.** Seven of the eight observables need RN2's recorder, and FG1 credit waits on it.
- **Blind writes.** The two blind writes to one property rely on `docs/system/persistence.md:1507-1514`: last-writer-wins applies only where the native policy permits ordering an independent blind replacement as one write. Question 13 stays open (`plan/README.md`).
- **Not re-derived.** I did not recompute RB55's covering-step minimum of 0.596641 units. Draw 1613's values are unchanged, and admission still requires at least 0.5 on every covering step.
- **Scope of the joins copy.** My joins copy was taken at 19:41. This proposal touches only figcraft.

---

## Round 1 (P16, 13 December 2026, 19:00–19:20 UTC; superseded by Round 2 where they differ)


**Writer P16 (Opus High), 13 December 2026, 19:00–19:20 UTC.** Proposal only, not committed. Only FG062 changed. Every other line of [figcraft.tsv](figcraft.tsv) equals the installed join (diff: 2 changed lines, one row). [gates-figcraft.tsv](gates-figcraft.tsv) proposes gates **FG1/FG-C1** (canvas and prototype player) and **FG2/FG-C1** (SVG, PNG and the native file), hash **`5bcbf5e5ba63c1a3`**, reviews RB54-fg-review.md and RB55-fg-review.md. FG-C1 is the rule this row defines for cached geometry on a collaborative, component-based host.

**Answer.** Yes. The template carries over in one round, with three FigCraft changes:

- The cached inputs are **resolved** inputs. They are a main component's values as each instance resolves them, plus the frame bounds that auto layout gives the generator.
- **Edit origin is an edit class.** Every walk step and every fixed witness runs once as a local command and once as a peer batch.
- **FigCraft's two host-owned caches compare document nodes**, not placement records. The adapter must turn every record change into a change of the owner node, and the row tests that on the canvas and in the player.

The probe passes the reference on all 8 draws. Each of 13 named wrong implementations, including both hard counterexamples, fails all 8 draws.

### Why FG062

FG062 is Blobs: a seeded closed organic shape (`vector.generator`, status `paper`, in the A1 sample). Per [kinds.md `vector.generator@1`](../../../kinds.md) it "may read the frame bounds it fills", so its output depends on layout. On FigCraft that frame can sit inside a main component, under auto layout, edited by two people. Every edit class the brief names therefore reaches one placement:

- main component edits;
- instance overrides;
- the instance's own size;
- remote edits.

Rejected candidates:

- **FG107 (warp).** A command that writes a new native path once (saved "New native path, original unchanged"). The host caches no plugin output.
- **FG043 (connector).** A command too. For `element.object` connectors, the host re-evaluates the anchored geometry "with no entry call" ([apps/figcraft.md §4](../../../apps/figcraft.md)). No plugin result is cached there either.
- **FG061 (text on path).** It needs `missing:text.path`.
- **FG065 (raster generator).** It would duplicate the pixel template without the layout dependency.

### What the source says (plugins-figcraft `3edf3755897f`)

All rows are **source**. E, R, S and U stand for `crates/engine/src`, `crates/render/src`, `crates/svg/src` and `crates/ui-egui/src`.

| Fact | Where |
|---|---|
| Instance layers are real nodes copied from the main. Each copy records its `source` and its override groups. When a main changes, every instance is rebuilt and its overrides are re-applied. The override groups include `size`, `padding`, `gap` and `resizing`. An instance's own resizing is its own. Plugin parameters have **no** override group today. | E/assets/components.rs:1–34 |
| Main-to-instance propagation runs in `sync_after_edit`, called by `normalize` after every local command. | E/assets/components/patch.rs:17. E/derived.rs:29,97 |
| A peer's batch enters through `client.receive(m, &EngineRecompute)`, which runs `normalize`. It is then installed by `apply_remote`, which swaps the whole document, bumps `revision` and leaves undo history alone. No command runs, so the command path (`guard::run`, `normalize_edit`) and its events are skipped. | E/sharing/live/sync.rs:281,316. E/sharing/collab.rs:17–23. E/sharing/live/events.rs:109–129. E/session/exec.rs:174–194 |
| In a live session Undo is per user (`client.undo`). `collab.diff` refuses "undo" because of that. | E/sharing/live/sync.rs:159. E/sharing/collab.rs:39–41 |
| The canvas keeps its last image. It redraws only the areas of nodes for which `doc.changed_ids(&last.doc)` reports a change, and a page-level change forces a full redraw. The comparison is between nodes. | R/retained.rs:1–7,296,478–499,705 |
| The prototype player works on its own copy of the document and copies the editor's document whenever it changes. It keeps a whole-frame texture while `same_picture` holds. `same_picture` compares variables, styles, profile, images, ancestors and subtree **nodes**. A responsive prototype re-runs layout on the player's copy. | U/present.rs:1–16,146–159. U/present/actions.rs:509–535. E/cmd/proto.rs:314 |
| Auto layout gives fill children the remaining main-axis space. | crates/layout/src/lib.rs:501–525,674 |
| File export projects `for_export` and dispatches by format. SVG writes `width`, `height` and `viewBox` from the export bounds. Numbers are rounded half away from zero to 0.001 by `num`. The importer is `import_svg`. | E/cmd/file.rs:393–399. S/lib.rs:108,1429–1431. S/import.rs:791 |
| A PNG export renders `area_pixels` = ceil(side × scale − 1e-6). An sRGB document gets an `sRGB` chunk with intent 0 right after IHDR. Display P3 gets `iCCP` and `cICP` instead. | R/lib.rs:552,689,727 |
| Native save and load go through `save_bytes_with_versions` and `load_bytes_with_versions`. | crates/format/src/lib.rs:578,618 |

**Consequence (source → hypothesis).** Two caches can go stale. The adapter's plugin result cache is the obvious one. FigCraft's host-owned caches are the second, because placements live "in a typed extension section of the native document keyed by document-local owner node" ([apps/figcraft.md §6](../../../apps/figcraft.md)). A seed edit, or a randomness override, that changes only the record changes no node. `changed_ids` and `same_picture` would then reuse the old picture. This is the FigCraft form of CV8's host-owned cache. The row catches it on the canvas and player sinks (wrong 4 below).

### The four decisions the brief asked for

1. **Remote edits are an edit class.** Every walk step carries a drawn origin: the local editor or a second editor in the same live session, with at least two of each. Every fixed witness runs once from each origin. A peer edit arrives through `Client::receive` and `apply_remote`, which skips the command path. A cache refreshed only by local commands therefore serves the old blob (hard counterexample 2, wrong 2).
2. **Main edits and instance overrides are separate classes.**
   - Four main component edits (seed, randomness, S width, gap) reach every instance that does not override them.
   - Two instance overrides on I1 (randomness, S size) reach I1 only.
   - P's width is the instances' own size.
   - I1 overrides randomness at baseline but not S size. A main S-width edit therefore reaches I1 until the S-size override is set, and again after it is undone.
   - I2 never overrides anything, so every main edit is visible through I2.
3. **Sinks.** Six are credited:
   - the canvas (`Retained::render`);
   - the prototype player (own copy, responsive off);
   - SVG export;
   - PNG export;
   - the native file reopened in a fresh process with the package (re-evaluation);
   - the native file reopened without the package (saved fallback).

   Each is restored and walked on its own.
4. **Written fields.** Every field FigCraft's own readers consume is bound:
   - **SVG:** root `width`, `height` and `viewBox`, and every path number. They are compared with B rounded by `num`, and `import_svg` must read them back.
   - **PNG:** IHDR width and height from `area_pixels`, 8-bit RGBA, the `sRGB` chunk with intent 0, no `iCCP`, and decoded pixels.
   - **Native file:** the placement record fields (seed, randomness and I1's override) and the fallback paths of every instance. They are checked by reopening without the package.

### The row (summary; the row text is normative)

**Oracle B (Blobs v1).** For frame bounds w × h, seed s, randomness r and 9 anchors:

- u_j is the top 53 bits of mix(s ⊕ mix(j+1)), divided by 2⁵³.
- The radius factor is ρ_j = 1 − r·u_j.
- Anchor P_j is (w/2 + 0.36·w·ρ_j·cos θ_j, h/2 + 0.36·h·ρ_j·sin θ_j), with θ_j = 2πj/9.
- The handles are P_j ± (P_{j+1} − P_{j−1})/6.

Every control point lies in [0.02, 0.98] of the frame, so the output stays inside the bounds. Instance resolution follows FigCraft's own sync. A cold bypass run must show every S and G at the bounds the row computes.

**Six fixed cases:**

1. The worked fixture: three G frames, anchor 0 in each, and an anchor of I1 past the centre.
2. A peer sets the main seed to 8. All three anchors move. A cache keyed on I1's own overrides fails.
3. A local S-size override of 64 inside I1. I1 only.
4. A peer sets the gap to 20. All three G frames change, and the player shows the same I1 and I2.
5. SVG, PNG and native file fields, and the reopen without the package.
6. Randomness 1.6 is accepted. 2.5 and −0.25 are refused.

**Held clause.** It carries:

- the draw and its seven admission rules;
- the closed list of seven classes plus the edit origin, and the held inputs;
- the six sinks with source references;
- the fixed witnesses: endpoints, ±1, ±2 and ±3 steps, and refusals, each from both origins;
- five covering-array states;
- the prime, warm hit and walk;
- Undo by the editor who made the last step, then a third value;
- the return pass;
- the comparators, compositor and receipts.

**Credited ranges.**

- Randomness 0 to 2. Values above 1 make radius factors negative, which is the geometric form of the "negative channel" in X67 (11) and (13).
- Seed: the full 64-bit range.
- S width and I1's S-size override: 8 to 120.
- Gap: 0 to 40.
- P width: 240 to 640.

Every endpoint is a fixed witness.

**Seams.** The original six are kept. Five existing seams are added, each needed by the walk:

- FG-02 (`layout_frame`): fill bounds.
- FG-03 (`grouped`): undo.
- FG-04 (`PluginData`): collaborative record sync.
- FG-08 (`owning_instance`): instance resolution.
- FG-29 (`merge_fields`): remote merge.

None was dropped. Symbols that have no seam ID are cited inline in the row (`apply_remote`, `Retained`, `same_picture`, `num`, `import_svg`, `area_pixels`).

### Feasibility witness (measured)

**Probe.** `~/.cache/p16-1213/probe/src/main.rs`:

- dependency-free Rust, no comments, SHA-256 `6c4d24ec945ef2824b2d5f6de7608e6a5416dce61fa1ebc99da91de4a97ec359`;
- built with `cargo build --release --offline -j 3` under `~/.cache/p16-1213`;
- has its own SHA-256 implementation; `p16probe selftest` checks it against the "abc" vector.

**Outputs.**

| Command | File | SHA-256 |
|---|---|---|
| `p16probe witness` | `~/.cache/p16-1213/witness.txt` | `620d93f6…a636d0f5` |
| `p16probe all` | `all.txt` | `df0250b7…d47ca0` |
| `p16probe fixture` | `fixture.txt` (the case numbers) | `ed0e1a6c…308743` |

The probe's mix function is SplitMix64. It stands in for the kit hash, which does not exist at the clean kit pin `7c9c70be34e1` (**hypothesis** that admission rates carry over).

**First admitted draw (draw seed 1613, admitted after 16 tries).** Every drawn value:

| Class | Baseline | Walk | Third |
|---|---|---|---|
| main seed | `0x35b6de1131894bfa` | `0x74e993a298166d86` | `0x8030affe54aef744` |
| main randomness | 0.575513 | 1.074468 | 1.407208 |
| main S width | 44.732006 | 92.725103 | 32.147292 |
| main gap | 12.693365 | 4.775810 | 18.853882 |
| I1 randomness override | 1.881654 | 1.108745 | 1.588593 |
| I1 S size override | none | 67.525905 | 57.283532 |
| P width | 523.185190 | 365.780842 | 428.601214 |

**Walk order and origins:** I1 randomness (local), main seed (local), I1 S size (remote), main randomness (remote), main gap (remote), P width (local), main S width (remote).

**Baseline requests.**

| Placement | Origin | Bounds | Request SHA-256 |
|---|---|---|---|
| M | (93.925371, −168.25) | 238.574629 × 96 | `cdba5414…711f85` |
| I1 | (−631.074629, −288.25) | 441.759819 × 96 | `c3a07bb3…d36b54` |
| I2 | (−631.074629, −152.25) | 441.759819 × 96 | `4eb37bf2…91a545` |

I1's radius factors run from −0.740233 to 0.883298. SVG anchor 0 of I1 is (311.203, 60). The PNG header is 1047 × 512 with sRGB.

**Admission at this draw.** All 448 one-edit transitions change B by at least **5.455081 units** on the canvas set and on the player and export set. Each of the following also passes admission: every fixed witness, the ±1, ±2 and ±3 steps from the baseline and from all five covering-array states, the Undo-then-third step and every return step.

**The other seven draws.**

- Draw seeds: 1614 to 1620.
- Tries to admit each: 4 to 17.
- Smallest transition change: 1.525 to 4.573 units.

About 7% of raw draws are admitted. In a sample of 2,000, the rejections were mostly reduced-grid randomness, values too close together and origin balance.

**Covering array.** `p16probe witness` confirms that rows 1111000, 1100110, 1010101, 0101111 and 0011011, together with the all-zero baseline, give every pair of the seven classes all four value pairs. The columns are distinct 3-subsets of {1…5}.

**Case numbers.** `p16probe fixture` prints the case 1–6 numbers in the row. One check by hand: M's anchor 0 is x = 84.5 + 124 + 0.36·248·0.767404 = 277.0146. The probe gives 277.013809, and the difference is rounding of u0 in the hand check.

### Wrong implementations (measured over the eight draws)

`p16probe <name>` exits 0 for `reference` and 1 for each wrong one. `p16probe all` exits 0: the reference passes all 8 draws with 20,496 compared steps and 49,898 warm hits, and every wrong implementation fails all 8.

| # | Wrong implementation | Class | First failing step on draw 1613 |
|---|---|---|---|
| 1 | **Instance cache keyed on the instance's own overrides and bounds, not on the main's values** (hard counterexample) | key omits main revision | canvas, fixed main seed 0 (local): off by 162.76 units |
| 2 | **Cache invalidated only by local commands** (hard counterexample) | remote edit missed | canvas, fixed main seed 0 (**remote**): off by 162.76 |
| 3 | Cache keyed on parameters but not frame bounds (P04/P06's cache missing its upstream plane, adapted: layout is the upstream input) | stale cache | canvas, fixed S width 8: off by 28.70 |
| 4 | Canvas and player reuse keyed on node fields while records live outside the node (FigCraft's `changed_ids` and `same_picture`) | host-owned cache | canvas, fixed main seed 0: off by 162.76 |
| 5 | Instance ignores its randomness override | override leak | canvas first delivery: off by 181.89 |
| 6 | Cache keyed on history depth (restored by Undo) | Undo collision | canvas, second fixed witness: off by 153.80 |
| 7 | Radius factor floored at 0 | out-of-range clamp | first delivery: off by 120.21 |
| 8 | Randomness clamped to 1 | out-of-range clamp | first delivery: off by 122.77 |
| 9 | Guest rounds coordinates to 0.01 | rounding grid | first delivery: off by 0.004994 (tolerance 1e-3) |
| 10 | SVG writer truncates instead of rounding | written-file field | SVG first delivery: off by 0.001 (tolerance 5e-4) |
| 11 | PNG without the `sRGB` chunk | written-file header | PNG first delivery: header mismatch |
| 12 | Native fallback of instances written from the main's record | written-file field | native fallback first delivery: off by 181.89 |
| 13 | Player shows its previous picture on the first delivery after a restore | first delivery | player, restore before covering state 0: off by 204.23 |

**Walk-only ablation** (`P16_WALK_ONLY=1`, fixed witnesses and covering states removed; `walkonly.txt`, SHA-256 `91d07769…5ca0`):

- Twelve of the 13 still fail all 8 draws.
  - The two hard counterexamples fail in the walk itself: wrong 1 at the main seed step, wrong 2 at the first remote step.
  - Wrong 6 fails at the third value after Undo.
- **Wrong 13 passes all 8.** Without the extra per-sink restores, the player's first delivery has no earlier picture to lag behind. This supports the rule that the first delivery is compared after **every** restore (X67 (6)), not only once per sink.

The probe models geometry at every sink. The PNG and canvas pixel comparisons, and the codec bytes, are represented by geometry plus the header fields. Nothing was rasterized.

### MX1 class checklist

| MX1 class | Closed by | Residual |
|---|---|---|
| Known fixtures admit a lookup | Held draw after freeze, 8 draws, replay from recorded values (X65, X67 (4), (8)) | A lookup of cases 1–6 still fails the draws |
| Key omits a dependency | Closed list of 7 classes plus origin, walked on every sink. Wrongs 1, 2, 3 and 5 | Held inputs (variables, modes, motion, nested instances, other overrides) are uncredited |
| Partial refresh or one direction | ±1, ±2 and ±3 steps of each geometric class from the baseline and five covering states. Every control point of every G is compared. Wrong 4 covers record-only edits on the host-owned caches | Damage inside one anti-aliased pixel band is pixel-only and not modelled |
| Undo counter collision | Undo after every fixed witness, then Undo plus a third value. Wrong 6 | Redo and Undo of a peer's step on the peer's machine are not exercised separately |
| History boundaries or failed draft | Each edit is one native command or one peer batch. A refusal fails the step. The out-of-range refusals must store nothing | No failed-batch retry is tested |
| Damaged hit hidden by the final mix | Each sink compares the geometry its rasterizer or writer consumed, not only pixels. No mask follows G | — |
| Legal edit with no effect | Admission (1) and (2): more than 2e-3 and at least 0.5 units on every transition, on both sink sets | — |
| Value on the rounding grid | Randomness off the binary16 and 0.01 grids, and by effect. Admission (6) and (7). Case 1's 0.003809 and case 5's 308.388799 are fixed witnesses. Wrongs 9 and 10 | Errors below 1e-3 pass by design |
| Wrong arithmetic within tolerance | Tolerance 1e-3 against changes of at least 0.5. f32 coordinate storage is declared uncredited | Sub-tolerance arithmetic |
| Missing side, endpoint or boundary | Every credited endpoint is a fixed sample. Steps run in both directions. All four sides of G move under gap and width edits. Negative page coordinates for all instance anchors | Tile and band seams of the renderer are not exercised |
| Declaration stands in for consumption | Receipts bind the SHA-256 of the full resolved request. A cold bypass run checks the bounds | No read-capture runner (MX1 mechanism 4) |
| A guard ignores a field | Refusals must store nothing. The PNG header and SVG root are compared exactly. Wrong 11 | No writer refusal case |
| Wrong sink or missing positive run | Six sinks, each restored. Receipts name the sink and backend. No other sink's hit counts. Wrong 13 | Clipboard SVG and PNG, PDF, Vector Drawable, FIG, Jam, Penpot and HTML prototype are uncredited |
| Header or canonical field unchecked | SVG width, height and viewBox. PNG IHDR and `sRGB`. Native records and fallback paths. Wrongs 10–12 | Display P3 files (`iCCP`, `cICP`) are held out |
| Operation outside the declared surface | Only `vector.generator` reading its frame bounds. Edits are host commands or peer batches | The placement override group and typed range refusal are adapter work |
| Obligations outside the row | Oracle, draw, admission, sinks, walk, comparators and receipts are in the held clause | — |
| No replayable joint witness | Eight admitted draws with every value in `witness.txt` | Kit hash stand-in |
| Ambiguous expectation or units | Document units at zoom 1. SVG units after `num`. PNG pixels at scale 2. Codes per channel | The resolution rule for a plugin parameter override is this row's choice |
| Fixtures cannot separate algorithms | Admission separates the binary16, 0.01-grid, clamp and truncation variants. Each wrong one fails | A blob algorithm outside those may coincide on some draws |

### Validation (measured, 19:15–19:17 UTC)

The joins and gates were copied to `~/.cache/p16-1213/plan/`, with this row installed in the copy. The prebuilt `tools/xtask/target/debug/xtask` was used and not rebuilt.

- **`joins docs <copy>/joins`** exits 0. Without a manifest it exits 1 ("converted rows need a gate manifest naming them").
- **Report changes against the installed run** are FG-02 61→62, FG-03 65→66, FG-04 68→69, FG-08 18→19 and FG-29 21→22. The figcraft summary line is unchanged (100, 50, 48, 2, 0, 0, 21, 92, 0).
- **`--hash figcraft FG062`** gives **`5bcbf5e5ba63c1a3`**.
- **`--gates figcraft`**:
  - exits 1 without reviews ("No such file");
  - exits 0 with two stand-in files containing `accept 5bcbf5e5ba63c1a3` in `<copy>/work/` (FG1/FG-C1 1, FG2/FG-C1 1);
  - exits 1 with one stand-in carrying a one-digit-changed hash ("does not accept").

  The stand-ins were deleted.
- **`seams <copy>/joins ..`** reports 780 verified.

### What is not verified (hypothesis)

- **Nothing ran in the app.** No app, guest, runner, renderer, codec or live session ran. The pixel tolerance (2 codes), the cold CPU render and the `import_svg` round trip rest on source reading, not on a run.
- **Adapter work that does not exist yet.** The row assumes:
  - the `vector.generator` slot;
  - placement records that sync per key (FG-04);
  - a new override group for placement parameters, re-applied by `sync_after_edit`;
  - a typed range refusal for randomness;
  - marking the owner node changed whenever its record changes.

  The owner or lead should confirm that an instance may override a placement parameter. FigCraft has no such group today (components.rs:11–20).
- **The player is credited with responsive mode off.** With responsive mode on, `respond` re-runs layout on the player's copy and the instances take the screen width (E/cmd/proto.rs:314). That would need the screen width as a player-only class. It is left uncredited.
- **The PNG codec.** The IHDR bit depth and colour type come from `craft_image_codecs` (craft-libs), which I did not read. They are inferred from `ChannelLayout::Rgba` and `to_rgba8` at R/lib.rs:647–651.
- **The kit hash.** The kit's 64-bit hash is not at the clean kit pin `7c9c70be34e1`. The probe uses SplitMix64.
- **My joins copy was taken at 19:15.** This proposal touches only figcraft.
