# RB162 · NoteCraft NC095 round 1 · correctness review

**Reviewer.** RB162, claude-opus-5-5 high. **Role.** Correctness. **Started** 2026-12-13 22:20:29 UTC; **written**
22:31–22:40 UTC (`date -u`).

**Candidate.** NC095 in `work/P22-notecraft-gates/notecraft.tsv`, gate NG1/NC-R1. Hash **1ef437d5f4ab2d86**. I printed it
with `tools/xtask/target/debug/xtask joins docs --hash notecraft NC095 docs/system/plan/work/P22-notecraft-gates`
(plugins-home HEAD `100a987`). I read the row and the pinned source first. My findings were written to
`~/.cache/rb162-1213/own-findings.txt` before I opened `report.md`.

**Source.** NoteCraft `544156880190`, read with `git --no-lazy-fetch show` from `../main/notecraft`. Paths below are
relative to `crates/`. I did not run cargo in any app checkout.

**Short answer.** Reject. Two wrong hosts pass every case, the held clause and the null with probability 1 over eight
admitted draws (F1, F4). Neither falls under anything the row declares uncredited. Admission itself is sound: it reads
only the reference, and all eight draws are admitted.

## 1. Probes · measured

Both probes are dependency-free Rust crates under `~/.cache/rb162-1213/`, built with `-j 3 --offline`. TMPDIR and
target are inside that folder. There are no code comments.

| Artifact | SHA-256 |
|---|---|
| `probe/src/main.rs` | `e2ccbbfe7997ed28302654032f0afd5432499d0271fe5a94f6adddaad8efbe87` |
| `probe/Cargo.toml` | `835cea0d117664732d9e0d9f406e643abbf9a72d71efa9634d1a84445c74bee5` |
| `target/debug/rb162_probe` | `9546f871743aa9eb706ea0825e464275a0f982c8e9e9d34741817372a7699785` |
| `probe-output.txt` | `65c5bcee1c2b2aa822d900e9bea998b578498036c3db1879c5998b2b9d49fdd8` |
| `draws/src/main.rs` | `683dc080f57eea5a3a06e959398a6511dcb9712d76a8a866ada8117a69227095` |

The main probe copies four pieces of pinned logic exactly:

* `anchors::print` and `Anchors::find` from `model/anchors.rs:55–78,107–115`.
* `History::record`, the fold rule, Undo and Redo from `ui-egui/history.rs:90–118,155–170`, with PAUSE = 700 ms.
* The kind choice in `App::remember` from `ui-egui/app.rs:11504–11511`.
* `today()` from `ui-egui/followup.rs:59`.

Bodies, lengths and snippets are built from the row's formulas. The search tiers are modelled the way
`store/search.rs:337–389` keys them. It is a model, not the app.

## 2. Admission and draws · measured

The draws probe recomputes SplitMix64 for the eight seeds in report §4. All eight mixed words, Z values, orders and day
pairs match the report.

For every draw, all 36 directed single-coordinate edges change both the full body and the keep snippet. The longest
snippet is 93 characters, below `WIDTH = 120` at `store/search.rs:447`, so the whole text fits in the snippet.

Admission reads only reference bodies and snippets. It uses no candidate, fault or outcome. Because Z has a fixed width
of 8 hex digits, the rule admits every word, so no neighbourhood of the draw domain is excluded. **X70(7) holds, and an
admitted draw exists.**

The held draw varies only Z (2³² values). The order and both days are already covered by the fixed grid. Its kill power
is therefore limited to Z-dependent faults, which matches the row's "Z is a held challenge only".

## 3. Findings

### F1 · The command's history step can be Typing instead of Edit · passes with probability 1 · not declared

**Source.** Each history step records the body, blocks, boxes, caret, layout and a `Kind` (`ui-egui/history.rs:33–65`).
Two Typing steps in the same block fold into one if the second comes less than 700 ms after the first
(`history.rs:26,111–118`).

`App::remember` picks `Kind::Typing(caret block)` when three things hold (`app.rs:11504–11511`):

* the call is not marked as an edit;
* the number of blocks is unchanged;
* the caret stays in the block of the previous step.

The native ribbon pattern records a command as its own step: `remember_step` before, then `remember_edit` after
(`app.rs:5393–5400`). This follows issue #153: "never folds into the writing before it" (`app.rs:11463–11467`). The
frame loop records everything else through `remember(ed, false, …)` (`app.rs:16904`). A direct checkbox click
(SetTask, `pageedit.rs:4855`) is recorded there, so it can fold.

**Wrong host.** A host that applies the guest's Edit and leaves the frame loop to record it. The task command keeps the
block count and the caret stays on task i, so the step is stored as `Typing(i)`.

**Why every clause passes.** W never sets typing next to a command in the same block. In the W sequence:

* The first E follows the opening step, which is an Edit step.
* E(j) after Redo is in another block, so it is stored as Edit.
* Every other E follows an Undo, which starts a branch, and `record` never folds a branch.

The probe ran W in both orders, all four day pairs and three action gaps (0, 100 and 10,000 ms): **24/24 runs** had the
same body, history index, redo availability and whole stack for both hosts. V, L, G and N add no typing in P's editor.

**Where it fails.** Two cases, one Undo each:

| Case | Reference host (Edit step) | Frame-step host (Typing step) |
|---|---|---|
| T1: type "!" in task A, then E(A,4) 200 ms later, then Undo | A open, "!" kept, index 1 | A open, "!" lost, index 0 |
| T2: E(A,4), then type "!" in A 200 ms later, then Undo | A checked, index 1 | A open, index 0 |

In both cases the frame-step host makes one Undo remove more than the command.

**Declaration.** The row says nothing about how the command's step meets native edits next to it. "No one-command
multi-Undo or multi-Redo" is a different axis. The report's "No gesture timing or coalescing decides a step" (§3)
describes the walk; it is not a row declaration.

X70(4) leaves wall-clock host paths uncredited only when the runner cannot force them. This one can be forced: two
inputs in consecutive frames are far inside 700 ms, and the row already requires a controlled clock. X71 asks for
interacting pairs to be crossed or declared, and this pair (command × adjacent native edit in the same block) is
neither.

The two hosts give different Undo results, so at most one of them is right. Whichever one the row intends, the other
passes with probability 1.

**Fix.** State the step kind (my recommendation: one Edit step, as in the ribbon pattern), then add T1 and T2 to W for
each i,d with the other task open. Compare the stack, the index and the body after one Undo. Or declare the boundary
uncredited.

### F4 · A PageTexts entry keyed by path and length only · passes with probability 1 · not declared

**Source.** A PageTexts entry is reused only while the page's stamp is unchanged. The stamp is the name, length and mtime
of every file in the page folder and its `assets` folder (`store/search.rs:256–296`). The cache keeps one entry per
page (`search.rs:320,357–365`), and each settled fill replaces it.

**Wrong host.** It keys PageTexts by path and length and ignores the mtime.

**Why every clause passes.** The row searches at age 0 and at 3 seconds after every changed state, so every settled
fill comes from the state just before. A W action adds or removes the 18-byte suffix, so the stored length never
matches the next state. The flag swap, the prints and `updated` all keep their width. The probe counted 0 stale
PageTexts hits over all 8 schedules.

V and L also change length at every step. G deliberately keeps the same-length Omega write "before any settled search
cache fill" (report §5; row: "no prior settled entry"). The row also limits tier assertions to W, H and V.

**Where it fails.** A credited-only sequence: settled fill at x0 (step 9), then Undo and E(i,X) inside the 3-second
window, then settle and search. X0 has the same length as x0. The length-only host serves x0's texts, so the snippet
shows the old day. The native stamp catches the change, because the mtime moved by 20 s.

The probe skipped the settled search at step 10: **8/8 schedules** returned a stale snippet for the length-only key and
0/8 for the native key. A user who unchecks a task and checks it again with another date within 3 seconds sees this.

**Declaration.** None covers it. The report's key-closure limits list title, path, locale, assets, task text and date
ranges, not the fields of the stamp. The tier is forced, but whether its key tells states apart is never tested.

**Fix.** Add one schedule per walk with no settled search at step 10: at 00 query only at age 0. Then at X0 require a
fresh P PageTexts fill (`obs.route_trace@1`) and the X date in the snippet. The cost is one extra settled query set per
walk.

### F2 · The civil day ignores the local offset · passes with probability 1 · declaration unclear

**Source.** Native "today" is `(now + local_offset)/86400` (`ui-egui/followup.rs:59`, `model/time.rs:44–56`). The app
sets the offset from the OS at start (`apps/notecraft/src/main.rs:243`).

**Wrong host.** It captures the civil day in UTC.

**Why every clause passes.** The row fixes "Default desktop settings, UTC", so the offset is 0. The probe shows the
UTC-only host equals native `today()` at every walk second. Draws carry no instant and no offset.

**Where it fails.** At 2027-01-04T20:00:00Z with +05:30, native gives 2027-01-05 and the UTC host gives 2027-01-04.

**Declaration.** The row does not say whether the "controlled day source" stands in for the clock (the offset is still
applied) or for the civil day (the offset is bypassed). Either way this host passes. "No credit for other values" may
cover zones, and report §1 says production clock capture is still proof owed. I do not rest the verdict on F2.

**Fix.** Declare non-zero offsets uncredited in the row, or add one case at +19800 s near UTC 20:00.

### F3 · Caret restore is not compared · passes with probability 1 · presentation

`step_back` restores the caret together with the body, blocks and boxes (`app.rs:11405–11424`; the caret at 11420).
The row compares the "entire stack of body/block states, history index and redo availability", not the caret. It also
gives no reference caret after E. Every following E starts with a native selection, which hides a wrong caret.

A host that stores the E step with a wrong caret passes. Declare it uncredited, or compare caret block and selection
through `obs.native_state@1`.

**Boxes are vacuous here, not a finding.** The page is unarranged and the command never changes the block count, so
boxes cannot differ.

## 4. The brief's named implementations

| Wrong implementation | Result | Deciding clause |
|---|---|---|
| Flag and suffix as two history entries | Fail | W step 2: body is flag-only, index 1 not 0 (report "Split") |
| Undo restores only the flag | Fail | Not reachable through native `step_back`, which restores whole states. It needs an extra step, so it is the same as above: W step 2 bytes |
| Undo restores body but not caret | **Pass** | None (F3) |
| Undo restores body but not boxes | Pass, vacuous | Unarranged fixture; the command cannot change boxes |
| Command step recorded as Typing | **Pass** | None (F1) |
| Guest takes the date from the UTC store clock | Fail | W: the store clock is 2027-01-06, days 4 and 5 are required (report "Reclock") |
| Guest or host uses the store clock in a west-of-UTC zone | Fail | 48 of 105 quarter-hour zones see 2027-01-05 through the walk, which matches d=5 but fails every d=4 case in the fixed grid |
| Host captures the day in UTC, not local | **Pass** | None (F2) |
| Host re-runs the guest on Redo with a constant day source | Fail only through an observable | Same bytes. Caught by the extra dispatch and grant use without a selection in `obs.route_trace@1` and `obs.handoff@1` ("additional … promotion fails"). Named, so X69 is met |
| Stale PageTexts keyed by length only | **Pass** | None (F4) |
| Built index keyed by scope and length only | Fail | W: 16 stale Built hits over 8 schedules, all at E(j,9−dj) against the Redo state two steps back. The snippet date differs and the route trace shows a hit where a build is required |
| Built index reused after the suffix changes the tokens | Fail | W: tier assertion and snippet (report "StuckIndex") |
| Host calls the unchecked save (`store/page.rs:1056–1064`) after the outer check | Fail | G inner race: the direct `save_body_checked` writes Omega between the checks and the host overwrites it |
| `expected_body` passed to `page.save` but not via `run_with_page` | Fail only through an observable | Every body race is refused at the inner check with the same result. Only "native lock checks" in the H binding (`obs.route_trace@1`) shows the missing outer check. Named, so X69 is met; the rename race is caught by the identity guard |

**Writers.** The row requires `expected_body` at both comparisons: `run_with_page` (`engine/session.rs:300–315`) and
`save_body_with_layout` under `page_writer` (`store/page.rs:1069–1083`). The checked and unchecked saves both run
`paragraphs::follow` (`page.rs:1128`), so neither path leaves the prints stale.

## 5. Hard counterexample · stale fingerprints

The print hashes `blocks_to_text`, which includes the `[x] ` marker (`formats/render.rs:137–145`,
`store/paragraphs.rs:21–22`). Checking A changes FA from `021c42f78a259569` to `781e29001ad4abbc` (Z = 00000000).

A host that keeps FA stale still navigates correctly. `Anchors::find` misses on the print and on the nearest match, then
falls back to the stored block index, which is still 0. The probe gives `Some(0)` for both the stale and the fresh
print, so navigation by pin cannot catch it.

**What catches it: clause W.** It requires exact Markdown before storage and on disk, with "recalculate both prints",
and compares the closed tree bytes. The header line keeps its length (same width) but its bytes differ, so the first
changed save fails. V and the cold reopen catch it again. Pin navigation alone, as the brief suspected, would not.

## 6. Limits

* The models are not the app. Typing kind, caret and fold behaviour follow the pinned source (§1), but I did not run
  NoteCraft.
* I did not check the report's 36-fault ablation counts or the replay digests in §4. That is RB163's job. I recomputed
  only the eight mixed words and admission.
* I did not trace version snapshots (`store/page.rs:47–51,231–264`), the L link resolution, or the G rename and grant
  guards beyond the row text.
* F1's real-app result assumes the adapter records through the frame path or `remember_edit`. No adapter ships at the
  pin.

Verdict NC095: reject 1ef437d5f4ab2d86
