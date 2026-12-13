**Decision: GridCraft did not converge (2 of 10 wrong). MailCraft converged (1 of 10 wrong). MailCraft is not over-blocked (0 of 5 extra blocks wrong).**

# RG2 blind review of the W5 GridCraft and MailCraft joins

13 December 2026, 14:34–14:45 UTC by `date -u`. Desk review by RG2 (Claude Opus 5.5). Nothing was built or fetched.
The only command run was `xtask joins docs`, a read-only check that was already built.
RG1's files and W5-records.md were not read.
The worksheet [RG2-records-review.tsv](RG2-records-review.tsv) has one row per verdict, the cheapest wrong plugin, and the corrected cells.

## Result

| Study | Sample | Wrong | Doubtful | Correct | Wrong IDs |
|---|---|---:|---:|---:|---|
| GridCraft | 10 random | **2** | 3 | 5 | GC035 (a), GC024 (a) |
| MailCraft | 10 random | **1** | 0 | 9 | MA124 (a) |
| MailCraft | 5 extra blocked | **0 wrongly blocked** | 0 | 5 | none |
| **Total** | **25** | **3** | **3** | **19** | |

- **Doubtful:** GC036 (a), GC117 (a) and GC048 (c). Doubtful rows are not counted as wrong.
- **Class mix:** all three wrong rows are class a, a cheap shortcut that passes. None is class b.
- **R7 faults fixed:** the R7 class b fault (a positive test that uses a `missing:` feature) did not recur in this sample. Each `missing:` operation in the 25 rows is tested only as a refusal.
- **Single-reviewer rule:** the joins README lets one reviewer's count decide a study only at 0 wrong or at 4 or more. Both studies fall between, so the RG1 split must be settled before either decision stands.

## Sample (rerunnable)

- Joins at `d7df276b33e5`. They are unchanged at plugins-home `98a05027de5a`.
- sha256 prefixes: gridcraft.tsv `2c3e73c5159e9363`, mailcraft.tsv `d8ae3d595157e5fa`.
- Method: hash `RG:<study>:<id>` with `printf` (no newline), SHA-256, sort the digests ascending.
- Random sample: the first 10 per study.
- Extra sample: the 5 lowest-hash `blocked` MailCraft rows outside the first 10. MailCraft has 53 blocked rows.

| Pick | Hash inputs in hash order |
|---|---|
| GridCraft random | RG:gridcraft:GC036, GC049, GC099, GC115, GC035, GC114, GC117, GC024, GC048, GC103 |
| MailCraft random | RG:mailcraft:MA062, MA013, MA010, MA005, MA028, MA042, MA039, MA014, MA124, MA022 |
| MailCraft extra blocked | RG:mailcraft:MA069, MA023, MA066, MA064, MA008 |

The worksheet lists the 16-hex prefix of each digest. All 25 were rechecked against the hash inputs.

## Wrong rows

1. **GC035 (SigmaXL capability, gridcraft.tsv:18), class a.**
   - **Fault:** the specifications stay 2 and 8 in every step, so (USL−LSL)/6 = 1 throughout.
   - **Passing shortcut:** a plugin computing Cp = 1/σ, which ignores the specification limits, passes Cp=1 at σ 1 and Cp=0.5 at σ 2.
   - **Sound parts:** the control line (5 + 3σ = 8, then 11) and the marker at 9.
   - **Fix:** widen the specifications to 2 and 11 at σ 1 and require Cp = 1.5.
2. **GC024 (ModelRisk correlated sampling, gridcraft.tsv:8), class a.**
   - **Fault:** only ρ = +1 and ρ = −1 are tested.
   - **Passing shortcut:** a plugin that sets the second column to sign(ρ)·z passes the sums, the replay and the seed change, yet it samples no intermediate dependence.
   - **Why it matters:** explicit dependence parameters are the row's own local value (evidence cell).
   - **Fix:** add ρ = 0.5 with 10,000 pairs and require a sample correlation of 0.45–0.55. The standard error is about 0.0075, so the band is about ±6.7 SE.
3. **MA124 (M-Files filing, mailcraft.tsv:89), class a.**
   - **Fault:** the picked rule is the identity, 9→9 and 6→6.
   - **Passing shortcut:** a pass-through that echoes the subject code as the project, without reading the rule, passes the mapping, the code change and the null clause.
   - **Block:** right, because filing needs `network(repository)`.
   - **Fix:** use a non-identity rule (9→Harbor, 6→Quarry).

## Doubtful rows

- **GC036** (gridcraft.tsv:19):
  - **Fault:** the data is always Pareto-shaped, so a recommender that always answers "Pareto" passes the recommendation step.
  - **Not wrong because:** the sort and the cumulative output (75/100, then B first at 60) are tested well.
- **GC117** (gridcraft.tsv:87):
  - **Fault:** the fixture is in exactly reverse date order, so plain reversal passes the "chronological order" clause.
  - **Not wrong because:** the unit conversion and the port switch are sound.
  - **Proposed fix:** a three-row fixture in shuffled order.
- **GC048** (gridcraft.tsv:30):
  - **Fault:** the row uses `data.connector` but saves "No document changes".
  - **Chapter conflict:** kinds.md:1036–1062 binds every pull to a native table and saves the query plus snapshot (Saved: L).
  - **Block:** right.

## Class e (MailCraft blocks)

- **Result:** all 12 sampled blocked MailCraft rows are policy blocks. Each one has a `network(...)` scope that the joins README says must be blocked. The 12 rows are 7 random and 5 extra.
- **Local subsets:** in 11 rows the local subset is either trivial or duplicates a native feature. The duplicates are:
  - MA005: contact from sender, already done by `item_from_message` MA-09.
  - MA064: signature by reply mode, already done by `chosen_signature` MA-34.
  - MA069: EML export, already done by MA-29.
- **MA028:** this row has a valuable local slice: free times inserted into a detached reply. R7 marked it doubtful. The evidence cell now points that slice to MA105, which is `partial` (mailcraft.tsv, MA105 acceptance 09–12 window). So the doubt is settled.
- **Marginal subsets:** MA066 (native category as a local label, apps/mailcraft.md:92,113) and MA124 (local rule classification, :207–209). Neither has the product's value without the remote step.
- **Wrongly blocked:** 0 of 5 extra rows, which is under the threshold of 3.
- **Shared weakness:** many blocked rows test a label-echo preview. That is honest, but it shows little.

## Hard counterexample (constant-output plugin)

- **No full pass found:** no sampled check is passed in full by a plugin that returns one fixed output. Every row varies at least one input and requires the output to change.
- **Nearest case:** GC036's recommendation step, where a constant "Pareto" answer passes that step only.
- **Not constant output:** the three wrong rows fall to cheap input-ignoring shortcuts:
  - a specification-blind formula (GC035);
  - a sign copy (GC024);
  - a pass-through of the code (MA124).

## Notes on operations (not counted)

- **Spelling:** the operations cells spell some names in lower case:
  - `chart::render` for `Chart::render` (kinds.md:1636);
  - `text::selectedtext` for `text::SelectedText` (sdk.md:2361);
  - `table::array::new` and `table::recalc` for `table::Array::new` and `table::Recalc` (sdk.md:1744,1748).
- **Effect:** each one resolves to a defined name. None is a missing feature.
- **Hosts:** `element.chart` insertion is refused as kinds.md:1638 requires. `inference@1` lists no GridCraft host (kinds.md:1739), so GC099's block is right.
- **Seams:** the GridCraft and MailCraft seams in the sampled rows match their stated roles in seams.tsv.
  - Examples: GC-41 `recommend_charts`, MA-13 `occurrences`, MA-34 `chosen_signature`.
  - No status contradicts its seam (class d), and MA039 now pins account 0 `local_only`.

## Not verified

- **No product pages reopened.** Product claims rely on each row's evidence cell.
- **Seam symbols not reopened.** I did not open the seam symbols at the pinned revisions. `xtask seams` was not run, and the `xtask joins` validator was the only automated check.
- **Judgement calls:**
  - The GridCraft result rests on two class a calls.
  - GC024 is the softer one: a reviewer who accepts ±1 as a fair scope cut would count GridCraft at 1 wrong, and it would converge.
  - GC035 follows directly from the row text.
- **MailCraft margin:** MailCraft sits at 1 wrong. A strict second reviewer counting GC117-type shortcuts would not change it, because no MailCraft row has a doubtful verdict.
