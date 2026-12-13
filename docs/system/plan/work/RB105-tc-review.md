# RB105 · TextureCraft TG174 round 4

**No passing wrong implementation found outside the declared residuals.** Every new figure I checked reproduces, and so do all eight records. RB83's two faults are closed. RB84's figures hold for these draws. One admission check still filters on a rounding fault. It rejects about 24% of draws in my model, but it changes no outcome. Move it out of admission (one sentence, §4).

**Paper, source and measured · 13 December 2026, 20:44–20:56 UTC.** `xtask joins docs --hash texturecraft TG174 docs/system/plan/work/P15-texturecraft-gates` prints `68afe32bc9dc5a7c`, matching [TC-S1](P15-texturecraft-gates/gates-texturecraft.tsv#L2). I read [TG174](P15-texturecraft-gates/texturecraft.tsv#L95) and noted my findings before reading [report.md](P15-texturecraft-gates/report.md#L3) "Round 4". App paths start at `plugins-texturecraft@9db7c11ba5a5/crates/`. Rules: [X70 amended](../README.md#L71), [X71](../LEDGER.md#L567) with its [review](X71r-review.md#L35). Probe: `/home/ash/.cache/rb105-1213/probe/src/main.rs`, SHA-256 `a144ef0ec3126c8a91b680fbf8cde46a942b0d342f773924a3a27507bf154315`. Output: `/home/ash/.cache/rb105-1213/probe.log`, SHA-256 `6b4968d798dea6d6a052845ecd0b90f07ce3560bc7137b81a08bbb22ebd8dfe7`.

## 1 · Endpoint pairs

**Paper and measured.** The row's pair battery covers all 90 ordered pairs (a,b) from −2 through 7 px. It runs them in both directions, from all six covering states, on V, B and E separately. Each pair starts from a fresh commit of a and a warm read. The counts reproduce: 90 × 2 × 6 × 3 sinks × 8 draws = **25,920** sequences. The chart set changes on 2 × 8 × 2 = 32 pairs per direction, giving **9,216** sequences. Forward support is k∈[−12,e]. Reverse support is k∈[−1−e,11], which at e=−2 and −1 lies on chart 1002 only. RB83's −1→0 append is now a listed pair on every sink.

| Probe of the brief | Result | Deciding clause |
|---|---|---|
| Three-step endpoint sequence a→b→c (e.g. a host that sets its "crosses the seam" flag only at commit) | **Passes, declared uncredited** | "triggers involving … edit adjacency are uncredited"; "arbitrary adjacency … uncredited". Every pair starts from its own commit ("No other prior edit is required"). |
| Chart crossing wrong on one sink only | **Fails** | "This is 90 pairs times two directions times six states on each of V, B and E per draw." X71 S–T: each command runs on each sink. |
| Cold path: a commit delivered cold at any a | **Fails** | "Compare the first delivery at a" for all 10 endpoints, both directions and six states. |
| Cold path: an edit while the sink is unprimed (for example after restore or `file.open`, before any delivery). A host that overwrites a pending full rebuild with the edit's dirty set leaves pre-restore content stale. | **Passes with probability 1. Declared only loosely**, through "arbitrary adjacency" and "Cache coverage is limited to observed in-memory source reads". Every row edit follows a prime. | Suggested sentence: "Edits applied before the first delivery after a restore or open are uncredited." Alternatively, run the −1→0 append once per sink straight after case 9's `file.open`. |
| Undo of an endpoint edit that changes the chart set (−1↔0) | **Passes, declared** | "arbitrary endpoint pairs under Undo or Redo" are uncredited. A class-blind history repad still fails. Direction Undo at e=−2 and −1 swaps 1001-only and 1002-only support, and runs at every endpoint. |

## 2 · Height by flow

**Paper and measured.** The 17 × 9 grid is complete: h=−2+i/4 mm against f=j/8. Five plates per flow and three sinks give **135** plates. Per sink, Height has 17·9·2 = 306 dabs, colour 3·17·9·2 = 918 and mask 9·9·2 = 162, for **1,386** per sink and **4,158** in all. The stated gaps match the grids: δH=0.25 mm, δf=δm=1/8 and δRGB=1/16. Both plate mates are correct: k=−3 → x=205 and k=3 → x=51.

- **Near both ends.** A guest wrong only on (1.75,2)×(0.875,1) sits in one grid cell, so it is declared. The walk still catches it often. State 1 draws H∈[1.61,1.91] and f∈[0.85,0.94], and covering states 01111 and 01110 hold both at state 1. The chance per draw is (0.16/0.30)·(0.065/0.09) ≈ 0.385, so the eight-draw pass chance is ≈ 0.02 (paper). A sub-cell such as (1.92,2)×(0.95,1) escapes and is declared.
- **Wider than δ.** I found no gap wider than its stated δ on any plate, chart or sink.
- **Other value pairs.** Height × mask, Height × RGB and joint RGB lanes are not gridded. Example: a guest wrong only on h∈(1.0,1.45) mm × m∈(0.45,0.66) passes with probability 1. That rectangle is wider than both δ. The Height plate uses unit mask, the mask plate uses neutral Height, and no fixed mark or drawn level falls inside. This is **declared** ("simultaneous channel nets … uncredited"; "The sole numerical range claims of this net are its sampled values and these gap bounds"). Under X71 these unproved pairs are uncredited. The row's X71 axis list (E, D, C, K, H, F, S, T) omits RGB and mask as value axes. Naming H–M and H–RGB there would remove the doubt.

## 3 · History

**Source.** `engine/src/view_cmds.rs:80–125` registers `edit.undo` and `edit.redo` with `{steps?: 1 (as many as there are)}`. They return `{undone|redone, steps}`. `repeat` (lines 112–124) calls `Session::undo` or `redo` up to `steps` times, synchronously, and stops early when history runs out. `engine/tests/session.rs:174–195` covers steps 2, 99 and 1,000,000. The row's citation is correct. TextureCraft belongs with EffectCraft and GridCraft in X71r's table as a host with multi-step history in one command. The comment at view_cmds.rs:113 says the History panel uses this same command for jumps of any depth.

| Probe of the brief | Result | Deciding clause |
|---|---|---|
| Stale state after two-step Undo or Redo at e=1 (either position, any class pair) | **Fails** | 30 ordered pairs × 6 states × 2 directions × 3 sinks × 8 draws = **8,640**. Each compares the first delivery after the whole command, and requires `steps=2` and the stack order. |
| Two-step Undo that crosses a chart boundary | **Passes, declared** | Every jump state touches both charts: forward e=1 covers k∈[−12,1], reverse covers [−2,11], and endpoint moves 1→2 or 3. "a history jump starting at another endpoint" is uncredited. |
| Steps of three or more (the History panel's own path) | **Passes, declared** | "Step counts above two … are uncredited." X71's letter is met by steps=2 ("a multi-step Undo"). Adding steps=3 would cost one more jump per ordered triple. |
| Faults needing three axes (X71 residual) | **No escape at e=1** (measured) | The row's residual says "three or more *other* classes", which is narrower than X71's "three or more axes". So I enumerated every (edited class, start value, two other binary classes) triple. The six states, the per-component "and back" steps, the pair battery and the one-flip jump starts cover **all** of them at e=1 (`missing … 0`). At other endpoints such a fault needs a fourth axis (E), so it is declared. |

## 4 · Admission

**Paper and measured.** The explicit catalogue filter from round 3 is gone. Round 4 says "Draw admission is reference-only" and "The catalogue supplies no filter". The inherited sentence **"Also admit only if rounding each float class alone to binary16, 0.01 and 0.005 produces a change greater than two stored codes …"** (report step 2) remains. It is the round-3 catalogue entry "round inputs to binary16", widened to two decimal grids. That conditions admission on a fault, which [X70(7)](../README.md#L71) forbids. It also contradicts the row's own "Keep the plate and arithmetic faults as independent fixed or unconditioned eight-draw controls".

- **It is active.** My stored-word model reproduces the writer's result: seed `…5036` attempt 1 fails only on Height binary16, with a largest change of exactly 2 codes. Over 200,000 unconditioned attempts it rejects **23.9%**: 23,842 on Height binary16, 18,750 on mask binary16 and 7,975 on flow binary16.
- **It is redundant.** Fixed witnesses already kill Height and flow rounding. h=±1.998535 mm stores 65,511 and 24. Binary16 inputs give 65,503 and 32, and the 0.01 grid gives 65,535 and 0. The flow tie `0x3e7ffb00` must store exactly 16,383, while binary16 gives 16,384. Without any conditioning, the eight-draw pass chance on stored words within 1 code is at most **5.8×10⁻¹²** for every class and grid: RGB 0, mask binary16 2.0×10⁻²⁰, flow binary16 9.6×10⁻²⁵.
- **So no wrong implementation gains from it.** The bias only adds kills of faults that are already killed. Under a compliant rule, record 6 would be attempt 1 rather than 2. I did not check that attempt against steps 1 and 3.
- **Fix (one sentence):** "Drop the reduced-precision condition from admission and run it as an unconditioned eight-draw control."

## Hard counterexample: RB84's draw-2 flow

**Measured.** All eight records regenerate exactly from `seed(d)` with the report's generator: y, direction, endpoints, walk order and all 18 binary32 values (`regenerated_equal=true` ×8). The records' SHA-256 matches `1d50e52b…3a07`.

- **Draw 2.** The record's flow is `0x3f416a48`. At k=−12 (even, unit mask) it gives coverage **49,514** and red **15,421**. RB84's 40,269 and 12,541 come out only when the mask word `0x3f1d4d1f` is entered as flow. The writer's correction is right.
- **RB84's ties.** Its arithmetic ties do not depend on draws: 16,383, 32,768, 24 and 65,511 → `0xbbfe` and `0x3bfe`, 32,767 → `0x8100`, 1,015 and 7,908. The correction changes none of them. Its draw-1 values (30,294 and 7,886) and its eight e=3/e=7 history pairs reproduce. Draw 2's pair (9,475 and 15,421) already used the correct flow.
- **The e=3/e=7 pairs.** Those pairs hold only with mask parity on the oriented q. Under the round-3 world-k mask, both directions give the **same** gutter pair at e=3 and e=7 in all eight records, because both sources are covered either way (draw 1: (7,886, 11,283) both ways). RB84's statement that reversal swaps them was therefore not true of round 3. The direction-Undo mutant still failed at e=2, where every record differs: draw 1 gives (0, 11,283) forward and (7,886, 0) reverse.
- **Round 4.** The new ordered-mask fixture gives exactly RB84's swapped pairs on all eight records. The original world-mask battery is kept. RB84's accept therefore holds for round 4's draws.

The fixed case values also check out on paper. At e=2 under the case-1 recipe, x=51 and 204 read (0, 49,151) forward and (24,576, 0) reverse. In case 3, the first Undo reads 0 at x=50 and 24,576 at x=205, and Redo reads 49,151 and 0.

## Limits

- **Measured with paper models only.** I did not run TextureCraft, the guest, native history, V textures, flatten, the PNG writer or the MaterialX reader. These await X69.
- **Not rerun.** I did not rerun the writer's 25,920-sequence reference, its catalogue or its ablations. I checked their counts by arithmetic. My admission model covers stored words only, so the real step 2 has more witnesses.
- **Build.** The probe ran with `cargo +stable run --release --offline -j 3`, with TMPDIR and target under `~/.cache/rb105-1213/`, on x86_64 Linux. Clippy with warnings denied reports 7 style lints in the scratch probe. I did not fix them.

Verdict TG174: accept 68afe32bc9dc5a7c
