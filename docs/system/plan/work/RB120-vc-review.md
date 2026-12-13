# RB120 · VectorCraft VC010 round 7 recomputation review

Measured 13 December 2026 UTC. From `plugins-home`, `tools/xtask/target/debug/xtask joins docs --hash vectorcraft VC010 docs/system/plan/work/P10-vectorcraft-gates` printed `9f2c1bdbb785a370`, matching the gate manifest. I used the proposed row at `docs/system/plan/work/P10-vectorcraft-gates/vectorcraft.tsv:11` and the report's Round 7 section only.

## Recomputed

I wrote a dependency-free Rust probe from the row and Round 7 report at `/home/ash/.cache/rb120-1213/probe`. It independently reproduced the storage cross-product count: 6 prestates × 3 compound slots × 5 start slots × 5 vertices = 450 transitions, with 60 distinct `(prestate, vertex, incident edge)` witnesses and 900 transition-edge checks. The modeled final-slot outgoing-edge omission is caught when the final slot is present. Removing that slot makes it undetectable, as required by the falsifiable test.

The writer plate enumeration produced 4,960 x ties and 3,008 y ties, with each tie and its two adjacent f64 values: 23,904 scalar values. The row's vertex layout has 14,880 vertices and cycles through 9,024 y values. At the named RB99 counterexample, ties-to-even produces `8.312` for `8.3125`, while the half-up mutant produces `8.313`.

For draw 4, the report's binary64 sequence gives `P1.x = 164.03000000000000114`, `P2.x = 112.37000000000000455`, and `P3.x = 165.02999999999997272`. Thus `floor(100·hi.x) = 16502`; with lower bound 3906 and the printed RNG value, the origin is 6389, or 63.89 pt. Replaying the round 6 upper bound as 165.03 gives 16503 and origin 4191, or 41.91 pt. The probe also ran the report's xorshift draw generator through attempts 1 and 2: the origins were (52.51, 8.99) pt and (51.37, 139.11) pt, matching the report's origin table.

## Probe command and output

```text
cd /home/ash/.cache/rb120-1213/probe
TMPDIR=/home/ash/.cache/rb120-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb120-1213/target cargo build -j 3 --offline
/home/ash/.cache/rb120-1213/target/debug/rb120-probe
/home/ash/.cache/rb120-1213/target/debug/rb120-probe --drop-final-slot
```

Build succeeded offline. The normal run exited 0; the ablation exited 1.

```text
storage row: transitions=450, unique witnesses=60, edge checks=900, weakest clearance=not independently recalculated
final stored anchor outgoing-edge mutant: caught_by_row=true, caught_after_removing_final_slot=false
writer enumeration: x ties=4960, y ties=3008, tie/neighbour scalar values=23904, vertices=14880, plate formatter check=true
RB99 tie: 8.3125 -> expected 8.312; half-up mutant -> 8.313
draw 4 round 7 binary64: P1=164.03000000000000114, P2=112.37000000000000455, P3=165.02999999999997272, floor(100*hi.x)=16502, span=12597, next mod span=2483, origin=6389 => 63.89 pt
held generator independent second draw: attempt 1 origin=(52.51,8.99) pt, attempt 2 origin=(51.37,139.11) pt
draw 4 round 6 literal: floor(100*165.03)=16503, origin=4191 => 41.91 pt
```

The ablation run reported 300 transitions and `caught_by_row=false`, then exited 1. Its complete output is in `/home/ash/.cache/rb120-1213/probe-drop-final-slot.log`.

Probe source SHA-256: `6526d27a2f0c6117c9503d8d6275835053fe287be58f8824facda5c8f0ce38a9` (`src/main.rs`). Normal output SHA-256: `abe3650ba254a8a4960f975313f70991344ad0cd47307b84397eebb423a62aff`.

## Limits

The storage probe checks the row's cross-product and a modeled final-slot fault; it does not recompute the geometric witness predicates or the reported weakest clearance of 0.002674037 pt. The tie probe enumerates the plate and checks the named rounding example with Rust formatting; it does not execute the pinned VectorCraft formatter at revision `98524ed58d7e`. I did not replay the full admission walk or the other six admitted draws, nor run VectorCraft, usvg, file save/reopen, history or receipt observers. These are unchecked, not observed mismatches.

Verdict VC010: accept 9f2c1bdbb785a370
