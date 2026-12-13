More than 15% of sampled rows have a wrong cell: 7/40 (17.5%).

# R3 review: audio, records and exact geometry joins

## Method

Reviewed 8 rows from each of `soundcraft`, `soundcraft-protools`, `loopcraft`, `gridcraft` and `mailcraft` (40 rows total). Seed: `R3-audio-records-seed-20261213`. For each study, computed SHA-256 of `R3-audio-records-seed-20261213:<study>:<id>`, sorted ascending, and selected the first 8 IDs. This makes the sample reproducible without changing the input tables. The selected IDs and row-level findings are in [R3-audio-records-review.tsv](R3-audio-records-review.tsv).

For each row I checked the product workflow and the operation names against the cited evidence and API 4 design; read each cited seam from its pinned commit with `git --no-lazy-fetch show`; checked status and missing source evidence; checked whether the null outcome differs observably from the asserted result; and checked audio rows for an unsupported live deadline promise. A row is `wrong` if one or more cells materially misstate the workflow, omit a required operation while claiming coverage, mislabel a policy block, or promise a live path without qualification. `Doubtful` is not counted as an error. No network, builds or app launches were used.

## Results

| Study | Sampled | Wrong rows | Wrong-row rate | Doubtful rows |
|---|---:|---:|---:|---:|
| SoundCraft (Logic Pro) | 8 | 0 | 0% | 2 |
| SoundCraft (Pro Tools) | 8 | 1 | 12.5% | 0 |
| LoopCraft | 8 | 0 | 0% | 0 |
| GridCraft | 8 | 3 | 37.5% | 1 |
| MailCraft | 8 | 3 | 37.5% | 0 |
| **Total** | **40** | **7** | **17.5%** | **3** |

The pinned SoundCraft seams support the host plumbing they claim: instance preparation, instrument and insert calls, note scheduling, offline range rendering and staged bounce output. They do not prove each third-party product's DSP, which remains a proposed comparison. The SoundCraft rows are partial and usually explicitly refuse an unqualified live profile. PT132 is the exception: its acceptance requires meter updates during playback, so it proposes a live Wasm observer even though B2's measured maximum was 2.87 ms against a 100 µs bound. The current row must withhold that live claim or move to a separately qualified implementation.

All 8 sampled LoopCraft rows are honestly `paper`: they have no source seams, and A2 explicitly says there is no local checkout or pinned renderer, callback, persistence or writer proof. The product workflows and null checks are coherent, but none of these rows constitutes host-source validation.

GridCraft has two clear workflow substitutions and one missing write path: GC033 reduces Analyse-it's method validation and traceable report to a scalar formula; GC064 describes PyXLL worksheet functions, macros, ribbon controls and streaming values using only report/job operations; GC122 claims to stage a table replacement but lists an exporter instead of the table import/write operations. GC090 is doubtful because the cited native chart seam does not establish think-cell-specific Mekko/Gantt behavior.

### MailCraft blocked-row verdict

Five of the eight sampled MailCraft rows are marked `blocked`. Four are true policy blocks: MA012 needs Outreach's licensed sequence service; MA028 needs Calendly scheduling; MA005 needs Zoho CRM; and MA010 needs Bullhorn records. Their local message-read seams do not grant remote service access. MA048 is overblocked: Dropbox shared-link creation needs its service, but the same row also claims saving attachments locally, which the local job/export path can support. Scope it to the external link operation or mark the local save slice partial.

Two sampled `partial` rows also hide a design gap. MA051's signature workflow is not a text checker or local text proposal; it depends on a remote signature service and should be blocked unless narrowed. MA024's GoTo meeting-link insertion is not the local inbox-metadata command its acceptance tests. These three findings mean the sampled MailCraft rows do not support treating all 36 blocked rows as uniformly correct policy blocks; only four of the five sampled blocked rows are clean policy blocks.

## Worst three errors and corrected cells

1. **PT132, Voxengo SPAN:** `acceptance` requires inspection “during playback”; `compute=wasm` and no live-profile refusal make this an unqualified live telemetry promise. B2 measured a 2.87 ms maximum, well above 100 µs. Correct `status` to `blocked` for live observation pending a measured profile; update `refusal` to explicitly reject the live route; or narrow `acceptance` to bounded captured/offline analysis and use a job. See `docs/system/plan/joins/soundcraft-protools.tsv:97`, `docs/system/plan/work/B2-runtime.md:10,212`, and `docs/system/plan/LEDGER.md:215`.
2. **GC064, PyXLL:** `operations=job,table.fork,io.exporter` does not cover Python worksheet functions, macros, ribbon controls or streaming values. Correct `operations` to name those as missing capabilities, or narrow `acceptance` and the product claim to a local report/export subset. See `docs/system/plan/joins/gridcraft.tsv:44`, which states the PyXLL workflow and cites the product source.
3. **MA024, GoTo for Outlook:** `operations=command` plus inbox metadata cannot insert a meeting link into a calendar invite; the acceptance only verifies unrelated inbox metadata. Correct `operations` to expose the missing calendar/compose integration and set `status=blocked` for the GoTo workflow, or rewrite the product claim and acceptance around an actual supported local inbox operation. See `docs/system/plan/joins/mailcraft.tsv:25` and `docs/system/plan/joins/seams.tsv:134-141`.

Other wrong rows are GC033 (add report capability or narrow to a statistic), GC122 (add table import/write operations or narrow to export), MA048 (separate remote links from local save), and MA051 (block remote signing or narrow to local text review). The full source and null-outcome notes, including file and line references, are in the TSV.
