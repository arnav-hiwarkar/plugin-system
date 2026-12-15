# RV2-PK-SIG-R · Second Template R pass on the AM1 r2 delta

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV2-PK-SIG-R, file written 09:05 UTC, sha256 of
> the original `cb5e7f12b933c5bf…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 09:05 done RV2-PK-SIG-R · w5/RV2-PK-SIG-R/RV2-PK-SIG-R-final.md · cb5e7f12b933c5bf · 3
> of 3 PK-SIG-R changes closed in AM1 r2; all numbers reproduce; new breaks 2 wrong: light at zero alpha (.001,0,0,0)
> undefined (PC drops, FC keeps); EC stores Working Gamma 2.3 but runs 2.2 (settings.rs:249-250). **Delivered, not
> accepted.** Votes are in the V records; findings in the [register](../../LIMITS.md).

15 December 2026 · RV2-PK-SIG-R · Opus 5.5 Medium · Mac · review · pins plugins-effectcraft 212e73e0a0af,
plugins-filmcraft 9a5b06ca4b9f, plugins-photocraft f488dbacd4bb. Inputs (sha256 prefix): AM1 3eba734758ddb944,
D41 f77654499519b2d4, D42 386ec78bb6bb6699, R41 97b9ec999aea53b2, R42 13cc16ef80f44687, cases.tsv
2b9705b1b5a2dbde, PK-SIG-R-r2-final bc8c752113f41e73, r2-m2 d77b3b2057088515, PACKETS 0407f4e1315b6408,
PACKETS-2 d05ccbc22a90eeaf. Source reading and arithmetic only; nothing built or run.
Scope per dispatch: replay of PK-SIG-R's three required changes (M1) and four new breaks (M2). Reviewer did not
write AM1 or the r2 delta.

## Deciding finding

All three required changes are **closed** in the r2 delta: 3 closed, 0 open, 0 closed in words only (count).
Every number recomputes: zero-alpha fixture alpha .00019624, S1 .15924113 / .09658463, all nine G2 peak rows,
the 214 / 86 / 151 counts with cases loaded as a set (300 unique ids), and 14/14 locators exact at the cur lines.
AM1 itself is unchanged (still 3eba7347...): the delta must be applied and re-digested before the vote.

## Strongest counterexample

A guest returns associated (.001,0,0,0) over hidden PC paint (200,0). "Invalid associated output" is undefined in
AM1 and D42. If it counts as valid, PC keeps (200,0) and drops the light while FC stores it: editors diverge.

## Verdict per changed section

| Section | Verdict | Exact change |
|---|---|---|
| Step 4 and B3 (hidden paint) | **Accept with one sentence** | Add: "Associated output with alpha 0 and any nonzero colour channel is invalid." Fixture: refused in EC, FC, PC |
| B2 offer and C4 scope | **Accept with wording** | Print and key reconfirmation on effective EC Working Gamma ("2.2 (stored 2.3)"); define "source consent" as a copy source's acceptance |
| Step 1 and B6 count | Accept | none |
| Joint edit locators | Accept | none |
| S1 extent fixture | Accept | none |
| G2 peak memory | Accept | none (blend integer is bounded by the 6F row: 3N+4F ≤ 88 B/px < 96) |
| Replay table and G1 = 18 | Accept | none |

## Breaks (M2)

1 light at zero alpha: wrong under one reading. 2 stored Gamma 2.3: wrong, minor. 3 colleague's document: same.
4 EC project import across depths: refused. None reopens a closed change.

## Ready for a two-lead vote?

**Ready for a two-lead vote** once the delta is applied to AM1 with the two wording residuals above. Neither adds a
mechanism. Exact residual if not applied: the undefined "invalid associated output" (break 1).

## Vote sheet

| Decision | Chosen | Alternative | Only an installed-editor run can settle |
|---|---|---|---|
| Hidden paint at zero alpha | Preserve when stored alpha 0 before and after | Store black | PC save, reopen, raise alpha |
| Light at zero alpha | Invalid, refuse | Valid, editor-dependent | none (rule) |
| Confirmation scope | Per document, reconfirm on copy or effective change | Per placement | real click burden |
| EC Gamma in offer | Effective value, stored value in brackets | Stored value | none |
| B6 | 0/214 by definition, 86 excluded | 0/300 | actual offers and refusals by route |
| S1 and G2 | Accept as printed | Ink-inferred extent; sweeps only | seam run; real allocation overlap |

## Not verified

Attempt 6 float32 matrix words (B5 not re-entered); sRGB curve against the pinned decode (float64 formula used);
EC HDR anchor, mask domains and native edge default (carried from PK-SIG-R). No timing or memory measured.
