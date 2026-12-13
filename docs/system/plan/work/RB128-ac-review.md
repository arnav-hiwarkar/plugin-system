# RB128 · AniCraft AC116 round 6 recomputation

**RB128, 13 December 2026 UTC.** Bounded recomputation from the AC116 row and `report.md`. I read the row and recorded initial findings before opening the report. The joined hash command printed `35da3956aac887f6`, matching both AC-T1 entries in `gates-anicraft.tsv`.

## Figures recomputed

**Measured.** My dependency-free Rust probe independently implements SHA-256, the row's stream-ID packing, `mix32`, and the stated axis coordinates. The command below built it offline with `-j 3`; its source SHA-256 is `aded95c8e6fa182f189d02cb3f6e03665bf1e9d4961112a0af7421608eaa69f0`.

The probe reproduces the stream IDs at v = 0, 7, 999 and 1,000: `0x8d75dfdf`, `0xfe3766fd`, `0x56a20305` and `0x81add1f7`. It reproduces both restoration derivations: D(3,0) = `0x3aac1d5c9619888b` and D(3,1) = `0x144b15a70c4c7200`. Counting the row's restored-seed product gives 6 × 5 × 2 × 3 × 4 = 720 records; the zero tuple plus 160 single-bit tuple fixtures gives 881 total.

The variation sweep tests every integer from 0 through 1,000. A guest that substitutes `min(v,999)` first differs at v = 1,000. The row's case 1 runs at frame 9, where the step is 3; anchor 0 x offset is 2.151078224 units for the correct stream and 3.496680260 units for the clamped stream, a 1.345602036-unit difference. Thus the hard counterexample is frame 9, anchor 0. The Round 5 fixed variation values printed in `report.md` (0, 7, and its eight draw values) do not include 1,000, and this clamp passes that reduced sample. The probe asserts 1,001 values, so truncating the tested list to those Round 5 values fails the coverage check.

Probe command:

```sh
TMPDIR=/home/ash/.cache/rb128-1213/tmp \
CARGO_TARGET_DIR=/home/ash/.cache/rb128-1213/target \
cargo run --manifest-path /home/ash/.cache/rb128-1213/Cargo.toml -j 3 --offline
```

Output (also saved at `/home/ash/.cache/rb128-1213/output.txt`, SHA-256 `19b644b220ab629f2fc04ecd58c0e6ad467f03043c79fec9b1f601af3ca556cd`):

```text
row enumeration: 1001 values [0,1000]; reference=PASS; clamp mutant first fails at v=1000
Round 5 fixed variation controls [0, 7, 402, 45, 587, 585, 85, 665, 875, 300]; clamp mutant mismatches=0
v=0 stream=0x8d75dfdf anchor0_offset=(2.762986183,-4.339006424)
v=7 stream=0xfe3766fd anchor0_offset=(-4.820235252,1.832117081)
v=999 stream=0x56a20305 anchor0_offset=(3.496680260,0.189121246)
v=1000 stream=0x81add1f7 anchor0_offset=(2.151078224,-1.794761658)
D(3,0)=0x3aac1d5c9619888b
D(3,1)=0x144b15a70c4c7200
restoration fixture count: 6×5×2×3×4 + 161 = 881
```

## Report replay limit

**Finding: the Round 6 draws cannot be replayed from the specified report.** At the time checked, `/home/ash/.cache/p13f-1213/report.md` begins “Round 5 is current” and its replay section is Round 5 (P13e). It contains no Round 6 generator, no Round 6 admission details and no Round 6 admitted values. Therefore I could not recompute two of the eight requested Round 6 draws from `report.md`. The row's 881-fixture count is arithmetically reproducible, but the report does not provide the claimed Round 6 evidence needed to replay those draws.

**Limits.** I did not run an AniCraft guest, runner, renderer or exporter. I did not verify pixel tolerances or runtime restoration behavior. I checked only the row's stream IDs, variation discriminator, restoration seeds, and fixture count. These unverified areas are limits; the verdict below is based on the missing Round 6 replay evidence.

Verdict AC116: reject 35da3956aac887f6
