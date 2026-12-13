# X71r · Independent review of the proposed X71 rule

**13 December 2026, 20:36 UTC** (`date -u`). Source review only. I read `RULES.md` and `AGENTS.md`, the X71 ledger entry, and the named evidence. All host evidence below is from the stated revision; no app ran.

## Verdict

Adopt with changes. CV25 supplies the deciding observation: a Redo-only stale cache key passes PR071 and AE029 on 10,000 of 10,000 modeled walks because neither walk issues Redo (CV25-gates-confirm.md, “Finding 1”). That is an escape from the claimed cache-class closure, not a residual. RB87 independently shows that naming two axes is not evidence that their joint setting is tested: its unit-green fault at strength 0.75 passes every required input (RB87-lc-review.md, “An enumerated primary at a legal strength escapes”).

(a) is necessary, with an applicability limit: require only one-command operations exposed by the pinned host, and name unavailable operations uncredited while withdrawing the affected class’s closure claim. A row cannot claim its cache class is closed if it never tests an exposed history operation that can restore that class.

(b) needs a writer-checkable proof. “The checker factorises” is not decidable from a row’s assertion alone. For each omitted pair, the row or linked report must name the invariant and show why the observed result for the pair follows from its separate checks. Otherwise enumerate the pair’s full product or a strength-2 covering array that includes every level-pair, and keep higher-order interactions uncredited unless they are tested.

## History commands at the pins

| Host and revision | Exposed history command(s), source | Multi-step Undo or Redo in one command? |
|---|---|---|
| EffectCraft, `c365cc90aa69` | `edit.undo` and `edit.redo`, `crates/engine/src/cmd/edit.rs:965–966`; `edit.history` accepts `steps?: n` and `redo?: n`, `crates/engine/src/cmd/app_more.rs:87–107,733`; `edit.history.goto` also accepts `steps?`, `crates/engine/src/cmd/edit.rs:1059–1065`. | Yes. Include the host’s multi-step history command(s) when the credited class can reach them. |
| FilmCraft, `05825bc05f5a` | `edit.undo` and `edit.redo`, both with empty params, `crates/engine/src/commands.rs:2239–2240`. | No one-command multi-step form found in the registered history commands. |
| MaterialCraft, `66008fcf601f` | `edit.undo` and `edit.redo`, `crates/engine/src/document_history_commands.rs:45–53`; optional `document` selects one package. | No. Each command calls one `undo_document` or `redo_document`; no step count is accepted. |
| AniCraft, `3466648aa806` | `edit.undo` and `edit.redo`, `crates/engine/src/cmds_file.rs:123–124`; params are `{}`. | No. |
| PDFCraft, `80acbd07015b` (checkout HEAD `80acbd07015bf99c396e170c260bbf323f1605fe`) | `edit.undo` and `edit.redo`, `crates/engine/src/commands.rs:209–210`. | No multi-step parameter or history command found in the command registry. |
| MailCraft, `d5f3bbfe5aca` (checkout HEAD `d5f3bbfe5acadac12db3ccb5381d8485bd2db382`) | `edit.undo` and `edit.redo`, `crates/engine/src/cmd/edit.rs:26–43,98–113`; handlers each call one session operation. | No. |
| GridCraft, `b47485df8184` (checkout HEAD `4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b`) | `edit.undo` and `edit.redo`, `crates/engine/src/cmd/edit.rs:80–81`; each accepts `steps?: 1`, and the handlers loop over that count at lines 195–220. | Yes. |

The word “multi-step” should mean one host command that moves more than one history entry. Repeating a single-step command in the runner is not equivalent evidence. EffectCraft’s branch-history command is broader than a linear undo stack, so its row must list which history command and state path it exercises.

## Hard counterexample and falsifiable check

The proposed rule catches the hard counterexample if it explicitly requires a multi-step Undo whenever the host exposes one. A Redo that re-applies the edit and computes a fresh key passes its own comparison; the stale snapshot key is exposed by the first delivery after a multi-step Undo. EffectCraft and GridCraft expose that operation. Where no such command exists, the rule must not demand it; the row must state that it is unavailable and withdraw the affected closure claim. The current X71 draft names multi-step Undo, so its core idea catches this mutant, but the rule should say “one host command” and distinguish unavailable operations as above.

A strength-2 covering array does not close a three-axis fault. For binary axes A, B and C, the four rows 000, 011, 101 and 110 cover every pair of levels on every pair of axes, yet never include 111. A fault triggered only by A=B=C=1 passes all four. X71 should state that three-or-more-axis faults remain uncredited unless their full interaction is tested. X70 already declares this residual in the joins README; X71 should preserve it explicitly rather than imply a strength-2 array closes it.

## Smallest writer and reviewer wording

> For each credited cached or history class, issue every applicable history operation the pinned host exposes as one command: single-step Undo, single-step Redo, and a multi-step Undo or Redo only where the host provides that operation in one command. Compare the first delivery after each command. Name unavailable operations uncredited and withdraw the closure claim for any affected class. For every pair of enumerated axes, either test the full product or a strength-2 covering array containing every level-pair, or give a row-specific, checkable invariant proving the pair factorises. Unproved pairs and faults requiring three or more axes are uncredited.

This ties operations to the class whose closure is claimed, uses evidence visible in the host’s command surface, and prevents “factorises” from being a reviewer’s unsupported impression.

## Estimated added requests per draw

These are first-delivery comparisons, not measured app requests. Counts are per sink walk unless stated. The actual rows repeat walks across sinks and cache paths.

| Row | (a) History | (b) Interacting axes |
|---|---|---|
| PR071 | Seven cached classes are listed as the closed classes (PR071 row, `[Walk]`). FilmCraft exposes only single-step Undo and Redo, so the gross addition is 7 × 2 = **14 comparisons per sink walk per draw**. There is no multi-step command to add at this pin. | The row already schedules 448 binary transitions for its seven classes, which covers every pair of those binary class settings (X70r-convergence.md §2; PR071 row’s 448-subset-transition admission). So the added cost for those pairs is **0**. Any other pair needs a written factorization proof or added coverage. A deliberately conservative example is translation × strength: 288 translations × 28 legal strengths = **8,064 settings per sink** if that pair cannot be proved to factor. This is a bound for that pair alone, not a claim that all 8,064 are needed. |
| LC082 | Six cached classes S, E, F, Y, O and V are walked (P14-lightcraft-gates/report.md:247–251). It already has one Undo/Redo sequence on a combined edit, but not per class. The class-by-class gross addition is 6 × 2 = **12 comparisons per walk**. H runs 17 separate walks per draw, so budget **204 additional comparisons per draw** across those walks. The LightCraft pin exposes single-step `edit.undo` and `edit.redo` (`crates/engine/src/cmd/edit.rs:7–11`); `history.restore` selects a saved step (`crates/engine/src/cmd/develop.rs:1649–1660`), not a multi-step Undo/Redo command. | RB87’s demonstrated missing pair is exact swatch × strength. Its proposed minimum adds the unit-green sample at all 44 strengths, both picks and all three source widths: 44 × 2 × 3 = **264 first-delivery comparisons per fixed sweep** (RB87-lc-review.md, “Minimal fix”). If required independently on each of H’s 17 sink walks, that is **4,488 comparisons per draw**. The row batches samples into full planes, so these are request/comparison counts at each strength/pick/width, not one request per pixel. Other nonfactorized pairs have no defensible total until the row names its axis levels and proves which pairs factor. |

The 204 and 4,488 figures are conservative gross additions under the current “repeat each walk per sink and cache path” row. Existing combined-history and single-class coverage can reduce them only when the row shows that the same request satisfies the class-specific first-delivery comparison. The row’s run costs are paper estimates; no host or gate was executed.

## Limits and summary

I verified command declarations from pinned source with read-only Git object queries. I did not execute a host, row, checker or covering-array generator, and I did not independently recompute the full LC082 walk matrix. The cost counts are arithmetic over the cited row/report quantities.

Summary: seven requested host command surfaces checked; two pins expose one-command multi-step history; one demonstrated pairwise interaction gap and one three-axis covering-array counterexample recorded.

Verdict X71: adopt with changes
