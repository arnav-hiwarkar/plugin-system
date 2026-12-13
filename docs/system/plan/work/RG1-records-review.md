# RG1 blind review of GridCraft and MailCraft joins

13 December 2026, 14:34 UTC start, `date -u`. Reviewed joins at `plugins-home` commit `d7df276b33e5`. Desk review only; no builds or product pages reopened. The row worksheet is [RG1-records-review.tsv](RG1-records-review.tsv).

## Decision

The rewrites are not ready to accept. GridCraft has **2 wrong of 10** random rows, reaching the brief's non-convergence trigger. MailCraft has **6 wrong of 10** random rows and **5 wrong of 5** additional blocked rows. MailCraft exceeds the over-block trigger of 3 wrong additional blocked rows.

| Study | Correct | Doubtful | Wrong | Sample |
|---|---:|---:|---:|---:|
| GridCraft random | 8 | 0 | 2 | 10 |
| MailCraft random | 4 | 0 | 6 | 10 |
| MailCraft extra blocked | 0 | 0 | 5 | 5 |
| **Total** | **12** | **0** | **13** | **25** |

The wrong verdicts are class e: blocked rows retain useful local workflows that the chapters support. The network-dependent CRM, database, consolidation, recruitment, security submission and enterprise-protection operations remain refused. The positive local operation is still valuable and should be represented as partial.

## Sample and falsification

The method hashes exact UTF-8 inputs `RG:<study>:<id>` with no trailing newline, sorts the lowercase SHA-256 digests lexicographically, and selects the lowest 10 for each study. For the MailCraft extra sample, it hashes all blocked MailCraft IDs the same way, removes the ten random IDs, then selects the lowest five remaining hashes. The worksheet includes every ID and hash input. Re-running that procedure against the 100 rows at `d7df276b33e5` reproduces the 25 IDs.

## Trace and hard-counterexample check

I checked the sampled positive operations against the contracts in `kinds.md` §3.2 and `document-api.md`. The clear local cases use picked files, selected native fields, typed rows or inert UI state; they do not invoke a `missing:` operation in their positive check. The GridCraft table-function cases use supplied values only, consistent with the rule that a `table.function` cannot read the document or network (`document-api.md:1850-1856`). Table fork and row writes remain bounded by the captured source and destination (`document-api.md:1812-1856`).

Cheapest wrong-plugin checks are recorded row by row in the worksheet. The positive fixture defeats the named constant or fixed-output implementation for every correct row. For each wrong class-e row, the cheapest local implementation passes the row's own useful positive fixture, which is the reason the blocked status fails; the host-only remote effect still does not pass. No row relies on a constant-output implementation passing its check.

The sampled host joins/seams are cited by seam IDs and `seams.tsv` lines in the worksheet. The cited seam inventory pins GridCraft to `607466faeaf4` and MailCraft to `fc280110faa7`, with host paths and symbols. I did not execute the app artifacts.

## What I could not verify

- I did not reopen the cited public product pages or verify inherited product claims; evidence remains tagged `paper` in the join.
- I did not build a plugin or run these checks against a real host. These are paper verdicts from the specified chapters and pinned seam inventory.
- Some MailCraft local projections need implementation-level permission qualification, especially classification state and selected attachment descriptors. The plans support local task panes and picked-file workflows, but the exact proposed SDK calls are not implemented at the pinned kit baseline.
- I did not inspect or read the other blind review or W5 records.
