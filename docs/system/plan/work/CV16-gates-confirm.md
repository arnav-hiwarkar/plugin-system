# CV16 · Round 11 joint draws for PR071 and AE029

**13 December 2026 UTC · Confirmation 1 of 2.** Both rows admit complete numerical draws. The five changes from CV14 and CV15 work on the main and weak draws. The near-zero halo disappears on some planes, but neither row lets the flush guest hide it on every compared plane.

**Reject both rows for border handling.** A guest that reflects the top and bottom rows instead of reading transparent black is exact on both draws in both hosts. PR071 also admits a top-edge repeat error below tolerance. One extra admission sentence caught both faults in a third run. No installed row was changed.

Reviewed plugins-home `a3d92c5`, [PR071:71](../joins/filmcraft.tsv#L71), [AE029:30](../joins/effectcraft.tsv#L30), [X66:41](../joins/README.md#L41), [X67:440 at that commit](../LEDGER.md#L440), [Coverage v1:39–50](../../../redesign/pair/README.md#L39-L50) and [N2:74–76](N2-writer-path.md#L74-L76). The probe extends a copy of [CV14](CV14-gates-confirm.md). Prior controls come from [CV12](CV12-gates-confirm.md), [CV13](CV13-gates-confirm.md) and [CV15](CV15-gates-confirm.md).

## What still passes

**Measured on both rows.** Use the normal nine taps and the correct denominator. For the vertical pass read row 1 for −1 and row 94 for 96. Keep zero outside left and right. This is reflection through the boundary pixel. Edge repeat instead reads rows 0 and 95. The fault can live entirely inside a guest that reads and hashes the right input and requests the right halo. The extra reads use in-frame samples already available to the first and last output rows.

The required border impulses light rows 0 and 95. Neither draw has excess red on rows 1 or 94. All fixed N2 marks also miss those rows. FilmCraft's adjustment shifts by −2, +2 or −3 px vertically. No above-threshold source then lands on either inner row. EffectCraft applies the mask before A and translates **after** B. A's border halos on the two inner rows stay below 1, so B still reads zero excess there. The probe evaluated the faulty taps at every affected output pixel. All other taps are identical by construction.

| Measured maximum absolute linear error | Main | Weak | Repaired weak |
|---|---:|---:|---:|
| PR071 vertical reflection, 705 reference calls | 0 | 0 | 0.005347222 |
| AE029 vertical reflection, 1,075 reference calls | 0 | 0 | 0.039444444 |
| PR071 repeat at top only, 508 renders | 0.235333333 | 0.000000005073 | 0.235333333 |

Counts include auxiliary reference calls. An early diagnostic included three intentionally wrong EffectCraft inputs with translation **before** A. They expose reflection by up to 0.235333333. The probe still checks those negative controls separately at [main.rs:1098](/home/ash/.cache/cv16-1213/src/main.rs:1098). They never enter the prescribed kernel on this route. Correctly ordered translations give no such protection.

**PR071 alone.** Put the next f32 above 1 at (10,0) on all four plates. The clear (9,0) gets positive red as required. Repeating only row 0 adds at most `0.383 × 2⁻²³ / 9` there. The adjustment moves the impulse off that border. The largest projected error is zero codes. The same faulty FilmCraft path misses by 50 codes on the main draw. This fault can be specific to FilmCraft's treatment of the frame boundary.

Both faults can exceed 2e-5 on legal inputs, as the repaired run shows. Neither depends on cache history, edit order, three other classes or colours outside the credited range. Eight draws can all miss the inner rows. I did not estimate that probability.

**Tested sentence for both rows.**

> Admit a draw only if, for each side independently, replacing zero padding on that side alone by edge repeat and separately by reflection through the boundary pixel (−1 maps to 1 and N maps to N−2) each changes at least one compared unmasked first-pass output on P0–P2 by more than 2e-5 after RGBA32F storage.

For the repair, start with the weak draw. Restore the four PR071 top levels from the main draw. Move P1's (25,24) impulse to (25,1) and P2's to (25,94), both at level 1.125. Move the adjacent black to (24,2) and (24,93) respectively. Add two level-2 impulses at (40,1) and (40,94) to AE029 P1, bringing it to 12. The lit rows already expose left and right reflection. All eight tests per row exceeded the margin. The smallest stored change was 0.004902778 for PR071 and 0.011256415 for AE029. All walk, geometry, sign and rotation checks still passed.

## Where the flush guest fails

**Measured.** P0's stored impulse is 1.000400543213. Its eight clear neighbours at 0.337 each return red and alpha 0.000014998118. Flushing absolute outputs below 2e-5 therefore exceeds the 1e-5 comparison tolerance on both hosts. The stated 1.5e-5 is approximate after f32 storage. Over all 28 × 28 legal pairs of initial and applied strengths, the one-pass reference and f32 control span [0.000012510882, 0.000017981768].

The band does **not** hold on every walk plane. I chose n=0 on AE029 so that P0 itself goes through both placements and every walk mask. Each row below covers 128 subsets × eight neighbours × three sink projections per draw. Preview, CLI and queue use the same arithmetic. The EXR projections also apply the writer floor.

| Compared red and alpha | Main range | Weak range | In band per draw |
|---|---|---|---:|
| PR071 adjustment entry | 0.000014998118–0.000016110738 | Same | 3,072/3,072 |
| PR071 composite | 0.000007499059–0.000011277517 | 0 | 0/3,072 |
| AE029 masked A, B and final composite | 0 on each | 0 on each | 0/3,072 each |

On PR071 the mix comes after the entry. Main third opacity gives 0.000005638758. The weak impulse is outside every walk mask. Even cropping it away under Motion could not hide the required live source-space entry. On AE029 the largest allowed walk weight is 0.80, so the masked impulse falls below threshold even inside the mask. C5 and H require P0 at full mask. A then gives 0.000014998118 and the initial full stack B gives 0.000031296573. C3 preserves positive values. No placement can suppress all the first-pass checks. A border impulse still has in-frame neighbours. The 2 px exclusion prevents another source from changing their first-pass halo. The flush guest also falls within the stated exclusion for errors always at most 2e-5, although it fails these comparisons.

## Replay tables

Use 128×96 px linear Rec.709 D65 associated RGBA32F, full scale, square pixels, transparent black elsewhere, 25 fps and 10,160,640,000 ticks/frame. Coordinates are zero-based px. Round source samples to f32. Red impulses and signed samples are opaque, with unlisted colours zero. Each grey repeats its level in RGB at alpha 1. All four borders use (0,10), (127,20), (10,0), (20,95). Clear probes are (0,9), (127,19), (9,0), (19,95). The three rightmost levels below apply to both hosts except that every weak PR071 top is 1 + 2⁻²³.

| i | Plate | PR071 strength | AE029 strength | PR071 left main / weak | AE029 left | Right, top, bottom | AE029 corner |
|---:|---|---:|---:|---|---:|---|---|
| 0 | P0 | 0.337 | 0.337 | 2 / 1.004273056984 | 4 | 5, 6, 7 | (46,25) |
| 1 | P1 | 0.353 | 0.353 | 2.25 / 4.209164619446 | 5 | 6, 7, 4 | (23,25) |
| 2 | P2 | 0.383 | 0.383 | 2.5 / 3.541231870651 | 6 | 7, 4, 5 | (69,25) |
| 3 | Q | 0.353 | 0.337 | 2.75 / 4.209164619446 | 7 | 4, 5, 6 | (92,25) |
| 4 | P′ | — | 0.337 | — | 4.5 | 5.5, 6.5, 7.5 | (46,50) |

Each lit row uses opaque red at every x from 0 through 127. Its exact level is `L(i,x) = 1 + (16384 + 16 × ((37x + 11i) mod 1019) + 7) / 65536`. The fixed witness Z below is `f32(1 + 1.35e-4 / 0.337)`.

| PR071, nine impulses each | Main | Weak |
|---|---|---|
| (2,10), (3,10), (4,10) | 9.97265625, 9.9765625, then 16 on P0 or 12.5 elsewhere | Same except 11 outside P0 for the last level |
| Remaining two impulses | Z at (25,24) on P0, L(0,0) there elsewhere. Level 2 at (28,24) on all | Z at (116,55) on P0, 1 + 1/2048 at (25,24) elsewhere. Same isolated 2 |
| Signed red (1,10), green (5,10) | −0.5, −0.5 on P0 and −0.5, −0.25 elsewhere | Same except red −0.49 outside P0 |
| Black at (0,11) on P0, (24,25) elsewhere | Alpha 0.4 | Alpha 0.125 |
| Second black, grey, lit row | Alpha 0.375 at (80,30), grey 0.95 on P0 or 0.50 elsewhere at (90,80), y=42 | Same |

The isolated 2 maps to (31,22) or (31,26). The west probe sees 0.50s/9 and the east sees 0 at baseline. The nearest other non-clear sample to Z is 3 / 13 px away in the Chebyshev metric. The smallest cluster halo at clear (3,11) is 1.155064 / 1.096230. The weak P0 black gives a stored alpha gap of 0.000020012259. Its left level was searched in f32 steps at fixed alpha. This is a boundary case, with no claim of global optimality.

| AE029, 11 impulses on P0 and 10 elsewhere | Main | Weak |
|---|---|---|
| (60,60), (61,60), (62,60), (12,70) | 10, 10, 10, 4 | Same except 6.5 at (12,70) on P0 |
| Owner pair relative to corner | 2 at (−1,−1), 4 at (2,−1) | Same |
| Extra P0 impulse | Z at (18,70) | Z at (110,70) |
| Signed red (11,70), green (13,70) | −0.5, −0.5 on P0 and −0.5, −0.25 elsewhere | Same except red −0.236142069101 outside P0 |
| Black at alpha 0.4 | (60,61) | (61,61) |
| Grey and lit row | 0.95 on P0 or 0.50 elsewhere at (14,84), y=40 | Same |

The nearest other non-clear sample to Z is 5 / 30 px away. Each 8×8 px corner region contains only its owner's pair on that plate and is clear on the others. The lit row misses all corner rows. The minimum halo at clear (61,59) is 1.011. Both rows check the entire aligned grey block, near and 3 px pairs, all border probes, lit-row separation and signed neighbours. The least negative returned red across the signed checks was −0.054330295139 / −0.000020103455 on PR071 and −0.182775158519 / −0.000020102887 on AE029. The latter checks include both A and B, every plate, 128 states and eight opacity or edge variants per state.

## Walks and admission

Use the fixed settings in H and N2. PR071 starts at sequence frame 3, source in 0. Replace only n=1 by Q with keepSourceIn. Move from live before Motion to the raw translated clip below the adjustment and sentinel. Use the CPU compositor and N2 over-black ProRes 4444 MOV. AE029 uses software 32 bpc, 23×25 px tiles from the origin, n=0, Q for the source change and P′ for the in-place rewrite. Use ZIP float RGBA for export. Repeat the offset and full-mask translation separately, with dy=+1. Rotate P0's pair by all four quarter turns around relative (−0.5,−0.5). For the stack first put the companion at (−2,−1) at level 2. At zero rotation change A from 0.337 to 0.383 with B fixed at 0.353. Start the walk on that stack.

| Walk setting | PR071 | AE029 |
|---|---|---|
| Strength | S all to 0.362 | A to 0.362, B to 0.392 |
| Opacity W, applied, third | 0.50, 0.70, 0.35 | 0.70, 0.76, 0.64 |
| Exclusive edge E | 32 → 35 | 46 → 43 |
| T | (3,−2) → (3,2) | (0,0) → (−1,1) |
| Other | U opaque red 4 at (25,60) → (38,70). P restores P1 with grey edit kept | F horizontal feather 0 → 2 px |
| Grey G | (90,80) → (91,81) on each frame | (14,84) → (15,85) |
| Isolated translations | (4,−2), (3,−3) | (−1,0), (0,1) |
| Rejected shuffle, retained seed | 0xe, 0xc70711213 | 0x4, 0xc70291217 |
| Forward | U E P S T G W | F B A T E G W |
| After Undo W and third W | W G T S P E U | W G E T A B F |

The seeds drive SplitMix64 Fisher–Yates order. Both discarded shuffles ended in G. The tables supply the other values directly. For each row the main, weak and repaired draws gave the same minima below. Changes are maximum absolute differences over the compared linear plane, minimized over the indicated checks.

| Per draw | PR071 | AE029 |
|---|---:|---:|
| 448 reachable transitions | 0.020111111 | 0.009456922 |
| Edge moves / changed column occurrences | 36 / 72 | 42 / 132 |
| Smallest column change | 0.016495705 in C | 0.322168477 in X |
| Isolated translations / minimum | 2 / 16 | 12 / 4.90 |
| Nine Undo, third and return changes | 0.021277778 | 0.009496356 |

For edge trials remove E from the walk list. For the AE029 translations remove T instead. All 15 pairs of remaining classes cover all four assignments. Each move starts at zero translation and restores the same state. The new ten moves per sink and route mean 60 added comparisons across three sinks and two routes per draw, or 480 over eight draws. These are schedule counts. The probe computed the common numerical comparison once.

| A B opacity edge feather grey | Horizontal change | Vertical change | Wrong horizontal cache exposed |
|---|---:|---:|---|
| 000000 | 4.90 | 4.90 | Neither |
| 110011 | 4.90 | 4.90 | Feather |
| 101010 | 5.32 | 5.32 | Feather |
| 100101 | 4.90 | 4.90 | Off-grid edge |
| 011110 | 5.32 | 5.32 | Both |
| 011101 | 5.32 | 5.32 | Off-grid edge |

## Other controls

| Fault | Measured result on both draws unless split main / weak |
|---|---|
| Flush below 2e-5 | Both first P0 entries miss by 0.000014998118 |
| Cap green at 0.90, 0.94, 0.945 or blue at 0.945 | Both miss by 0.049999988, 0.009999988, 0.004999988 and 0.004999988 respectively |
| Floor red or green input at 0, −0.48 or −0.495 | Each channel separately misses by 0.5, 0.02 or 0.005 on both rows |
| Floor output red at 0 | PR071 P0 misses by 0.126579427 / 0.163863869. AE029 P0 misses by 0.387666667 / 0.294055556 |
| Red caps at 10, 15.5, 15.75, 16 | PR071 P0 errors 6.224666667, 0.518722222, 0.259361111 and 0. AE029 C2 B catches 10 by 0.513888889. Higher caps are outside its presented range |
| Add halo directly to alpha | PR071 P0 stored gap 0.014977783 / 0.000020012259. AE029 C1 gap 0.125 |
| Half excess, threshold knee at 1.5 | PR071 misses by 0.000166570 / 0.000175429 and 0.062506719. AE029 B half excess misses by 0.000072565. Largest f32 control error 0.000000420 |
| Stale comp-space damage, stale translated feather fringe | AE029 fails 12 of 42 steps with minimum error 0.991798401, and all six fringe checks at 011110 with minimum X error 0.349782918 |
| Cache using a reduced input or one offset component | All 64 AE029 grey changes preserve aligned 2×2 means and change B input by at least 0.70. Both CV14 offset faults passed 173 earlier comparisons and each fails three added moves |

**Source and arithmetic.** FilmCraft `05825bc05f5a`, `crates/render/src/lib.rs:374–387` mixes after the adjustment. `crates/gpu/src/lib.rs:54,641–650` confirms the half accumulator and upload. Rounding the PR071 P0 result to half changed linear values by up to 0.007164062 and the projected codes by zero. The CPU-only linear comparison and GPU code/receipt comparison close CV15's compositor conflict. EffectCraft `c365cc90aa69`, `crates/export/src/lib.rs:435–451` floors straight colour and reassociates. This preserves positive halos and takes −0.5 green to zero. Keeping signed green in the EXR or flooring it in memory would miss by 0.5. The AE029 red ceiling is the P0 maximum actually presented, 10 here. I did not assume every draw has a level 10.

## Reproduction and limits

[Probe](/home/ash/.cache/cv16-1213/src/main.rs) lines 103, 592, 884, 1310, 1748, 2394, 2498–2757 and 2758–2890 cover reflection, draws, admission, guest errors, caches, witnesses and border tests. The [main](/home/ash/.cache/cv16-1213/run.log), [weak](/home/ash/.cache/cv16-1213/weak.log) and [repaired](/home/ash/.cache/cv16-1213/repair.log) logs have matching [main hashes](/home/ash/.cache/cv16-1213/run-draw/SHA256SUMS), [weak hashes](/home/ash/.cache/cv16-1213/weak-draw/SHA256SUMS) and [repair hashes](/home/ash/.cache/cv16-1213/repair-draw/SHA256SUMS). All 72 hashes checked. Each run rewrote a 198,541-byte uncompressed source EXR at the same path, inode, length and mtime with different bytes.

Run the hash commands from plugins-home. All Cargo commands run in scratch.

```text
tools/xtask/target/debug/xtask joins docs --hash filmcraft PR071
tools/xtask/target/debug/xtask joins docs --hash effectcraft AE029
cd ~/.cache/cv16-1213
export TMPDIR="$PWD/tmp"
cargo run -j 3 --offline
cargo run -j 3 --offline -- --weak-witnesses
cargo run -j 3 --offline -- --repair
cargo run -j 3 --offline -- --no-impulse
cargo run -j 3 --offline -- --no-grey
```

Selected output from the weak run, exit 0, and the two removal runs, exit 1 each. Removing either witness on just one named row also exited 1 in all four trials. Removing the older signed endpoints exited 1.

```text
784 grid pairs, full one-pass reference/f32 [0.000012510882,0.000017981768]
PR071 vertical reflection 705 reference calls max error=0.000000000000
AE029 vertical reflection 1075 reference calls max error=0.000000000000
AE029 12 axis moves, 10 added, min=4.900000000 feather/offgrid failures=[3, 3]
PR071 top-only repeat 508 renders max error=0.000000005073 max code delta=0
Both numerical draws admitted
REJECT pr P0 impulse=false grey=true
REJECT ae P0 impulse=false grey=true
REJECT pr P0 impulse=true grey=false
REJECT ae P0 impulse=true grey=false
```

**Unverified.** These are numerical checks with f64 arithmetic on f32 sources and separate f32 controls. No app, actual plan or Wasm guest, GPU device, cache, receipt, approval, first delivery, writer refusal, encoded delivery, decode or eight independent post-freeze draws were run. The faulty implementations are synthetic.

Verdict PR071: reject cdf8ea8d0699b6e3
Verdict AE029: reject 831039c554b7fe4b
