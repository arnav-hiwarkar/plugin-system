# RI2 · Integration report for the P5 entry-point candidate

**RI2, Opus High, 13 December 2026, 21:09–21:16 UTC (`date -u`).**

- **Candidate:** [RI2-README.md](RI2-README.md), 865 lines, 87,134 bytes, SHA-256 `788cccf358797d97…` at delivery.
  Recompute it on swap if the page is edited.
- **Base:** [RI1-README.md](RI1-README.md) (760 lines, 77,140 bytes), built by RI1 from README at `e726646`.
- **Brought up to:** `docs/system/plan/README.md` at plugins-home `9b1e00d` (291 lines, 57,736 bytes, SHA-256
  `07ec96409ad35c97…`), unchanged at HEAD `17266eb`. Ledger read at 21:09 and again at 21:13 UTC, through the 21:12
  timeline row.
- **Write scope:** this file and the candidate only. Scratch is under `~/.cache/ri2-1213/`. Nothing ran in any app,
  guest, codec or runner. No cargo build was run.

## Result

- **Probe, current README against the candidate: exit 0.** No X id, owner-question number or link target is
  lost. All 133 link targets in the candidate resolve relative to `docs/system/plan/`, heading anchors included.
  No sentence is over 40 words (the current README has 10). **measured**
- **Five gate exits match the page** at 21:14 UTC: soundcraft 0, materialcraft 0, texturecraft 0, filmcraft 0,
  effectcraft 1. **measured**
- **AR2's three README edits** are all carried. Edits 1 and 3 are adapted to the validator as built at `222a43b`
  (see "Differences from AR2's text").
- **"No host delivery gate has passed"** stays in the opening paragraph and in Evidence quality. **The EffectCraft
  to FilmCraft writer proof** stays first in "Order".

## Changes against RI1

Line numbers are candidate lines at delivery.

| Area | Candidate lines | Change | Source |
|---|---|---|---|
| At a glance | 14–20 | "One installed row" became four rows that pass the document validator (SC038, MN112, TG174, PR071), each with at least one correctness review. Added the TG174 X70(7) caveat and AE029 rejected through round 16. Replaced "X67–X70 are all proposed" with "X67–X70 proposed; X71 adopted 20:40 UTC (ffac4fd)" | LEDGER X71 row; 21:12 row; gate exits |
| Terms | 32–33 | Gate manifest names each review's role. New term "Review role" | `gates/*.tsv` at HEAD; AR2 |
| Validate commands | 65–66 | Added `--gates materialcraft` and `--gates texturecraft` | README diff `e726646..9b1e00d` |
| `--gates` bullets | 81–84 | Role syntax `<file>=correctness` / `<file>=recomputation`, at least one correctness review, failing cases, the reason (AR2's two scratch controls exited 0) | `222a43b`; `tools/xtask/src/joins.rs:675–713`; LEDGER 21:07; AR2 |
| What they do not check | 88–102 | AR2 edit 1, adapted. Roles are recorded, not judged. The MG2-removed control exits 0. Two-role installation rule. The validator enforces only the correctness half, and PR071 has two correctness reviews and no recomputation review | AR2; `gates/filmcraft.tsv` |
| Gate rows today | 104–180 | Rewritten. Exit table. Per-row bullets for SC038, MN112, TG174 (with AR2 edit 2 and P15e round 5), PR071 (CV26 and CV27 accept) and AE029 (both reject; PX17 writes round 17). Round table adds rounds 15 and 16. The X70 paragraph adds PX15, CV25's Redo finding, X71 and PX16 | README `9b1e00d`; LEDGER CV24–CV27, PX17 and 20:41, 20:57, 21:08, 21:12 rows; CV26:114–115; CV27:103–104 |
| Decision log status | 183–186 | X71 added to Decided | LEDGER X71 row |
| Decision table | 230, 233–234 | X67 "On trial since round 14". X70 trial cell: PX15 rejected, PX16 split. New X71 row | LEDGER |
| Gate-runner rules | 238–242, 254 | Heading lost "(proposed)": X71 is adopted. Intro split into X67–X70 proposed and X71 adopted | LEDGER X71 row |
| X71 section | 404–426 | New. The rule verbatim (checked byte for byte against the ledger cell with `cmp`), host table, the covering-array limit, cost, evidence, first trial | LEDGER X71 row; CV27 |
| Gates in order | 441–442 | Cutover sentence: two accepting reviews "(at least one for correctness)" | `222a43b` |
| Blocked capabilities | 450 | Row is AE029 only: rounds 3 to 16 rejected, CV26 and CV27 reasons, PX17. PR071 now passes the document check | LEDGER 21:12 |
| Question 12 (VC010) | 685–692 | RB99 and RB100 reject round 6 (`9ccf3f3ff1240cc2`); P10h writes round 7 after P10g stopped | RB99, RB100 verdict lines; LEDGER 20:50, 20:58 |
| Question 13 (FG062) | 693–701 | RB93 and RB94 reject round 3 (RB94 without a found fault). Round 4 (`4bd2d49b244b4af9`) split: RB111 reject, RB112 accept. P16e queued | RB111, RB112 verdict lines; LEDGER 20:33, 20:34, 21:12 |
| Question 14 (AC116) | 702–714 | Rounds 4 and 5 split (RB81/RB82, RB109/RB110). Round 6 (`35da3956aac887f6`) under review by RB127 and RB128 | LEDGER 20:28, 20:33, 20:53, 20:58, P13f row |
| Evidence quality | 783–818 | CT1 sentence gains "a single matching accepting pair (SC038)". AR2 edit 3 as a status paragraph and a Replay paragraph. RB96 example. "Round 9 to round 15" bound on the non-convergence claim, plus round 16. Installed list is five rows. Drafts add PD034, MA119, GC102 and SO121. Later splits add AC116, PC035, TG174 r3 and PD034 r2 | AR2; LEDGER |
| Recipe step 7 | 848–850 | Manifest names each review's role, with at least one correctness review | `222a43b` |

## Probe

RI1's probe, unchanged, source SHA-256
`ad681fbc2d778e4474204846aee276c8fb7a19c869669a98504963dc45f63151`
(`~/.cache/ri1-1213/probe/src/main.rs`; usage in [RI1-report.md](RI1-report.md#probe)). Run from
`docs/system/plan`:

```sh
~/.cache/ri1-1213/target/debug/ri1probe README.md work/RI2-README.md .
```

Output at 21:14 UTC, exit 0. The 30 qualifier lines all read `ok` and are condensed here. The raw output is in
`~/.cache/ri2-1213/probe-current-vs-ri2.txt`.

```text
decision ids X: old 44 new 65 lost [] added ["X15", "X16", "X17", "X19", "X2", "X20", "X21", "X25", "X27", "X29", "X30", "X32", "X34", "X35", "X37", "X50", "X51", "X52", "X56", "X59", "X6"]
owner questions: old {1, ..., 14} new {1, ..., 14} lost []
link targets: old 114 new 133 lost []
link targets added: ["#before-batch-1-owner", "#decision-log", "#gate-rows-today", "#gates-in-order", "#objections-carried-into-gates", "#when-each-question-is-needed", "#x67--seeded-edit-walk", "#x68--build-the-runner", "#x69--runner-observables", "#x70--close-each-fault-axis", "#x71--history-operations-and-interacting-axes", "../adapter.md#8-levels-l0-to-l3", "../decisions.md", "LEDGER.md#outstanding-objections", "work/CT1-convergence-tracker.md", "work/CV25-gates-confirm.md", "work/M1-adoption.md#sequence-when-implementation-is-authorized", "work/RB96-pd-review.md", "work/X71r-review.md"]
link targets checked: 133
other ids lost (informational): []
qualifier "paper" old 14 new 20 · "proposed" 8→25 · "unverified" 0→1 · "provisional" 4→7 · "uncredited" 10→16
  · "scratch" 4→8 · "trial" 4→8 · every other qualifier equal or higher (all ok)
sentences over 40 words: old 10 new 0
lines: old 291 new 865; bytes: old 57736 new 87134
RESULT: pass
```

The same probe on the current README against itself also passes.

**RI1 against RI2: exit 1, by design.** Raw output: `~/.cache/ri2-1213/probe-ri1-vs-ri2.txt`. No X id, question
or link is lost, and X71 is added. Two qualifier counts drop:

- **"proposed" 27 → 25.** "Gate-runner rules (proposed)" became "Gate-runner rules", because X71 is adopted. The
  round-15 table cell "Installed under the amended X70 … a trial" was replaced by the delivered verdicts.
- **"trial" 9 → 8.** The round-15 Blocked row ("round 15 (PX15) is installed as a trial") became "the second
  trial of proposed X70". The round-15 table cell lost its "trial" too.

Both drops are state changes in the ledger, not lost hedges on a standing claim. The current-README comparison,
which the brief names, passes.

In an earlier run (21:13 UTC) the probe flagged `PX17` as lost (informational). The lead's `9b1e00d` README names
PX17. The candidate now names it too, and the final run lost nothing.

## Gate exits

Run from plugins-home at 21:14 UTC with `tools/xtask/target/debug/xtask joins docs --gates <study>
docs/system/plan/joins`. The binary's mtime is 21:04:36 UTC. `find tools/xtask/{src,tests,Cargo.toml} -newer` the
binary prints nothing, so it matches the committed source at `222a43b` (21:07 UTC). Outputs:
`~/.cache/ri2-1213/gates-<study>.txt`.

| Study | Exit | Last line |
|---|---:|---|
| soundcraft | 0 | `SO1/SC-R1 1` |
| materialcraft | 0 | `MG2/MC-R1 1` |
| texturecraft | 0 | `TC-S1 1` |
| filmcraft | 0 | `F5/FC-R1 1` |
| effectcraft | 1 | `…/gates/effectcraft.tsv:5: review CV27-gates-confirm.md does not accept 1ec24ce3855d8b69: it needs exactly one line "Verdict AE029: accept 1ec24ce3855d8b69"` |

The page's table (candidate lines 111–115) quotes these exits.

**Timing note.** At my first run (21:10 UTC), `--gates filmcraft` already exited 0 from an uncommitted CV26 file
in `work/` while the ledger still listed CV26 as running. The lead committed CV26 in `9b1e00d` (21:12:45 UTC). The
page now cites the ledger's 21:12 row, so the pass is recorded in both places.

## AR2's three edits

| Edit | Where | How carried |
|---|---|---|
| 1 Role rule and completeness | 81–102 | Validator facts as built at `222a43b`, the MG2-removed control, AR2's installation rule and the two scopes, "read both reviews … resolve every blocking correctness finding" |
| 2 TG174 X70(7) | 130–138 | AR2's text, with the 200,000-attempt base from AR2 "What the P5 page can claim". Adds that P15e writes round 5 (LEDGER 21:08) |
| 3 Status and replay | 790–802 | "At P5 … No host delivery gate has passed … CT1 counted … single matching accepting pair … split decisions show why a correctness review is required". The replay paragraph uses AR2's wording. RN2/RN2r counts (11 hold, 2 new anchors, 14 blocked) kept unchanged at 805–807 |

### Differences from AR2's text

1. AR2 says "Record each review's role and require both roles in `--gates`." As built, the validator requires at
   least one correctness review per manifest line, not one of each role (`joins.rs:713`; LEDGER 21:07). PR071
   passes with two correctness reviews (CV26, CV27) and no recomputation review. The page says this plainly
   (lines 99–100 and 145–146). **The lead should decide** whether to require both roles, or to amend the page to
   drop the two-role installation rule.
2. AR2's edit 3 said "three rows pass" and "PR071 and AE029 round 16 await CV26 and CV27". Both are stale now. The
   page says four rows pass and gives the round-16 verdicts.
3. AR2 cites a P5 ledger count of "14 reports citing probes kept only under `~/.cache`" and did not retally it. I
   could not find that count in LEDGER.md at 21:13 UTC, so the page leaves the number out.

## Findings for the lead

- **The current README contradicts itself.** At `9b1e00d`, its gate paragraph still says "The `--gates
  effectcraft` and `--gates filmcraft` commands fail at present, and that is by design." Later, the same paragraph
  says "`--gates filmcraft` passes". The candidate fixes this: only effectcraft fails.
- **PR071 has no recomputation review.** Under AR2's rule it still owes one. Under the validator as built it
  passes. See difference 1.
- **The validator binary predates its commit by 3 minutes** (21:04 build, 21:07 commit). No source file is newer,
  so the binary matches the committed source. A rebuild before P5 would remove the doubt. I did not rebuild,
  because other agents use the shared binary.

## Link and verdict check (LC1)

[LC1](LC1-consistency.md) counted 138 links in the README with 0 broken. The probe counts distinct targets: 114 in
the current README and 133 in the candidate, all resolved. LC1's gate table (filmcraft 1, blocked on CV27) predates
CV26 and CV27. Current exits are above. LC1 found 119 verdict lines and 0 missing from the ledger. I checked only
the verdict lines this page cites: CV26:114–115, CV27:103–104, RB99, RB100, RB111, RB112, RB113 and RB114 (last
line each). All match the ledger's text.

## What I could not verify

- The page's facts are as of the ledger's 21:12 row. Running reviews will stale questions 12–14, the TG174
  round-5 note and the PX17 note: RB125–RB128, CV28–CV29, P10h, P15e, P16e and P07j.
- I did not reread RB91, RB92, RB105, RB106 or the TG174 report. Their summaries come from AR2 and the ledger.
- The CV26 and CV27 one-line summaries (lines 139–153) are mine, from CV26 §Decisions and CV27 §Result. I did not
  replay either probe.
- "It took fourteen reviewed rounds (3 to 16)" for PR071 counts rounds in the table. Rounds 1 and 2 predate
  confirmation reviews.
- The Review role definition paraphrases AR2's edit 1. Neither `joins/README.md` nor the validator defines the two
  scopes beyond names.
- CT1's round numbering (offset 2 from the page's) is still unresolved, as RI1 reported.
- Anchor slugs follow GitHub's rule as the probe computes it. I did not check them in a renderer.
- I did not run `xtask joins docs`, `seams`, `products` or nextest. Only the five gate commands ran.
