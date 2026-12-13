# RB151 · DK001 recomputation

2026-12-13 22:07 UTC. This is a bounded recomputation of the committed DK001 row and report. The row hash from `xtask joins docs --hash deckcraft DK001 docs/system/plan/work/P21-deckcraft-gates` is `55718c645912c780`.

## Reproduced

The C1 fixture is at p=0. Its two target leaves have binary64 point boxes from the report’s local-box equations: ID 13 starts at `[6.0, 0.0, 32.0, 4.0]`; ID 15 starts at `[26.0, 0.0, 32.0, 4.0]`. Their composed slide boxes are `[12.0, 12.0, 64.0, 8.0]` and `[28.0, 36.0, 64.0, 8.0]`. Aligning to T1 moves their slide left edges by +28 pt and +12 pt. The owner-local x deltas are +14 pt and −6 pt, so both leaf boxes end at `[20.0, 0.0, 32.0, 4.0]`; their slide boxes end at `[40.0, 12.0, 64.0, 8.0]` and `[40.0, 36.0, 64.0, 8.0]`. The report’s invariant sibling boxes also recompute to `[2.0,24.0,6.0,4.0]` and `[136.0,28.0,6.0,4.0]`. DeckCraft’s pinned geometry module states that document positions are `f64` points (`crates/geom/src/lib.rs:3-5` at `720c81d951b5`).

The report’s full P×T×M×L product has 96 states. It covers 24 P/T, 16 P/M, 16 P/L, 6 T/M, 6 T/L and 4 M/L level pairs: 72 distinct pair combinations. Its directed edit schedule also recomputes: T has 3 edges × 2 directions × 2 M × 2 L = 24; M has 2 directions × 3 T × 2 L = 12; L has 2 directions × 3 T × 2 M = 12. Total: 48 directed edits per P and 384 across the eight P values.

Hard counterexample, using draw 0 at p=8: the row’s T×M product contains all six pairs, including `(T2, M1)`. Remove varying level T2 and only four T×M pairs remain; `(T2, M1)` is absent. The executable predicate passes for the written support and fails for that mutation.

The dependency-free probe reproduced each printed field of all eight report draws from the zero demo nonce, seed `d600014720c81d95`, and attempt 0. Draw 0 and draw 1 record SHA-256 values also match the report: `42fc613b…acfcaa` and `c33a0ffc…3bcdbf0`. The probe source SHA-256 is `0c8e0adada5d736d2b175f196e83a1ed0cb66a807f39ce54c47aa628e0dea7f1`.

Probe command (run from `plugins-home`; target and temporary directory are under the allowed cache path):

```sh
TMPDIR=/home/ash/.cache/rb151-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb151-1213/target cargo run --manifest-path /home/ash/.cache/rb151-1213/Cargo.toml --offline -j 3 --release
```

Probe output:

```text
shape-box unit=IEEE-754-binary64 pt; local [x,y,w,h]
before T0 p=0 ID13=[6.0, 0.0, 32.0, 4.0] slide=[12.0,12.0,64.0,8.0]
before T0 p=0 ID15=[26.0, 0.0, 32.0, 4.0] slide=[28.0,36.0,64.0,8.0]
command T0->T1 p=0 dx-slide=(28.0,12.0) local-dx=(14.0,-6.0)
after  T1 p=0 ID13=[20.0, 0.0, 32.0, 4.0] slide=[40.0,12.0,64.0,8.0]
after  T1 p=0 ID15=[20.0, 0.0, 32.0, 4.0] slide=[40.0,36.0,64.0,8.0]
invariants ID14=[1.0,6.0,3.0,2.0]=>slide=[2.0,24.0,6.0,4.0]; ID16=[1.0,6.0,3.0,2.0]=>slide=[136.0,28.0,6.0,4.0]
full_product states=96 pair_counts P/T=24 P/M=16 P/L=16 T/M=6 T/L=6 M/L=4 total_pairs=72
directed_edges_per_p T=24 M=12 L=12 total=48 all_p_total=384
replay draw0 seed=d600014720c81d95 i=0 attempt=0 a=3dfef44606e74c0c b=3203c1459665ad19 p=8 A0=20 B0=36 T1=48 T2=72 order=LMT
hard_counterexample draw0 p=8 intact_TxM_pairs=6 has(T2,M1)=true; omit=T2 pairs=4 has(T2,M1)=false
falsifiable_test row_as_written=PASS remove_T2=FAIL
draw_replay_all seed=d600014720c81d95 nonce=0000000000000000
0|0|3dfef44606e74c0c|3203c1459665ad19|8|20|36|48|72|LMT
1|0|470e8e7adbfa8405|4f303d7e15a74ac3|10|22|38|50|74|LMT
2|0|641b892e9edbee81|1e7c3cf646278a2b|2|14|30|42|66|LMT
3|0|24834dbbe1863446|2a1e1a5448bafe1a|12|24|40|52|76|MLT
4|0|7a96f32e0d1fef10|ff1a335f45f30952|0|12|28|40|64|MLT
5|0|22f1c8e6a3e7fa20|ce415352cd357515|0|12|28|40|64|LMT
6|0|9cf233689a297246|48fc8fd6fedbf070|12|24|40|52|76|MLT
7|0|3c390d116fb5fe9b|3dfea393f4023c02|6|18|34|46|70|MLT
```

## Limits

This probe recomputes the two target leaf records and the stated invariant siblings from the report’s affine equations. It does not run DeckCraft, decode native ZIP/JSON or PNG artifacts, or independently derive raw group-refit records from the pinned app implementation. The report marks those native artifacts and live X69 observations unverified. I did not recheck the full 24-mutant suite, conversion plates, or show-delivery observations; those are outside this recomputation.

Verdict DK001: accept 55718c645912c780
