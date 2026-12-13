# CV5 · Round 5 confirmation of PR071 and AE029

**13 December 2026 UTC · Confirmation 1 of 2.** Both rows admit a joint draw in which every step changes the reference in all 5,040 orders. Both also allow draws in which a valid edit is invisible. PR071 can crop away the entire source swap. AE029 can mask away the grey move and make the edge or feather edit a no-op.

**Source.** The measured row hashes are `c30fcedf9c8d9ff7` for [PR071](../joins/filmcraft.tsv#L71) and `b8ef3828534c7cb1` for [AE029](../joins/effectcraft.tsv#L30). They match the [FilmCraft](../gates/filmcraft.tsv#L2) and [EffectCraft](../gates/effectcraft.tsv#L2) manifests. I used the installed rows, the [X66 status rule](../joins/README.md#L41), and the [Coverage v1 oracle](../../../redesign/pair/README.md#L39-L50).

## PR071 worked draw

Both rows use zero-origin 128×96 px, square pixels, full scale, associated linear Rec.709 D65 RGBA32F at 25 fps. Unlisted pixels are transparent black. Each entry `(x,y,L)` is `(L,0,0,1)`. The border columns below give the levels at `(0,10)`, `(127,20)`, `(10,0)` and `(20,95)`, respectively.

| Plate | Strength | Border levels | Other red impulses |
|---|---:|---|---|
| P0 | 0.337 | 4, 5, 6, 7 | Common set |
| P1 | 0.353 | 5, 6, 7, 4 | Common set |
| P2 | 0.383 | 6, 7, 4, 5 | Common set |
| Q | 0.353 | 7, 4, 5, 6 | Common set |

Every plate has the five common impulses `(14,60,10) (15,60,10) (16,60,10) (25,24,4) (28,24,2)`, black at `(24,25)` with alpha 0.40, and opaque RGB 0.50 at `(90,80)` in the 2×2 block rooted there. The clear cluster sample `(15,61)` has minimum h of 1.011. Each border has a clear, lit neighbour. The smallest error from repeating a border is 0.112333. The level-2 impulse is isolated by 3 px. Under initial Motion it maps to `(31,22)`, so west `(30,22)` reads `0.50 s_i/9` and east `(32,22)` is clear. This holds for P0, P1, P2 and Q.

| Input | Primed value | Walk value and label |
|---|---|---|
| Strengths | 0.337, 0.353, 0.383 | All 0.362, **S** |
| Mask opacity | 0.50 | 0.70, **W** |
| Mask edge | x < 32 px | x < 33 px, e = 1, **E** |
| Motion | (3, −2) px | (3, +2) px, **T** |
| Opaque red-4 sentinel | (23,60) px | (38,70) px, **U** |
| Reserved grey | (90,80) on each current frame | (91,81) on each, **G** |
| Frame n = 1 | Q on P0/Q/P2 | P1 on P0/P1/P2 with earlier edits kept, **P** |

The replay order from shuffle seed `0xc50711213` is **P U W T G E S**. The probe treats `P` as switching frame 1's base plate. When `G` precedes `P`, the P1 rendition has the moved grey. This follows the clause that every edit is kept. The command replaces the source item, so the runner must explicitly select a sequence with the right grey state. The probe distinguishes the live entry-before-Motion plane from the adjustment, verifies the strict edge and checks the opaque sentinel over the adjustment. It uses the same reference linear composite for preview, blocking CLI and queue. At source frame 1 the source Tick is 10,160,640,000 and the offset output Tick is 40,642,560,000. [Pinned replacement and adjustment seams are listed below.](#pinned-source-seams)

## AE029 worked draw

Each plate has the common impulses `(60,60,10) (61,60,10) (62,60,10) (46,70,4)`, black alpha 0.40 at `(60,61)`, and opaque RGB 0.50 at `(34,84)) in the 2×2 block rooted there. Use odd 23×25 px tiles. An owner adds level 2 at offset `(−1,−1)` and level 4 at `(2,−1)` of its corner. Every `[−4,3]²` corner region is clear on all plates outside those two owner samples.

| Plate | Strength | Border levels | Owned corner in px |
|---|---:|---|---|
| P0 | 0.337 | 4, 5, 6, 7 | (23,25) |
| P1 | 0.353 | 5, 6, 7, 4 | (46,25) |
| P2 | 0.383 | 6, 7, 4, 5 | (69,25) |
| Q | 0.353 | 7, 4, 5, 6 | (92,25) |
| P′ | 0.353 | 4.5, 5.5, 6.5, 7.5 | (46,50) |

Use `n=1` for both Q replacement and the separate P′ same-stamp rewrite. Q's single-placement rectangle has its right edge at x = 92, later x = 91, and the other three edges 2 px beyond the frame. Use a closed Add rectangle, linear falloff, no expansion, inversion, motion blur, time remap or blending. At Q's corner the probe gets red and alpha `0 → 0.039222 → 0.013074 → 0.039222 → 0.015689 → 0` for P1, full Q, feather 2 px, restored feather, opacity 0.70 and edge x < 91. Translation `(−1,+1)` retains the mapped corner. At comp frame 2 in the offset test the comp Tick is 20,321,280,000 and layer/source Tick is 10,160,640,000. The minimum cluster h at clear `(61,59)` is 1.011. The four quarter turns and two-placement tests distinguish the missing first and second rings by at least 0.039222 and 0.001669, respectively. The two-placement companion is level 2 at offset `(−2,−1)` before rotation.

The walk uses the zero-turn two-placement P1 stack after the A-only edit from 0.353 to 0.337. Translation is in the composite after the passes. The source move uses the current zero-turn media and changes only the two grey samples.

| Input | Primed value | Walk value and label |
|---|---|---|
| A | 0.337 | 0.362, **A** |
| B | 0.383 | 0.392, **B** |
| Mask opacity | 0.70 | 0.76, **W** |
| Mask edge | x < 46 px | x < 47 px, e = 1, **E** |
| Horizontal feather | 0 px | 2 px, **F** |
| Layer translation | (0,0) px | (−1,+1) px, **T** |
| Reserved grey | (34,84) px | (35,85) px, **G** |

The replay order from shuffle seed `0xc50291213` is **E A T F G B W**. The level-4 red impulse at `(46,70)` is on the newly included column. With a sharp edge at 47 it receives weight `w`. With feather it receives `2w/3`. That same source sample makes the edge and feather moves visible even if the other move ran first. The grey is inside the mask for every state. On the primed stack, moving it leaves all 64×48 block means of A equal and changes B's full output by 0.70. Use the same primed reference state independently for each sink.

**Measured disk fixture.** Scratch P1 and P′ were encoded as 198,541-byte uncompressed scanline EXRs with float RGBA and Rec.709/D65 chromaticities. The in-place P′ write preserved the path, inode, size and mtime (16:40:00 UTC). `ffprobe` read the replacement as `exr, 128×96, gbrapf32le`. SHA-256 changed from `a79c3b39db3cb129a4f988705a0f6c072204479144666fea56d415bce68ba3bd` to `be334a1b9f1b4cb28d29ba010206509f782c0e2db011ce5b2d203b15a1bafd49`.

## Probe and per-order minima

The dependency-free [Rust probe](/home/ash/.cache/cv5-1213/src/main.rs) uses the recorded draw tables and a seeded Fisher–Yates shuffle with rejection of biased draws. It renders all 128 subsets of applied edits and evaluates the 448 distinct one-edit transitions. It visits every order and checks each of its seven steps using the corresponding transition. Each comparison uses the maximum absolute channel difference over the full frame batch, three frames for PR071 and source frame 1 for AE029. A step passes above `1e-5`. The table gives the smallest such maximum for each edit across all 5,040 orders and one order attaining it.

| Row | Edit | Minimum change | Attaining order |
|---|---|---:|---|
| PR071 | S | 0.037500000 | S W E T U G P |
| PR071 | W | 0.217200000 | S W E T U G P |
| PR071 | E | 0.020111111 | S E W T U G P |
| PR071 | T | 10.543000000 | S E T W U G P |
| PR071 | U | 4.000000000 | S W E T U G P |
| PR071 | G | 1.000000000 | S W E T U G P |
| PR071 | P | 2.039222222 | E T U G P W S |
| AE029 | A | 0.011294352 | A B W E F T G |
| AE029 | B | 0.004046033 | B A W E F T G |
| AE029 | W | 0.454269257 | W B A E F T G |
| AE029 | E | 1.004047673 | F E W B A T G |
| AE029 | F | 0.933333333 | A B F E W T G |
| AE029 | T | 5.218214530 | E F T A B W G |
| AE029 | G | 0.700000000 | A B E F T G W |

**Hard cases.** In PR071's `E T U G P W S`, `P` changes red by 2.039222222 at frame 1 `(13,2)` after the grey has moved on all frames. This is the minimum across orders with `G` before `P`. In AE029's `E F W A B T G`, feather changes red by 1.009487238 at `(46,70)` after the edge move. This is the minimum across orders with `E` before `F`.

```sh
cd /home/ash/.cache/cv5-1213
TMPDIR="$PWD/tmp" cargo run -j 3 --offline
TMPDIR="$PWD/tmp" cargo run -j 3 --offline -- --broken-edge
TMPDIR="$PWD/tmp" cargo run -j 3 --offline -- --legal-holes
```

Selected output, with full logs in [pass.log](/home/ash/.cache/cv5-1213/pass.log), [fail.log](/home/ash/.cache/cv5-1213/fail.log) and [legal.log](/home/ash/.cache/cv5-1213/legal.log).

```text
PR071 Visible: seed 0xc50711213 -> P U W T G E S; 5040 orders, 35280 stale comparisons, 448 distinct transitions; 0 failing orders
AE029 Visible e=1: seed 0xc50291213 -> E A T F G B W; 5040 orders, 35280 stale comparisons, 448 distinct transitions; 0 failing orders
worked draws: pass
AE029 Visible e=0: seed 0xc50291213 -> E A T F G B W; 5040 orders, 35280 stale comparisons, 448 distinct transitions; 5040 failing orders
broken fixture: E made no change in any order
PR071 CroppedSwap: seed 0xc50711213 -> P U W T G E S; 5040 orders, 35280 stale comparisons, 448 distinct transitions; 5040 failing orders
PR071 CroppedGrey: seed 0xc50711213 -> P U W T G E S; 5040 orders, 35280 stale comparisons, 448 distinct transitions; 2520 failing orders
PR071 HiddenSentinel: seed 0xc50711213 -> P U W T G E S; 5040 orders, 35280 stale comparisons, 448 distinct transitions; 2520 failing orders
AE029 MaskedOut e=1: seed 0xc50291213 -> E A T F G B W; 5040 orders, 35280 stale comparisons, 448 distinct transitions; 5040 failing orders
legal holes: reproduced
```

The worked draws exited 0. The deliberate edge no-op exited 1. The legal-hole mode exited 0 after asserting its expected failures. Each `xtask joins docs --gates` check reported its CV5 rejection and the pending CV6 file.

## Legal draws that defeat the walk

Each row below changes only the stated parts of the worked draw. The reference check measured zero change on the vulnerable transitions. Counts are per named edit out of 5,040 orders.

| Row and edit | Legal change to the draw | Orders with zero change |
|---|---|---:|
| PR071 P | Make Q a copy of P1 except for right-border `(127,20)`, red 4 instead of 6. The live entry sees distinct inputs. Both Motion states send that column to x = 130 before the adjustment. Even after G the adjustment receives identical cropped bytes on the source swap. | 5,040 |
| PR071 G | Place the block at `(90,0)`, with grey moving to `(91,1)`. Start with T = (3,+2), which keeps both points in bounds. The flip to (3,−2) crops both. | 2,520, when T precedes G |
| PR071 U | Start with T = (−3,−2). Put the top-border impulse at `(80,0)` and set it and `(127,20)` to level 4 on all plates. The isolated source impulse is then `(34,24,2)`. Set the distance-3 companion at `(31,24)` to levels 4, 5, 6 and 7 respectively and put the black pixel at `(30,25)`. Start the sentinel at `(77,2)` and move it to `(124,22)`. Both pixels satisfy the distance rule at the drawn T. After the flip those pixels match the two mapped opaque impulses outside even the enlarged mask. | 2,520, when T precedes U, if the distance rule uses the initially drawn T |
| AE029 E | Move the common extra impulse from `(46,70)` to `(50,70)`. In the zero-turn stack, x = 46 has no source samples. The sharp edge moves from x < 46 to x < 47 without changing its input. | 2,520, when E precedes F |
| AE029 F | Keep the same change. With edge x < 47 the 2 px feather changes weights only at columns 46 and 47. Both are clear on the walk plate, so the masked source and both placement planes are identical. | 2,520, when E precedes F |
| AE029 G | In that same draw, place the block at `(90,84)` and move grey to `(91,85)`. The block is valid and isolated. Both positions are outside every walk mask, including feather. | 5,040 |

**Hypothesis.** A FilmCraft adjustment cache can miss the source dependency and still serve the correct bytes on the cropped swap. The dispatch input is the translated backdrop, whose byte-exact hash is unchanged. The separate live source-swap test still sees distinct input before Motion. In EffectCraft the probe confirms exact equality of masked input, A and delivered B on the three witness transitions. A stale masked input can therefore survive those checks even if dispatch is required and runs again. Where the null clause requires a visible change, these admitted draws also fail a correct implementation. Even a current receipt on prior identical plane bytes cannot expose the missing edit.

**Minimal fix text for both held clauses.** “Before admitting a joint draw, compare the independent reference planes on every reachable one-edit transition of the walk. Redraw all choices from the recorded seed if the maximum absolute change on the delivered linear plane batch is at most `2e-5` on any transition. In PR071 measure the source-switch step on frame n and retain the reserved-grey move when switching its base from Q to P_n. In AE029 require the reserved-grey move to alter the full input to B while preserving its aligned 2×2 means.” The two-tolerance margin ensures that even a prior plane within the old comparison tolerance cannot satisfy the new one.

## Pinned source seams

**Source.** FilmCraft `05825bc05f5a`, `crates/engine/src/clip_ops/replace.rs:56–76`, changes the clip item and keeps the requested source in when it is within range. `crates/render/src/lib.rs:346–387` weights the adjusted backdrop after effects. CLI and queue sinks are distinct at `apps/filmcraft-cli/src/main.rs:80–92`. EffectCraft `c365cc90aa69`, `crates/engine/src/cmd/layer/replace.rs:50–54,83–97`, changes footage while retaining layer properties. `crates/render/src/masks.rs:109–117,254–268,300–345` supplies the feather and mask rules. `crates/render/src/pipeline.rs:1469–1497,1650–1673` connects the masked input, stack and content cache. The workflow uses `raster.effect`, `anim@1` and `Raster::kernels` on supplied pixels, permission family `none`. Holding the previous plane is the null tested by the probe. [Raster processors](../../kinds.md#L375), [tile operation](../../compute.md#L865).

**Unverified.** The probe checks fixture geometry, clocks and reference arithmetic. App rendering, guest dispatch, real receipt custody, writer refusal, codec error and publication remain open. The EXR experiment checked a scratch source file, outside any app project.

Verdict PR071: reject c30fcedf9c8d9ff7
Verdict AE029: reject b8ef3828534c7cb1
