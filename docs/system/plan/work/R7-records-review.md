**Decision: reject both studies.** GridCraft has 3 of 15 sampled rows wrong and MailCraft 3 of 15. Each is over the limit of 2, so both go back for a rewrite.

# R7 review of the W3 GridCraft and MailCraft joins

13 December 2026, 14:07–14:13 UTC by `date -u`. Desk review by R7 (Claude Opus 5.5). Nothing was built, run or fetched.
The worksheet [R7-records-review.tsv](R7-records-review.tsv) has one verdict per row and the proposed cells.

## Result

| Study | Wrong / 15 | Rate | Doubtful | Wrong IDs |
|---|---:|---:|---:|---|
| GridCraft | 3 | 20% | 3 | GC026 (a), GC028 (b), GC122 (b) |
| MailCraft | 3 | 20% | 4 | MA005 (b, hidden network dependency), MA115 (b), MA126 (b) |
| **Total** | **6 / 30** | **20%** | **7** | |

Doubtful rows are not counted as wrong. They are GC031, GC019 and GC115 (b), MA028 and MA044 (e), MA134 (d) and MA056 (c).
No sampled row failed class c or class d outright.

Most of the wrong rows have the same flaw, class b. The positive test uses a capability the row itself marks `missing:`, and gives no smaller supported case. W3's guide allows this: "a check involving a missing capability is a target for that route". R5's class b does not. The rewrite should adopt one rule: a positive test may only use operations the API chapters define. A missing capability gets its own test, phrased as a refusal.

## Sampling (rerunnable)

- Joins at sha256 prefixes: gridcraft.tsv `93b72352aa48cdfd`, mailcraft.tsv `8068b6a2957085ff`, seams.tsv `98c1cc6f6c918ccc`, soundcraft-protools.tsv `d5da50ac7917c976`. plugins-home head `6b3904e`.
- For each study, hash every ID as SHA-256 of `R7:<study>:<id>`, with no trailing newline (`printf`). Sort the hex digests ascending and take the first 15.
- GridCraft: GC081 GC026 GC063 GC040 GC109 GC111 GC031 GC115 GC122 GC017 GC134 GC043 GC028 GC019 GC064.
- MailCraft: MA115 MA049 MA027 MA111 MA028 MA019 MA134 MA022 MA048 MA044 MA052 MA065 MA056 MA126 MA005.

## Findings that change the picture

1. **GC122 is still wrong. W3 marked it fixed.** The positive needs the native table to end as exactly 2 columns × 1 data row after two rows are replaced. Shrinking the table needs `missing:table-resize`. Native `table_resize` exists at `607466faeaf4` (`crates/engine/src/cmd/extra/data.rs:4`), but document-api §7.6 has no resize call. Fix: keep the table's size unchanged in the test, and refuse a resize.
2. **MA005 hides a network dependency in a blocked row.** Deals D1 and D2 exist only in Zoho. The scopes have no picked local snapshot. Reading them is `missing:crm-deal-read` under `network(crm)`, so the positive test cannot be set up offline. R3 and W3 both passed this row.
3. **GC026 passes an objective-ignoring plugin.** For "maximize 2x on 0..4", the answer is the upper bound, so a plugin that ignores the objective passes. A binding side constraint fixes this: B1 = 3x ≤ 10 gives x = 3.
4. **GC028, MA115 and MA126 test missing features.** GC028 runs a model language marked missing. MA115 attaches a PDF but draft attachment binding is missing. MA126 converts a document and previews a signature request, and both are missing.

## Hard counterexample check (MailCraft fixture sources)

- MailCraft reads attachments and older bodies from the content folder beside the mailbox file, with no remote fetch:
  - `Session::content` at `crates/engine/src/session.rs:3032`;
  - `ContentSource` at `crates/engine/src/io.rs:279`;
  - `store::Content` at `crates/engine/src/store.rs:3025`, all at `fc280110faa7`.
- So the fixtures of the partial rows MA048, MA049, MA126 and MA056 are local. None of the 8 sampled partial rows hides a sync dependency.
- The only hidden network dependency is in blocked row MA005. MA044's "channel C8" is doubtful: it is either Slack data or a typed label.

## Class e (MailCraft blocks)

- Six of the seven sampled blocks are clean policy blocks: MA027, MA019, MA022, MA044, MA065 and MA005.
- MA005's block is right, but its positive test is wrong (finding 2).
- MA028 (Calendly) is doubtful under class e. Its own positive test, two free times inserted into a draft, is a useful local result. W3 assigns that slice to MA105, so the block stands only if the evidence cell points there.

## MA134 seam note (class d, doubtful)

- At `fc280110faa7`, `tasks.rs:113–127` puts a task made from a message into that message's account when the account keeps to-dos, and that account syncs with Microsoft.
- A task stays local only with account 0 (`kept_here`, `local_only`).
- The row says "local task" but never tests that the task stays out of sync. The proposed acceptance adds that check.

## PT049 corrected row (proposal only; joins not edited)

- **Problem.** The current acceptance cell puts the positive test after `null:` and names no input or edit route.
- **Routes used.**
  - `tool.pointer` (kinds.md `tool.pointer@1`; listed at L2 in the soundcraft.md slot table).
  - Document-api §7.7 `points` and `automate` on one armed pan lane.
  - Cancellation on capture loss from ui.md §5.7.
- **Pinned evidence** at `6d26c3317e52`:
  - `crates/mix/src/automation.rs:168` `pan_at` reads `AutoParam::Pan` lanes when `automation_mode.reads()`.
  - `pan_segment` samples pan on a 64-sample grid.
  - `crates/ui-egui/src/edit_window/automation.rs:70,94` has `breakpoint_at` and `automation_id` (`"pan"`).
- **Calibration.** Native pan is a scalar, not degrees. So the proposal checks against a calibrated map and adds `missing:pan-gesture-calibration`.
- **Kept out of scope.** Object delivery stays a separate gap, and live write during playback is refused.
- The full cell set is in the worksheet row `PT049`.

## Not verified

- No product page was reopened. Product workflow claims rely on the row evidence and A2.
- The doubtful verdicts are judgement calls. A second reviewer may count GC031 and GC019 as wrong under a strict class b. That would raise GridCraft to 5 of 15 and does not change the decision.
- The decision is sensitive at the margin. Each study sits at 3 wrong against a limit of 2, so moving any one wrong row to doubtful would drop that study to 2 and it would pass. The definite rows are GC122 and MA005, which follow directly from the row text and the pinned source. They also include MA126, whose positive test names two `missing:` operations. GC026 and GC028 are the softest calls.
