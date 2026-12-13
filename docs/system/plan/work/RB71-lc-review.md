# RB71 · LightCraft LC082 round 2

**13 December 2026 UTC · Paper review and measured scratch controls.** Reject LG1/LC-R1. A guest that leaves opaque black unchanged passes all eight admitted draws with probability **1**. A host that ignores crop when rebuilding a loupe request from saved History also passes. Both errors concern inputs or actions the row credits.

I read the [row](P14-lightcraft-gates/lightcraft.tsv#L83) and recorded [independent findings](/home/ash/.cache/rb71-1213/prereport.md) before reading the [writer report](P14-lightcraft-gates/report.md#L3). Running `tools/xtask/target/debug/xtask joins docs --hash lightcraft LC082 docs/system/plan/work/P14-lightcraft-gates` printed `7d2306302b60d371`, matching the [manifest](P14-lightcraft-gates/gates-lightcraft.tsv#L2). App paths below start at `plugins-lightcraft@97d2fe48064c:crates/`.

## 1. Opaque black never reaches the inversion

**Paper.** For the [film-base workflow](../../../needs/checks/lightcraft-workflows.md#L152), the proposed [input-stage](../../../apps/lightcraft.md#L73) `raster.effect` takes the pick from `interact@1` and runs [`Raster::kernels` through `g.kernel`](../../../compute.md#L865) before `Frame::sample` at `pipeline/src/geometry.rs:346–355`. Guest permission is `none`. A do-nothing entry leaves the negative and border unchanged. The faulty guest performs the inversion everywhere except where it treats black as missing data. It reads the real P, picks the right base and keeps alpha 1.

```rust
if p == [0.0; 3] {
    p
} else {
    std::array::from_fn(|c| (base[c] - p[c]) * strength)
}
```

**Why it passes.** H Plate makes each numerator `floor(5k/2) − 6291456`. For even and odd k the first term is respectively 0 and 2 modulo 5. The subtracted number is 1 modulo 5. Zero is impossible. Exact conversion and scaling preserve this. No override supplies zero either. The signed small blocks have nonzero magnitude, A, B and Z remain positive even with their offsets, and none of the four exact tie differences A−q vanishes. The grey levels, marks, pick rewrites and fine swap add no zero. Each loader level selects an existing sample. Black produced later by the host floor never feeds back into P.

Thus full R is bit-identical for every salt, pick, strength and walk order. All downstream bytes, history actions, hits and honest guard refusals can be identical. The null still fails as intended. H Oracle credits opaque RGB in [−0.75, 1.75]. Black is an exact in-range colour. This fault changes a whole output colour, even though it neither rounds small values nor flushes a narrow band. At A and strength 0.75 the required RGB is (0.75, 0.703125, 0.65625). The guest returns (0, 0, 0), far beyond 0.00001.

**Measured.** My [dependency-free Rust probe](/home/ash/.cache/rb71-1213/src/main.rs#L87) swept all 8,388,608 body levels. The smallest magnitude was 2^-23. It regenerated the [eight salt pairs and strengths](P14-lightcraft-gates/report.md#L138) and matched the [draw 1401 full P SHA-256](P14-lightcraft-gates/report.md#L50) of `06589a7a9012d4253bbaeda54d974152f8df9a344acbae8a759f6b4a833b8260`. All **585,105,408** held RGB channel comparisons and **18,284,544** fixed A, B and tie comparisons agreed bit for bit. The held count covers both files, three levels, both picks and three strengths. The argument above covers the additional rewrites. [Probe log](/home/ash/.cache/rb71-1213/probe.log)

**Minimal fix.** Put opaque black in H at x=[768,792), y=[180,204) px. Check P and R at each level before geometry. This alone gave **285,696** failing channel comparisons. To close the channel variants, use eight adjacent 24 px blocks over x=[768,960) instead. In block i use (0.25, −0.25, 0.5) where bits 0, 1, 2 of i are set and zero in the other channels. Require all eight patterns at every level. I added only those blocks to a [scratch copy of the writer model](/home/ash/.cache/rb71-1213/augmented/src/main.rs#L65). All eight draws remained feasible over nine grids. Its [log](/home/ash/.cache/rb71-1213/augmented.log) reports 23,040 edge and third-value comparisons, 16,992 isolated comparisons and 1,080 walk comparisons with a lower bound of 0.005726367. Regenerate fixture hashes if adopting this change.

## 2. Saved crop and source tier

**Source and paper.** Case B now rejects dropping the placement on saved restore. A virtual copy starts with one History entry, a develop edit appends one and reopening clears session Undo and Redo. Restoring indices 0 and 1 loads their settings with cursors Some(0) and None. See `engine/src/cmd/organize.rs:127–136`, `engine/src/lib.rs:1587–1591`, `engine/src/library.rs:918–922` and `engine/src/cmd/develop.rs:1648–1660,1700–1712`.

A host that uses the requested box alone **only for loupe requests rebuilt from saved History** passes with probability **1**. Both B steps show the full width. The 180° turn preserves the axes. H Crop tier changes width by a normal edit and returns to full width. No saved History request uses its tight crop. This fault needs one saved setting and its restore path, independent of previous edit order. The [tier model](/home/ash/.cache/rb71-1213/src/main.rs#L224) agrees on every issued combination. The missing L512 combination needs 1024 px of source edge, so the correct P is Preview 2560 px and the fault selects Thumb 512 px. See `engine/src/media/session.rs:47–69` and `engine/src/media/source.rs:65–99`.

**Fix.** In a separate L512 Crop tier run save the tight step between two full-width steps. Compact, reopen with empty rendered caches, restore the tight step first, then the wide step. Require the first P, R, C, delivery and repeat at each step for each pick and cache path. The existing wrong-tier C margin applies. This preserves B's two-step test and holds the requested size fixed.

## Other challenges and prior findings

| Challenge | Decision and evidence |
|---|---|
| Zero one channel on one sign below magnitude 0.125 | **Fails** H Oracle at the corresponding fixed ±0.0625 block. The drawn blocks also expose rounding to 1/64. |
| Zero below 0.03 or only between 0.0625 and 0.125 | **Fails on all eight reported draws.** Per sign, channel, file and level the probe found at least 330 samples strictly between magnitudes 0.001 and 0.03 and 729 strictly between 0.0625 and 0.125. Even 0.001 × 0.732 exceeds twice tolerance. Admission does not require these counts on future draws. |
| Always ignore crop, or sample every base from Full | **Fails.** Crop tier requires Thumb → Preview → Thumb. Tier pick rewrites (a+3,9) and (a,6) separately. Thumb and Preview/Full must respond to opposite rewrites. A stale cropped image also fails the per-row Y comparison. RB51's corrected 8d/w moves d output rows because w/16 rows span half the height. |
| Share the film pick after Undo | **Fails** for shared recipe state or persistent shared picks. H keeps distinct picks and V has selected the copy by the final S or E edit. Undo must preserve both records. A copy using the master's pick immediately fails R. A shared right pick fails when V returns to the master. B alone would miss sharing at Undo because both then use A. |
| Clip R early, or clip the signed sample before white balance | **Fails.** H reads both signed planes. The later native floor **passes** before gain. See `pipeline/src/lib.rs:739–746`, `pipeline/src/local.rs:27–45` and `pipeline/src/finish.rs:827–829`. |
| Write linear RGB tagged sRGB, change ICC or add cICP | **Fails.** H requires exact sRGB D, opaque RGB8 writer input, the control's complete file, unique named ICC, closed chunk list, decoded RGB and fresh Add. HDR cICP could displace ICC in the native reader. See `engine/src/export/encoding.rs:132–155,189–192,327–380` and `codecs/src/png_codec.rs:39–59,88–115`. U16 fails IHDR depth alone. |

**PNG rounding, source and measured scalars.** The f32 to U8 store is in `pipeline/src/finish.rs:544–554,1031–1059`. The PNG writer receives U8. Requantizing to a different byte **fails** Native transfer and File. At Bayer value 32 and T bits `0x3efffbfc`, half-down on raw 255T gives 127 instead of 128. Half-down *after* dither **passes all four scalar controls** since they end at 127.5 or 128. At T=0 and Bayer 32 it gives 1 instead of 0. Those controls test the comparator only. I did not verify which T values the native render produces. For [X70](../README.md#L68), send a bypass plate through the actual store covering all 64 Bayer phases, zero, clipping, both sides of code transitions, the 254.9 guard and ties and edges across the represented exponent ranges. Keep candidate and reference store checks separate.

## Disk counterexample and runner limits

**Source. Correct JPEG hit passes.** D is required on a fresh miss, direct memory delivery and original cache fill. On disk the exact comparisons are against the frozen encoder's JPEG of D and its decoder's RGBA8 of that file. Reinsertion of decoded pixels belongs to that hit. Same-size loupe reuse clones the decoded image. No tolerance or direct equality to pre-JPEG D is imposed on that decoded delivery. See `preview/src/disk.rs:42,199–205,266–274,541–557,608–621`, `preview/src/lib.rs:98–108,176–222` and `engine/src/media/render.rs:308–375,539–550,582–596`. The lock at `Cargo.lock:1925–1927` resolves RGB subsampling to 4:2:0 in `plugins-craft-libs@b2d2a1e948c4:crates/image-codecs/src/codecs/jpeg.rs:684–687`.

**Paper. Stale disk hit after Reload fails.** F changes the content digest and P at every level. Admission separates C. Even a JPEG collision cannot supply the current originating chain. Check the first use on both records. See `engine/src/cmd/reload.rs:89–108`, `engine/src/cmd/convert.rs:609–660`, `engine/src/media/quick.rs:181–186` and `engine/src/media/session.rs:70–99,364–371`.

[RN2](RN2-runner-contract.md#L33) requires `obs.first_delivery@1`, `obs.handoff@1`, `obs.delivered_plane@1`, `obs.route_trace@1` and `obs.compositor_branch@1` for actual lookup, producer and use. Confirm closed files with `obs.file_fields@1`, saved and adopted state with `obs.native_state@1` and paint with `obs.presented_frame@1` under [RN2r destination custody](RN2r-review.md#L56). X70's forced tiers are specified on paper. Its complete conversion plate and cumulative fault filter are absent. The [writer's 34 negative runs](P14-lightcraft-gates/report.md#L55) do not condition admission on each fault failing every draw. Include the two escapes above. More precise observations alone cannot supply missing inputs.

**Replay and limits.** From [scratch](/home/ash/.cache/rb71-1213/Cargo.toml) run the commands below. Both exited 0. I tested arithmetic, plate coverage, the tier decision and the augmented linear model. I did not run LightCraft, Wasm, native History, actual caches, codecs, Add, guard injection or the recorder.

```
export TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target"
cargo run --release -j 3 --offline
cargo run --manifest-path augmented/Cargo.toml --release -j 3 --offline -- reference
```

Verdict LC082: reject 7d2306302b60d371
