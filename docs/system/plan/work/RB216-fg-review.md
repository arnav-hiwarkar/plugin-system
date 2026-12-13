# RB216 · FigCraft FG062 round 9 recomputation

Reviewer RB216 (bounded recomputation). Run 13 December 2026, 23:02–23:07 UTC. Row hash under review: `510bf6679ef7fd3d`. Writer P16i, the committed `P16-figcraft-gates/report.md`, section "Round 9". I read no writer scratch directory.

## 1. Hash and table diff (measured)

- `tools/xtask/target/debug/xtask joins docs --hash figcraft FG062 docs/system/plan/work/P16-figcraft-gates` prints `510bf6679ef7fd3d`.
- The study copy and the installed `docs/system/plan/joins/figcraft.tsv` both have 102 lines. Only line 58 (FG062) differs.
- Against the committed round 8 copy (HEAD `e6ab911`), only field 10 (acceptance, case 12) and field 12 (evidence note, "round 9 by P16i") of FG062 changed. The case 12 edits are the two-point decoder comparison, the one-IDAT-chunk file layout with the three SHA-256 hashes, and the reworded encoding residual. This matches the report.
- The manifest `gates-figcraft.tsv` names this hash for FG1/FG-C1 and FG2/FG-C1, with RB215 as correctness and RB216 as recomputation.

## 2. New clause figures (measured; pinned source read)

Pinned source (`plugins-figcraft` `3edf3755897f`, `crates/render/src/images.rs`): `decode_within` passes `decode_straight`'s RGBA8 into `premultiplied_rgba` at lines 209-210. The function at 565-580 computes `(c * a + 127) / 255` per colour and keeps alpha. So the row's associated formula matches the pin (source).

My probe writes each cube from the row's layout: sample i = a × 65,536 + x × 256 + y at pixel (i mod 4,096, i / 4,096), x and y in the pair's channels (first and second named), third colour 0. It uses signature, IHDR 4,096 × 4,096 depth 8 type 6, sRGB intent 0, one IDAT and IEND. The zlib header is `78 01`, then stored blocks of 65,535 bytes and a big-endian Adler-32. Its own reader then checks every CRC, NLEN, the Adler-32 and filter 0 on every row.

| Figure | Report | Recomputed |
|---|---|---|
| RG SHA-256 | `246a03eb…a4ca3fb` | `246a03ebb40d3cb80840a2e12b6deffe6ae240cd17726b33077778473a4ca3fb` ✓ |
| RB SHA-256 | `f1ec6174…43005903` | `f1ec61744ee3c5184ffb51d7a403a62f5ae4c58c2eaf5557b89a120843005903` ✓ |
| GB SHA-256 | `aff23aa9…0d495` | `aff23aa962d9bda2f896577bd846da47cf3b25ac16051e8f84622c0ad7f0d495` ✓ |
| File size | 67,118,161 B each | 67,118,161 B each ✓ |
| IDAT chunks, stored blocks, first block | 1, 1,025, 65,535 | 1, 1,025, 65,535 ✓ |
| Reference decoder straight and associated mismatches | 0 and 0 over 50,331,648 | 0 and 0 in each pair ✓ |
| Straight-stage mutant `[1,255,0,1]`→`[0,255,0,1]` | 1 straight mismatch in RG at pixel 66,047 (row 16, col 511), 0 in RB and GB; 0 associated in all | same ✓ |
| Truncated premultiply at a = 1 | 48,895 associated, 0 straight per pair | 48,895 and 0 in RG, RB and GB ✓ (closed form 65,536 − 129² = 48,895 ✓) |
| Truncation witness | RG pixel 116,736 (row 28, col 2,048), `[200,0,0,1]` → `[0,0,0,1]`, expected `[1,0,0,1]` | same ✓ |
| 32,767-byte block variant | 67,123,281 B, 2,049 blocks, SHA-256 `42be5c91…` | 67,123,281 B, 2,049 blocks, `42be5c913681919040376a54ed34cdb6ffbf046bd0506e31166c5034e6d93e74` ✓ |
| Block-keyed mutant | fails bound file (1), passes 32,767 file (0), fails two-IDAT file (1) | 1, 0, 1 ✓ |
| Two-IDAT RG file size | 67,118,173 B | 67,118,173 B ✓ (split at the zlib midpoint; I did not match `40f62a7f…`, as the split point is not stated) |

Ablation reading: with only the associated comparison (round 8), the straight-stage mutant has 0 mismatches and passes. With only the straight comparison, the truncation mutant has 0 and passes. Each clause has a mutant that only it catches. Binding the file to one layout and hash removes the 32,767-block file, the one on which the block-keyed mutant passed. All of this reproduces.

## 3. Draws replayed end to end (measured)

Generator from the report: SplitMix64 `mix` (test vectors mix(0) `0xe220a8397b1dcdaf`, mix(1) `0x910a2dec89025cc1`, mix(7) `0x63cbe1e459320dd7` reproduce). The start is x = mix(seed xor 0x5BE0CD19137E2179). `next()` is mix((x+1) × 0xD1B54A32D192ED03). Each try uses 33 words. The class list order is seed, randomness, sibling_width, gap, i1.randomness_override, i1.sibling_size_override, frame_p.width. RB196 replayed 1613 and 1618, so I chose two others.

- **1615 (2 tries).** Try 1 words 0..32, first words `0x9307e6ad71b29d2d`, `0x9855d29de525ae78`. Main S base 74.868756, walk 20.035921, third 20.271527 are 0.24 apart. That fails clause 2 ("main S too close"), as reported. Try 2 starts at word 33 = `0xc235416c168e45ea`. Seeds, all 18 base/walk/third values, order `[5,3,0,6,2,1,4]` and all seven L/R tags match the table.
- **1620 (1 try).** Word 0 `0x46de8c73f6b6648d`. Seeds, every value, order `[1,3,2,0,6,4,5]` and tags match.
- Extra: **1617 (4 tries)**. Value clauses reject try 1 (main r 0.359330 vs third 0.374120; I1 r also close), try 2 (I1 r 1.619335 vs third 1.636514) and try 3 (main r 0.385734 vs walk 0.383352). This matches "main r, I1 r, main r". Try 4 starts at word 99 `0xd33a3ba98e4d8d80` and matches every value and tag. **1618** also matches, with order `[5,3,4,6,2,0,1]`, as RB196 found.

## 4. RB196 figures the writer says are unchanged (measured)

1. Decoder pair total 3 × 16,777,216 = 50,331,648 ✓.
2. Encoder and screen pair total 3 × Σ(a+1)² = 3 × 5,625,216 = 16,875,648 ✓.
3. The F1 trigger `[1,255,0,1]` associates to `[0,1,0,1]` under the pinned formula ✓.

## Probe

`~/.cache/rb216-1213/src/main.rs`, SHA-256 `1a084a9dc0618501e4fadd7c1f0c84f5efb25efb0a54f4ecd43a54c156437fe6`. Dependency-free, no comments. It is built with `rustc` directly because there is nothing for cargo to resolve: `TMPDIR=$PWD/tmp rustc --edition 2024 -O -C codegen-units=3 src/main.rs -o target/rb216`. Modes: `counts`, `draws`, `check <pair> <block> [split]`, and `write <pair> <block> [split] | sha256sum`. No files were left on disk beyond the source and binary.

## Limits (not grounds to reject)

- No FigCraft session, `png` 0.18.1 decoder, runner or guest ran. Whether the pinned decoder accepts the bound files is paper (report and RB195).
- The writer's two-IDAT hash `40f62a7f…` was not recomputed because the split point is unstated. That file is outside the credited encoding anyway.
- Admission visibility clauses 6–11, the other four draws (1613, 1614, 1616, 1619), the seeded conversion tuples, the plate totals 50,528,515 and 16,974,595 and the round 1–8 mutant tables were not rerun.
- Whether the encoding residuals are the right ones to leave uncredited is RB215's question.

Every figure I checked reproduces. Nothing I found makes the row wrong, unreplayable or infeasible.

Verdict FG062: accept 510bf6679ef7fd3d
