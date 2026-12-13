# RI3 · Integration report for the P5 entry-point candidate

**RI3, Claude Opus 5.5 High, 13 December 2026, 21:31–21:41 UTC (`date -u`).**

- **Candidate:** [RI3-README.md](RI3-README.md), 971 lines, 98,182 bytes, SHA-256
  `3d848cca53c7ba9488cc49b0ea2d18a616cee6ae26e0f3cfcde90e79bed094c7` at 21:39 UTC. Recompute it if the page is
  edited. Links resolve from `docs/system/plan/`, because the page replaces `docs/system/plan/README.md`.
- **Base:** [RI2-README.md](RI2-README.md), 866 lines, 87,236 bytes, SHA-256 `e3a48c6c…` (the bytes AR1 measured).
- **Compared against:** `docs/system/plan/README.md` at 27e92f9 (292 lines, 58,537 bytes), unchanged at HEAD
  `d83e31b`. That README gained the AniCraft gate paragraph after RI2; RI3 carries it.
- **Also edited:** `docs/decisions/0003-api4-first-kit.md` line 59 (see "ADR 0003").
- **Scratch:** `~/.cache/ri3-1213/` (probe outputs, gate outputs, the assembled top section).
- Nothing ran in any app, guest, codec or runner. No cargo command ran. Nothing committed.

## Result

- **AR3's decision table, recomputed on RI3:** every owner decision now has a recommendation or an explicit "no
  recommendation: <reason>", reachable from the page and its first-level links. See the table below.
- **Hard counterexample (reader who knows only goals.md):** question 2 is now decidable. Item 2 carries a
  recommendation with its grounds (goals.md:30–34,41–43; the clean pins hold no API 3 surface; STATUS.md 12 December
  restart; spine §12; W8 line 23). Question 2 says what happens if the owner rejects item 2.
- **AR1's 25 edits:** 25 applied (one partly; see the table).
- **Probe, current README against RI3: exit 0.** No X id, owner question or link target lost. 141 link targets,
  all resolved. No sentence over 40 words. **Probe, RI2 against RI3: exit 0** (no qualifier count drops).
  **measured**
- **Gate exits match the page** at 21:39 UTC: soundcraft, materialcraft, texturecraft, filmcraft and anicraft 0;
  effectcraft 1. **measured**
- **Owner sections moved up:** "Before batch 1" starts at line 65 and "Open questions" at line 129 (were 560 and
  595 of 866).

## Probe

RI1's probe, unchanged (source SHA-256 `ad681fbc2d778e4474204846aee276c8fb7a19c869669a98504963dc45f63151`,
`~/.cache/ri1-1213/probe/src/main.rs`), run from `docs/system/plan` at 21:39 UTC:

```sh
~/.cache/ri1-1213/target/debug/ri1probe README.md work/RI3-README.md .
~/.cache/ri1-1213/target/debug/ri1probe work/RI2-README.md work/RI3-README.md .
```

Current README against RI3, exit 0 (raw: `~/.cache/ri3-1213/probe-current-vs-ri3.txt`):

```text
decision ids X: old 44 new 65 lost []
owner questions: old {1..14} new {1..14} lost []
link targets: old 117 new 141 lost []
link targets checked: 141
other ids lost (informational): []
sentences over 40 words: old 10 new 0
lines: old 292 new 971; bytes: old 58537 new 98182
RESULT: pass
```

RI2 against RI3, exit 0 (raw: `~/.cache/ri3-1213/probe-ri2-vs-ri3.txt`). An earlier run at 21:38 failed on
qualifier "paper" (20 → 18): AR1 edit 3 had replaced two "paper backed by dependency-free probes" sentences. I
restored "Every converted row is paper evidence" in both places; the rerun passes.

## Gate exits

`tools/xtask/target/debug/xtask joins docs --gates <study> docs/system/plan/joins` from plugins-home at 21:39 UTC.
Binary mtime 21:31:55 UTC; `find tools/xtask/{src,tests,Cargo.toml} -newer` the binary printed nothing; latest
source commit 2d3742b (21:32 UTC). Outputs: `~/.cache/ri3-1213/gates-<study>.txt`.

| Study | Exit | Last line |
|---|---:|---|
| soundcraft | 0 | `SO1/SC-R1 1` |
| materialcraft | 0 | `MG2/MC-R1 1` |
| texturecraft | 0 | `TC-S1 1` |
| filmcraft | 0 | `F5/FC-R1 1` |
| anicraft | 0 | `AG2/AC-T1 1` |
| effectcraft | 1 | `…/gates/effectcraft.tsv:5: review CV27-gates-confirm.md does not accept 1ec24ce3855d8b69: …` |

## Validator at the end of the run

`git log --oneline -5 -- tools/xtask`: 2d3742b (review names must be bare file names in work/, distinct ignoring
case), 222a43b (roles), ae8af40 (exact verdict line), 9b79ec7 (two accepting reviews), f019614 (adapter-budget).
The fix for AR1's alias flaw **has landed** as 2d3742b. I read its diff of `joins.rs`: a name must use ASCII
letters, digits, `-`, `_` and `.`, end `.md`, not start with `.`, and be unique ignoring case. The page says so and
cites the commit. I did not rerun AR1's alias reproduction or nextest; the page attributes "now fails" to the
ledger's 21:31 row. The page also notes the remaining limit: two distinct file names can hold copies of one review.

## Owner decision table, recomputed on RI3

| # | Decision | RI3 lines | Recommendation | Decidable |
|---|---|---|---|---|
| B2 | API 4 through F5 replaces goals steps 1, 3, 4, 5; FilmCraft as second adapter | 15–16, 73, 97–110 | Yes, with grounds and the consequence of waiting | Yes |
| B2a | Targeted CI counts as Tier 2 | 74, 111–116 | Yes, from W8 lines 22, 27, 119 | Yes |
| B1 | Approve ADR 0003 | 75, 86–96 | Yes, after B2 | Yes |
| B1 | File-param cap in bytes | 76, 90–93 | None: no document proposes a value; owner's data cap | Yes (explicit) |
| B1 | Consent wording | 77, 94–96 | permissions §7 lines (O16 recommended default) | Yes |
| B1 | Format breaks | 78 | None yet: W8 line 117 is a hypothesis | Yes (explicit) |
| B1 | Rule exceptions | 79 | None needed (question 8) | Yes |
| Q2 | Narrow first SDK | 80, 158–163 | Yes, conditional on B2; hold if B2 rejected | Yes |
| Q5 | Rule K | 81, 178–185 | Yes | Yes |
| Q9 | Pushes | 82, 206–215 | Yes | Yes |
| Q9 | Targeted CI content | 83, 216–219 | None: no document drafts it; owner decides whether to run and pay for it | Yes (explicit) |
| Q10 | Licence files | 84, 220–225 | Defer O13 for F5 | Yes |
| Q4 | E8 cold-start bound | 174–175, 813 | None: N3 proposes no number | Yes (explicit) |
| Q1, Q3, Q6–Q8, Q11–Q14 | As in RI2 | 152–262 | Yes | Yes |

Line numbers are RI3 lines at 21:40 UTC.

## AR3's required edits

| # | Edit | Done | Where and how |
|---|---|---|---|
| 1 | Recommendation for B2 and fate of goals steps 3 and 5 | Done | Item 2 and the "Approve first" bullet. Recommendation grounded in STATUS.md 12 December restart, spine §12, ADR 0003 decisions 1–4, W8 line 23, and the clean pins (`git ls-tree`: no `plugins/`, no `run-gate.yml` at `c365cc90aa69`; only ext-core and ext-store at `7c9c70be34e1`) |
| 2 | Tier 2 on pins without it | Done | Item 2 "Tier 2" sub-bullets and the Tier 2 term. Lead check reproduced: 18 workflows at `c365cc90aa69`, none `run-gate.yml`; FilmCraft `05825bc05f5a` also has none |
| 3 | Why EffectCraft → FilmCraft first | Done | At a glance and the Order bullet, AR3's wording, M1 lines 5 and 79 |
| 4 | ADR 0003 21 December clause | Done | ADR line 59 edited (below); item 1 states it; the dates paragraph keeps the 3 December hold |
| 5 | File cap and consent wording | Done | Item 1 sub-bullets: no File cap proposed anywhere (W8 line 119, limits.md:191, D63); consent wording recommended from O16 / permissions §7 |
| 6 | Q9 targeted CI | Done | No workflow is drafted and no W8 package writes it; W8 lines 22 and 27 quoted |
| 7 | At a glance "Decide now" | Done | Now "items 1 and 2, then questions 2, 5, 9 and 10" |
| 8 | Q14 status | Done | Updated to installed at 21:27 (RB127, RB137), RB128 withdrawn |
| 9 | Q13 status | Done | Updated further: P16e delivered round 5 (ledger, 21:30) |
| 10 | Q10 wording | Done | "defer O13 for F5" |
| 11 | Terms: W8, ADR 0003, D179, X2, gate groups; "Astra High" | Done | Terms rows added; "Gate label" row covers FC-R1, EC-R1, SC-R1, MC-R1, AC-T1, TC-S1 without inventing a meaning for the group codes; "a second model" |
| 12 | Move owner sections near the top (optional) | Done in part | "Before batch 1" and "Open questions" moved after Terms. The X67–X71 text was not moved to a work file: my write scope allows only RI3-README.md and RI3-report.md |

## AR1's edits

| # | Subject | Done | Note |
|---|---|---|---|
| 1 | Five of six rows pass; AC116; `--gates anicraft` | Done | At a glance, validate list, gate table, AC116 bullet, Evidence quality. Time updated to my 21:39 run |
| 2 | Validator description; roles; CV27 scope | Done | Reworded per AR1; dropped the lead's unsupported reason; added the 2d3742b fix |
| 3 | No converted row ran; benchmarks outside apps | Done | At a glance and Evidence quality; "paper evidence" kept |
| 4 | Delivery gate and held input terms | Done | Terms |
| 5 | D48 vs X22 wording | Done | Terms, question 3, timing table, ledger-only ids paragraph |
| 6 | MN112 "first under amended X70" | Done | "first row to gain two accepts under amended X70"; PX15 earlier |
| 7 | P15e round 5, PX17 round 17 | Done | Updated further to ledger 21:35–21:36 (RB131 reject, RB132 accept; CV28 accept, CV29 pending) |
| 8 | Round 13 count; rounds 9–14 trend | Done | Round table and Evidence quality |
| 9 | X70 catalogue summary | Done | Paragraph after the round table |
| 10 | Decided grouping; X57 partial | Done | Decision log status and X57 row |
| 11 | X4 wasmi ratios | Done | Removed "7–15× slower than Wasmtime" from the page. LEDGER:539 still repeats it; not mine to edit |
| 12 | X13 18 of 30 | Done | X13 row |
| 13 | X40 | Done | X40 row, evidence "partly checked" |
| 14 | X67 trial start; amendment 10 states | Done | Table row, X67 summary, amendment 10 |
| 15 | 1,470 attempts | Done | X70 evidence |
| 16 | X71 history surfaces; covering-array limit | Done | X71 bullets, including the AniCraft History panel (AR1's citation; I did not reread the AniCraft source) |
| 17 | Cutover sentence source | Done | Gates in order |
| 18 | F1 backlog counts | Done | Blocked capabilities; F1:176–189 reread |
| 19 | Theme scope; StencilCraft; other hosts | Done | Blocked capabilities and What each host retires |
| 20 | X24 paths | Done | Both pinned blobs reread at `c365cc90aa69` |
| 21 | 3 December hold; ADR craft-libs scope | Done | Dates paragraph after Before batch 1; ADR line 59 |
| 22 | FR1 date | Done | 15:24 dated, 15:28 integrated (FR1-handover-review.md:3) |
| 23 | Join review rates | Done | Evidence quality, AR1's figures (not recounted) |
| 24 | Split count at 2d5ac0d | Done | Eleven pairs, AR1's grouping (not recounted); the unverified "recomputation accepted, correctness rejected" direction was dropped |
| 25 | Recipe step 1 | Done in part | Applied AR1's wording; I did not reread `joins.rs:118–148` |

## ADR 0003

Line 59 now reads "0–9: the 3 December 2026 owner decision holds steps 0 and 6 with no date; keep three green
Tier 2 runs at exact revisions unless". It replaced "keep the separate serial 4 deadline of 21 December 2026 and".
The condition holds: the page says no date binds the plan while the 3 December decision holds (STATUS.md:274–285).
No other ADR line changed. The line is now 129 characters; I did not rewrap line 60, which is outside my scope. The
page's statement that the clause "was dropped on 13 December" is true only once the lead commits this edit.

## Ledger state used

Ledger read at 21:31, 21:33, 21:37 and 21:39 UTC; the last timeline row read was 21:38. Status lines quote: AC116
installed (21:27), validator fix (21:31), P16e FG062 round 5 (21:30), TG174 round 5 split (21:35, 21:36), AE029
round 17 CV28 accept and CV29 pending (21:35), VC010 P10h (20:58, no later row). Running reviews will stale these:
CV29, the FG062 round 5 reviews, P15f, P10h, and the RB reviews dispatched after 21:30.

## What I did not verify

- AR1's recounts I carried as written: R1–R4 rates, the 2d5ac0d split grouping, X70r's per-round counts, the
  S13 agreement figures, the amendment 10 enumeration and the AniCraft History panel source lines.
- The AC116, TG174 round 5 and AE029 round 17 summaries come from the ledger and AR1. I read only the verdict
  lines of RB127, RB128, RB137, RB131, RB132 and CV28.
- I did not rerun AR1's alias control, nextest, `joins docs`, `seams` or `products`.
- The meaning of the gate group codes (FC-R1, AC-T1, TC-S1 and so on): no document defines them, so the page names
  them without a meaning.
- Item 2's recommendation is mine, built from STATUS.md, spine §12, ADR 0003 and W8. No plan chapter states it as a
  recommendation in so many words. The lead should confirm it before the swap.
- Anchor slugs are checked by the probe's GitHub-style rule, not in a renderer.
