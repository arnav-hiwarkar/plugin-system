# RB196 · FG062 round 8 recomputation

Reviewer RB196, 13 December 2026, 22:49–22:52 UTC (`date -u`). Bounded recomputation of FigCraft FG062 round 8
(writer P16h). I read the row first, then the committed `report.md` section "Round 8". I read no writer scratch
directory. Pin: plugins-figcraft `3edf3755897f`, read with `git --no-lazy-fetch show`.

## 1. Hash and scope (measured)

- `tools/xtask/target/debug/xtask joins docs --hash figcraft FG062 docs/system/plan/work/P16-figcraft-gates`
  prints `401f920d26682523`. The manifest `gates-figcraft.tsv` names this hash for FG1/FG-C1 and FG2/FG-C1, with
  RB195 as correctness and RB196 as recomputation.
- Against the installed `docs/system/plan/joins/figcraft.tsv`, the study copy keeps every row id in order, and
  `diff` shows only line 58 (FG062) changed.
- Against the round 7 copy (`git show c6237aa:…/figcraft.tsv`), split at sentence ends, only two places differ:
  case 12's packing sentence (now four sentences plus two residual sentences) and the evidence note ("round 8 by
  P16h"). The acceptance field goes from 51,732 to 52,833 characters, with 22 semicolons in both. The table has
  101 lines, 12 fields in every line. All match the report.

## 2. New and changed figures in case 12 (measured, probe)

Round 8 adds no new test case. It rewords case 12. Each figure in the new wording:

| Figure | Recomputed | Report or row |
|---|---|---|
| Decoder pair samples, 256³ | 16,777,216; 4,096 rows of 4,096, 0 padding | "4,096 x 4,096 for a decoder pair" |
| Encoder or screen pair samples, Σ(a+1)² for a = 0..255 | 5,625,216; 1,374 rows, 2,688 padded pixels | "1,374 rows for an encoder or screen pair" |
| Three-pair totals | 50,331,648 and 16,875,648 | unchanged from round 7 |
| Plate inputs on top of the cubes | 196,867 (decoder) and 98,947 (encoder, screen) | 50,528,515 and 16,974,595 per draw |
| Decoder image row 0 | a = 0, x = 0..15, every y; pinned output (0,0,0,0) | report "Hard counterexample" paragraph |
| Pinned formulas vs independent f64 rounding over every (c, a) | 0 mismatches | report: 0 mismatches |

Source checks at the pin (source):

- Decoder: `crates/render/src/images.rs:565-577` `premultiplied_rgba` uses `(c × a + 127) / 255`; `MAX_SIDE` is
  16,384 (`images.rs:35`), so a 4,096 x 4,096 image is accepted.
- Encoder: `crates/color/src/profile.rs:160` uses `(c × 255 + a / 2) / a`, capped at 255.
- Encoding residual: `crates/render/src/image_profile.rs:139-150` returns sRGB for an `sRGB` chunk and for
  `gAMA` ≈ 1/2.2 with sRGB or absent `cHRM`, and `Source::default()` when no chunk is present. This supports the
  row's statement that these forms all read as sRGB at the pin, so declaring them uncredited is honest. I did not
  open `Source::default` itself (limit).
- The stated cube encoding (IHDR, sRGB, one IDAT run, IEND; depth 8, colour type 6, filter method 0, intent 0) is
  the same form as case 5's export (row lines 22–23), plus "scanline filter type 0 on every row". The two filter
  terms are distinct and the row keeps them distinct.

Ablation. The round 8 change is wording, so no new case needs one. For the case 12 claim it keeps, I re-checked
the F1 trigger: the pinned decoder gives `[0,1,0,1]` at cube pixel `[1,255,0,1]`, so a decoder writing green 0
there fails on the `(R,G)` cube. I did not regenerate the 256 seeded conversion tuples per mode to re-show that
F1 passes with the cubes removed; RB176 showed it and round 8 does not change that part (limit).

## 3. Draw replay (measured, probe)

From the report's generator text alone (SplitMix64 with the row's test vectors, state start
mix(seed xor 0x5BE0CD19137E2179), `next`, `micro`, `below`, 33 words per try, draw order 1–5):

- SplitMix64 test vectors reproduce: mix(0) = 0xe220a8397b1dcdaf, mix(1) = 0x910a2dec89025cc1,
  mix(7) = 0x63cbe1e459320dd7.
- **Draw 1613 (3 tries).** Try words: try 1 words 0..33 (first 0xdb11382351253a26), try 2 words 33..66 (first
  0xd32f3a0b3b87c9db), try 3 words 66..99 (first 0xea8d10f3e891f7a5). Try 1 has 6 remote origins (fails clause 1,
  "origins"). Try 2 has main r 0.859868 against third 0.821467, 0.038 apart (fails clause 2, "randomness too
  close"). Try 3 gives seeds 0xea8d10f3e891f7a5, 0xff1171b2eacabaab, 0x1d76f6b69b170498, and every base, walk
  and third value in the report's table. Order indices [3,2,0,4,6,5,1] and origins map to the printed order with
  every L/R tag matching.
- **Draw 1618 (1 try).** Words 0..33, first 0x98d979640e746963. Seeds 0x98d979640e746963, 0xe1f191895b9705d2,
  0xb5f0cc4cc7d28c36. Every value matches the table. Order [5,3,4,6,2,0,1] and origins match the printed order
  and every tag.
- Admission (report clauses 1–11) reads only origin counts, distinctness, ranges, finiteness and visibility under
  the reference model. No clause reads a mutant, the catalogue or a runner observable, so it meets X70 (7).
  I did not run the 128-state visibility clauses 6–11 (limit); the two rejections I could check came from clauses
  1 and 2, as the report says.

## 4. Spot-check of RB176 figures the writer says are unchanged (measured)

1. Decoder pair domain 16,777,216 and three-pair total 50,331,648: reproduced.
2. Encoder and screen pair domain 5,625,216 and total 16,875,648; with plates, 16,974,595: reproduced.
3. F1 trigger `[1,255,0,1]` → pinned `[0,1,0,1]`: reproduced.

## Probe

`~/.cache/rb196-1213/src/main.rs`, SHA-256 `0c2979f2ed5192c6dec277744870afec22a0c8582005481bc2ffb2ebe304e7c5`,
no dependencies, no comments. Run with
`TMPDIR=$PWD/tmp CARGO_TARGET_DIR=$PWD/target cargo run --release --offline -j 3 -q` from `~/.cache/rb196-1213`.

## Limits (not grounds to reject)

- Paper only. No FigCraft session, PNG file, decoder run, runner or guest. Cube PNG sizes and runner time are
  unmeasured.
- Six of the eight draws were not replayed here (RB176 replayed all eight on the same generator).
- Visibility admission clauses 6–11 and the seeded conversion tuples were not recomputed.
- The 8,128 pair-mutant kill table and the three-colour fault were not rerun.
- Whether the new position and encoding residuals are the right ones to leave uncredited is a correctness question
  for RB195, not this recomputation.

Every figure I checked reproduces. Nothing I found makes the row wrong, unreplayable or infeasible.

Verdict FG062: accept 401f920d26682523
