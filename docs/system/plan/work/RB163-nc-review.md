# RB163 · NC095 recomputation

Reviewed the NC095 row at `docs/system/plan/work/P22-notecraft-gates/notecraft.tsv:62` and the committed `report.md` sections 4 and 5. The installed joins command printed study hash `1ef437d5f4ab2d86`. I did not read writer scratch. The independent probe and generated fixture files are under `/home/ash/.cache/rb163-1213/`.

## Recomputed values

The dependency-free Rust probe used SplitMix64 exactly as section 4 specifies: one wrapping add, the two xor/multiply rounds, and final xor shift. It printed the mixed generator word before evaluating each draw. All eight listed words map to the reported Z, order and A/B days. Each admitted all 36 directed single-coordinate comparisons on the nine `{0,4,5}²` states, with both the full page bytes and keep snippet changed. In particular, the first two report-only draws replay as:

| Draw | Seed | Mixed word | Z | Order | Days A,B |
|---:|---|---|---|---|---|
| 1 | `61adf5e03c9dd1e8` | `d1f32724600ca100` | `600ca100` | AB | 45 |
| 2 | `8f115a905dbe421c` | `c1f9d2f36c586c8c` | `6c586c8c` | BA | 54 |

With lowercase UTF-8 task text, including `[ ]` and excluding `- ` and LF, the first draw fingerprints are `35e84d45a8cd67b8` for Alpha and `470b89a4ea7624a4` for Beta. They match the initial fixture in section 4. After completing Alpha on day 4, its normalized fingerprint is `[x] alpha 600ca100 café (done 2027-01-04)` → `89f5fa58a8dcd005`.

The initial stored P Markdown is 238 bytes and hashes to `c42e11ae130f0025ce46c464fb3aec91972fc3a608765c71346f36cf445f3416`, matching the report’s draw 1 initial-file hash. After E(A,4), the exact expected P is 256 bytes: the `updated` value advances one controlled 10-second tick, the A anchor print and task line change, and the rest stays byte-identical. Its recomputed SHA-256 is `73641bfe071640adb147903329be9516fac58339cde08a2052afdc6510987cec`.

```markdown
---
id: pppp
title: Plan
order: 1
updated: 2027-01-06T00:00:10Z
extra: keep
anchors: aaaa@0:89f5fa58a8dcd005, bbbb@1:470b89a4ea7624a4
---

- [x] Alpha 600ca100 Café (done 2027-01-04)
- [ ] Beta 600ca100 Café

**Keep** [Twin](notecraft:/book/s/q?id=tttt)
```

The search projection is one P hit `(path P, title Plan, kind Page, no picture or ink fingerprint, empty boxes)` for `keep`; it is also one P hit for `done` after completion and empty for `done` at the all-unchecked initial state. The normalized keep snippet is exactly `plan ☐ alpha 00000000 café ☐ beta 00000000 café keep twin`; after A completes on day 4, the done snippet is `plan ☑ alpha 00000000 café (done 2027-01-04) ☐ beta 00000000 café keep twin`. These match the row’s projection and snippet recipe and the report’s conversion description. The report’s issued counts also recompute: 8 W schedules; 48 selected-task × day × other-state × single history-operation tuples; 24 one-command durable restore directions; and 64 live scoped search calls per observed state for the declared scope/query/age/request cross. X71 requires single-command exposed history operations and a full pair product or checkable factorization; the count is consistent with those declared crosses.

## Hard counterexample

The probe models a host which updates its editor buffer to the completed task but leaves the on-disk page unchanged. Without the reopened-page comparison, the editor comparison passes. With the row’s cold reopen comparison, the reopened bytes differ from the expected 256-byte file, so the host fails. This is the specified falsifiable test.

## Probe record

Command, run from `/home/ash/.cache/rb163-1213/`:

```sh
TMPDIR=/home/ash/.cache/rb163-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb163-1213/target cargo run --offline -j 3
```

It completed in under one second. Rust source SHA-256: `9ca7218805a915d949190815f9d762d9794802b773bfa3de5b13f9923c5e0f7c`.

```text
sample fingerprint Alpha: [ ] alpha 600ca100 café 35e84d45a8cd67b8
sample fingerprint Beta: [ ] beta 600ca100 café 470b89a4ea7624a4
attempt 1 seed=61adf5e03c9dd1e8 mixed=d1f32724600ca100 z=600ca100 order=AB days=45
attempt 1 admission edges=36 admitted=true
attempt 2 seed=8f115a905dbe421c mixed=c1f9d2f36c586c8c z=6c586c8c order=BA days=54
attempt 2 admission edges=36 admitted=true
attempt 3 seed=30379f1619e51365 mixed=30317c694339abb3 z=4339abb3 order=BA days=44
attempt 3 admission edges=36 admitted=true
attempt 4 seed=72c6f6f68247ab20 mixed=5a941e9e19879bc7 z=19879bc7 order=AB days=55
attempt 4 admission edges=36 admitted=true
attempt 5 seed=66fff84ff5fb1f0f mixed=9e5bb2a1ff48d8c0 z=ff48d8c0 order=BA days=44
attempt 5 admission edges=36 admitted=true
attempt 6 seed=7b1c41f86cc48c03 mixed=9a3aef2703f9ba8d z=03f9ba8d order=BA days=55
attempt 6 admission edges=36 admitted=true
attempt 7 seed=ed8f25747bf968b8 mixed=5dd3c7292c90728c z=2c90728c order=BA days=44
attempt 7 admission edges=36 admitted=true
attempt 8 seed=469724e751ccb5cd mixed=8e4daf64da34e902 z=da34e902 order=AB days=45
attempt 8 admission edges=36 admitted=true
search keep projection: P | Plan | Page | no picture/ink fingerprint | empty boxes
search keep snippet: plan ☐ alpha 00000000 café ☐ beta 00000000 café keep twin
search done snippet: plan ☑ alpha 00000000 café (done 2027-01-04) ☐ beta 00000000 café keep twin
X71 action schedules=8 target/day/other/op=48 version restores=24 live calls/state=64
buffer-only counterexample: without reopened-page comparison=PASS with reopened-page comparison=FAIL
after fingerprint Alpha: [x] alpha 600ca100 café (done 2027-01-04) 89f5fa58a8dcd005
fixture bytes before=238 after=256
```

## Limits

This was a bounded recomputation of row and report arithmetic. It did not execute the NoteCraft app, guest, filesystem writer, live search index, editor history, or trusted runner. I did not independently validate the report’s 104-state replay digests, cache provenance, race schedules, fault probabilities, or source interpretation. Those remain outside this recomputation; I found no mismatched figure among the requested values.

Verdict NC095: accept 1ef437d5f4ab2d86
