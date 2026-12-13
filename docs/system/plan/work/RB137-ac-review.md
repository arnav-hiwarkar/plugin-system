# RB137 · AniCraft AC116 Round 6 recomputation

**13 December 2026 UTC.** I read the AC116 row before the committed Round 6 report. The joins hash command printed `35da3956aac887f6`, matching both AC-T1 gate entries. I used only `docs/system/plan/work/P13-anicraft-gates/report.md` for Round 6; I did not open the writer scratch directory.

## Replay

**Measured.** I copied RB128's dependency-free SHA-256, stream-ID and `mix32`/anchor-pair probe into `~/.cache/rb137-1213/`, then extended it with the Round 6 counter generator and draw order from report lines 113–119. Reused pieces were those SHA-256, stream-ID and anchor-pair functions, plus RB128's restoration-seed, fixture-count and clamp checks. The new candidate generator decoded the listed fps values to binary32 and checked all printed draw values for candidates 6479 and 8843 against the report. Source hashes: `src/main.rs` `e4ce0b21fdc5c4fcd11fc07f97895570684a5bbc1c5c90d30b8db5b1201ac844`; reused `src/prior.rs` `ee5d9902f84025b43b48ac289a0bcbb1e837c260659d653d7e22a8712da03e0d`.

The two candidate records reproduce their key timings, amplitudes, rates, variations, placement seeds, stream IDs, walk and third values, Fisher–Yates order, length and barrier. Their reported admission counts also match the candidate sequence: 6479 − 1213 + 1 = 5267; 8843 − 6479 = 2364. This checks the counts implied by the specified advance-after-every-candidate rule; I did not rerun the complete admission predicate for every rejected candidate.

The committed report explicitly keeps fixed clock, APNG, identity and history controls outside admission (line 121); the row also identifies the 40.96 fps tie pair as fixed and outside admission. These controls are separate from the replayed draws.

Probe command:

```sh
TMPDIR=/home/ash/.cache/rb137-1213/tmp \
CARGO_TARGET_DIR=/home/ash/.cache/rb137-1213/target \
cargo run --manifest-path /home/ash/.cache/rb137-1213/Cargo.toml --offline -j 3
```

Output, SHA-256 `951955be97c37460722f0249b7e673e13329717a66477c843ac99f955a2148c1`:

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
Round 6 generator replay candidate 6479: candidate=6479 k1=8 k2=14 amplitudes=8.175198,3.821271,10.356191 fps=22.0 rate=6700 variation=402 placement=0x6137c3e96be89f75 stream=0xbe1233f0 walk=9.629594,5.434591,1,QuadIn,4130,718,2.784704,3.633932,37.0,2.700971 third=4.320650,10.764536,3,CubicIn,12106,415,-1.265071,1.112421,38.0,-3.406166 order=[6, 3, 8, 5, 4, 1, 2, 0, 7] length=18 barrier=4
Round 6 generator replay candidate 8843: candidate=8843 k1=9 k2=17 amplitudes=3.356902,10.355321,2.996406 fps=52.0 rate=5955 variation=553 placement=0xd8a5a6ac67f34fd9 stream=0x66908a16 walk=2.532600,7.803537,-1,QuadInOut,3055,388,-2.255220,2.593150,34.0,1.443808 third=10.867777,6.088988,1,QuadOut,12132,74,3.606244,3.987795,46.0,-2.695714 order=[2, 6, 4, 8, 0, 3, 5, 1, 7] length=21 barrier=11
admission counters implied by candidate sequence: draw1=5267, draw2=2364; candidates advance after every attempt
Round 5 no-advance-after-admission counterexample: second draw repeats candidate 6479; expected 8843; transcript match=FAIL
8843 sensitivity-filter control: report states former whole-frame-hold threshold would discard it (0.00001217 units); Round 6 keeps it as draw 2
```

## Prior figures and counterexample

The RB128 checks reproduce from the row: stream IDs at v = 0, 7, 999 and 1,000; D(3,0) and D(3,1); the 881-fixture total; and the clamp's first failure at v = 1,000, frame 9, anchor 0. The printed Round 5 controls still miss that clamp. The Round 6 draw stream IDs also match the report's `0xbe1233f0` and `0x66908a16`.

**Falsifiable counterexample.** With the Round 5 no-advance-after-admission rule, the second draw reuses candidate 6479 and fails the report's second candidate 8843. The probe asserts the repeated generated record differs from the expected second record. The alternate old sensitivity filter also conflicts with the transcript: report line 109 says it would discard 8843 for a 0.00001217-unit whole-frame-hold difference, while Round 6 admits it as draw 2.

## Limits

I did not independently run the full geometric admission predicate over the 7,630 candidates preceding these two draws. The admission counts are checked by the reported counter progression, and the two accepted candidates' full drawn fields are regenerated and matched. I also did not recompute the reported per-frame tick and step arrays, the other six draws, the fixed control suites, or any AniCraft guest, runner, renderer, exporter or runtime behavior. Those are limits of this bounded recomputation.

Verdict AC116: accept 35da3956aac887f6
