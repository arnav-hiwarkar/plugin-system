# AR2 · P5 gate method review

13 December 2026, 21:00 UTC. Reviewed plugins-home at `90335b6`. README and ledger line numbers refer to that snapshot.

**Reject.** The validator can accept two recomputation reviews even where a correctness review would reject the row. I reproduced that on a scratch copy of an installed row and on a previously rejected row. Each of the three rows that passes at P5 does have a correctness review or a substantive source check alongside its recomputation. TG174 still violates amended X70's admission rule.

## Every manifest

Five manifests contain 12 gate entries naming five rows. Three manifests pass, covering four gate entries. The remaining two contain draft rows with no delivered CV26 or CV27 verdict at this snapshot.

| Manifest and row | Entries | Current row hash | Reviews and outcome |
|---|---:|---|---|
| [SoundCraft SC038](../gates/soundcraft.tsv#L2) | 1 | `ad79817586c4d2b6` | Pass. RB48 recomputes the header cases against the writer. RB49 checks the native reader, earlier closures and counterexamples. [RB48:17](RB48-sc-review.md#L17), [RB49:28](RB49-sc-review.md#L28), [RB49:73](RB49-sc-review.md#L73) |
| [MaterialCraft MN112](../gates/materialcraft.tsv#L2) | 2 | `ce17b55c2be46448` | Pass. RB91 looks for wrong implementations outside declared residuals. RB92 recomputes a subset and states its limits. [RB91:3](RB91-mc-review.md#L3), [RB92:53](RB92-mc-review.md#L53) |
| [TextureCraft TG174](../gates/texturecraft.tsv#L2) | 1 | `68afe32bc9dc5a7c` | Pass. RB105 checks the endpoint and history schedule, replay and admission. RB106 performs bounded recomputation. [RB105:27](RB105-tc-review.md#L27), [RB105:38](RB105-tc-review.md#L38), [RB106:37](RB106-tc-review.md#L37) |
| [EffectCraft AE029](../gates/effectcraft.tsv#L2) | 4 | `1ec24ce3855d8b69` | Fail. CV26 and CV27 were absent. |
| [FilmCraft PR071](../gates/filmcraft.tsv#L2) | 4 | `872123ef68256186` | Fail. CV26 and CV27 were absent. |

I ran `xtask joins docs --hash <study> <row> docs/system/plan/joins` and `xtask joins docs --gates <study> docs/system/plan/joins` for each of the five studies. The base joins and products commands exited 0. The seam command printed `seams 780 verified`.

## Two scoped accepts are sufficient

The brief directs a recomputation reviewer to accept when checked figures reproduce and the reviewer finds no error, replay gap or feasibility problem. It allows limits on what was checked. The verifier checks distinct filenames and one exact, current-hash verdict per file. Its code has no input for review role or finding disposition. It hashes the join line, so the verdict stays valid when a cited report or probe disappears or changes. X66 places the oracle, draw and receipt clauses inline to bind their text. X67–X69 add observations and controls, X70 adds closure rules and X71 adds history and interacting axes. The validator does not execute those obligations or apply them to the reviews. [joins README:41](../joins/README.md#L41), [LEDGER:575–580](../LEDGER.md#L575), [LEDGER:579](../LEDGER.md#L579), [LEDGER:580](../LEDGER.md#L580), [joins.rs:666](../../../../tools/xtask/src/joins.rs#L666), [joins.rs:824](../../../../tools/xtask/src/joins.rs#L824)

**Measured.** I used the existing xtask binary with the repository's `docs` as input and a copy of the joins, gates and named reviews under `~/.cache/ar2-1213/fixture/docs/system/plan/`. The TG174 scratch review recomputes sequence counts only. Enumerate distinct ordered pairs among the ten endpoints −2 through 7 px (90 pairs) or the six history classes (30 pairs). Multiply each by 2 directions × 6 states × 3 sinks × 8 draws. The command below printed `endpoint_pairs=90 sequences=25920` and `history_pairs=30 sequences=8640`, matching the report. No draw was generated for this recomputation.

```sh
cd ~/.cache/ar2-1213/probe
TMPDIR="$HOME/.cache/ar2-1213/tmp" CARGO_TARGET_DIR="$HOME/.cache/ar2-1213/target" cargo run --offline -j 3 --quiet
```

Probe source SHA-256 `afac164d5a8171caf03e49ded5998fff82a9eb1ea7d1d59ae38a051c83fbca90`. Counts output SHA-256 `92d76e65ab1368c0a162cb6f1b5f127459bf7178c71a47cd277416539750b143`. [Report:103](P15-texturecraft-gates/report.md#L103)

Replay from plugins-home with `tools/xtask/target/debug/xtask joins docs --gates <study> ~/.cache/ar2-1213/fixture/docs/system/plan/joins`. For the two-review control, replace RB105 in the copied TC-S1 manifest with a scratch file recording the arithmetic above and an exact verdict line `Verdict TG174: accept 68afe32bc9dc5a7c`. Retain RB106's real review. For the earlier SC038 control, replace only that join line with the SC038 line from `17ea9f0:docs/system/plan/work/P09-soundcraft-gates/soundcraft.tsv`. Name RB21 and RB22 for `SO1/SC-R1` at `c43687adfc16cbe6`. Replace RB21 with a scratch review that recomputes only 8,365 + 1,243 = 9,608 raw frames and 1,243 − 1,024 = 219 frames of trim in the second block, then accepts the exact historical hash. The AR2 verdict lines are test fixtures.

| Scratch change | Exit | Deciding output |
|---|---:|---|
| TG174 original RB105 + RB106 | 0 | `TC-S1 1` |
| TG174 RB106 named twice | 1 | `needs at least two distinct reviews in work/` |
| TG174 count recomputation + RB106 | 0 | `TC-S1 1` |
| TG174 changed comparison text with old manifest hash | 1 | `stale hash for TG174` |
| TG174 new manifest hash `ed5085d34d24634b` with old review verdicts | 1 | Both reviews `do not accept ed5085d34d24634b` |
| SC038 round 2 with RB21 rejecting and RB22 accepting | 1 | `review RB21-sc-review.md does not accept c43687adfc16cbe6` |
| SC038 round 2 trim recomputation + RB22 | 0 | `SO1/SC-R1 1` |
| MN112 with MG2 removed and MG1 retained | 0 | `MG1/MC-R1 1` |

`validator.log` in the scratch root has SHA-256 `19cfea6fcca982a6aa97b59ecdfa5a8d0ef489e068ea96a8ff394546c4d0f82c` for the first seven results.

**Falsifier.** The two recomputation controls pass deterministically for these files, so the document gate's pass probability is 1. A validator enforcing both roles should reject those two controls while still rejecting a duplicate name, a stale manifest hash and an old verdict under a fresh manifest hash. The historical SC038 row admitted a wrong guest which emitted same-sign zero for normal outputs with `abs(R) ≤ η/2`, with `η = 2⁻⁴⁰` full scale. The old acceptance interval `[f32(R−η), f32(R+η)]` contains zero for every such output, so every admitted draw passes that comparison. RB21 measured 1,527 changed normal samples per channel in fixed case C1 without failing it. That is a historical counterexample from before X70 and X71. The installed SC038 round 6 requires exact output words and closes this fault. This review produced no new host pass-probability estimate for the three current rows. [RB21:18](RB21-sc-review.md#L18), [RB22:39](RB22-sc-review.md#L39), [Installed SC038:2](../joins/soundcraft.tsv#L2)

## What the P5 page can claim

**TG174 admission.** The installed row says admission is reference-only and also requires a greater-than-two-code change when each float class is rounded to binary16, 0.01 or 0.005. This tests named faults inside admission, which amended X70(7) bars. RB105 measured rejection of 23.9% of 200,000 unconditioned attempts in a stored-word model and reproduced the rejection of the first attempt for seed ending `5036`. RB105 found that the tested rounding faults were already covered by other controls. It did not check whether the first attempt for `5036` passes the remaining admission steps. The comparison suite, record hash and acceptance probabilities after removing the filter therefore still need replay. The arithmetic recomputation above checks the schedule counts, which are independent of the admitted values. [Installed TG174:95](../joins/texturecraft.tsv#L95), [Round 4 report:73](P15-texturecraft-gates/report.md#L73), [RB105:38](RB105-tc-review.md#L38), [RB105:58](RB105-tc-review.md#L58)

**Replay.** The P5 ledger reports 14 reports citing probes kept only under `~/.cache`. I did not retally that count. TG174 round 4 has a generator specification and all eight admitted records in the repository, but the cited executable model and control logs live in scratch. A source digest identifies a probe if the bytes are available. It cannot reconstruct them. RB96 shows the practical failure in PD034: the two checked seeds reproduced with the scratch generator, while the report gave only the seeds and one example. [LEDGER, RB96](../LEDGER.md#L382), [TG174 report:41](P15-texturecraft-gates/report.md#L41), [TG174 report:103](P15-texturecraft-gates/report.md#L103), [RB96:101](RB96-pd-review.md#L101)

**Convergence.** CT1 counted 120 verdict lines in 86 files, 19 accepts and one row out of 12 with two accepts on the same hash at its snapshot. MN112 and TG174 have since joined SC038. The patch history shows repeated findings and split verdicts. It supplies no measured closure rate for X70 and X71 or pass probability for a host. None of the three current rows has an app run in its accepting evidence. [CT1](CT1-convergence-tracker.md#counting-checks-and-totals), [CT1 checkpoint](../LEDGER.md#L832), [MN112 install](../LEDGER.md#L858), [TG174 install](../LEDGER.md#L867)

Verdict P5-AR2: reject

1. **README lines 26–34.** Replace the review and completeness wording with “The validator requires two distinct files with exact accepting verdicts for the current row hash. It checks neither review scope nor a complete list of gates. A listed row can still pass after one of its gate entries is removed. Before installing a row, require one independent correctness acceptance and one independent recomputation acceptance of the same revision. Correctness acceptance covers the oracle, feasibility, applicable X70 and X71 closures and declared residuals. Recomputation acceptance lists figures checked and replay limits. Record each review's role and require both roles in `--gates`. Read both reviews for their actual scope and resolve every blocking correctness finding on that revision before installation.” Evidence is `joins.rs:666–707` and the two recomputation controls, old-hash controls and MG2 omission above. Mirror the rule in `joins/README.md:41`.
2. **README line 37, TG174.** Replace the parenthetical claim that the rounding condition “changes no outcome” with “RB105 and RB106 accept this document revision. It still conditions draw admission on reduced-precision faults in breach of amended X70(7). RB105 measured 23.9% rejection in its stored-word model, including the first attempt for recorded draw 6. Remove that condition from admission and keep the rounding comparisons as fixed or unconditioned controls. Regenerate the admitted records and seek both reviews of the resulting hash before crediting X70 compliance.” Evidence is `joins/texturecraft.tsv:95`, `P15-texturecraft-gates/report.md:73–87` and `RB105-tc-review.md:38–45`.
3. **README lines 242–252.** Replace the current-status and evidence claims with “At P5, three rows pass the document validator. PR071 and AE029 round 16 await the CV26 and CV27 verdicts at this snapshot. No host delivery gate has passed. CT1 counted 120 verdict lines in 86 files, with 19 accepts and a single matching accepting pair at its earlier snapshot. The split decisions show why a correctness review is required alongside recomputation. Evidence tied to a scratch probe is local. Give quantitative credit only to checks replayable from the repository, with the generator, ordered admission rules, all admitted values and the exact probe or an executable equivalent. Bind the replay artifact's digest to the reviewed row. Keep the other figures provisional.” Evidence is `CT1-convergence-tracker.md` under “Counting checks and totals”, `LEDGER.md:382,832,858,864,867` and the manifest audit above. Preserve the existing RN2/RN2r counts and their qualifications when replacing the status wording.
