# PX18 · Pixel round 18 · AE029 and PR071 strength domain · 13 December 2026 UTC

Written 22:21–22:40 UTC by PX18b (restart of PX18). Rows: EffectCraft AE029 `3422376312644699` → `3d018c179f650b19`; FilmCraft PR071 `872123ef68256186` → `8e0ecea74329c403`. Pins: plugins-effectcraft `c365cc90aa69`, plugins-filmcraft `05825bc05f5a`. Inputs: [AX3](../AX3-carveout-check.md), [AX4](../AX4-escape-confirm.md), [AX1](../AX1-admission-audit.md), [AX2](../AX2-admission-confirm.md), [PX17](../PX17-pixel-round17/report.md), [PX16](../PX16-pixel-round16/report.md).

**Answer: yes, with one declared residual.** Both rows now credit strength on the full Coverage v1 range [0,1]. A fixed 1001-point strength net at pitch 0.001 includes the endpoints 0 and 1. It rejects AX3's snap guest, AX4's 0.5 cap and 0.398 hold guests, and three new endpoint and range guests. The round-17 schedule rejects none of these six (measured). Both draw bands are gone: the 0.005-grid band in both rows and PR071's binary16 band in [9,10]. Each draw proposes strengths on the whole 0.001 grid of [0,1]. Admission now reads only the reference. All 836 round-16/17 catalogue entries and the 12 new ones are rejected on the fixed set, the weak set and every one of the 16 regenerated draws. The reference passes every check.

The hard counterexample is a guest that is exact on every net point and wrong only between them. The net does not catch it (measured: 0 of 1001). Under amended X70(2), the rows declare strength bands narrower than 0.0011 uncredited. Each live draw also adds two free strengths with no admission. In the model these catch rounding to the net with eight-draw pass probability 8.7e-15 (AE029) and 1.4e-16 (PR071). They catch a snap within 0.0009 of the 0.005 grid with pass probability 0.016 and 0.015. Those last figures are exposure only, not credit.

## Strength credit and witnesses

**Credit sentence** (both rows, at the draw rule): “Credited strength domain: every strength in the full Coverage v1 range [0,1].” The [Range] clause states the closure: “Strength credit: a strength-only fault on this plate is credited when its error exceeds 1e-5 throughout some strength interval wider than 0.0011 in [0,1]. Narrower strength bands between net points, such as a snap within 0.0009 of the 0.005 grid or rounding to the net itself, are uncredited beyond what the free strengths expose.” Why 0.0011: the real ticks k/1000 are 0.001 apart, and rounding each to f32 moves it by less than 6e-8. So any interval wider than 0.0011 contains a stored net point with margin.

**Fixed witnesses.** [Range] runs at k/1000, k=0..1000, rounded once to nearest f32. That is 1001 strengths per guest route. It covers 0, 1, 0.331, (0.398,0.5) and (0.5,1), and it still includes 0.25 and 0.50. The ramp plate is unchanged: 1376 samples, maximum channel gap 0.007637024 (AE029) and 0.012000561 (PR071) linear, both below δ=0.01201. In the probe the reference matches an independent per-sample Coverage v1 expectation bit for bit at all 1001 strengths (`strength::verify`). At strength 0 it returns the input unchanged.

**New wrong implementations** (measured on the [Range] plate; error is the maximum RGBA difference, in linear units):

| Guest | Source | Net strengths that reject it | First witness, error | Round-17 schedule rejects |
|---|---|---:|---|---:|
| Snap to nearest 0.005 multiple within 0.0015 (AX3; 0.0015 keeps it inside the old band on f32) | [AX3](../AX3-carveout-check.md#L24) | 400 | 0.001: 0.001000404358 AE, 0.001667022705 PR | 0 |
| Clamp strength to at most 0.5 | [AX4](../AX4-escape-confirm.md#L52) | 500 | 0.501: 0.001000404358 AE, 0.001666665077 PR | 0 |
| Hold 0.398 on (0.398,0.5) | [AX4](../AX4-escape-confirm.md#L54) | 101 | 0.399: 0.001000404358 AE, 0.001667022705 PR | 0 |
| Hold 0.5 on (0.5,1) | this round | 499 | 0.501: same as cap | 0 |
| Raise strength 0 to 0.0005 | this round | 1 (s=0) | 0.000500000024 AE, 0.000833511353 PR | 0 |
| Use 0.999 above 0.9995 | this round | 1 (s=1) | 0.001000404358 AE, 0.001666665077 PR | 0 |

The round-17 schedule is 39 values: the 28 legal strengths, 0.25, 0.50 and the nine fixed strengths and edits. **Ablation:** take away the new net and every guest above passes, because that schedule rejects none of them. Take away s=0 or s=1 alone and the matching endpoint guest passes (the probe asserts both). The snap, cap and hold guests are each rejected at 101 or more net points, so removing any one fixed sample leaves them rejected. AX3's falsifier reproduces exactly: an isolated opaque red 2 at f32(0.331) gives clear-neighbour error 0.000111110508 linear against 1e-5. With AX3's original threshold of 0.002, the round-17 schedule already rejects the guest at 17 values. This is AX3's f32 boundary effect, so the catalogue entry uses 0.0015.

**Uncredited, measured.** Two guests pass all 1001 net points: rounding strength to the 0.001 net, and snapping within 0.0009 of the 0.005 grid. They fall in the declared sub-0.0011 residual. The live free strengths give exposure only. Over 10⁶ modelled draw pairs, using the brightest ramp sample (excess 9 for AE029, 15 for PR071), the per-draw catch rates are 0.9825 and 0.9896 for net rounding and 0.4042 and 0.4107 for the 0.0009 snap. That gives eight-draw pass probabilities of 8.680e-15, 1.403e-16, 1.588e-2 and 1.454e-2.

## AX3 and AX4 findings and their closing clauses

| Finding | Closing clause |
|---|---|
| AX3 AE029: near-grid snap passes with probability 1 (0.331, 0.000111110508) | Credit sentence plus [Range] net; draw band deleted. `AE029-strength-near-grid` is rejected at 400 net points on every run. |
| AX3 PR071: same snap | Same, `PR071-strength-near-grid`. |
| AX3 PR071 binary16 clause: no escape, but a draw restriction | Rule deleted. The [9,10] impulse is now uniform over all 1,048,577 f32 words in [9,10], with no binary16 exclusion. The fixed set keeps 9.9765625 (exact in binary16) and the weak and fixed (2,1) value 9.97265625 (off-half). |
| AX4 scope ambiguity (readings a–c) | Reading (c) adopted by the credit sentence, per the lead ruling. |
| AX4 cap at 0.5 passes with probability 1, 0.0556 wrong at s=1 | `strength-cap-half` and `strength-hold-high` rejected on (0.5,1]. Endpoint 1 is fixed. |
| AX4 0.398 hold in the gap below 0.50 | `strength-hold-0398` rejected at 0.399–0.499 (101 points). Checked: the first run's note was right that nothing scheduled lay in (0.398,0.5). |
| AX4 “with the band deleted the snap hosts pass eight draws with 4.7e-6 / 6.8e-8” | Superseded. The net rejects them with probability 1. |
| X70(7), AX1/AX2: no excluded fault-exposing neighbourhood | The strength proposal covers the whole 0.001 grid of [0,1]. Free strengths have no admission at all. The remaining admission reads only the reference (see the generator section below). |

Each row's null now also names strength that “snaps near that grid, or is clamped or held anywhere in [0,1]” (AE029) or “is rounded, snapped near a grid, clamped or held anywhere in [0,1]” (PR071). PR071's evidence column gains a round-18 note, because its round-3 note mentions the old held strengths 0.33–0.40.

**Row diff.** Only column 10 of each row changes, plus column 12 of PR071. Three sentences are replaced in each row: the s_i draw rule, the first [Range] sentence, and the null item. PR071 also changes its [9,10] impulse rule. Every other row in both studies is byte-identical to the installed `joins/effectcraft.tsv` and `joins/filmcraft.tsv`.

## Generator, admission and every draw

**Generator** (the stated rule, as run in `~/.cache/px18b-1213/src/strength.rs`). Use SplitMix64 with unsigned wrapping. Add 0x9e3779b97f4a7c15 to the state and copy it to z. Set z=(z xor z≫30)×0xbf58476d1ce4e5b9, then z=(z xor z≫27)×0x94d049bb133111eb, and return z xor z≫31. pick(n) discards outputs below 2⁶⁴ mod n and returns the next output mod n. For draw j set state = 0xAE029018_00000000+j (AE029) or 0xF0710018_00000000+j (PR071).

- **Free strengths.** Use a separate state, the draw state xor 0x4000000000000000. Draw f_u = pick(16777217)/16777216 and f_b = f32 from bits pick(0x3f800001). They are drawn once per draw and never admitted or redrawn.
- **Proposal loop** on the main state, in order:
  1. Draw n distinct ticks by pick(1001), redrawing a repeat: n=9 for AE029 (s0,s1,s2, A-U, B-U, A-V, A-T, B-V, B-T), n=4 for PR071 (s0,s1,s2,s′). Strength = tick/1000 as f32.
  2. PR071 only: high = f32 from bits 0x41100000+pick(1048577).
  3. Phase = pick(1019).
  4. Third opacity = (60+pick(10))/100 for AE029, (20+pick(21))/100 for PR071.
  5. Order: start from 0134562 (AE029) or 0234561 (PR071) and, for i=5 down to 1, swap positions i and pick(i+1).

**Admission, in order** (reference only):

1. Cluster saturation for each s_i. AE029: 3(ingress(10)−1)·s/9 > 1.001. PR071: ((9.9765625−1)+(high−1)+15 for s0, or +11.5 for s1 and s2)·s/9 ≥ 1.
2. AE029 only: (11,70) and (27,70) must stay below −2e-5 after the first and second Coverage pass. Check every A value {s0,U,V,T} with every B value {s1,U,V,T}, at walk opacities 0.70, 0.76, 0.80 and the drawn third, on the signed sub-fixture: 4 at (12,70), opaque red −0.5 at (11,70), opaque green −0.5 at (13,70), (−0.25,0,0,0.5) at (27,70) and 2 at (28,70). Also check unscaled at (s0,s1).
3. If either fails, continue the same stream with the next proposal.
4. Then build the full fixture and apply every round-16/17 assertion. These include source legality, pairwise-different plates, partial-alpha gain on P0 (PR071; now checked on every draw), the 2e-5 history margins, padding, bands and every catalogue rejection. The probe aborts on any failure. No abort occurred.

Rejection excludes no strength-fault neighbourhood: strength-value faults are exposed by the fixed net and by f_u and f_b, which have no admission. Step 1 rejects base strengths at or below 0.3337 (AE029) and below about 0.28–0.32 (PR071). There the cluster discriminator would vanish, so this restricts only the history fixture. Joint faults of history state and low strength stay uncredited under each row's “unproved pairs” sentence.

Strengths are in thousandths; f words are hexadecimal f32. “Attempt” counts proposals up to and including the admitted one. “Min” values are the minimum history change over 2,059 pairs and the minimum padding substitution, both in linear units. “via net”: the drawn s0 lies on the 0.01 or 0.005 grid, so the catalogue's unconditional quantizer is the identity on that draw's plate. The [Range] net rejects it on that draw instead (errors 0.008335113525 for 1/100 and 0.003334045410 for 1/200).

**AE029**

| j | Attempt | s0,s1,s2 · A U,V,T · B U,V,T | Phase | Third | Order | f_u | f_b | History min | Padding min | Note |
|---:|---:|---|---:|---:|---|---|---|---:|---:|---|
| 0 | 2 | 481,832,370 · 568,233,337 · 705,784,087 | 276 | 0.61 | 3501462 | 3dc7d5d8 (0.0975758433) | 3e8dbabb (0.276815265) | 0.018097341061 | 0.010412648320 | – |
| 1 | 6 | 362,474,672 · 219,441,585 · 094,526,896 | 340 | 0.65 | 0641532 | 3ef39a0e (0.475784719) | 0202b11e (9.60172174e-38) | 0.062613844872 | 0.010236620903 | – |
| 2 | 49 | 536,368,719 · 543,303,241 · 991,505,300 | 323 | 0.68 | 0534612 | 3eb84916 (0.359932601) | 1b899fbf (2.27679823e-22) | 0.003157347441 | 0.010346382856 | – |
| 3 | 4 | 422,568,471 · 601,579,627 · 347,769,832 | 771 | 0.62 | 3560142 | 3f2c2741 (0.672473967) | 1456d770 (1.08467265e-26) | 0.019699752331 | 0.011807356030 | – |
| 4 | 9 | 543,521,982 · 704,447,367 · 030,491,287 | 162 | 0.66 | 0653412 | 3e95eabe (0.292806566) | 2dd07860 (2.37003195e-11) | 0.069999247789 | 0.014662146568 | – |
| 5 | 36 | 502,871,887 · 416,618,190 · 029,658,408 | 431 | 0.65 | 5043162 | 3f0ac7df (0.542112291) | 2cc8f957 (5.71202417e-12) | 0.037386715412 | 0.014018489048 | – |
| 6 | 7 | 532,465,424 · 381,366,141 · 943,758,610 | 48 | 0.66 | 5430612 | 3efe2a7a (0.49641782) | 3daf43fe (0.0855789036) | 0.068814009428 | 0.011863350868 | – |
| 7 | 3 | 518,734,417 · 711,330,024 · 703,576,036 | 324 | 0.64 | 6130542 | 3f65339e (0.895318866) | 14de5a72 (2.24519459e-26) | 0.014206528664 | 0.011859774590 | – |

**PR071**

| j | Attempt | s0,s1,s2,s′ | High word (value) | Phase | Third | Order | f_u | f_b | History min | Padding min | Note |
|---:|---:|---|---|---:|---:|---|---|---|---:|---:|---|
| 0 | 1 | 290,817,403,697 | 4118f0a1 (9.55874729) | 331 | 0.24 | 0362451 | 3f315671 (0.692725241) | 3b872afb (0.00412499672) | 0.042695760727 | 0.008129797876 | 1/100 and 1/200 via net |
| 1 | 2 | 592,643,887,070 | 41172e76 (9.448843) | 807 | 0.21 | 0235461 | 3ef88924 (0.4854213) | 251e3ed2 (1.37255998e-16) | 0.005643743090 | 0.016612060368 | – |
| 2 | 3 | 754,738,540,806 | 411a6cb1 (9.65153599) | 542 | 0.20 | 5036421 | 3f5cc730 (0.86241436) | 33069372 (3.1333407e-08) | 0.051985979080 | 0.015299376100 | – |
| 3 | 9 | 449,879,401,644 | 411684ba (9.40740395) | 962 | 0.26 | 5460231 | 3e826c0e (0.254730642) | 155cf002 (4.4617979e-26) | 0.044567726552 | 0.011165402830 | – |
| 4 | 1 | 385,810,771,980 | 411d51dd (9.83248615) | 308 | 0.33 | 5603421 | 3f758982 (0.959129453) | 3f08e5d8 (0.534757137) | 0.048497088253 | 0.010939221829 | 1/200 via net |
| 5 | 4 | 294,789,693,003 | 411d14ed (9.81760883) | 290 | 0.28 | 3604251 | 3e9f656e (0.311320722) | 231b9c7b (8.43570286e-18) | 0.000178813934 | 0.008210031316 | – |
| 6 | 2 | 331,814,604,637 | 411cd184 (9.80115128) | 665 | 0.28 | 2560341 | 3f1514bf (0.58234781) | 23e8ad04 (2.52267654e-17) | 0.047677516937 | 0.009288161993 | – |
| 7 | 1 | 426,392,768,904 | 41138398 (9.21962738) | 312 | 0.38 | 3504621 | 3d4e9610 (0.0504360795) | 1e378037 (9.71445354e-21) | 0.046451169997 | 0.010904192924 | – |

On each draw the probe checked the isolated red 2 at f_u and f_b (red and alpha s/9 at the neighbour, all values finite). It also evaluated the eight strength guests on the ramp at both free strengths. The per-draw catch flags are in `final.log`. For example, AE029 j=1 f_u 0.4758 catches the near-grid, hold-0398 and net-rounding guests. Fixed-set constants, plates, line words and the converter streams are unchanged; see [PX17 replay](../PX17-pixel-round17/report.md#replay-from-repository-data) and [PX16 replay](../PX16-pixel-round16/report.md#replay-from-the-repository).

## Probe output and validation

**Probe** [measured]. Rust 1.99.1, dependency-free, in `~/.cache/px18b-1213/`. `build.py` regenerates `src/` from the round-17 probe `~/.cache/px17-1213/src` (read only) and `patch.py` adjusts it. The new code is `src/strength.rs`, which was reviewed line by line after the first run's draft. The first PX18 run had dropped every check except geometry on draws and stubbed out a CV29 hook. This round restores the full per-draw schedule, so every catalogue ID is checked on every draw. It also fixes one oracle assertion: neighbour alpha must use min(1,·) when excess×s/9 exceeds 1, which happens for PR071 red 16 above s=0.6. SHA-256 of `LC_ALL=C sha256sum Cargo.toml Cargo.lock src/*` is `5869c72fe645bc0897400f24103063e96377c6e39c03430575c7b3b7b843a55a`. `src/strength.rs` is `0ca1c9d7c5b9cb1a79f98450744a0d35d7c7ed44f7c8791d7ff05b6ea9a8dce3`. Run `bash run.sh --samples --emit`: exit 0, log `final.log` (861 lines) `b2c94e6d5d97c05b718507766b91a27e988da089ce406c00e1aee948b65154c0`. `bash run.sh --exposure` printed the four exposure lines above.

~~~text
strength-near-grid net catches 400 of 1001, first 0.001 error 0.001000404358, max 0.001000404358, round-17 schedule catches 0
strength-cap-half net catches 500 of 1001, first 0.501 error 0.001000404358, max 0.500000000000, round-17 schedule catches 0
strength-hold-0398 net catches 101 of 1001, first 0.399 error 0.001000404358, max 0.101000010967, round-17 schedule catches 0
strength-floor-zero net catches 1 of 1001, first 0.000 error 0.000500000024, max 0.000500000024, round-17 schedule catches 0
strength-top-short net catches 1 of 1001, first 1.000 error 0.001000404358, max 0.001000404358, round-17 schedule catches 0
strength-hold-high net catches 499 of 1001, first 0.501 error 0.001000404358, max 0.499000012875, round-17 schedule catches 0
strength-floor-zero ablation: removing strength 0.000 lets it pass the net
strength-top-short ablation: removing strength 1.000 lets it pass the net
isolated red 2 at 0.331 near-grid clear-neighbour error 0.000111110508
strength-snap-net net catches 0 of 1001
strength-near-grid-narrow net catches 0 of 1001
unassociated minimum over all positive strengths 0.000710683584
1376 pitch-3 samples × 1001 strengths, max RGBA gaps [0.007637024, 0.001054585, 0.00069093704, 0.00072675943]
474 mutually distinct catalogue IDs rejected
all fixture checks passed and catalogue matches byte for byte
~~~

That excerpt is AE029 fixed. PR071 fixed gives the errors in the table above, an unassociated minimum of 0.001245421590 and 374 IDs. Compared with the round-17 `final.log`, the fixed and weak blocks of both rows differ only in these [Range] lines and the ID counts. The CV26/CV27 discriminators (partial-alpha 0.014977782965, history, padding, bands, ProRes, half probes) print the same values. The weak set reproduces the fixed IDs exactly, and every draw prints `missing []`. The `straight-threshold` entry is still rejected, with a minimum of 0.000710683584 (AE029) and 0.001245421590 (PR071) over positive strengths.

**Catalogue.** `catalogue.tsv` SHA-256 `3d1656a8640499faa883e170e0fe7f0120bd4f6d9d96a1a6477da8f4fd79cd82`. It is round 17's 836 lines, byte for byte, plus 12 new plate entries (six per row, clause Range). Totals: AE029 474 (351 plate, 123 host), PR071 374 (308 plate, 66 host), 848 in all.

**Scratch validation** [measured, 22:37 UTC]. Set X=`tools/xtask/target/debug/xtask` from plugins-home and S=`~/.cache/px18b-1213/val`.

1. Copy the installed `joins/` and `gates/` to S. Install both studies. Put the two gate files under S/gates with reviews `CV30-gates-confirm.md=correctness,CV31-gates-confirm.md=correctness`.
2. `$X joins docs --hash` gave `3d018c179f650b19` (AE029) and `8e0ecea74329c403` (PR071).
3. `$X joins docs` and `$X joins docs "$S/joins"` gave identical 787-line reports, SHA-256 `98648601c1f031495937a3a203be43c73753caf546537031fdbebcf25603dc7d`. No seam-count cell changed.
4. `--gates effectcraft` and `--gates filmcraft` on `$S/joins` each exited 1. The only diagnostics were eight missing CV30/CV31 reviews per app.
5. With stand-in S/work/CV30 and CV31 files naming both accepted hashes, both commands exited 0. The stand-ins were then deleted.
6. `$X seams "$S/joins" ..` printed `seams 780 verified`.

The two real reviews, CV30 and CV31, are still required.

## What stays uncredited

- Strength bands narrower than 0.0011 between net points, including net rounding and sub-0.001 snaps near the 0.005 grid. The free strengths give exposure only (probabilities above).
- Joint faults of strength with content, history state or route beyond the explicit cases. In particular, history-fixture strengths below the cluster threshold are never combined with the walk (row residual “Unproved pairs and faults needing three or more axes”).
- The opacity draw ranges ([0.60,0.80] for the AE029 walk, [0.20,0.80] for PR071) and other non-strength draw intervals. These were not examined against X70(7) in this round.
- Everything in PX17's and PX16's uncredited lists. No app, guest module, RN2 mediator, cache, GPU or file path ran; this is model arithmetic only. X69 stays open. A live run still needs the frozen proposal law, eight independent admissions per row, recorded bytes and replay.
- Not checked by me: an independent second implementation of the new generator, since only the probe's own SplitMix64 ran. I also did not recompute AX4's 4.7e-6 and 6.8e-8 figures, which this round supersedes.
