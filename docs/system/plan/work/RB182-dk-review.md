# RB182 · DeckCraft DK001 round 2 recomputation

**13 December 2026, 22:47–22:55 UTC · bounded recomputation · measured model and source.**

The question was whether every figure the round 2 report states can be rebuilt from the report and the pinned source alone, and whether the draws can be replayed. Every figure I checked was rebuilt exactly. All eight draws replay from the report's generator text alone. I found no mismatch, no draw that cannot be replayed and no infeasible case.

## Inputs

- Study copy `docs/system/plan/work/P21-deckcraft-gates/deckcraft.tsv`, manifest `gates-deckcraft.tsv` and `report.md`, read from the plugins-home working tree at HEAD `d30eba9`. The three files are uncommitted edits on top of the round 1 commit `122fdf8`. HEAD's `report.md` still starts with round 1. I used the working-tree bytes, which are the ones the row's SHA-256 values bind (see check 1).
- DeckCraft `720c81d951b5`, read with `git --no-lazy-fetch show` in `~/Projects/artCraft/work/main/deckcraft`. I ran no cargo there.
- Probe `~/.cache/rb182-1213/src/main.rs`, SHA-256 `85d8e4ca925454ff577b5d2bf143934a86f924f77582452fbc5da55f7ca108c9`. It has no dependencies and its own SHA-256. It was built with `cargo run --offline -j 3 --release`, with TMPDIR and target inside that folder. Output `out.txt` has SHA-256 `964c52f153eadb855e85f98e03bced578deb2fc1cfd1f3d96968cfbbd068e1a0`. I did not read the writer's `~/.cache/p21b-1213/`.

## 1 · Hash and changed rows (measured)

| Check | Result |
|---|---|
| `xtask joins docs --hash deckcraft DK001 docs/system/plan/work/P21-deckcraft-gates` | `1915f2fed343b511`, the value in the manifest |
| `diff` of the installed `joins/deckcraft.tsv` against the study copy | Only line 2 (DK001) differs. The id column is identical across all 101 lines. |
| Report bytes from the `### Replay contract DK-R2/1` heading through the line before `### Round 2 model and validation` (lines 22–148) | SHA-256 `4635986c022804e4e95ac631d3703029f0f3085f4eded84676c30594b30ec2e5`, as the row states |
| Bytes from the `## Replay contract DK-R1/1` heading through the line before `## Result` | SHA-256 `38d73e933d1677d3cebc2b2b988e693a816f4c334c7c60c21511f9a4119f2f59`, as the row and report state |

The brief says the lead's scratch install changed exactly two lines. Within the study TSV only one line changed. The second line is presumably the gate manifest. I did not check this, and it does not affect the row.

## 2 · New cases against the pinned source

**Expected outputs (source and measured).**

| Case | Recomputed from | Result |
|---|---|---|
| C1 changed key | `shape.rs:60–68,206–215` `move_by` adds `dx` to `xfrm.x` | Key 20 goes from x `40+p` to `42+p` pt. The frozen post-move plane differs from the reviewed one only in the key's columns. The reference refuses. |
| C1 late lock | `shape.rs:148–156` `shape.lock {ids, locked}` | It exists with the stated arguments. A guard that reads only the reviewed lock accepts in the model, so the case decides. |
| Revert | `file.rs:830–836` `revert` | Sets `doc = saved_doc`, replaces history with an empty one at the same limit, adds 1 to `revision`, leaves selection alone. This matches the report's "Revert does not restore selection". |
| Same-process reopen | `file.rs:292–315` and `lib.rs:257–281` `DocState::new` | Each open gets a fresh `uid`, `revision: 1`, a default selection and empty history. A decoy at revision 1 is therefore a real collision for any cache keyed on revision. |
| Ordinary Right | `anim/src/show.rs:209–235,290–335` | Both the in-range and the looping branch of `next` call `enter_forward`, which runs `runs.remove(&i)`. Back and goto call `enter`, which keeps a visited run. Model S0–S11 with S3a: A is hidden, hidden, blue; B hidden, blue; A hidden, hidden, blue; B hidden; A blue; B hidden; A blue; B hidden. This matches the 13-row table. |
| Straight-alpha plates | `raster.rs:16–26` `to_straight`, copied as is | All 32,896 (c,a) pairs with 0 ≤ c ≤ a ≤ 255 equal the independent quotient/remainder oracle `round(c·255/a)`, with half rounded up and passthrough at a=0 or 255. 257 × 128 = 32,896 = 256·257/2. `[1,0,2,2]` gives `[128,0,255,2]`. |
| Density ties | `images.rs:258–268` `pixels_per_metre`, copied as is | Bits `…e4f6`, `…e4f7`, `…e4f8` give the quotients 4001.4999999999995, 4001.5 and 4001.5000000000005, so 4001, 4002 and 4002 px/m. 72 and 144 dpi give 2835 and 5669 px/m. |
| Width ties | `slide.rs:164–168` `output_size`, copied as is | Scale bits `…cccc`, `…cccd`, `…ccce` at 160 pt give 160, 161 and 161 px wide. Height is 96 px for each. |
| `to_color_image` with grayscale false | `textures.rs:42–58` | It passes premultiplied bytes straight through `from_rgba_premultiplied`, as the report says |

**Ablations (measured, model).** For each of the report's eight wrong implementations I modelled the host logic that decides the outcome. The model covers the approval guard, the cache keys for canvas and PNG (`uid`, `revision`, a separate guest-blind epoch, scale), the history stacks, Revert, open and the show-run map. Planes come from the independent rectangle oracle. The reference passed 8/8 draws. Each fault failed 8/8 with every case present. With its named case removed it passed 8/8:

| Fault | Full | Case removed | Passes without it |
|---|---|---|---|
| Key guard checks only that the ID exists | reject 8/8 | moved key | 8/8 |
| PNG key misses the guest grouped edit | reject 8/8 | live-session PNG (cold PNG and reopen kept) | 8/8 |
| Ordinary Right keeps the visited cue | reject 8/8 | B trigger and S3a | 8/8 |
| Revert keeps the canvas revision | reject 8/8 | Revert | 8/8 |
| Canvas key ignores UID | reject 8/8 | same-process reopen | 8/8 |
| PNG key ignores UID | reject 8/8 | same-process reopen | 8/8 |
| Guard reads the reviewed lock | reject 8/8 | late lock | 8/8 |
| Revert clears Undo but keeps Redo | reject 8/8 | Revert | 8/8 |

The last fault also passes 8/8 when only the two-populated-stacks trial is removed and the per-edge Revert is kept. After an Edit, Undo and Redo the Redo stack is already empty. So the populated trial is the case that decides this fault, as the report's middle column says. The writer's ablation column, which removes all Revert, is also correct.

## 3 · Draws end to end (measured)

Seed: demo nonce 0, XOR `0xd600014720c81d95`, gives `d600014720c81d95`. I replayed all eight streams, more than the two the brief requires, using only the report's generator text. The probe prints the generator words for each attempt. Every stream was admitted at attempt 0, for example `i=0 a=3dfef44606e74c0c b=3203c1459665ad19 p=8 LMT` and `i=1 a=470e8e7adbfa8405 b=4f303d7e15a74ac3 p=10 LMT`. All eight `DK-R1/1|…` records and their SHA-256 lines match the report byte for byte (`diff` empty). The 32 added diagnostic pixels from the round 2 second-state generator match the table exactly (`diff` empty). This includes the bias-free rejection threshold `k.wrapping_neg() % k`.

**Admission.** The probe's admission looks only at legality (even p in 0..14, T last) and at reference planes. It covers 48 directed edges × 2 cue states × 2 scales, which is 192 plane pairs for every p. It also checks every crossed column in the two target bands on rows 14 and 39 at 1×, and a local-x change above 2e-9 pt on both targets. It reads no fault, candidate or diagnostic data. All 8 p values, and so all 16 p/order pairs, are admitted. No legal input is excluded. The new B cue, PNG history, Revert, reopen and plate cases have no vote, which matches the report's text.

## 4 · RB151 figures said to be unchanged (measured, three or more spot checks)

- The composed maps come from the stated group records, rotating about each box's center: `O·I11 = (2u, 12+2v)` and `O·I12 = (144−2u, 44−2v)`. At p=0, T0 local boxes are `[6,0,32,4]` and `[26,0,32,4]`, and slide boxes `[12,12,64,8]` and `[28,36,64,8]`. T1 local boxes are both `[20,0,32,4]`, and slide boxes `[40,12,64,8]` and `[40,36,64,8]`. Siblings are `[2,24,6,4]` and `[136,28,6,4]`. These match.
- Pair counts: P/T 24, P/M 16, P/L 16, T/M 6, T/L 6, M/L 4, total 72. These match.
- Directed edges: 24 T + 12 M + 12 L = 48 per p, and 384 over the eight values of p. This matches.
- All eight original records and hashes: matched (section 3).

## Limits (not checked)

- The plane model is mine and uses axis-aligned integer rectangles. I did not render DeckCraft, encode PNG or ZIP, or exercise textures, the GPU or X69 receipts. Like the writer's model, this one does not stand in for a live pinned positive control.
- I modelled the eight faults at the level of their deciding logic, not as full host programs. The four earlier show faults on the extended route, the earlier 24 held mutants and the four round 1 ablations were not re-run.
- Correctness of the uncredited list and of the wording belongs to RB181. I did not judge whether presenter/audience disagreement may properly be declared uncredited.
- I did not rerun the writer's `xtask joins docs`, `seams` or `--gates` drills. The 787-line, 780-seam and 87→88 figures are unchecked.
- I did not compute the queue source at `c7f3ca30aba60:crates/host/src/queue.rs` or the prefetch/inline controls.

Verdict DK001: accept 1915f2fed343b511
