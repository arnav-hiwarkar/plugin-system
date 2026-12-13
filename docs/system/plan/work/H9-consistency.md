# H9: consistency check of the plan index files

Scope: `docs/system/plan/LEDGER.md`, `docs/system/plan/README.md`, `docs/system/plan/joins/README.md`, every `work/*.md` modified after 17:00 UTC, and the gate manifests.

Snapshot: ledger at plugins-home `e76a535` (HEAD, clean). Working tree read at 18:28–18:30 UTC. The lead is still editing: `docs/system/plan/gates/*.tsv` and `joins/{effectcraft,filmcraft}.tsv` had uncommitted changes at 18:28:50 UTC. Line numbers below refer to the `e76a535` ledger.

Method notes:
- Filesystem times show local time (IST, +05:30). I converted them to UTC before comparing with 17:00 UTC.
- Ledger reads used a copy (`~/.cache/H9-1213/`). Nothing in the repo was edited.
- `xtask` was the built binary in `tools/xtask/target/debug/`. No cargo was run.

## Check 1: duplicate IDs

| Table (ledger lines) | ID column | Rows | Unique IDs | Duplicates |
|---|---|---:|---:|---|
| Assignments (L105–L304) | `ID` | 200 | 200 | none |
| Priority queue (L312–L340) | `#` (Q1–Q29) | 29 | 29 | none |
| Objections (L346–L413) | `#` (X1–X68) | 68 | 68 | none |
| Checkpoint log (L438–L608) | `Time (UTC)` | 170 | not an ID | 28 timestamps repeat. Several entries share a minute. This is not an error. |

Stale `T1` check (the rename from T1 to MX1):

| Line | Text | Result |
|---|---|---|
| L142 | Row `T1`: text-join rewrite, "integrated 13:36" | Correct. This is the only `T1` row. |
| L287 | Row `MX1` says "Filed as MX1 because T1 was already used at 13:29" | Correct. |
| L600, L602 | Log entries 18:06 and 18:16 say MX1 was "filed as T1 at the time" and renamed | Correct. Explains the rename. |
| L201, L384, L408 | "tests T1 and T2" and "the four text studies (T1, T2)" | Refer to the 13:29 text-join pair. Read in context. Not MX1. |

No row or log line uses `T1` to mean MX1.

Total for check 1: 0 duplicate IDs in the three ID tables; the `T1`→`MX1` rename left no stale `T1`.

## Check 2: broken relative links

| File | Relative links | Broken | Note |
|---|---:|---:|---|
| `LEDGER.md` | 1 (L325: `work/Q18R-corrections.md`) | 0 | |
| `README.md` | 116 | 0 | |
| `joins/README.md` | 4 (L21, L41 ×3) | 0 | Targets are `../../kinds.md`, `../work/PX63…`, `../work/P04…/report.md`, `../work/P06…/report.md`. All exist. |
| `work/*.md` modified after 17:00 UTC | 30 files, 374 links | 0 at 18:29 UTC | See note A. |

Total for check 2: 495 relative links checked, 0 broken at 18:29 UTC.

Note A (first run was wrong, now fixed): the first pass reported 7 broken links. They were false positives from my script. Five were in `CV7-gates-confirm.md`, and their targets had a `:line` suffix (`…/filmcraft.tsv:71`). The files exist. Two were in `CV11-gates-confirm.md` (`base5k.log`, `sweep5k.log`). Those files did not exist at 18:26. At 18:29 the lead's CV11 no longer cites them.

Risk, not a broken link (verified): `CV7-gates-confirm.md` and `CV11-gates-confirm.md` cite scratch files under `~/.cache/cv7-1213/` and `~/.cache/cv11-1213/`. Those resolve on this machine only, and they are outside the repo. Anyone on another machine gets dead links.

## Check 3: ledger status against deliverables

Running rows at `e76a535`: 8 (CV11, RB27b, P10c, H9, P07e, P11, P12, P13).

| Row | Ledger status | Deliverable on disk (UTC) | Result |
|---|---|---|---|
| CV11 (L281) | running (18:14) | `work/CV11-gates-confirm.md` exists, 19,014 bytes, written 18:27:36. Verdicts: reject PR071 `8c32ab4b07ba99cc` and AE029 `ff6034b78c9d4766` (lines 150–151). | **State lag.** The report is finished. The row still says running. |
| RB27b (L289) | running (18:21) | `work/RB27-sc-review.md` missing | Consistent: in progress. Note: row RB27 (L288) is "failed" and names the same file. The SC038 gate manifest also cites this file (see check 4). |
| P10c (L290) | running (18:25) | `work/P10-vectorcraft-gates/` exists. Newest file `report.md` is from 18:17, before the 18:25 start. | Cannot tell from files. Unverified. |
| H9 (L291) | running (18:26) | `work/H9-consistency.md` (this file) | Consistent. |
| P07e (L292) | running (18:27) | `work/P07-wordcraft-gates/` and `work/P08-designcraft-gates/` exist. Files pre-date the row. | Cannot tell from files. Unverified. |
| P11 (L295) | running (18:17) | `work/P11-photocraft-gates/` with `photocraft.tsv` and `gates-photocraft.tsv`, both written 18:26. Untracked in git. | Consistent: in progress. |
| P12 (L296) | running (18:17) | `work/P12-materialcraft-gates/` missing | Consistent: no output yet. |
| P13 (L299) | running (18:19) | `work/P13-anicraft-gates/` missing | Consistent: no output yet. |

Delivered or integrated rows whose named deliverable is missing (188 backticked `work/` paths checked):

| Row | Ledger status | Named deliverable | Result |
|---|---|---|---|
| J13b (L237) | delivered (16:08), installed (16:10) | `work/J13-rows/install/` missing | The row says this scratch folder "was not kept". Disclosed in the row. The `products/` paths in the same row resolve under `docs/system/products/`. |
| coordinator (L304) | delivered | `docs/system/needs/` | Resolves from the repo root (`docs/system/needs/` exists). False positive from my check base. Not a mismatch. |

Rows RB25 and RB26 were "running" at `35137ab` (18:26:54). Both were "delivered" at `e76a535`, and their files exist with reject verdicts. This is a lag that has already closed.

Total for check 3: 8 running rows, 1 state lag (CV11, report finished but row says running), 0 delivered rows with a real missing deliverable (J13b is self-disclosed).

## Check 4: hash agreement

`xtask joins docs --hash <study> <row> <joins-folder>` prints the computed hash. I compared it with the manifest hash in the gate file.

Installed gates (joins folder `docs/system/plan/joins`):

| Gate file | Study / row | Manifest hash | Computed hash | Result |
|---|---|---|---|---|
| `gates/effectcraft.tsv` (committed, HEAD) rows E4, E6, E7, E8 | effectcraft / AE029 | `ff6034b78c9d4766` | 18:27: `ff6034b78c9d4766` | MATCH at 18:27 |
| same | same | `ff6034b78c9d4766` | 18:28:50, uncommitted joins edit: `7aadbbfcc67f5d3d` | **MISMATCH** against the committed joins edit |
| `gates/filmcraft.tsv` (committed, HEAD) rows F2–F5 | filmcraft / PR071 | `8c32ab4b07ba99cc` | 18:27: `8c32ab4b07ba99cc` | MATCH at 18:27 |
| same | same | `8c32ab4b07ba99cc` | 18:28:50, uncommitted joins edit: `65859fdeee1b5a42` | **MISMATCH** against the committed joins edit |
| `gates/effectcraft.tsv` (working tree, uncommitted) | effectcraft / AE029 | `7aadbbfcc67f5d3d` | `7aadbbfcc67f5d3d` | MATCH |
| `gates/filmcraft.tsv` (working tree, uncommitted) | filmcraft / PR071 | `65859fdeee1b5a42` | `65859fdeee1b5a42` | MATCH |

Proposals (joins folder is the study's `work/P..` folder):

| Gate file | Study / row | Manifest hash | Computed hash | Result |
|---|---|---|---|---|
| `work/P07-wordcraft-gates/gates-wordcraft.tsv` (3 rows) | wordcraft / WC002 | `6fadf82b1c720cc7` | `6fadf82b1c720cc7` | MATCH |
| `work/P08-designcraft-gates/gates-designcraft.tsv` (2 rows) | designcraft / DC063 | `5dc3418d6756f33f` | `5dc3418d6756f33f` | MATCH |
| `work/P09-soundcraft-gates/gates-soundcraft.tsv` | soundcraft / SC038 | `f6278a5547a8a374` | `f6278a5547a8a374` | MATCH |
| `work/P10-vectorcraft-gates/gates-vectorcraft.tsv` | vectorcraft / VC010 | `b25dceb52a0d30ce` | `b25dceb52a0d30ce` | MATCH |
| `work/P11-photocraft-gates/gates-photocraft.tsv` | photocraft / PC035 | `51875d2edb7c58bb` | `51875d2edb7c58bb` | MATCH |

Gate state, not hash state (from `xtask joins docs --gates`, read-only):
- Installed gates exit 1 at 18:29. Output: "review CV11-gates-confirm.md does not accept ff6034b78c9d4766", and the same for CV9 and for PR071. Both CV9 (lines 144–145) and CV11 (lines 150–151) reject both round-8 hashes.
- The committed manifests therefore name two reviews that reject the hash. Ledger line 426 ("2 installed, 0 gating") and README line 31 ("fail … by design") say the same. README line 249 requires "two accepting reviews". The installed gates do not meet it. This is consistent with the ledger, not a silent disagreement.
- Working-tree round-9 manifests (AE029 `7aadbbfcc67f5d3d`, PR071 `65859fdeee1b5a42`) name `CV12-gates-confirm.md` and `CV13-gates-confirm.md`. **Neither file exists** at 18:29. Round 9 has no reviews yet.
- Proposal manifests name reviews that reject their hash: RB25 and RB26 reject WC002 `6fadf82b…` and DC063 `5dc3418d…`. RB23 and RB24 reject VC010 `b25dceb5…`. RB28 accepts SC038 `f6278a55…`.
- Missing review files named by proposal manifests: `work/RB27-sc-review.md` (SC038, cited by `gates-soundcraft.tsv`). `work/RB29-pc-review.md` and `work/RB30-pc-review.md` (PC035, cited by `gates-photocraft.tsv`). RB29 and RB30 have no ledger row at all.
- Tool layout: `xtask joins --gates` reads `gates/<study>.tsv` beside the joins folder, and reviews from `work/`. The proposal manifests use `gates-<study>.tsv` inside each study folder. So `--gates` cannot run on proposals as laid out. I checked them with `--hash` only.

Total for check 4: 16 gate rows (8 installed, 8 proposal). At 18:28:50 all 16 match their joins in the working tree. The 8 committed installed rows at HEAD `e76a535` do not match the uncommitted joins edit, so the lead must commit gates and joins together.

## Total

0 duplicate IDs; 0 broken links out of 495; 1 state lag (CV11); 0 real missing deliverables (J13b is self-disclosed); 16 gate rows, all matching in the working tree but the 8 committed installed rows stale against the uncommitted joins edit; installed gates still fail (reviews CV9 and CV11 reject).

## Not verified

- Whether P10c, P07e, P12 and P13 wrote anything after their start times (folders exist or not, but files cannot show timing).
- Whether `xtask joins --gates` would pass the proposals after reviews land. That needs a staged layout, which I did not build.
- The content of RB29 and RB30. Those files do not exist.
- The state at the moment the lead commits. The working tree is still changing.
