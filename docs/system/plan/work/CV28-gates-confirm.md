# CV28 · EffectCraft AE029 · Round 17

13 December 2026 UTC. Correctness review of the [candidate at line 30](PX17-pixel-round17/effectcraft.tsv#L30) in plugins-home `de85f1a`. The [four manifest entries](PX17-pixel-round17/gates-effectcraft.tsv#L2) and `xtask joins docs --hash effectcraft AE029 docs/system/plan/work/PX17-pixel-round17` agree on `3422376312644699`. Scope is EC-R1 on the frozen Linux model. [X70 §5](X70r-convergence.md#L204) and [X71](X71r-review.md#L35) govern this decision.

**Finding [measured and source].** The pinned arithmetic passes. The additional history replays reach the requested snapshots and active continuations. I found no failure of the positive control or escaping implementation outside the stated residuals on this target. The fixed tests are mandatory on every run. A fault they distinguish has zero chance of passing all eight draws under the stated observation assumptions. I infer no general probability from eight example runs.

The workflow applies the same supplied-pixel [`raster.effect`](../../sdk.md#L80) to a masked layer and chains two placements, with permission family none. A bypass leaves the clear N2 neighbour at (25,24) px dark. The active first pass at strength 0.50 returns red and alpha 0.50000006. The sink checks follow those pixels to software preview and ZIP float EXR on CLI and queue. [N2](N2-writer-path.md#L74) · [Coverage v1](../../../redesign/pair/README.md#L39)

## Pinned positive control

**Source.** All app paths below start at plugins-effectcraft `c365cc90aa69:crates/`. With Interpret As Linear Light on, Preserve RGB and invert off, the float reader supplies stored samples. The footage profile and working and output primaries are Rec.709. The native 32 bpc path has no quantization or primary matrix. See `project/src/footage.rs:338–341`, `render/src/color.rs:67–92,156–184,287–299`, `render/src/frames.rs:54–71`, `render/src/pipeline.rs:1044–1067,1098–1115,1340–1369` and `color/src/space.rs:105–129,222–226,324–341,354–367`.

**Measured.** I first derived the stage rules and history products from the row and pin. I then checked the [committed table](PX17-pixel-round17/report.md#L15) and [line words](PX17-pixel-round17/report.md#L168). For alpha a, divide v by a only above 1e−6 and otherwise start with positive zero. Take signed magnitude to the f32 power 1/2.4, then multiply by a to get E. For a positive, divide E by a, take signed magnitude to f32 power 2.4 and multiply by a to get W. Otherwise keep E. Preserve alpha. Source storage alone sets the grid and endpoint predicates. W drives the effect.

All 22 scalar triples and 1,019 line triples matched, including the weak words independently found by ascending from 1. This checks 3,123 RGB words. The five alpha constants matched as well. The complete line block SHA-256 was `931b6f8db9747b62d65eeb3f8100dad4220e015d73d193a396e1cd6e6eef59d4`.

| Input | Decoded | E | W |
|---|---|---|---|
| 2 | 40000000 | 3faadc08 | 3fffffff |
| 7 | 40e00000 | 400ffb0c | 40dfffff |
| 10 | 41200000 | 40270cd1 | 41200001 |
| 0.95 | 3f733333 | 3f7a9636 | 3f733332 |
| −0.25 at half alpha | be800000 | bebfc887 | be800000 |
| Linear tie red and blue | 3f001000 | 3f3fd284 | 3f001001 |
| Faint impulse | 3f800d20 | 3f800578 | 3f800d20 |

The adjacent encoded `40270cd0` gives W `411fffff`. Snapping to 10 fails. The four N2 stack spots passed their 1e−5 linear comparisons. I reconstructed the fixed stack by accumulating each lit sample into its neighbours, then applied mask, two passes and integer placement with crop in the prescribed order. Across 157 distinct binary and branch pictures, zero-halo pixels kept their input words and maximum EXR round-trip error against floored linear colour was 0.000000953674. The writer probe separately found 0.000001907349 on full P0. These are different input sets.

The named output transfer, half pack and EXR floor each get their own original operands. The encoded ties give `3800 3802 3800`. The same triple as footage after interpretation and output encoding gives `39ff 39ff 39ff`. Both signs of all 31,744 finite half magnitudes and three samples per upper midpoint through overflow gave 253,952 successful checks before repair. Of 65,536 raw half words, 2,048 change under finite repair. The last finite positive EXR decode operand was `5a214508`. See `render/src/pipeline.rs:734–746`, `render/src/color.rs:112–132,287–299`, `ui-egui/src/frames.rs:936–942,2041–2049,2260`, `ui-egui/src/frames/f16.rs:29–58` and `export/src/lib.rs:433–467`.

**Portability limit [measured perturbation].** The row freezes the target, library and operation order. [Report line 15](PX17-pixel-round17/report.md#L15) requires regeneration elsewhere. That is sufficient to recompute E and W locally. It does not guarantee the same discrimination. At linear `3e423d3b` the Linux result `3f001001` packs to `3801`. One ULP lower gives `3f001000` and `3800`, exactly the wide-transfer control. On such a target a correct conversion agrees with its local oracle but this particular mutant becomes indistinguishable at that operand. Recheck fixed mutant separation and regenerate weak inputs against local W before crediting another target. The copied Linux probe hard-codes Linux results. I did not run aarch64 macOS or establish that its library has this difference.

## History enumeration

**Source.** Native singles use `engine/src/cmd/edit.rs:965–966` and `engine/src/session/edit.rs:164–200`. Counted history validates available depth before looping in `engine/src/cmd/app_more.rs:87–107,733`. Signed goto walks the line with negative steps backward. ID and index goto can change branches. An index resolves through the latest tree in `engine/src/cmd/edit.rs:1052–1104`. The active child lists first, a new edit saves abandoned Redo, and a jump takes the target's continuation. See `engine/src/history.rs:69–76,103–145,157–187,191–229,279–368`. Sixteen levels suffice. Reusing a listing index across jumps would be wrong.

| Row requirement | Independent count per input set |
|---|---:|
| Two children from root, including seven equal-label pairs with distinct values, two addressing modes | 7 × 7 × 2 = 98 |
| Three root children, T→U→V→U→T→V→T covers six directed edges | 7 × 2 = 14 |
| Seventh edit, with or without the intervening Redo and Undo, two or three children, two modes | 2 × 2 × 2 = 8 |
| Unbranched, eight positions, four paths, both adjacent singles and one full single-step chain per rotation | 7 × (8 × 7 × 4 + 14 + 1) = 1,673 |
| Switched, seven rotations, two line orders, two switch modes, lengths 3 and 7 | 28 × (41 + 209) = 7,000 |
| Total | 8,793 |

For a switch, i runs from 1 to L because root is shared. Each i has L other destinations including root. Adjacent singles add 2L−1 because 0→1 cannot start a switch. Thus 4L²+2L−1 gives 41 and 209. Setups, completion of partial Redos and returns after switched tip Undos are commands in those replays. The count includes the earlier sibling checks. Retain the original unswitched reverse returns and ordered two-edit tests separately.

**Measured.** I used the pin's tree building, listing, record, trim and goto logic with seven-digit snapshots, fixed view settings and no editor callbacks. I modeled legal command dispatch and single-step stack changes. I checked current ID, future depth, working line and retained siblings. The 129,312 first results span 73 distinct pictures and 640 distinct co-visited pairs. The least maximum channel difference on the final cropped pictures was 0.002247810364 linear. Across 3⁷−2⁷ = 2,059 strict nested binary pairs, including 448 single edits, the minimum was 0.011258214712. Both clear 2e−5. No request between internal jump steps is needed. The first delivered intermediate picture would fail.

## Other closures and admission

- **Geometry [measured].** All 15 pairs of covering-array columns take all four binary values. I independently found 200 anchors across 25 grids and eight poses, 60 replacements and 1,600 placements. Every anchor exercised all eight tile directions. The reflected 23×27 px case uses (46,27) px. The copied model measured 51,680 active padding substitutions over five plates, eight poses and 289 shifts. Minimum weak difference was 0.000020001084 linear. The strip exceptions discard only fully clear sampled lines. The corner-only taps have separate controls.
- **Range [measured].** There are 14 five-thousandth intervals, with residues 2 and 3 in thousandths, plus 0.25 and 0.50. The 1,376 pitch-three sites at 30 strengths give 41,280 sites per route. Maximum channel gap was 0.007637024 linear. Narrower bands than δ = 0.01201, arbitrary content triggers and untested sums stay outside the claim.
- **Cache and custody [source and paper].** Four tiers on three sinks plus three preview-only tiers give 15 trials per route. The picture-only reader drops unnamed picture channels in `media/src/exr_planes.rs:663–725,1457–1469,1500–1507`. The six stale or short channel-RAM injections carry no native hit credit. A dropped write can void a fill only with independent evidence. It cannot erase an observed failure. The same-size, same-time hit at `render/src/disk_cache.rs:1015–1050,3310–3314` makes independent current-content validation before lookup and use essential. The row makes that a prerequisite. No timing, unforced tier, unobserved digest or [X69 provenance](RN2-runner-contract.md#L23) credit follows here.
- **Products [paper].** The stated products cover route, applicable sink and tier with the history schedule. Other branch shapes, larger families, switches from below the other tip, unlisted order and path mixtures, unproved pairs and higher interactions remain uncredited. So do other extents, wide blur, dirt and the E4–E8 items explicitly left open.
- **Admission [measured and source].** I reproduced all eight [supplementary rows](PX17-pixel-round17/report.md#L116) from SplitMix64, including phase, V opacity bits and order. These restricted examples keep opacity last. They establish feasibility only. The generator uses no catalogue result. The independent draw check consumes no mutant outcomes. The copied probe aborts on failure and checks the catalogue byte for byte. It never redraws a survivor. H separately requires fixed and weak controls, frozen proposal and admission order, recorded bytes, values and hashes, and eight independent live admissions using fixture predicates only. A missed fault fails the control.

## Catalogue audit

**Measured and paper.** SHA-256 `2d816d292084f1f8c12d3c668ce163480366602007ba10c603e676095307f24d`. The previous 823 IDs remain. All 13 additions concern AE029. The copied model reproduced the 836-entry catalogue, including 345 AE029 plate and 123 AE029 host cases, on fixed, weak and eight supplementary sets. The independent clause audit below samples the first two AE029 entries per source where available plus every addition. That gives 72 entries from all 36 sources, 33 plate and 39 host. Numbers are [catalogue line numbers](PX17-pixel-round17/catalogue.tsv). Host failures describe required observations. Most need live mediator injection to prove enforcement.

| Source and lines | Named clause and failing observation |
|---|---|
| CV2 396,416 | Geometry compares the translated mask in layer space. Custody and C5 reject the primed writer plane after rewrite. |
| CV4 527,826 | Custody needs an actual valid delivery and the full current input digest. |
| CV5 465,467 · CV6 462,464 · CV7 466 | Walk changes feather, grey, B strength, edge and translation separately on each sink. Each stale picture misses a measured edit. |
| CV8 424,425 · CV9 444 | Geometry crosses three lit bands and checks the feather fringe as well. Partial repaint leaves differences. |
| CV9 458 · CV10 468,473 | Planes catches half storage of Z and half excess at the dense cross. The latter changes light by 0.000020006419. Geometry issues inward steps. |
| CV11 370,372 | Geometry forces opacity then edge. Walk moves grey within unchanged bounds and compares the whole picture. |
| CV12 552,553 | Planes supplies B with red above 10 after A and checks a signed return below −2e−5 before flooring. |
| CV13 523 · CV14 431,432 | Geometry crosses a translated feather fringe and independently changes each axis under feather. |
| CV15 383,384 | Planes retains working grey above both green caps of 0.90 and 0.93. |
| CV16 375,376 | Padding exposes left repeat and reflection with the lit row. |
| CV17 373,403 | Conversion checks partially covered blue after one reassociation. Geometry exposes the faint diagonal from (−1,−1). |
| CV18 415,486 | Geometry crosses a vertical seam. Padding shifts right one pixel and tests right reflection with left clear. |
| CV19 413,445 | Geometry crosses a horizontal seam. Conversion uses a positive value just above a midpoint against truncation. |
| CV20 405,407 | Geometry forces tile offsets (−1,1) and (0,1). Dividing faint excess by one returns nine times the intended light. |
| CV21 414,448 · CV22 412,433 | Geometry crosses later and earlier tiles. Conversion forces a lower-even positive tie and checks raw disk words through finite repair. |
| CV23 426,427 | Padding shifts right and down two pixels to expose repeat on the opposite lit edges. Reversing shifts exposes reflection. |
| CV24 430 · CV25 394,418 | Tiers excludes full footage as channel RAM evidence and rejects a dropped fill counted as a hit. Planes catches a missing centre tap at the impulse. |
| CV26 600,601,836 | Custody binds W at 10 and grey, exposing skipped interpretation and snapping. Conversion separates the two encodings of `3e423d3b` above. |
| CV27 544,555,557 | Walk uses equal parent and label with different children, a partial Redo after longer Undo and a nonterminal Redo. Parent alias, single-picture pop and tip return fail respectively. |
| CV27 833,834 | Walk switches lines before counted Undo and issues Undo below the tip. A stale depth and a top-relative origin both give the wrong picture. |
| PX15 398,399 | Padding lights both left corner blocks. Each doubly outside tap alone adds excess under either policy on each axis. |
| PX16 419,470 | Tiers retains recorded stale use on a later drop. Walk compares the first Undo-two picture before Redo. |
| PX17 417,577 | Walk switches both discarded seventh tips and same-class root siblings. Neither alias survives. |
| PX17 428,559,602 | Walk requires the oldest grey input digest on T→U, observes the third native Undo and checks the second counted Redo to tip. |
| RB1 421 · RB2 503 | Planes checks more than two lit sites and changes the actual input at the same frame. |
| RB9 374,395 | Planes expects 2/9 red at half mask opacity and the shifted source marker at (95,14) px. |
| RB10 422,423 | Custody and C4 reject draft identity and duplicate coverage with otherwise correct pixels. |
| RC5 482 · RC6 371,397 | Planes preserves clear alpha and changes light with strength. Custody demands the live producer. |
| RV8 558 | Custody follows the actual consumed generation. Relabelling equal bytes lacks the required parent. |
| X70r 391,392 | Conversion checks the odd lower endpoint's tie and a one-ULP step above an even lower endpoint's tie. Truncating ties or losing sticky bits fails. |

In [the report's fault order](PX17-pixel-round17/report.md#L71), the copied model rejected 36, 630, 3,549, 1,792, 2,597, 2, 8, 28, 595 and 7 replays respectively. The reference failed zero. These counts repeated for all ten AE029 input sets. Several controls share a clause. The row's first-delivery and digest requirements are essential even when a later render repairs the picture.

## Reproduction

**Measured.** Rust 1.99.1, x86_64 GNU/Linux, glibc 2.44. The independent probe uses the committed report, row, catalogue and prior ID list in scratch. SHA-256 of `LC_ALL=C sha256sum Cargo.toml Cargo.lock src/*` output is `29590499e17204466922c0636c5501d7cbe2d3dea515c7dc95be975f8e1fa49c`. The unmodified writer copy matched the [published source digest](PX17-pixel-round17/report.md#L135). Both commands exited 0.

~~~sh
cd ~/.cache/cv28-1213
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline -j 3
cd writer
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline -j 3 -- --samples
~~~

~~~text
scalar 22 dense 1019 alpha 5 W [3fffffff, 40dfffff, 41200001, 3f733332]
narrow 3f001001/3801 wide 3f001000/3800 alternate -1 ulp matches wide
half 253952 repair 2048/65536 last finite EXR 5a214508
ramp 41280 max gap 0.007637024 N2 spots 4 draws 8
cover pairs 15 anchors 200 moved 60 sites 1600 excess gap 0.000020006419
catalogue 836 AE029 468 sources 36 sample plate/host [33, 39] added 13
replays [98, 14, 8, 1673, 7000] sum 8793 events 129312 pictures 73 pairs 640
fixed pictures 157 nested 2059 edges 448 min 0.011258214712 branch 0.002247810364 max EXR error 0.000000953674
~~~

From the independent probe directory, `target/debug/cv28 omit=N` removes one replay by serial number. N = 1, 50, 57, 121 and 8793 each reduced a different component by one and exited 101. Separate arguments `snap`, `line=541`, `half=4123` and `AE029-evicted-input` also exited 101. They changed W, removed a dense triple, removed one half case and removed a new catalogue entry respectively.

**Limits.** This is a specification and model review. No installed host, native command dispatch, live guest, actual cache hit, rendered preview, closed EXR, same-stamp integration check or RN2 custody was verified. FilmCraft was outside this decision.

Verdict AE029: accept 3422376312644699
