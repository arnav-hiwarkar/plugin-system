# RB174 · PhotoCraft PC035 round 8 · bounded recomputation

Reviewer RB174, written 13 December 2026, 22:04–22:12 UTC (`date -u`).
Candidate PC035 in `P11-photocraft-gates/photocraft.tsv`. Hash `058e9b93f51f9e7b`,
printed by `tools/xtask/target/debug/xtask joins docs --hash photocraft PC035 docs/system/plan/work/P11-photocraft-gates`.
Sources: row field 10 (the N, H and reference paragraphs) and the committed
`report.md` (Round 8 top section, plus the Round 6 "Replay eight held draws" recipe
that Round 8 cites). I read no writer scratch directory.

## Summary

- **Generator dispute: RB154 is right and RB155 is wrong.** My own SplitMix64 from
  the report text regenerates all eight Round 8 draw lines byte for byte. Every
  attempt uses 23 words. RB155's salts come from shuffling once **per plate**
  (three shuffles, 33 words per attempt). The report does not say that.
- **N plate reproduces.** 7,500 active centres. 7,500 distinct (channel, centre,
  donor) triples, 2,500 per channel. Disjoint crosses, no tap at (0,0). All 122
  (D t, L t) pairs match the report's table bit for bit.
- **Reference passes.** Whole planes, 122 strengths × D,L × identity,transpose.
  The largest f32-model error against binary64 R is 1.463513603638944e−7, the same
  figure as the report. Transposing gives bit-identical results.
- **Both RB138 guests fail on N** by 0.0772 or more, far above 2e−5.
- **Hard counterexample holds.** I removed N and rebuilt the H plates of draws 1213
  and 1214. Both SHA-256 hashes match the report. Both RB138 guests then gave
  **0 bit differences** against the reference.
- One small precision difference does not change the row (see below).

## Probe

Dependency-free Rust, no comments, under `~/.cache/rb174-1213/`:

| File | SHA-256 |
|---|---|
| `probe/src/main.rs` | `730f372f75c4605a2dd54e61b393665b7cc347600606759623680c1542a29189` |
| `probe/src/sha.rs` (own SHA-256) | `7024fff994b080d217123d96da06c18fc6b7b86b83d1b174f69a3b75659da5d2` |
| `probe/Cargo.toml` (no dependencies) | `f465a9bfde0bfd8ae9405976af1198bd3b4f3f2b18b812fb951c7ee0e21725bd` |
| `gen/src/main.rs` (standalone generator, all attempts) | `27d1abff1aea87ea473f8090b08df9c134024276898cd37f435cce493d3747a0` |
| `probe.out` | `5f8dc46289354b32cc03b775d0bb363236b1ec480af6aff92e07dbae1dcb7938` |

The probe has two inputs. `draws8.txt` holds the eight Round 8 draw lines copied
from report.md. `ttable.txt` holds the 244 hex words of the report's t table, copied
from report.md. My code computes every value; these files are only compared against.

```text
cd ~/.cache/rb174-1213
TMPDIR=$PWD/tmp CARGO_TARGET_DIR=$PWD/target cargo build --release --offline -j 3 --manifest-path probe/Cargo.toml
./target/release/rb174probe draws8.txt ttable.txt
```

Run time: 23.1 s (measured).

### Output (lines for draws 1215–1220 cut; they all print `report_match=true`)

```text
== generator (report Round 8 step 1-3, one shuffle per attempt)
 attempts for seed 1213:
  seed 1213 attempt 1 salt 3320535477 words 23 gap_ok false
  seed 1213 attempt 2 salt 680021562 words 23 gap_ok true
 1213 2 680021562 3e16d814 3f526a5d 0 3f1ba5e3 3f2b851f 256 256 256 1 3f5e353f 3f19999a 258 254 258 2 3f245a1d 3f666666 252 260 260 M K S o s P | report_match=true
 attempts for seed 1214:
  seed 1214 attempt 1 salt 2399997242 words 23 gap_ok false
  seed 1214 attempt 2 salt 350353105 words 23 gap_ok false
  seed 1214 attempt 3 salt 1357646868 words 23 gap_ok true
 1214 3 1357646868 3e06703e 3f5d1a3a 0 3f283127 3f4f5c29 256 256 256 1 3f3f3b64 3f400000 253 255 253 2 3f516873 3f1c28f6 252 252 252 o S M P s K | report_match=true
 all eight lines byte-identical to report: true
== RB155 hypothesis: shuffle once per plate (3 shuffles, 18 order letters)
  seed 1213 attempt 1 salt 3320535477 words 33 gap_ok false
  seed 1213 attempt 2 salt 3109132309 words 33 gap_ok false
  seed 1213 attempt 3 salt 3416211533 words 33 gap_ok true
  seed 1214 attempt 1 salt 2399997242 words 33 gap_ok false
  seed 1214 attempt 2 salt 2881969896 words 33 gap_ok false
  seed 1214 attempt 3 salt 3027595388 words 33 gap_ok false
== H inputs (Round 6 recipe) and SHA-256
 1213 5fac6c7c185560c1d8fc330677773b45a67441a609cad0ca46f19b43d1b26cc7 match=true
 1214 60a4f815e870e3726a46706448af459ef76555ea3524d12cfab33051c46ab5d0 match=true
== Ablation: N removed, RB138 guests on H plates of 1213 and 1214
 seed 1213: pixels 18817920 (2 orient x 3 shifts x 3 plates x 3 strengths x 5 S codes x 264^2), x3 channels
   active reads in snap bands 0, active red centres in [0.31,0.74] 0, largest active red <0.3 0.25000000, smallest active red >0.74 0.75000000
   bit differences vs reference (D and L returns and D store): snapping 0 red-skip 0
 seed 1214: pixels 18817920 (2 orient x 3 shifts x 3 plates x 3 strengths x 5 S codes x 264^2), x3 channels
   active reads in snap bands 0, active red centres in [0.31,0.74] 0, largest active red <0.3 0.25000000, smallest active red >0.74 0.75000000
   bit differences vs reference (D and L returns and D store): snapping 0 red-skip 0
== N plate
 A len 50 A[21]=3ecccccd A[22]=0.40625 A[0]=-0.25 A[49]=1.25 max gap 0.03125
 active centres 7500 distinct (channel,centre,donor) 7500 max x 262 max y 256 (0,0) S code 0
 strengths 122 distinct 122 S word 3f52d2d3 t table (D t, L t) matches report: true
 reference: 122 strengths x D,L x identity,transpose, whole plane (264^2 x 3)
  max |f32 model - binary64 R| over guest return and final: 1.463513603638944e-7
  max associated final error (C rounded to f32 vs R): 1.463513603638944e-7; nonfinite 0
  transpose result (transposed back) bit mismatches vs identity: 0
  fault snap both bands          min over strengths/orient/channels of witness error: D 0.077205896 L 0.093750000
  fault negative band alone      min over strengths/orient/channels of witness error: D 0.077205881 L 0.093750000
  fault above-white band alone   min over strengths/orient/channels of witness error: D 0.077205896 L 0.093750000
  fault red skip [0.31,0.74]     min over strengths/orient/channels of witness error: D 0.398897052 L 0.398897052
  reference passes: true  every RB138 fault fails (>2e-5): true
== ten net samples (channel, centre A[u], donor A[w], strength, entry)
  D c=0 v=-0.25 b=1.25 s=3f000000 t=3f000000 R J(sS)=0.367647066712 model 3ebc3c3c err 1.49e-8 snap-guest 0.367647052 red-skip 0.367647052
  L c=0 v=1.25 b=-0.25 s=3f800000 t=3f52d2d3 R J(sS)=0.014705866575 model 3c70f100 err 2.98e-8 snap-guest 0.014705896 red-skip 0.014705896
  D c=0 v=-0.125 b=1.03125 s=3f3f7cee t=3f3f7cee R J(sS)=0.587250033616 model 3f165605 err 2.03e-8 snap-guest 0.568000019 red-skip 0.587250054
  L c=0 v=0.4 b=0.40625 s=3f1a1cac t=3efdd4df R J(sS)=0.403098532447 model 3ece62ee err 8.83e-9 snap-guest 0.403098524 red-skip 0.400000006
  L c=0 v=0.0625 b=1.25 s=3f000000 t=3ed2d2d3 R J(sS)=0.551470594481 model 3f0d2d2e err 4.28e-8 snap-guest 0.551470637 red-skip 0.551470637
  D c=1 v=-0.09375 b=0.875 s=3f2c49ba t=3f2c49ba R J(sS)=0.443165430535 model 3ee2e694 err 9.05e-9 snap-guest 0.468411744 red-skip 0.443165421
  L c=1 v=0.90625 b=-0.03125 s=3f52b021 t=3f2d81fd R J(sS)=0.270845569443 model 3e8aac46 err 2.26e-8 snap-guest 0.292025745 red-skip 0.270845592
  D c=2 v=0.4375 b=-0.25 s=3f000000 t=3f000000 R J(sS)=0.154411761090 model 3e1e1e1e err 1.86e-9 snap-guest 0.154411763 red-skip 0.154411763
  L c=2 v=1.09375 b=-0.125 s=3f65e354 t=3f3d51cd R J(sS)=0.192448515986 model 3e451138 err 1.92e-8 snap-guest 0.168029368 red-skip 0.192448497
  D c=2 v=0.15625 b=0.4 s=3f1a5e35 t=3f1a5e35 R J(sS)=0.277293383892 model 3e8df966 err 1.84e-10 snap-guest 0.277293384 red-skip 0.277293384
elapsed 23.1s
```

## What the probe models (from the row and report text only)

- **Generator.** Report Round 8 step 1 and Round 6 recipe step 1: one SplitMix64
  state per seed, each word is the high 32 bits, and pick(n) rejects words below
  2^32 mod n. Each attempt draws: a salt, two level words, then for P0, P1, P2 in
  order s (pick 60, pick 2), o (pick 31) and the S, K, M edges (none for P0, three
  pick(6) for P1, three pick(2) for P2). **One** shuffle of `[P,s,o,S,K,M]` follows
  (j=5..1 against pick(j+1)). Then the s gap (≥0.025) and o gap (≥0.06) are tested
  in binary64.
- **H plates.** Round 6 "H fixture": LCG from salt per plate, checker levels, edge
  impulses, eight crosses, five 80×10 conversion blocks (764 listed values padded
  with 0.5 to 800), and the 2×2 block rotated per plate. Mixed Grey8 masks, then
  S=0 and M=255 in [110,193]×[31,82]. The hash covers identity then transpose: P0–P2
  as LE RGBA32F, then S,K,M per tuple.
- **N plate.** Row lines 139–147 and report "N". A = k/32 for k=−8..40 plus
  f32(0.4), sorted. Site j=2500c+50u+w at (1+3(j mod 88), 1+3⌊j/88⌋). Centre value
  A[u] with S code 210, four axial donors A[w], other channels 0, alpha 1, and M
  code 128 only at (0,0).
- **Reference R.** Binary64 J(t)=V+t(B−V), with B the mean of four clamped taps.
  D returns J(s) and stores J(sS). L returns J(sS) with o=K=1. The final reference
  is J(sS) with sS computed in binary64.
- **f32 model and guests.** This is the report's f32 order, rounded at every step
  with no fusion. Taps are summed W,E,N,S left to right, then multiplied by 0.25.
  r=v+(b−v)t. D stores v+(r−v)S. L applies v+(r−v)·1 twice. The snapping guest maps
  reads in [−0.12,−0.001] to 0 and [1.001,1.12] to 1 where t>0, before mixing. The
  red-skip guest returns v for a centre red in [0.31,0.74] where t>0. On H, a read is
  the straight word as f32(f32(v·a)/a) at a>0, and zero at a=0.

## Checks against the brief

| Item | Report value | RB174 | Result |
|---|---|---|---|
| Active centres | 7,500 | 7,500 | reproduces |
| Value pairs per channel | 50×50 | 2,500 distinct per channel, 7,500 total | reproduces |
| Positions | x=1+3(j mod 88), y=1+3⌊j/88⌋ | max x 262, max y 256; crosses disjoint; (0,0) untouched | reproduces |
| S code at centres | 210 (`3f52d2d3`) | 210, word `3f52d2d3`; donors 0 | reproduces |
| t table, 122 pairs | listed | all 244 words bit-equal | reproduces |
| Largest net gap | 1/32 | 0.03125 | reproduces |
| A[21] | `3ecccccd` | `3ecccccd` | reproduces |
| Reference discrepancy | 1.46351360363894e−7 | 1.463513603638944e−7 | reproduces |
| Snap both, D / L | 0.077205896 / 0.093750000 | 0.077205896 / 0.093750000 | reproduces |
| Negative band alone, D / L | 0.077205881 / 0.093750000 | 0.077205881 / 0.093750000 | reproduces |
| Above-white alone, D / L | 0.077205896 / 0.093750000 | 0.077205896 / 0.093750000 | reproduces |
| Red skip, D / L | 0.398897064 / 0.398897064 | 0.398897052 / 0.398897052 | 1.2e−8 apart (see below) |
| Eight draw lines | listed | byte-identical | reproduces |
| H hash 1213 | `5fac6c7c…6cc7` | match | reproduces |
| H hash 1214 | `60a4f815…b5d0` | match | reproduces |
| Ablation, snapping and red-skip | 0 bit differences | 0 and 0 over 18,817,920 px × 3 ch per draw | reproduces |
| Largest active red below 0.3 | 0.26095447 (outside the conversion block, all eight draws) | 0.25 (draws 1213 and 1214 only; 2×2 block value 2/8) | consistent (see below) |

**Red-skip figure.** The witness is v=0.71875 against donor −0.25 at s=0.5. Its
exact error is 0.484375×f32(210/255) = 0.39889706 in binary64. My metric compares the
faulty and correct f32 **final words**, and the final f32 add rounds by about one
ulp, which gives 0.398897052. The report's 0.398897064 is the error against
binary64 R. The two differ by 1.2e−8, in the ninth decimal place. Both exceed 2e−5
by four orders of magnitude, and the witness and verdict are the same. This is a
convention in a reported margin, not a value mismatch in the row.

**Largest active red below 0.3.** The report's 0.26095447 is the largest over all
eight draws, outside the conversion block. My figure, 0.25, covers draws 1213 and
1214 only, and includes the 2×2 block. On those two draws the checker reds reach at
most level + u1/16 for the low level. Either way no active red falls in [0.31,0.74],
so both reach the same conclusion.

## Dispute: RB155 against RB154

I implemented the generator from the report text before reading either review's
numbers. The output above prints the words consumed and the salt of every attempt
up to the admitted one for seeds 1213 and 1214:

- With the report's procedure (one shuffle per attempt, 23 words), seed 1213 rejects
  attempt 1 (salt 3320535477) and admits attempt 2 (salt 680021562). Seed 1214
  rejects attempts 1 (2399997242) and 2 (350353105) and admits attempt 3
  (1357646868). Every one of the 56 rejected attempts across all eight seeds fails
  only the s or o gap rule. No pick() rejection occurred, so every attempt took
  exactly 23 words.
- RB155's values come out exactly if the shuffle runs once **per plate**: 33 words
  per attempt, and RB155's attempt lines print 18 order letters, which is three
  shuffles. That gives salt 3109132309 at 1213 attempt 2 and 3027595388 at 1214
  attempt 3, the same numbers RB155 printed (RB155-pc-review.md:15, :47, :48).
- The report says something else. Round 8 step 2 puts the single "Shuffle
  [P,s,o,S,K,M] … before testing the tuple" after the three-plate loop. The Round 6
  recipe says "Consume the entire tuple and shuffle before testing admission". The
  printed record has six order letters, not eighteen.

So **RB154 is right**: all eight draws replay byte for byte from the report alone.
RB155's mismatch comes from its own implementation, not from the report.

## Findings

None that makes the row wrong, unreplayable or infeasible. The probe passes the
reference on the row as written and fails both RB138 guests. Removing N lets both
guests escape bit for bit on the two replayed draws.

## Limits (not checked)

- I did not recompute the N input SHA-256 values (`f5c2779a…`, `773fd65d…`). They
  need the pinned tiff 0.11.3 byte layout, which my dependency-free probe does not
  encode.
- I did not run the exact-word skip and |B−V|<0.02 skip controls. Their report
  figures (0.308823533 and 0.002573527) agree with my hand arithmetic only:
  0.75×0.5×S and 0.00625×0.5×S.
- I built H plates and ran the ablation for draws 1213 and 1214 only. I regenerated
  the other six draw lines but did not build or hash their plates.
- I did not re-run H's geometric admission checks (subsets, edge bands,
  translations). I checked only that every rejected attempt fails the gap rule.
- Translations in the ablation shift x before transposing. I did not model the
  separate canvas-space mask holds or the S 256→257/255 steps. Reflections were not
  modelled.
- I did not judge the seam additions (PC-03, PC-04, PC-08, PC-19), Q, T, V, history,
  TIFF whole-file binding or the X69 runner observables. No app, Wasm guest or sink
  ran. Everything here is a numerical model.

Verdict PC035: accept 058e9b93f51f9e7b
