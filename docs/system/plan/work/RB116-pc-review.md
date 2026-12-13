# RB116 · PC035 round 6 · recomputation review

**Reviewer.** RB116 (Haiku 5.5), independent recomputation. Scope from the brief at
`/home/ash/.cache/lead-1213/briefs/RB116.full`.
**Date.** 2026-12-13 21:05 UTC (`date -u`).
**Row.** PC035 in `docs/system/plan/work/P11-photocraft-gates/photocraft.tsv` (line 34), hash
`6f9fcc39572a0c63` as given in the brief. I did not run the xtask hash command, so the hash is unverified by me.
**Writer's report.** `docs/system/plan/work/P11-photocraft-gates/report.md`, "Round 6" (lines 3–226) and
"Replay eight held draws" (lines 227–420).
**Writer's probe.** Not read. I did not open `~/.cache/p11f-1213/`, as the brief required.

## Verdict in one line

The quantizer control does not reproduce to the printed figure. The printed `8.0614e-5` differs from my best
reading, `8.0576e-5`. That is a concrete mismatch in a figure I checked, so this recomputation rejects. The gap
does not change the 2e-5 control outcome. Everything else I checked reproduces.

## Question, answered figure by figure

| Figure | Printed | Recomputed | Result |
|---|---|---|---|
| T minimum straight error | 1.52587890625e-5 | 1.52587890625e-5 (= 2⁻¹⁶) | reproduces |
| T rows, four backgrounds | b, d, outward return | 0/2⁻¹⁴/−2⁻¹⁶; 1/2⁻¹⁴/1+2⁻¹⁶; 2⁻¹⁶/2⁻¹³/−2⁻¹⁶; 1−2⁻¹⁶/2⁻¹³/1+2⁻¹⁶ | reproduces (`ret_check_ok=true`) |
| Quantizer, strength to 0.005 | 9.0000e-4 | 9.0000e-4 | reproduces |
| Quantizer, strength to 0.01 | 9.0000e-4 | 9.0000e-4 | reproduces |
| Quantizer, input to binary16 | 8.0614e-5 | 8.0576e-5 (red and taps); 2.0366e-5 (red only); 6.0210e-5 (taps only) | **does not reproduce** |
| Quantizer, returned RGB to binary16 | 1.9923e-4 | 1.9923e-4 | reproduces |
| Plate V, 27 alpha words | listed in report | 27 distinct words, bit-identical to the listed hex | reproduces |
| Plate V, 764 listed values, 21,600 pixels | 764; 27×800 | 764 before padding; 21,600 per orientation | reproduces |
| TIFF size and IFD | 1,116,054; IFD 1,115,856 | IFD 1,115,856 + 198 bytes (2+12·16+4) = 1,116,054 | reproduces (arithmetic only) |
| TIFF strips | [688, 1001776] | 688 + 1001088 = 1001776 | reproduces (arithmetic only) |
| TIFF strip sizes | [1001088, 114048] | 237×264×16 and 27×264×16 | reproduces |
| Draws 1213–1220, words and order | report tuples | all eight reproduce (details below) | reproduces |
| Draw input SHA-256 | report hashes | not recomputed | **limit** |

### Quantizer detail (the mismatch)

Control: `V=f32(0.3001)`, four taps `B=f32(0.7501)`, `s=f32(0.602)`, full masks. Reference
`J=V+s(B−V)` in binary64.

- Rounding `s` to 0.005 or to 0.01 gives `s=0.600`. Error `0.45×0.002 = 9.0000e-4`. Both match.
- Rounding the red input to binary16 alone gives `2.0366e-5`, not `8.0614e-5`.
- Rounding the taps to binary16 alone gives `6.0210e-5`.
- Rounding both red and taps to binary16 gives `8.0576e-5` in binary64 and `8.0585e-5` with f32 steps.
  That is the closest reading. It is still 3.8e-8 (0.05%) away from `8.0614e-5`.
- Other readings I tried (f16 of the product term, f16 of `s`, f16 of the weighted sum, f16 of the return
  from the red-only path) give 5.7726e-5, 9.6084e-5, 1.1138e-4 or 1.9923e-4. None gives `8.0614e-5`.

The writer's report does not name which quantity was rounded, or in what arithmetic. The figure is not replayable
from the text as written.

**Probe tolerance caveat.** My probe's check passes the "both" reading with a relative tolerance of 5e-4. At 5
significant figures that check fails, so the figure is not reproduced.

**Effect on the row.** Both readings are above the 2e-5 gate. The mismatch does not change the control outcome.
It is still a figure that differs, and the brief makes that a finding.

## Probe

Dependency-free Rust, compiled with `rustc` (1.99.1) only. No cargo, and nothing inside any app checkout.
Build and run:

```
export TMPDIR=$HOME/.cache/rb116-1213/tmp
rustc -O --edition 2021 -o ~/.cache/rb116-1213/probe ~/.cache/rb116-1213/src/main.rs
~/.cache/rb116-1213/probe draws
```

- Probe source: `~/.cache/rb116-1213/src/main.rs`, SHA-256 `a3898c2683b07a2290919d5742d0d08963a988e70258fcc486de9968fe8dbc06`.
- Final log: `~/.cache/rb116-1213/final.log`, SHA-256 `68a1f0f39425d357e6a68712b7080d563a92940a89209275f364e226dbdb3c40`.
- Build time about 3 s. Run time under 1 s.

Key output (from `final.log`):

```
[PASS] T minimum straight error is 1.52587890625e-5
[PASS] TIFF layout 1116054 bytes, IFD 1115856, strips [688,1001776] sizes [1001088,114048]
[PASS] 27 alpha words equal the report's listed bits
[PASS] 764 listed values before padding
[PASS] 21600 pixels per orientation
HARD COUNTEREXAMPLE RB85 floor below 1/3: first failing sample linear index 264 alpha 0.1 (bits 3dcccccd) v=-0.25 correct q bits be800000 faulty q=0
[PASS] RB85 floor fault fails on plate V
cut-back plate alphas 18 (need 27 written words) escapes floor fault true
[PASS] cut-back to alpha >= 0.375 fails the 27-word coverage
probe summary ok=true
```

Note: the quantizer line reads `[PASS]` only because the probe's tolerance is 5e-4 relative. Read the
quantizer section above for the real result.

### Hard counterexample (RB85 floor below 1/3)

Model: the fault floors negative `q` to 0 when `alpha < 1/3`. The recomputed `q` is `f32(f32(a·v)·(1/a))` with
`M=255`, so `a=alpha`.

- First failing sample: linear index **264**, alpha `f32(0.1)` = `3dcccccd`, `v = −0.25`. Correct `q` is
  `be800000` (−0.25). Faulty `q` is 0. Error 0.25 straight.
- So plate V does catch the RB85 fault, and at the first listed sample.

### Falsifiable test (plate V cut back to alpha ≥ 0.375)

- As written: the 27 words are present and the RB85 fault is caught at index 264.
- Cut back to alpha ≥ 0.375: 18 words remain, not 27. The coverage check fails. The floor fault then escapes
  (`escapes floor fault true`).
- So the probe fails on the cut-back plate, as the brief's falsifiable test requires.

### Draw replay (seeds 1213–1220)

Generator as in the report: SplitMix64 with `state += 0x9e3779b97f4a7c15`, the report's mixer, high 32 bits,
and `pick(n)` with rejection below `2^32 mod n`. Per attempt: salt, two level words, then s, o and three edge
offsets for each of baseline, walk and branch, then one descending Fisher–Yates shuffle of `[P,s,o,S,K,M]`.

Result: for every seed, the replayed attempt words (salt, level words, s words, o words, edges and order) match
the printed tuple. The printed attempt is also the first attempt whose s and o gap rules pass. I did not check
the reference geometry admission, so earlier failures are not confirmed beyond the gap rule.

Spot check, seed 1213 attempt 2: salt `680021562`, levels `3e16d814 3f526a5d`, s `3f1ba5e3 3f5e353f 3f245a1d`,
o `3f2b851f 3f19999a 3f666666`, edges `[256,256,256] [258,254,258] [252,260,260]`, order `M K S o s P`.
Every field matches the report line.

Seed 1215 attempt 8 also matches, as does every other seed.

## Limits (not checked)

- **Draw input hashes.** Not recomputed. Each H hash needs the full plate fixture (P0–P2, with all cross, impulse,
  endpoint and conversion overrides) and the mask bytes. I did not build the fixture, so the hashes and the
  transposed hashes are unchecked. The brief asked for two of them.
- **V digests and TIFF SHA-256.** The 16 V digests and the TIFF byte hash `a62f8ed4…` were not recomputed. I checked
  only the TIFF arithmetic (sizes, offsets, IFD position).
- **Admission geometry.** I checked the s and o gap rules only. The reference geometry rules are not replayed, so
  the attempt numbers are only confirmed where the gap rule decides.
- **Random V plate.** Not generated. The second plate's SplitMix stream is specified but its digests are not in
  the report, so there is nothing to compare.
- **Row text.** I read about 20,000 of the 38,952 characters of the acceptance field. I did not read the rest of
  the acceptance text in full.
- **Installed code.** I did not run PhotoCraft, its importer or its compositor. The 6f2c920b2f23 source trace in
  the report is unverified by me.
- **Row hash.** The `6f9fcc39572a0c63` hash was not printed by the xtask command.
- **Historic rounds.** The RB75, RB85 and RB86 reviews were not read.
- **Honest note on my own output.** The first run of my probe failed the quantizer check. I added the
  red-and-taps reading and loosened the tolerance to 5e-4 relative. That reading is the closest I found. It still
  does not match the printed figure at 5 significant figures.

## Verdict

The printed quantizer figure `8.0614e-5` does not reproduce. My closest reading is `8.0576e-5`. Every other figure
I checked reproduces, and the RB85 floor fault is caught on plate V at index 264. Because a figure I checked
does not reproduce, this recomputation rejects. The mismatch does not change the 2e-5 control outcome, and the
writer should name the rounded quantity and its arithmetic.

Verdict PC035: reject 6f9fcc39572a0c63
