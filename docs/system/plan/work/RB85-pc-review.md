# RB85 · PhotoCraft PC035 round 5

13 December 2026, 20:18–20:34 UTC · P5/PC-R1 · claude-opus-5-5 high. The prescribed hash command printed `e1f6a25e81c26388`, which matches the proposed manifest. I wrote the findings below from the row, the pinned sources and my own probes before I read `report.md`. [PC035](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/P11-photocraft-gates/photocraft.tsv:34) · [Manifest](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/P11-photocraft-gates/gates-photocraft.tsv:2)

**Result.** One wrong host passes with probability 1, outside every declared residual. It alone rejects the round.

- **The conversion plate stops at alpha 0.375 (measured).** A TIFF writer, PhotoCraft reader or straight conversion can floor negative RGB, or clip RGB above white, only where the written alpha is below about 1/3. That host passes every case. The fixture delivers positive alpha down to 0.1618, but it never delivers out-of-range RGB below alpha 0.338.

Two more wrong implementations pass but do not decide the verdict. One is a highlight clamp that acts only on in-range inputs: eight unconditioned draws miss it with probability 0.023. The other is a writer that pads the IFD differently: no consumer can see the change. Everything else in the brief fails as it should. The positive control reproduces the bound layout byte for byte.

## Method

**Plates (measured).** I wrote a dependency-free probe that rebuilds H's plates from the row text. It uses the salt and level words of the eight recorded tuples. For seeds 1213, 1216 and 1220, my P0 is byte-identical to the writer's `raw/<seed>-normal/plate0.rgba`. The SHA-256 prefixes are `7c7acd7e…`, `5a3fa0b5…` and `92d76d22…`. The conversion list has exactly 764 entries before padding (asserted).

**Factors (paper).** Per draw the probe uses these repair factors:

- D: f = s0, as the guest returns it.
- L, mixed profile: f = s·f32(210/255) for the baseline, walk and branch strengths.
- L, sharp profile with S moving: f = s0.

These are all the factors the row dispatches at a cross or its neighbours. The masks' edges stay at 252 px or above, so every cross lies below them.

**Detection (paper).** A fault counts as caught on a draw if some compared pixel outside the S=0 rectangle differs from R's J by more than 1e−5. I tested this straight and also weighted as the row's associated comparison. The two results were the same.

**TIFF (measured).** A second probe uses the cached tiff 0.11.3 with default features off. It reproduces craft-libs `write_one` in the pinned order. I also wrote a verifier for every field binding in the row.

## 1. Caps and clamps as an axis

| Wrong guest | Result | Deciding clause |
|---|---|---|
| Cap only when the repair moves toward an endpoint (RB75 1b: rising above 1.125, falling below −0.125) | **Fails**, 8/8 recorded draws and 2,000/2,000 random draws. Error 0.12499 at the fixed approach centres (224,32) and (32,224). | Approach crosses, pre-mix comparison |
| The same cap 3.8e−5 inside each endpoint | **Fails** (paper). At the approach centres J lies at most (1−f)·2⁻¹⁵ ≤ 1.539e−5 inside, so the error is at least 2.26e−5. f's minimum is f32(0.602)·f32(210/255) = 0.4958. | Approach crosses |
| Cap only when moving away from an endpoint, on changed samples, 3.8e−5 inside | **Fails** (paper). At (192,192) and (224,224) the error is at least 3.8e−5 − 0.898·2⁻¹⁵ = 1.06e−5. That is above the tolerance but only by 6e−7. | Repair-endpoint crosses |
| Cap acting only in one orientation, or only for donors on one side | **Fails** (paper). All four donors at every endpoint, repair-endpoint and approach centre are equal. A cap triggered by any single tap or axis therefore fires. The transposed run exchanges (224,32) and (32,224). | Crosses are four-fold symmetric |
| Cap at only one endpoint | **Fails.** Each endpoint has its own homogeneous, repair-endpoint and approach cross. | Endpoint crosses |
| Clamp J to [0,1] only where 0 ≤ V ≤ 1 | **Fails** in case T. V=0 and J=−2⁻¹⁶, so the error is 1.526e−5. | T, negative sign |
| Clamp J ≤ 1 only where V ≤ 1 (highlight guard) | **Passes every fixed witness.** It is caught on 4 of the 8 recorded draws (1213, 1215, 1217, 1220), with errors from 0.00081 to 0.0374 at diagonal neighbours of the high crosses. Unconditioned per-draw catch rate: 751/2,000 = 0.3755 (standard error 0.011). Eight draws miss it with probability **0.023** (two-sigma range 0.017–0.030). | None fixed. Below the X70 (7) limit of 0.05 |
| Clamp J ≥ 0 only where 0 < V ≤ 1 | Same pattern: it escapes T because T has V = 0 exactly. Catch rate 0.3835; eight-draw miss probability 0.021. | None fixed. Below 0.05 |

**Why the highlight guard has no fixed witness (source and measured).** The row has a low-side witness for in-range inputs, but no high-side one:

- On the low side, case T gives V=0 with J=−2⁻¹⁶.
- On the high side, the D, U, L, F and G plates stay within [0,1], and T is black.
- Every V above 1 sits on a cross centre or arm.

So only random diagonal neighbours of the four high crosses can show the guard. This does not decide the round: X70 (7) allows a kill in eight unconditioned draws with probability at least 0.95, and 0.977 meets it. But the row itself says "Reject a draw that misses a numerical fault". If this mutant joins the catalogue, as X70 asks for new mutants without a new round, that rule would reject 4 of the 8 held draws. It would condition the draw on the catalogue, which X70 (7) forbids.

**Suggested fix.** Add a white mirror of T: white RGB at alpha 1, one neighbour at 1 + 2⁻¹⁴, return 1 + 2⁻¹⁶. Add a grey T as well, with a small positive base, so the strict-inequality guards are killed by fixed witnesses. Then change the catalogue sentence so a missed mutant never rejects a draw.

## 2. The conversion plate

| Wrong host | Result | Deciding clause |
|---|---|---|
| Writer or reader floors negative RGB, or clips RGB above 1, only below alpha 0.5 or 0.85 | **Fails.** The 0.375 block holds −0.25, −2⁻¹⁵, 1+2⁻¹⁵ and 1.25. At −2⁻¹⁵ the straight error is 3.05e−5. At 1+2⁻¹⁵ the associated error is 0.375 × 3.05e−5 = 1.14e−5. | Conversion region, straight and associated comparisons |
| Multiplies or divides straight RGB by alpha again | **Fails.** At 1.25 and alpha 0.375 the error is 0.78. | Conversion region |
| Floors or clips only where 0 < written alpha < 1/3 | **Passes, probability 1.** | **None.** See below |
| Flushes subnormals or turns −0 into +0 inside the tolerance | Passes. Declared uncredited ("signed zero and subnormal changes"). On the writer side, the exact copy check against the captured words still catches it where the producer words hold those values. | Declared residual |

**The finding (source and measured).** Out-of-range straight RGB reaches the writer only in three places:

- The opaque crosses. Their written alpha is 230/255 or 1.
- The conversion region. Its smallest alpha is 0.375.
- Random diagonal neighbours of the crosses. Their source alpha is at least 0.375 and M is 230/255 or 255/255 there, so the written alpha is at least 0.338.

In the recorded draws the smallest source alpha of a random out-of-range sample was 0.3798 (seed 1215, `probe.log`). Yet the fixture writes and compares positive alpha well below that:

- Mixed M=110/255 beyond the edges gives down to 0.375 × 110/255 = 0.1618.
- Soft M=128 gives down to 0.188.
- The D fixture reaches 0.1.

The row credits straight RGB in [−0.25,1.25] at any alpha. Its null names "a partial-alpha conversion". Its own TIFF control frames the band as 0 < alpha < 0.85. So the alpha channel of this conversion is neither enumerated below 0.375 nor declared uncredited.

This matters under X70 (2) and (3). An alpha threshold is a monotone fault, and it needs an endpoint witness at the lowest credited alpha. "Source plate alpha lies in [0.375,1]" describes the source plates, not the written alpha.

A realistic host does exactly this: an unpremultiply step that clamps straight colour where alpha is small, to avoid amplifying noise.

**Fix, either of:**

1. Add a sixth 80×10 block at the smallest positive alpha H writes, f32(0.375 × 110/255) or simply 0.1, holding the same 800 values. Move the region and its S/M override by 10 rows.
2. Declare that conversion faults confined to written alpha below 0.375 are uncredited.

**Bits (paper).** Is the plate compared with the pinned conversion of its input bits? No.

- The plate is compared with R within 1e−5, straight and associated separately.
- The file words are compared bit-exactly with the host's own captured compositor words.

X70 (3) says to compare with the pinned conversion of the input bits, never with the host's capture, and to be bit-exact where the reference is exact. The row instead declares sub-tolerance errors uncredited. X70 allows a declaration, so I do not count this against the round. But the 374 negative entries and every subnormal and signed-zero entry in the plate then buy no discrimination. The writer's exact copy check is the only clause that uses them. The lead should decide whether X70 (3)'s bit-exact wording requires a paper model of the pinned compositor's unpremultiply here.

## 3. Strip offsets and the creation path

| Wrong host | Result | Deciding clause |
|---|---|---|
| Right offsets, but the IFD moved 2 or 4 bytes later | **Passes** the row's field bindings. Pixels are identical. | None |
| Right offsets, BitsPerSample and SampleFormat arrays swapped after the strips | **Passes.** Pixels are identical. | None |
| Right offsets, the stale 1/1 rationals at bytes 8–23 zeroed | **Passes.** Pixels are identical. | None |
| Fixture path adds a 12-byte XMP packet | **Fails.** The offsets move to [700, 1,001,788] and tag 700 is refused. | StripOffsets value; the tag refusal |

All measured with my verifier: [tiffprobe.log](/home/ash/.cache/rb85-1213/tiffprobe.log).

**Is padding the IFD differently a fault?** I do not count it against the round. The pinned reader follows the header's IFD offset, and every field it consumes is bound by value. None of these variants changes anything a consumer sees.

**Is the file hash bound?** No. The row binds the layout only up to byte 1,115,824. The SHA-256 `a62f8ed4…` is labelled calibration only. It cannot be bound by value for drawn pixels.

**A whole-file binding is cheap and exact (measured).** I re-encoded the writer's 278,784 baseline words with the pinned call order. The result is byte-identical to P11e's `baseline.tif`: same SHA-256 `a62f8ed42aeaa0f938d90cb4b6d93769026108c8703dd1e27e5e01f16ce84f0c`, 1,116,054 bytes, IFD at 1,115,856. So the row could require "file bytes equal tiff 0.11.3 `write_one` of the captured writer words". This is optional.

**The creation path is explicit and holds (source, PhotoCraft `6f2c920b2f23`).**

- An RGBA TIFF import sets `metadata.xmp` only from the file (`crates/io/src/flat.rs:1130,1344`).
- `Document::new` starts with empty metadata at 72 dpi (`crates/doc/src/lib.rs:1147–1161`).
- `file_cmds/save.rs` has no XMP write.
- No smart-object command assigns `metadata.xmp` (git grep of `smart_cmds`).
- The only writers of starting XMP are the File › New and New from Clipboard paths the row forbids (`file_menu.rs:69`, `edit_cmds.rs:895`), plus the File Info editor (`info.rs:705`).

## 4. Hard counterexample: the positive control

The pinned export yields the bound layout. Two independent checks agree: the source chain below, and a byte-for-byte reproduction of the measured file.

**Source chain.**

- PhotoCraft's `meta()` passes `dpi: Some((72, 72))` and the document's XMP, which is none here (`flat.rs:1728–1737`).
- `strip_exif` removes dpi only for WebP and CMYK JPEG (`flat.rs:2440–2451`).
- `write_tiff_scale` returns early with no scale resource (`annotations_map.rs:345–347`).
- Without alpha or spot channels, `stamp_flat_channels` changes nothing (`tiff_layers.rs:791–795`).
- craft-libs `fe49a1892664` defaults to `embed_icc` and `embed_metadata` true (`options.rs:338–339`).
- `encode_ready` builds the tag set with no text, EXIF, XMP or Photoshop data (`encode.rs:597–648`).
- `write_one` sets the unit and resolutions, then ExtraSamples, then the ICC, then `write_data` (`encode.rs:294–349`).

**Measured.** The pinned encoder writes 16 entries: 256, 257, 258, 259, 262, 273, 277, 278, 279, 282, 283, 296, **317 (Predictor 1)**, 338, 339 and 34675. Predictor 1 is allowed by "absent or 1". The rationals sit at 24 and 32, the ICC at 40 and the strips at [688, 1,001,776]. The four arrays sit at 1,115,824–1,115,855. My verifier passes the pinned positive.

**Unverified.** I did not run PhotoCraft's export or import, nor `FlatSource::bands` with a real composite. If the CPU export took the native single-layer shortcut, no compositor branch would be captured. The layer mask M excludes that shortcut (`flat.rs:1657–1664`, and the report's reading of `1484–1502`), so I take that as source, not run.

## 5. Earlier findings

I compared the acceptance text of round 4 (`268a3a5~1`) with round 5 sentence by sentence. Only the acceptance and evidence columns changed. Every addition is listed in the report. One sentence was removed: "A return capped short of either endpoint by more than 3.8e−5 fails there…". Its replacement enumerates unconditional, changed-sample and one-direction caps at 3.8e−5 and at wider gaps, which is stronger.

| Finding | Round 5 |
|---|---|
| RB75 (1) strip offsets | **Closed.** [688, 1,001,776] bound by value, independently reproduced. The derivation 8 + 16 + 16 + 648 is in the row. |
| RB75 (1b) direction cap | **Closed.** Approach crosses, measured above. |
| RB75 (3) partial alpha conversion | **Closed for alpha ≥ 0.375. Open below 0.338** (section 2). |
| RB75 creation path and XMP | **Closed.** Import path named, File › New banned, source checked. |
| RB75 subnormals and −0 | **Closed** by declaration. |
| RB76 draws, 237/27 split, seams | **Kept.** The tuples are byte-identical to round 4 (report). My plates match the writer's for three seeds. |
| RB60 (1), RB61 changed-sample cap; RB60 (3), RB61 (1) associated endpoint | **Kept.** The repair-endpoint crosses and the "endpoint × reference alpha" text are unchanged. |
| RB60 (2), RB61 (2) RowsPerStrip | **Kept.** 237, one LONG; the 264 and missing-tag controls remain. |
| RB39 homogeneous crosses and resolution controls; RB40 figure | **Kept.** Text unchanged; 1 px/in and unit 3 controls remain. |
| RB29 clamp, dirty strip, canvas damage; RB30 X67 (10)–(13) and replayable draws | **Kept.** D, U, L, F and G are unchanged. The input [0,1] clamp still fails at the signed and homogeneous crosses. |

**Seams.** Each added seam is needed by a case, and the permission family is none:

| Seam | Symbol | Used in |
|---|---|---|
| PC-03 | `target_of` | Pixels target; the switch to Mask in F |
| PC-04 | `edit_with` | Atomic apply and exact history in D, U and F |
| PC-08 | `replace_contents_bytes` | Equal-mean source changes in the walk |
| PC-19 | `smart_mix::mix` | The single checked opacity stage |

These match `joins/seams.tsv:516,517,521,532`.

**Case T (paper and measured).** At s = o = S = 1, one donor at ±2⁻¹⁴ returns ±2⁻¹⁶. Losing that tap misses by 1.526e−5, which is above 1e−5. M=128 at (0,0) keeps the export translucent, so the file still has four samples.

## What I did not verify

- No PhotoCraft app, Wasm guest, craft-libs decoder, cache, history or publication path ran.
- I did not regenerate the salts from the SplitMix64 seeds. I took salts, levels and strengths from the recorded tuples.
- The Monte Carlo approximates the unconditioned draw. It uses uniform salts and levels and the row's strength formula with the 0.025 gap. It ignores the other admission margins (hypothesis: they are independent of these clamps).
- The minimum written alpha of 0.1618 follows from the row's mask codes; I did not measure it per draw.

```sh
cd ~/.cache/rb85-1213/probe && TMPDIR=$HOME/.cache/rb85-1213/tmp CARGO_TARGET_DIR=$HOME/.cache/rb85-1213/target cargo build --release --offline -j 3 && ../target/release/rb85-probe 2000
cd ~/.cache/rb85-1213/tiffprobe && TMPDIR=$HOME/.cache/rb85-1213/tmp CARGO_TARGET_DIR=$HOME/.cache/rb85-1213/target-tiff cargo build --release --offline -j 3 && ../target-tiff/release/rb85-tiffprobe ~/.cache/p11d-1213/icc/dump/linear-srgb.icc ~/.cache/p11e-1213/raw/1213-normal/baseline.tif
```

[Probe](/home/ash/.cache/rb85-1213/probe/src/main.rs) · [Log](/home/ash/.cache/rb85-1213/probe.log) · [TIFF probe](/home/ash/.cache/rb85-1213/tiffprobe/src/main.rs) · [TIFF log](/home/ash/.cache/rb85-1213/tiffprobe.log)

Verdict PC035: reject e1f6a25e81c26388
