# CV29 · Correctness confirmation · EffectCraft AE029 round 17 · 13 December 2026 UTC

Reviewer CV29, confirmation 2 of 2 under amended X70. Started 21:24 UTC and finished 21:40 UTC (`date -u`). Candidate: [PX17 effectcraft.tsv](PX17-pixel-round17/effectcraft.tsv) row AE029, hash `3422376312644699`. Manifest: [gates-effectcraft.tsv](PX17-pixel-round17/gates-effectcraft.tsv). Paths in `crates/` are at plugins-effectcraft `c365cc90aa69`. The probes are under `~/.cache/cv29-1213/`.

**Result.** I found no wrong host or guest that passes outside the declared residuals. I also found no correct host that fails. The five CV27 hosts are closed by named cases. Removing each host's cases lets it pass again. I tested four new history hosts that are not in PX17's catalogue. Two fail cited clauses. The other two pass every prescribed replay, but each one needs a trigger that is a declared residual. Under amended X70 they go to the catalogue without a new round. The stop condition is met.

## 1 · Identity and diff [measured]

- `tools/xtask/target/debug/xtask joins docs --hash effectcraft AE029 docs/system/plan/work/PX17-pixel-round17` prints `3422376312644699`. The installed row prints `1ec24ce3855d8b69`.
- Every other row of the PX17 copy is byte-identical to `joins/effectcraft.tsv`. In AE029, fields 1–9, 11 and 12 are identical. Only field 10, the acceptance cell, changes: 29,487 bytes become 34,776.
- `catalogue.tsv` has SHA-256 `2d816d292084f1f8c12d3c668ce163480366602007ba10c603e676095307f24d`. This matches the hash the row binds.
- Sentence numbers below count sentences in the acceptance cell, split on ". " (`~/.cache/cv29-1213/new.lines`). The diff against round 16 has five parts:
  - the nominal-tolerance and ingress sentences (3–4 and 116–129);
  - the binding and positive-control sentences (79–84);
  - the seam anchor (158–162);
  - the history schedule (178–216 and 244–245);
  - the feather and conversion sentences (256 and 293–299).

## 2 · Did the CV26 fix work? Does a correct host now fail? [measured, source]

- **Source.** `render/src/frames.rs:56–73` divides by alpha only when a>1e−6, else it uses 0. It then encodes and multiplies by alpha. `render/src/color.rs:292–299` returns the pixel unchanged when a≤0, else it uses d=E/a. `color/src/space.rs:105–129` uses `abs().powf(2.4)` and `powf(1.0/2.4)` with `copysign`. `Conversion::new` (`space.rs:328–341`) gives decode only for Rec.709 into linear Rec.709. Sentences 121–122 restate this exactly.
- **Words.** On this machine (x86_64, glibc 2.44, rustc 1.99.1), `~/.cache/cv29-1213/words` reproduces every row of PX17's ingress table:
  - source 10 gives E `40270cd1` and W `41200001`;
  - source 2 gives W `3fffffff`;
  - source 0.95 gives W `3f733332`;
  - faint Z is `3f800d20` at every stage.
- It also reproduces the output and packer checks:
  - linear `0x3e423d3b` encodes to `3f001001`, which packs to `3801`;
  - the same value through f64 gives `3f001000`, which packs to `3800`;
  - the triple packs to `3800 3802 3800`;
  - the same triple as footage gives W that packs to `3801 3802 3801`, and its encoded words pack to `39ff ×3`.
- **What a correct host is checked against.** Sentence 118 enforces the authored predicates, such as "P0 level 10" in sentence 134 and the ranges in sentence 135, on decoded source words. Exact comparisons use the pinned W (sentences 124 and 127). Nominal spot values are compared within 1e−5 (sentence 3).
- **Tolerances.** The largest ingress shift on a nominal spot is source 10 → 10.000000954. That shifts the halo by at most 0.5/9 × 9.5e−7 ≈ 5.3e−8 linear, well inside 1e−5. So the CV26 failure of a correct host is gone.
- **A wrong ingress.** A wide f64 transfer gives W equal to the source word: `40000000` for level 2, against the pinned `3fffffff`. Every plate has the fixed level-2 owner sample, so sentence 124 kills this host on fixed probes alone. It is the same failure class as the catalogued `AE029-skip-ingress` and `AE029-snap-grey`.
- **Seam anchor.** Sentences 158–162 now give one deterministic anchor: a stated preference, then a stated scan order, then a redraw if no anchor qualifies. I did not recompute PX17's 60 moved anchors or its 1,600 placements (limit).

## 3 · History model [measured, source]

`~/.cache/cv29-1213/probe/src/history.rs` ports the pinned history line for line:

- `History::record`, `abandon_redo`, `trim`, `prune`, `Arena::build`, `listing` and `Session::goto_history` (`engine/src/history.rs:79–369`);
- `Session::undo` and `Session::redo` (`session/edit.rs:164–200`);
- `edit.history`, which errors when n exceeds the stack (`cmd/app_more.rs:89–104`);
- `edit.history.goto` with `{steps}`, `{id}` and `{index}`. `{steps}` stops silently at the end of the line (`cmd/edit.rs:1081–1104`).

Snapshots are real `Rc` allocations. A state id is the snapshot's address, `s{:x}` (`history.rs:69–76`), so the allocator behaves as it would natively.

- **Schedule.**
  - I built the X71 schedule from sentences 177–216 with PX17's fixed order 4105362 and its seven rotations.
  - It has exactly 8,793 replays:
    - 98 two-child sibling replays;
    - 14 three-child replays at the root;
    - 8 replays at the seventh edit;
    - 7 × 239 cursor replays;
    - 28 × 250 switch replays.
  - Separately, 240 inherited replays (forks without switches, 42 ordered pairs with jumps, rotation k-jumps from the top) are counted.
- **Correct host.**
  - It fails 0 of 8,793 and 0 of 240.
  - The schedule refuses no command.
  - At 16 undo levels the largest undo stack is 14, and the most branch states at once is 7. No prescribed replay trims, so no snapshot is released inside the schedule.
- **The row's native claims hold.**
  - After the third value, the discarded tip is still listed but is off the active Redo stack (sentence 178).
  - A goto by id lands on that tip.
  - After a switch, the first line's continuation becomes the active Redo at the right position in 70 of 70 cases (sentence 212).

## 4 · CV27's five hosts [measured]

Each host is a wrong delivery policy run against the native model. "Fails" counts replays with at least one wrong first delivery or a wrong native state. The removal sets are PX17's. Their sizes match PX17's report exactly.

| CV27 host | Fails of 8,793 | Cases removed | Kept | Fails after removal |
|---|---:|---|---:|---:|
| F1/W3: goto picture keyed by (parent, label) | 36 | Same-class switches: diagonal, three-child, seventh-edit | 8,757 | 0 |
| F2/W1: one picture pushed or popped per command | 336 | Partial returns, including the chain | 6,196 | 0 |
| F3/W2: Undo counted from the line top | 1,911 | Undos below the tip, including the chain | 5,244 | 0 |
| F4/M0b: counted Undo of 2 or more reads a depth snapshot | 896 | All switch replays | 1,793 | 0 |
| F5/W4: Redo serves the line top | 1,407 | Partial returns, including the chain | 6,196 | 0 |

All five pass the 240 inherited replays, as CV27 found.

My counts for F2–F5 are lower than PX17's (630, 3,549, 1,792 and 2,597). My hosts apply their wrong rule only on counted, signed or single commands. PX17's model maps addressed gotos along the line to the same transitions ("one transition for commands with the same semantics"). Both readings fail, and both pass once the named cases are removed.

Two of PX17's added hosts also fail here:

- `AE029-repeated-single` fails 7 of 8,793, PX17's count.
- `AE029-split-end` fails 1,190 against PX17's 595. My version also fires on two consecutive counted Redos.

## 5 · New wrong implementations and their classification [measured]

None of these is in the 836-line catalogue. I checked the host lines by text search and listed the AE029 history lines.

| ID | Wrong implementation | Result on 8,793 + 240 | Trigger shown | Classification |
|---|---|---|---|---|
| N1 | Cache pictures by the `edit.history.list` id (the snapshot address) and keep entries after the snapshot is released | 0 fails with a cache per replay. 8,792 of 8,793 fail with one cache across replays in one process whose sessions are dropped. | 40 edits at 16 levels. The 18th edit's trim (`history.rs:213–216`) frees the oldest snapshot, and the next `Arc::new` (`session/edit.rs:93,98`) reuses its address. The host then serves the freed state's picture (op 17). The correct host passes the same replay. | **New mutant, declared residual.** It triggers only when a snapshot is released: trim past the undo levels, Purge Undo, or project close or open. In the schedule the largest stack is 14 at 16 levels, and the schedule has no purge. This falls under "history beyond seven edits", "arbitrary command sequences" and "no credit for eviction timing" (sentences 244–245). Pass probability is 1 if every replay runs in a fresh process. **Goes to the catalogue.** |
| N2a | Resolve `{index}` against a host listing refreshed only when the state count changes | 1,460 fail (1,451 without the three-child cases); inherited 0 | First fail: goto by index to the discarded seventh result | **Fails cited clauses:** [Walk] "Replay separately by id and by freshly listed index" (sentences 180–181), the 49 sibling pairs (189) and [Switch] by refreshed index (211) |
| N2b | The same, but refreshed only on edits | 1,460 fail; inherited 0 | Same | **Fails** the same clauses |
| N3 | Position-keyed cache. On a switch it invalidates only from the divergence position to the old cursor, not the old line above the cursor. | 0 of 8,793 and 0 of 240 fail | Build two 7-edit lines. Undo 3 on the second line, switch to position 2 on the first, then Redo 4. The host serves the second line's position-6 picture. The correct host passes. | **New mutant, declared residual.** Every prescribed switch starts at a tip (sentences 180, 198 and 211). The trigger is "switch origins below the other tip" (sentence 244). **Goes to the catalogue.** |
| N4 | Index gotos serve a picture keyed by listing index | 60 fail (49 of 98 sibling replays, one per pair in index mode); inherited 0 | First sibling goto by index | **Fails** sentence 189 and [Branches] (198–199) |

I also tried the brief's "correct on every ordered pair, stale on a three-step return through a switch". Every three-command return that the schedule issues after a switch is checked at first delivery:

- switch, i→j, then completion to L;
- switch to L, Undo, then Redo back to L.

A host is stale on a return only if its stale entry is consulted outside these sequences. Examples are switch to i<L, step away, then return to i, or a fourth command after a switch. Those sequences are "arbitrary command sequences" (sentence 244), so they are residuals and not escapes. I found no host that is stale inside an enumerated sequence and still passes.

**Suggested catalogue lines (host, Walk):**

- `AE029-state-id`: "Key pictures by history state id and keep the entry after its snapshot is released." Source: CV29 §5 N1.
- `AE029-switch-range`: "On a branch switch invalidate cached line pictures only from divergence to the old cursor." Source: CV29 §5 N3.

N2a, N2b and N4 can be added as killed runner controls, but they are not needed.

## 6 · Stop condition under amended X70

Met:

- No finding escapes an enumerated closure.
- No wrong implementation passes outside the declared residuals with eight-draw probability above 0.05. Every history host above is either killed on the fixed schedule, so the draw has no effect, or triggers only inside a named residual.
- N1 and N3 are new mutants inside declared residuals. They go to the catalogue without a new round.

One non-blocking note for the writer. Edit ▸ Purge ▸ Undo (`edit.purgeUndo`, `cmd/edit.rs:957–961,1048`) is a history command the pinned host exposes. X71 lists only navigation operations, and the row leaves Purge Undo to "arbitrary command sequences". Naming it in sentence 244 would make N1's residual explicit.

C5's close-and-reopen in one process frees every snapshot. It may hit N1 by chance, but that depends on the allocator and earns no credit.

## 7 · Limits

- No app, guest, runner, RN2 mediator, cache tier, GPU, codec or EXR file ran. The history model replaces pictures with value states. PX17 measured the margin between distinct states in this schedule as at least 0.002247810364 linear; I did not recompute it.
- **Not recomputed (CV28's area):** plate admission, dense-line words, the 1,600 anchor placements, padding and corner policies, the ramp gaps, the converter random planes, the catalogue byte check and the 13 new catalogue lines, apart from the two hosts in §4.
- The schedule uses PX17's fixed order and its rotations. The eight supplementary orders differ only by rotation and draw. The schedule's closure logic does not depend on the order.
- **Probe hashes** (`LC_ALL=C sha256sum`, also in `~/.cache/cv29-1213/source.sha256`):
  - history probe: `Cargo.toml` `43498dd63077faea4839e9c84699798a7d79fbf3f01366c16a667a300cacd6da`, `src/history.rs` `611e9984ebef245059e7ee98a52af0fbb9584ba6a0a5b2aaa4fe1840ca0e7e8f`, `src/hosts.rs` `3f43a78f406c6389ea2658b520bd5971a56969325069ca20ae59fe7220990771`, `src/main.rs` `73c2120efc4bdd570a26dfadeca65e4eef238fc9cec90f8777ddeebfb3febb9f`;
  - its output, `run4.log`: `9e5c7cb1043c8251279db6c3097e8b5607d282c6c17f73fb05fd44bf9b12dc4a`. N1's first wrong picture changes from run to run because of the allocator; its count does not.
  - word probe: `src/main.rs` `44df1bd1ed2f08bb1fee190cd33617ec168a363167bdf985d1f75d7b2cb0b217`.
- **Run:** `TMPDIR=$PWD/tmp CARGO_TARGET_DIR=$PWD/target cargo build --offline -j 3`. No external research.

Verdict AE029: accept 3422376312644699
