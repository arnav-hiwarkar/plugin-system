# RW1 · Can a reader start from the plan alone?

**Amend before batch 1.** The writer proof stays first. All seven commands pass. The README leaves several owner decisions behind a link and overstates what those commands prove.

Reviewed on archbox, 13 December 2026 UTC, at plugins-home `6bdf2280700f`. Line numbers refer to that tree. R means `docs/system/plan/README.md`. Paths below are relative to its directory unless they begin with `docs/` or `tools/`. ADR means `docs/decisions/0003-api4-first-kit.md`. W8 means `work/W8-implementation-order.md`. The quoted edits are proposals.

## Blocker

**1. R91–92, 112–113, 119–122, 134–139 · The start decision is incomplete.** A reader can obtain scoped pushes, CI and approval in principle for three profiles, then start package 01 without settling the existing milestone or even specifying the File cap. ADR:55–67 and W8:18,22–29 require more. The conflict is real. `docs/goals.md:25–37,39–43` bars new capability ahead of 13 in-app proofs and the second adapter ahead of step 5. R136 points at package 13, but package 10 already writes craft-libs (W8:53,56–57). W8:22 includes craft-libs in the initial push request while ADR:65–67 names only three forks. A request cannot grant that fourth permission.

> Before batch 1 the owner must approve ADR 0003, exact interfaces, file owners, tests, worktrees and destinations. Reconcile API 4 with goals 0–9. Keep serial 4 due 21 December 2026 and three consecutive green Tier 2 runs at exact revisions unless expressly changed. Authorize any changes to steps 2–5, early capability work and a second adapter, or wait. Approve format breaks, File cap in bytes, consent wording and exceptions. Record X42 at interface review. Decide questions 2, 5 and 10 now. Question 9 requires scoped push authority for the kit and both app forks and a named targeted CI gate. Ask explicitly about craft-libs push scope too. Confirm its writable fork and base before batch 5 (10). Land it before 13 and 14 pin the same revision. UI runs and publication require separate permission. Settle contract changes before freeze.

X63 was the other prerequisite for 02 (W8:23,45). It is decided (R63, `LEDGER.md:365`). Package 02 already landed (ADR:83). No new owner vote is needed for X63.

## High

**2. R79–82, 91–95 · The text pair appears to have started. The first proof has no exit summary.** ADR:5–6,25–28 and W8:114,137–143 allow typing tests through F5. `LEDGER.md:304` describes a possible separate trial after E3 with native prerequisites. `docs/system/roadmap.md:85–87,229–243` places Text after F5. A baked movie can hide a missing live FilmCraft effect.

> Start with native controls in both hosts. Replace EffectCraft’s loader and Library under the retirement gates. Preserve ordered placements and unknown data. Freeze one kit and guest at E8. FilmCraft binds that same guest independently to clips and adjustments. At F5 repeat E8 and F0–F4 on clean installed builds. Decode both the baked and live segments at two strengths. Reject bypass of either segment, stale output and a wrong plane. Require cold dispatch and authorized warm replay. This proves one L1 slice. Through F5 the checker gets typing tests only. Text follows on a writable WordCraft fork and DesignCraft after local drafts and DesignCraft L1.

**3. R21–26, 40, 57, 63 · The validator cannot certify an oracle or a review.** `tools/xtask/src/joins.rs:70–88,360–394,456–479,697–718,729–789` matches chapter terms, parses clauses and checks submitted mappings. On scratch copies I removed just E4 from the manifest. `joins docs --gates effectcraft <scratch-joins>` exited 0 with E6, E7 and E8. On a fresh copy I replaced the entire AE029 held clause with `held: known => constant`. The command exited 1 for a stale hash, then 0 with hash `1471ce8443497cf3`. No review, fresh draw or receipt was needed.

> `joins` checks names, offers and clause structure. `--gates` checks row membership and current hashes for the named study. Compare the full gate list with the proof plan separately. Two blind reviewers challenge every conversion. The runner must demonstrate the post-freeze draw, oracle and cold receipts. Run `--gates` for each added manifest.

**4. R58 · The linked reports do not supply the promised joint draws.** `work/P04-filmcraft-gates/report.md:1,7,13–14` shows an old installed hash, retired proposal links and an earlier unclamped oracle. `gates/filmcraft.tsv:2–5` and `joins/filmcraft.tsv:71` use `662b1913ffc0f1da` and clamped alpha. `work/P06-effectcraft-gates/report.md:5,12–17,33–37` reports the revised bounds and arithmetic. `work/RV9-r3-check.md:7–16,44` gives FilmCraft plates without the Motion, mask and sentinel choices. Its EffectCraft example uses 0.40, exactly 80 × 0.005, disallowed by `joins/effectcraft.tsv:30`. The claims about *every* coarse grid also exceed the stated exclusions. Strengths 0.338, 0.342 and 0.348 meet the distance rule and all lie on a 0.002 grid.

> Both manifests are installed. Read the current rows for the oracle, draw constraints and receipts. The reports still owe complete worked draws against both current hashes. The strength rule excludes rounding to 0.005 and 0.01. Require a joint witness and a fresh post-freeze draw for each conversion.

**5. R180–189 · Registration alone fails.** `work/M1-adoption.md:106–109` omits the baseline inventory files and plan groups required by `tools/xtask/src/main.rs:128–130,151–156,170–172,212–229`, `src/plan.rs:154–161` and `tests/inventory.rs:187–198` in that crate. Three isolated counterexamples follow.

- Adding only `("artcraft", "AR")` to a scratch build made `xtask products docs` exit 1. Both `docs/redesign/apps/artcraft.md` and `artcraft.tsv` were missing.
- Adding a synthetic 100-row inventory with new IDs made `xtask plan docs/redesign ''` exit 1, `missing plan for AR001`. Adding a plan group fixed it. Only 50 of those 100 fixtures had eligible product kinds. `products docs` exited 0 with shortfall 50. The products test exited 100 at `tests/products.rs:33`. With 100 eligible synthetic rows both targeted tests passed. See `tools/xtask/src/products.rs:11,112–120,266–271`.
- A scratch join with the first ten AniCraft rows and its full seam table failed `xtask joins docs <scratch-joins>`, exit 1, `missing AC054 and 89 other sample rows`. The scratch location does not change the selected IDs (`tools/xtask/src/joins.rs:321–332,526–532`).

> For a new STUDIES entry supply a nonempty report and 100 sequential workflow IDs in `docs/redesign/apps/<study>.{md,tsv}`. Cover each ID once in the appropriate `docs/redesign/pair/{studio,documents}.md` table. For a second study map it to the existing host in `joins.rs::host`. Rebuild, check `xtask plan docs/redesign`, then use additions and reserves to reach 100 selected products with zero shortfall. Match the exact exported sample even on scratch. A shorter trial needs matching scratch sample inputs.

**6. R41, 56, 75, 159 · Proposals and current offers are reversed.** ADR:50–52 and `docs/system/ui.md:2319–2325` retain direct input pending the owner. `LEDGER.md:345,364,366` and `docs/system/apps/soundcraft.md:160–168` change two app plans and deny admission when recording state is required. R159 says only AniCraft changed.

> Rule K awaits question 5. Current panel input remains until the owner decides. X61 already withholds unqualified decoders. AniCraft adds host rig operations at L2. SoundCraft refuses guest transport control and requires read-only `missing:transport-recording@1` for parity. Refuse entries needing it until implemented.

**7. R44, 90, 99–102 · The named counter misses external wiring.** W8:125–131 and `work/P22-adapter-budget.md:3,7` require both counts. The 2,400-line adapter with 301 external lines fails at 2,701. A directory count alone can pass it.

> At E8 and F5 run `xtask adapter-budget <app-root>` with declared hook ranges. Require formal and conservative counts each ≤2,500 handwritten lines. Report L1 and project L2. X7 stays open until the L2 recount.

## Medium

**8. R79–80, 92–95 · The work split and reuse are link labels.** `work/M1-adoption.md:9,17–20,83–85,124` mixes canonical, worker and provisional sizes. W8:24–26,33–35,44–49,90 and ADR:80–83 define ownership and handoffs. `work/RW8-review.md:124–129` leaves two pairs uncertain. `work/O1-originals.md:97–105` names the three reusable capabilities.

> M1 gives per-host changes and mixed estimates, including nine provisional sizes. Start from the clean kit `7c9c70be34e1`, EffectCraft `c365cc90aa69` and FilmCraft `05825bc05f5a` at reviewed full revisions (W8:18). Follow W8’s 30 batches. A owns kit manifests and locks, generated files, the EffectCraft pin and integration. B takes disjoint work including craft-libs. Resolve paths for 15+16 and 43+44 before overlap. Review independently and rerun both checks on the merged tree. Start 01 with a separate canonical kit consumer. Recheck the landed 02 validator. Reuse exact writer bindings first, then scoped native edits, then typed handoffs with independent destination approval.

**9. R72–73, 86–90 · Counts use different populations.** `work/F1-acceptance.md:176–180` and `work/RV2-app-plans.md:67–70` give 12 camera or light rows, confirmed by counting either missing tag once per row. R72 repeats the earlier 11 from `LEDGER.md:341`. RV2:17–25 explicitly warns the older samples and grading differ. Both video controls now carry `paper+converted` (`joins/effectcraft.tsv:30`, `joins/filmcraft.tsv:71`).

> Twelve EffectCraft rows need live camera or light reads. The current paper totals per 100 are EffectCraft 41, FilmCraft 42 and AniCraft 35. Older attachment counts used different cases and criteria. Only the fixed-radius subsets of AE029 and PR071 are converted here. Neither host has passed a delivery gate.

**10. R66–75, 93–94 · One of two open technical objections is invisible.** `LEDGER.md:326,377` and `work/N2-writer-path.md:153,171` keep X24 open. W8:76 places it at E6. The converted test is still a specification.

> X24 remains open at E6. With two enabled placements, remove the first definition and let the second succeed. Require refusal. Record failure before the fix and success after it.

**11. R114–118 · Questions 3 and 4 omit the evidence boundary.** `LEDGER.md:324` and `work/H1-runtime-citations.md:13,23` distinguish listed support from a deployed session test. `work/BM1-benchmarks.md:27–29` separates native, previous-build and startup checks, as R118 already recommends. The question asks for one bound covering all three.

> 3. Keep D48 through F5. Reconsider only after deployed Chromium, Firefox and WebKit pass session wait and suspension tests.
> 4. Trial ≤1.10× matched native time per case while keeping separate startup, regression and retirement gates?

**12. R46, 59 · Two decisions still read as pending.** `LEDGER.md:315,357,380` and `work/J13-rows/rebalance.md:3–5` record the S4 outcome and installed replacements.

> S4 upheld X9. Runtime Q17 remains open. X13 replaced 3 NoteCraft, 4 StencilCraft and 11 Craft Anything rows. All 18 displaced cases remain in reserves.

## Low

**13. R71 · The maximum is reported as the overrun.** `work/B2-runtime.md:10` gives 2,870.101 µs maximum against 100 µs, an excess of 2,770.101 µs.

> Guarded Wasm reached 2.870 ms against a 100 µs block limit on this desktop. Real-time qualification remains open.

## Validation on the original tree

Measured from plugins-home on 13 December 2026 starting at 17:02:07 UTC. Commands ran in README order with scratch under `~/.cache/RW1-1213/`. Output below summarizes the long tables. Logs use the README line number, for example `13.log`.

| R | Command | Exit | Output |
|---|---|---:|---|
| 12 | `cargo build --offline --manifest-path tools/xtask/Cargo.toml -j 3` | 0 | Finished dev profile in 0.00 s |
| 13 | `tools/xtask/target/debug/xtask joins docs` | 0 | 787 lines, 24 studies, 2,400 rows. 930 paper, 1,289 partial, 154 blocked, 27 host-only, 0 verified. No pending studies or repeated nulls |
| 14 | `tools/xtask/target/debug/xtask seams docs/system/plan/joins ..` | 0 | `seams 780 verified` |
| 15 | `tools/xtask/target/debug/xtask joins docs --gates effectcraft` | 0 | 792 lines. E4, E6, E7 and E8 each name AE029 once under EC-R1 (`gates/effectcraft.tsv:2–5`) |
| 16 | `tools/xtask/target/debug/xtask joins docs --gates filmcraft` | 0 | 792 lines. F2, F3, F4 and F5 each name PR071 once under FC-R1 (`gates/filmcraft.tsv:2–5`) |
| 17 | `tools/xtask/target/debug/xtask products docs` | 0 | 25 lines. 24 × 100 selected, 123 graphs, 130 reserves, zero shortfall |
| 18 | `cargo nextest run --offline --manifest-path tools/xtask/Cargo.toml --build-jobs 3 --test-threads 3` | 0 | 67 passed across 8 binaries, 0 skipped, 12.593 s |

W8 package 02’s targeted nextest filter also exited 0 with 8 passed and 59 skipped. Scratch fixtures tested validator behavior only. I did not run a host, guest, browser, real-time device, writer or CI job. Owner authorization, complete joint draws and actual file overlap remain unverified.
