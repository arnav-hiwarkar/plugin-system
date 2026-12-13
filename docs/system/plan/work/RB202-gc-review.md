# RB202 · GC102 round 4 recomputation

I checked the committed Round 4 report and the candidate row. `xtask joins docs --hash gridcraft GC102 docs/system/plan/work/P17-gridcraft-gates` prints `1fc9f593309707c8`. Removing GC102 from both the candidate copy and installed study leaves identical TSV content. The Round 4 edit is confined to GC102's acceptance and evidence fields.

## Recomputations

I wrote a dependency-free Rust probe at `~/.cache/rb202-1213/src/main.rs`, SHA-256 `584ae4cb9435dc15eca904bbb3fa888d56b53c614c442fbdd3a2868cb2df841a`. It implements the report's SplitMix64 stream, bounded draws, rational least-absolute-deviation fit over pair slopes, and binary64 coefficient rounding. I built and ran it with `TMPDIR=/home/ash/.cache/rb202-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb202-1213/target cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb202-1213/Cargo.toml --release`. Output SHA-256: `86c6fa89c145f4bccba234ba2c5cf2f06eca60f0329010ed719653829750bb66`.

The probe prints each generator word for the two starting draw attempts. For seed 1213001 it prints `n=7`, x `[45693,45713,45735,45737,45748,45715,45708]`, y `[405,327,-411,245,472,215,89]`, H2 `45726`, and `(a,b,F2)` bits `41031B08AAAAAAAB`, `C00B555555555555`, `4071A95555555600`. For seed 1213002 it prints `n=8`, x `[46738,46747,46734,46717,46713,46746,46694,46705]`, y `[129,-210,231,-23,77,-186,312,-60]`, H2 `46697`, and bits `4116BA35D1745D17`, `C01FE0F83E0F83E1`, `4069907C1F07C000`. These starting inputs and outputs match the corresponding report blocks. The Round 4 report retains the Round 3 generator text and all eight draw blocks unchanged; the earlier RB169 review records end-to-end checks for seeds 1213001 and 1213002.

The added fixtures' primary values reproduce from the inputs:

- C24 starts from x `0..8`, y `1,3,..,17`, whose fit is `(1,2)` and whose dependent at H2=5 is 11. A text value in any named tail position must refuse typed numeric input. The C25 cold text and C25b blank starts similarly refuse; restoring a number returns `(1,2,11)`.
- C21 starts at `(1,2,11)`. After changing the last y from 9 to 8, the LAD objective is flat over a range of slopes, so a unique fit is absent. The stated refusal is consistent.
- C22's B1 fit is `a=-3/7`, `b=3/7`; at H2=5 its dependent is `12/7`. Rebinding to B0 on the same data has non-unique optimum, consistent with refusal, and rebinding back restores the B1 fit.
- C23's B1 fit is `(10000, 0.001)` before the transaction and `(9999.999, 0.001)` after adding 1 to every y. The dependent changes from 10000.005 to 10000.003999999999, matching the reported bits and delta.
- The `TailAnyTextBit` collision described in the report is value-equivalent: both states under a shared key contain a non-number in the tail and the oracle returns `#VALUE!` for both. The report correctly treats hit provenance as outside value-only credit.

I compared the Round 4 report's C19 sequence and nine-row floor table with RB169's recomputation. C19's initial, kept, edited, Undo and Redo states match; all floor rows and labels match. The exact cutoff table also matches the C7, C8, C14, C14b and C15 values recorded in RB168. The X71 counts remain 32 full pairs, 3 factorised pairs and M×B uncredited.

## Limits

This pass replayed the two draws' base generation and initial fits, not their full walk, third-value and return sequences; those sequences are printed unchanged from Round 3 and were end-to-end checked in RB169. I did not independently run the full 127-case probe or rebuild the six new host ablations. I did not run GridCraft, its adapter, XLSX save/reopen or the runner. C21m's transaction, 1904 round-trip outputs for the new cases, and X69 hit-count behavior remain unchecked here. These limits do not show a mismatch, unreplayable draw or infeasible case.

Verdict GC102: accept 1fc9f593309707c8
