# RB210 · TextureCraft TG174 round 8 · recomputation

13 December 2026 UTC, 22:58–23:00. Reviewer RB210, a bounded recomputation of the round 8 report (`P15-texturecraft-gates/report.md`, section "Round 8"). I used only the committed report, the committed TSVs and pinned source `plugins-texturecraft@9db7c11ba5a5`. I read no writer scratch directory.

## Hash and diff · measured

- `tools/xtask/target/debug/xtask joins docs --hash texturecraft TG174 docs/system/plan/work/P15-texturecraft-gates` prints `86720260e7117aff`, the brief's hash. plugins-home HEAD was `d67cf63`.
- `diff docs/system/plan/joins/texturecraft.tsv P15-texturecraft-gates/texturecraft.tsv` gives one changed line, line 95 (TG174). No other row differs.
- The manifest `gates-texturecraft.tsv` names TC-S1, TG174, `86720260e7117aff`, RB209 = correctness and RB210 = recomputation.

## Pinned quantizers · source

At `9db7c11ba5a5`:
- `crates/texel/src/tile.rs`: `to_u16(v) = (v.clamp(0,1) * 65535.0 + 0.5) as u16`; `to_u16_signed(v) = to_u16(v * 0.5 + 0.5)`.
- `crates/paint/src/commit.rs`: `enc` calls `to_u16_signed` for signed channels and `to_u16` otherwise.
- `crates/formats/src/export/mod.rs:1824–1826`: `quantize_u16(v) = (v * 65535.0 + 0.5) as u16` (no clamp).
- `crates/texel/src/lib.rs:20–24`: `linear_to_srgb`, linear branch `v * 12.92` at `v <= 0.0031308`.

I copied these four functions into the probe, in binary32.

## Six neighbour words · measured

| Input | Operand | Scaled | Word | Report |
|---|---|---|---:|---|
| red `0x3a9d0bb5` | sRGB `0x3c7da0fd` | `0x447d9fff` | 1014 | 1014 ✓ |
| red `0x3a9d0bb6` (tie) | `0x3c7da0fe` | `0x447da000` = 1014.5 | 1015 | 1015 ✓ |
| red `0x3a9d0bb7` | `0x3c7da100` | `0x447da002` | 1015 | 1015 ✓ |
| flow `0x3e7ffaff` | same | `0x467ff9ff` | 16382 | 16382 ✓ |
| flow `0x3e7ffb00` (tie) | same | `0x467ffa00` = 16382.5 | 16383 | — |
| flow `0x3e7ffb01` | same | `0x467ffa01` | 16383 | 16383 ✓ |
| h = −2^-23 mm `0xb4000000` | `0x3effffff` | `0x46fffeff` | 32767 | 32767 ✓ |
| h = 0 (tie) | `0x3f000000` | `0x46ffff00` = 32767.5 | 32768 | — |
| h = +2^-23 mm `0x34000000` | `0x3f000000` | `0x46ffff00` | 32768 | "rounds back to 0.5" ✓ |
| h = +2^-22 mm `0x34800000` | `0x3f000001` | `0x46ffff02` | 32768 | 32768 ✓ |

Every operand, scaled bit pattern and word matches the report table and the row text (line 95). The Height path uses the report's mapping v = h/2 before `to_u16_signed`; I did not verify that mapping against the app (the report lists it as a limit too).

## Mutants · measured

Each mutant adds 256 when its stage's scaled binary32 operand has the trigger bits. Cases: the three red inputs, three flows and three heights above.

| Mutant | Fails | Other cases |
|---|---|---|
| red below `0x447d9fff` (RB187) | red `0x3a9d0bb5` gives 1270 | pass |
| red above `0x447da002` | red `0x3a9d0bb7` gives 1271 | pass |
| coverage below `0x467ff9ff` | flow `0x3e7ffaff` gives 16638 | pass |
| coverage above `0x467ffa01` | flow `0x3e7ffb01` gives 16639 | pass |
| Height below `0x46fffeff` | h `0xb4000000` gives 33023 | pass |
| Height above `0x46ffff02` | h `0x34800000` gives 33024 | pass |

Each mutant fails only its new case, and the two tie cases pass for all six. On the round 7 plate (all 65,536 stored words through `linear_to_srgb(w/65535)` and through `w * (1/65535)`), neither red trigger and neither Height trigger is ever hit: 0 plate failures, matching the report's "0 without the new cases" for the plate part.

Reachability claims reproduce: among binary32 operands `0x3efff000..=0x3f001000`, none scales to `0x46ffff01` and exactly one scales to `0x46fffeff`. Among red inputs `0x3a9d0000..=0x3a9e0000`, none transfers to scaled `0x447da001`.

## Draw replay · measured

I replayed records 1 and 6 from the round 5 generator text (repeated in the report under "Exact draw generator and replay · unchanged from round 5"): SplitMix64, rejection `index(n)`, y, direction, three recipes, Fisher–Yates with redraw when direction is last. Each used 27 words on attempt 1, with no rejected `index` word and no reshuffle.

Record 1 (seed `54433137342d5031`) words: 5a5cf640ed94bbd7 a94a912b648376c5 6be8815780f03666 32e305f02105c41b 6c194a696b0f83b8 40ad0b1ab12539fc 10293d159792b3ba 82747699a1086dab ff2b6434ef49b562 deb56d51c5bc2724 44204595c9fa927d f02fd3c4d2ca4b53 c420006fbd735898 21ef4d9fd8c7f80c aa1cd53e4050383f c87192062b78fc34 6727743c80c34818 7140df9c99f45901 76f5730592dbc545 5611614d1cc769c8 3f3b1303e29bd8d6 b1b235953e6b3cf4 5c29824b1b8c20ad 00306a5a30f9574d b009f5601e0efc3d 9d06b2d0237defad 94e890bf92e4d34d. These equal RB188's printed attempt 1 words.

Record 6 (seed `54433137342d5036`) words: ba930239eb32e937 8ecd26094d265d5c 3ed3884be4c1984f 60b92f63be900925 b29cc3a0a73af679 3ddd348e0009047b 3f20fbaccee024f4 06faaeeb79d0af28 d22cec9261c010ae 162baff7f38afa67 1fe7e3cb09f53b57 e501bee3fd1532d1 51da892b42913966 129448ba72e8d438 c1e3d8ebf2dd6c9a 2f8244617f505eb3 8f769efaafc65aaa c904f1c12951eb90 c7a482d879e2959a eb0c6357389cc676 a4d1c0710adf8dc8 356e61f010aaeaef 711fbb1339a65c93 807af224df2d6518 39454a96a3b5db86 49d2a5919fe56fd0 6cdd7b9bf9555966.

Both generated 33-field lines are byte-identical to report lines 1 and 6 (`diff` empty). The eight lines copied from the report with one LF each hash to `fdab3d222d1bf8f8d846658c51ff995b28f33d698d2f020ae298cdd89ff8a1a2`, the stated digest.

Admission was not rerun: I checked generation, not the admission steps. Since round 8 consumes no RNG word and changes no admission sentence, the records' feasibility rests on RB188 and earlier rounds.

## RB188 figures · measured

- Plate: 768 × 768 = 589,824 texels = 65,536 covered + 524,288 padded ✓.
- Split-byte packer (high byte of `s as u16`, low byte of `(s+0.5) as u16`, `s = linear_to_srgb(w/65535)·65535`): 130 words differ per lane, so 1,170 samples per RGB lane with one covered and eight padded copies ✓; padded-only 1,040 ✓.
- First mismatch word 1,443, transferred bits `3e23ff6c`, pinned 10,496, fault 10,240 ✓.

## Probe

`/home/ash/.cache/rb210-1213/probe/`, one dependency-free file, no comments. Rust 1.99.1 stable, `cargo run --release --offline -j 3`, TMPDIR and target inside `~/.cache/rb210-1213/`.

- `probe/src/main.rs`: `81066d53e39e550b77daf819a9e09a5ad8d05778d3fc100e8bca9fe40268a9f6`
- `probe/Cargo.toml`: `4f5868f5f131a4c7d57feeddf3adfeb69072d589569e8d3d71b31451677d2047`
- `results.txt`: `bbbe802721093ed7873fc734fa3934fa62553ba07599712aad0395c30df73db2`

## Limits

- Not checked: the fixed-schedule part of "0 failing samples without the new cases" (the paint flows, heights and RGB values listed in the round 8 table); I checked only the plate part and the issued cases.
- Not checked: the h mm → v = h/2 mapping against the live app; the new mark layout on rows 24, 25, 36, 37 and its effect on near-chart admission; admission of any record; records 2–5, 7, 8 from their seeds; G, B and Height plate lanes for the split-byte packer (lanes are permutations of all 65,536 words, so the RGB count is the same by construction).
- No app, runner, PNG codec or guest was run. Compiler: x86_64 Linux, binary32 `powf` from this runtime's libm.

## Result

Every figure I checked reproduces: hash, one-row diff, six neighbour words, six mutants each failing only its new case, reachability claims, two record replays with printed words, the records digest, and three RB188 figures. I found no mismatch, no unreplayable draw and no infeasible case.

Verdict TG174: accept 86720260e7117aff
