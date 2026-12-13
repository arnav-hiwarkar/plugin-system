# H4 · Independent recounts of four self-reported results

Reviewer H4, read-only. Question: do four self-reported results hold up when an independent reader recounts them?
Ledger row Q23 (recount) and Q26 (G3 citations) in `plan/LEDGER.md`. Paths are relative to `docs/system`.
Scratch files went to `~/.cache/H4-1213/`. No chapter, app or kit file was edited. Run at 2026-12-13, 14:00–14:10 UTC.

## Decisions

| Task | Claim under test | Decision | Basis |
|---|---|---|---|
| 1 · motion API coverage | `needs/checks/ae-ops.md`: covered 35 → 229 of 234 | **Holds.** Cite. | Recount 229 covered (0% off). 10 of 10 sampled cited names appear in a backticked span in the five chapters. Caveat: this is a paper-contract check, see Task 1 notes. |
| 2 · plan jumps | `apps/photocraft.md` 14/12/2 and `apps/lightcraft.md` 12/11/5 | **Holds.** Cite, with the label fixed. | Both are the "After revision 2" row of each §8.2 table. Recount matches exactly (0% off). The files do not use the word "jump"; the label is the ledger's. |
| 3 · AM2 spot check | 15 applied AM1 rows, X3–X41 groups | **Holds.** 15 pass, 0 fail. | Every replacement appears exactly once in its chapter; every old passage is absent. Checked both whitespace-normalised and strict. |
| 4 · G3 kit citations | 10 kit citations at `7c9c70be34e1` and `68bd8c3e27f5` | **Holds with one exception.** 9 pass, 1 fail. Do not cite G3's Journey 1 "Local install" archive reference (`registry.rs:1138`) until corrected. | One failure is below the threshold of 3. The failing row cites a load-time check for an install claim. |

**Decision-changing observation:** not triggered. No recount differs from its claim by more than 10%. Task 3 has 0 failures and Task 4 has 1, against a threshold of 3 or more. No result must be redone. Task 4's one failure is a fix to one row, not a redo of G3.

---

## Task 1 · Motion API coverage (`needs/checks/ae-ops.md`)

### Population and recount

"Covered" uses the document's own verdict. The document says (line 18): covered requires a callable route with the needed types, units, identity and ordering.

| Source in `needs/checks/ae-ops.md` | Rows | Covered | Missing | Partly |
|---|---:|---:|---:|---:|
| Gap table, "Rows with a gap before the edit" (lines 34–233), column After | 199 | 194 | 5 | 0 |
| "Rows covered before the edit" (lines 240–273), column Before | 35 | 35 | 0 | 0 |
| **Total** | **234** | **229** | **5** | **0** |

| Item | Claimed | Recount | Diff |
|---|---:|---:|---:|
| Before covered | 35 | 35 | 0% |
| After covered | 229 | 229 | 0% |
| After missing | 5 | 5 (O08, O09, O10, O11, U07) | 0% |
| Census rows | 234 | 234 (`needs/ae-ops.md`) | 0% |
| Before partly / missing | 130 / 69 | 130 / 69 | 0% |

Unique row IDs in the covered population: 229. No ID repeats across the two tables.

### Sampling (10 rows)

Population: the 229 covered row IDs. Key: `H4:<row id>`. Sort by SHA-256, take the lowest 10.

| Rank | Row | Cited operation or name (from the row's route or fix text) | Backticked location in the five chapters | Verdict |
|---:|---|---|---|---|
| 1 | K07 | `keys_shift` | `document-api.md:931`, `sdk.md:3969` | PASS (route) |
| 2 | V12 | `split_position` | `document-api.md:747` as `` `split_position: bool` ``; `:831` as `` `motion.transform.split_position: bool` `` | PASS (field, not a route) |
| 3 | Z08 | `motion.extrusion` | `document-api.md:1044` | PASS (kind) |
| 4 | K09 | `keys_remove` | `document-api.md:932`, `sdk.md:3969` | PASS (route) |
| 5 | X02 | `expr.authored()` | `document-api.md:1166`, `sdk.md:3970` | PASS (route, with call parens) |
| 6 | V17 | `doc.node`, `doc.save_link(id)`, `doc.resolve_link(&link)` | `document-api.md:1025`, `:104`, `:105`; `sdk.md:3610` | PASS (route, all three names) |
| 7 | F02 | `child_slot` | `document-api.md:267`, `:769`, `:1021` | PASS (route) |
| 8 | Q18 | `queue.send-to-encoder` | `document-api.md:2471` | PASS (route) |
| 9 | M02 | `motion.mask.geometry` | `document-api.md:1000` | PASS (property key) |
| 10 | P05 | `common.name`, `common.note`, `common.label` | `document-api.md:27`, `:761`; `:761` declares `` `common.note: String` `` and `` `common.label: Option<Colour>` `` | PASS (field) |

**Result: 10 of 10 cited names exist as backticked names. 6 are callable routes, 4 are fields, kinds or property keys.**

Matching rule: a name counts only if it sits inside a markdown code span in one of the five chapters. A name that appears only in plain prose would fail. No sampled name failed this test.

Notes on Task 1:
- The cited names are defined in the same chapters (`document-api.md` §7.1 and `sdk.md`). A backticked match shows the chapters name the operation. It does not show the operation exists in code. The census itself calls this a check of the paper contract.
- Before the sample was drawn, "covered" was checked against the rows' verdict text. That text names routes such as `save_link` and `resolve_link` as plain words in the "After route" column. The backticked check above is the stricter test.

### Hash inputs (rerun)

```
printf 'H4:%s' K07 | sha256sum    # and so on for each row id
```
Population built from `needs/checks/ae-ops.md` lines 34–233 (rows where column 6 is `Covered`) and lines 240–273 (all rows). Lowest 10 hashes:

```
012379bde09a204d4ac5a648ef3a61b7a0689308afc400a6a1d6bc4be845422d  K07
01917afb08c81c094701661573095c1fa4bdb73d5d3fb0e06ea1f6890ce9b573  V12
02324bb4d87635c708f386c32d004ab065047a3152bfee76908bbfe88eebf894  Z08
02ca83d5da9215b614fa8001a8ac9533fe9cf56783ceb4f67961ec48f6dd1c39  K09
02cb8ae4d488eeff62f7a2b6792cd2b41cea4876cadc097da135336ed77f5be5  X02
048a54c5287f14637211eb1c9779f601c867e0c5fdbe2b2c7d5280d4efc5fc28  V17
054582e363a7a999c3fb3e452190ca12482bcce76994e85a06d2e9e38c81dd79  F02
0611e335aa38f8b24d60dd94cac30610a27a7c3770b0c0ba895a0821df9d5b3a  Q18
0974f3c3ec3f5bacd94c30e9b8823f0c0905c844c3abea6c07e0b3f90ea0058d  M02
0a797e2caa3109fca27781262eb4b44e902b3f517abcc1cac4d140c2edea8802  P05
```

---

## Task 2 · Plan jumps (PhotoCraft and LightCraft)

### What the tallies are

The files do not contain the word "jump". The ledger's Q23 label calls them "plan jumps". The tallies are the verdict counts in each §8.2 table, with columns Buildable (B), With a stated loss (L), Blocked (X). The "After revision 2" row is the one with 14/12/2 and 12/11/5.

- `apps/photocraft.md` lines 625–628 (table), product rows 3.1–3.28 at lines 632–659.
- `apps/lightcraft.md` lines 561–563 (table), product rows 1–28 at lines 567–594.

### Claimed vs recounted

Method: for each product row, take the grade token by arrow position: 1st = check, 2nd = revision 2, 3rd = D143. Count B, L and X in each position.

| File | Row label | Claimed (B/L/X) | Recounted (B/L/X) | Diff |
|---|---|---|---|---|
| `photocraft.md` | After the check | 1 / 21 / 6 | 1 / 21 / 6 | 0% |
| `photocraft.md` | **After revision 2** | **14 / 12 / 2** | **14 / 12 / 2** | 0% |
| `photocraft.md` | Through D143 | 5 / 21 / 2 | 5 / 21 / 2 | 0% |
| `photocraft.md` | Pass 20 | 4 / 22 / 2 | 4 / 22 / 2 (derived, see note) | 0% |
| `lightcraft.md` | After the check | 1 / 18 / 9 | 1 / 18 / 9 | 0% |
| `lightcraft.md` | **After revision 2** | **12 / 11 / 5** | **12 / 11 / 5** | 0% |
| `lightcraft.md` | Through D143 | 5 / 18 / 5 | 5 / 18 / 5 | 0% |

Row sums check: each claimed tally sums to 28 (the study-group count the text states).

Note on Pass 20: no row prints a fourth token except row 3.4 (`L → B → B → L`, Imagenomic Portraiture, line 635). Its pass-20 grade is L, where D143 is B. Applying that one change to the D143 tally gives B 5−1 = 4, L 21+1 = 22, X 2. That is the claimed 4/22/2. It is derived, not read straight from the rows.

Hash inputs: none. Task 2 is a full count, not a sample.

---

## Task 3 · AM2 spot check (AM1 applied rows)

### Population and sample

Population: rows of `plan/work/AM1-amendments.md` whose Decision cell contains a selected group (X3, X4, X9, X10, X23, X30, X32, X33, X35, X41). That gives 146 rows. It matches AM2's "146 distinct rows applied". Held-only rows (X42, D1/S2, Q1A, and the mixed `D1/S2, X42`) are excluded: 71 rows. Total AM1 rows 217.

Key: `H4:plan/work/AM1-amendments.md:<line>`, where `<line>` is the row's line number in that AM1 file. Sort by SHA-256, take the lowest 15.

### Results (15 rows)

Check method: unescape the Current and Replacement cells (`&#124;`→`|`, `&lt;`→`<`, `&gt;`→`>`, `&amp;`→`&`, `<br>`→newline, strip `<code>`). Count occurrences in the chapter named by the row's `## <chapter>` heading. Test (a): exact substring. Test (b): whitespace-normalised substring. A row passes when the replacement occurs exactly once and the current text occurs zero times.

| Rank | AM1 line | Chapter | Decision | Replacement hits (exact / norm.) | Current hits (exact / norm.) | Verdict |
|---:|---:|---|---|---|---|---|
| 1 | 88 | `compute.md` | X30 | 1 / 1 | 0 / 0 | PASS |
| 2 | 146 | `engine.md` | X4 | 1 / 1 | 0 / 0 | PASS |
| 3 | 219 | `permissions.md` | X33 | 1 / 1 | 0 / 0 | PASS |
| 4 | 92 | `compute.md` | X30 | 1 / 1 | 0 / 0 | PASS |
| 5 | 283 | `sdk.md` | X23 | 1 / 1 | 0 / 0 | PASS |
| 6 | 165 | `kinds.md` | X30 | 1 / 1 | 0 / 0 | PASS |
| 7 | 95 | `compute.md` | X23 | 1 / 1 | 0 / 0 | PASS |
| 8 | 282 | `sdk.md` | X23 | 1 / 1 | 0 / 0 | PASS |
| 9 | 130 | `engine.md` | X3 | 1 / 1 | 0 / 0 | PASS |
| 10 | 332 | `ui.md` | X32 | 1 / 1 | 0 / 0 | PASS |
| 11 | 143 | `engine.md` | X4 | 1 / 1 | 0 / 0 | PASS |
| 12 | 64 | `adapter.md` | X41 | 1 / 1 | 0 / 0 | PASS |
| 13 | 150 | `engine.md` | X10 | 1 / 1 | 0 / 0 | PASS |
| 14 | 96 | `compute.md` | X30 | 1 / 1 | 0 / 0 | PASS |
| 15 | 210 | `permissions.md` | X32 | 1 / 1 | 0 / 0 | PASS |

**15 of 15 pass.** Under the strict exact-substring test (no whitespace normalisation), the counts are the same: 1 replacement hit and 0 current hits for each row.

The AM2 exception (X32, `document-api.md` line 532, where the old sentence remains inside the replacement) is not in this sample. No sampled row is in `document-api.md`.

### Hash inputs (rerun)

Key string: `H4:plan/work/AM1-amendments.md:<line>`. Lowest 15 (the 16th, line 83, is excluded):

```
01dc234f67a9cdde7d42e1be523e74e9cbcbfd1120f61b39006e02c69c6261a0  88
035348bfa9d647696e54585a664de469a35a016df217e02be1de99be074fa626  146
06bc7222a8e45d4f8bf36b2c90aa88c6d39cbc22f3563ecbc61f5cc30d5ef7bd  219
08aaeef24ec63b33cda084b1333f0481ef95320655d55b2b4078d541d50633d8  92
08b6fd4496e051169dcf96d29e71c76556c457a949649d47583f9e546a7453d2  283
08ddd2c3bd82a081c73cb1492f36d48efe1e183b854ac3cab322dec7871cdba4  165
0d95174c0d5effa1fc3f3178ce04b561b539407757b7867cb382ed7ad61b9a77  95
0ec0c62ec5eb468fbb39c9c35f245e18eab2c9934116af7d85d79c4d83f65424  282
0f701fc3b72047d000992e538355487ad79aae4b08ec496b1c83a460d0fd5a2d  130
10686469ca312b4e01b0d98f0d0aee508caedf4a4db83847fafb36ccffe6dde8  332
11518759d8dac57572ae7f2159cb907efc2d0c58b747a28b8a2116324d4218f6  143
166b21c08cffffe5b054c28d6288048615f1fcd1c57d88dad9263216fa1e0491  64
16db8bf62e159d02c57482eb612a315f4ba3f4897fe41757bbe3f7fe1d5ba2a9  150
1711970219ad31c57e74ad2b631b40ac1896ee66d6ee48cedd9a5780dde1981d  96
175aa0164a0c3b4d92774ee31f0887b0d1173118f17034fc62746e3661014cbb  210
```

Matching helper: `~/.cache/H4-1213/t3_check.py` (scratch, not in any repo). Strict check: `~/.cache/H4-1213/t3_strict.py`.

---

## Task 4 · G3 kit citations at `7c9c70be34e1` and `68bd8c3e27f5`

Repo: `plugins-craft-extensions`. Both revisions resolve as commits (`git --no-lazy-fetch cat-file -t`). Read with `git --no-lazy-fetch show <rev>:<path> | sed -n 'a,bp'`.

### Population and sample

Population: 35 distinct citations in `plan/work/G3-author-loop.md`.
- 30 labelled inline citations (`K` = pin `7c9c70be34e1`; `Ka` = archive `68bd8c3e27f5`), extracted from backticked text.
- The 16 rows of the "Pin citations for the spot check" table (lines 166–186, labelled `K`).
- Duplicates removed after labelling. Key form: `<K|Ka> <path>:<line spec>`.

Key: `H4:<key>`. Lowest 10 by SHA-256:

```
08ec3b232587d03ffa7aaaa0e31f6a3e792d7a7d2f1de40e1aba2aa767651bf6  K crates/ext-store/src/store.rs:200–202
0b2874478b65f18c6dfaba549b29a7e47d037de00c72983dd86aebbbcf941583  Ka crates/cli/src/main.rs:20–28
37439caeb3685b895cba46256058156fb74dcb4032f44f284b1bfb314041d482  Ka crates/plugin-host/src/lifecycle.rs:366,434–441
3afec3956170e7efd6b3f2a9f151db63ef7c03457cf09344818598ad0abef109  K crates/ext-core/src/manifest.rs:153–166
41d158fff59b0e27a6ab0b4b6c78358b740e18dcc4ebd8b1087f532b84a06c57  K store/tests.rs:117
4875c9602c66df4e6841ad88e679e1e4491b27f1f3be1bbeeffe18870864d629  K crates/ext-core/src/manifest.rs:44
5338039cd5eb7031d3ba48aeee298f7527766e39b278f034d7c956b4ec1f9142  Ka crates/plugin-host/src/lifecycle.rs:378–388
65a0dc68158db42114bef9f24a300af2a33e8acdf1ec059cf3d144a199ca944b  Ka crates/cli/src/store.rs:108–118
6628c51c9a207d2bcb4528a862686368776cf7018c564196ee7d29f244de147c  K crates/ext-core/src/manifest.rs:193–195
6a2dbd72d9bbacd1d3607b8343d3fad85d92cecc434a1ad20d9d53917720f82e  Ka crates/ext-store/src/registry.rs:1138
```

### Results (10 citations)

| Rank | Citation | Claim in G3 (location) | What the cited lines show | Verdict |
|---:|---|---|---|---|
| 1 | K `store.rs:200–202` | Install turns a package on for every app it names (line 26, 73, pin row 13) | Lines 185–199 are the install path (rename, record). Lines 200–202 loop over `record.apps` and enable each. | PASS |
| 2 | Ka `cli/src/main.rs:20–28` | `store` exists only at Ka; six `new` templates; no `doc` command (lines 18, 70) | Usage text lists `new [--template effect\|gpu-effect\|panel\|tool\|task\|data]`, build, check, store, pin, pack, render, bench, dev. No `doc`. | PASS (usage text only) |
| 3 | Ka `lifecycle.rs:366,434–441` | On reload the host stops the old instance first and cancels its work (line 64) | 366 is in `start()`, which calls `stop(app, &id)` first. 434–441: `stop` marks it stopped and calls `cancel_all()`. | PASS |
| 4 | K `manifest.rs:153–166` | Manifest is size-capped, then parsed and validated (pin row 6; line 71) | Size check, two parses, `validate()`. | PASS |
| 5 | K `store/tests.rs:117` | A test asserts the package is on after install (lines 26, 119) | Path is shorthand; resolves uniquely at the pin to `crates/ext-store/src/store/tests.rs:117`. Line 117 asserts `is_enabled`. The test at 112 is named for install and enablement. | PASS (path shorthand) |
| 6 | K `manifest.rs:44` | Resource package holds up to 512 files and 256 MiB (pin row 5; line 87) | `Kind::Resource` limits: 512 files, 256 MiB total. | PASS |
| 7 | Ka `lifecycle.rs:378–388` | Dev path grants every permission the manifest asks for, reached from `load_for_session` at `:844–855` (line 32) | 378–388: the Development branch uses `manifest.permissions.clone()` as the grant set. 844–855: `load_for_session` calls `start(StartSource::Development)`. | PASS |
| 8 | Ka `cli/src/store.rs:108–118` | CLI approves a digest with no sheet (line 34) | Reads `--digest`, then `approve_choosing` or `approve_digest`. No consent sheet in range. | PASS |
| 9 | K `manifest.rs:193–195` | A plugin must name an interface version (pin row 8) | `(Plugin, Some(n)) => n >= 1`, `(Plugin, None) => false`. | PASS |
| 10 | Ka `registry.rs:1138` | "Registry install by folder digest" (Journey 1, "Local install" row, line 72) | Line 1138 is `pub fn approved(&self, bundle)`, the load-time check: consent, quarantine, enabled, and the digest folder. It is not an install. No install-by-digest function appears in that range. | **FAIL** |

**Result: 9 of 10 pass. 1 fail (rank 10).**

What to do with the failure: in G3's Journey 1 "Local install" row, the archive reference should cite the install path in `registry.rs` (not 1138), or the claim should be reworded to "load-time digest approval". Until then, do not cite that row as proof of archive install behaviour. This is a single-row fix. It does not reach the threshold of 3 failures.

### Hash inputs (rerun)

Key: `printf 'H4:%s' '<key>' | sha256sum`. Keys use the label `K` for pin `7c9c70be34e1` and `Ka` for archive `68bd8c3e27f5`. Population: `grep -o` of the labelled spans in G3, plus the 16 pin-table rows, then `sort -u`. Scratch list: `~/.cache/H4-1213/t4-population.txt`.

Shell reads for the 10 rows:

```
git --no-lazy-fetch show 7c9c70be34e1:crates/ext-store/src/store.rs | sed -n '200,202p'
git --no-lazy-fetch show 68bd8c3e27f5:crates/cli/src/main.rs | sed -n '20,28p'
git --no-lazy-fetch show 68bd8c3e27f5:crates/plugin-host/src/lifecycle.rs | sed -n '366p;434,441p'
git --no-lazy-fetch show 7c9c70be34e1:crates/ext-core/src/manifest.rs | sed -n '153,166p'
git --no-lazy-fetch show 7c9c70be34e1:crates/ext-store/src/store/tests.rs | sed -n '117p'
git --no-lazy-fetch show 7c9c70be34e1:crates/ext-core/src/manifest.rs | sed -n '44p'
git --no-lazy-fetch show 68bd8c3e27f5:crates/plugin-host/src/lifecycle.rs | sed -n '378,388p'
git --no-lazy-fetch show 68bd8c3e27f5:crates/cli/src/store.rs | sed -n '108,118p'
git --no-lazy-fetch show 7c9c70be34e1:crates/ext-core/src/manifest.rs | sed -n '193,195p'
git --no-lazy-fetch show 68bd8c3e27f5:crates/ext-store/src/registry.rs | sed -n '1138p'
```

Hash values for the 10 keys are in the table above.

---

## Limits of this review

- Task 1 is a paper check. Backticked names prove the chapters name the operations, not that code exists.
- Task 2's Pass 20 figure is derived from one row, not read from the rows.
- Task 3 used exact and whitespace-normalised matching. Both agree on all 15 rows.
- Task 4's population includes two labelled sets (`K` and `Ka`). The pin-table rows carry no label in the source, so they were labelled `K` for this sample. A different reader could choose the inline citations only, which would change the population but not the method.
- No citation or row was re-read from a live branch. Every check used the pinned revisions or the cited chapter file as it stands in this worktree.
