# PX19 · Pixel round 19 · AE029 and PR071 within-cell strength edits · 13 December 2026 UTC

Written 22:51–23:04 UTC by PX19. Rows: EffectCraft AE029 `3d018c179f650b19` (round 18) → `ddbad7eb8b945dba`; FilmCraft PR071 `8e0ecea74329c403` (round 18) → `aa0eaa01db33d838`. The installed rows (AE029 `3422376312644699`, PR071 `872123ef68256186`) are not edited. Pins: plugins-effectcraft `c365cc90aa69`, plugins-filmcraft `05825bc05f5a`. Inputs: [CV31](../CV31-gates-confirm.md), [CV30](../CV30-gates-confirm.md) section 3, [PX18](../PX18-pixel-round18/report.md).

**Answer: yes, with one stated key-resolution residual.** Both rows add within-cell strength edits to [Range]. They run warm on every sink and every cache tier of [Tiers]. A fixed pair 0.5 → f32(0.5002) runs on every run. Two drawn pairs run per live draw. A host whose cache key holds strength rounded to 0.001 fails the fixed pair on every run. So does a host keyed on binary16 strength (round to nearest or truncate). Both pass when the new edits are removed (measured; 0 of 672 walk pairs share a key). The reference passes every new edit. Nothing else in the rows changes, apart from making both null lists agree with the [Range] residual (CV31 finding 6).

**Hard counterexample.** A host whose key holds strength rounded to 2e-5 is not caught. Its key merges only strength words less than 2e-5 apart. Every new pair is more than 2e-5 apart on the stored words: the fixed pair by 1.999735832e-4, every drawn pair by construction. So it falls in the stated residual. The bound on the hashed line is exact: "a cache, history or tier key that merges only stored strength words at most 2e-5 apart is uncredited". The same holds with floor instead of rounding (measured).

## Changes from round 18

Only column 10 of each row changes. Every other row in both studies is byte-identical to the installed `joins/effectcraft.tsv` and `joins/filmcraft.tsv` (checked with `diff` after removing the candidate row). Row growth: AE029 +1043 bytes, PR071 +1075 bytes.

1. **Four sentences inserted in [Range]** in both rows, straight after "…are uncredited beyond what the free strengths expose.":
   - "Within-cell edits: on every sink and every cache tier of [Tiers], prime that tier alone with the [Range] plate at strength a, then edit only strength to b and require the cold reference at b from that tier. Delivering the render at a fails."
   - "Run the fixed pair a=0.5, b=f32(0.5002) (word 0x3f000d1b) on every run, and per live draw two drawn pairs from a stream separate from the fixture stream and the free strengths: a uniform on the 2^-24 grid in [0,1], |d| uniform in (2e-5,0.001) with a uniform sign, d negated if a+d leaves [0,1], b=f32(a+d), redrawing d while the stored words a and b are at most 2e-5 apart."
   - "No other admission applies to these pairs."
   - "Key-resolution residual: a cache, history or tier key that merges only stored strength words at most 2e-5 apart is uncredited. A key that merges 0.5 with f32(0.5002) is rejected on every run, and other merges of stored strengths more than 2e-5 apart are exposure only, through the drawn pairs."
2. **Null lists.** AE029 adds "a within-cell strength edit delivers the render of its prior strength on any sink or tier". PR071 replaces "strength is rounded, snapped near a grid, clamped or held anywhere in [0,1]" with "strength is rounded to the 0.01 or 0.005 grid, snapped near that grid, or clamped or held anywhere in [0,1], a within-cell strength edit delivers the render of its prior strength on any sink or tier". PR071's null no longer claims rounding in general, which its [Range] residual leaves uncredited (CV31 finding 6). Both nulls now name the same grids.

Unchanged: the s_i proposal and admission, the 1001-point net, the free strengths, [Tiers], the walk, the catalogue and every plate. The new cell stream is separate, so the 16 admitted draws, their attempts and every figure CV30 and CV31 reproduced stay as in PX18.

**Why 0.5002 and not CV30's 0.5004.** The pair must share one cell under every key the brief names. binary16 spacing on [0.5,1) is 2^-11 = 4.8828125e-4. Round to nearest sends 0.5004 to 0.50048828125, not 0.5, so 0.5004 would not catch a round-to-nearest binary16 key (measured: error 0 in the probe's first version). f32(0.5002) = 0.500199974 rounds to 0.5 under binary16 nearest and truncation, and to 500 under 1000·s rounded or floored. Its gap 1.999735832e-4 is ten times the residual bound.

## Results (measured, `cell.log`)

The model is the [Range] ramp plate of each row (PX18 `ramp_plate`, unchanged). A keyed host serves the render at a when key(a) = key(b) and the render at b otherwise. "Error" is the maximum RGBA difference against the cold reference at b; a pair catches when it exceeds 1e-5. The model cannot tell sinks or tiers apart. Each sink-tier trial runs the same arithmetic, so one result stands for all of them.

| Host key | Walk pairs sharing a key (16 draws) | Fixed pair error AE029 / PR071 | Drawn pairs: draws caught of 8, AE029 / PR071 | Passes without the new edits | Passes with them |
|---|---:|---|---|---|---|
| reference (strength word) | 0 of 672 | 0 / 0 | 0 / 0 | yes | **yes** |
| round(1000·s) | 0 of 672 | 0.000200271606 / 0.000333309174 | 6 / 6 | yes | **no** |
| floor(1000·s) | 0 of 672 | same | 2 / 5 | yes | **no** |
| binary16, nearest even | 0 of 672 | same | 1 / 2 | yes | **no** |
| binary16, truncate | 0 of 672 | same | 1 / 1 | yes | **no** |
| round(s/4e-4) | 0 of 672 | same | 1 / 2 | yes | **no** |
| round(s/1e-4) | 0 of 672 | 0 / 0 | 0 / 1 | yes | AE029 yes, PR071 no |
| round(s/2.5e-5) | 0 of 672 | 0 / 0 | 0 / 0 | yes | yes (exposure only) |
| round(s/2e-5) and floor(s/2e-5) | 0 of 672 | 0 / 0 | 0 / 0 | yes | yes (**residual**) |

672 = 8×72 (AE029, nine distinct strengths) + 8×12 (PR071, four). The reference change of every new pair exceeds 2e-5, so each is a valid edit under X67(1): fixed pair 0.000200271606 (AE029) and 0.000333309174 (PR071); the smallest drawn pair is 0.000184059 (AE029 j=4) and 0.000099182 (PR071 j=6).

**Ablation.** Remove the new edits and the round(1000·s) and binary16 hosts pass every strength test in both rows: no walk pair shares a key, and no clause runs [Range] warm. Restore only the fixed pair and both fail on every run with no draw. The drawn pairs alone catch them with these modelled eight-draw pass probabilities (10⁶ modelled draws of two pairs each; seed 0x19c00000+1 for AE029 and 0x19c00000 for PR071, same generator):

| Host key | Per-draw catch AE029 / PR071 | Eight-draw pass without the fixed pair AE029 / PR071 |
|---|---|---|
| round(1000·s) | 0.7402 / 0.7398 | 2.074e-5 / 2.104e-5 |
| floor(1000·s) | 0.7407 / 0.7402 | 2.044e-5 / 2.075e-5 |
| binary16 nearest | 0.2729 / 0.2732 | 7.811e-2 / 7.788e-2 |
| binary16 truncate | 0.2726 / 0.2729 | 7.836e-2 / 7.809e-2 |
| round(s/4e-4) | 0.3347 / 0.3350 | 3.838e-2 / 3.823e-2 |
| round(s/1e-4) | 0.0641 / 0.0639 | 5.887e-1 / 5.894e-1 |
| round(s/2.5e-5) | 0.0010 / 0.0010 | 9.917e-1 / 9.917e-1 |
| round(s/2e-5), floor(s/2e-5) | 0 / 0 | 1 / 1 |

These rates are model collision rates, not credit. They show that every key merging two stored strengths more than 2e-5 apart has a positive per-draw catch, and that the rate falls to 0 exactly at the residual bound. A key that merges only pairs slightly over 2e-5 apart (for example 2.5e-5 steps) is outside the residual but caught only with low probability. The row says so: "other merges … are exposure only, through the drawn pairs".

**Hard counterexample, stated.** Key = round(s/2e-5). Two stored strengths share a key only when they are less than 2e-5 apart. Every new pair is more than 2e-5 apart on its stored words, so no pair collides, on any draw. Its wrong output is bounded by the merged gap times excess/9: below 2e-5 (AE029, excess 9) and below 3.34e-5 (PR071, excess 15), above the 1e-5 error threshold. So it is a real wrong host, and the row leaves it uncredited by the residual sentence. A key that merges any pair more than 2e-5 apart is outside the residual. It is rejected on every run if it merges 0.5 with f32(0.5002), and otherwise exposed only through the drawn pairs.

**Earlier catalogue and guests.** The new edits only add checks, so every entry rejected in round 18 stays rejected. The round-18 probe, rebuilt with the new module and run with `--samples`, reproduces round 18's catalogue byte for byte (see Probe below). The 836 + 12 catalogue entries and the AX3/AX4 guests are rejected as before. `catalogue.tsv` does not change this round; PX18's file (SHA-256 `3d1656a8640499faa883e170e0fe7f0120bd4f6d9d96a1a6477da8f4fd79cd82`, 848 entries) stands. The key hosts are not added as catalogue entries; they are listed in this report only.

## Generator and every draw

The 16 fixture draws are PX18's, unchanged: see [PX18 generator and draws](../PX18-pixel-round18/report.md#generator-admission-and-every-draw). SplitMix64 and pick(n) are as stated there: add 0x9e3779b97f4a7c15 to the state; z=(z xor z≫30)×0xbf58476d1ce4e5b9; z=(z xor z≫27)×0x94d049bb133111eb; return z xor z≫31; pick(n) discards outputs below 2⁶⁴ mod n and returns the next output mod n.

**Cell stream** (new). For draw j, state = (0xAE029018_00000000+j) xor 0x2000000000000000 for AE029 and (0xF0710018_00000000+j) xor 0x2000000000000000 for PR071. For each of the two pairs, in order:

1. a = pick(16777217)/16777216, as f32.
2. t = pick(2²⁴), then sign = pick(2).
3. m = 2e-5 + (0.001 − 2e-5)·(t + 0.5)/2²⁴, in f64. d = −m if sign = 1, else m. If a + d lies outside [0,1], negate d.
4. b = f32(a + d), the f64 sum rounded to nearest f32.
5. Admission (reference-free, on stored words only): accept if |b − a| > 2e-5 in f64. Otherwise go back to step 2 on the same stream. No draw needed a retry.

The second pair continues the same stream. The fixture stream and the free-strength stream (state xor 0x4000000000000000) are not touched.

Words are hexadecimal f32; gap is b − a on stored words; change is the maximum RGBA reference change on the ramp.

**AE029**

| j | Pair 0: a → b, gap, change | Pair 1: a → b, gap, change |
|---:|---|---|
| 0 | 3ef2cbb4 (0.474210382) → 3ef262ef (0.473411053), −7.993280888e-4, 0.000800133 | 3e83c70c (0.257377982) → 3e83ed31 (0.257669002), +2.910196781e-4, 0.000291824 |
| 1 | 3f0255be (0.509120822) → 3f021f63 (0.508291423), −8.293986320e-4, 0.000829697 | 3f5d9339 (0.865527689) → 3f5d56bc (0.864604712), −9.229779243e-4, 0.000923157 |
| 2 | 3d644940 (0.055733919) → 3d65ca31 (0.056101028), +3.671087325e-4, 0.000367165 | 3f2d8b26 (0.677904487) → 3f2d9dbc (0.678188086), +2.835988998e-4, 0.000284195 |
| 3 | 3f6991b2 (0.912379384) → 3f696964 (0.911764383), −6.150007248e-4, 0.000615120 | 3ec9a2d2 (0.393820345) → 3ec9faeb (0.394492477), +6.721317768e-4, 0.000672102 |
| 4 | 3ee85590 (0.453777790) → 3ee86dac (0.453961730), +1.839399338e-4, 0.000184059 | 3ea0e862 (0.314272940) → 3ea0a745 (0.313776165), −4.967749119e-4, 0.000496864 |
| 5 | 3f43b04c (0.764408827) → 3f43e1e4 (0.765165567), +7.567405701e-4, 0.000756741 | 3f052aa8 (0.520182133) → 3f0505b7 (0.519618452), −5.636811256e-4, 0.000563681 |
| 6 | 3ea1ba96 (0.315876663) → 3ea13f42 (0.314935744), −9.409189224e-4, 0.000941277 | 3f72f4ab (0.949045837) → 3f72d0fc (0.948501348), −5.444884300e-4, 0.000544548 |
| 7 | 3f78a32f (0.971239984) → 3f78df98 (0.972161770), +9.217858315e-4, 0.000922203 | 3f20e1e0 (0.628446579) → 3f20bd5e (0.627889514), −5.570650101e-4, 0.000557065 |

**PR071**

| j | Pair 0: a → b, gap, change | Pair 1: a → b, gap, change |
|---:|---|---|
| 0 | 3f1a3e66 (0.602514625) → 3f1a1ca0 (0.601999283), −5.153417587e-4, 0.000858903 | 3f284f6a (0.657461762) → 3f2867b6 (0.657832503), +3.707408905e-4, 0.000617981 |
| 1 | 3e89f5b0 (0.269452572) → 3e8a5bb8 (0.270231009), +7.784366608e-4, 0.001297414 | 3f4f3c1f (0.809511125) → 3f4f6253 (0.810094059), +5.829334259e-4, 0.000971556 |
| 2 | 3f1e3aab (0.618082702) → 3f1e400a (0.618164659), +8.195638657e-5, 0.000137329 | 3f35c54b (0.710041702) → 3f35fe00 (0.710906982), +8.652806282e-4, 0.001442194 |
| 3 | 3f0bf555 (0.546712220) → 3f0c34a3 (0.547678173), +9.659528732e-4, 0.001609921 | 3f26ca9f (0.651529253) → 3f26e14a (0.651875138), +3.458857536e-4, 0.000576496 |
| 4 | 3f277328 (0.654100895) → 3f273328 (0.653124332), −9.765625000e-4, 0.001627684 | 3f57b59c (0.842614889) → 3f57de3a (0.843234658), +6.197690964e-4, 0.001033783 |
| 5 | 3f6e5ba4 (0.931085825) → 3f6e1ffd (0.930175602), −9.102225304e-4, 0.001516938 | 3ea9ac68 (0.331393480) → 3eaa059a (0.332073987), +6.805062294e-4, 0.001134872 |
| 6 | 3e8e4b9a (0.277920544) → 3e8eb360 (0.278712273), +7.917284966e-4, 0.001319557 | 3f526ab4 (0.821940660) → 3f5266db (0.821881950), −5.871057510e-5, 0.000099182 |
| 7 | 3f3df676 (0.742041945) → 3f3e125d (0.742467701), +4.257559776e-4, 0.000709534 | 3ea5b2e4 (0.323630452) → 3ea559f9 (0.322952062), −6.783902645e-4, 0.001131058 |

Per-draw catch flags for each host (pair 0, pair 1) are printed in `cell.log`, for example AE029 round(1000·s): `00 00 11 11 11 01 01 01`.

## Probe and validation

**Probe** [measured]. `~/.cache/px19-1213/` is a copy of PX18b's generated probe (`~/.cache/px18b-1213/src`, read only) plus `src/cell.rs` and a `--cell` switch in `main.rs`, and a public `strength::ramp` wrapper for the unchanged `ramp_plate`. Rust 1.99.1, dependency-free, no comments in the new module, built offline with `-j 3`, `TMPDIR` and `CARGO_TARGET_DIR` inside that folder. SHA-256 of `LC_ALL=C sha256sum Cargo.toml Cargo.lock src/*` is `affc04119510892b4635e4af01b217cef30abe4851ebb3290e96f9f2688cef1d`. `src/cell.rs` is `e1c983c030c6d8be00d3ea55be4c10999f1201607fe319bbd2d874a72dd59621`.

- `cargo run --offline -j 3 -- --cell` exited 0 and wrote `cell.log` (75 lines, SHA-256 `10aa9d5eaf97f3e3b726b5c3274997f2ba0ec33dcbcc946f99675e54edff10f4`).
- `cargo run --offline -j 3 -- --samples` (the round-18 full fixture, weak set, all 16 draws and catalogue check, without `--emit`, reading PX18's `catalogue.tsv`) exited 0 after about 3 minutes. Its 858-line `full.log` (SHA-256 `f20b7f63043a601e0a77de0688c56a7d1f56f81e76c3d68428d4dd7f1dc471b5`) is identical, line for line, to PX18b's `final.log` once the three cargo status lines are removed. It ends `all fixture checks passed and catalogue matches byte for byte`, and every draw prints `missing []`. So every round-18 figure, including those CV30 and CV31 reproduced, is unchanged.

**Scratch validation** [measured, 22:58–22:59 UTC]. X = `tools/xtask/target/debug/xtask` run from plugins-home, S = `~/.cache/px19-1213/val`.

1. Copied the installed `docs/system/plan/joins` and `docs/system/plan/gates` to S. Installed both studies as S/joins/effectcraft.tsv and S/joins/filmcraft.tsv, and both gate files as S/gates/effectcraft.tsv and S/gates/filmcraft.tsv.
2. `$X joins docs --hash effectcraft AE029 $S/joins` printed `ddbad7eb8b945dba`; `--hash filmcraft PR071` printed `aa0eaa01db33d838`. The installed folder still prints `3422376312644699` and `872123ef68256186`.
3. `$X joins docs` and `$X joins docs $S/joins` gave identical 787-line reports, SHA-256 `98648601c1f031495937a3a203be43c73753caf546537031fdbebcf25603dc7d` (the same as round 18).
4. `$X seams $S/joins ..` printed `seams 780 verified`.
5. `$X joins docs --gates effectcraft $S/joins` and `--gates filmcraft` each exited 1, with exactly eight diagnostics: CV32 and CV33 missing on each of the four gate lines.
6. With stand-in S/work/CV32-gates-confirm.md and CV33-gates-confirm.md naming both new hashes as accepted, both commands exited 0. The stand-ins were then deleted.

A first draft used semicolons inside the new sentences. `joins docs` read them as clause separators and failed with "converted acceptance needs held" on both rows; the delivered text uses full stops instead.

## Limits

- Model arithmetic only. No app, guest, runner, cache, sink, tier, GPU or file path ran. X69 stays open. The model treats a keyed host as serving the prior render on a key match; it does not model partial reuse, eviction or a key that mixes strength with other inputs.
- The exposure rates are modelled collisions over 10⁶ draws, not live outcomes, and give no credit. Keys merging pairs only slightly more than 2e-5 apart (for example 2.5e-5 steps) are exposed with a per-draw rate near 0.001. The row declares them exposure only.
- One fixed pair covers one cell. A key wrong only away from 0.5 is exposed only through the drawn pairs.
- Not checked by an independent implementation: the cell stream generator and its 32 printed pairs ran only in this probe.
- Everything in PX18's "What stays uncredited" list still applies, including the opacity draw ranges not examined against X70(7).
