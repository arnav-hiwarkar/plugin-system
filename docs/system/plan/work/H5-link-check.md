# H5 · link, id and number check for the API 4 plan entry point

Checked 2026-12-13 14:26 UTC against plugins-home `docs/system/plan/` as found in the working tree. Read-only: no
file in the repo was edited. Row-level evidence is in [H5-link-check.tsv](H5-link-check.tsv), one row per check with
file:line, target and verdict.

Files checked (md5 at check time): `README.md` 08298c05…, `LEDGER.md` 8a2cda58…, `joins/README.md` 26f16b1c…. The
lead edited README and LEDGER during this check. README gained an S4 link and a revised X55 row; LEDGER gained a row
and shifted by up to 4 lines. Line numbers in the TSV are the post-edit numbers. Earlier LEDGER line numbers were
corrected.

## Decision-changing findings (first)

1. **X46 contradicts the code (README:39 vs LEDGER:276).** README says "fresh installs already land off
   (permissions.md:14–35)". `permissions.md:14` does say "A package is installed off". But the kit code at the pin
   `7c9c70be34e1` does the opposite. `crates/ext-store/src/store.rs:200–202` adds the installed record to `enabled`
   for every app it names, so the entry is on at install. LEDGER X46 matches the code (source, read with
   `git --no-lazy-fetch show`). The README line is wrong as written, and its own action ("add an early Kit check that
   a file install is inactive") depends on the code being on. Fix the README wording or the decision.
2. **X54 disagrees between the two files (README:43 vs LEDGER:284).** README: "only VectorCraft and DeckCraft
   passed". LEDGER: "Only VectorCraft passed". R9 (`work/R9-light-review.md:1`) says DeckCraft passes at 1 of 15
   rows wrong, so the README is probably right and the LEDGER row is stale. I did not verify the VectorCraft pass.
3. **joins/README.md:18 has two numbers that the cited work file does not show.** "6–10 shapes, against 79–95" is not
   in `work/R4-notes-cad-review.md`. "R5 found 28 of 30 … one generic 'source unchanged' outcome" is not in
   `work/R5-text-rereview.md:25`, which says the 30 rows all say `paper` and `no host seam selected`.

## Links

- README.md: **60** relative link occurrences (59 at first read, plus the new S4 link). **0 broken.**
- Anchors: 6 (`#licence-files`, `#recurring-missing-operations`, `#which-written-claims-break`,
  `LEDGER#priority-queue-lead-backlog`, `LEDGER#evidence-tags`, `M1#repeat-for-another-host-or-another-100-products`).
  All 6 resolve to a heading under the GitHub slug rule. **Hard counterexample (file exists, anchor missing): 0.**
- LEDGER.md and joins/README.md: 0 relative links each.

## Ids

- README decision log: 22 unique ids. **0 duplicates.**
- LEDGER: **2 duplicates.**
  - `P1` at LEDGER:93 (phase table) and LEDGER:130 (worker table).
  - `Q27` at LEDGER:182 (worker table, "Apply CP1 §7 … to ui.md and kinds.md") and LEDGER:220 (Q table, "… ui.md §14.2 Finder"). The same id names two different rows.
- Cross-file collision: `D1` is decision "Proposed first kit" in README:37 and worker "Reconcile the current SDK" in
  LEDGER:122. Same id, two entities. Rename one.
- 22 ids appear in both files. 20 agree on topic and verdict. X46 and X54 differ (above). X23 agrees, but the two files
  use different ratios: README 1.71× full-frame fused (`B2-runtime.md:8`), LEDGER 2.37× (`B2-runtime.md:85`, tagged
  hypothesis).

## Numbers (README decision log and evidence; joins/README where it cites a work file)

- **Match (26):** X23 1.71×; X4 7–15× (W09:97–98, 7.088–15.102×); X10 +126.6%; the 2.87 ms / 100 µs gate (B2:10);
  X58 1,373 of 2,604 and 73 (G2); X7 2,260 and 2,515 (S2:34) and the 15 over cap; X54 58/100, 6/30, 8/44, 13/40
  (R6, R7, R8a, R8b); F1 74 occurrences across 50 rows; RV2 89→41, 85→42, 90→35; T3b 91 of 200; R9 85 and 82 and
  R9's 6-plus-3 count; K1's 22 tests (tagged `[hypothesis]` in the source); R5 62.5–70%; R9 6 of 30; R4 50%; the
  `index.rs:123` expiry check at the pin.
- **Commits exist (2):** `9142d80` (README:3), `c93d956` (README:115). Existence only; I did not check what each commit contains.
- **Differs (1):** X46, above.
- **Not found (2):** the joins/README R4 shape counts and R5 "28 of 30" (above).
- **Partial (2):**
  - The 20–37% claim (README:111): 37% is `work/R2-effectcraft-review.md:3` (7 of 19). I did not find the 20% lower bound before the rewrites.
  - F1 family list (README:56): the seven counts match `work/F1-acceptance.md:178–189`, but they sum to 40 of 74. The list omits "Online or live third-party access" (7) and the smaller families.

## Not verified

- The denominators "of 100" in F1 and G2 (the source lines give 50 rows and 73 graph products without the 100).
- The VectorCraft pass in X54.
- The joins/README "hand-traced studies score 0–10 … templated 64–99" and the "three older thresholds" in README:83.
- Chapter citations in the decision log (for example `permissions.md:1493–1518`, `document-api.md:81–106`) that are not
  in the cited work files. I did not open them.
- No web research was done. No build or test was run.

## Method

- Links: extracted with `grep -o` into scratch under `~/.cache/h5-1213/`, then tested each target with `-e` relative to
  its linking file. Anchors: slugged the target file's headings and compared.
- Ids: first table cell of every row matching `| [A-Z]+[0-9]+ |`, counted with `sort | uniq -d`.
- Numbers: found each quoted figure in the cited work file with `grep -n`, then read the surrounding line to confirm
  the claim, not just the digits.
- Kit code: `git --no-lazy-fetch -C ../plugins-craft-extensions show 7c9c70be34e1:<path>`.

## Stop

All three checks are done for README.md, LEDGER.md and joins/README.md. No deliverable was committed.
