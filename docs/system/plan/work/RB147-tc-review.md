# RB147 · TG174 round 6 recomputation (TextureCraft, TC-S1)

13 December 2026 UTC, 22:22–22:26. Reviewer RB147 (bounded recomputation). Row `docs/system/plan/work/P15-texturecraft-gates/texturecraft.tsv` line 95, hash `5ba60f92180c29cc` (printed by `tools/xtask/target/debug/xtask joins docs --hash texturecraft TG174 docs/system/plan/work/P15-texturecraft-gates`). Report: the committed `report.md`, section "Round 6" (commit `188789f`). I read the row first and built the oracle from its text, then compared with the report. I read no writer scratch directory.

## Result

Every figure I checked reproduces. I found no mismatch, no draw I could not replay and no infeasible case.

| Claim | Row or report | My probe | Status |
|---|---|---|---|
| Sweep size | 16 rows × 2 directions × 3 sinks = 96 first deliveries, 1,344 dabs | 96 deliveries, 1,344 dabs (14 dabs per stroke) | reproduces |
| Sweep words, every y=40..55, both directions | coverage 32768, 65535; red 24576, 49151; Height 45056, 57343 at k=−1, 0 | same on all 32 strokes | reproduces |
| Reciprocal mates | red 49151 at x=48, 24576 at x=207 | same on all 32 strokes | reproduces |
| Gutter columns | forward x=48, 49, 200–207; reverse x=48–55, 206, 207; 10 non-zero gutter reds | same lists, 10 each | reproduces |
| New plates | 9 plates per sink, 27 sink plates, 918 dabs | 27, 918 | reproduces |
| Old net | 135 sink plates, 4,158 dabs | 135, 4,158 | reproduces |
| RB131 paired fault (zero Height on 1.0–1.45 mm while mask 0.45–0.66) | first fails at h=1.0 mm, m=0.5, (45, 37): 32768 instead of 40960 | first failure on plate m=4/8 at (45, 37): 32768 vs 40960 | reproduces |
| Same fault, row null text | h=1.25 mm, f=1, m=0.5: 32768 instead of 43008 | 32768 vs 43008 | reproduces |
| Same fault without the nine plates | passes | no failure on the 45-plate net, fixed strokes and marks, or any record stroke (8/8) | reproduces |
| Miss probability | (15/16)^8 = 0.5967 (report 0.596719474) | 0.596719474 | reproduces |
| Eight records | SHA-256 `fdab3d22…a1a2` | generator output byte-identical to the report's eight lines, SHA-256 `fdab3d222d1bf8f8d846658c51ff995b28f33d698d2f020ae298cdd89ff8a1a2` | reproduces (all 8, not 2) |
| Draw 6 decode | y=47; table of three states | e=1/2/6, forward/reverse/forward, all 18 values equal the report table | reproduces |
| Row-fault table, 32 faults | both: fails at (36, y) forward; reverse only: fails at (46, y) reverse; records passing without sweep 6,8,7,8,8,7,8,0,8,8,7,8,8,8,8,8 | identical, all 16 rows | reproduces |

The k=−1 Height word 45056 and the h=1.25 mm word 43008 both sit near the truncation step of Q. My probe computes them with separately rounded binary32 operations, as the row requires, and gets the row's values (measured).

## Hard counterexample · measured

Brush that drops every dab on y=44 px in reverse only:

- **Without the sweep it passes.** On the fixed strokes at y=47 and 63 (endpoints −2..7, both directions), the fixed control marks and every stroke geometry a record can issue on its own row (each recipe, endpoints −2..7, both directions), all eight records pass (8/8). No record row is 44 (rows 47, 45, 42, 40, 47, 47, 50, 40), no fixed stroke is on 44, and plate dabs sit on y=1+3i, which never equals 44.
- **With the sweep it fails** at (46, 44), on the reverse stroke, which is the first mismatching texel in row-major order (x=46 is k=−2, the lowest painted x of a reverse stroke). The forward strokes on y=44 pass, as they should.
- The both-direction y=44 brush fails at (36, 44) on the forward stroke (x=36 is k=−12).

Falsifiable test: the probe's reference sweep passes on the row as written (96 deliveries, all words as stated), and the same sweep fails both y=44 brushes.

## Probe

Dependency-free Rust, one file, no comments. It models the row's oracle on the paint, flat and padded planes: Q(t) as binary32 clamp, ×65535, +0.5, truncate; a = word × (1/65535 as f32); RGB Q(a·C), Height Q(0.5 + a·h/4), coverage Q(f·mask); mask 1 at even k and m at odd k; k→atlas x=48+k (k<0) or 208+k (k≥0); hits q=−12..e with k=q forward and k=−1−q reverse; black zero-Height underlay; 8 px gutters copied from x±160 with zero coverage; defaults (32768) elsewhere. It also implements the SplitMix64 generator, `index`, `level` and the shuffle exactly as the report specifies, and prints every generator word per attempt before comparing records.

- `~/.cache/rb147-1213/probe/src/main.rs` SHA-256 `1854123a2e07d77de424cd076412e85892738f09402cf3b4d40115bf39f735ef`
- `~/.cache/rb147-1213/probe/Cargo.toml` SHA-256 `f4d18200e50ccba949f76cf239f798dc65015fb899f0c8530753e71f0495419b`
- Output `~/.cache/rb147-1213/out.txt` SHA-256 `c4bffa234c4e6c01d33f126a444d5bb9675b3b99223a3e7e57314f83edf0eae0`
- `records.txt` is the eight lines copied from report.md Round 6; `records-generated.txt` is the probe's output. Both hash to `fdab3d22…a1a2`; `cmp` reports them identical.
- rustc 1.99.1, x86_64 Linux. Run time 15.6 s.

```sh
cd ~/.cache/rb147-1213
TMPDIR=$HOME/.cache/rb147-1213/tmp CARGO_TARGET_DIR=$HOME/.cache/rb147-1213/target cargo build --release --offline -j 3 --manifest-path probe/Cargo.toml
./target/release/rb147 records.txt > out.txt
cmp records-generated.txt records.txt
```

Output excerpt (sweep table rows 44 only; all 32 rows are identical apart from y and direction; full output in `out.txt`):

```text
44	forward	14	32768,65535	24576,49151	45056,57343	49151,24576	10	[48, 49, 200, 201, 202, 203, 204, 205, 206, 207]
44	reverse	14	32768,65535	24576,49151	45056,57343	49151,24576	10	[48, 49, 50, 51, 52, 53, 54, 55, 206, 207]
sweep reference: 96 first deliveries, 1344 dabs
draw 1 attempt 1 words (27): 5a5cf640ed94bbd7 a94a912b648376c5 … (all words in out.txt)
draw 1 line matches report: true
… draws 2–8: true
draw 6 state 0: e=1 rev=false R=0.265524 G=0.45135 B=0.208098 H=-1.615179 F=0.67716 M=0.64093
draw 6 state 1: e=2 rev=true R=0.7557 G=0.172565 B=0.657333 H=1.84066 F=0.850914 M=0.371997
draw 6 state 2: e=6 rev=false R=0.549424 G=0.69494 B=0.428253 H=0.394864 F=0.487257 M=0.890572
row 44: both: records passing without sweep 8/8; sweep fails at (36,44) forward | reverse-only: records passing without sweep 8/8; sweep fails at (46,44) reverse
row 47: both: records passing without sweep 0/8; sweep fails at (36,47) forward | reverse-only: records passing without sweep 0/8; sweep fails at (46,47) reverse
old net: 135 sink plates, 4158 dabs
height-by-mask: 27 sink plates, 918 dabs
height-at-mask guest, full net: first failure Some(("height-by-mask m=4/8", 45, 37, 32768, 40960)) (faulty word, reference word)
height-at-mask guest, without nine plates: first failure None
h=1.25 f=1 m=0.5: faulty 32768 reference 43008
height-at-mask guest: fixed strokes and marks pass true; records passing 8/8
(15/16)^8 = 0.596719474
```

## Limits (not grounds to reject)

- **Sinks.** The probe derives V, B and E from one padded plane, so the three sinks are counted but not separately modelled. I did not compute viewport LUT codes, f16 Height bits, PNG words or reimport values for the sweep; the report's "view" mates are words, which match the padded plane.
- **Admission.** I replayed the generator for attempt 1 of each seed and matched all eight lines. I did not rerun admission (the 384-move cube, the inherited batteries, the endpoint pairs and histories) or the binary-cube margin table, so I take "no attempt was rejected" from the report.
- **Without-sweep model.** For row faults and the Height-at-mask guest I used every stroke geometry on each record's row (each recipe, endpoints −2..7, both directions) and the fixed y=47/63 strokes, not the exact walk order with history and warm edits. Since both faults depend only on row or on requested Height and mask, order does not change the outcome (paper).
- **Not rerun.** The round 4 matrix counts (25,920, 8,640 and so on), the 29 catalogue faults, the 13 rounding guests, the ablations other than removing the nine plates, the near-band and tie marks, and the PNG quantizer control.
- **Runner.** Live guest, cache, history, flatten, presentation, writer, reader and receipt checks still need the X69 runner, as the row and report say.

Verdict TG174: accept 5ba60f92180c29cc
