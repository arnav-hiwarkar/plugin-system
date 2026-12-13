# RB134 · PD034 round 3 recomputation

Checked the committed PD034 row (`P18-pdfcraft-gates/pdfcraft.tsv:33`) and the Round 3 report (`P18-pdfcraft-gates/report.md`, sections “Fixed geometry and rounding”, “X71” and “Replay all eight draws”). The installed join hash is `f1642bc79376635d`.

## Probe

I wrote a dependency-free Rust probe at `~/.cache/rb134-1213/src/main.rs` with no code comments. It implements the row’s coordinate transforms, decimal formatter, edge products, history-axis product and SplitMix64 draw specification. It generated each complete candidate before admission, as the report specifies. The source SHA-256 is `131110e8e9158fa017e55eed560c3a5dbea5053b27ef9db78cf343311ebf1cc3`; captured stdout SHA-256 is `587aadac59a5485d1f6a5b438c1c71d7dc0530140e01ed2dafb8b3c45b939d8e`.

Command:

```sh
cd /home/ash/Projects/artCraft/work/plugin-system/plugins-home
TMPDIR=/home/ash/.cache/rb134-1213/tmp \
CARGO_TARGET_DIR=/home/ash/.cache/rb134-1213/target \
cargo run --manifest-path /home/ash/.cache/rb134-1213/Cargo.toml --offline -j 3 --release
```

The build and run completed in under 10 minutes. Output:

```text
C5 cells=16 accepts=12 refusals=4 modify-bit-discrepancies=4
C7 placements=36; ties=54.062 54.562 57.062; parsed-size Tm=31.943 31.832
C8 32 cells: flush=16 overrun-rejected=16; RB113 flush Rect=[486.5, 72.0, 576.5, 92.0], ceil-guest would accept overrun=true
C9 cells=576 adds=544; flush=192 overrun-rejected=384
C10 coordinate cells=33; signs=4 magnitudes=2 rotations=4; outer signed endpoints retained; 1,090 pt Rect=[1000.0, 24.0, 1090.0, 44.0]
C11 sessions=36 saves=144; removing one mixed-xref-order history session leaves 35 sessions and 138 saves (falsification asserted)
H draw=0 rejected=3 xref-kinds=table,stream pages=4
  rot=180 crop=[22.0033, 28.1183, 526.4454, 574.7048] text=REVIEW-98 off=[40.4486,22.3855] size=[134.4738,19.9918] s=9.56 Rect=[351.5229999999999, 532.3275, 485.99679999999995, 552.3193]
  rot=270 crop=[33.1617, 46.4109, 490.6626, 655.1204] text=REVIEW-35 off=[57.6035,44.5734] size=[126.4975,25.8756] s=11.09 Rect=[77.7351, 471.0194, 103.61070000000001, 597.5169000000001]
  rot=90 crop=[36.2949, 53.6899, 543.5871, 656.8248] text=REVIEW-51 off=[32.2769,48.9641] size=[110.0928,18.1877] s=9.46 Rect=[476.4353, 85.9668, 494.62299999999993, 196.0596]
  rot=0 crop=[55.2548, 23.3006, 487.30809999999997, 713.6322] text=REVIEW-83 off=[18.0373,11.3646] size=[124.7254,39.8158] s=9.21 Rect=[73.2921, 34.6652, 198.01749999999998, 74.48100000000001]
H draw=1 rejected=12 xref-kinds=table,stream pages=4
  rot=270 crop=[14.1406, 40.5225, 451.2493, 554.1573000000001] text=REVIEW-27 off=[11.0737,24.3961] size=[123.3628,31.6462] s=8.63 Rect=[38.536699999999996, 419.72080000000005, 70.18289999999999, 543.0836]
  rot=90 crop=[48.9025, 58.0117, 486.10889999999995, 631.5068] text=REVIEW-37 off=[10.7032,18.9956] size=[107.6265,38.4689] s=11.02 Rect=[428.64439999999996, 68.7149, 467.1132999999999, 176.3414]
  rot=180 crop=[20.1802, 15.2664, 462.3844, 587.5805] text=REVIEW-26 off=[44.2401,39.4917] size=[81.1265,39.4325] s=11.51 Rect=[337.0178, 508.65630000000004, 418.14430000000004, 548.0888]
  rot=0 crop=[51.4492, 32.2535, 552.3029, 671.0784] text=REVIEW-92 off=[48.5725,56.9221] size=[135.6434,30.2784] s=11.38 Rect=[100.0217, 89.1756, 235.6651, 119.45400000000001]
```

## Recomputed figures

- **C5:** The 16 handler × permission mask × opening role cells give 12 annotate-permitted edits and four refusals. Four cells distinguish annotate from modify-bit gating.
- **C7:** The six groups × six values give 36 placements. The exact binary ties format half-even (`54.0625 → 54.062`, `54.5625 → 54.562`, `57.0625 → 57.062`). Parsing the stored size produces the report’s corrected Tm values, `31.943` and `31.832`, for its two changed baselines. The probe also asserts the reported X-group outputs `18.688`, `18.188`, `21.188` and the `18.563` border operand.
- **C8–C10:** C8’s 32 cells split into 16 flush and 16 overrun cases. For the stated RB113 crop, the flush box ends at `576.5 pt`; the `(450.75,24)` box overruns by `0.25 pt`. A ceil-based upper bound accepts that request, while the row requires no proposal, so that guest is rejected by the route check. C9’s 576-cell product has 192 flush and 384 rejected overruns, with 544 cells beyond the 32 C8 witnesses. C10 has 32 signed endpoint/rotation combinations plus the extra 1,090 pt witness; both signed outer endpoints remain represented in the computed rectangles.
- **C11:** The explicit product is 3 handlers × 2 latest xref kinds × 2 ancestry kinds × 3 sequences = 36 sessions. The sequences contribute 3 + 6 + 3 saves each, or 144 total. Removing one mixed-order full-history session yields 35 sessions and 138 saves; the probe’s falsifiable count check changes as required.
- **Held draws:** Seeds `0x5018121300000000` and `0x5018121300000001` reproduce the report’s rejection counts and all four page values each. Each candidate is used with both latest xref kinds, table and stream. Their eight printed page lines match the committed report’s draws 0 and 1.

## Source checks and limits

At PDFCraft pin `80acbd07015b`, `crates/model/src/lib.rs:118–127` has the four matrices used by the probe; `crates/annot/src/modify.rs:41–45` has the three-decimal formatter; `crates/engine/src/edit/run.rs:76–82` gates comments on annotate permission; and `crates/annot/src/text_style.rs:33–41` reads stored DA size. These agree with the recomputed transform, rounding and permission cases. The local craft-libs clones did not contain the cited `9888a585552d` object, so I did not independently replay the COS writer’s object rows or whole-file hashes. I also did not run a PDFCraft session, the guest, a production runner, encrypted saves, or the PDF renderer. The count and geometry probe is a row-level recomputation, not a second PDF serialization harness.

Verdict PD034: accept f1642bc79376635d
