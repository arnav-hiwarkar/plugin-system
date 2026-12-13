# RB200 · NC095 round 2 recomputation

The installed joins command prints `63d56d1de2f7f190`. Diffing `docs/system/plan/joins/notecraft.tsv` against the study copy shows one changed record, NC095; the record keeps its ID and 12 columns. The round 2 report is `docs/system/plan/work/P22-notecraft-gates/report.md`. I did not read writer scratch.

## Recomputed

A dependency-free Rust probe under `/home/ash/.cache/rb200-1213/` ran with `TMPDIR=/home/ash/.cache/rb200-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb200-1213/target cargo run --offline -j 3`. Probe source SHA-256: `86dfe7afa3738f7d0a8a1258048a63935d80a2483a0d7d58b2c0c4f968a68268`.

The probe applies the report's SplitMix64 add, xor shifts and wrapping multipliers to each reported 64-bit seed. It prints each seed and mixed word before admission. All eight reported attempts reproduce their Z, AB/BA choice and A/B days, and each passes all 36 directed single-coordinate comparisons over `{0,4,5}²` for changed body and keep snippet. The first two draws replay end to end through all 13 W states:

| Draw | Mixed word | Z | Order | Days A,B | Initial P SHA-256 | 13-state stream SHA-256 |
|---:|---|---|---|---|---|---|
| 1 | `d1f32724600ca100` | `600ca100` | AB | 45 | `c42e11ae130f0025ce46c464fb3aec91972fc3a608765c71346f36cf445f3416` | `02229a75e5fca534f28fbd83fa1f4542522e0cfac197048fe25985fe0f5fba9b` |
| 2 | `c1f9d2f36c586c8c` | `6c586c8c` | BA | 54 | `e3d5cc6a994a40237a02775b9470cc3cdf0450867084c3e2f6d658180d2bafea` | `00742728e53bebefe193ac7cf72a9ce624a685efb0ef4171f76206a5da822def` |

Both initial P hashes and replay stream hashes match the report. Draw 1's initial task fingerprints also match: Alpha `35e84d45a8cd67b8`, Beta `470b89a4ea7624a4`. The fixed fixture is reported as unchanged in round 2; its five initial file hashes are listed in report §4. I did not independently regenerate the other four fixed-fixture files.

Round 2 additions reproduce arithmetically:

- **T:** 2 task positions × 2 days × 3 companion levels = 12 starts; T1 and T2 on separate clones gives 24 runs. Each run has two inputs plus Undo, Redo, Undo, for 120 compared commands. T1 Undo/Redo/Undo yields open task with `!` at index 1, both edits at index 2, then index 1. T2 yields checked task without `!` at index 1, both edits at index 2, then index 1. These outcomes agree with the row's declared stack order and pinned `app.rs:11413–11424,11504–11515` behavior. The source identifies typing steps separately from edits and has an explicit own-step path at `app.rs:5393–5400,11465–11470`.
- **S:** `8 × (13 × 64 − 32) = 6,400` scoped calls. This matches the report's eight additional W walks and the 32 omitted settled calls per walk at step 10.
- **D:** 2 tasks × 3 companion levels × 2 offsets = 12 runs. At the pinned `followup.rs:59–60` day calculation, `2027-01-04T20:00:00Z + 19,800s` falls on 2027-01-05; `2027-01-05T02:00:00Z − 18,000s` falls on 2027-01-04. Startup sets the local offset at `apps/notecraft/src/main.rs:241–244`.

The new-host ablations in report §5 are consistent with their declared fault axes: FrameStep and MergeNext fail T and pass when T is removed; LengthKey fails S and passes without S; UtcDay fails D and passes without D; CaretLost fails W/H/S/T and passes when the caret comparison is removed. The report gives each as 8/8. I checked the six unchanged RB163 single-clause escape counts against its round 1 result: `[8,16,32,72,8,8]` for W,V,L,G,H,N. I did not rerun the historical 36-fault model or independently recalculate that ablation matrix.

## Limits

This recomputation did not execute NoteCraft, the Wasm guest, app history, filesystem writer, search cache, trusted observations or concurrency schedules. It does not establish feasibility or correctness of those runtime checks. I also did not regenerate the four non-P fixed fixture files or rerun the old fault-ablation model. Within the checked values, I found no mismatch, unreplayable draw or infeasible case.

Verdict NC095: accept 63d56d1de2f7f190
