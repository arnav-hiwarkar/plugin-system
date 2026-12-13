# RB161 · MailCraft MA119 round 4 · recomputation review

**Opus 5.5 Medium · reviewer RB161 · 13 December 2026, 22:19–22:30 UTC.** A bounded recomputation of gate MG1/ML-R1,
row MA119 in [P19-mailcraft-gates/mailcraft.tsv](P19-mailcraft-gates/mailcraft.tsv). Hash `cb3a323802707618`, printed
by `tools/xtask/target/debug/xtask joins docs --hash mailcraft MA119 docs/system/plan/work/P19-mailcraft-gates`
(measured). Sources: the row text and the "Round 4" section of
[P19-mailcraft-gates/report.md](P19-mailcraft-gates/report.md). I read no writer scratch directory. I read
`crates/model/src/address.rs` at MailCraft pin `d5f3bbfe5aca` (`git --no-lazy-fetch show`, read-only) to port
`parse_list` and `is_valid_email`.

## Result

All the figures I checked reproduce. The K12 class table has one wrong claim. It marks the cell "count 2, case-equal,
some hits" infeasible, but that cell is reachable. A wrong implementation that uses it passes every fixed case and all
eight draws. The row does not declare it uncredited. So I reject.

## Probe

Source: `~/.cache/rb161-1213/probe/src/main.rs`, SHA-256
`4f32ca578286fcfb5c3c5502c91f2c926c214875223e137843d29b841a19abf8`. It is my own dependency-free Rust (edition 2024,
no comments). It has its own SplitMix64, vCard writer and folder, SHA-256, a port of the pinned `parse_list` and
`is_valid_email`, and a lookup model of three guests.

```text
cd ~/.cache/rb161-1213/probe
TMPDIR=~/.cache/rb161-1213/tmp CARGO_TARGET_DIR=~/.cache/rb161-1213/target cargo build --release --offline -j 3
~/.cache/rb161-1213/target/release/rb161probe 0x19132026 ~/.cache/rb161-1213/out > ~/.cache/rb161-1213/run.txt
```

Run time 0.08 s. Output `~/.cache/rb161-1213/run.txt`, SHA-256
`d6c65afd5fd1cdff02b003fce7feffa4e8f98140945d7a349f7259a85ed20b99`. The `out` folder holds the 16 draw files.

## What reproduces (measured)

| Claim | Report | Probe |
|---|---|---|
| Draw seeds from `0x19132026` | 8 seeds, `0xfdd94e74aebb26e5` … `0x9e47f91a509fe28b` | identical |
| Drawn values, all 8 draws (the `draw i: seed=` lines) | report Replay material | `diff` empty, all 8 lines |
| Fold lists and `expect_b`, `expect_a`, all 8 draws | report | `diff` empty, 32 lines |
| V0 and V1 SHA-256, all 8 draws (16 files) | report table | `diff` empty |
| K10 rows, outcomes | 121 rows: 33 `missing`, 48 `ambiguous`, 40 greetings | same |
| K10 example r = 8 | v = 0, 8, 5, 2, 10, 7, 4, 1, To `ana8.Bo@NX8.Example`, `missing` | same (display `Dup8 Two`) |
| K10 pairs | 520 applicable of 655, least unmasked count 1 | 655 total, 135 excluded, 520 applicable, least 1, none uncovered. This holds under the writer's masking rule and under RB140's stricter rule. |
| K12 lists | 115, each parsed to its own length, every address valid | same (asserted) |
| K12 class table, every count | table in "Recipient lines: K12" | every listed count matches, cell by cell (`run.txt` "K12 cell") |
| K13 product | 4 × 2 × 4 × 4 = 128 groups: 32 `missing`, 32 greetings `Hello Kai<q> Lane, Post<q> at Org<q>`, 64 `ambiguous` | same, 224 cards |
| `match.vcf` | 58,966 bytes, `ac6121da…a4ab3da` | identical, built from the row text alone |
| K14 witnesses | the ten To byte strings in the report table | identical bytes. All ten pass `is_valid_email`. |
| `alpha.vcf` | 1,139 bytes, `4d503cfb…a0c80a` | identical, built from the row text alone |
| K14 outcomes | a = 0 to 5 `missing`, a = 6 to 9 greetings | the reference gives exactly these |

I printed the generator words for each attempt (`run.txt`, lines `draw i: words`). Draw 0 starts
`ai gafin odf egsthe bjx xyiasf dllyf gejz hlu pick:ß …` and draw 5 starts `kz gmjux qgl ssxdvx pjg sqqszq …`. No
draw needed a guessed step. The sequence in the report replays: below(4) for V0, then V0 serialised, then below(4)
for V1, V1 serialised, the cut drawn before the fold character, and the first target fold always a tab.

## Hard counterexample (measured)

The guest counts matching EMAIL properties instead of matching cards (`CountProps`, RB140's property-versus-card
guest). The probe runs it through these lookups: the fixture F prime, K1, K3 and K4, K6 (32), K7, K9 (84), K10 (121),
K11, K12 (115), K13 (128) and K14 (10). It also runs the 32 held lookups, which are the V0 prime, K1, K3 and K4 for
each of the eight draws.

```text
Reference: fixed fails {} | held fails {} (32 held lookups)
CountProps: fixed fails {"K13": 16} | held fails {} (32 held lookups)
CountProps without K13: fixed fails {} | held fails {}
```

With K13 removed, the guest passes every other case and all eight draws. With K13 restored, it fails the 16 groups
with m = 1 and k = 1, which matches the report. The reference fails nothing. The falsifiable test holds: the probe
passes the row as written and fails that guest.

## Finding: a K12 cell marked infeasible is feasible

**Claim.** The K12 table marks "count 2, case-equal, some hits" infeasible. It also marks "count 3, byte- and
case-equal, some hits" infeasible. The stated reason is that "entries naming one mailbox either all have its card or
none do". The report defines case-equal as "two addresses equal ignoring ASCII case only". X71 then credits K12's
three axes "over every feasible cell".

**Mismatch.** Under the row's own matching policy, case-equal addresses do not always name one mailbox. Local parts
compare byte for byte, letter case kept. So `pat.b@zephyr.example` and `PAT.b@zephyr.example` are case-equal, yet only
the first has a card in V1 of fixture F. All of K12's case-equal witnesses (T and Tl, Tn and Tl, Z and Zu) differ
only in the domain's case. Those pairs always have equal hits, so the "some" cell is never exercised.

**Passing wrong implementation (`CaseMergeHit`).** Before counting, the guest drops any To entry that has no card when
another entry is equal to it ignoring ASCII case and has a card. Then it applies the row's rules. This is close to the
native `Address::same_mailbox` (`address.rs:116-118`), which ignores the case of the whole address.

```text
CaseMergeHit: fixed fails {} | held fails {} (32 held lookups)
witness "pat.b@zephyr.example, PAT.b@zephyr.example": entries=2 valid=true class=(2, "case-equal", "some") reference=Several CaseMergeHit=Greet("Pát Byrne, … at Zephyr, Hält Ltd; Co")
witness "PAT.b@zephyr.example, pat.b@zephyr.example": entries=2 valid=true class=(2, "case-equal", "some") reference=Several CaseMergeHit=Greet(…)
```

On these To lines the row requires `several`, because "two or more entries … whatever they are". The guest inserts
Pát Byrne's greeting instead. It passes F, K6, K7, K9 to K14 and all eight draws, for any seed, because every draw
has one To entry. The row does not declare this case uncredited. The X71 "Ranges uncredited" list names other
characters, not letter case differences between To entries. The fault needs only two axes, distinctness and hits, and
the report claims both as crossed in full.

**Possible fix (for the writer).** Add a K12 list such as `pat.b@zephyr.example, PAT.b@zephyr.example`, plus its
reverse or a three-entry form. Split "case-equal" into "domain case only" (one mailbox) and "local-part case"
(distinct mailboxes under this row). Then restate the infeasibility claim against the row's mailbox equality.

## Limits (not checked)

- Round 4 is only in the working tree of `report.md`. HEAD `f55044d` holds rounds 1 to 3. I read the working-tree
  file. The brief says "committed", so the lead should commit this exact text before installing.
- I did not check K1 to K5, K8 or the save path, the native reply fixture claims, or the `.blobs` custody route. I
  did not check the 72 wrong-implementation count, fixture F's own files (seed `0x0119`) or `matrix.vcf`.
- My K6, K7 and K11 are lookup models built from the row text, not byte-exact files.
- The guests are a lookup model (outcome or chosen card), as in RB140. I ran no MailCraft process and no real guest.
- I did not run the xtask gate validation.

Verdict MA119: reject cb3a323802707618
