# RB75 · PhotoCraft PC035 round 4

13 December 2026, 19:53–20:01 UTC · P5/PC-R1 · claude-opus-5-5 high. The prescribed hash command printed `7543151c1033c821`, matching the proposed manifest. I wrote the findings below from the row and the pinned sources before reading `report.md`. [PC035](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/P11-photocraft-gates/photocraft.tsv:34) · [Manifest](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/P11-photocraft-gates/gates-photocraft.tsv:2)

**Result.** Two faults, and each one alone rejects the round.

1. **The pinned writer fails the strip binding (measured).** A correct host fails: the pinned writer does not put the first strip at byte 8.
2. **A direction-dependent cap passes (measured, probability 1).** This wrong guest passes every comparison in the row, and it is outside the declared uncredited band.

A third, smaller gap concerns the conversion plate (X70).

## 1. Hard counterexample: the strip offsets are wrong

**What the row binds.** StripOffsets exactly [8, 1,001,096]. The strips sit "contiguous after the 8-byte header and end at byte 1,115,144, before the image directory".

**What tiff 0.11.3 does (source).** `DirectoryEncoder::write_tag` calls `write_entry_inner`. Any value longer than 4 bytes is written to the file **at once**, at the current offset (`tiff-0.11.3/src/encoder/mod.rs:288–313,511–525`). Only the directory itself is written at `finish`. The report says tag values are written after the data (report.md:50–52). That is true only for the tags written in `ImageEncoder::finish_internal`.

The file is built in this order:

- `ImageEncoder::new` writes default XResolution and YResolution of 1/1, at 8 bytes each (`mod.rs:697–699`).
- Craft-libs `write_one` at `fe49a1892664` then sets 72 dpi with two new rationals (`codecs/tiff/encode.rs:309–313`).
- It writes ExtraSamples, which fits inline.
- It writes the 648-byte ICC (`encode.rs:318–322`).
- Only then does it call `write_data`.

PhotoCraft's defaults embed both metadata and ICC (`options.rs:339–340` at the craft-libs pin). The document dpi reaches the image (`flat.rs:1734` at PhotoCraft `6f2c920b2f23`).

**Measured.** I ran the cached tiff 0.11.3 crate offline. The probe made the same calls in the same order as `write_one` for this fixture: RGBA32Float 264×264, Inch, 72000/1000, ExtraSamples [2], and the real 648 ICC bytes (SHA-256 `34af3367…0ac19`, which matches). It has no EXIF, XMP, text or Photoshop data. The result:

| Field | Row | Pinned writer |
|---|---|---|
| RowsPerStrip | 237 | 237 ✓ |
| StripByteCounts | [1,001,088, 114,048] | [1,001,088, 114,048] ✓ |
| StripOffsets | [8, 1,001,096] | **[688, 1,001,776]** |
| End of strip data | 1,115,144 | **1,115,824** |
| Bytes 8–23 | "contiguous strips" | the two stale default rationals 1/1 |
| Bytes 24–39 | | XResolution and YResolution 72000/1000 |
| Bytes 40–687 | | ICCProfile |
| After the strips | IFD | BitsPerSample, SampleFormat, StripOffsets and StripByteCounts arrays (8 bytes each), then the IFD at 1,115,856 with 16 entries and next offset 0. The file is 1,116,054 bytes. |

Without dpi the offsets would be [672, 1,001,760], and the resolution would also fail the row. **Neither layout starts at 8.** The row's verifier must therefore refuse every positive TIFF from a correct host: the seed is infeasible. [Measurement](/home/ash/.cache/rb75-1213/tiffmeasure/src/main.rs) · [Log](/home/ash/.cache/rb75-1213/tiffmeasure.log) · file SHA-256 `44614701…5cdaa3` (synthetic samples).

**Value or relation.** Bind by **value**, but take the values from a file written at the pin, not from reading source. For this fixture the pinned layout is deterministic. The row already refuses every optional tag that could move it: XMP, EXIF, text and Photoshop data. So StripOffsets [688, 1,001,776] meets X67 (16) and catches reordering and gaps exactly. Record the derivation in the row: 8 + 16 stale + 16 + 648 = 688. Also record the written file's hash. Replace the "contiguous after the 8-byte header" sentence. The one-strip control stays valid as a constructed file. A purely relational rule would accept a writer that moves the ICC after the strips. That writer differs from the pin, and X67 (18) asks the row to name the pinned conversion.

**Feasibility risk to state in the row (source, unverified end to end).** `file.new` and new-from-clipboard both seed `doc.metadata.xmp` with `starting_xmp` (`table/store/file_menu.rs:69`, `edit_cmds.rs:895` at PhotoCraft `6f2c920b2f23`). A fixture made through File › New would write tag 700. The row refuses that tag, and the strips would move again. The row says the fixture has no XMP. It should also name how the fixture is created: opened from a file without XMP, or with XMP cleared before the first save.

## 2. Wrong implementations from the brief

| # | Wrong implementation | Result | Deciding clause |
|---|---|---|---|
| 1a | A cap that works only in the transposed orientation, or only on one tap direction | **Fails** | All four taps are at the endpoint at every endpoint and repair-endpoint centre. A cap triggered by any one tap changes the centre return and fails the pre-mix return check. |
| 1b | A cap that works only when the repair moves **toward** an endpoint: min(J, 1.125) when the donor mean is above the centre, and max(J, −0.125) when it is below | **Passes, probability 1** | None. See below. |
| 2 | A writer with the correct RowsPerStrip and byte counts but swapped strip order, or a gap between strips | **Fails** under any value binding, by StripOffsets alone | The reader reads strip *i* at StripOffsets[*i*] (`tiff-0.11.3/src/decoder/image.rs:655–667`). Craft-libs only checks the count and the RowsPerStrip geometry (`decode.rs:524–532,855–858`). Such a file decodes the same pixels, so only the value binding catches it. The values bound today also reject the correct writer (section 1). |
| 3 | A conversion that maps straight RGB outside [0,1] wrongly only at partial alpha, below about 0.85 | **Passes with probability about 0.02–0.19** (estimate) | No fixed witness. See below. |

**1b in detail.** Both new repair-endpoint crosses move *inward*. At (192,192) the donors (−0.25+2⁻¹⁵) are above the −0.25 centre. At (224,224) they are below the 1.25 centre. No fixed sample makes a repair *approach* an endpoint from inside, for example a centre at 1.25−2⁻¹⁵ with donors at 1.25. On the random plate every value is below 1 or at least 0, so a repair cannot reach past about 1.125 or below −0.125 in that direction.

- The highest case is a diagonal neighbour of a high cross: two donors at 1.25 and two below 1.
- I rebuilt H's plates from the row's generator, with impulses, all six crosses and the 2×2 block. I ran 64 seeds × {base, transposed, +1 px, +1 px transposed} × 6 factors from 0.165 to 0.898. The highest return moving up was **1.090722**, and the lowest moving down was **−0.089726**.
- The direction cap therefore matched the reference **bit for bit** (maximum error 0) on every plate. The D, U, L and F fixtures stay in [0,1].
- On credited inputs it is badly wrong. With V=1.2, B=1.25 and t=0.898, the reference is 1.244900 and the cap returns 1.125, an error of **0.1199**. With V=1.25−2⁻¹⁵ and B=1.25 the error is **0.12500**. The low side is the mirror image.
- This is X70's missing mirror image (the sign of the move). No runner observable can catch it, because the needed input is never presented.

**Fix.** Add two approach crosses away from every band. At (224,32), set the centre to −0.25+2⁻¹⁵ and its four neighbours to −0.25. At (32,224), set the centre to 1.25−2⁻¹⁵ and its neighbours to 1.25. Transposition swaps the two sites, so both orientations stay covered. Compare the guest return with R's J = endpoint ± (1−f)·2⁻¹⁵ within 1e−5, on the same dispatches as the other crosses. Measured: even the tightest direction cap, 3.8e−5 inside the endpoint, then misses by at least **1.25e−5**. So the declared 3.8e−5 band still holds.

**3 in detail.** The deterministic samples outside [0,1] all sit at the opaque crosses. Their final alpha is therefore only 230/255, or 1 when M is the moving plane in the sharp or soft profile. Out-of-range samples at lower alpha come only from random diagonal neighbours.

I counted plates where some sample has source alpha below 0.94 (final alpha below about 0.85) and a return outside [−1e−5, 1+1e−5]. The counts are 12/64 plates at t=0.49, 25/64 at t=0.74 and 54/64 at t=0.898. My estimates of the stack and raster factor ceilings are 0.49 and 0.74 (hypothesis). Eight draws then all miss with probability about 0.19 to 0.02.

Subnormals and −0 never occur on the plates. A writer or reader that flushes them, or that changes −0 to +0, is within the 1e−5 tolerance. The row should say that bit-exact sign and subnormal preservation is uncredited. Values above 1.25 are outside the credit.

**Fix (X70 complete conversion plate).** Add one fixed region that is not repaired (S=0 there) and is written through the TIFF and PhotoCraft import. Its straight RGB should cover {−0.25, −2⁻¹⁵, 0, 1, 1+2⁻¹⁵, 1.25} against alpha {0.375, 0.5, 0.75, 230/255, 1}. Compare it straight and associated, as the row already does elsewhere.

## Earlier findings

Only the acceptance and evidence columns changed from round 3 (`a46c49f`). I compared each sentence: every round-3 clause is still there apart from the replaced endpoint, strip and ICC sentences.

| Finding | Round 4 |
|---|---|
| RB29 [0,1] input clamp, dirty strip, canvas-space damage, hidden placement | Kept word for word. The homogeneous and signed crosses still fail a clamp. |
| RB30 X67 (10)–(13), replayable draws | Kept. I did not regenerate the eight tuples (RB60 did for round 3, and the generator text is unchanged). |
| RB39 caps just inside the endpoints, resolution fields | Kept. The homogeneous crosses fail unconditional caps. The 1 px/in and unit 3 controls are unchanged. |
| RB40 clamp figure | Kept. RB60 reconciled it, and the reconciliation text is unchanged. |
| RB60 (1) cap that spares unchanged samples | **Closed** for that cap. The (192,192) return changes by f·2⁻¹⁵, so a [−0.20,1.20] cap misses by about 0.05. Finding 1b is a new direction-dependent class. |
| RB60 (2), RB61 (2) RowsPerStrip | **Closed in part.** 237 and the byte counts match the pinned writer (measured). The new offset values are wrong (section 1). |
| RB60 (3), RB61 (1) endpoint on associated C | **Closed.** Associated stages now compare endpoint × reference alpha. At final C that is −0.25×230/255 and 1.25×230/255. Straight stages and the TIFF compare the bare endpoint. |
| RB60 ICC stand-in | **Closed.** The ICC bytes' SHA-256 matches the row. |

**Seams.** I agree with RB60 and RB61. Each added seam is needed by a case:

- PC-03 `target_of`: the Pixels target and the switch to Mask in F.
- PC-04 `edit_with`: atomic apply and exact history in D, U and F.
- PC-08 `replace_contents_bytes`: changing the source at equal 2×2 means in the H walk.
- PC-19 `smart_mix::mix`: the one checked opacity stage.

These match `joins/seams.tsv:516,517,521,532`. The permission family is none.

## What I did not verify

I did not run PhotoCraft, craft-libs' encoder or decoder, a Wasm guest, history, caches or publication. The TIFF layout comes from the real tiff 0.11.3 encoder, driven by my copy of `write_one`'s call sequence, not by PhotoCraft's export. Finding 1b and the coverage counts come from my rebuild of the H plates. I did not check that rebuild against the writer's eight recorded tuples. The factor ceilings 0.49 and 0.74 are estimates.

```sh
cd ~/.cache/rb75-1213/probe && TMPDIR=$HOME/.cache/rb75-1213/tmp CARGO_TARGET_DIR=$HOME/.cache/rb75-1213/target cargo run --release --offline -j 3 -- 64 0.898
cd ~/.cache/rb75-1213/tiffmeasure && TMPDIR=$HOME/.cache/rb75-1213/tmp CARGO_TARGET_DIR=$HOME/.cache/rb75-1213/target-tiff cargo run --release --offline -j 3 -- /home/ash/.cache/p11d-1213/icc/dump/linear-srgb.icc
```

The first probe is dependency-free ([source](/home/ash/.cache/rb75-1213/probe/src/main.rs), [log](/home/ash/.cache/rb75-1213/probe.log)). The second depends only on the cached `tiff` 0.11.3 with default features off. I needed it to measure the real writer's offsets.

Verdict PC035: reject 7543151c1033c821
