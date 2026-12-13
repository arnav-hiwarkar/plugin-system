# RB122 · GridCraft GC102 round 2 recomputation

Reviewed the GC102 row in `docs/system/plan/work/P17-gridcraft-gates/gridcraft.tsv` and the committed Round 2 section of `docs/system/plan/work/P17-gridcraft-gates/report.md`. The row hash command printed `365eef93375239b1`.

## Recomputations

I wrote a dependency-free Rust probe before opening the writer's `~/.cache/p17b-1213/` files. The probe enumerates pair-defined candidate lines, compares exact integer-scaled absolute-residual sums, and converts the winning rational coefficients to binary64. It also implements the stated SplitMix64 draws and bounded walk for two report seeds.

The C7/C8/C9 ratios match the row and report:

- C7 slope: `2.0382322496459e-9` relative (`10480/46757` to `10493/46815`); the intercept stays `-500`.
- C8 intercept: `2.1348818268763e-9` relative (`10000` to `468409999/46841`); the slope stays `1/46841`.
- C9 slope: `2.0382322496459e-9` relative, matching C7. C9 intercept also changes, by `9.1326946005665e-13` relative. The reported `2.0332e-9` is a conservative lower bound for the discriminating coefficient change in each of C7–C9, not a lower bound on every changed cell; each case has a changed spill coefficient above `2.0382e-9`. The report does not show how it selected the extra margin below the recomputed minimum.

For C4 (f)–(k), I recomputed each numeric fit state from its specified numeric vectors. Each is uniquely `a=1, b=2`, giving `F2=11` at `H2=5`. Each specified text or blank state is refused under the row's non-number refusal rule; the numeric states after the return edits recover the same fit. The transition order includes both single-cell and multi-cell edits, and the history script crosses the transitions in both directions as stated.

The report lists 28 X71 pairs: 23 full products and five factorised pairs. The 23 full products are the ten listed R/M/T/B/C/H interactions, the seven S-with-each-other-axis pairs, and the six D-with-R/M/T/B/C/H pairs. The remaining five are R×T, M×T, R×B, M×B and C×B.

The first two report draws reproduce from seeds `1213001` and `1213002` (base seed `1213000`, draw offsets 1 and 2). For both, my probe matched all printed `n`, `D`, x/y vectors, `H2`, output bits, walk order, all walk values and tags, the history sequence, third edit and return list. Neither required repair. The 1904 twin outputs also match: translating x and H2 down by 1462 preserves b and F2. For draw 1213001 the intercept is `151517.91666666666` (`41027EEF55555555`); for draw 1213002 it is `360713.75757575757` (`4116042707C1F07C`), matching the report.

## Probe command and output

Source SHA-256: `665482615e56aec2ea63df08c3fdfe0d6b0f6230e19ed65e994fcf91d1b42790` (`~/.cache/rb122-1213/src/main.rs`). Full captured output is in `~/.cache/rb122-1213/probe-output.txt`.

```sh
TMPDIR=/home/ash/.cache/rb122-1213/tmp \
CARGO_TARGET_DIR=/home/ash/.cache/rb122-1213/target \
cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb122-1213/Cargo.toml
```

Selected output, including the two full walk witnesses:

```text
C7 relative b change=2.0382322496459e-9
C8 relative a change=2.1348818268763e-9
C9 relative a change=9.1326946005665e-13, b change=2.0382322496459e-9
seeds=0..19999 base_invalid=545 repaired=545 infeasible=0
C4f fit: a=1/1 b=2/1
C4f text: invalid-or-nonunique
C4f restored: a=1/1 b=2/1
C4g fit after x edit: a=1/1 b=2/1
C4g text: invalid-or-nonunique
C4h text: invalid-or-nonunique
C4h still text after B5=8: invalid-or-nonunique
C4h transaction restores: a=1/1 b=2/1
C4i fit: a=1/1 b=2/1
C4i blank: invalid-or-nonunique
C4i restored: a=1/1 b=2/1
C4j fit: a=1/1 b=2/1
C4j blank transaction: invalid-or-nonunique
C4k blank: invalid-or-nonunique
C4k still blank after B5=8: invalid-or-nonunique
C4k fit restored: a=1/1 b=2/1
C8 ablation: row_probe_passes=true without_C8_probe_fails=false anchor_only_fault_passes_without_C8=false
C8 ablation: row_probe_passes=false without_C8_probe_fails=true anchor_only_fault_passes_without_C8=true
DRAW 1213001 n=7 D=45691 x=[45693, 45713, 45735, 45737, 45748, 45715, 45708] y=[405, 327, -411, 245, 472, 215, 89] H2=45726 outputs=156513.08333333334303461(41031B08AAAAAAAB),-3.41666666666666652(C00B555555555555),282.58333333334303461(4071A95555555600)
 order=[0, 6, 13, 7, 11, 1, 8, 4, 9, 3, 12, 10, 5, 2]
 walk=[(0, 45713, "changes"), (6, 45733, "changes"), (13, 433, "changes"), (7, -94, "changes"), (11, 360, "changes"), (1, 45692, "changes"), (8, -245, "changes"), (4, 45720, "changes"), (9, 257, "changes"), (3, 45719, "changes"), (12, -51, "keeps"), (10, 134, "changes"), (5, 45740, "changes"), (2, 45723, "changes")]
 history=Undo1 Redo1 Undo2 Redo2 Undo1 third=(2,45701,changes)
 return=[(2, 45735), (5, 45715), (10, 245), (12, 215), (3, 45737), (9, -411), (4, 45748), (8, 327), (1, 45713), (11, 472), (7, 405), (13, 89), (6, 45708), (0, 45693)]
DRAW 1213002 n=8 D=46687 x=[46738, 46747, 46734, 46717, 46713, 46746, 46694, 46705] y=[129, -210, 231, -23, 77, -186, 312, -60] H2=46697 outputs=372365.45454545452957973(4116BA35D1745D17),-7.96969696969696972(C01FE0F83E0F83E1),204.51515151513740420(4069907C1F07C000)
 order=[14, 4, 5, 13, 11, 1, 3, 6, 10, 2, 12, 0, 7, 15, 9, 8]
 walk=[(14, -103, "changes"), (4, 46690, "changes"), (5, 46747, "changes"), (13, -233, "changes"), (11, -72, "changes"), (1, 46702, "changes"), (3, 46694, "changes"), (6, 46720, "changes"), (10, -316, "changes"), (2, 46703, "changes"), (12, -297, "changes"), (0, 46719, "changes"), (7, 46732, "changes"), (15, -50, "changes"), (9, 194, "changes"), (8, -235, "changes")]
 history=Undo1 Redo1 Undo2 Redo2 Undo1 third=(8,-139,changes)
 return=[(8, 129), (9, -210), (15, -60), (7, 46705), (0, 46738), (12, 77), (2, 46734), (10, 231), (6, 46694), (3, 46717), (1, 46747), (11, -23), (13, -186), (5, 46746), (4, 46713), (14, 312)]
```

## Pin and limits

The cited GridCraft source paths were read at `b47485df8184`. I compared the cited files against the seam-check revision `607466faeaf4`; all compared files were identical. `write_back` receives a `HashMap<Key, Value>` at `crates/calc/src/recalc.rs:653–659`, and history rebuilds calculation state and increments revision in `crates/engine/src/cmd/edit.rs:195–240`, consistent with the row's source claims. The xlsx reader's non-Python spill-child handling is at `crates/xlsx/src/sheet_read.rs:986–1002`.

I did not run GridCraft, an adapter, the guest or the X69 recorder. I did not independently reconstruct every X71 cell-level product or every draw beyond the first two; those are limits of this recomputation, not evidence against the row. The 20,000-seed sweep used my seed range `0..19999`; it found zero infeasible draws.

Verdict GC102: accept 365eef93375239b1
