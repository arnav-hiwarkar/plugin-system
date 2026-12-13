# RB96: PD034 round 1 recomputation review

- Reviewer: RB96 (independent recomputation, not the correctness review)
- Written: 2026-12-13 20:33 UTC (from `date -u`)
- Row: PD034 in `docs/system/plan/work/P18-pdfcraft-gates/pdfcraft.tsv`
- Row hash: `f15b2a6d0148b0a2` (printed with `tools/xtask/target/debug/xtask joins docs --hash pdfcraft PD034 docs/system/plan/work/P18-pdfcraft-gates`)
- Pins: pdfcraft `80acbd07015b`; craft-libs `9888a585552d` (tree read from `../main/craft-libs`; writer blob `8ebe8081d21d` read from `~/.cargo/git/db/craft-libs-d830b991a08c6c3d`)

## Verdict in one paragraph

Every fixed-case figure I could recompute reproduces: C1 for page 1, the C2 anchor for page 0, the three C3 rotations (Rect, Matrix, content) and the C4 tie digits with the Rect values. The probe fails on a half-up writer and on a shortest-decimal writer. Two held draws replay identically from a splitmix64 generator that I ported from the writer's scratch probe. That generator is not in the report, though, and the report says it is recorded. The draws therefore cannot be replayed from the committed report. That is the blocking finding.

## Method

I read the row first, then the pinned sources, and I wrote my own probe before I opened the writer's report or probe.

Sources read (pinned revisions):

- `crates/model/src/lib.rs:118-127` (`view_matrix_for`, pdfcraft `80acbd07015b`)
- `crates/annot/src/modify.rs:41-45` (`n()`, the content number writer)
- `crates/annot/src/create.rs` (`normalize`, `rect` from `Shape`, `fit_thai_ink`, `num_array`). Rect values are stored as `Object::Real`. `fit_thai_ink` returns the box unchanged when the text has no Thai, so it does not move Latin boxes.
- `crates/annot/src/appearance.rs:1461-1500` (`draw_free_text`: `BBox` is `[0 0 dw dh]` with `dw,dh` swapped for 90/270; `Matrix` is `view_matrix_for(turn, rect)`), `1538-1600` (border and clip with `n(rect[0]+h)` etc., Tm at `rect[0]+pad` and `rect[3]-pad-size*reach`)
- `crates/fonts/src/shaped_text.rs:297-320` (`show_line` writes `1 0 0 1 {n(pen)} {n(y)} Tm`)
- craft-libs `crates/pdf/src/cos/writer.rs:83-103` (`write_real`: integer if whole and within i32, else `format!("{r}")`, shortest round-trip, no rounding)

Rust toolchain: pdfcraft `Cargo.toml` declares `rust-version = "1.95"`. Only rustc 1.99.1 (stable) and 1.100.0 are installed here. I ran the probe on both. Nothing here is 1.95.

## Probe

Path: `/home/ash/.cache/rb96-1213/probe/src/main.rs`. Dependency-free, no code comments. It implements `view_matrix_for`, the guest rect (`a·u+c·v+e` in that order), `write_real`, `n()`, the content builder C(B,T,s), and 15 checks. The writer mode is chosen by `RB96_WRITER` (`pinned` = `n()` as in `modify.rs:41-45`, `halfup` = half-up at three decimals, `shortest` = shortest decimal).

Commands (scratch and target under `~/.cache/rb96-1213/`):

```
export TMPDIR=$HOME/.cache/rb96-1213/tmp
rustc --edition 2021 -O -o target/probe-119 probe/src/main.rs
rustc +1.100.0 --edition 2021 -O -o target/probe-1100 probe/src/main.rs
RB96_WRITER=pinned  ./target/probe-119
RB96_WRITER=halfup  ./target/probe-119
RB96_WRITER=shortest ./target/probe-119
RB96_WRITER=pinned  ./target/probe-1100
```

Output, pinned writer, rustc 1.99.1 (exit 0):

```
PASS C1 p1 rect
PASS C1 p1 content
PASS C2 p0 rect
PASS C2 p0 content
PASS C3 r90 rect
PASS C3 r90 matrix
PASS C3 r90 content
PASS C3 r270 rect
PASS C3 r270 matrix
PASS C3 r270 content
PASS C3 r180 rect
PASS C3 r180 matrix
PASS C3 r180 content
PASS C4 rect
PASS C4 content
writer=pinned-n checks=15 failed=0
```

Output, pinned writer, rustc 1.100.0: `writer=pinned-n checks=15 failed=0` (exit 0).

Falsifiable test, half-up writer (exit 1): 14 pass, and `FAIL C4 content` with got `54.563 72.75 89 19 ... 54.063 72.25 90 20 ... 57.063 78.45` against the row's `54.562 ... 54.062 ... 57.062`. The C4 rect still passes, because `write_real` is not affected.

Shortest-decimal writer (exit 1): `FAIL C3 r90 content`, `FAIL C3 r270 content`, `FAIL C3 r180 content`, `FAIL C4 content`. Under this writer C3 Tm prints `6.199999999999999` where `n()` prints `6.2`. So the content writer choice matters on the rotated pages too, not only at C4.

The row's own fixed-case values reproduce with `n()`. The probe therefore passes on the row as written and fails when C4's tie rule is removed, as the brief requires.

## Fixed-case figures

| Case | Recomputed | Row | Result |
|---|---|---|---|
| C1 page 1 (crop origin 36,48, rot 0) | Rect `[54 72 144 92]`; content `54.5 72.5 89 19 re S`, `54 72 90 20 re W n`, `57 78.2 Tm` | same | match |
| C2 page 0 (crop origin 0,0) | Rect `[18 24 108 44]`; anchors differ by (36,48) | same | match |
| C2 page 0 content (derived, not printed in row) | `18.5 24.5 89 19 re S`, `18 24 90 20 re W n`, `21 30.2 Tm` | not printed | derived, matches the formula |
| C3 r=90 | Rect `[532 66 552 156]`; Matrix `[0 1 -1 0 552 66]` | same | match |
| C3 r=270 | Rect `[60 636 80 726]`; Matrix `[0 -1 1 0 60 726]` | same | match |
| C3 r=180 | Rect `[468 700 558 720]`; Matrix `[-1 0 0 -1 558 720]` | same | match |
| C3 content (all three) | `0.5 0.5 89 19 re S`, `0 0 90 20 re W n`, `3 6.2 Tm` | same | match |
| C4 Rect | `[54.0625 72.25 144.0625 92.25]` (write_real) | same | match |
| C4 content | `54.562 72.75 89 19 re S`, `54.062 72.25 90 20 re W n`, `57.062 78.45 Tm` | same | match |

Matrix for C3 uses `view_matrix_for(r, R)` with R the Rect. The `view_matrix_for` argument is R, not the crop. I checked this against the pinned `appearance.rs:1488` and `:1610` path.

## C4 tie counterexample: which writer rounds which way

The content numbers do not go through craft-libs. They go through pdfcraft's own `n()` (`modify.rs:41-45`), which is `format!("{:.3}")` with trailing zeros trimmed. The /Rect values do go through craft-libs `write_real` (`writer.rs:83-103`), which prints shortest round-trip with no rounding.

- Exact binary ties in C4: 54.5625, 54.0625 and 57.0625 are k/16, so each is exact. At three decimals each is a tie: `54.562|5`, `54.062|5`, `57.062|5`.
- Pinned `n()` (Rust `{:.3}`) rounds these to even on rustc 1.99.1 and 1.100.0: 54.562, 54.062, 57.062. The row's expected digits match this writer.
- Half-up writer: 54.563, 54.063, 57.063. The row does not match this; the probe fails it.
- Shortest-decimal writer: 54.5625, 54.0625, 57.0625. The row does not match this; the probe fails it.
- Dictionary /Rect via `write_real`: 54.0625, 72.25, 144.0625, 92.25 with no rounding. Matches the row.

Limit: the even-tie direction is measured on rustc 1.99.1 and 1.100.0 only. The pinned MSRV is 1.95, which is not installed here, so the tie direction on 1.95 is **unverified**. It has to be confirmed with the pinned toolchain before the gate run.

## Held draws

The row's H clause says the gate runner draws eight times with its own generator and records the generator, each seed and every drawn value. The report (`report.md` line 61) says the same: "recorded generator, seeds and every drawn value". The committed report records seeds (`0x5018121300000000` to `…07`) and one example draw. It does not record the generator, the admission predicates in code form, or the printed values. The printed values are in `~/.cache/p18-1213/probe-out.txt`, outside the repository, and the generator is in `~/.cache/p18-1213/probe/src/main.rs:1297-1302` and `:1358-1407`.

I ported the generator from that probe source and the admission rule from the row text, into `/home/ash/.cache/rb96-1213/held/src/main.rs`, and ran it:

```
rustc --edition 2021 -O -o target/held-119 held/src/main.rs
./target/held-119
```

Results:

- Seed `0x5018121300000000`: 3 candidates rejected before admission (matches the report). My Rect for the 180° page is `[351.5229999999999 532.3275 485.99679999999995 552.3193]` (matches the report's example).
- Seed `0x5018121300000001`: 12 rejected before admission (matches the report).
- Full output for both seeds (4 pages each) is identical to the writer's `probe-out.txt` lines 2-11, checked with `diff`.
- Not replayed: seeds `…02` to `…07` (6 of 8).

So both replayed draws reproduce from the generator. The problem is that the report does not carry that generator.

## Findings

1. **Held draws are not replayable from the committed report (blocking under the brief).** The report claims "recorded generator, seeds and every drawn value" (`report.md:61`), but it records only the seeds and one example. The generator (splitmix64, constants at `probe/src/main.rs:1297-1302`, seed `0x5018121300000000 + i`, shuffle and per-page draw order at `:1358-1407`) and the printed values are outside the repository. Fix: put the generator spec and the eight printed draws into `report.md` (or the row's H clause), then re-check.
2. **Tie direction unverified on the pinned toolchain.** Verified on rustc 1.99.1 and 1.100.0 only. Needs confirmation on 1.95 before the gate run.
3. **Admission port note.** The writer's admission adds a check (`n3(v) == shortest(v)`) that the row does not state. It cannot fire for values with more than three fractional digits, so it does not change the draws. My port omits it. Not a row defect.
4. **Binary32 is caught only by H.** C4 values are exact in binary32, so the fixed cases do not catch a binary32 /Rect writer. The row says so ("RectF32 … held only" in the report), so this is declared, not a new fault.

## Not checked (limits)

- The pinned appearance build and C agreement (X70 (6)). I did not run it.
- Reopen and empty-repair-log checks, and display-bytes equality.
- C2's Undo and the stale-save check: I read `write_incremental` only for `/Prev`, `ensure_id` and the stream/table split. The xref stream layout at `writer.rs:332+` was not read.
- C5 (refusal on /P bit 6 clear) and C6 (encrypted save). I did not read `crates/engine/src/edit/run.rs` or the encryption path.
- `/Annots` lists, `/Resources /Font /Helv` dictionary, `/F 4`, `/Subj`, `/DA`, `/Q`, `/BS`, `/RC`, `/DS`, `/NM`, `/M`.
- Passing wrong implementations beyond my fixed-case checks. I checked the fault axes that the fixed cases target (anchor origin, rotation direction, BBox swap, matrix source, rounding of ties and shortest decimals). I did not search for new classes of wrong host.
- Held draws `…02` to `…07`.
- The lead's steer about the verdict rule (received mid-task) is not what the brief says. I applied the brief's rule.

## Verdict

Verdict PD034: reject f15b2a6d0148b0a2
