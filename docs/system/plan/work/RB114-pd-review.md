# RB114 recomputation review of PD034 round 2 (bb6e441fae0a7ecf)

Reviewer: RB114 (independent recomputation, bounded). Written 2026-12-13 21:00-21:10 UTC (`date -u`).
Scope: the row text in `docs/system/plan/work/P18-pdfcraft-gates/pdfcraft.tsv` (PD034), the pinned sources, and
`P18-pdfcraft-gates/report.md` (for the draw generator only). I read the row first and wrote my own probe before
reading the writer's probe. I did not read `~/.cache/p18b-1213/`.

Hash check: `tools/xtask/target/debug/xtask joins docs --hash pdfcraft PD034 docs/system/plan/work/P18-pdfcraft-gates`
was not run by me. The hash in the brief is used as given.

## Pinned sources read (read-only, `git --no-lazy-fetch`)

| What | Where | Pin | Used for |
|---|---|---|---|
| Content number formatter `n(v)` | `crates/annot/src/modify.rs:41-45` in pdfcraft | 80acbd07015b | C7 digits: `format!("{:.3}")`, trailing zeros and point removed |
| FreeText appearance program | `crates/annot/src/appearance.rs` (border `n(rect[0]+h)` with `h = bw/2`; `n(rect[2]-rect[0]-bw)`; `pad = 2+bw`; `Tm` at `rect[0]+pad`, `rect[3]-pad-size*reach`; `reach` = 0.9 for non-Thai, lines 40-42 and 111-120) | 80acbd07015b | C7 operand order and the 0.9 factor |
| View matrix `view_matrix_for` | `crates/model/src/lib.rs` (lines ~118-127) | 80acbd07015b | C8 Rect mapping |
| Displayed size swap at 90 and 270 | `crates/annot/src/appearance.rs` lines 22-24 | 80acbd07015b | Box rule for rotated pages (see draw note below) |
| Rect number writer `write_real` | `crates/pdf/src/cos/writer.rs:83-103` in craft-libs, blob `8ebe8081d21d9805ff24ac0f3c9ffa5b9a22da89` read from `~/.cargo/git/db/craft-libs-d830b991a08c6c3d` (the blob is not in `../main/craft-libs`) | 9888a585552d | Uses `format!("{r}")` (shortest round-trip). It writes `/Rect`, not content numbers, so it does not decide C7 digits |

No `rust-toolchain` file exists at 80acbd07015b (`git show` says the path is absent). The probe ran on the system
`rustc 1.99.1 (58cf8f9c3 2026-10-13)`, the same version the writer used. The tie direction of `format!` is measured,
not read from the standard library source.

Probe and replay code: `~/.cache/rb114-1213/probe/src/main.rs` (SHA-256
`181ead28498dbde992c39b4972411d1ae8ec04869b4a60422b7d014f30394c43`) and `~/.cache/rb114-1213/replay/src/main.rs`
(SHA-256 `7868e577feb8572a726a9beefdecc95b787e9a0eb7c5fb1793de115efc382278`). Both use only the standard library,
have no comments, and were built with `rustc` (not cargo, so no app checkout was touched).

## Probe command and output

```
cd ~/.cache/rb114-1213/probe
TMPDIR=$HOME/.cache/rb114-1213/tmp rustc --edition 2021 -O -C codegen-units=1 -o rb114 src/main.rs
./rb114 > out.txt; echo rc=$?
```
Result: build ok, `rc=0`. Full output is `~/.cache/rb114-1213/probe/out.txt` (92 lines). The parts that matter:

### C5 (16 permission cells)

Refusal rule under test: a correct host refuses only when the opening role is the user and the annotate bit
(bit 6, value 32) is clear. The fault host tests the modify bit (bit 4, value 8) instead.

```
C5 cells=16 correct_refusals=4 modify_bit_host_differs=4
```
Cell table (from the probe; both handlers give the same rows):

| P | annotate bit 6 | modify bit 4 | Owner | User |
|---|---|---|---|---|
| -64 | 0 | 0 | accept | **refuse** |
| -36 | 0 | 1 | accept | **refuse** |
| -32 | 1 | 0 | accept | accept |
| -4  | 1 | 1 | accept | accept |

Four refusals, times two handlers (RC4, AES) = 4 cells refused, 12 accepted. This matches the row's
"12 cells" and "4 cells". The modify-bit fault host differs in 4 cells (P = -36 and -32 for the user, both handlers).
So a modify-bit host fails C5. The bit values were checked by hand against the signed `/P` values:
-64 = 0xFFFFFFC0, -36 = 0xFFFFFFDC, -32 = 0xFFFFFFE0, -4 = 0xFFFFFFFC.

### C7 (36 placements, binary64 ties and neighbours)

Operands per placement (the row's C formula, f64 operations in the written order, copied from the pinned source):
`n(B0+0.5) n(B1+0.5) n(B2-B0-1) n(B3-B1-1) n(B0) n(B1) n(B2-B0) n(B3-B1) n(s) n(B0+3) n(B3-3-s*0.9)`.
For F5 (crop origin 0, rotation 0) the Box equals the Rect, so `B = (ox, oy, ox+w, oy+h)`.

```
C7 placements=36 pinned_vs_even_mismatch=0 up_placements_differ=6 down_placements_differ=6
C7 exact_tie_count_per_operand=[2, 2, 2, 4, 2, 2, 2, 4, 2, 2, 2]
```
`pinned_vs_even_mismatch=0`: the digits from `format!("{:.3}")` (the pinned `n()`) equal the probe's exact
round-half-to-even on all 36 x 11 operands. `up_placements_differ=6` and `down_placements_differ=6`: a half-up writer
and a tie-down writer each change the digits of 6 placements. Those six are the placements that hold a tie with an
even lower thousandth (Up differs) or an even upper thousandth (Down differs).

The 36 placements (`ties=` marks an operand that is an exact binary tie at the fourth decimal; digits are the even
rounding, which is the pinned `n()`):

```
X v=18.0625 [18.562 24.5 89 19 18.062 24 90 20 12 21.062 30.2] ties=T...T....T. up_differs=true down_differs=false
X v=18.062500000000004 [18.563 24.5 89 19 18.063 24 90 20 12 21.063 30.2] ties=........... up_differs=false down_differs=false
X v=18.062499999999996 [18.562 24.5 89 19 18.062 24 90 20 12 21.062 30.2] ties=........... up_differs=false down_differs=false
X v=18.1875 [18.688 24.5 89 19 18.188 24 90 20 12 21.188 30.2] ties=T...T....T. up_differs=false down_differs=true
X v=18.187500000000004 [18.688 24.5 89 19 18.188 24 90 20 12 21.188 30.2] ties=........... up_differs=false down_differs=false
X v=18.187499999999996 [18.687 24.5 89 19 18.187 24 90 20 12 21.187 30.2] ties=........... up_differs=false down_differs=false
Y v=24.0625 [18.5 24.562 89 19 18 24.062 90 20 12 21 30.262] ties=.T...T..... up_differs=true down_differs=false
Y v=24.062500000000004 [18.5 24.563 89 19 18 24.063 90 20 12 21 30.262] ties=........... up_differs=false down_differs=false
Y v=24.062499999999996 [18.5 24.562 89 19 18 24.062 90 20 12 21 30.262] ties=........... up_differs=false down_differs=false
Y v=24.1875 [18.5 24.688 89 19 18 24.188 90 20 12 21 30.387] ties=.T...T..... up_differs=false down_differs=true
Y v=24.187500000000004 [18.5 24.688 89 19 18 24.188 90 20 12 21 30.387] ties=........... up_differs=false down_differs=false
Y v=24.187499999999996 [18.5 24.687 89 19 18 24.187 90 20 12 21 30.387] ties=........... up_differs=false down_differs=false
W v=90.0625 [18.5 24.5 89.062 19 18 24 90.062 20 12 21 30.2] ties=..T...T.... up_differs=true down_differs=false
W v=90.06250000000001 [18.5 24.5 89.063 19 18 24 90.063 20 12 21 30.2] ties=........... up_differs=false down_differs=false
W v=90.06249999999999 [18.5 24.5 89.062 19 18 24 90.062 20 12 21 30.2] ties=........... up_differs=false down_differs=false
W v=90.1875 [18.5 24.5 89.188 19 18 24 90.188 20 12 21 30.2] ties=..T...T.... up_differs=false down_differs=true
W v=90.18750000000001 [18.5 24.5 89.188 19 18 24 90.188 20 12 21 30.2] ties=........... up_differs=false down_differs=false
W v=90.18749999999999 [18.5 24.5 89.187 19 18 24 90.187 20 12 21 30.2] ties=........... up_differs=false down_differs=false
H v=20.0625 [18.5 5.5 89 19.062 18 5 90 20.062 12 21 11.262] ties=...T...T... up_differs=true down_differs=false
H v=20.062500000000004 [18.5 5.5 89 19.063 18 5 90 20.063 12 21 11.263] ties=........... up_differs=false down_differs=false
H v=20.062499999999996 [18.5 5.5 89 19.062 18 5 90 20.062 12 21 11.262] ties=........... up_differs=false down_differs=false
H v=20.1875 [18.5 5.5 89 19.188 18 5 90 20.188 12 21 11.387] ties=...T...T... up_differs=false down_differs=true
H v=20.187500000000004 [18.5 5.5 89 19.188 18 5 90 20.188 12 21 11.388] ties=........... up_differs=false down_differs=false
H v=20.187499999999996 [18.5 5.5 89 19.187 18 5 90 20.187 12 21 11.387] ties=........... up_differs=false down_differs=false
S v=10.0625 [18.5 24.5 89 19 18 24 90 20 10.062 21 31.944] ties=........T.. up_differs=true down_differs=false
S v=10.062500000000002 [18.5 24.5 89 19 18 24 90 20 10.063 21 31.944] ties=........... up_differs=false down_differs=false
S v=10.062499999999998 [18.5 24.5 89 19 18 24 90 20 10.062 21 31.944] ties=........... up_differs=false down_differs=false
S v=10.1875 [18.5 24.5 89 19 18 24 90 20 10.188 21 31.831] ties=........T.. up_differs=false down_differs=true
S v=10.187500000000002 [18.5 24.5 89 19 18 24 90 20 10.188 21 31.831] ties=........... up_differs=false down_differs=false
S v=10.187499999999998 [18.5 24.5 89 19 18 24 90 20 10.187 21 31.831] ties=........... up_differs=false down_differs=false
Ty v=80.0625 [18.5 5.5 89 86.062 18 5 90 87.062 10 21 80.062] ties=...T...T..T up_differs=true down_differs=false
Ty v=80.06250000000001 [18.5 5.5 89 86.063 18 5 90 87.063 10 21 80.063] ties=........... up_differs=false down_differs=false
Ty v=80.06249999999999 [18.5 5.5 89 86.062 18 5 90 87.062 10 21 80.062] ties=........... up_differs=false down_differs=false
Ty v=80.1875 [18.5 5.5 89 86.188 18 5 90 87.188 10 21 80.188] ties=...T...T..T up_differs=false down_differs=true
Ty v=80.18750000000001 [18.5 5.5 89 86.188 18 5 90 87.188 10 21 80.188] ties=........... up_differs=false down_differs=false
Ty v=80.18749999999999 [18.5 5.5 89 86.187 18 5 90 87.187 10 21 80.187] ties=........... up_differs=false down_differs=false
```

Every one of the 11 operand positions is an exact tie in at least two placements (one with an even lower thousandth,
one with an even upper thousandth). The union of the Up-differing placements covers all 11 positions.

Examples the row prints, checked:

```
example X=18.1875 ops[0]=18.688 ops[4]=18.188 ops[9]=21.188
example X=18.1875 tie-down ops[0]=18.687 ops[4]=18.187 ops[9]=21.187
example X=next_up(18.0625) ops[0]=18.563 four_decimal_first=18.5625
example X=18.0625 ops[0] even=18.562 up=18.563 down=18.562
```
The row's "18.688 18.188 21.188" matches. The tie-down values "18.687 18.187 21.187" match. The "18.563" above the
tie matches. The "rounded to four decimals first gives 18.562" case gives 18.5625, which then rounds to even 18.562.
That is the wrong path the row names, and the row is right to reject it.

**Hard counterexample check (direction of each tie).** The writer that decides C7 digits is pdfcraft's `n()`
(`crates/annot/src/modify.rs:41-45`, 80acbd07015b), which calls `format!("{:.3}")`. In the measured run it rounds an
exact tie to the even thousandth: 18.5625 -> 18.562 (lower digit 2 is even, so it stays down) and 18.6875 -> 18.688
(lower digit 7 is odd, so it goes up). So the direction is not "always up" or "always down". The row's digits follow
this rule in all 36 placements (`pinned_vs_even_mismatch=0`). The craft-libs writer (`write_real`, `cos/writer.rs:83-103`)
writes `/Rect` only and is not on the C7 path, so it does not change these digits. The direction is measured on
rustc 1.99.1, not read from the standard library source, and the pdfcraft pin has no toolchain file to compare.

## C8 (4 rotations x 4 sides x flush or 1/16 pt overrun)

Probe output (full list is in `out.txt`):

```
C8 flush_cells_matching_row=16/16 overrun_cells_accepted_by_guest_rule=0/16
```
Each flush cell's computed `/Rect` equals the row's value, bit for bit, and is inside the displayed crop. Each
overrun cell (1/16 pt past the side) is refused by the guest rule (`0 <= ox`, `0 <= oy`, `ox+w <= dw`, `oy+h <= dh`).
Two sample rows (both flush, rotation 90 and 270, from `out.txt`):

```
C8 rot=90 side=0 flush (0,24) inside=true rect=[532.0, 48.0, 552.0, 138.0] row=[532.0, 48.0, 552.0, 138.0] match=true
C8 rot=270 side=3 flush (18,520) inside=true rect=[556.0, 636.0, 576.0, 726.0] row=[556.0, 636.0, 576.0, 726.0] match=true
```
The displayed crop used is (540,696) at rotations 0 and 180 and (696,540) at 90 and 270, which matches the row.

## Two draws replayed from the printed generator

Generator used (from `P18-pdfcraft-gates/report.md`, "Replay material", lines ~190-209):
splitmix64; seed of draw i = `0x5018121300000000 + i`; `g4(lo,hi)` loops until `k % 10 != 0`; `grid` = `(800 + next%401)/100`;
rotations shuffled for i = 3,2,1; then per page x0, y0, W, H, label (`v != 17`, unused), s (`round(100 s) % 5 != 0`),
ox, oy, w, h; then admission. Admission rule (d) uses the Box for the page: `B = R` for rotation 0, and
`B = [0 0 dw dh]` for rotations 90, 180, 270, where `(dw,dh)` is the size of R, swapped at 90 and 270 (this is the pinned
code at `appearance.rs:22-24` and the row's Box rule).

```
cd ~/.cache/rb114-1213/replay
TMPDIR=$HOME/.cache/rb114-1213/tmp rustc --edition 2021 -O -o rb114-replay src/main.rs
./rb114-replay 0x5018121300000000 0x5018121300000001
```
Output, saved as `~/.cache/rb114-1213/replay/draws-out.txt`:

```
seed 0x5018121300000000 rejected-before-admission 3
  rot 180 crop [22.0033 28.1183 526.4454 574.7048] text REVIEW-98 off [40.4486 22.3855] size [134.4738 19.9918] s 9.56 -> Rect [351.5229999999999, 532.3275, 485.99679999999995, 552.3193]
  rot 270 crop [33.1617 46.4109 490.6626 655.1204] text REVIEW-35 off [57.6035 44.5734] size [126.4975 25.8756] s 11.09 -> Rect [77.7351, 471.0194, 103.61070000000001, 597.5169000000001]
  rot  90 crop [36.2949 53.6899 543.5871 656.8248] text REVIEW-51 off [32.2769 48.9641] size [110.0928 18.1877] s 9.46 -> Rect [476.4353, 85.9668, 494.62299999999993, 196.0596]
  rot   0 crop [55.2548 23.3006 487.3081 713.6322] text REVIEW-83 off [18.0373 11.3646] size [124.7254 39.8158] s 9.21 -> Rect [73.2921, 34.6652, 198.01749999999998, 74.48100000000001]
seed 0x5018121300000001 rejected-before-admission 12
  rot 270 crop [14.1406 40.5225 451.2493 554.1573] text REVIEW-27 off [11.0737 24.3961] size [123.3628 31.6462] s 8.63 -> Rect [38.536699999999996, 419.72080000000005, 70.18289999999999, 543.0836]
  rot  90 crop [48.9025 58.0117 486.1089 631.5068] text REVIEW-37 off [10.7032 18.9956] size [107.6265 38.4689] s 11.02 -> Rect [428.64439999999996, 68.7149, 467.1132999999999, 176.3414]
  rot 180 crop [20.1802 15.2664 462.3844 587.5805] text REVIEW-26 off [44.2401 39.4917] size [81.1265 39.4325] s 11.51 -> Rect [337.0178, 508.65630000000004, 418.14430000000004, 548.0888]
  rot   0 crop [51.4492 32.2535 552.3029 671.0784] text REVIEW-92 off [48.5725 56.9221] size [135.6434 30.2784] s 11.38 -> Rect [100.0217, 89.1756, 235.6651, 119.45400000000001]
```

Comparison with the report's printed draws (`report.md` lines 215-250):
- Draw 0: 3 rejections, same four pages, same text labels, offsets, sizes, `s` values and every `/Rect` value.
- Draw 1: 12 rejections, same four pages, same labels, offsets, sizes, `s` values and every `/Rect` value.
- The only textual difference is display: the report prints the crop's far corner as the raw f64 sum
  (for example `487.30809999999997`), and my print rounds it to four decimals. The values agree.
- Draw 0's page 0 starts at raw splitmix output call 144 (`x0 = 22.0033`, `y0 = 28.1183` at calls 144-145); the
  first three candidates are rejected. I confirmed this by searching the raw stream.

Two things I found on the way, both about reading the generator, not about the row:
1. With the Box taken as R for rotated pages too, my replay rejected 8 candidates before draw 0 and did not reproduce
   it. The rotated-page Box rule (`[0 0 dw dh]`) is required. The row states it, and the pinned code agrees.
2. The admission check (d) is applied to all four pages of a candidate, after the candidate is drawn in full. An
   early-stop variant (reject at the first bad page and stop drawing) gives 6 rejections and a different draw 0. So
   the report's "the next candidate continues from the same state" only reproduces under the full-draw reading, which
   I used.

Draws 2 to 7 were not replayed (not required; two of eight is what the brief asks for).

## Verdict reasoning

Recomputed and reproduced:
- C5: 16 cells, 4 correct refusals (user, annotate clear, P = -64 and -36, both handlers), modify-bit fault differs in 4.
- C7: 36 placements x 11 operands; pinned `format!` equals half-even on all of them; half-up and tie-down each change 6
  placements; every operand has tie cases in both directions; the row's example digits match.
- C8: 16 flush Rects equal the row's values; 16 overrun cells refused.
- Draws 0 and 1 replay from the report's generator with the same rejection counts (3 and 12) and the same values.

Not checked (limits, not grounds to reject):
- C1, C2, C2s, C3, C4, C6 (history, encryption, xref kinds, /Rect bit-for-bit through the writer, the full region
  and object-key checks). I read the expectations in the row but did not run any host or file check.
- C5 at the file level: I checked the permission cell table from the row, not the pinned `crypt.rs` code.
- The full `/AP` content bytes for C1 and C4, and the `/RC`, `/DS`, `/NM`, `/M` keys.
- Draws 2 to 7.
- The "14,400 unit" credited domain, AES-256, 40-bit RC4 (declared uncredited by the row).
- Whether `format!` keeps half-even on other rustc versions (measured on 1.99.1 only).
- C7's "Ty" group: the row says "sets h = v+7 with b = 80"; I read `b = 80` as the base of `v`, so `h = v+7`
  and `Tm y = v` exactly (checked: `80.0625+7+5-3-9 = 80.0625` in binary64). If the row meant something else, C7 Ty would change.

Verdict PD034: accept bb6e441fae0a7ecf
