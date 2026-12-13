# P15 · TextureCraft seam-stroke gate

## Round 8 · 13 December 2026 UTC, 22:51–22:57

**Paper and measured.** TG174 stays `paper+converted` under TC-S1. The new row hash is `86720260e7117aff` (was `23a23eb2c530396f`). RB187 rejected round 7: a PNG16 quantizer that adds 256 codes only when the scaled binary32 operand is `0x447d9fff`, one step below the row's linear PNG tie, passes every issued case with probability 1. Round 8 issues both binary32 neighbours of every quantizer tie the row credits, on every lane that credits one, and declares every other single-operand quantizer fault uncredited. Admission, the draw generator, the eight records, the round 7 plate and every figure RB188 reproduced are unchanged. The manifest requests RB209 (correctness) and RB210 (recomputation). [Row](texturecraft.tsv#L95) · [Manifest](gates-texturecraft.tsv) · [RB187](../RB187-tc-review.md) · [RB188](../RB188-tc-review.md) · [X70](../../README.md#L78)

### Row changes

Only TG174 changes, and only in `acceptance` and `evidence`. All other rows are byte-identical (checked by diff). Each new sentence sits inside an existing `case:` clause, so the case count, admission sentences and the `held:` clause are untouched.

| Where | Round 7 | Round 8 |
|---|---|---|
| Native quantizer control, after "Compare G and B by the ordinary E rule." | One export, red `0x3a9d0bb6` (tie, 1015) | Two more staged exports, templates `$mesh_$textureSet_quantizerBelow` and `…Above`. Red `0x3a9d0bb5` must give 1014 on the whole red lane; red `0x3a9d0bb7` must give 1015. Bound by `obs.delivered_plane@1` and `obs.file_fields@1`; another consumed operand makes the export invalid, not passed. |
| Seam plate, after "Height word 32768 at h=0 is the half-up tie 32767.5." | Tie marks only, at (-1,26) and (0,27) | Coverage neighbours: flow `0x3e7ffaff` at (-1,24) and (0,25) gives 16382; flow `0x3e7ffb01` at (0,24) and (-1,25) gives 16383; RGB zero, h=0, Height 32768. Height neighbours: flow 1, RGB zero, h=-2^-23 mm (`0xb4000000`) at (-1,36) and (0,37) gives Height word 32767; h=+2^-22 mm (`0x34800000`) at (0,36) and (-1,37) gives 32768. Words required at the covered texels and their reciprocal padding; consumed `to_u16` operands bound via `obs.route_trace@1` and `obs.delivered_plane@1`. |
| After "…earn no separate tie credit." | (none) | The per-lane tie list (below) and the uncredited declaration. |
| Null list | ends "…also fail the plate." | Adds RB187's below-tie quantizer (1270 instead of 1014) and the five other neighbour faults. |
| Evidence | "…RB187/RB188 reviews are owed." | Names round 8 and RB209/RB210. |

The neighbour marks use rows 24, 25, 36 and 37, which no round 1–7 mark, control or sweep uses (sweep is y=40..55; controls rows 8–15; marks rows 12–35 on the listed coordinates). Each neighbour appears once on each tile, crossed, so near-chart edge repeat of a mark never equals its far-chart value.

### Credited ties, per lane · paper (X70(3))

Pinned source at `plugins-texturecraft@9db7c11ba5a5/crates/`: paint encodes with `to_u16(v) = (clamp(v,0,1)·65535 + 0.5) as u16` and `to_u16_signed(v) = to_u16(v·0.5 + 0.5)` (`texel/src/tile.rs:227–243`, called from `paint/src/commit.rs:18–20`). The PNG writer uses `quantize_u16(v) = (v·65535 + 0.5) as u16` (`formats/src/export/mod.rs:1824–1826`) after `linear_to_srgb` (`texel/src/lib.rs:20–24`).

| Stage and lane | Tie (scaled binary32) | Issued below | Issued above | Status |
|---|---|---|---|---|
| PNG red, linear sRGB branch | `0x447da000` = 1014.5 (red `0x3a9d0bb6`) | red `0x3a9d0bb5` → `0x447d9fff`, word 1014 | red `0x3a9d0bb7` → `0x447da002`, word 1015 | new, both |
| Paint coverage | `0x467ffa00` = 16382.5 (flow `0x3e7ffb00`) | flow `0x3e7ffaff` → `0x467ff9ff`, 16382 | flow `0x3e7ffb01` → `0x467ffa01`, 16383 | new, both |
| Paint Height (signed) | `0x46ffff00` = 32767.5 (h=0) | h=-2^-23 mm, operand `0x3effffff` → `0x46fffeff`, 32767 | h=+2^-22 mm, operand `0x3f000001` → `0x46ffff02`, 32768 | new, both |
| PNG G, B, Height; paint RGB | none credited | — | — | single-operand faults uncredited |
| Viewport Height f16 (±4093/4096) | reachable only from stored words 24 and 65511 | — | — | the display conversion plate feeds all 65,536 stored words; no stored word reaches a binary32 neighbour |

**Reachability.** The probe scans 129 binary32 operands around each tie. Red: scaled `0x447da001` needs operand `0x3c7da0ff`, and no red constant gives it (`…bb6` → `…a000`, `…bb7` → `…a002`), so `0x3a9d0bb7` is the nearest issuable input above. Paint Height: no binary32 operand gives scaled `0x46ffff01`, because operand steps above 0.5 are 2^-24, about two scaled steps; h=+2^-23 mm rounds back to operand 0.5, so +2^-22 mm is the smallest h that moves it. Coverage: both one-step neighbours are reachable and issued. The row declares a single-operand quantizer fault at any other scaled value uncredited, naming red `0x447da001` and paint Height `0x46ffff01`.

### Decision-changing observation · measured

Each mutant adds 256 codes when the scaled binary32 operand of its stage has exactly the trigger bits, and is pinned elsewhere. "Without the new cases" is the round 7 model: the E plate (all 65,536 stored words through the RGB transfer and the Height path), the three issued ties, and the fixed paint flows (1, 0, 2/65535, 128/65535, 0.375, 0.45, 0.5, 0.66), heights (±2, ±1.5, 0.5, ±1, ±0.75, 1.25, 17/65535, 96/65535, ±1.998535, -3/65535 mm) and RGB values the row names.

| Mutant (stage, trigger) | Fails in round 8 | Failing samples without the new cases |
|---|---|---|
| RB187: red below, PNG `0x447d9fff` | red neighbour export (1270 instead of 1014) | **0** |
| Red above, PNG `0x447da002` | red neighbour export | 0 |
| Coverage below, paint `0x467ff9ff` | coverage neighbour marks | 0 |
| Coverage above, paint `0x467ffa01` | coverage neighbour marks | 0 |
| Height below, paint `0x46fffeff` | Height neighbour marks | 0 |
| Height above, paint `0x46ffff02` | Height neighbour marks | 0 |

So each new clause has a host that fails with it and passes with it ablated. Every round 4–7 fault still fails: the new sentences add cases and remove none, and the round 7 plate, nulls and records are unchanged.

### Hard counterexample · measured

*A quantizer wrong only one binary32 step above a tie on the Height lane, not on red.* The row now lists every credited tie per lane. On paint Height the issued above-neighbour, h=+2^-22 mm, reaches scaled `0x46ffff02`, and the mutant at that value fails (32768 + 256). The literal one-step value `0x46ffff01` is reached by no binary32 operand, so no host input can expose a fault there; the row declares it uncredited. On the PNG Height lane no tie is credited: its operands come from stored words, and the round 7 plate already compares every stored Height word on both branches.

### Falsifiable test

Install the row and run the two red neighbour exports and the eight neighbour marks. Null outcome: a route that writes no neighbour files, or leaves the marks unpainted, fails the required words (1014, 16382, 32767 against an empty plate's 0). Positive: the pinned quantizers give the table's words. Ablation: removing any one new clause lets its row in the mutant table pass every remaining case.

### Unchanged figures

RB188's figures stand: plate 768 × 768 px with 65,536 covered and 524,288 padded texels; RB146's split-byte packer fails 1,170 samples per RGB lane (130 words); the padded-only variant fails 1,040 per lane; first mismatch word 1,443 (10,240 instead of 10,496). The eight records are byte-identical (SHA-256 `fdab3d222d1bf8f8d846658c51ff995b28f33d698d2f020ae298cdd89ff8a1a2`). Round 8 consumes no RNG word and changes no admission sentence. Round 7's probe was not rerun; nothing it reads changed.

### Probe and validator · measured

Dependency-free Rust probe at `/home/ash/.cache/p15h-1213/probe/`, one file, no comments. Rust 1.99.1, x86_64 Linux, built offline with `-j 3`, TMPDIR and target under `/home/ash/.cache/p15h-1213/`. Format and Clippy with warnings denied pass. Debug and release output are byte-identical.

- `probe/src/main.rs`: `71f05351ca40e5ee94b3264cb045232cdca618d4653959a737b8212f46921a6d`
- `probe/Cargo.toml`: `9b7f1be6c5cb46cf605f4e1bd117708af70094173b40507d85d994067832ac3c`
- Output `results.txt`: `4b833c8b59f83ee35c8d91a106ecefd43861eef560314fd28af87ff63d710af5`
- Row edit `edit/row8.py`: `3a7abd3c72e8e8c12bee0ae91e4543a7f701afe5a1e35dd08a16d372720b15fc`; validator `validate8.sh`: `98df12189b2f297ad47349e2b24dd45ae056f1fd6980170882c4ccf44f8921d3`

```sh
cd /home/ash/.cache/p15h-1213
TMPDIR=$PWD/tmp CARGO_TARGET_DIR=$PWD/target cargo +stable run --release --offline -j 3 --manifest-path probe/Cargo.toml
cd /home/ash/Projects/artCraft/work/plugin-system/plugins-home && bash /home/ash/.cache/p15h-1213/validate8.sh
```

Validator, on a scratch copy of `docs/system/plan/joins` and `gates`: the installed report matches the live one; `joins docs` with the round 8 row gives an identical report (empty diff); `xtask seams` prints `seams 780 verified`; `joins docs --gates texturecraft` fails with both reviews missing, fails with only RB209's stand-in, and passes (`TC-S1 1`) with both. The stand-ins were deleted. The installed joins and gates were not edited.

**Limits.** The fault model checks the row's fixed operands and the full stored-word domains; it does not replay every dab operand of the eight records, so "passes without the new cases" is bounded to those, as in RB187. The paint operand mapping h mm → v = h/2 is the row's own (it gives words 24, 65511 and 32767 as required); the marks require the observed consumed operand, so a different live mapping makes them invalid, not passed. Marks at the same y on both tiles (rows 24, 25, 36, 37) are a new layout; their effect on near-chart admission is argued, not run. No app, runner, PNG codec or guest was run; live proof is owed.

## Round 7 · 13 December 2026 UTC, 22:29–22:37

**Paper and measured.** TG174 stays `paper+converted` under TC-S1 at hash `23a23eb2c530396f`. RB146 rejected round 6 because a PNG16 packer that loses the carry from the low byte passes every fixed control and all eight records. Round 7 adds one fixed case, the exhaustive E conversion plate. It sends every stored RGB word and every stored Height word, 0 through 65535, through the real E transfer and PNG16 writer, on the covered branch and on the padded branch of `map_renderer.rs:143`, and compares every PNG word bit-exactly against the pinned conversion of the plate's input word. RB146's packer fails the plate on 130 words per RGB lane. Admission, the draw generator, the eight records and every figure RB147 reproduced are unchanged. The manifest requests RB187 (correctness) and RB188 (recomputation). [Row](texturecraft.tsv#L95) · [Manifest](gates-texturecraft.tsv) · [RB146](../RB146-tc-review.md) · [RB147](../RB147-tc-review.md) · [X70](../../README.md#L78)

### Row changes

Only TG174 changes. Admission sentences, the generator, the X71 axes and the guest nets are untouched.

| Where | Round 6 | Round 7 |
|---|---|---|
| New fixed case, after the native quantizer control and before the placement row sweep | (none) | "Exhaustive E conversion plate", specified below. It consumes no RNG word, stays outside admission and earns E conversion credit only. |
| Own-acceptance list | "The placement row sweep, reopen, flatten, isolated conversion and isolated guest value plates…" | Adds the exhaustive E conversion plate. |
| Uncredited, inside the new case | (none) | A conversion fault gated on a seam-crossing padding address, rather than on the padded branch, is uncredited outside the reciprocal gutter words. The plate has one chart, so its flat and seam sources coincide. |
| Null list | ends at "PNG ties-to-even writes 1014…" | Adds RB146's split-byte packer (130 words per RGB lane, first at word 1443: 10240 instead of 10496), the same packer on padded texels only (1,040 padded samples per lane), and truncation, round half down, byte swap and a 65536 scale. |
| Evidence | "…RB146/RB147 reviews are owed." | Names the round 7 plate and RB187/RB188. |

### The plate · paper

Pinned source at `plugins-texturecraft@9db7c11ba5a5/crates/`: `formats/src/export/map_renderer.rs:133–155` picks `At::Texel(x, y)` for a covered texel and the dilation source otherwise, then calls the same `sampler.sample` and writes one shared `f32` buffer. `formats/src/export/mod.rs:1774–1791` applies `linear_to_srgb` to sRGB lanes and `clamp(0, 1)` to others, and `quantize_integer` writes `quantize_u16(value).to_ne_bytes()` for 16-bit output (`mod.rs:1824–1838`, `quantize_u16(v) = (v * 65535 + 0.5) as u16`). `texel/src/lib.rs:20–24` gives `linear_to_srgb`. `texel/src/tile.rs:233–247` gives `from_u16(w) = w * (1/65535)` and `from_u16_signed(w) = from_u16(w) * 2 − 1`. `texel/src/dilate.rs` pads each uncovered texel from its nearest covered texel in Chebyshev steps.

Layout, as the row states it:

- A separate staged native export directory, guest bypassed, Dilation(8), empty BakedMaps, default opacity and Specular, native size, no overrides.
- One plate set of **768 × 768 px**, one UV tile, one chart. Its covered texels are exactly the **65,536 cell centres** (3i+1, 3j+1), i, j = 0…255. Each centre is covered by one axis-aligned UV square of 0.5 px side on the texel centre.
- At centre (3i+1, 3j+1) store `w = 256·j + i`: BaseColor words (w, w XOR 0x5555, w XOR 0xaaaa) and Height word w. Each lane is a bijection of 0…65535.
- Every other texel is in exactly one 3 × 3 cell. Its centre is one Chebyshev step away. Any other centre is at least two steps away. So its only nearest source is its own centre, whatever the tie rule. That gives **524,288 padded texels**, eight per word.
- Precondition: the observed covered mask equals the 65,536 centres, and the observed flat and seam dilation source of each padded texel is its cell centre. Otherwise the plate is invalid, not passed.
- Request the standard BaseColor RGB16 and Height Gray16 PNG maps. Each file is 768 × 768 px: 1,769,472 RGB samples and 589,824 Height samples.
- Expected PNG word at every texel, with no tolerance: `quantize_u16(linear_to_srgb(from_u16(w)))` per RGB lane, and `quantize_u16` of the pinned Height sample clamped to 0…1 for Height, where w is the lane's word at the texel's cell centre. The verifier computes these on the same target and runtime as the native build, as the row already requires for E.

So each of the four lanes carries every stored word once on the covered branch and eight times on the padded branch. The plate is fixed. It has no draws.

### Decision-changing observation · measured

The probe models the plate, the pinned conversion and six packer mutants. "Schedule" is RB146's word model of everything except the plate: the 87 fixed RGB words, the Height plate and Height-by-mask words, the ±1.5 mm marks, Height anchor 32772, and every RGB and Height word the eight records can issue over all 36 level, flow and mask combinations. Each schedule word is tried on both branches. The quantizer tie is the native control's constant `0x3a9d0bb6`, expected 1015. Counts are failing samples per lane: R, G, B, Height.

| Packer (t = transferred binary32, s = t·65535) | Full plate | Covered-only plate | Schedule without plate (RGB, Height) | Tie | First plate failure |
|---|---|---|---|---|---|
| Pinned `(s + 0.5) as u16` | 0, 0, 0, 0 | 0, 0, 0, 0 | 0, 0 | 1015 | none |
| Split byte: high byte of `s as u16`, low byte of `(s − high + 0.5) as u16` | 1,170 each RGB, 0 | 130 each RGB, 0 | **0, 0** | passes | w=1443, t `3e23ff6c`: 10240 not 10496 |
| Truncate `s as u16` | 294,687 each RGB, 50,868 | 32,743, 5,652 | 934, 32 | fails | w=1: 12 not 13 |
| Round half down `ceil(s − 0.5)` | 2,277 each RGB, 0 | 253, 0 | 8, 0 | fails | w=886: 7902 not 7903 |
| Byte swap (wrong file byte order) | 587,655 each RGB, 587,520 | 65,295, 65,280 | 1,868, 946 | fails | w=1: 3328 not 13 |
| Scale 65536: `min(t·65536 + 0.5, 65535)` | 408,348 each RGB, 295,479 | 45,372, 32,831 | 904, 604 | passes | w=119: 1538 not 1537 |
| Split byte on padded texels only | 1,040 each RGB, 0 | **0, 0, 0, 0** | **0, 0** | passes | w=1443 on a padded texel |

- **The split-byte packer fails on the plate alone.** It is wrong on 130 stored words per RGB lane, words 1,443 through 64,956, each 256 codes short. This matches RB146. On the plate that is 130 covered and 1,040 padded samples per lane. Without the plate it passes the whole schedule model and the tie, as RB146 found. Height never differs on this runtime.
- **RB146's falsifier is on the plate.** Word 13,327 sits at covered texel (46, 157), with its padded copies at x 45…47, y 156…158. Pinned writes 32000. The split-byte packer writes 31744.
- **The other four structural packers fail the plate too.** Truncation, round half down, byte swap and the 65536 scale fail it on every lane they change. Unlike the split-byte packer, they also fail without the plate: each changes at least 8 schedule samples, and truncation and round half down also fail the tie. So for them the plate is a second, exhaustive catch, not the only one. The brief expected them to pass with the plate removed; on this model they do not.
- **Every packer is decided.** Each lane holds every stored word on both branches, so any packer that differs from pinned `quantize_u16` on any stored word, on either branch, fails the plate. This is by construction, not sampling: the probe checks that every word appears on both branches in each lane.

### Hard counterexample · measured

*A writer correct on the plate but wrong only on the padded-sample path at a seam gutter.* The plate runs through both branches of `map_renderer.rs:143`. The probe's last mutant applies the split-byte rule only to padded texels. It fails the full plate on 1,040 padded samples per RGB lane. With the plate's padded texels removed (the covered-only ablation: 65,536 covered, 0 padded) it passes, and it passes the schedule model too. So a covered-only plate would let it escape, and this plate does not.

**What stays uncredited.** The pinned writer gets one flat `f32` buffer with no path flag (`map_renderer.rs:151`, `mod.rs:1777`). A fault that depends on the padding path must therefore sit in the renderer. The plate has one chart, so its flat and seam-crossing sources coincide (`at(true)` and `at(false)` at line 143). A conversion fault gated on a seam-crossing address, as opposed to the padded branch, is decided only on the reciprocal gutter words the seam plate and sweep already check. The row declares it uncredited elsewhere.

### Falsifiable test

Build the plate from the layout above and run it through the native E export. Null outcome: a route that writes no plate files, or writes the stored words without transfer, fails the closed-file comparison. The positive test is the table: with the pinned packer every one of the 2,359,296 PNG words matches, and each of the six mutants fails it. The ablation is the covered-only column: the padded-only split-byte mutant passes it.

### Unchanged figures

Round 6's figures all stand, and RB147 reproduced them. The eight records are byte-identical (SHA-256 `fdab3d222d1bf8f8d846658c51ff995b28f33d698d2f020ae298cdd89ff8a1a2`). The probe replays all eight lines from the round 6 generator before it collects schedule words. The placement sweep (96 first deliveries, 1,344 dabs), the guest nets (135 + 27 sink plates, 4,158 + 918 dabs), the Height-by-mask results, the round 4 matrix counts, the margin table and (15/16)^8 = 0.596719474 are unchanged. I did not rerun round 6's `checks6.sh`; nothing it reads changed.

### Probe and validator · measured

New dependency-free Rust probe at `/home/ash/.cache/p15g-1213/probe/`, one file, no comments. It reuses RB146's conversion and generator code and the round 6 `records` file. Built offline with `cargo +stable build --release --offline -j 3`, Rust 1.99.1, x86_64 Linux, with TMPDIR and target under `/home/ash/.cache/p15g-1213/`. Format and Clippy with warnings denied pass. Debug and release output are byte-identical. Run time under 1 s.

- `probe/src/main.rs`: `dcbc4dbf8619583c06850bd3323420b07caf9b736981dd499ae39f351a4ae7f1`
- `probe/Cargo.toml`: `1ef39cf4a54222e9974d2c95522dd1c6c1746e227844342d14a4b98ca83b5ec6`
- `probe/records`: `fdab3d222d1bf8f8d846658c51ff995b28f33d698d2f020ae298cdd89ff8a1a2`
- Output `results.txt`: `3774e1eda5f995a827ace10f5431bc31cc0459874c2310d9a4f879a4bff9a454`
- Row edit `edit/row7.py`: `cd800b51508e13a4da410bf0d1b6e0212c14b251d30699620cc95a881838aa6a`; validator `validate7.sh`: `edb3383e8c6b09ea56621a44662dbba29525eb9a384c716e9072930d0ccdb89f`

```sh
cd /home/ash/.cache/p15g-1213
TMPDIR=$PWD/tmp CARGO_TARGET_DIR=$PWD/target cargo +stable build --release --offline -j 3 --manifest-path probe/Cargo.toml
./target/release/p15g > results.txt
```

**Validator.** `validate7.sh` runs from plugins-home on a scratch copy of `docs/system/plan/joins` and `gates`. `xtask joins docs` on the copy matches the installed report. With this row and manifest installed, the report is unchanged (empty diff) and `xtask seams` prints `seams 780 verified`. `--gates texturecraft` fails with both reviews absent, fails with only the RB187 stand-in, and passes with both stand-ins holding only `Verdict TG174: accept 23a23eb2c530396f`. The stand-ins were deleted. Result hashes are in `/home/ash/.cache/p15g-1213/results/validate.sha256`.

### Limits

- This is a numerical model of the conversion and the layout. The live plate needs the X69 runner, the native export, the observables and a real 768 px plate mesh. That a 0.5 px UV square marks exactly its own texel covered under the pinned bake is **unverified**; the row's precondition makes a wrong mask fail as invalid rather than pass.
- The Height operand is RB146's model, `clamp(from_u16_signed(w)·0.5 + 0.5)`. I did not trace the pinned Height map's sample route beyond `tile.rs:245–247`. The row states the pinned Height sample, not this formula.
- The schedule column is RB146's word model, not the full round 6 schedule. It shows the split-byte packers pass without the plate. It does not show which full-schedule check catches the other four.
- The `powf` results, and so the 130-word set, depend on the target math runtime. The row requires a same-target verifier.
- Seam-address-gated conversion faults are declared uncredited, not tested.

## Round 6 · 13 December 2026 UTC, 21:40–22:21

**Paper and measured.** TG174 stays `paper+converted` under TC-S1 at hash `5ba60f92180c29cc`. RB131 rejected round 5 because a brush that drops every dab on atlas row y=44 px passed all eight records. Round 6 adds a fixed placement row sweep: every y from 40 through 55 px, in both directions, on V, B and E. The y=44 brush now fails on every run, in both directions and in reverse only. Round 6 also adds nine Height-by-mask plates at flow 1, which close RB131's paired Height and mask fault. Admission, the draw generator, the eight records and every figure RB132 reproduced are unchanged. The only count that moves is the guest net, which gains 27 sink plates and 918 dabs beside the unchanged 135 and 4,158. The manifest requests RB146 (correctness) and RB147 (recomputation). [Row](texturecraft.tsv#L95) · [Manifest](gates-texturecraft.tsv) · [RB131](../RB131-tc-review.md) · [RB132](../RB132-tc-review.md) · [X70](../../README.md#L78) · [X71](../X71r-review.md#L35)

### Row changes

Only TG174 changes. Admission sentences are untouched.

| Where | Round 5 | Round 6 |
|---|---|---|
| New fixed case, before the held oracle | (none) | "Placement row sweep": for each y in 40..55 and each direction, a fixed e=1 stroke with RGB (0.75, 0.5, 0.25), h=1.5 mm, f=1, m=0.5, compared at the first delivery on V, B and E (complete planes, textures, both PNG files, covered reimport). 96 first deliveries and 1,344 dabs per run. It consumes no RNG word and stays outside admission. The native flatten transaction, save and reopen, and the isolated plates earn no row credit. |
| Guest value net | 45 plates per sink | Adds nine Height-by-mask plates at f=1: m=j/8 for j=0..8, each with h=−2+i/4 mm for i=0..16, RGB (0.75, 0.5, 0.25), the same odd-mask dab places. 9 more plates per sink. |
| Gap claim | "…in the Height-by-flow domain contains a tested pair." | "…in the Height-by-flow domain at unit mask, or in the Height-by-mask domain at f=1, contains a tested pair." |
| Net uncredited list | ends at "unlisted flow and mask pairings are uncredited." | Adds: Height with mask at any flow other than 1 is uncredited. A rounding fault gated on a mask band is uncredited (example: flow rounded to binary16 only for mask 0.45 to 0.58), with the corrected reason below. |
| Own-acceptance list | "The reopen, flatten, isolated conversion and isolated guest value plates…" | Adds the placement row sweep. |
| X71 axes | E, D, C, K, H, F, S, T | Adds P, the active placement row. P-D, P-C and P-S are enumerated by the sweep. P-E, P-K, P-H, P-F and P-T are exercised only at the drawn row and y=47 and 63; a fault on another row that needs any of them is uncredited. Height with mask gets its own 17 by 9 grid at f=1. |
| Second declared uncredited class | Height paired with mask or RGB, example Height 1.0 to 1.45 mm with mask 0.45 to 0.66 | Height with RGB stays uncredited. Height with mask is credited only on the f=1 grid; regions narrower than 0.25 mm or 1/8 in mask, or needing flow below 1, are uncredited. The example region now fails. |
| Null list | ends at the two-step Redo and PNG tie faults | Adds the Height-at-mask guest (32768 instead of 43008 at h=1.25 mm, f=1, m=0.5) and the y=44 brush in both directions or reverse only. |
| Evidence | "…RB131/RB132 reviews are owed." | Names the round 6 additions and RB146/RB147. |

### Decision-changing observation · measured

**Placement row table.** The sweep stroke gives the same words on every row and in both directions, as the oracle says it must. "Mates" are the reciprocal red words at x=48 and x=207, on the padded plane and on the viewport plane. Forward fills gutter columns x=48, 49 and 200–207. Reverse fills x=48–55, 206 and 207. Each run compares the complete flat plane (B), padded and packed viewport planes (V), both PNG files and the covered reimport (E) at every texel. [Sweep log](</home/ash/.cache/p15f-1213/results/sweep.log>)

| y px | Direction | Painted texels | Coverage k=−1, 0 | Red k=−1, 0 | Height k=−1, 0 | Mates x=48, 207 (padded and view) | Non-zero gutter reds |
|---|---|---:|---|---|---|---|---:|
| 40 | forward | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 40 | reverse | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 41 | forward | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 41 | reverse | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 42 | forward | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 42 | reverse | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 43 | forward | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 43 | reverse | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 44 | forward | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 44 | reverse | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 45 | forward | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 45 | reverse | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 46 | forward | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 46 | reverse | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 47 | forward | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 47 | reverse | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 48 | forward | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 48 | reverse | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 49 | forward | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 49 | reverse | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 50 | forward | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 50 | reverse | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 51 | forward | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 51 | reverse | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 52 | forward | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 52 | reverse | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 53 | forward | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 53 | reverse | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 54 | forward | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 54 | reverse | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 55 | forward | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |
| 55 | reverse | 14 | 32768, 65535 | 24576, 49151 | 45056, 57343 | 49151, 24576 and 49151, 24576 | 10 |

**Row faults.** A fault drops every dab of the active stroke on one row, either in both directions or only in reverse. The fixed marks and every other row stay correct. Each of the 32 faults fails the sweep at its row. The "without sweep" column runs the round 5 schedule: the fixed cases plus all steps of all eight recorded draws. [Row-fault table](</home/ash/.cache/p15f-1213/results/row-faults.tsv>)

| Dropped row | Both directions: sweep | Reverse only: sweep | Records passing without sweep (both / reverse only) |
|---|---|---|---|
| 40 | fails at (36,40), forward | fails at (46,40), reverse | 6/8 / 6/8 |
| 41 | fails at (36,41), forward | fails at (46,41), reverse | 8/8 / 8/8 |
| 42 | fails at (36,42), forward | fails at (46,42), reverse | 7/8 / 7/8 |
| 43 | fails at (36,43), forward | fails at (46,43), reverse | 8/8 / 8/8 |
| 44 | fails at (36,44), forward | fails at (46,44), reverse | 8/8 / 8/8 |
| 45 | fails at (36,45), forward | fails at (46,45), reverse | 7/8 / 7/8 |
| 46 | fails at (36,46), forward | fails at (46,46), reverse | 8/8 / 8/8 |
| 47 | fails at (36,47), forward | fails at (46,47), reverse | 0/8 / 0/8 |
| 48 | fails at (36,48), forward | fails at (46,48), reverse | 8/8 / 8/8 |
| 49 | fails at (36,49), forward | fails at (46,49), reverse | 8/8 / 8/8 |
| 50 | fails at (36,50), forward | fails at (46,50), reverse | 7/8 / 7/8 |
| 51 | fails at (36,51), forward | fails at (46,51), reverse | 8/8 / 8/8 |
| 52 | fails at (36,52), forward | fails at (46,52), reverse | 8/8 / 8/8 |
| 53 | fails at (36,53), forward | fails at (46,53), reverse | 8/8 / 8/8 |
| 54 | fails at (36,54), forward | fails at (46,54), reverse | 8/8 / 8/8 |
| 55 | fails at (36,55), forward | fails at (46,55), reverse | 8/8 / 8/8 |

- **The hard counterexample fails.** A brush that drops dabs only at y=44 in reverse fails the sweep at (46, 44) on its first reverse stroke. Each fixed row is painted in both directions, so direction by row is enumerated, not declared uncredited.
- **Without the row enumeration it passes.** No recorded draw uses y=44, so both y=44 faults pass all eight records and the fixed cases at y=47 and 63. Rows 41, 43, 44, 46, 48, 49 and 51–55 all escape the same way. A fresh set of eight admitted draws misses a given row with probability (15/16)^8 = 0.596719474, since admission leaves y uniform (RB131). With the sweep the escape chance is 0: the sweep is fixed and runs on every run.
- **All earlier faults still fail.** See "Unchanged figures" below.

### Height by mask · measured

- **Closed.** RB131's guest zeroes Height on 1.0 to 1.45 mm only while mask is 0.45 to 0.66. The new grid has four pairs inside: h=1.0 and 1.25 mm with m=0.5 and 0.625. The first failure is h=1.0 mm, m=0.5 at (45, 37) on V: Height word 32768 instead of 40960. At h=1.25 mm, f=1, m=0.5 the word is 32768 instead of 43008, as RB131 measured. With the nine new plates removed, the guest passes again (`omit-height-mask`).
- **Second route for Height.** The new grid also catches the RB83 Height-knot mutant at m=0.125, because the effective flow equals the flow net's f=0.125. So removing only the flow net's Height plate no longer lets that mutant pass (`omit-height` now exits 1). Removing both Height grids does (`omit-all-height` exits 0).
- **What remains declared.** Height with mask at any flow below 1, and Height-by-mask fault regions narrower than 0.25 mm in Height or 1/8 in mask. Height-only faults inside the 0.25 mm gap (for example 1.01 to 1.24 mm). Height paired with one or more RGB lanes. These are all named in the row.

### Correction to round 5 · paper

Round 5 said the flow-by-mask band 0.45 to 0.58 contains no drawn or fixed mask level. That is wrong, as RB131 found: it contains m=0.5. At that level the fixed strokes use flow 1 or 0 and the plates use j/8. Those operands and their products are exact in binary16, so a flow rounding gated on that band never changes a tested result. RB131 measured that at an unissued flow 0.67716 with m=0.5 it changes coverage from 22,189 to 22,192 codes. The row now declares mask-gated rounding uncredited with this reason. The fault stays a declared residual.

### Unchanged figures · measured

- **Records.** The eight records are byte-identical to round 5's (SHA-256 `fdab3d222d1bf8f8d846658c51ff995b28f33d698d2f020ae298cdd89ff8a1a2`). Draw 6 is still seed `…5036` attempt 1 at y=47 px. Replay of all eight records passes, and its log is byte-identical to round 5's.
- **Counts.** The round 4 matrix on the eight records gives 25,920 endpoint sequences (9,216 change the touched chart set), 11,520 class histories, 8,640 two-step histories, 576 ordered-mask histories and 28,224 reference transition checks. The round 5 guest net still has 135 sink plates and 4,158 dabs; the Height-by-mask plates add 27 sink plates and 918 dabs. [Matrix](</home/ash/.cache/p15f-1213/results/matrices-reference.log>) The replay gives 3,072 directed one-edit admissions and 7,712 fixed or walk edits. 32 of the 90 ordered endpoint pairs cross the −1/0 boundary.
- **Faults.** The warm-cross, Height-knot, Height-at-flow, two-step-Redo and Height-at-mask mutants fail. The `omit-endpoints`, `omit-height-flow-pairs`, `omit-jumps`, `omit-height-mask` and `omit-all-height` ablations pass, because each removes the check that catches its mutant. `omit-height` now fails, as explained above. [Negatives](</home/ash/.cache/p15f-1213/results/negative.tsv>) The 29 catalogue faults fail on all eight records (232 failures). The 13 rounding guests fail on all eight records. `catalogue.log`, `rounding.log` and `rounding-control.log` are byte-identical to round 5's. The four draw-1 model PNGs are byte-identical to round 5's and replay reproduces them.

### Exact draw generator and replay · unchanged from round 5

Each independent draw has its own 64-bit state. For recorded draw number d=1 through 8, set `seed(d) = 0x54433137342d5031 + (d - 1)`. Those eight seeds are feasibility and replay inputs. A live runner chooses its independent seeds after candidate freeze. The generator uses SplitMix64 with unsigned 64-bit wrapping and logical right shifts.

```text
next():
    state = state + 0x9e3779b97f4a7c15
    z = state
    z = (z XOR (z >> 30)) * 0xbf58476d1ce4e5b9
    z = (z XOR (z >> 27)) * 0x94d049bb133111eb
    return z XOR (z >> 31)

index(n):
    threshold = unsigned_64(-n) mod n
    repeat x = next() until x >= threshold
    return x mod n

level(lo, hi):
    v = lo + index(hi - lo + 1)
    return binary32(binary64(v) / 1000000)
```

For one attempt, first draw y=40+`index(16)`. Then draw the initial direction, which is reverse if `index(2)=1`. Consume the three recipes in order. Within each one, take an endpoint draw if one is listed, then take R, G, B, H, F and mask in that order. Bounds below are inclusive integer millionths. Recipe 1 reverses the initial direction and recipe 2 uses it. A constant consumes no RNG word.

| Recipe | Endpoint px | R | G | B | Height mm | Flow | Mask |
|---|---|---|---|---|---|---|---|
| 0 | 1 | 250000…330000 | 420000…490000 | 140000…210000 | −1850000…−1450000 | 660000…780000 | 600000…700000 |
| 1 | 2 + `index(2)` | 710000…830000 | 150000…240000 | 580000…680000 | 1610000…1910000 | 850000…940000 | 320000…440000 |
| 2 | 5 + `index(2)` | 470000…560000 | 650000…790000 | 360000…450000 | 300000…500000 | 470000…590000 | 820000…950000 |

Start the order at `[0,1,2,3,4,5]` for endpoint, direction, RGB, Height, flow and mask. Fisher–Yates runs indices j=5 down through 1, swapping j with `index(j+1)`. If direction is last, shuffle a fresh identity order using the next RNG words. All other admission is deterministic and consumes no RNG words. Admission compares only the reference, in this order.

1. Check the 384 directed binary-cube moves in ascending bitset order, then class order. Check the inherited isolated edits from each covering state in their printed order. For each, take both orientations, start lengths 4 then 1, offsets −3, −2, −1, +1, +2 and +3, and each immediate return. Then test −2→−1 and its return. Check the native single-step history battery and the component changes, then the seed walk and its reverse-order return. In each move, require a reference change above twice tolerance in each compared domain. For geometry, require this in each world column entering or leaving support. The tolerances are 1 flat or padded code, 1 viewport RGB code or 0.0005 signed Height, 3 PNG codes and 12/65,535 reimport units. Use the row's per-domain maximum within a column, and never pool across sinks for credit.
2. Check the fixed ±1.5 mm marks after storage, the near-band controls in the reciprocal gutters, then the per-gutter and per-block-row padding discriminators. No reduced-precision or other fault test takes part.
3. Check the new endpoint pairs from each covering state, both directions and all crossed columns. Check the new single-class sequences, the A↔C jumps with A→B and B→C, and the ordered-mask direction specimens. The isolated guest nets and native standalone cases have their own comparisons.

Stop at the first reference failure, and continue with the next attempt from the same PRNG state. The scratch generator selected with steps 1 and 2, then ran step 3 on all eight selected records. All passed, so the full rule admits these records. No attempt was rejected.

**Exact records.** Each tab-separated row has 33 fields. Read the seed as hex and the attempt and y as decimal. Then read six decimal class IDs in walk order. Each of the three recipes has eight fields: signed decimal e, direction (0 forward, 1 reverse), then binary32 bits in hex for R, G, B, Height in mm, flow and mask. Decode the float bits directly. For hit number i starting at 0, use q=i−12 through e, and k=q forward or k=−1−q in reverse. The world position, timestamps, fixed controls, covering states, net locations and history sequences are defined in the row. Copy the eight lines below with one LF after each. The record SHA-256 is `fdab3d222d1bf8f8d846658c51ff995b28f33d698d2f020ae298cdd89ff8a1a2`. The eight lines are byte-identical to round 5's.

```text
54433137342d5031	1	47	4	3	2	1	0	5	1	1	3e85475a	3eea57eb	3e2107b8	bfd01893	3f2950db	3f32ec29	2	0	3f41ac15	3e28a761	3f2accf7	3fd61180	3f5bb225	3ed82667	5	1	3f02c81d	3f280d3d	3ee2a3ad	3e9d651b	3f03d0e1	3f52e0e3
54433137342d5032	1	45	0	5	3	4	1	2	1	0	3e9f74ef	3ef77caa	3e277ccc	bfeb99f6	3f416a48	3f1d4d1f	2	1	3f4148ed	3e700608	3f170fe0	3fdb3587	3f6b8983	3ea6ff5c	6	0	3f06b485	3f3fe77d	3ec8eb25	3eb98245	3efdfdce	3f54ad79
54433137342d5033	1	42	2	1	4	3	5	0	1	1	3ea6310e	3edff067	3e4ca298	bfc062a2	3f2eea21	3f2a5322	2	0	3f38521e	3e3eac86	3f28dfad	3fd2cf9e	3f691cc1	3ec29414	5	1	3f04e571	3f497a9a	3ed195ee	3ee3af53	3f106f37	3f63e282
54433137342d5034	1	40	1	0	3	5	4	2	1	1	3e874752	3ef19e95	3e15f6ba	bfbc177f	3f380a6c	3f23b1d1	2	0	3f3d1dac	3e462d41	3f16031d	3ff123dd	3f6509f2	3ed96e16	6	1	3ef301c9	3f36338b	3eda4d0a	3ec97bb7	3f0c063a	3f71f9f0
54433137342d5035	1	47	0	4	1	5	3	2	1	1	3e84b429	3ee2f5dc	3e24ec20	bfd4d2f6	3f291559	3f1cf6be	2	0	3f3e1709	3e1d944b	3f2caada	3fdcbbf5	3f6c54ef	3ec03c8e	6	1	3ef79f02	3f418f60	3ec8e8a7	3ef9da59	3f0092bc	3f72c1d3
54433137342d5036	1	47	3	0	4	2	1	5	1	0	3e87f2c3	3ee71759	3e5517a4	bfcebe2f	3f2d5a5c	3f2413fd	2	1	3f41758e	3e30b4e1	3f2846fa	3feb9abf	3f59d580	3ebe7664	6	0	3f0ca70d	3f31e796	3edb43fa	3eca2b9d	3ef979c0	3f63fc87
54433137342d5037	1	50	2	1	3	5	4	0	1	1	3e9c4dcb	3eef0e0b	3e2cfaad	bfc79b13	3f370026	3f317072	2	0	3f465f42	3e33397e	3f1d63dc	3fd89995	3f6477ff	3eb2dc4d	6	1	3f020b0b	3f2fe3d2	3ecbbcb2	3ecc5176	3f08b567	3f526cc2
54433137342d5038	1	40	1	5	3	0	4	2	1	0	3e842763	3ef8941d	3e383d79	bfcb68be	3f29d7cb	3f1d054b	2	1	3f4b486f	3e1eb5f6	3f23e511	3fe6ffa0	3f5a8416	3eb7820a	6	0	3efdee9a	3f26dfb5	3ed069e8	3ea0bd45	3f13ef4a	3f699221
```

Line 6 decodes as follows. Row y=47 px. Walk order: Height, endpoint, flow, RGB, direction, mask.

| State | e | Direction | R | G | B | Height mm | Flow | Mask |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| 0 | 1 | forward | 0.265524 | 0.45135 | 0.208098 | −1.615179 | 0.67716 | 0.64093 |
| 1 | 2 | reverse | 0.7557 | 0.172565 | 0.657333 | 1.84066 | 0.850914 | 0.371997 |
| 2 | 6 | forward | 0.549424 | 0.69494 | 0.428253 | 0.394864 | 0.487257 | 0.890572 |

The binary cube's minimum margins are listed below, in this order: flat words, padded words, viewport tolerance units, PNG words and reimport units of 1/65,535. All eight rows equal round 5's.

| Seed suffix | Flat | Padded | View | PNG | Reimport |
|---|---:|---:|---:|---:|---:|
| 5031 | 5,491 | 5,491 | 86 | 5,242 | 19,500 |
| 5032 | 5,212 | 5,212 | 79 | 4,616 | 18,464 |
| 5033 | 5,587 | 5,587 | 76 | 5,598 | 19,200 |
| 5034 | 4,775 | 4,775 | 83 | 4,231 | 14,868 |
| 5035 | 4,561 | 4,561 | 86 | 6,248 | 17,104 |
| 5036 | 5,140 | 5,140 | 73 | 4,598 | 18,392 |
| 5037 | 5,435 | 5,435 | 80 | 4,538 | 18,152 |
| 5038 | 5,381 | 5,381 | 77 | 4,950 | 17,612 |


### Probe and validator · measured

The probe is round 5's dependency-free Rust probe, copied to `/home/ash/.cache/p15f-1213/probe/`. Changes: `main.rs` adds a `DropRow` fault in `candidate` and a `round6` mode. New `src/round6.rs` runs the placement sweep (`round6 sweep`) and one row's two faults with and without the sweep (`round6 row-fault-<y>`). `round4.rs` adds the Height-by-mask plates, the `height-at-mask` mutant and the `omit-height-mask` and `omit-all-height` ablations. Built offline with `cargo +stable build --release --offline -j 3` on x86_64 Linux, with TMPDIR and target under `/home/ash/.cache/p15f-1213/`. Format and Clippy with warnings denied pass. `checks6.sh` runs the full batch in 670 s, with up to three row-fault processes at a time. SHA-256 values:

- `probe/src/main.rs`: `94b9d0c97165c1cfe97c6b07fcf453672ee0e4d3a7a400ee63ca158ace1ed86b`
- `probe/src/round6.rs`: `e0a67aed856ab594f3e99244e26dfcfffc930099d18ed6b6e6180b6a1ac2954b`
- `probe/src/round4.rs`: `9f23a06c45c28481a9f27e13a5254b1bb2021b72a30182cbac6a34c133d8da59`
- Unchanged from round 5: `pinned.rs` `74bad98b…af87f`, `png.rs` `d97abf8d…9875`, `rounding_control.rs` `f027d32d…ff06`, `rounding.rs` `d81182db…9c66`
- `checks6.sh`: `2214b67e3844739b2154cada33ffbfacca5a890bd7299ee42cbd971648d5e9ae`; `validate6.sh`: `121c6401c8a0b452c1055045c0810d5d59912558767c1990e1f946417c4ecac7`
- All result hashes are in `/home/ash/.cache/p15f-1213/results/sha256.tsv`.

```sh
TMPDIR=/home/ash/.cache/p15f-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/p15f-1213/target cargo +stable build --release --offline -j 3 --manifest-path /home/ash/.cache/p15f-1213/probe/Cargo.toml
bash /home/ash/.cache/p15f-1213/checks6.sh
```

**Validator.** `validate6.sh` runs from plugins-home on a scratch copy of `docs/system/plan/joins` and `gates`. `xtask joins docs` on the copy matches the installed report. With this row and manifest installed, the report is unchanged and `xtask seams` prints `seams 780 verified`. `--gates texturecraft` fails with the two reviews absent, fails with only the RB146 stand-in, and passes with both stand-ins holding only `Verdict TG174: accept 5ba60f92180c29cc`. The stand-ins were deleted. [Validation output](</home/ash/.cache/p15f-1213/results/validate>)

### Limits

- This is a numerical and schedule model. Live guest, cache, history, flatten, texture presentation, writer, reader and receipt checks still need the X69 runner and its observables.
- The model paints one canvas and derives all three sinks from it. A row fault that hits only one sink is decided by the row's per-sink first-delivery comparison, which the model cannot separate. The sweep is specified on each of V, B and E independently.
- The without-sweep column runs the fixed cases and `check_steps` on the eight records. It does not rerun the round 4 line-model matrices with a row fault: those use only the recorded rows, where every row fault is the identity, so they give the reference result (paper).
- Row faults paired with another class, edit, cache read or history command on rows other than the drawn row and 47 and 63 are declared uncredited, not tested.
- I did not rerun the 20,000-attempt rounding escape estimates. The rounding-control log is byte-identical to round 5's.

## Round 5 · 13 December 2026 UTC, 21:08–21:21

**Paper and measured.** TG174 stays `paper+converted` under TC-S1 at hash `84f313be8fb7a933`. Draw admission no longer tests reduced precision. The binary16, 0.01 and 0.005 rounding faults now run as an unconditioned control, and all of them fail on every record. Draw 6 changes to its first attempt. Every other record, count and fault result from round 4 is unchanged. The row now names the three uncredited axis classes RB105 asked for. The manifest requests RB131 (correctness) and RB132 (recomputation). [Row](texturecraft.tsv#L95) · [Manifest](gates-texturecraft.tsv) · [RB105](../RB105-tc-review.md) · [RB106](../RB106-tc-review.md) · [X70](../../README.md#L77) · [X71](../../LEDGER.md#L599)

### Row changes

Only TG174 changes. Its acceptance cell changes in five places and its evidence cell in two.

| Where | Round 4 | Round 5 |
|---|---|---|
| Admission | "Also admit only if rounding each float class alone to binary16, 0.01 and 0.005 produces a change greater than two stored codes in RGB or Height somewhere in the binary cube." | "Admission never tests reduced precision." |
| Controls | (none) | After "Keep the plate and arithmetic faults as independent fixed or unconditioned eight-draw controls": run on every admitted draw and on the fixed marks a guest that rounds RGB, Height, flow or mask alone to binary16, to 0.01 or to 0.005, and a guest that rounds flow to binary16 only while its requested mask word exceeds 0.5. |
| History admission | "Keep every inherited admission check." | "Keep every other inherited admission check." |
| X71 axis list | ends at "… interior block corners are uncredited." | Adds three declared-uncredited classes: an edit before the first delivery after a restore or open; Height paired with mask, one RGB lane or RGB lanes jointly (example: Height 1.0 to 1.45 mm with mask 0.45 to 0.66); `edit.undo` or `edit.redo` with steps of three or more, and any two-step jump whose endpoints change the chart set. |
| Evidence | "RB105/RB106 reviews are owed." | Adds the round-5 sentence and names RB131/RB132. |

The second residual's reason is in the row. The guest net varies Height only at unit mask and fixed RGB (0.75, 0.5, 0.25). It varies mask and each RGB lane only at neutral Height (`/home/ash/.cache/p15e-1213/probe/src/round4.rs:379–405`). The third residual follows from the pin. `engine/src/view_cmds.rs:80–125` at `plugins-texturecraft@9db7c11ba5a5` accepts any step count, and every listed jump starts at e=1.

### Decision-changing observation · measured

- **Which records change.** Only draw 6. Removing a filter can only admit an earlier attempt, and the other seven records were already attempt 1. Seed `…5036` attempt 1 is now admitted. Round 4's selector had rejected exactly this attempt, with the reason "rounding witness absent in height-mm" (`/home/ash/.cache/p15d-1213/results/*.err`). It passes the remaining step 1 and step 2 checks with 0 redraws. It also passes every step 3 check: the full round-4 matrix runs on the new record set.
- **Counts.** All the same as round 4. The run has 25,920 endpoint sequences, of which 9,216 change the touched chart set. It has 11,520 single-class histories, 8,640 two-step histories, 576 ordered-mask histories and 28,224 reference transition checks. It has 135 sink plates with 4,158 dabs, 3,072 binary admissions and 7,712 fixed or walk edits.
- **Unchanged files.** The four draw-1 model PNGs are byte-identical to round 4's. Both replay paths reproduce them.
- **Rounding faults without the filter.** Every one of the 13 rounding guests fails all eight records. The eight-draw pass chance under unconditioned draws is at most 1.7×10⁻¹¹ for every guest (table below), far below 0.05.
- **Faults from earlier reviews.** On every new record, all 29 inherited catalogue faults fail. The RB83 warm-cross and Height-knot mutants fail. So do the Height-at-flow and two-step-Redo mutants that answer RB83 and X71. The four paired ablations pass as before. RB84's arithmetic ties reproduce unchanged (`rounding.log` is byte-identical to round 4's). RB105 found no fault outside the residuals. Its admission finding is the one this round fixes.

### Rounding control · measured

Each guest rounds one class alone before the stamp. RGB rounds all three lanes. Height rounds the requested millimetres. The binary16 rounding is to nearest, ties to even. The 0.01 and 0.005 roundings are `round(v·100)/100` and `round(v·200)/200`, with halves rounded away from zero. "Fixed" means the guest rounds only the fixed control, lower-band and tie-mark inputs (requested mask 1). "Drawn" means it rounds only the drawn walk recipe. A record fails if the fixed cases fail or the full step sequence fails on that record.

The unconditioned estimate uses 20,000 consecutive attempts from one SplitMix64 stream whose initial state is `0x524f554e445f3135`, with no admission at all. An attempt counts as an escape if rounding changes no stored colour, Height or coverage word by more than 1 code at any walk sample in any of the six covering states. The row runs the guest from each of these states on every draw (the fixed schedule from baseline and 11001, 10101, 10010, 01111 and 01110). The bound is the one-sided 95% Clopper–Pearson upper bound, and the eight-draw bound is its eighth power.

| Guest | Fails, both | Fails, drawn only | Fails, fixed only | Escapes / 20,000 | Per-draw bound | Eight-draw bound |
|---|---:|---:|---:|---:|---:|---:|
| RGB binary16 | 8/8 | 8/8 | 0/8 | 0 | 1.50×10<sup>−4</sup> | 2.53×10<sup>−31</sup> |
| RGB 0.01 | 8/8 | 8/8 | 8/8 | 0 | 1.50×10<sup>−4</sup> | 2.53×10<sup>−31</sup> |
| RGB 0.005 | 8/8 | 8/8 | 8/8 | 0 | 1.50×10<sup>−4</sup> | 2.53×10<sup>−31</sup> |
| Height binary16 | 8/8 | 8/8 | 8/8 | 855 | 4.52×10<sup>−2</sup> | 1.74×10<sup>−11</sup> |
| Height 0.01 | 8/8 | 8/8 | 8/8 | 1 | 2.37×10<sup>−4</sup> | 1.00×10<sup>−29</sup> |
| Height 0.005 | 8/8 | 8/8 | 8/8 | 26 | 1.80×10<sup>−3</sup> | 1.12×10<sup>−22</sup> |
| Flow binary16 | 8/8 | 8/8 | 8/8 | 165 | 9.38×10<sup>−3</sup> | 6.00×10<sup>−17</sup> |
| Flow 0.01 | 8/8 | 8/8 | 8/8 | 0 | 1.50×10<sup>−4</sup> | 2.53×10<sup>−31</sup> |
| Flow 0.005 | 8/8 | 8/8 | 8/8 | 1 | 2.37×10<sup>−4</sup> | 1.00×10<sup>−29</sup> |
| Mask binary16 | 8/8 | 8/8 | 0/8 | 427 | 2.31×10<sup>−2</sup> | 8.13×10<sup>−14</sup> |
| Mask 0.01 | 8/8 | 8/8 | 0/8 | 1 | 2.37×10<sup>−4</sup> | 1.00×10<sup>−29</sup> |
| Mask 0.005 | 8/8 | 8/8 | 0/8 | 2 | 3.15×10<sup>−4</sup> | 9.63×10<sup>−29</sup> |
| Flow binary16 when mask > 0.5 | 8/8 | 8/8 | 8/8 | 165 | 9.38×10<sup>−3</sup> | 6.00×10<sup>−17</sup> |

- **Ablation.** Remove the drawn walk from the control and keep only the fixed inputs. Four guests then pass all eight records: RGB binary16 and mask at all three grids. RGB at 0.01 and 0.005 still fails through the fixed inputs alone. So do Height and flow at every grid. RB105 showed that the ±1.998535 mm pack marks move under binary16 and 0.01, and the coverage tie `0x3e7ffb00` under binary16. This run did not separate which fixed input decides each case. So the unconditioned drawn control is the only check that kills RGB binary16 and every mask rounding. [Control log](</home/ash/.cache/p15e-1213/results/rounding-control.log>)
- **Not credited to the guest net.** The isolated value net uses quarter-millimetre Height and eighth or sixteenth steps for the other classes. All of these are exact in binary16, so the net cannot see binary16 rounding. The control does not count on the net.

### Hard counterexample: flow rounded only when mask exceeds 0.5 · measured

**It fails, and it is not a residual.** The guest rounds flow to binary16 only while the requested mask word is above 0.5.

- **Fixed inputs.** The fixed marks use mask 1, so the gate is open. They include the coverage tie `0x3e7ffb00`, which must store 16,383 but stores 16,384 after binary16 rounding (RB105 §4). All eight records fail through the fixed inputs alone.
- **Drawn inputs.** State 0 draws mask in [0.60, 0.70], so the gate is open in every draw. The covering states 00000 and 10010 put both drawn flow levels beside that mask. All eight records fail through the drawn inputs alone.
- **Unconditioned.** It escapes 165 of 20,000 attempts, the same count as ungated flow rounding. That gives a per-draw bound of 9.4×10⁻³ and an eight-draw bound of 6.0×10⁻¹⁷.
- **What escapes.** A gate on a mask band that contains no drawn or fixed mask level (for example 0.45 to 0.58) would escape, because flow rounding is then never active. That is a flow × mask value pairing. The row already declares it in "unlisted flow and mask pairings are uncredited".

### Exact draw generator and replay

Each independent draw has its own 64-bit state. For recorded draw number d=1 through 8, set `seed(d) = 0x54433137342d5031 + (d - 1)`. Those eight seeds are feasibility and replay inputs. A live runner chooses its independent seeds after candidate freeze. The generator uses SplitMix64 with unsigned 64-bit wrapping and logical right shifts.

```text
next():
    state = state + 0x9e3779b97f4a7c15
    z = state
    z = (z XOR (z >> 30)) * 0xbf58476d1ce4e5b9
    z = (z XOR (z >> 27)) * 0x94d049bb133111eb
    return z XOR (z >> 31)

index(n):
    threshold = unsigned_64(-n) mod n
    repeat x = next() until x >= threshold
    return x mod n

level(lo, hi):
    v = lo + index(hi - lo + 1)
    return binary32(binary64(v) / 1000000)
```

For one attempt, first draw y=40+`index(16)`. Then draw the initial direction, which is reverse if `index(2)=1`. Consume the three recipes in order. Within each one, take an endpoint draw if one is listed, then take R, G, B, H, F and mask in that order. Bounds below are inclusive integer millionths. Recipe 1 reverses the initial direction and recipe 2 uses it. A constant consumes no RNG word.

| Recipe | Endpoint px | R | G | B | Height mm | Flow | Mask |
|---|---|---|---|---|---|---|---|
| 0 | 1 | 250000…330000 | 420000…490000 | 140000…210000 | −1850000…−1450000 | 660000…780000 | 600000…700000 |
| 1 | 2 + `index(2)` | 710000…830000 | 150000…240000 | 580000…680000 | 1610000…1910000 | 850000…940000 | 320000…440000 |
| 2 | 5 + `index(2)` | 470000…560000 | 650000…790000 | 360000…450000 | 300000…500000 | 470000…590000 | 820000…950000 |

Start the order at `[0,1,2,3,4,5]` for endpoint, direction, RGB, Height, flow and mask. Fisher–Yates runs indices j=5 down through 1, swapping j with `index(j+1)`. If direction is last, shuffle a fresh identity order using the next RNG words. All other admission is deterministic and consumes no RNG words. Admission compares only the reference, in this order.

1. Check the 384 directed binary-cube moves in ascending bitset order, then class order. Check the inherited isolated edits from each covering state in their printed order. For each, take both orientations, start lengths 4 then 1, offsets −3, −2, −1, +1, +2 and +3, and each immediate return. Then test −2→−1 and its return. Check the native single-step history battery and the component changes, then the seed walk and its reverse-order return. In each move, require a reference change above twice tolerance in each compared domain. For geometry, require this in each world column entering or leaving support. The tolerances are 1 flat or padded code, 1 viewport RGB code or 0.0005 signed Height, 3 PNG codes and 12/65,535 reimport units. Use the row's per-domain maximum within a column, and never pool across sinks for credit.
2. Check the fixed ±1.5 mm marks after storage, the near-band controls in the reciprocal gutters, then the per-gutter and per-block-row padding discriminators. No reduced-precision or other fault test takes part.
3. Check the new endpoint pairs from each covering state, both directions and all crossed columns. Check the new single-class sequences, the A↔C jumps with A→B and B→C, and the ordered-mask direction specimens. The isolated guest nets and native standalone cases have their own comparisons.

Stop at the first reference failure, and continue with the next attempt from the same PRNG state. The scratch generator selected with steps 1 and 2, then ran step 3 on all eight selected records. All passed, so the full rule admits these records. No attempt was rejected.

**Exact records.** Each tab-separated row has 33 fields. Read the seed as hex and the attempt and y as decimal. Then read six decimal class IDs in walk order. Each of the three recipes has eight fields: signed decimal e, direction (0 forward, 1 reverse), then binary32 bits in hex for R, G, B, Height in mm, flow and mask. Decode the float bits directly. For hit number i starting at 0, use q=i−12 through e, and k=q forward or k=−1−q in reverse. The world position, timestamps, fixed controls, covering states, net locations and history sequences are defined in the row. Copy the eight lines below with one LF after each. The record SHA-256 is `fdab3d222d1bf8f8d846658c51ff995b28f33d698d2f020ae298cdd89ff8a1a2`. Only line 6 differs from round 4.

```text
54433137342d5031	1	47	4	3	2	1	0	5	1	1	3e85475a	3eea57eb	3e2107b8	bfd01893	3f2950db	3f32ec29	2	0	3f41ac15	3e28a761	3f2accf7	3fd61180	3f5bb225	3ed82667	5	1	3f02c81d	3f280d3d	3ee2a3ad	3e9d651b	3f03d0e1	3f52e0e3
54433137342d5032	1	45	0	5	3	4	1	2	1	0	3e9f74ef	3ef77caa	3e277ccc	bfeb99f6	3f416a48	3f1d4d1f	2	1	3f4148ed	3e700608	3f170fe0	3fdb3587	3f6b8983	3ea6ff5c	6	0	3f06b485	3f3fe77d	3ec8eb25	3eb98245	3efdfdce	3f54ad79
54433137342d5033	1	42	2	1	4	3	5	0	1	1	3ea6310e	3edff067	3e4ca298	bfc062a2	3f2eea21	3f2a5322	2	0	3f38521e	3e3eac86	3f28dfad	3fd2cf9e	3f691cc1	3ec29414	5	1	3f04e571	3f497a9a	3ed195ee	3ee3af53	3f106f37	3f63e282
54433137342d5034	1	40	1	0	3	5	4	2	1	1	3e874752	3ef19e95	3e15f6ba	bfbc177f	3f380a6c	3f23b1d1	2	0	3f3d1dac	3e462d41	3f16031d	3ff123dd	3f6509f2	3ed96e16	6	1	3ef301c9	3f36338b	3eda4d0a	3ec97bb7	3f0c063a	3f71f9f0
54433137342d5035	1	47	0	4	1	5	3	2	1	1	3e84b429	3ee2f5dc	3e24ec20	bfd4d2f6	3f291559	3f1cf6be	2	0	3f3e1709	3e1d944b	3f2caada	3fdcbbf5	3f6c54ef	3ec03c8e	6	1	3ef79f02	3f418f60	3ec8e8a7	3ef9da59	3f0092bc	3f72c1d3
54433137342d5036	1	47	3	0	4	2	1	5	1	0	3e87f2c3	3ee71759	3e5517a4	bfcebe2f	3f2d5a5c	3f2413fd	2	1	3f41758e	3e30b4e1	3f2846fa	3feb9abf	3f59d580	3ebe7664	6	0	3f0ca70d	3f31e796	3edb43fa	3eca2b9d	3ef979c0	3f63fc87
54433137342d5037	1	50	2	1	3	5	4	0	1	1	3e9c4dcb	3eef0e0b	3e2cfaad	bfc79b13	3f370026	3f317072	2	0	3f465f42	3e33397e	3f1d63dc	3fd89995	3f6477ff	3eb2dc4d	6	1	3f020b0b	3f2fe3d2	3ecbbcb2	3ecc5176	3f08b567	3f526cc2
54433137342d5038	1	40	1	5	3	0	4	2	1	0	3e842763	3ef8941d	3e383d79	bfcb68be	3f29d7cb	3f1d054b	2	1	3f4b486f	3e1eb5f6	3f23e511	3fe6ffa0	3f5a8416	3eb7820a	6	0	3efdee9a	3f26dfb5	3ed069e8	3ea0bd45	3f13ef4a	3f699221
```

Line 6 decodes as follows. Row y=47 px. Walk order: Height, endpoint, flow, RGB, direction, mask.

| State | e | Direction | R | G | B | Height mm | Flow | Mask |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| 0 | 1 | forward | 0.265524 | 0.45135 | 0.208098 | −1.615179 | 0.67716 | 0.64093 |
| 1 | 2 | reverse | 0.7557 | 0.172565 | 0.657333 | 1.84066 | 0.850914 | 0.371997 |
| 2 | 6 | forward | 0.549424 | 0.69494 | 0.428253 | 0.394864 | 0.487257 | 0.890572 |

The binary cube's minimum margins are listed below, in this order: flat words, padded words, viewport tolerance units, PNG words and reimport units of 1/65,535. Rows other than 5036 equal round 4's.

| Seed suffix | Flat | Padded | View | PNG | Reimport |
|---|---:|---:|---:|---:|---:|
| 5031 | 5,491 | 5,491 | 86 | 5,242 | 19,500 |
| 5032 | 5,212 | 5,212 | 79 | 4,616 | 18,464 |
| 5033 | 5,587 | 5,587 | 76 | 5,598 | 19,200 |
| 5034 | 4,775 | 4,775 | 83 | 4,231 | 14,868 |
| 5035 | 4,561 | 4,561 | 86 | 6,248 | 17,104 |
| 5036 | 5,140 | 5,140 | 73 | 4,598 | 18,392 |
| 5037 | 5,435 | 5,435 | 80 | 4,538 | 18,152 |
| 5038 | 5,381 | 5,381 | 77 | 4,950 | 17,612 |

### Probe and validator · measured

The probe is round 4's dependency-free Rust probe, copied to `/home/ash/.cache/p15e-1213/probe/`. It has two changes. The rounding block is gone from `admit`. A new `src/rounding_control.rs` adds a `Fault::Round` guest that `candidate` applies to fixed inputs, drawn inputs or both. It is built offline with `cargo +stable build --release --offline -j 3` on x86_64 Linux, with TMPDIR and target under `/home/ash/.cache/p15e-1213/`. Format and Clippy with warnings denied pass. `checks.sh` runs the full batch in 221 s. SHA-256 values:

- `probe/src/main.rs`: `41a2bd4b6f56a33c373b46032f49786531c33b05c7d39399dff60907986d1027`
- `probe/src/pinned.rs`: `74bad98b4b88f69670783894b7717cb423a9fe1eb1c2f4838d3414583e2af87f`
- `probe/src/png.rs`: `d97abf8da817fccb1f037d94c018f26daf07157614e8abc0fcfdab5d032f9875`
- `probe/src/round4.rs`: `14897df6ecf1f5bf5a3d495c301a91f9227be5ee1bec22c87a7342b342f99287`
- `probe/src/rounding_control.rs`: `f027d32ddcf465a1e0eecae325bab68134b78fbe88a191c1f8b6de5b8ad4ff06`
- `probe/src/rounding.rs`: `d81182db998c971309ecfb0be76bd98fd80f168650989b916fa68c0554bb9c66`
- `checks.sh`: `ca04a4de19c929d0c54c4af04d97d127b8723b00313c32ee56299fb5e9cd0676`; `validate.sh`: `51e147769765d1d2395af636f48d759e89993b7904e89e683641135993f43751`
- `results/rounding-control.log`: `60ab0de3a16b1b64d5122f947e169e9925db7f1616eeb84d3a5c3f2df2b98f7e`
- The four draw-1 PNG hashes equal round 4's; all hashes are in `/home/ash/.cache/p15e-1213/results/sha256.tsv`.

- **Batch.** The new reference selected all eight records with 0 redraws, and replay reproduces them. The round-4 matrix passes on the new records with the counts above. Its four mutants fail and its four ablations pass. The catalogue gives 29 × 8 = 232 failures. The rounding control passes. [Reference](</home/ash/.cache/p15e-1213/results/reference.log>) · [Matrix](</home/ash/.cache/p15e-1213/results/matrices-reference.log>) · [Negatives](</home/ash/.cache/p15e-1213/results/negative.tsv>) · [Catalogue](</home/ash/.cache/p15e-1213/results/catalogue.log>)
- **Validator.** The validator runs on a scratch copy of `docs/system/plan/joins` and `gates`, with the study row and the manifest installed. `xtask joins docs --hash texturecraft TG174` prints `84f313be8fb7a933`. The scratch `xtask joins docs` report is byte-identical to the installed report, with a 0-line diff. `xtask seams` reports 780 verified. `--gates texturecraft` fails with no reviews and fails with only an RB131 stand-in. It passes with two stand-ins accepting the exact hash. Both stand-ins were deleted. The script is `/home/ash/.cache/p15e-1213/validate.sh`. [Validator logs](</home/ash/.cache/p15e-1213/results/validate/>)

### Limits

- **Paper models only.** No live TextureCraft guest, native paint, cache, history, viewport textures, flatten, PNG writer or MaterialX reader ran. Those wait for X69.
- **Escape model.** The unconditioned estimate compares stored words on the walk support of the six covering states only. It leaves out the other states, the gutters, the PNG transfer and the history steps, so it can only overstate escapes. The full check ran only on the eight admitted records.
- **Not re-examined.** X66's held-strength grid clause and round 4's other figures were not re-derived. They are reused from RB105 and RB106, which reproduced them.

## Round 4 · 13 December 2026 UTC, 20:42

**Paper and measured.** TG174 stays `paper+converted` under TC-S1 at hash `68afe32bc9dc5a7c`. Every ordinary warm endpoint pair now runs from the six covering states in both directions on each sink. Isolated guest plates enumerate signed Height and its interaction with flow. The same reference-only admission retains the eight round-3 records. The manifest requests RB105 and RB106. [Row](texturecraft.tsv#L95) · [Manifest](gates-texturecraft.tsv) · [RB83](../RB83-tc-review.md) · [RB84](../RB84-tc-review.md)

### RB83 · Warm seam edits and guest values

- **Endpoint.** Sweep all 90 ordered distinct pairs from the ten integer endpoints −2 through 7 px. With two directions and six covering states there are 1,080 sequences per sink per draw, 2,160 on two sinks and 3,240 on V, B and E together. The registered chart set changes on 32 of 90 ordered pairs per direction: 2 negative endpoints × 8 nonnegative endpoints × 2 orders. The only one-dab seam entry is −1→0, and 0→−1 is its removal. The full schedule uses independent committed starts and verified warm reads on each sink. One targeted edit is followed by the first complete delivery, including unchanged cells. There are 25,920 modeled sequences across eight draws, of which 9,216 change the touched chart set. The full modeled product fits the time cap. No reduced set was needed. [RB83 §1](../RB83-tc-review.md#1--a-single-new-dab-on-the-other-chart)
- **Warm fault.** On the literal case-1 recipe at y=47 px, the append gives forward red 49,151 at source x=208 and mate x=48. In reverse it gives red 24,576 at x=47 and mate x=207. A skipped dependent stays zero. In the first held draw the mutant leaves x=48 at zero versus red 11,283. The pin's `engine/src/session.rs:1644–1658` composes dirty tiles and applies display padding. `engine/src/display_padding.rs:32–61` calls `compose/src/eval.rs:5185–5236`, which expands to reciprocal destinations before upload. [Endpoint probe](</home/ash/.cache/p15d-1213/probe/src/round4.rs>) · [Failure](</home/ash/.cache/p15d-1213/results/warm-cross.log>)
- **Value.** Each of nine requested flow settings gets five plates: signed Height, three separate RGB lanes and mask. Across both charts each station has one independently issued dab at pitch 3 px in y. Its mate is reached by the ordinary 8 px gutter. One sink runs 45 plates and 1,386 dabs. The gaps are 0.25 mm for Height, 1/16 linear units for a single RGB lane, and 1/8 for requested flow and mask. The Height × flow grid contains all 153 pairs including zero flow. An open band no wider than its gap can hide between samples. An above-tolerance open rectangular fault wider than both gaps has a grid point. Height at zero coverage can be invisible in output. Multi-hit value interactions and unissued grid combinations have no credit. [X70r §2.2](../X70r-convergence.md#L91) · [RB83 §2](../RB83-tc-review.md#2--a-broken-height-transfer-between-fixed-levels)
- **Transfer faults.** Repeating the +1 mm knot at +1.25 mm writes Height 49,151 in place of 53,247 at full flow. The first modeled failure is already visible at flow 1/8, with 34,816 versus 35,328. The new joint fault maps +0.75 mm to +1 mm only at flow 3/8. It writes 38,912 versus 37,376 on the first chart. Testing every Height at full flow and every flow at neutral Height leaves that fault alive. [Height knot](</home/ash/.cache/p15d-1213/results/height-knot.log>) · [Joint fault](</home/ash/.cache/p15d-1213/results/height-at-flow.log>) · [Ablation](</home/ash/.cache/p15d-1213/results/omit-height-flow-pairs.log>)

**Source and proof boundary.** All app line references are relative to `plugins-texturecraft@9db7c11ba5a5/crates/`. The guest supplies material values through `material.node`, `g.kernel` and `g.output_to`. The runner supplies centre hits to `paint.brush` through `pick3d@1`. Permission **none**. Paint adoption follows `engine/src/painting.rs:701–777,967–1098` and `paint/src/commit.rs:94–131`. A guest sending no dabs leaves the active paint empty on the two charts. Check the actual operands and route with `obs.handoff@1` and `obs.route_trace@1`. Check the first full padded delivery with `obs.first_delivery@1` and `obs.delivered_plane@1`, the sampled viewport with `obs.presented_frame@1` and the export and reader with `obs.file_fields@1`. [Brush](../../../sdk.md#L1568) · [Kernel output](../../../compute.md#L1839) · [X69](../RN2-runner-contract.md)

### X71 · Interacting axes and native history

Use `E` for the endpoint pair or a held length, `D` for initial direction, `C` for chart, `K` for edit class, `H` for requested Height, `F` for requested flow, `S` for sink and `T` for history operation. Each group names every pair once. Interactions count only on the listed domains. [X71](../../LEDGER.md#L551) · [CV25](../CV25-gates-confirm.md#L26) · [RB87](../RB87-lc-review.md)

| Pairs | What the checker couples and where it enumerates |
|---|---|
| E–D, E–C, E–S | The endpoint clips oriented q and changes chart support. All ordered endpoint pairs take both directions and all sinks. Every delivery includes both charts and both gutters, including turns that must preserve the other chart. |
| E–K, E–H, E–F, E–T | Length determines the support on which an edit, a weighted dab or a restore is visible. The endpoint battery takes each ordered pair and sampled H/F pair. Other ordinary binary class edits take all held lengths. Single-step histories use all lengths for the other five classes and the original binary endpoint pair for endpoint history. Jumps begin at e=1. Net values beside other lengths or history operations are uncredited. |
| D–C, D–K, D–H, D–F, D–S, D–T | Direction selects q and the starting chart. This changes which texels receive active values and which gutter a restore updates. Both initial directions take the ordinary endpoint product, every binary class schedule, and every listed history operation with each sink. The six states supply both selected levels of H and F. |
| C–K, C–H, C–F, C–S, C–T | A native adopt, source hit, copy, restore or sink can lose one chart. Check source cells and both destination gutters on every named delivery. The net submits every H/F pair separately on both charts. A chart outside a stroke's support has only an unchanged-output check for that stroke. |
| K–H, K–F, K–S, K–T | The chosen class can change one operand and retain the other. Each of the six states supplies an independent start. Binary toggling permutes the selected H or F levels, and the state projection covers all four pairs. Each class runs per sink in one-step history and in both positions of a two-step history. |
| H–F, H–S, H–T | Premultiplication uses both H and F. Run the full fixed H × F grid per sink. Held binary values also pair with the named histories, through the six states. History under other H/F values is uncredited. |
| F–S, F–T | Flow changes stored coverage and the paint that each sink or history operation consumes. Its full grid runs per sink and its binary levels run in the named histories. |
| S–T | A successful native state change can leave one delivery stale. Each required command runs independently on V, B and E and gets its own first-delivery comparison. |

**Factorization and residual.** On an isolated value plate, the paint oracle uses the one supplied hit, its local operands and its chart address. It has no length, direction, edit or history argument. There is no multi-hit or warm-route value-net claim. After selection of the native source plane, the pinned pack and transfer act pointwise. That factorization supplies no evidence about selection, history, cache custody or a guest using other operands. For the six covering states `00000,11001,10101,10010,01111,01110`, projecting any two of five binary columns gives all four pairs. Pairing these rows with each enumerated geometry and sink preserves that projection. A binary pair covers the two actual sampled levels only. Every unissued pair is uncredited. [Row](texturecraft.tsv#L95)

**Native history.** At the pin, `engine/src/view_cmds.rs:80–125` dispatches `edit.undo` and `edit.redo` with `steps` through a synchronous repeat loop. `engine/tests/session.rs:174–195` exercises its multi-step commands. For each of 30 ordered pairs of distinct cached classes, two ordinary commits make A→B→C. One `edit.undo` with `steps: 2` restores A. One `edit.redo` with `steps: 2` restores C. The row compares first complete delivery after each command and requires two stack moves. The two edit orders put every class in both positions. Keep the original single-step commands, comparisons and third-value branch. The modeled stale two-step Redo returns the A texture while installing C. The first V sample differs by 11,283 red codes. Suppressing only history jumps lets it pass. Depths greater than two, other starts and mixed flatten or reopen history have no closure claim. [Jump fault](</home/ash/.cache/p15d-1213/results/jump-redo.log>) · [Ablation](</home/ash/.cache/p15d-1213/results/omit-jumps.log>)

### RB84 · Preserved values and replay corrections

**Measured.** All tie controls reproduce: paint flow 16,383, neutral Height 32,768, Height words 24 and 65,511 packing to `0xbbfe` and `0x3bfe`, negative word 32,767 packing to `0x8100`, and linear PNG tie 1,015. Nonlinear word 887 writes 7,908 under the three round-3 arithmetic variants and across all 17 binary32 power perturbations. The first forward or reverse events remain part of the recorded walk. On draw 1, k=11 gives coverage 30,294 and red 7,886. On draw 2, the actual flow bits are `0x3f416a48`. At k=−12 these give coverage 49,514 and red 15,421. RB84's printed 40,269 and 12,541 also reproduce with its entered flow `0x3f1d4d1f`, which is the recorded mask word. This separate arithmetic control preserves those values. The replay uses the actual record. [Rounding](</home/ash/.cache/p15d-1213/results/rounding.log>) · [Replays](</home/ash/.cache/p15d-1213/results/matrices-reference.log>)

**Measured and paper.** The fixed e=2 history discriminator and all original direction histories stay in the row. For e=3 and e=7, RB84's computation swapped the two gutter words. In the original fixture the mask depends on world k. Both cited sources are covered in both directions at those endpoints, so the cited pair does not swap. At e=7 both original gutters are identical across directions. The extra fixed fixture uses oriented q for mask parity, which reproduces the published pairs under pinned binary32 arithmetic. For draw 1 the pair at x=51 and 204 is (7,886, 11,283) forward and (11,283, 7,886) reverse. For draw 2 it is (9,475, 15,421) and (15,421, 9,475). The ordered-mask variant checks the same two endpoints on all three sinks, independently from both initial directions and the six states. Stale V gutters on either Undo or Redo fail at both endpoints on all eight records. The numerical tie suite, original world-mask profile, fixed controls and native reopen and flatten cases remain. [Direction variants](</home/ash/.cache/p15d-1213/results/matrices-reference.log>)

### Exact draw generator and replay

Each independent draw has its own 64-bit state. For recorded draw number d=1 through 8, set `seed(d) = 0x54433137342d5031 + (d - 1)`. Those eight seeds are feasibility and replay inputs. A live runner chooses its independent seeds after candidate freeze. The generator uses SplitMix64 with unsigned 64-bit wrapping and logical right shifts.

```text
next():
    state = state + 0x9e3779b97f4a7c15
    z = state
    z = (z XOR (z >> 30)) * 0xbf58476d1ce4e5b9
    z = (z XOR (z >> 27)) * 0x94d049bb133111eb
    return z XOR (z >> 31)

index(n):
    threshold = unsigned_64(-n) mod n
    repeat x = next() until x >= threshold
    return x mod n

level(lo, hi):
    v = lo + index(hi - lo + 1)
    return binary32(binary64(v) / 1000000)
```

For one attempt, draw y=40+`index(16)` then the initial direction, reverse if `index(2)=1`. Consume the three recipes in order. Within each one, take an endpoint draw if listed, then take R, G, B, H, F and mask in that order. Bounds below are inclusive integer millionths. Recipe 1 reverses initial direction and recipe 2 uses it. A constant consumes no RNG word.

| Recipe | Endpoint px | R | G | B | Height mm | Flow | Mask |
|---|---|---|---|---|---|---|---|
| 0 | 1 | 250000…330000 | 420000…490000 | 140000…210000 | −1850000…−1450000 | 660000…780000 | 600000…700000 |
| 1 | 2 + `index(2)` | 710000…830000 | 150000…240000 | 580000…680000 | 1610000…1910000 | 850000…940000 | 320000…440000 |
| 2 | 5 + `index(2)` | 470000…560000 | 650000…790000 | 360000…450000 | 300000…500000 | 470000…590000 | 820000…950000 |

Start the order at `[0,1,2,3,4,5]` for endpoint, direction, RGB, Height, flow and mask. Fisher–Yates runs indices j=5 down through 1, swapping j with `index(j+1)`. If direction is last, shuffle a fresh identity order using the next RNG words. All other admission is deterministic and consumes no RNG words.

1. Check the 384 directed binary-cube moves in ascending bitset then class order. Check the inherited isolated edits from each covering state in its printed order. For each one take its two orientations, start lengths 4 then 1, offsets −3, −2, −1, +1, +2, +3 and each immediate return. Then test −2→−1 and its return. Check the native single-step history battery and component changes, then the seed walk and its reverse-order return. In each move require a reference change above twice tolerance per compared domain. For geometry require this per world column entering or leaving support. Output tolerances use 1 flat or padded code, 1 viewport RGB code or 0.0005 signed Height, 3 PNG codes and 12/65,535 reimport units. Use the row's per-domain maximum within a column, and never pool across sinks for credit.
2. For RGB, Height, flow and mask in that order, require an above-two-stored-code witness somewhere in the cube for rounding that class alone to binary16, then to 0.01, then to 0.005. Check the fixed ±1.5 mm marks after storage, the near-band controls in the reciprocal gutters, then the per-gutter and per-block-row padding discriminators. The catalogue supplies no filter.
3. Check the new endpoint pairs from each covering state, both directions and all crossed columns. Check the new single-class sequences, the A↔C jumps along with A→B and B→C, and the ordered-mask direction specimens. The isolated guest nets and native standalone cases have their own comparisons. Stop at the first reference failure and continue with the next attempt using the same PRNG state. The scratch generator selected using steps 1 and 2, then verified step 3 for every selected record. All eight passed step 3, so the full rule admits the same records. The first candidate at seed ending `5036` failed step 2 on the Height reduced-precision witness.

**Exact records.** Each tab-separated row has 33 fields. Read seed as hex, attempt and y as decimal, then six decimal class IDs in walk order. Each of three recipes has eight fields: signed decimal e, direction (0 forward, 1 reverse), then binary32 bits in hex for R, G, B, Height in mm, flow and mask. Decode the float bits directly. For hit number i starting at 0 use q=i−12 through e, k=q for forward or k=−1−q for reverse, and the world position and timestamps defined in the row. The fixed controls, all covering states, net locations and history sequences are likewise defined in the row. Copy the eight lines below with one LF after each. The record SHA-256 is `1d50e52b300316c0701400470b792a74623979dc000e39483d383511780c3a07`. Native route receipts require the future runner to freeze and hash its complete generated inputs. [Row](texturecraft.tsv#L95)

```text
54433137342d5031	1	47	4	3	2	1	0	5	1	1	3e85475a	3eea57eb	3e2107b8	bfd01893	3f2950db	3f32ec29	2	0	3f41ac15	3e28a761	3f2accf7	3fd61180	3f5bb225	3ed82667	5	1	3f02c81d	3f280d3d	3ee2a3ad	3e9d651b	3f03d0e1	3f52e0e3
54433137342d5032	1	45	0	5	3	4	1	2	1	0	3e9f74ef	3ef77caa	3e277ccc	bfeb99f6	3f416a48	3f1d4d1f	2	1	3f4148ed	3e700608	3f170fe0	3fdb3587	3f6b8983	3ea6ff5c	6	0	3f06b485	3f3fe77d	3ec8eb25	3eb98245	3efdfdce	3f54ad79
54433137342d5033	1	42	2	1	4	3	5	0	1	1	3ea6310e	3edff067	3e4ca298	bfc062a2	3f2eea21	3f2a5322	2	0	3f38521e	3e3eac86	3f28dfad	3fd2cf9e	3f691cc1	3ec29414	5	1	3f04e571	3f497a9a	3ed195ee	3ee3af53	3f106f37	3f63e282
54433137342d5034	1	40	1	0	3	5	4	2	1	1	3e874752	3ef19e95	3e15f6ba	bfbc177f	3f380a6c	3f23b1d1	2	0	3f3d1dac	3e462d41	3f16031d	3ff123dd	3f6509f2	3ed96e16	6	1	3ef301c9	3f36338b	3eda4d0a	3ec97bb7	3f0c063a	3f71f9f0
54433137342d5035	1	47	0	4	1	5	3	2	1	1	3e84b429	3ee2f5dc	3e24ec20	bfd4d2f6	3f291559	3f1cf6be	2	0	3f3e1709	3e1d944b	3f2caada	3fdcbbf5	3f6c54ef	3ec03c8e	6	1	3ef79f02	3f418f60	3ec8e8a7	3ef9da59	3f0092bc	3f72c1d3
54433137342d5036	2	44	5	3	1	4	2	0	1	1	3e953198	3ef3979a	3e4989df	bfc54b62	3f43543b	3f27381d	2	0	3f40fe04	3e51f46f	3f29dd3c	3fe96be3	3f703298	3ec00820	6	1	3f000f99	3f320e0f	3ee29739	3ee7ecbb	3f0c6c98	3f60c309
54433137342d5037	1	50	2	1	3	5	4	0	1	1	3e9c4dcb	3eef0e0b	3e2cfaad	bfc79b13	3f370026	3f317072	2	0	3f465f42	3e33397e	3f1d63dc	3fd89995	3f6477ff	3eb2dc4d	6	1	3f020b0b	3f2fe3d2	3ecbbcb2	3ecc5176	3f08b567	3f526cc2
54433137342d5038	1	40	1	5	3	0	4	2	1	0	3e842763	3ef8941d	3e383d79	bfcb68be	3f29d7cb	3f1d054b	2	1	3f4b486f	3e1eb5f6	3f23e511	3fe6ffa0	3f5a8416	3eb7820a	6	0	3efdee9a	3f26dfb5	3ed069e8	3ea0bd45	3f13ef4a	3f699221
```

The binary cube's minimum margins in order flat words, padded words, viewport tolerance units, PNG words and reimport units of 1/65,535 were as follows.

| Seed suffix | Flat | Padded | View | PNG | Reimport |
|---|---:|---:|---:|---:|---:|
| 5031 | 5,491 | 5,491 | 86 | 5,242 | 19,500 |
| 5032 | 5,212 | 5,212 | 79 | 4,616 | 18,464 |
| 5033 | 5,587 | 5,587 | 76 | 5,598 | 19,200 |
| 5034 | 4,775 | 4,775 | 83 | 4,231 | 14,868 |
| 5035 | 4,561 | 4,561 | 86 | 6,248 | 17,104 |
| 5036 | 5,465 | 5,465 | 81 | 4,426 | 17,704 |
| 5037 | 5,435 | 5,435 | 80 | 4,538 | 18,152 |
| 5038 | 5,381 | 5,381 | 77 | 4,950 | 17,612 |

### Probe and validator

**Measured.** The dependency-free Rust probe was built offline on x86_64 Linux with release mode and `-j 3`. Format and Clippy with warnings denied passed. The inherited probe copy is under `/home/ash/.cache/p15d-1213/round3/`. The new model checks the active row and its reciprocal padding for the expanded schedule. It compares regular full planes in the inherited cases. Its per-sink branches compute view and export from their modeled paint planes. It uses isolated sample placement for the net and separate simulated history stacks for the jumps. Native sink or cache timing does not follow from those models. SHA-256 for `src/round4.rs` is `14897df6ecf1f5bf5a3d495c301a91f9227be5ee1bec22c87a7342b342f99287` and for `src/main.rs` is `4820ca4136fcdf4018bb806ea5524df59a1ff26033fb90d12b96a3ea139e2a8f`. [Probe](</home/ash/.cache/p15d-1213/probe/src/round4.rs>) · [Source hashes and output hashes](</home/ash/.cache/p15d-1213/results/sha256.tsv>)

- Reference and replay each pass eight draws, 3,072 inherited binary admissions and 7,712 inherited fixed or walk edits. The four model PNGs match both replays and the round-3 bytes. The new reference checks pass 25,920 endpoint sequences, 11,520 single-class histories, 8,640 two-step histories, 576 ordered-mask histories, 28,224 reference transition checks and 135 sink plates containing 4,158 dabs. The new matrix takes about 2 s, and the batch including inherited replay, negative controls, arithmetic and catalogue takes 58 s. [Reference and counts](</home/ash/.cache/p15d-1213/results/matrices-reference.log>) · [Replay](</home/ash/.cache/p15d-1213/results/replay.log>)
- All 29 inherited faults fail separate catalogue runs on each record, for 232 checks. Both RB83 mutants, the new Height-at-flow mutant and the two-step Redo mutant fail with their added checks. The paired ablations pass all eight records. For the Height × flow ablation the Height grid remains at unit flow and the flow grid remains at neutral Height. [Catalogue](</home/ash/.cache/p15d-1213/results/catalogue.log>) · [Four failures and four ablations](</home/ash/.cache/p15d-1213/results/negative.tsv>)
- The full study has 101 lines with 12 fields and changes only TG174. Scratch `xtask joins docs` changes only TC-08 (25→26), TC-19 (12→13) and TC-23 (26→27) against the installed report. Scratch `xtask seams` verifies 780. The TextureCraft gate rejects absent reviews and one stand-in, then passes with two stand-ins accepting the exact hash above. Both stand-ins were deleted. [Report diff](</home/ash/.cache/p15d-1213/results/joins.diff>) · [Seams](</home/ash/.cache/p15d-1213/results/seams.log>) · [Gate validator](</home/ash/.cache/p15d-1213/results/gates-two.log>)

**Proof owed.** The probes model the schedule and arithmetic. The live guest, native paint and cache, native history commands, actual viewport textures, archive, bake, PNG writer and MaterialX reader await X69 execution. Native run time and throughput remain unmeasured. Two independent reviews remain owed.

## Round 3 · 13 December 2026 UTC, 20:13

**Decision · paper and measured.** TG174 stays `paper+converted` under TC-S1 at hash `23a949c0c65b5a90`. This proposal closes RB74’s arithmetic findings and RB73’s direction-history, native-reopen, flatten-Undo and signed-subnormal examples. The manifest requests RB83 and RB84. Native execution and those reviews are owed. [Row](texturecraft.tsv#L95) · [Manifest](gates-texturecraft.tsv) · [RB73](../RB73-tc-review.md) · [RB74](../RB74-tc-review.md)

### RB74 · Tie decisions at the source pin

**Source.** All app paths below are under `plugins-texturecraft@9db7c11ba5a5/crates/`. `texel/src/tile.rs:225–247` fixes the binary32 sequence: cast the word exactly, multiply by the binary32 reciprocal `1.0f32/65535.0f32` (bits `0x37800080`), then multiply by `2.0f32` and subtract `1.0f32` for signed decode. Quantizing clamps, multiplies by `65535.0f32`, adds `0.5f32` and truncates to U16. These constants are exact in binary32 except the reciprocal. Paint converts coverage at `paint/src/raster.rs:94` and `paint/src/commit.rs:131`. The display Height lane passes the signed decode to `half::f16::from_f32` and writes its little-endian bits (`compose/src/display.rs:257–267`, root `Cargo.lock:3097–3105`, half 2.7.1). It rounds the binary32 input to nearest-even and preserves finite subnormals. None of these deciding paths calls a power function.

`texel/src/lib.rs:20–24` uses binary32 clamp and comparison to `0.0031308f32`, binary32 multiply by `12.92f32` below or at that threshold, and binary32 `1.055f32 * c.powf(1.0f32/2.4f32) - 0.055f32` above it. The division rounds the exponent to bits `0x3ed55555`. Rust’s `f32::powf` dispatches through `intrinsics::powf32`. The compiled x86_64 Linux scratch binary imports `powf@GLIBC_2.27` and the installed libc is glibc 2.44. Rust leaves the precision target-dependent. TextureCraft pins no cross-platform implementation at either use. `srgb_lut` computes `(i as f32 + 0.5f32) / 4096.0f32`, calls that same transfer, multiplies by `255.0f32`, adds `0.5f32` and truncates to U8 (`texel/src/lib.rs:34–43`). V looks up the top 12 bits of each U16 colour word (`compose/src/display.rs:140–172`).

On E, `MapRenderer` resolves a covered or padded source and fills a binary32 plane (`formats/src/export/map_renderer.rs:133–187`). `Sampler::channel` and `Sampler::sample` read the selected source (`formats/src/export/mod.rs:1225–1230,1290–1298`). `Composite::value` calls `store::decode` (`compose/src/eval.rs:254–264`, `compose/src/store.rs:56–60`). BaseColor uses the same reciprocal multiply. Height is decoded signed then mapped to UNORM with separate `*0.5f32` and `+0.5f32`. The writer applies the sRGB transfer or clamps, then `quantize_u16` multiplies by `65535.0f32`, adds `0.5f32` and truncates (`formats/src/export/mod.rs:1774–1790,1824–1838`). Capture both the writer input and the actual post-transfer quantizer operand. The verifier checks the transfer with the pinned implementation on the native build’s target and math runtime. It checks the closed file words exactly against the captured quantizer operand. Use the matched runtime for the V LUT as well. A fixed colour word from Linux supplies no cross-platform LUT or whole-plane PNG oracle.

**Measured.** The three columns below are the pinned binary32 exponent and arithmetic, an exact exponent with binary64 power rounded before the same binary32 post-operations, and arithmetic widened to binary64. For the last column the entered float bits are preserved. The widened signed decode uses the exact U16 ratio. Each retained witness gives the same expected word in all three runs. [Probe source](/home/ash/.cache/p15c-1213/src/rounding.rs) · [Output](/home/ash/.cache/p15c-1213/r3/rounding.log)

| Witness | Binary32 | Exact exponent | Binary64 | Decision |
|---|---:|---:|---:|---|
| Paint flow `0x3e7ffb00` with unit mask | 16,382.5 → 16,383 | 16,382.5 → 16,383 | 16,382.500019 → 16,383 | Exact pin tie. Even rounding gives 16,382. Replaces flow `0x3e800180`, whose exact widened product sits slightly below its half. |
| Neutral paint Height | 32,767.5 → 32,768 | 32,767.5 → 32,768 | 32,767.5 → 32,768 | Exact pin tie. The separate coverage witness distinguishes half-up from even. |
| Viewport Height words 24 and 65,511 | ±0.999267578125 → `0xbbfe` / `0x3bfe` | same | ±0.999267566949 → same bits | An exact midpoint only after the pinned binary32 decode (`±4093/4096`). Widening moves both values towards zero, so the correct pack stays the same. Only the pinned inputs force a tie. Half-away on those inputs gives `0xbbff` / `0x3bff`. |
| PNG RGB control, writer input `0x3a9d0bb6` | 1,014.5 → 1,015 | 1,014.5 → 1,015 | 1,014.500038 → 1,015 | Exact pin tie without `powf`. Transferred binary32 bits are `0x3c7da0fe`. Even rounding gives 1,014. |
| Old nonlinear red word 886 | 7,902.5 → 7,903 | 7,902.499023 → 7,902 | 7,902.499859 → 7,902 | Dropped as a tie. A rounding difference of one ULP in the transfer can change the PNG word. |
| New nonlinear red word 887 | 7,907.909180 → 7,908 | 7,907.909180 → 7,908 | 7,907.909454 → 7,908 | About 0.409 code from the nearest half. Both charts and their reciprocal gutters still carry a nonlinear RGB discriminator. The probe also varied the binary32 power result by −8 through +8 ULP. All 17 values wrote 7,908. |

The PNG tie runs as a separate ordinary staged native export. R uses a supported `SourceRef::Constant` and G and B use BaseColor, which makes the map available and colour-managed (`formats/src/export/mod.rs:289–307,356–371,490–505,590–604,1290–1298`). On covered texels and reciprocal gutters the renderer retains the constant because inversion and resizing are off. Unreached texels stay zero (`formats/src/export/map_renderer.rs:124–187`, `formats/src/export/mod.rs:1638–1641`). The sample takes the linear sRGB branch, reaches the same PNG16 quantizer as ordinary RGB and drives the even-on-a-half fault without a target-dependent power result. The ordinary publication still consists of four files and remains the MaterialX input.

The probe compares all 65,536 signed words against a binary16 reference table. The pinned decode gives 12 exact midpoints and two subnormals of each sign. The 4,096 LUT entries gave zero exact ties in each checked variant. The closest pinned entry is about 0.000015259 code from a half. Every stored Height word round-tripped via the PNG Gray16 conversion and the closest scaled value was 0.496094 code from a half. A nonlinear RGB, LUT or stored-word Gray16 tie is uncredited as a fixed witness. Exact runtime byte comparisons still apply at the relevant delivery.

### RB73 · History, fresh reads and the signed pack

**Paper, source and measured.** Read the frozen case and monitor the actual first delivery through X69. The four new mutations were rejected in the scratch model. [RN2](../RN2-runner-contract.md) · [Fault logs](/home/ash/.cache/p15c-1213/r3/faults.tsv)

| RB73 finding | Case, native seam and deciding result |
|---|---|
| Stale V gutters on direction-only Undo at longer endpoints | Literal case 3 now repeats at e=2 px with both initial directions. The forward pair at x=51 and x=204 is (0, 49,151), the reverse pair (24,576, 0), on y=47 px. The model’s first forward-start Undo keeps 24,576 at x=51 instead of 0. The held history battery takes every integer endpoint from −2 through 7 px and both initial directions from each of six covering states. Each warm sequence compares the ordinary edit, Undo, Redo and second Undo. The first Undo and the second Undo restore the same starting pair. `engine/src/session.rs:1292–1343,1644–1658` binds native restore to compose, padding and upload. |
| Near-chart pad on the first native project read | Save committed case 1 with embedded mesh and UVs, freeze the closed .tcraft, and open it without the guest in a new process with an empty runner-owned profile. Verify the actual archived bytes, loaded materialized paint, roles and mesh UVs, empty history and first V delivery. The model near-chart substitute gives red 24,576 at x=48, y=47 px where the reciprocal source gives 49,151. `engine/src/file_cmds.rs:302–331,778–802,847–861` saves, decodes and installs the document. `engine/src/session.rs:705–736` creates the fresh session and empty history. |
| Near-chart pad on Undo of the flatten transaction | Add an identity white mask to the original paint layer in a private fork. CPU flatten that masked paint layer, check V once, then Undo precisely that native transaction and check both first-delivery points again. The restored layer ID, mask and paint words give the native-state discriminator even though the appearance should match. The same x=48 witness separates the faulty repad. `engine/src/mask_cmds.rs:26,158–170` creates the mask. `engine/src/layer_ops.rs:223–237,318–358,578–592` gives the CPU route and native edit. The separate B flatten remains independent. |
| Negative binary16 subnormals flushed only on V | Guest marks at `(-1,34)` and `(0,35)`, with full flow and h=−3/65,535 mm, store Height word 32,767. Both marks and both gutter copies must pack to `0x8100`. The model’s `-0.0` passed the Height numeric tolerance and failed exact packing. The isolated 256 × 256 px display plate runs every U16 word through `display_tile_bytes` at shift zero for Height and BaseColor (`compose/src/display.rs:113–125,140–173,257–267`). It exercises each BaseColor lane independently with distinct XOR permutations. The isolated plate proves conversion only when the runner calls the native pack. The guest marks still require actual V presentation. |

There are 120 direction-only sequences per draw (10 endpoints × 2 starting directions × 6 covering states), each with two Undos. All three sinks must run the sequences independently. Keep the original third-value fork, same-sink warm reads, and all round-2 fixed and per-component checks. The 8 px gutters stay x=48..55 and 200..207. y=63 reaches a 64 px block-row boundary. The nearest corner-adjacent columns at x=63 and x=192 are eight columns from the gutters. Interior block corners and horizontal seams remain uncredited. [RB73](../RB73-tc-review.md)

### Trace and runner boundary

- The seam workflow uses `material.node`, `g.kernel` and `g.output_to` for linear colour and signed Height. `paint.brush` and `pick3d@1` supply the ordered hits. The app adopts them through the native paint route (`engine/src/painting.rs:701,967`) with guest permission **none**. A guest with no dabs leaves the active stroke empty on both charts. [SDK brush](../../../sdk.md#L1568) · [Compute output](../../../compute.md#L1839)
- The host owns the save, read, native history, CPU flatten, PNG plan and publication. Use the exact producer-to-consumer ancestry for both V planes and for E’s pre-transfer operand, post-transfer operand and closed file. The first frame, observed backend, runtime math identity and full inputs belong to the same attempt. A stand-in from a different path fails custody. [X69](../RN2-runner-contract.md#L20) · [RN2r](../RN2r-review.md)
- The native reopen check is limited to materialized paint, mesh/UV state and V. The row earns memory source-cache credit only with a same-sink captured hit. Full archive round trips, saved history, live guest placement recovery, disk caches, GPU compositing/painting/flattening and unforced conversion rules remain outside the credited scope.

### Probe and validator · measured

The immutable round-2 cache was copied to `~/.cache/p15c-1213/round2`. The new dependency-free Rust probe lives alongside it. It uses snippets extracted from the pin for reciprocal decode, paint quantization, transfer, LUT and PNG16 quantization. It widens arithmetic separately and uses an independent binary16 table to check the model’s pack. Build and Clippy with warnings denied passed offline at `-j 3`, and rustfmt check passed. [Probe](/home/ash/.cache/p15c-1213/src/main.rs) · [Pinned functions](/home/ash/.cache/p15c-1213/src/pinned.rs)

- Reference and replay each ran eight draws, 3,072 binary admissions and 7,712 fixed or walk edits, with one redraw. Draw 1 minimum margins remain 5,491 flat codes, 5,491 padded codes, 86 viewport tolerance units, 5,242 PNG codes and 19,500 reimport units. The eight replay records are byte-identical to round 2. Their SHA-256 is `1d50e52b300316c0701400470b792a74623979dc000e39483d383511780c3a07`. The four ordinary PNGs from the reference and replay match byte for byte. [Reference](/home/ash/.cache/p15c-1213/r3/reference.log) · [Replay](/home/ash/.cache/p15c-1213/r3/replay.log) · [SHA-256](/home/ash/.cache/p15c-1213/r3/witness.sha256)
- All 25 inherited faults and all four RB73 mutations exit 1. The catalogue rejects all 29 independent faults on each of the eight admitted records (232 checks, including the fixed cases). The export-even fault now fails in the native-plan model at 1,014 versus 1,015. [Faults](/home/ash/.cache/p15c-1213/r3/faults.tsv) · [Catalogue](/home/ash/.cache/p15c-1213/r3/catalogue.log)
- The complete study has 101 lines of 12 fields and differs from the installed study only at TG174. Scratch `xtask joins docs` passed. The report changed only TC-08 (25 to 26), TC-19 (12 to 13) and TC-23 (26 to 27). `xtask seams` verified 780. `--gates texturecraft` failed with no reviews and with one stand-in, and passed with two stand-in accepts at `23a949c0c65b5a90`. Both scratch reviews were removed. [Report diff](/home/ash/.cache/p15c-1213/validation/joins.diff) · [Seams](/home/ash/.cache/p15c-1213/validation/seams.log)

**Proof owed.** No application, actual guest, native cache, presentation, project archive, native PNG writer or MaterialX reader ran. Native reopen and flatten Undo are modeled as route-specific effects on the V plane. The scratch codec writes stored Deflate and filter 0. Linux ran the arithmetic probe. No macOS runtime was exercised. The alternate power evaluations and ULP perturbations are sensitivity tests. Live check credit requires the named X69 observables and two fresh accepting reviews.

## Round 2 · 13 December 2026 UTC, 19:53

**Decision.** TG174 stays `paper+converted` under **TC-S1** at new row hash `4c8fabdc97902290`. Round 2 closes all four RB52 failures, RB52's four paper notes and both RB53 points. It keeps every round 1 clause and fixed value. Only the TG174 acceptance and evidence fields changed. The manifest now names RB73 and RB74. App, guest and runner execution are still owed. [Join row](texturecraft.tsv#L95) · [Manifest](gates-texturecraft.tsv) · [RB52](../RB52-tc-review.md) · [RB53](../RB53-tc-review.md)

**What changed in the row.** Three new fixed cases, wider held text and a longer null:

- A direction-only replacement followed by native Undo, Redo and Undo.
- One RGB component changed alone and returned, for each component.
- A zero-mask stroke with full flow.
- Case 2 repeats at y=63, the last row of the first 64 px block row.
- On y=100, k=3 now has its own control, distinct from k=−4.
- Padding admission runs per 64 px block row on each side.
- Faint marks at 2/65,535 and 128/65,535 flow.
- Exact tie samples for each stated rounding rule, with pinned conversions named.
- A six-class history battery and per-component steps run from all six covering states.
- A second exact byte comparison on V and E.
- Every mark is painted through the guest route.
- Versioned RN1 observables for each runner check.

### Finding map

App paths are `plugins-texturecraft@9db7c11ba5a5/crates/`. "Probe fault" names the scratch model in [main.rs](/home/ash/.cache/p15b-1213/src/main.rs). Each probe fault exits 1 at the location shown. The reference exits 0.

| Finding | Deciding clause in TG174 | Observable | Probe fault, first failure · measured |
|---|---|---|---|
| RB52 1 and RB53: Undo repads nothing when only direction changed | New case 3: warm case 1, replace direction only at e=1 (same 14 hits and values), then Undo, Redo, Undo on each sink. At y=47 after Undo, red is 0 at x=50 and 24,576 at x=205. Redo gives 49,151 and 0. Held: from all six covering states, edit each class alone, then Undo, Redo, Undo. | `obs.native_state@1`, `obs.first_delivery@1`, `obs.delivered_plane@1` | `undo-direction` (V only): history Undo, V plane (50,47) red 49,151 vs 0 |
| RB52 2: colour adopted only when red changes | New case 4: green 0.5→0.25 alone takes green from 32,768 to 16,384 at x=208 and its mate x=48, and from 16,384 to 8,192 at x=47 and x=207. Red and blue also change alone. Held: each component alone from all six covering states. Matches the full-vector `BlendKey` at `paint/src/commit.rs:156–183`. | `obs.handoff@1`, `obs.delivered_plane@1` | `red-key`: green-alone step, (36,47) green 32,768 vs 16,384 |
| RB52 3: dab strengths below 1/255 dropped before U16 | Held: white marks at (−1,20), (0,21) with flow 2/65,535 and at (−1,22), (0,23) with 128/65,535. Coverage 2 and 128 on both charts. Gutter RGB 2 and 128 with padding coverage 0. Viewport codes 0 and 7. PNG words 26 and 1,654. | `obs.delivered_plane@1`, `obs.file_fields@1` | `faint-drop`: (47,20) coverage 0 vs 2 |
| RB52 4: far chart for the first 64 rows, local reflection below | Held: y=100 has ((0.125,0.5,0.875),0.75,1) at k=−4 and ((0.875,0.25,0.5),−0.75,1) at k=3. Admission requires repeat and reflection to differ from the far chart in each block row of each gutter. | `obs.delivered_plane@1` | `lower-reflect`: (51,100) wrong source. `lower-repeat` fails at the same texel. |
| RB52 paper: Height controls test guest faults only if they cross the guest | Held: every control, near, faint and tie mark is its own stroke through the guest `material.node` and `paint.brush` route. A host-prepainted mark earns no credit. | `obs.handoff@1`, `obs.route_trace@1` | Not modelled: route evidence only |
| RB52 paper: zero mask is not isolated | New case 5: f=1, m=0. Even k keep full words. Odd k on y=47 stay control-only with coverage 0. The control endpoint claim is now about flow. | `obs.delivered_plane@1` | Oracle check in `fixed_cases` |
| RB52 paper: exact delivery and block-end crossing | Held: V's texture bytes must equal `srgb_lut` and the f16 pack of V's own observed padded plane, exactly. E's PNG payload must equal `quantize_u16` of E's observed writer input, exactly. Case 2 repeats at y=63. | `obs.delivered_plane@1`, `obs.presented_frame@1` | `stale-from-left` and `stale-from-right` now fail first at y=63 |
| RB53 runner boundary | Held names `obs.first_delivery@1`, `obs.delivered_plane@1`, `obs.compositor_branch@1`, `obs.handoff@1`, `obs.route_trace@1`, `obs.native_state@1`, `obs.presented_frame@1` and `obs.file_fields@1`, each against its checks. Each check stays uncredited until its observable runs. | as named | n/a |
| RB53: two preserved runs never compared byte for byte | n/a (probe evidence) | n/a | The reference and the replay wrote separate PNG sets. `cmp` found all four identical. |

**Ablation · measured.** With `P15B_ROUND1=1` the probe drops the history battery, the component steps and the literal round 2 sequences. `undo-direction` and `red-key` then pass all eight draws with 2,624 steps, the same count as round 1. This reproduces RB52 1 and 2 against round 1 clauses, and shows the new clauses are what close them. RB52 3 and 4 were already measured by RB52, so I did not ablate them. [ablation.tsv](/home/ash/.cache/p15b-1213/r2/ablation.tsv)

### Hard counterexample: stale display padding on Undo

**Setup.** The host restores paint on Undo and repads the material composite. On the viewport sink only, it reuses the display padding from before the stroke.

**What catches it.** After the first Undo that padding happens to be correct, so the first Undo cannot catch it. The **Redo of case 1 on sink V** does. It requires red 24,576 at x=207 and 49,151 at x=48, the reciprocal copies of x=47 and x=208. Stale pre-stroke padding gives 0 at both. The **walk's Redo** and the **Redo of each history triple** in the held battery catch it again. The probe's `view-history-pad` fails at history Redo, V plane (48,47): 0 instead of 49,151. Under the round 1 clauses alone it still fails, at the walk Redo at (49,47).

**Sinks.** B makes its own flatten and padding, so it passes. E passes unless the export borrows the same stale padded composite (`engine/src/file_cmds.rs:432–453`, `engine/src/solo.rs:76–78,104–132`). If it does, the gutter columns of the PNG catch it.

**Observables.** The decision rests on V's actual textures: `obs.presented_frame@1`, `obs.delivered_plane@1` at the display pack, and `obs.first_delivery@1` after the Redo. The display padding is built by `engine/src/display_padding.rs:32–61,203–206`. Until those observables run, this is paper credit only.

### X67 amendment (18) and the pinned conversions

All source is at `plugins-texturecraft@9db7c11ba5a5`. The tie arithmetic was measured in binary32 Rust on this Linux host. [tie scratch](/home/ash/.cache/p15b-1213/ties/src/main.rs)

| Stated rule | Pinned function | Fixed tie sample, compared exactly |
|---|---|---|
| Paint U16 rounds half up | `texel::to_u16`, binary32 `v*65535+0.5` truncated (`texel/src/tile.rs:225–247`) | Flow `0x3e800180` (0.25001144). 65,535 times that flow is exactly 16,384.5 in binary32. Coverage must be 16,385; ties to even give 16,384. Marks at (−1,26) and (0,27). Height at h=0 is the tie 32,767.5, which must give 32,768. |
| Viewport Height pack, nearest even | `half::f16::from_f32` of `from_u16_signed`, binary32 `w*(1/65535)*2−1` (`compose/src/display.rs:257–267`) | 12 of the 65,536 words tie. Words 24 and 65,511 give ±0.99926758, halfway between binary16 neighbours. They must pack to ±0.9990234375 at the covered texels and their reciprocal padding. Rounding half away gives ±0.99951171875. Marks use h=∓1.998535 mm at (−1,28), (0,29), (−1,30) and (0,31). |
| Viewport RGB | `texel::srgb_lut`, entry `w>>4`, binary32 `T((i+0.5)/4096)*255+0.5` truncated (`texel/src/lib.rs:20–43`) | None of the 4,096 entries is a tie. The closest is 1.5×10⁻⁵ code from a half, so no sample can force one. |
| PNG colour | `quantize_u16(linear_to_srgb(v))` (`formats/src/export/mod.rs:1774–1777,1824–1826`) | 253 words tie if v = `from_u16(w)`. Word 886 converts to 7,902.5 and must write 7,903; ties to even give 7,902. Marks at (−1,32) and (0,33), and their gutters. |
| PNG Height | `quantize_u16(clamp(v))` | No tie. Every word round-trips exactly, and the closest value is 0.496 code from a half. |

**Hypothesis.** The PNG tie assumes the writer's binary32 input is `from_u16(word)`. The row compares the payload with `quantize_u16` of the input that `obs.delivered_plane@1` actually observes. If the real input differs, that comparison still holds, but the tie may not occur.

**One-sided witnesses.** These all run on both sides:

- the one-texel stop, in both directions and at y=47 and y=63
- the direction-Undo witnesses x=50 and x=205
- the component witnesses x=48 and x=207
- the faint, near, tie and range marks, on both charts
- block-row padding admission, on both gutters

The credited gutter width is only 8 px (Space3d padding and Dilation(8)). x=56 and x=199 stay as controls just beyond reach.

**Uncredited.** An interior 64 px block corner witness. The gutters sit in block columns 0 and 3, so they never reach a corner (RB52). That needs a different chart layout.

### Probe and validation · measured

The probe is round 1's dependency-free Rust, copied to `~/.cache/p15b-1213`. It has no code comments. I built it with `TMPDIR` and `CARGO_TARGET_DIR` inside that folder, using `cargo +stable build --release --offline -j 3`. `cargo +stable clippy --release --offline -j 3 -- -D warnings` and `cargo fmt --check` passed.

- **Model changes.** The probe now models V separately from B and E. History steps are distinct from ordinary edits. Exact checks cover the tie samples.
- **Reference.** Exited 0 with the same eight replay records as round 1 (SHA-256 `1d50e52b300316c0701400470b792a74623979dc000e39483d383511780c3a07`, file identical). It ran 3,072 directed admissions and 4,064 fixed or walk edits, with 1 redraw. Each draw now admits 180 more steps (history battery and component steps), all above twice tolerance in all five domains. The literal sequences add 19 more steps.
- **Draw 1 minimum margins.** Unchanged: 5,491, 5,491, 86, 5,242 and 19,500.
- **Replay.** Exited 0. Its four PNGs equal the reference run's byte for byte:

| PNG | SHA-256 |
|---|---|
| BaseColor 1001 | `69ba7e8c3dda88a7e4defa833c8cb447b089e2920f1196e6c25e303308dafa5f` |
| BaseColor 1002 | `8a8ca23b68413b192142b0a82114d413300f18e234d700648159ea7d8f33462c` |
| Height 1001 | `8572ad95f09dc85367200af06a0b3971b7493eb31efb59f6a83d97c4a8f4add1` |
| Height 1002 | `44ede7d0613695ea6c4281593f8625700ba7ef9dcb26e49ae2799b2d24cb4662` |

These digests differ from round 1 because the new fixed marks change the payload.

**Faults.** All 25 named faults exited 1. That is the 16 from round 1, RB52's four (`undo-direction`, `red-key`, `faint-drop`, `lower-reflect`) and five more:

- `lower-repeat`
- `view-history-pad`, the hard counterexample
- `even-ties`: coverage tie 16,384 vs 16,385
- `pack-ties-up`: (47,28) −0.99951171875 vs −0.9990234375
- `export-ties-even`: PNG (47,32) 7,902 vs 7,903

Round 1 faults now often fail first in the literal round 2 sequences or at the tie marks. For example, `edge-repeat` and `edge-reflect` first fail at pack tie (207,28). [faults.tsv](/home/ash/.cache/p15b-1213/r2/faults.tsv) · [reference log](/home/ash/.cache/p15b-1213/r2/reference.log) · [replay records](/home/ash/.cache/p15b-1213/r2/replay.tsv)

**Validator.** I copied `docs/system/plan/joins` and `gates` to `~/.cache/p15b-1213/verify-plan` and installed this row and manifest.

- `xtask joins docs <copy>` exited 0. The report changed only the TextureCraft seam totals TC-08, TC-19 and TC-23, as in round 1. [joins.diff](/home/ash/.cache/p15b-1213/verification/joins.diff)
- `--hash texturecraft TG174` gave `4c8fabdc97902290`.
- `--gates texturecraft` failed with no reviews and passed with two stand-ins accepting that hash. I deleted the stand-ins.
- `xtask seams` printed `seams 780 verified`.

The TSV keeps 101 lines of 12 fields. Only line 95 differs from round 1. Every case and the held clause have exactly one `=>`. [validator logs](/home/ash/.cache/p15b-1213/verification/)

**Not run.** No app, guest, cache, importer or GPU code ran. The probe's PNG codec covers stored Deflate and filter 0 only. The V-only faults are modelled on the probe's V plane, not on a real display pad. Native execution and live receipt substitution remain owed, as in round 1.

### MX1 classes · round 2 changes

| MX1 class | Round 2 change (round 1 clause otherwise stands) |
|---|---|
| Known fixtures admit lookups or painted dots | Unchanged. The new fixed marks sit on rows 20–33, off the drawn rows 40–55. |
| Missing cache dependency or weak identity | Per-component RGB steps close the case where a cache keys colour on part of the vector. |
| Partial refresh or one direction skipped | The block-row padding admission and the y=63 crossing are added. |
| Undo restores a counter and forks to the wrong cached value | Every class now gets Undo, Redo and Undo, including direction, from all six covering states. |
| Collapsed history or a poisoned retry | The direction triple tests the history path with an equal hit count. |
| Damaged hit hidden by final mix | Unchanged. |
| Legal edit has no observable effect | Admission covers the 180 new steps per draw. |
| Values land on a reduced-precision grid | Exact tie samples for to_u16, the f16 pack and PNG `quantize_u16`. |
| Arithmetic passes tolerance | Faint marks at 2 and 128 codes, plus exact tie compares. |
| Missing side, seam, endpoint, block or limit | Per-block-row padding on both sides, the y=63 crossing and the zero-mask endpoint. |
| Declared or logged bytes stand in for consumed bytes | Marks must cross the guest (`obs.handoff@1`, `obs.route_trace@1`). |
| Guard ignores one identity or displayed value | Unchanged. |
| Wrong sink, route or missing positive run | The second exact point on V and E. The hard counterexample is V-only. |
| Payload agrees with wrong file or canonical field | The PNG colour tie is exact against the observed writer input. |
| Operation or route absent from the row | Unchanged. |
| Oracle or receipts outside the reviewed line | The pinned conversions are now named inline. |
| No exact joint witness | Unchanged replay records, plus all new fixed values in the row. |
| Ambiguous behavior, comparison stage or units | Binary32 order stated for each conversion. |
| Oracle cannot separate wrong algorithm | Nine more faults fail. |

[MX1](../MX1-finding-classes.md)

### Proof owed at `4c8fabdc97902290`

- RB73 and RB74 reviews.
- The native guest adapter.
- Every RN1 observable named in the held clause. [RN1](../RN1-runner-observables.md) and [RN1r](../RN1r-review.md) say they need a frozen recorder.
- Live receipt substitution.
- Actual viewport, flatten, PNG writer and reimport runs.
- The PNG writer input form behind the colour tie.

Interior block corners, cross-GPU runs, project round trips, unequal tiles, normals and general seam topology remain uncredited.


## Round 1 · 13 December 2026 UTC · first proposal, hash `cccb6bbe55ddc9c8`

**Decision.** Convert TG174 to `paper+converted` under **TC-S1**, row hash `cccb6bbe55ddc9c8`. The gate covers a masked two-channel decal brush on one planar surface cut into two UDIM charts. The same committed stroke can feed a viewport, cooked channel textures and exported files. Each route has its own first delivery and cache-read check. The scratch oracle admitted eight draws and rejected 16 faulty models. App execution and the two independent reviews are owed. [Join row](texturecraft.tsv#L95) · [Proposed manifest](gates-texturecraft.tsv)

TG174 is the study’s masked decal and brush boundary case. Its underlying product entry describes a generated decal with independent brush coverage. The gate preserves that workflow and uses an original analytic stamp. I used the recorded study evidence and local source. The public product page was not retrieved for this pass. [Study entry](../../../products/additions.tsv#L994) · [TextureCraft design](../../../apps/texturecraft.md#brush-engines-and-dabs)

### Source and scope

All TextureCraft citations below are from `plugins-texturecraft@9db7c11ba5a5`, read with `git --no-lazy-fetch show`. Pinned source supports the native paths in the table. The guest adapter and runner observations are proposed.

| Workflow | SDK and permission | Native seam and deciding observation |
|---|---|---|
| Generate a flat material and paint it through an independent mask | `material.node`, `g.kernel`, `g.output_to`, `paint.brush` and `pick3d@1`. No document, media, file or network grant for the guest. The host provides the frozen hit table, recipe and selected material channels. | `crates/engine/src/painting.rs:201–217` binds uniform values from enabled set and layer channels. `begin_stroke` at 619–629 supplies the world route and `begin_stroke_uv` at 633–647 is the UV route. `continue_stroke_with` at 701–777 produces and stages stamps. `crates/paint/src/stroke.rs:188–204,235–310` supplies accepted surface movement and spacing. `crates/paint/src/raster.rs:209–264,360–463` reconstructs the texel centre in world space and applies shape, flow and facing. A guest returning no dabs leaves the underlay and controls intact. A guest returning dabs on one chart alone loses covered pixels on the other. |
| Release once, then Undo the whole stroke | Same brush operation. History and rollback are native host actions. | `crates/paint/src/commit.rs:79–132,296–311,391–415` prepares and writes sparse premultiplied channel values and coverage. `crates/engine/src/painting.rs:967–1098` commits all dirty blocks, records world dabs and pushes one history step. An empty dirty set returns at 1001–1010. `crates/engine/src/session.rs:1292–1342` restores whole snapshots for Undo and Redo. Compare both tiles and channels, the two gutters, and the separate unchanged marks. |
| Edit on a warmed placement and update the reciprocal gutter | Same supplied inputs. The test runner stages the edited recipe with one native snapshot edit per changed class. No guest project mutation is involved. | `crates/engine/src/session.rs:47–72` owns per-set composite, below cache, dirty, settle and upload sets. `try_invalidate_changed` at 1118–1134 finds changed paint blocks. The normal stroke route uses `mark_painted` / `mark_settle` at 1717–1746. `crates/compose/src/eval.rs:4745–4768` writes individual channel tiles, and 4830–4895 makes stack field and below cache decisions per block. The witness leaves the opposing chart's own pixels unchanged and changes its cached padding. |
| Present the committed material | Host viewport on the CPU material route. The app’s wgpu presentation still consumes the resulting textures. | `crates/engine/src/session.rs:1644–1658` calls `composite_tiles_with_projectors`, pads it, and queues changed and repadded tiles. `crates/engine/src/display_padding.rs:32–61,203–206` prepares 8 px display padding. `crates/compose/src/display.rs:113–173,257–267` packs RGB and Height separately. `crates/ui-egui/src/gpu.rs:558–572` establishes a native CPU compositing path. `crates/ui-egui/src/viewport.rs:404–436,616–647` chooses the view and creates the wgpu callback. `crates/render/src/renderer.rs:2993–3037` receives the actual uploads. The runner must observe those inputs at the first presentation. |
| Bake the stroke into channel textures | Host flatten and material evaluation on a private fork. | `crates/engine/src/layer_ops.rs:318–350,578–592` plans the flattened paint layer and selects CPU flatten in the absence of a flatten device. `crates/compose/src/eval.rs:5723–5789` CPU `flatten_layer` returns premultiplied channel words plus coverage, with no exported files. Check that stored layer before CPU compositing and padding the resulting baked textures. A cold flatten can read previously adopted tiles from the same sink’s observed PixelStore input. Removing the guest after the bake leaves those pixels drawable. |
| Export and reimport channels | Native `file.exportTextures` and `file.importMaterialX` driven by the host. The guest gains no file permission. | `crates/engine/src/file_cmds.rs:432–453,510–555` stages the group, borrows the document composite and provides source coverage and seams. `crates/engine/src/solo.rs:76–78,104–132` can return the warmed composite, or re-evaluate and pad pending blocks. `crates/formats/src/export/map_renderer.rs:46–54,100–187` forms each padded CPU map. `crates/formats/src/export/mod.rs:986–991,1289–1298,1774–1825` binds tile naming, signed mapping, layout, transfer and U16 quantization. The PNG reader at `crates/formats/src/image_res.rs:92–181` reads dimensions, native layout and bit depth into rows. `crates/engine/src/materialx_cmds.rs:99–151` expands each relative tile name and binds the decoded image to that tile. At `crates/compose/src/eval.rs:3662–3724` the native compositor selects the tile image, applies sRGB to colour and treats Height as signed luminance. |

The existing join seams are retained. TC-08 adds checked history and rollback, TC-19 adds resource decode on return, and TC-23 adds format-specific channel storage. The app-specific padding substeps are traced under TC-03. `crates/geom/src/uv_seam.rs:17–55` pairs the two physical edges with common endpoint order. `crates/compose/src/seam_padding.rs:27–109` finds each outside texel’s mate at equal distance inside the opposite chart. The destination texel stays in its own UDIM. `PaddingMaps::new` at `crates/compose/src/padding_maps.rs:40–61` indexes destination 64 px blocks by the source blocks. `pad_tiles` at `crates/compose/src/eval.rs:5185–5234` visits both local neighbours and those indexed blocks. Both BaseColor and Height use the across-seam source. A normal-map lane would follow flat padding and is outside TC-S1. [Existing seam register](../../joins/seams.tsv) · [SDK brush stages](../../../sdk.md#56-paintbrush)

### Fixture and deciding observations

The gate uses one 256 × 128 px atlas. The covered charts end at atlas x=47 and begin at x=208. Their physical edges are shared. The gutter at x=48–55 on UDIM 1001 takes its samples from x=208–215 on UDIM 1002. The gutter at x=200–207 on UDIM 1002 takes them from x=40–47 on UDIM 1001. The near and far edges are in sparse block columns 0 and 3. A one-block display expansion cannot bridge them. The asset also places fixed range marks in both charts and leaves an unaffected band at y=100 px for reuse. [Exact fixture](texturecraft.tsv#L95)

- **Boundary.** With the literal case at y=47 px, a forward endpoint move from −2 to −1 changes red at atlas x=207 from 0 to 24,576 codes. Its covered chart starts at x=208 and remains black. With the reverse stroke the same edit changes red at x=48 from 0 to 49,151 while covered x=47 remains black. The test also crosses the seam with each signed step of 1, 2 and 3 px and repeats those moves near the stop line. At the crossed columns the dense active row admits only visibly changing transitions.
- **Range.** I chose 2 mm per normalized signed unit so the fixture can exercise physically signed height through the pinned sparse U16 path. The unit-range counterexample clamps logical millimetres before that conversion. Covered −1.5 and +1.5 mm witnesses read approximately −1.49999 and +1.49999 mm after storage. Fixed ±2 mm give words 0 and 65,535. Native signed storage operates over [−1,+1] normalized units. The proposal gives no native HDR credit at magnitudes outside that interval. [Native signed codec](../../../../../../plugins-texturecraft/crates/texel/src/tile.rs#L225)
- **Precision.** The reciprocal near-zero marks use red word 2 at a 1-code tolerance. Green maps to viewport code 2 at a 1-code tolerance. Height in PNG is word 32,772 against the neutral 32,768, four codes apart at a 3-code tolerance. A second Height mark separates the viewport’s half-float packs by about 0.000732 signed units at a 0.0005 tolerance. Each mark has a reciprocal counterpart on the other side. During probe construction I moved the small PNG Height input from 16/65,535 to 17/65,535 mm. The former placed the oracle on a rounding tie. The accepted recipe uses the off-tie input.
- **Written artifacts.** A texture-only profile writes four PNG16 images. BaseColor is RGB with the default sRGB transfer. Height is Gray with the linear offset mapping. The profile has no explicit PNG colour chunks. The native writer opts into ICC only when a colour space was explicitly set. The pinned PNG importer exposes an sRGB-encoded flag even for Gray. Its channel sampler decides whether to apply that transfer. The row binds the absence of extra chunks as well as that effective role and checks both. The four output names are exact. A fixed verifier-owned MaterialX recipe supplies the two exact paths with `<UDIM>`, the selected material and identity tiling. It is a reader input. No generated XML or other sidecar is needed in this profile. `crates/formats/src/export/mod.rs:490–511,1814–1817,1979–1986` and `crates/formats/src/export/map_renderer.rs:172–187` supply the colour policy. `plugins-craft-libs@6086036ba1ad:crates/image-codecs/src/codecs/png.rs:232–274,1375–1427` supplies reader expansion and header writing.
- **Route and cache evidence.** V checks real display textures, B checks the materialized flat layer and derived padded textures, and E independently checks native writer input, published bytes and reimport. B and E can recompute their final flatten or encoder work. Each sink must observe its own warm source read, even if the cache is shared. Compare first delivery immediately after each restore and edit. Capture content, producer and actual sink together. A synthetic colour inspection or an app log declaring a route cannot satisfy the comparison. [Runner design](../RN1-runner-observables.md)

The chosen implementation scope is CPU painting, CPU material composition and CPU flatten. The world stroke adapter must replay the masked dabs into the native target without a new placement identity. The test driver replays a private stroke recipe inside the native snapshot transaction and keeps unchanged sparse blocks. The row does not introduce a public stroke rewrite operation. The pinned native stroke release and its dirty marking supply the separate ordinary endpoint-extension check. The study’s project save seam remains relevant to the product. This gate materializes an in-memory baked layer and reads the four PNGs. It grants no project-file or save/reopen conformance. The clean kit pin `7c9c70be34e1` has `ext-core` and `ext-store` only. This gate depends on future adapter dispatch and runner instrumentation. [Baseline](../W10-base.md)

### Fully fixed held witness · measured in scratch

Use seed `0x54433137342d5031`, draw 1, row y=47 px and the fixed mesh, stamps, controls, formats and normals listed in the join. Reverse means k decreases, so state 0 first hits k=11. All integer coordinates and fixed controls follow the join. This table records every drawn scalar for the first admitted plate. The words are the exact binary32 values in order R, G, B, h, f, m.

| State | Endpoint e | Direction | Binary32 words in hex |
|---|---:|---|---|
| 0 | 1 | Reverse | `3e85475a 3eea57eb 3e2107b8 bfd01893 3f2950db 3f32ec29` |
| 1 | 2 | Forward | `3f41ac15 3e28a761 3f2accf7 3fd61180 3f5bb225 3ed82667` |
| 2 | 5 | Reverse held as state 0 | `3f02c81d 3f280d3d 3ee2a3ad 3e9d651b 3f03d0e1 3f52e0e3` |

The draw order is flow, Height, RGB, direction, endpoint, mask. Undo mask, Redo it, Undo it again and replace it by state 2 mask `0x3f52e0e3`. Return in reverse, restoring each class that differs. Both direction and endpoint alter footprint. Admission tests every binary one-edit combination for each and compares the bands that enter or leave. The six state words per draw in the [complete replay log](/home/ash/.cache/p15-1213/verification-final/reference.log) are sufficient to construct the same recipes without a generator. A second execution from the [exact replay records](/home/ash/.cache/p15-1213/verification-final/replay.tsv) regenerated all four PNGs byte for byte and reproduced every accepted admission margin without calling SplitMix64. The replay record SHA-256 is `1d50e52b300316c0701400470b792a74623979dc000e39483d383511780c3a07`. The native gate also binds canonical input and actual consumer bytes.

| Measurement | Result |
|---|---:|
| Independently admitted draws | 8 of 8 with one rejected draw before admission |
| Directed binary one-edit transitions | 384 per draw, 3,072 total |
| Fixed transition and restore cases | 312 per draw, including both one-texel stops in each covering state |
| Executed fixed or walk steps in the reference model | 2,624 total |
| Minimum transition maximum for draw 1, flat bake and padded U16 | 5,491 codes in each |
| Minimum transition maximum for draw 1, viewport | 86 tolerance units, using 1 RGB code or 0.0005 signed Height units |
| Minimum transition maximum for draw 1, PNG16 | 5,242 codes |
| Minimum transition maximum for draw 1, covered reimport | 19,500 units of 1/65,535 for linear RGB or Height mm |

The comparison uses a pure closed-form oracle over the atlas and a separate stamp loop and cache model. The probe tests all whole-plane numeric comparisons and the fixed cases. It encodes and independently parses PNG bytes at the baseline and short-stop cases. Its compact codec implements the subset used by the scratch writer (stored Deflate blocks, filter type 0). The eventual app check must decode the native writer’s legal compressed PNG streams and filters. The probe’s analytical reimport captures RGB transfer and signed Height recovery at covered centres. It does not run the app importer. [Rust probe](/home/ash/.cache/p15-1213/src/main.rs) · [Scratch PNG codec](/home/ash/.cache/p15-1213/src/png.rs)

The baseline model emitted four files. The system `file` reader identified RGB16 and Gray16, both 128 × 128 px and non-interlaced. Digests below are of the synthetic artifacts.

| File in the scratch witness | SHA-256 |
|---|---|
| BaseColor 1001 | `06c007a2f6abd367ab7657d804900591d4285d09057e4424c28222fab867ea9f` |
| BaseColor 1002 | `8e4d59c2700968d49c1b2d66d154ac13604c9efd16887c5038b980dedb465b63` |
| Height 1001 | `033b0739a9d0b7e228d9e66c4b256e4df77e1e7508f52f519bc04ff45ec5fdf1` |
| Height 1002 | `857f303d160c8e025471de2979daa9ab2db0f7b173c3dc33f8fdf33f07fb8fda` |

### Falsifiers · measured

The reference exited 0. Each named alternative exited 1 after admission, at an output comparison. The cache faults below adapt the FilmCraft and EffectCraft one-sided stale-band examples. They preserve the changed source and the destination chart’s covered pixels while leaving its old linked gutter.

| Wrong implementation | First detected difference |
|---|---|
| `stale-from-left` | At (207,47) on the opposite UDIM, the first target padding remains red 0 instead of 7,886 codes for the held recipe. |
| `stale-from-right` | At (48,47), red remains 0 instead of 11,283 codes. |
| `edge-repeat` | At (51,8), Height word 32,768 instead of 0. |
| `edge-reflect` | At (48,12), a red word 2 and Height word 32,772 appear on the wrong side. |
| `one-tile` | Covered (46,47) stays black instead of red word 11,283. |
| `old-first` | First restored output (46,47) keeps the retired stroke. |
| `binary-mask` | At (47,47), red word 11,283 instead of 7,886. |
| `clamp-height` | At (44,8), signed word 32,768 instead of the negative endpoint word 0. |
| `upper-height-clamp` | At (44,9), the positive endpoint drops from word 65,535 to 49,151 while signed negative inputs remain allowed. |
| `half-levels` | At (46,47), raw green 19,848 instead of 19,839 and raw Height 15,142 instead of 15,151. |
| `flush-small` | At (47,12), raw red 0 instead of 2. |
| `bad-depth` | The Height 1001 PNG is encoded at 8-bit instead of 16-bit. |
| `bad-tag` | The Height 1001 PNG has an sRGB chunk despite the fixed data profile. |
| `tile-names` | The first BaseColor file names tile 1002 instead of 1001. |
| `tile-content` | Correct filename, wrong UDIM’s payload. |
| `no-paint` | Covered (46,47) stays black and the stroke disappears. |

[Fault exits and diagnostic log](/home/ash/.cache/p15-1213/verification-final/faults.tsv) · [FilmCraft reference](../P04-filmcraft-gates/report.md) · [EffectCraft reference](../P06-effectcraft-gates/report.md) · [SoundCraft file field precedent](../P09-soundcraft-gates/report.md) · [PhotoCraft reference](../P11-photocraft-gates/report.md) · [AniCraft cache-class precedent](../P13-anicraft-gates/report.md)

### MX1 failure classes

| MX1 class | Clause that closes it or bounds the claim |
|---|---|
| Known fixtures admit lookups or painted dots | Held post-freeze draws randomize row, direction, recipe and order. Whole-plane comparisons catch sparse dots. Fixed cases still cover every signed small step. |
| Missing cache dependency or weak identity | Held closed six-class binary cube, unchanged block reuse, byte-exact reader and producer receipts. Mesh and view changes across draws earn no walk credit. |
| Partial refresh or one direction skipped | The −2 to −1 stop forces each reciprocal gutter independently. Every signed 1–3 px endpoint step and every changed covered column is compared. |
| Undo restores a counter and forks to the wrong cached value | Last class must have a third value. Undo, Redo, Undo, third value and reverse return all produce separate delivery comparisons. |
| Collapsed history or a poisoned retry | Literal first stroke Undo and Redo cover both tiles. The wrong-role or wrong-set case refuses before publication, then tests the same-scope retry and its single Undo. |
| Damaged hit hidden by final mix | Held requires the actual full pre-mix paint return and baked coverage words plus the complete consumed planes. Wrong content can fail before display or encoding. |
| Legal edit has no observable effect | Admission checks 384 directed binary transitions and every fixed and reversible step in five domains. |
| Values land on a reduced-precision grid | The held draw independently discriminates binary16, 0.01 and 0.005 rounding for each float class. Cross-tile near-zero marks expose flushing. |
| Arithmetic passes tolerance | Each lossy stage has its own declared bound and near-band cases. Errors wholly inside those bounds, including zero-sign distinctions lost in U16, earn no credit. |
| Missing side, seam, endpoint, block or limit | Fixed steps run in both directions at both starting endpoints plus the one-texel stop. The gutter tests include 8 px reach, the adjacent outside column, fixed numeric endpoints and both seam sides. |
| Declared or logged bytes stand in for consumed bytes | Held records the actual guest, cache, native compositor, viewport texture, bake, writer and reader operands. |
| Guard ignores one identity or displayed value | Held substitutes sink, stage, branch, target, backend, format, tile and channel independently. The wrong-scope case must fail before any observable change. |
| Wrong sink, route or missing positive run | V, B and E run separately. Each first restore delivery and observed warm read belongs to that sink. |
| Payload agrees with wrong file or canonical field | Closed PNG layout and chunk policy, bit depth, dimensions, transfer role, file names, exact reimport bindings, and decoded pixels. |
| Operation or route absent from the row | Operations enumerate the two guest entry kinds, surface hit extension and graph outputs. CPU bake, viewport, native exporter, reader and history remain host actions. |
| Oracle or receipts outside the reviewed line | The row carries the equations, geometry, draw, admissibility, walker, receipt and file profile inline. |
| No exact joint witness | This report records the exact seed, values and order of a jointly admitted witness. The scratch log records the other seven. |
| Ambiguous behavior, comparison stage or units | Fixed origin and texel-centre mapping, U16 formulas, signed millimetre scale, viewport packing and exact PNG/reimport domains define the comparison. |
| Oracle cannot separate wrong algorithm | Binary mask, clamp, one-chart paint, reciprocal invalidation, near-chart repeat and reflection, wrong restore and written-file mutations all fail independently. Other chart and stroke types remain outside this proof. |

[MX1 failure-class source](../MX1-finding-classes.md)

### Validation and proof owed

Built the dependency-free probe from `~/.cache/p15-1213` with `cargo +stable build --release -j 3 --offline`. Ran `target/release/p15-texturecraft reference witness-files verification-final/replay.tsv`, then `target/release/p15-texturecraft replay verification-final/replay.tsv records-replay`, and ran the same binary for each fault. Clippy passed with warnings denied. The probe uses no app checkout or third-party dependencies.

From `plugins-home`, ran the prebuilt `xtask joins docs <scratch-joins>`. It exited 0. The TSV still has the study’s 100 rows and only TG174 differs. The joins report changed only TC-08, TC-19 and TC-23 seam totals. The computed hash was `cccb6bbe55ddc9c8`. `xtask joins docs --gates texturecraft <scratch-joins>` failed for both missing review files and passed with two scratch stand-ins, which were deleted. `xtask seams <scratch-joins> ..` verified 780 seams. [Validator diff](/home/ash/.cache/p15-1213/verification/joins.diff) · [Missing-review check](/home/ash/.cache/p15-1213/verification/gates-without.log) · [Scratch gate check](/home/ash/.cache/p15-1213/verification/gates-with.log)

Proof owed at the current hash includes RB52 and RB53, the native guest adapter, live receipt substitutions, observed warm source reuse and actual viewport, flatten, PNG writer and reimport executions. The scratch run settles numerical feasibility and the named counterexamples in its model. Cross-GPU comparison, project archive round trips, unequal tile sizes, normal channels, general seam topology, subtexel path filtering and exact resize replay remain uncredited.
