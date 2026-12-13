# P06 · EC-R1 on AE029

**Paper · 13 December 2026 UTC.** Credit only E4 pixels and footprint, E6 stack and cache, E7 numbered EXRs and refusal, E8 installed replay and freeze. No gate passed. Supplied pixels need no grant. Channel and axis widths, dirt (`media.read`), other HDR colours and 8 bpc stay outside EC-R1. See W8:74–79,100–106 and effectcraft-workflows.md:109.

**Source · EffectCraft c365cc90aa69, crates/*/src.** Ordinary footage gets one RGBA mask **before** threshold. Light can spill outside it. FilmCraft’s adjustment mix would give the wrong answer. See render/masks.rs:300–345, raster/lib.rs:241–247, render/pipeline.rs:1469–1497,1656–1673 and render/eval.rs:434–439. The GPU walk can upload masked input (gpu/walk.rs:295–334). Credit only traced CPU work. The layer key hashes properties, but native file stamps use size and mtime (render/cache.rs:764,962–998 and reads.rs:18–35). Test both a source swap preserving masks and keys (engine/cmd/layer/replace.rs:50–100) and a same-stamp rewrite. At 25 fps each frame spans 10,160,640,000 ticks (time/lib.rs:17–22, project/layer.rs:715–719). EXR carries linear associated floats (export/lib.rs:433–451). N2:133–139 codes are projections only.

**Paper falsifiers** from RB1–RB8, RC5:11–34, RC6:47–58 and RV6. C1–C5 and H refer to AE029. Float tolerance is 1e−5 per channel.

| # | Wrong implementation | Required observation |
|---|---|---|
| 1 | Constant gain | C1 red 0.25 then 0.50 |
| 2 | Baked only | C3 cold live dispatch per frame |
| 3 | Pass-through | C1 partial alpha 0.625 |
| 4 | Frame lookup | C1 frame 1 red 0.50 then 0.25 |
| 5 | Strength lookup | C3 green moves 92→98 px at 0.25 |
| 6 | Fixed halo | H relocated corner 0→s/9 |
| 7 | Host rebuild | C5 frozen module digest |
| 8 | First plane replay | C1 second red 0.50 |
| 9 | One-sided halo | H all eight isolated neighbours s/9 |
| 10 | Placement/time/strength cache | H fresh Q hash and R(Q,s) |
| 11 | Binary or double mask | C2 red 2/9 outside at half opacity |
| 12 | Maximum excess | H cluster red >1.001, maximum ≤0.40 |
| 13 | Held EXR or reorder | C3 frame 2 green 0.50 at (98,14), zero at (92,14) |
| 14 | Strength-only guard | C4 refuse frame 0 for 2 |
| 15 | One-request lag | C1 second red 0.50, lag gives 0.25 |
| 16 | Tick-only guard | C4 refuse Pn for Q |
| 17 | Lit-border error | H clear border h with zero padding, +0.00002 fails |
| 18 | Transform first | H isolated centre 2+s/9 before translation |
| 19 | Round to 0.01 | H exact s/9 |
| 20 | Unclamped alpha | H saturated alpha 1 |
| 21 | Metadata hash | C1 byte SHA-256 and echo, C5 redispatch or refusal |
| 22 | Drop seam reads | C2 tiled (25,24) red 0.25 then 0.50 |
| 23 | Ignore mask in cache | H same Q corner s/9→(2w−1)s/9→0 |

**Measured · 16:22 UTC.** Only line 30 differs. Scratch xtask joins and `--gates effectcraft` exited 0, four rows at `8cbaf1f649eb5d9f`. One changed hex digit failed. Scratch Rust checked 18,375 corner combinations (25 tile shapes × 5 corners × 7 strengths × 21 weights). Minimum rounding gap 0.001111. A feasible cluster uses red 10 at (0,12),(0,13),(1,12),(2,12), giving 4s at (1,13), plus the two corner impulses.

**Unverified.** No app, guest or codec ran. Plan receives handles, so echo only Wasm tile inputs and capture CPU reads separately (compute.md:35,203–205,865). E0–E3 and E5 remain uncredited. The pinned registry can skip unknown entries and typed persistence lacks API 4 restoration (pipeline.rs:906–916, N2:169–173). Timing, revocation, other sinks, broker recovery, missing digest, stamps and blobs remain open (roadmap.md:75–79).
