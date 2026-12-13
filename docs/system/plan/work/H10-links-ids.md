# H10 — links, IDs and hashes check

Snapshot: 2026-12-13 19:07 UTC (2026-12-14 00:37 IST). Files under `work/` are still being written. CV16 appeared during this run (missing at 19:05 UTC, present at 19:06 UTC), so counts reflect this snapshot only. File mtimes in `ls` are IST.

Scope: `docs/system/plan/` (README.md, LEDGER.md, joins/README.md, gates/*.tsv, work/**). Read-only apart from this report.

## 1. Relative Markdown links

- Scanned: 123 relative links (README.md 118, LEDGER.md 1, joins/README.md 4). Anchors ignored. No reference-style links.
- Broken: **0**.

## 2. Ledger deliverables (Assignments table, LEDGER.md lines 105–345)

- Rows: 240. Rows naming a `work/` path: 236. Path tokens: 283. Exist: 275. Missing: 8.
- Running rows (not errors), 12 in total:
  - Missing, 6: P14 (L316, `work/P14-lightcraft-gates/`), P16 (L318, `work/P16-figcraft-gates/`), RB41 (L321, `work/RB41-mc-review.md`), RB42 (L322, `work/RB42-mc-review.md`), RN1 (L324, `work/RN1-runner-observables.md`), H10 (L325, `work/H10-links-ids.md`, this file).
  - Present, 6: CV16 (L301), P13b, P10d, P07f, P11c (no `work/` token; not checked), P15 (L317). P15 `work/P15-texturecraft-gates/` exists but is empty.
- Non-running rows with a missing `work/` deliverable, 2:
  - L237 J13b (delivered, installed): `work/J13-rows/install/` is missing. The row itself says "the scratch `work/J13-rows/install/` folder was not kept".
  - L262 CV3 (cancelled 17:35): `work/CV3-gates-confirm.md` is missing. The row says a partial probe is at `~/.cache/cv3-1213/`.
- Rows with no `work/` token, not checked: W04 (L108), W14 (L117), Pixelr11 (L300), (coordinator) (L344).

## 3. Duplicate IDs

- Assignments table (ID column): **0** duplicates.
- Priority queue (# column, L353–383): **0** duplicates.
- Outstanding objections (# column, L385–455): **0** duplicates.

## 4. Hashes

Gate manifests, recomputed with `tools/xtask/target/debug/xtask joins docs --hash <study> <row>` from plugins-home:

| Study | Row | Manifest lines | Manifest hash | xtask output | Result |
|---|---|---|---|---|---|
| effectcraft | AE029 | 4 (E4, E6, E7, E8) | 831039c554b7fe4b | 831039c554b7fe4b | match |
| filmcraft | PR071 | 4 (F2–F5) | cdf8ea8d0699b6e3 | cdf8ea8d0699b6e3 | match |
| soundcraft | SC038 | 1 (SO1) | ad79817586c4d2b6 | ad79817586c4d2b6 | match |

- Manifest mismatches: **0** of 9 lines.
- Quoted in README.md: `ad79817586c4d2b6` (L32, SC038). Matches.
- Quoted in LEDGER.md "Converted gating rows" (L464): 831039c554b7fe4b (AE029), cdf8ea8d0699b6e3 (PR071), ad79817586c4d2b6 (SC038). All match.
- Outside the checked rows, not counted as mismatches but stale:
  - LEDGER.md:608 (16:16 checkpoint) quotes PR071 as `ee7ed0a781016d88`. Current manifest hash is `cdf8ea8d0699b6e3`.
  - work/P04-filmcraft-gates/report.md:75 quotes the same stale `ee7ed0a781016d88`.

## 5. Gate review files

| Manifest row | Review file | Exists | Last line | Verdict for row |
|---|---|---|---|---|
| AE029 (effectcraft) | work/CV16-gates-confirm.md | yes | L172 `Verdict AE029: reject 831039c554b7fe4b` | reject, hash matches |
| AE029 (effectcraft) | work/CV17-gates-confirm.md | yes | L56 `Verdict AE029: reject 831039c554b7fe4b` | reject, hash matches |
| PR071 (filmcraft) | work/CV16-gates-confirm.md | yes | L172 is AE029. PR071 at L171 `Verdict PR071: reject cdf8ea8d0699b6e3` | reject, hash matches; not on last line |
| PR071 (filmcraft) | work/CV17-gates-confirm.md | yes | L56 is AE029. PR071 at L55 `Verdict PR071: reject cdf8ea8d0699b6e3` | reject, hash matches; not on last line |
| SC038 (soundcraft) | work/RB48-sc-review.md | yes | L44 `Verdict SC038: accept ad79817586c4d2b6` | accept, hash matches |
| SC038 (soundcraft) | work/RB49-sc-review.md | yes | L106 `Verdict SC038: accept ad79817586c4d2b6` | accept, hash matches |

- Missing review files: **0**.
- Note: CV16 and CV17 each carry two verdicts (PR071, then AE029). Both reject. Ledger L464 reads "3 installed, 1 gating", so AE029 and PR071 are not gating.

## 6. "14 December" dates

- work/RB32-mc-review.md:3 reads "**14 December 2026.**" with no timezone stated. Confirm it is local IST.
- Related, not literal: work/RB45-sc-review.md:3 gives "2026-12-13 18:52 UTC (… local clock was 2026-12-14)". That is consistent with the local/UTC split.

## Summary

Plan documents are largely consistent. Links: 0 broken of 123. Duplicate IDs: 0. Gate manifest hashes: 9 of 9 match xtask, and every quoted gate hash in README and the Converted-gating row matches. Review files: all 6 cited exist with the expected verdict form, and both SC038 reviews accept. Open items: 8 missing `work/` deliverables, of which 6 belong to running rows (P14, P16, RB41, RB42, RN1, H10) and 2 to non-running rows (J13b, CV3). One stale PR071 hash (`ee7ed0a781016d88`) appears in LEDGER.md:608 and work/P04-filmcraft-gates/report.md:75. One literal "14 December" date (RB32-mc-review.md:3) has no timezone. P15 exists but is empty.
