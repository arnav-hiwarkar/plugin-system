# RB154 · PhotoCraft PC035 round 8

13 December 2026, 21:56–22:05 UTC · P5/PC-R1 correctness review. The prescribed
`xtask joins docs --hash photocraft PC035` printed `058e9b93f51f9e7b`, which matches
the candidate and the proposed manifest. Round 8 is committed at plugins-home
`de53047`. I read the row and wrote my findings before I opened report.md "Round 8".
[Candidate](P11-photocraft-gates/photocraft.tsv#L34) ·
[Manifest](P11-photocraft-gates/gates-photocraft.tsv#L2) ·
[Amended X70](X70r-convergence.md#5--paste-ready-changes) · [RB138](RB138-pc-review.md) ·
[RB139](RB139-pc-review.md)

**Result.** RB138's decisive finding is closed. Both of its wrong guests now fail
case N at every strength, entry, orientation and sink. I found no wrong host or
guest outside the row's declared residuals that passes with probability above 0.05.
The hard counterexample, a guest that fails only when red and green are both in a
mid band, does pass with probability 1. The row declares that class uncredited
("simultaneous channel conditions"), so under the X70 stop condition it is a
residual, not a rejection.

## What changed since round 7 (measured)

Round 7 is at `f2fcac0`, and its row hashes to `430c40a64ee2f387` with the same
xtask. Comparing the acceptance field sentence by sentence finds three changes:

1. A new case N (26 sentences) between Q and H.
2. "Credit straight linear RGB only in [−0.25,1.25]" now ends with "with N’s guest
   input limits and V’s separate conversion limits".
3. In the null, "one strength uses the wrong coefficient" became "a listed strength
   uses the wrong coefficient", which fixes RB138's nit. The null also adds "N snaps
   either band or skips a tested repair".

All other PhotoCraft rows are byte-identical. A copy of the row with only "δ=0.032"
changed to "δ=0.033" hashes to `bb58687d0c27543a`. So the δ sentence is inside the
hashed text.

## Wrong implementations in the brief

| # | Wrong implementation | Pass or fail | Deciding clause and measurement |
|---|---|---|---|
| 1 | Guest wrong only in a band narrower than the net pitch | **Escapes N, declared** | δ is on the hashed line: "δ-net spans [−0.25,1.25] per channel with δ=0.032 straight and maximum gap 1/32". The probe measures a largest gap of 0.03125. A scan of open intervals of width 0.032 at a 1e−4 step finds a net sample in every one. Snapping only [−0.0312,−0.001] gives 0 witnesses over 2e−5. "Narrower bands … are uncredited." All three channels run through D and L at all 122 strengths, at identity and transpose, on preview and flat TIFF. S=210 at every centre. The smallest t is 0.5 for D and `3ed2d2d3` (0.4118) for L. |
| 1a | RB138 snapping guest, [−0.12,−0.001]→0 and [1.001,1.12]→1 | **Fails** | Three net words lie in each band: −0.09375, −0.0625, −0.03125 and 1.03125, 1.0625, 1.09375. The minimum over strengths of the largest witness error is 0.077205896 for D and 0.093750000 for L. Each band alone gives the same minima, which match the report's table. |
| 1b | RB138 red-skip guest, centre red in [0.31,0.74] | **Fails** | 15 net words lie in the band. The minimum is 0.398897064 for both D and L. |
| 2 | Repair skipped by a donor–centre threshold, or when donors are equal | **Fails above 0.00625, declared below** | u and w are independent indices into the 50×50 product in each channel. Skipping when \|B−V\|<0.02 fails with a minimum of 0.002573527, because f32(0.4) and 0.40625 differ by 0.0062499940. Each sign alone fails with the same minimum. A threshold of 0.0063 fails. A threshold of 0.006, or a skip for 0.007<\|B−V\|<0.024, gives 0 witnesses. That is "arbitrary difference thresholds between tested pairs", which the row declares. Skipping when all four taps are equal fails, since N's taps are always equal. The four taps do **not** vary separately: "common donor", and the row declares "unequal taps" uncredited. A single-tap snap still fails, because each tap sees every net word. Dropping or reweighting one tap is left to H's random plate and its "missing seam taps" control. |
| 3 | Trigger on one exact f32 word | **Fails on the net, declared off it** | f32(0.4) is `3ecccccd`, at A[21]. All 300 exact-word predicates fail: 150 match the centre and 150 match the donor. The minimum is 0.308823533 for D and L. An off-net trigger such as centre==f32(0.41) gives 0 witnesses and is declared under "off-net word triggers". |
| 4 | Admission conditioned on a fault, or a domain gap chosen to expose one | **Clean** | N says "This case never selects or discards a draw". Q says "These fixed controls never select draws". H says "Never condition admission on the catalogue" and "Neither a candidate failure nor a missed control triggers a redraw". I regenerated all eight draw lines from seeds 1213–1220, and they match report.md byte for byte. Every rejected attempt before an admitted one fails the s or o gap rule; I list them in the probe output. The cross-centre sign rule always holds: J ≤ −0.125 at (32,32), and the M codes are positive. The s and o gaps exist for distinctness. They expose no fault. The gap does hide one host fault: a cache that confuses strengths closer than 0.025 passes H with probability 1. That pair is never scheduled, and the row says "history at unscheduled numeric settings" and "other level-pairs without a full product … are uncredited". Host mutants also belong to the runner's historical-fault controls under X70(7). |

## Hard counterexample · two channels of one centre in a band

**Passes every case with probability 1, declared uncredited.** The net does not
cross channels. Each N centre sets one channel and keeps the other two at 0. I
modelled a guest that skips red repair when red and green are both in (0.31,0.74).
A second variant skips when red is in the band and green is above 0.001. Both give
0 witnesses on N. On the H random plates of all eight seeds, outside the protected
rectangle, red is never in (0.31,0.74). The largest red below 0.3 is 0.26095447,
at seed 1216. So no H pixel has red and green both in the band. Green and blue
are both in the band at about 12,000 pixels per plate. None of 18 fixed triples has
red and green both in the band. The triples come from the crosses, impulses, the
2×2 block, D/U/L/F, Q, the Q L control and T. Q's 0.3001 and 0.7501 sit just
outside the band, and the 2×2 block's red is at most 0.75 or at least 0.875. V has
no guest.

The row's last N sentence declares this class: "Narrower bands, off-net word
triggers, arbitrary difference thresholds between tested pairs, unequal taps,
simultaneous channel conditions and other value interactions outside the enumerated
cases are uncredited." The report adds "joint RGB predicates". Under X70's stop
condition this is a declared residual. Note that the declaration is broad: credit
for joint RGB colour is limited to what H's random plate happens to reach, which
is red near [0.1,0.26] or [0.8,0.96] with any green and blue. That is the owner's
coverage trade-off, not a correctness defect.

Related residuals that are also declared: band faults at alpha below 1 (N is
opaque; "other active alpha × excursion combinations" and "other value interactions"),
and S codes other than 210 in N ("at these fixed settings").

## RB138 and RB139

- **RB138.** The fix it named first, an X70(2) δ-net through an active guest, is
  implemented as RB138 specified: pitch-3 isolated crosses, centre and donor stepped
  separately in R, G and B, S>0, D and L on both sinks, and narrower bands declared.
  Both wrong guests fail in the model (rows 1a and 1b). The `3ecccccd` trigger is
  now on the net. The null nit is fixed.
- **RB139.** Every clause RB139 checked is unchanged text. The probe confirms 122
  distinct strength words, from `3f000000` to `3f800000`. The draw lines for seeds
  1213 and 1214 that RB139 quoted reproduce. The report says the quantizer figures
  are unchanged. I did not recompute them; they belong to RB155.
- **Seams (source, read at `6f2c920b2f23`).** These are unchanged from round 7.
  PC-03 `target_of` is at targeting.rs:37, PC-04 `edit_with` at execute.rs:291,
  PC-08 `replace_contents_bytes` at contents.rs:112 and PC-19 `mix` at
  smart_mix.rs:82. All match the seams.tsv rows. RB138's argument that the product
  needs each one still holds. N adds no seam.

## Feasibility of N (measured, model)

All 7,500 five-pixel footprints are disjoint and in frame, and none touches (0,0).
Together they use 37,500 pixels, rows 0–257. The 85 centres at x=256 read a west tap
across the 256 px tile seam, and so do 20 centres at y=256. The f32 reference guest
(sum left to right, ×0.25, v+(b−v)t, then the host mix) differs from binary64 R by
at most 1.4635e−7. That is inside 1e−5, so the reference passes N. This matches the
report's figure of 1.46351360363894e−7.

## Minor note (not a finding)

N says "Use H’s setup and grid", while H says "On every plate put isolated red
impulses … opaque grey crosses". Someone who reads N's plate as "a plate" would
overlay H's crosses. Those collide with N's footprints: the (32,32) cross arm at
(31,32) is the south donor of N's centre (31,31). N's "Start with opaque black" and
the report show the intended reading, which is a separate plate. A future edit
could say "H’s document setup and grid, without H’s plate overrides".

## Limits

- Only a numerical model ran. No PhotoCraft build, Wasm guest, runner, cache, history
  path or codec ran. I did not rebuild N's TIFF or input hashes
  (`f5c2779a…`, `773fd65d…`), H's byte streams or the quantizer figures. Those
  belong to RB155.
- I modelled guests and stages with the report's f32 operation order. A real guest
  may order its arithmetic differently, but every credited kill margin is at least
  2.5e−3, so ordering at the 1e−7 level does not change any result.

## Probe

`~/.cache/rb154-1213/probe` uses only the Rust standard library and has no code
comments. Run it with
`TMPDIR=~/.cache/rb154-1213/tmp CARGO_TARGET_DIR=~/.cache/rb154-1213/target cargo run --release --offline -j 3`
from that folder.
[Source](/home/ash/.cache/rb154-1213/probe/src/main.rs) SHA-256
`47bbb6b68b6b63cf267e12cf9fcad4a56037ee49c323fc4f090b4e9bc91678ae` ·
[Output](/home/ash/.cache/rb154-1213/run.log) SHA-256
`07d2f408680bf50e1ccdd54a525677339a82b2b95163820e77fbbf8d13da8b32`.

Summary. Round 8 changes only N, one credit sentence and the null. The hashed row
states δ=0.032. N kills both RB138 guests and every explicit control, and the margins
match the report. Admission still uses only reference input and geometry rules, and
all eight draws replay. The cross-channel, narrow-band, off-net-word, threshold,
unequal-tap, partial-alpha and other-S counterexamples all pass, and the row declares
each one uncredited.

Verdict PC035: accept 058e9b93f51f9e7b
