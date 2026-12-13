## Round 9 · P10j, 13 December 2026, 22:44–22:53 UTC

**Paper gate, measured models.** [VC010](vectorcraft.tsv#L11) changes from `8fa5e4b8dfb67f56` to `0618a8287af04f19`. The [manifest](gates-vectorcraft.tsv#L2) assigns correctness to RB197 and recomputation to RB198. This round answers [RB166](../RB166-vc-review.md)'s three findings and its nit. It adds two fixed live-cache sequences, like round 8's deletion block, and one writer plate. Admission, the generator, the seed, the eight admitted draws and every figure [RB167](../RB167-vc-review.md) reproduced are unchanged. The Round 8 section below still gives the generator and all printed draw values. No live delivery is claimed.

**What changed in the row.** Every edit adds text or tightens a check. No sentence was removed.

- The comparison column (column 9) adds one uncredited clause for narrow or non-interval scale and offset cache keys.
- The acceptance cell (column 10) goes from 410 to 443 pieces when split at `. `. That is 37 new pieces and 4 changed ones.
- The 4 changed pieces:
  - the rounding-control credit (s31 gains a pointer to the offset block);
  - the deletion clear check, now "cleared count 2";
  - the writer tie credit, now naming both routes;
  - the per-coordinate credit, now naming the route.
- Lines 1–10 and 12–101 of the TSV are byte-identical to round 8.

### Finding 1 · Scale substituted on one live cache

**Source.** Round 8's prestates hold scale 1 and 1.10 about the top S1 anchor (60,25) pt. The walk issues a second factor only when scale comes last. That happens in 24 of 96 orders.

**Row text.** This is a new "Scale substitution block", placed after the deletion substitution block:

- Use one live placement per sink, from F0, in a fresh process.
- Add the effect at d=3.7 pt nonzero and prove a warm hit.
- Scale uniformly by 1.100, then 1.101, then 1.102. Each scale is one transform edit about (60,25) pt with Scale Strokes & Effects off, followed by Undo, Redo, Undo.
- The offset stays exactly 3.7 pt. The cache stays live.
- Each factor's entry must survive until the next factor is first delivered.
- After the sequence, `edit.clearHistory` must clear 2 steps.

**Witness (measured, exact rational arithmetic).**

- Scale s moves S3 to z_s=(60−20s, 25+125s) pt. That gives (38,162.5), (37.98,162.625) and (37.96,162.75) pt.
- A result served for a neighbouring factor misplaces the S3 disk by 0.12659 pt per 0.001 of factor. The raw endpoint error is 0.125 pt on y, against eps 0.001 pt.
- In all six ordered stale pairs, the y witnesses z_s±3.6u (must fill) and z_s±3.8u (must stay empty) flip.
- The disk stays isolated. Scaled S4 is centred at (159,162.5) pt with radius 22 pt.

**Measured cache model.** A host keys the scaled object on a function of the factor and caches the result. Undo returns to the unscaled entry. The table counts wrong first deliveries per sequence for three cache sizes. The last column lists round 8 recorded draws whose (s, s′) share a cell, ignoring walk order. That is an upper bound on what the round 8 schedule could catch.

| Scale key | Unbounded / LRU 2 / LRU 3 | Recorded draws with s, s′ in one cell |
|---|---|---|
| scaled or not | 4 / 4 / 4 | all eight (only draw 7 ends in scale, per RB166) |
| direction | 4 / 4 / 4 | 2, 6, 7, 8 |
| nearest 0.1 | 4 / 4 / 4 | 2, 6, 7, 8 |
| **floor 0.1** | **4 / 4 / 4** | **none** |
| ceil 0.1, 0.05, 0.02, 0.01, 0.005 | 2 / 2 / 2 | none |
| nearest or floor 0.05, 0.02, 0.01, 0.005 | 4 / 4 / 4 | 6, 7, 8 for nearest 0.05, else none |
| nearest 0.04 / floor 0.04 / ceil 0.04 | 4 / 4 / 4 each | none / 8 / 7, 8 |
| nearest, floor or ceil 0.002 | 2 / 2 / 2 | none |
| exact | 0 / 0 / 0 | none |

The block runs in every draw, so each faulty key fails all eight draws (8/8). Without the block, floor 0.1 passes the fixed prestates (1 and 1.10 are in different cells) and all eight recorded walks. This matches RB166's 0.794 figure.

**Why every interval key at least 0.002 wide fails.**

1. 1.100, 1.101 and 1.102 span 0.002.
2. Cells at least 0.002 wide can put at most one boundary strictly inside that span.
3. So two adjacent factors share a cell, in any phase and with any rounding direction.
4. Adjacent factors are consecutive in the sequence, so a cache that keeps one predecessor is enough.

The probe swept widths 0.00200 to 0.20000 in steps of 0.00005, with 97 phases each: 0 misses. From 0.00100 to 0.00195 it missed 799 of 1,940 cases. Those narrower keys are declared uncredited. Draw factors lie on a 0.001 grid, so a key narrower than 0.001 is exact on every draw.

### Finding 2 · Offsets substituted on one live cache

**Row text.** This is a new "Offset substitution block":

- Use a second live placement per sink, from F0 in a fresh process. The base is d=3.7 pt and scale is 1.
- Set A's offset to 4.375, 4.49, 4.4921875, 4.5, 4.5078125, 4.51, 4.8177 and 4.818359375 pt, in that order. Each is one parameter edit followed by Undo, Redo, Undo.
- The cache stays live. Each entry must survive until the next value is first delivered.
- Check the four signed S3 endpoints z±du at z=(40,150) pt within eps on the raw return, as for the separate rounding controls.
- Clear history with cleared count 2.
- The separate rounding-control inputs stay as they were (s31). The block is added beside them.

**Measured cache model.** Same model as the scale table. The last column lists recorded draws with two of d, d′, d″, d‴ in one cell, counting every pair and ignoring walk order. This upper bound is looser than RB166's order-aware count, which found no draw catching a 0.10 pt key. I did not recompute walk order (cited, unverified here).

| Offset key | Unbounded / LRU 2 / LRU 3 | Recorded draw pairs in one cell (order ignored) |
|---|---|---|
| **nearest 0.10** | **8 / 8 / 8** | draw 8 d″,d‴ (3.7550, 3.8105) only |
| floor or ceil 0.10 | 6 / 6 / 6 | draw 5 d,d′ (3.0128, 3.0859) |
| nearest 0.05 | 8 / 8 / 8 | none |
| floor or ceil 0.05, 0.02 | 6 / 6 / 6 | none |
| nearest 0.02; nearest, floor or ceil 0.01; nearest 0.005 | 4 / 4 / 4 | none |
| floor or ceil 0.005 | 2 / 2 / 2 | none |
| nearest, floor or ceil 0.002 or 0.001; binary16 value; exact | 0 / 0 / 0 | none |

The 0.002 and 0.001 keys merge only 4.8177 with 4.818359375 pt. Those results differ by 0.000659 pt, inside eps, so the miss is harmless.

**Why every interval key at least 0.007 pt wide fails.**

1. The five values 4.49, 4.4921875, 4.5, 4.5078125 and 4.51 span 0.02 pt.
2. Adjacent values are at least 0.0021875 pt apart, above eps.
3. Cells at least 0.02/3 pt wide can put at most three boundaries inside that span.
4. So two adjacent values share a cell, and the stale radius is off by more than eps.

The sweep from 0.00700 to 0.20000 pt (97 phases each) gave 0 misses. From 0.00200 to 0.00695 pt it missed 3,350 of 9,700 cases, the largest missed width being 0.0066 pt. Draw ticks are at least 0.05 pt apart (s176), so no interval key narrower than 0.05 pt can merge two ticks. The row credits interval keys of 0.007 pt and wider. Narrower and non-interval keys are uncredited unless they merge two block values whose results differ by more than eps.

### Finding 3 · Writer ties through path d

**Source.** In `plugins-vectorcraft@98524ed58d7e`, `crates/svg/src/export/output.rs:462` `basic_shape` returns `None` unless the path has exactly one subpath. `path_d` (406–445) then writes `M`, the first pair, ` L` before each later pair and ` Z` for a closed contour. It skips the closing line and puts one space between contours. Every coordinate goes through `crate::push_num`, as in the polygon route.

**Row text.** Both 14,880-vertex plates (original and transposed) are also exported split into two closed straight contours: vertices 0–7439 and 7440–14879. This forces `path` with `d` and no `points`. Every coordinate must hold its exact three-decimal rounding. The credit now names both routes. s328 credits faults that depend on one coordinate's axis, value and route only.

**Measured.**

- The model formats each SVG value from its exact decimal expansion, ties to even, as Rust 1.100.0 `{:.3}` does.
- Each split plate gives 29,760 coordinate tokens. The first contour starts `M8.062 8.062 L8.062 8.062 L8.063 8.063 L8.188 8.188`. The second starts `M318.062 318.062`.
- RB166's mutant rounds ties half up only inside `d`, and only below 64 or from 256 SVG units. It differs at 2,672 tokens on each split plate (5,344 total). The first is 8.0625 → 8.063 instead of 8.062.
- Half-up and half-even differ only where even rounds down. That is half of the 3,424 X-list ties and 1,920 Y-list tie occurrences in those ranges on each plate.
- The mutant leaves both polygon plates unchanged and passes the four 4.8125 pt cardinal ties, which all lie in [64,256). Without the split plates its pass probability is 1, as RB166 says.

### RB166's nit

The deletion block now says "cleared count 2 (the effect addition on Undo and the last deletion on Redo)". The scale and offset blocks require the same count of 2.

### Hard counterexample

**The host.** It keys on (scale nearest 0.01, offset nearest 0.01 pt) together, and serves stale results only when both round equal.

**Does a fixed sequence change both by less than 0.01 at once?** No, and it does not need to. Each block holds one input exactly, so that component of the key always rounds equal:

- The scale block holds d=3.7 pt and steps the factor by 0.001, giving 4 wrong deliveries (unbounded and LRU 2).
- The offset block holds scale 1 and steps 4.49 → 4.4921875 pt, a change of 0.0021875 pt, giving 4 wrong deliveries.

Without the blocks the host passes:

- No recorded draw has two offsets, or s and s′, in one 0.01 cell. Ticks are at least 0.05 pt apart and factors at least 0.02 apart.
- The prestates change 1 → 1.10 or 3.7023 → 4.8177 pt, which are different cells.

### Earlier wrong hosts

No check was removed or loosened. Every earlier failure in the null list still applies as written. That covers RB119's count cache, the separated Redo, path-for-polygon, the y-tie and below-10 writers, and the rounding guests. RB166's falsifier walk (attempt 6 with order offset, anchor, fill, deletion, scale) still fails as before, and its keys now also fail the scale block in every draw. The null list adds four new failures:

- the d-route writer;
- the scaled-or-not and floor-0.1 scale caches;
- the 0.10 pt offset cache;
- the combined 0.01 key.

### X71, MX1 and trace

**History.** The new blocks issue only `edit.undo`, `edit.redo` and `edit.clearHistory` (`engine/src/cmd/edit.rs:131–141`), plus normal transform and parameter edits. Groups and revert are not issued (s323–s324).

**Finding classes.** Findings 1 and 2 were images of RB119's deletion cache finding in two more cached classes (MX1). The cached classes are now: offset (fixed block), anchor (fixed steps), subpath set (fixed block), scale (fixed block) and fill rule. Fill rule is binary, so the walk's toggle and the six prestate bit rows already cover both values. That leaves no class whose substitution only a random order exercises.

**Trace.**

- The user scales a live-offset path, undoes it and scales again by another factor (or changes the offset, undoes it and sets another), then exports.
- That uses [`vector.effect@1`](../../../kinds.md#L517) with permission `none`.
- The seam is the effect cache, `plugins/src/effect.rs:126–163` at the pin.
- The null guest leaves the input path (`effects/src/geometry.rs:571–576`), so z_s+(3.6,0) pt or z+(d−0.1,0) stays empty.

### Validation

From plugins-home `cb1c8f4`, a scratch copy of `docs/system/plan/joins` and `gates` was taken, with the new row and manifest installed:

- `tools/xtask/target/debug/xtask joins docs --hash vectorcraft VC010 <dir>/joins` printed `0618a8287af04f19`.
- `joins docs <dir>/joins` matched the report from the installed joins line for line: 787 lines, 0 changed.
- `seams <dir>/joins ..` printed `seams 780 verified`.
- `joins docs --gates vectorcraft` exited 1 with no reviews and with either review alone, naming the missing file. It exited 0 with `VG3/VC-R1 1` once both stand-in reviews existed. The stand-ins were deleted and the scratch `work/` folder is empty.
- The installed joins and gates were not edited.

### Reproduction

In `~/.cache/p10j-1213/` (Python 3.14.10, standard library only, exact `fractions` and `decimal` arithmetic), run `python3 -I probe.py recorded-values.tsv`, then `python3 -I write_row.py round8-vectorcraft.tsv row9/vectorcraft.tsv`, then `python3 -I validate.py`. `recorded-values.tsv` is round 8's recorded draw table (its values are printed in the Round 8 section below).

| File | SHA-256 |
|---|---|
| probe.py | `3956554d4ce26a3d91471135625d4bddb2ade961279baa55bc9b74263f2a3802` |
| probe.log | `031c43357cd5d7d3450973f5593b4d862791c93d808a45e47b871534bb775ffd` |
| recorded-values.tsv | `6b59a1adb81d96897ab43e0cc2f24d533ca6e1bf3f79fc30e66c836adfd5b71d` |
| write_row.py | `5ce0e89f47240002adbd5d4c5d4f96cc9d53c3ee40d7428c5b0ff1abe3fc601b` |
| validate.py | `6542a356cd595c871be4d91204143200735c566604f4ddf9dfc5578742135163` |
| validation.log | `231ed1b5314adacd33edca63732c98f0be146160a5f0e3621ecd51500c795c14` |
| round 8 vectorcraft.tsv | `48092d2187d2e7656d18772fdd97db9eead93893c24f5d38da2476f4429c0dc8` |
| round 9 vectorcraft.tsv | `c15326a22da112956cbb62c88bd7279495cbe508021e6bd31e9cfee94959b99e` |

**Limits.**

- This is a paper model. No app, guest, real cache, native file, SVG writer or importer ran.
- The cache model covers keys that are functions of one scalar, with unbounded, LRU 2 and LRU 3 retention.
- Survival probabilities for keys narrower than the credited widths were not recomputed. They are declared uncredited.
- The S3 witnesses assume the scaled F0 geometry stays isolated, which I checked by hand for S1, S2 and S4.
- Order-aware walk catches for the recorded draws are cited from RB166, not recomputed.
- Observables still need [RN2](../RN2-runner-contract.md#L33).

## Round 8 · P10i, 13 December 2026 UTC

**Paper gate, measured models.** [VC010](vectorcraft.tsv#L11) changes from `9f2c1bdbb785a370` to `8fa5e4b8dfb67f56`. The [manifest](gates-vectorcraft.tsv#L2) assigns correctness to RB166 and recomputation to RB167. The eight new draws pass the reference admission checks. The four [RB119](../RB119-vc-review.md) failures now have fixed controls on every draw. A draw can land exactly on a rounding grid. Fixed offsets supply the rounding tests. No live delivery is claimed.

### Substituting a different contour

**Source and hypothesis.** All source locations below are under `plugins-vectorcraft@98524ed58d7e/crates/`. A user deletes a subpath, undoes the edit, deletes another and exports the live offset. [`vector.effect@1`](../../../kinds.md#L517) needs permission `none`. Use one Path with five ordered subpaths (`doc/src/node/kind.rs:59–68`), so the same object retains the effect. The pin keys the result on installation, parameters, paints, bounds, rule and the path, including each anchor and handle. A hit compares keys as well as hashes (`plugins/src/effect.rs:126–163,199–249`). RB119's weaker cache holds exact straight and open paths but replaces closed cubics with counts. The S4 and S5 deletions both leave four subpaths and 14 anchors.

**Measured.** Start with one warm placement. Delete S4, Undo, Redo, Undo, then do the same for S5. Continue with S2,S3,S2,S4,S2,S5,S3,S4,S3,S5,S4. The 13 targets cross all 12 ordered pairs of different alternatives. In particular the S4 entry is still present when S5 first replaces it. The original star, parameters, placement and sink stay fixed. Repeat on the case 7 upper y control. At z=(40,308) pt both reduced inputs even have the same bounds, (26.71302193,25) to (180,308) pt. This also catches a cache that keeps exact bounds. At the original z=(40,150) pt their upper y bounds differ, 160 and 170 pt.

| Delivered source | Small disk only, S4 removed | Large disk only, S5 removed |
|---|---:|---:|
| D−3.7 at (165,150) pt | +1.3 pt, empty | −3.7 pt, filled |
| D−3.7 at (150,150) pt | −3.7 pt, filled | −3.7 pt, filled |

The ring point decides the substitution. The centre alone misses it. The exact source model has zero mismatches. The count cache misdelivers six times per sequence, at the delete and Redo of each of three S5 visits. The version retaining bounds misses six times only on the high y sequence. These counts model reuse without replacement on a false hit. First failure suffices. There are 104 deletion and traversal deliveries per sink per draw (2 × 13 × 4), plus two history clears, apart from primes, readbacks and repeats.

**Ablation.** Remove both sequences. Each remaining fixed deletion file sees only one reduced set. Each double uses a fresh file. The walk substitutes two different reduced sets at fixed other inputs only when deletion comes last. None of the new eight walks ends with an S4/S5 exchange. All eight then pass the per-document count cache, as did the previous eight. With either sequence the RB119 cache fails regardless of order. With both it also fails with the bounds check. The test rejects a wrong delivery or wrong producer. Merely using a different internal index while validating the full request is harmless.

**Paper custody.** Start the source process empty. Prove a live dispatch, population and warm reuse per sink. Retain the predecessor through the alternative. The pin's process cache holds 512 entries, resets past 1,048,576 weight units and skips an entry over 262,144 (`plugins/src/effect.rs:46–51,218–227,260,275–285,553–563`). The fixture needs just five distinct keys. Use a reference return small enough to keep them. A reset across the S4/S5 test cannot earn a pass. New processes read the artifacts without disturbing that cache. The other credited reuse is the case 3–4 materialised rendition, including missing provider, stale edit, and provider-present V6 reopen. V15 is still owed. Timing, eviction policy, unlisted tiers and grouped history carry no closure claim.

### X71

**Source.** E denotes `engine/src/cmd/edit.rs`, H denotes `ui-egui/src/panels/history.rs`. Direct-select all target anchors together and issue one `edit.clear` with keepJoined=false. E:233–240,1351–1364,1438–1442 reaches `engine/src/cmd/path.rs:2144–2154,2212–2230,2283–2298`. The edit acts on original indices. A surviving multi-subpath path keeps its node. This is a source prediction.

| Command or action | First delivery and limit |
|---|---|
| `edit.undo`, `edit.redo` (E:131–132,826–855,875–904) | Both single commands cross the five classes and every fixed anchor, storage and deletion cell. Compare each first delivery. The UI backward and forward actions call these commands (H:257–264,271–283). |
| Select a History row (H:238–249) | Jump back five and forward five in the walk. Each UI action loops over single commands. Compare the destination. No separate engine jump or double-deletion jump is claimed. |
| `edit.newDocumentFromState` (E:142–150,941–986) | From walk state five copy the pre-walk row. Verify its first A against A2's effect input. Bind the new tab identity, untitled name, created time, reset modified date and empty history separately. Close it and check the source at state five. |
| `edit.clearHistory` (E:133–141,926–934) | After return, verify both empty stacks, revision +1 and the first unchanged A and A2. Also clear after each substitution sequence. The effect addition and last undone deletion force both stacks nonempty first. Verify the cleared count and first unchanged baseline. A matching picture cannot prove history was cleared. |
| `edit.undoGroup.begin`, `edit.undoGroup.end` (E:151–168) | Excluded, including end with cancel, which can undo edits. `file.revert` reloads a file and clears history (`engine/src/cmd/fileio/save.rs:1532–1538`). It is outside the traversal schedule. |

**Measured deletion matrix.** The 12 individual slot files cross four targets with first, third and last. Each runs delete, Undo, Redo, Undo. All 29 single-history mutants fail. In F0 order also run all six unordered pairs from S2 through S5 with the same four commands, 24 deliveries. On either baseline the four membership bits in row order are S2 present, S3 present, S4 present, and S4 present XOR S5 present. They uniquely identify the 16 possible subsets. The geometric probe checked both baselines and all single and double deletions, 22 states. Its smallest absolute margin was 0.1 pt. The pair model catches all 24 one-contribution errors (6 pairs × 2 choices × Undo or Redo). A Redo forgetting a separated final run fails precisely S2+S5 and S3+S5. Keeping S5 in either leaves the centre empty. It must fill. Omitting those pairs lets that fault through.

**Order.** The three wrong restorers from round 7 still lose against the native order on at least one pair. The snapshot model passes all six. Reordering contours preserves winding sums and distance. A correct guest can return contours in spatial order. The runner must compare the issued source with live native fields, ordered guest input, producer, saved native file and reopened source. SVG carries the baked result. It must preserve that result's projected contour order. Round 7's inference from SVG back to source is withdrawn.

**Pairs and residuals.** The 480 signed anchor steps retain the full 6 × 5 × 2 × 2 × 4 product of prestate, tip, axis, sign and magnitude. The six bit rows cover all four values of every pair of the four other cached classes. The 450 radial steps cross all six prestates, first/third/last S1 placement, five start slots and five vertices. Rotation puts each tip at every stored index. Both incident edges are tested each time. The substitution cycle crosses previous and next single deletions in both directions on both specified baselines. Doubles test every pair in F0 order. Every fixed block repeats per sink. Each conversion axis is formatted independently at `svg/src/export/output.rs:410–415,476–485` and widened independently at `svg/src/import/convert.rs:130–143`. This licenses the single-component checks only. [X71](../X71r-review.md#L35) leaves other pairs, arbitrary slot permutations, nonradial steps crossed with storage, unscheduled coordinate/offset combinations, neighbour-dependent conversions outside recorded pairs, edit adjacency and faults requiring three or more axes uncredited.

### SVG controls

**Source.** `svg/src/export.rs:42–53,105–117` bakes then translates by (+64,+64) pt. `effects/src/bake.rs:69–86,105–111,835–839` turns one returned contour into a Path. The simple fill in `svg/src/export/nodes.rs:197–202,224–250,972–989` uses `basic_shape` from `svg/src/export/output.rs:461–497`. One closed straight contour of 14, 128 or 14,880 anchors gives `polygon` with `points`, an implicit close and no `d`. Several contours take the path route. Compare the raw multiplicity first, then normalize pairs to move, lines and close for reimport (`svg/src/import/importer.rs:743–766`). Expected numbers come from the issued bypass bits, or from the validated return of a real offset.

**Measured scalar and tag model.** The old raw expectation started `M12.062 24.312 L12.188 24.438`. The new geometry attribute starts `points="12.062,24.312 12.188,24.438`. Case 8 gives all 14 pairs. The pinned number formatter (`svg/src/lib.rs:681–745`) matched all 28 components. The model rejects a path substitute, a reordered list and a missing pair. The element choice is from source. No actual XML writer or importer ran.

| Conversion | Round 8 control and result |
|---|---|
| Original plate | Unchanged 4,960 x and 3,008 y ties, with two neighbours each. 23,904 list entries, 14,880 vertices cycling 9,024 y entries. All exact after T. Half-up below 10 fails on 16 axis values including 8.3125 → 8.313 instead of 8.312. A wide tie window fails on 7,968 neighbours. |
| Transpose | Swap x,y of every vertex in a second polygon. Both axes now reach every odd sixteenth in (8,628) and both specified neighbours. Both 14,880-pair raw lists match. Y-only half-up at 512 and above fails at 464 ties including 512.0625 → 512.063 instead of 512.062. Removing the transpose leaves zero failures for that mutant. |
| Random polygon | Keep all 2,048 old values, including the 428 y above 384 and 198 at least 512 counted by RB119. No high y is a tie. All match exact rounding. Use the entire unclipped geometry even outside the artboard. |
| Reader | Keep the four files including the 18-triangle file and its 34 distinct axis, binade, integral-digit-count and direction cells. The fifth file extends y through binade 9. At x=12 its two first y values 600.500030517578125 and 600.500091552734375 cast to 600.5 and 600.5001220703125 pt. Both directions now occur in 36 cells overall. |

**Replay.** A binary halfway value of a three-place decimal is an odd sixteenth since the odd numerator over 2,000 must cancel 125. For each odd j from 129 to 10,047 inclusive put t=j/16, then t−δ and t+δ in X. Stop Y at j=6,143. Use δ=max(ulp(t),ulp(abs(t−64))) where ulp uses the positive next f64 spacing. Pair X[n] and Y[n mod 9024], then swap for the second plate. Subtract 64 for document inputs. At a tie round 125j/2 to an even integer then divide by 1,000. On either side use the corresponding lower or upper integer. The random stream below is unchanged. Other conversion values receive only their scheduled comparisons.

### Fixed rounding checks and X70 admission

**Measured.** The old residue test retained 6,600 of 30,001 ticks. Rejecting exact binary16 then removed 24 more. Both tests are gone. All 49 binary16-exact ticks on this grid are eligible before ordinary separation and geometry checks. A field retry depends only on separation from earlier fields. Full-attempt admission uses geometry and reference transitions. No candidate, rounding property, catalogue result or treatment of a faulty state enters admission. This follows [amended X70](../X70r-convergence.md#L208) and the distinction in [AX2](../AX2-admission-confirm.md). Within the credited F0 samples from 3 to 9 pt the largest gap is 1.5 pt (net radius 0.75 pt). The endpoints expose monotone clamps. No continuity or accuracy between samples is claimed. The held offsets test actual requests, history and reuse only at their issued values.

Use the isolated S3 interval at z=(40,150) pt. Check ±x and ±y on the raw return, native read, projected SVG and import. The raw endpoint tolerance is 0.001 pt. It is decisive before the SVG allowance. The six added case 7 reference returns passed all three modeled sinks.

| d in pt | Required east x in pt | Fault and wrong radius in pt |
|---:|---:|---|
| 4.375 | 44.375 | Exact multiple of 0.005. A hundredth tie goes to 4.37 or 4.38. |
| 4.49 | 44.49 | Exact decimal grid. Binary16 gives 4.48828125. |
| 4.4921875 | 44.4921875 | Exact binary16. Both decimal grids give 4.49. |
| 4.5 | 44.5 | Exact on all three grids. A strict upward step at a half point gives 4.505. |
| 4.5078125 | 44.5078125 | Exact binary16. Both decimal grids give 4.51. |
| 4.51 | 44.51 | Exact decimal grid. Binary16 gives 4.51171875. |
| 4.818359375 (retained case 8) | 44.818359375 | Halfway between 4.81640625 and 4.8203125. Either misses by 0.001953125. |

**Hard counterexample.** In new attempt 1 replace just the four ticks by 32500,35000,37500,40000. This is a constructed legal input, separate from the seed stream. It passed every admission check with the same S2 witness. All four offsets survive conversion to 0.01, 0.005 and binary16 unchanged. A radius-only guest snapping to 0.005 passes that entire held tuple. It misses the two binary16-exact flanks by 0.0021875 pt on every fixed run. The real seventh draw also uses 3.7550 pt at d″. This exact 0.005 multiple was impossible under round 7.

**Ablations.** An unconditional rounding fault has redundant controls, including the old 4.8177 pt input. Dropping a single plate cannot make all of those disappear. The scratch probe therefore also removes one witness at a time for narrower faults. On each half of [4.49,4.51] pt split at 4.5, test snapping only there to each decimal grid, or to binary16. Both decimal faults fail only on that half's binary16-exact flank. The binary16 fault fails only on that half's decimal flank (0.00171875 pt). With its own witness removed each of the six faults survives all eight recorded tuples and the remaining fixed offsets. For a hundredth-tie-only guest, removing 4.375 leaves seven tuples with no trigger. For a strict next-0.005 step at half-integers in [3,6], removing 4.5 leaves eight. For rounding only exact binary16 midpoints in [4,8), removing 4.818359375 leaves eight. These are diagnostic mutations after admission. None changes the draw.

### Generator and admission in execution order

**Reproduction.** The paper seed is the previous constant `0x12130b10`, with no derivation or search. Start from the literal once. The runner must choose and record a fresh nonzero u64 after freeze. In each call replace x by x XOR (x << 13), then x XOR (x >> 7), then x XOR (x << 17), truncating to 64 bits after each operation. Return the resulting unsigned x. Write I(a,b) for a + next() mod (b−a+1). Every I consumes one output, with inclusive bounds and no bias correction. One continuous stream serves all attempts starting at 1. A rejection consumes the entire attempt. The paper replay stops after eight accepts. Replay recorded values first. Regeneration independently checks those values.

1. Draw d,d′,d″,d‴ in that order with I(30000,60000), units 0.0001 pt. Repeat only the current field until its absolute difference from every earlier tick is ≥500. Let m be the largest tick.
2. For point pairs take x then y in 0.01 pt. Draw S1 centre I(4000,8000) twice, radius I(3000,4000) and rotation I(−900,−181) in tenths of a degree. Draw P0 with I(11000,13000), I(3000,4500). Draw P1−P0 with I(5000,6500), I(5500,7000). Draw P2−P0 with I(−500,500), I(5200,6400). Draw z with I(3000,5000), I(14000,16000). Draw the shared circle centre with I(14000,16000) twice.
3. Draw r4=I(1500,2500), ccw4=I(0,1) with 1 meaning counter-clockwise on screen, then r5=I(200+floor((m+99)/100),r4−200). The old lower bound floor(m/100)+201 now differs by one tick when m is divisible by 100. S5 runs opposite S4. Both start east before rotation, with cardinal anchors and tangent handles of length 0.5522847498 times radius.
4. Draw starts I(0,4), I(0,3), I(0,3) for S1,S4,S5. Rotate each cycle left by its start. S1's cycle is 0,2,4,1,3. Shuffle subpath numbers [0,1,2,3,4] by swapping i and I(0,i) for i=4,3,2,1. Zero denotes S1.
5. Draw the geometric vertex k=I(0,4). Draw v as two I(−200,200) until its squared integer length lies in [2500,40000]. Repeat for v′ with the additional requirement that the squared difference is ≥2500. Draw the deletion I(0,3) for S2 through S5 and repeat the second I(0,3) until different.
6. Draw s with I(850,1150) until outside [951,1049]. Repeat for s′ also requiring an absolute difference of ≥20. Both are thousandths.
7. Use round-to-nearest-even binary64 throughout, no fused operations or reassociation. Divide point integers and radii by 100.0 before arithmetic. S1 vertex j uses angle (rotation/10.0 + 72.0·j) times the nearest binary64 π/180, then centre plus radius times cosine and sine. Form P1 and P2 by adding their respective deltas to P0, then P3=(P0+P1)−P2. Take component minima and maxima over five S1 vertices, P0+(0,−15), P0, P3, z twice and the eight circle anchors. Do not include control handles. For x then y multiply bounds by 100.0 and draw I(ceil(low),floor(high)). This is the origin in hundredths.
8. Shuffle [0,1,2,3,4] as in step 4. Restart from that array if the last class is 1. Codes are offset to d″, toggle fill, move k by v, delete, scale about the origin. Scale with o+(p−o)·s in document points. Apply the corresponding d‴, v′, alternative deletion or s′ to the prefix of length four after Undo. Restore exact saved pre-edit coordinates on the fresh reverse edits.
9. At each of the four offsets check the star centre distance ≥d+1, S2 interior clearance ≥d+1 from the closed outline, beak outside under both rules with nonzero-tangent feet and anchors farther than d+0.01, radius bounds and all distinct pairs except S4/S5 at distance ≥2d+2. Require z outside both fills. Distances here are pt. For the S2 witness maximize distance to the lead, cubic and closing chord over nonzero interior half-point grid sites in its bounding box. Visit increasing y then x, retain the first strict maximum. Refine in a ±0.50 pt square there on the 0.01 pt grid in the same order, updating only on improvement. Use the recorded maximizer below. At t=1/2 use the zero tangent as the cusp, with beak at tip−0.9d·B″/|B″|.
10. Build F under the current rule including implicit closure. Include the point S3 and all centrelines G. Use D=0 inside F and distance to F∪G elsewhere. Compare the sign of D−d on the quarter-point lattice common to the two bounds grown by d+1 pt. Check d to d′ and its reverse, all kept prefixes, every distinct changed state against baseline, every legal Undo fork and both comparisons of the third value, and reverse returns. An eligible flip clears 0.002 pt on both sides. For each required part a centre nearest that part on either side clears 0.004 pt. Check nine x samples spaced 0.0005 pt and centred there. Use all present subpaths for offset and scale, both incident segments for an anchor, and the changed subpath for deletion. A missing witness rejects the attempt. Fill needs the ordinary flip. Only after admission run the frozen reference and fault comparisons.

**Measured implementation detail.** The scratch model flattens cubic B into n equal intervals, n=ceil(sqrt(max(|B″(0)|,|B″(1)|)/(8·tolerance))), at least one. It uses 1e−6 pt for lattice input, f32 residuals and an extra 0.000002 pt numerical guard on both flip thresholds. Take the largest smaller absolute margin, breaking ties in grid order. Per-part distance fields are shared for identical point bits within an attempt. Sum signed windings, take minimum distance and use the current rule. Far outside, only the lower bound D−d≥1.2 is needed. For the S2 search the probe uses a 1e−7 pt winding approximation and minimizes each cubic distance on a 1/1024 parameter mesh with 120 golden-section steps around local minima. Pair-gap screening samples both directions at ≤0.5 pt intervals on 0.001 pt polylines. For perpendicular feet it brackets sign changes of (q−B)·B′ on 40,000 intervals and bisects 60 times, ignoring derivatives of length ≤1e−6 at the cusp. These are numerical checks, not certified root isolation. The origin is separately regenerated from anchors. The geometry builder used its flattened extents. The separate anchor calculation above reproduced every admitted origin. Only the anchor calculation defines the draw.

**Independent random conversion stream.** Start the same next() at literal `0x0b107a1e` once. Rejected geometry consumes no outputs from this stream. For each admitted draw output 128 pairs x then y. Each SVG component is 8+(next() mod (620·2²⁰))/2²⁰. Subtract 64 for the actual vertex. For exact decimal checking divide (8·2²⁰+k)·1,000 by 2²⁰, comparing the remainder with 2¹⁹ and choosing the even quotient at equality. The random file records draw, zero-based scalar index, the numerator **including** 8·2²⁰ and the written string. Its hash and every first pair are unchanged from round 7.

### Eight admitted draws

**Measured.** Attempt 4 is the only discard. Its minimum sampled gap 10.551095 pt is below 13.5230 pt at d‴=5.7615. The eight records regenerate all 46 integer fields before the computed witness, including the attempt number. The replay also recomputed all eight S2 witnesses. The origin bounds here are hundredths of a point.

| Attempt | x inclusive | y inclusive | Origin in pt | Number outside 0.001 pt if rounded to 0.01 / 0.005 / binary16 |
|---|---|---|---|---|
| 1 | 3501…18366 | 1040…16442 | (67.80,127.39) | 3 / 3 / 0 |
| 2 | 2756…18273 | 2517…17107 | (93.83,59.33) | 3 / 3 / 0 |
| 3 | 2048…19457 | 2749…17081 | (98.79,43.45) | 2 / 2 / 1 |
| 4 | 3513…16357 | 2166…17307 | (112.60,146.97) | discarded |
| 5 | 1049…18449 | 1550…16807 | (108.93,134.50) | 3 / 2 / 0 |
| 6 | 2340…16932 | 1636…17143 | (23.46,25.51) | 3 / 3 / 1 |
| 7 | 1345…17739 | 2503…16230 | (169.23,75.35) | 3 / 2 / 1 |
| 8 | 3068…18808 | 2254…16700 | (118.68,61.55) | 3 / 2 / 1 |
| 9 | 1726…18303 | 2433…17339 | (140.20,58.20) | 4 / 1 / 1 |

The last column counts all four fields offline. The live walk issues d‴ only when offset is last. It gives no kill-rate estimate.

Each line has 48 integers. Read attempt, d, d′, d″, d‴, radius of S1, rotation, r4, r5, ccw4, s, s′, starts of S1,S4,S5, k, deletion and alternative, five subpath numbers, five walk codes, then ten x,y pairs for S1 centre, P0, P1−P0, P2−P0, z, circle centre, v, v′, origin and S2 witness. For the recorded-file hash use tabs between numbers and LF after each line.

```text
1 38689 48679 37412 31006 3620 -431 1659 1162 1 913 1067 4 3 2 0 1 0 4 2 3 0 1 2 0 4 1 3 7093 4318 12349 3280 5764 5698 -253 6215 3588 15239 15992 14783 51 -78 173 24 6780 12739 15193 3949
2 35715 57305 48521 32170 3236 -281 2273 848 1 1134 1082 3 3 2 4 1 3 1 0 3 2 4 4 2 1 0 3 5961 7040 12643 4017 5896 6512 270 5679 3496 15108 16000 14834 70 49 64 -71 9383 5933 15677 5395
3 51291 55778 41069 54104 3494 -264 2266 1163 1 895 1064 0 3 3 1 2 3 1 3 4 0 2 3 4 1 0 2 5493 6980 12934 4249 6096 6955 -427 5947 4590 14356 14908 14815 116 -104 -102 -53 9879 4345 16207 5789
5 30128 30859 32997 39882 3400 -570 1583 727 0 1099 922 3 2 0 1 1 0 3 0 4 1 2 0 2 4 1 3 4223 5368 12437 3050 5684 5702 -328 5335 3856 14517 15583 15224 110 -138 22 -151 10893 13450 15390 4090
6 51021 44064 41584 31797 3683 -732 2221 1603 0 1079 1116 3 3 0 4 3 1 1 2 0 3 4 4 0 2 1 3 5364 7995 11319 3136 5222 6986 -68 6101 4214 15105 14711 14922 -151 -108 -136 71 2346 2551 14085 4545
7 46938 56756 59803 32138 3703 -327 2158 1907 1 1081 1120 4 3 0 3 3 1 0 2 3 1 4 2 3 1 0 4 5041 7428 12371 4003 5619 5609 412 6383 4494 15524 15582 14072 -104 93 -44 -113 16923 7535 14957 4480
8 56786 34162 37550 38105 3102 -328 1861 1435 0 919 881 0 2 2 1 1 0 2 3 1 4 0 0 2 4 1 3 6165 5369 12870 3754 6352 5921 413 6137 4467 15379 15086 14839 -51 143 153 -83 11868 6155 15933 4595
9 33330 45458 53555 39654 3521 -484 2495 1669 1 1111 851 0 0 1 2 3 1 0 4 3 2 1 4 3 2 1 0 5164 6793 11103 3933 6119 5949 39 6298 3192 15672 15808 14845 49 -57 177 -54 14020 5820 14097 4719
```

**Changes from [RB120](../RB120-vc-review.md).** The generator consumes fewer RNG outputs because it no longer retries on decimal residues. The offsets, geometry, walk and witness can all change. The following are the complete old records in matching ordinal order for a field-by-field old → new comparison. These are frozen regression inputs only. Neither old acceptance filter participates in this round.

```text
2 48177 38722 37679 53578 3061 -827 1964 1054 1 1113 858 0 0 3 4 2 3 2 4 3 1 0 1 0 3 4 2 6647 5936 12512 4143 5534 6300 232 6334 3603 14575 14621 14027 157 109 -82 -13 5137 13911 15222 5029
3 40471 41129 59224 49775 3488 -601 2361 1674 1 1096 929 3 0 0 3 0 3 2 4 0 3 1 1 0 3 2 4 7589 7465 12014 3131 5179 6869 -199 6242 3143 15652 14613 15741 -157 55 -76 -117 4565 1902 14747 4391
4 35571 59875 58420 45777 3419 -206 1672 1147 1 898 1131 3 0 2 1 2 0 2 1 3 0 4 0 3 1 4 2 7202 7190 11337 3591 5066 5699 -100 6312 4437 15926 14000 14345 -189 22 2 -119 6389 11697 13790 4122
5 54272 45173 51021 36170 3446 -590 1674 1104 0 1117 897 4 3 3 1 1 2 0 4 1 3 2 0 3 4 1 2 6946 6877 12642 3203 6082 5876 -132 5904 3227 14648 14516 14307 140 10 -9 79 17518 3802 15700 4123
6 33572 38279 57528 44673 3252 -475 2083 1811 1 1150 1083 4 3 0 1 3 2 4 3 0 2 1 0 3 4 1 2 4335 5756 11178 4141 5628 6133 -165 6146 3049 14086 14383 14061 129 -85 -6 -125 13784 5573 14022 5055
7 57480 40824 36471 45370 3763 -453 2039 1360 1 1103 927 0 0 2 3 1 2 4 2 0 3 1 0 3 2 1 4 6968 4333 11394 3325 6156 6312 21 5655 3103 14621 15453 14717 61 128 -88 81 13110 12130 14574 4613
8 55928 43270 32978 57073 3836 -430 2339 1465 1 1101 911 3 0 2 0 0 1 1 0 4 2 3 3 1 0 2 4 4619 4743 12192 4009 5960 6677 -266 5343 4960 15541 15013 14315 -5 76 -120 -117 11524 15064 15416 5656
9 47030 53573 32973 46223 3919 -621 2242 891 0 899 1054 2 3 3 1 1 2 2 1 3 4 0 1 2 3 0 4 7747 6357 11660 3982 5364 5627 -223 5718 3621 14473 14413 15725 -147 -27 -118 89 9625 8877 14369 4777
```

The previous attempt 1 origin was (52.51,8.99) pt, rejected then. The previous attempt 2 gave (51.37,139.11) pt. Previous attempt 4 was the third accepted record. P1.x=164.03000000000000114, P2.x=112.37000000000000455 and P3.x=165.02999999999997272 pt still give floor(100·hi.x)=16502. The span 12597 and next value 4380873735032228057 give remainder 2483 and origin 3906+2483=6389, hence (63.89,116.97) pt. The round 6 rational shortcut gave 16503 and 4191 or 41.91 pt. Keep the binary64 rule. All eight old records also passed the new admission replay including d′. A separate scalar replay reproduced both sets of nine bounds and all 16 records up to the computed witness. The original nine-box table and full attempt 4 arithmetic remain below in round 7.

**Counts.** For each new record the model visits 325 nonempty ordered prefixes including the extra fill-last stress paths. The legal last-value forks use the 96 allowed orders only. There are 47 distinct modeled states including d′. Per draw there are 93 kept or initial transitions, 46 baseline comparisons, 6 distinct forks × 3 comparisons and 7 drawn Undo, alternative and reverse checks. Count each symmetric flip once, including the initial offset reversal. This gives 164 comparisons per draw, 1,312 overall, and 2,120 labelled bands. At least 286 grid sites flipped per comparison. The weakest selected part centre had 0.008003 pt clearance. It was the sole eligible centre for S1 segment 3 at (79.50,93.00) pt on attempt 3's alternate anchor. D−d changed from −0.008003 to +0.142610 pt. The nine points retain at least the centre margin minus 0.002 pt because D is 1-Lipschitz. The replay trace matched byte for byte.

### Earlier controls and positive run

**Measured.** The fixed anchor schedule still has 480 transitions, 960 bands, 222 shared centres and minimum nine-sample clearance 0.002215006 pt. Its bytes match round 6. All 18 variants of the 0.25 pt rounded key fail. On V6 reopen the moved geometry empties (56.50,24.00) and fills (64.25,24.00) pt. The stale rendition reverses both. The storage block retains all 60 witnesses, 450 transitions, 900 edge checks and minimum clearance 0.002674037 pt. All 30 index/slot, 50 index/vertex and 36 prestate/slot edge faults fail. Removing the last slot lets the final-anchor fault through. Removing the last single-deletion slot lets the shared-prefix Undo through. Each of the five stale Undo classes, both stale Redo variants and the first-step-only jump fails on all eight new orders. [RB77](../RB77-vc-review.md) · [RB99](../RB99-vc-review.md) · [RB100](../RB100-vc-review.md)

**Contour check.** I ran the earlier history controls once per new draw. The initial polygon builder used a marching grid of pitch 0.2 pt with origin 0.1 pt. On attempt 7, after moving vertex 3, deleting S5, changing fill and offset, then applying the alternative scale 1.120, its reference filled (41.75,97.00) pt. The oracle correctly rejected it. The point is outside, with the foot on S1's 1→3 chord at parameter 0.32706828. Direct segment distance is 5.983106979 pt against d″=5.9803 pt. The next chord 0→2 is 5.987959342 pt away. The polygon had passed all 49,060 piece endpoints, yet failed one of 532,621 grid sites.

I changed the **scratch return construction** to the existing finer range-plate mesh, pitch 0.125 pt with origin zero, on every history input. Keep the independent D field, the 0.25 pt comparison lattice, the 0.001 pt tolerance, the samples and all eight records unchanged. On attempt 7 the rebuilt return passed all 52,952 piece endpoints and the same 532,621 grid sites. The new reference passes all eight alternative-state comparisons. The copy alias, stale Undo branch, stale return, per-subpath union and needle each fail all eight, 40 of 40 negative jobs. The centre alone distinguishes the union in all eight, with minimum correct D−d of 4.2572 pt. These jobs model the history comparisons on the indicated states, not all of VectorCraft. The contour builder's success at those states does not prove a uniform approximation bound.

**Regression accounting.** I also replayed the earlier fixed suite and archived first-draw controls. The 54 negative jobs comprise 31 geometry/field controls, 5 history, 11 semantics, 5 delivery, one calibration-band fault and one quantized-alternatives check. All exited 1. The six positive jobs (reference, history, semantics, delivery, ring margin and reader ties) exited 0. Archive admission ran separately. The fixed F0 controls are identical for all new draws, so they were computed once. Five history faults depend on the drawn shape. They were exercised again on every new shape as above. The old quantized-alternatives check is an archived diagnostic. Rounding credit comes from the fixed cases. The reference probe uses a bounding-box tree to evaluate the same winding and nearest-segment tests. The geometry tolerances and receipt checks are unchanged.

**Trace and limits.** The star edit reaches `engine/src/cmd/addons/pathtools.rs:558–586`. The null guest leaves the original path (`effects/src/geometry.rs:571–576` also does this on failure). It misses z+(d−0.1,0) and leaves a boundary at D=0. The native profile uses `format/src/lib.rs:397–451`. Case 3 fixes title, time, options and envelope. The saved file and decoder must agree with the edit and the bound return. The proposed runner hashes the full actual guest inputs and outputs, every reuse and every artifact. [RN2](../RN2-runner-contract.md) requires `obs.first_delivery@1`, `obs.route_trace@1`, `obs.handoff@1`, `obs.native_state@1` and `obs.file_fields@1` on the reviewed normal path. A host label or a matching picture alone proves neither a cache hit nor history, adoption or freshness. These are X69 obligations. [MX1](../MX1-finding-classes.md) and [MX3](../MX3-x67-checklist.md) distinguish them from the geometry, conversion and draw checks.

There was no app build, live guest, real cache, validator for private receipts, UI action, native file, actual SVG export, usvg parse or runner. File comparisons above are numerical and simplified field models. Reader ties use decimal to f64 to f32. No live input digests are available. No delivery grade changes.

### Reproduction and structural validation

**Scratch.** All paths below are relative to `~/.cache/p10i-1213/`. The Rust probes use toolchain 1.100.0, offline builds with three jobs, no external dependencies and local tmp and target directories. In each directory concatenate `src/*.rs` in bytewise filename order for the source SHA-256. Run the binaries from the scratch target directory with the indicated working directories. The scratch files are aids. The specification, integers and control results above stand on their own.

| Directory and invocation from that directory | Source SHA-256 |
|---|---|
| `admission` · release `p10i-admission admission trace.tsv recorded-values.tsv` then `p10i-admission replay replay.tsv recorded-values.tsv`. Also replay `hard.tsv` and `../archive.tsv`. | `6ca932aa42c19ca04204eea8241c5ab6d06b5f870ab3341f13bfdde62db0ebfd` |
| `probe` · debug `p10i-probe` with the new records, 48 checks | `28286369d630e6c1144533ab9ed12716b141ace4c3c2779c7e0a77b3da6b0d6f` |
| `proof` · release `p10i-proof proof` for the F0 deletion geometry, held inputs and six extra rounding cases | `8a0cc7569c99da40b6685fc312d6c5176c8e3d455d0627188e00ac37ae56349a` |
| `fixed` · debug `p10f-probe` with updated orders for the 480 steps, V6, earlier ties and history | `7bb65f00bf1446980e3a01fd351e15cbc53e337bac1c55f07a71a9515958bf18` |
| `fast` · release `p10i-regression` with the archived controls in `run-probe.py` | `343b6858d610236800b14c928db13adc7540162af00a5c9829669abc050ae32a` |
| `aligned` · release `p10i-aligned` through `jobs.py` with the new records. Set LEGACY_GRID=1 on the attempt 7 history reference to reproduce the coarse-mesh failure. | `c76548042c317eac21b417178f5ce33681caae03ea325f599357c08ac301c1db` |

| Artifact | SHA-256 |
|---|---|
| `admission/recorded-values.tsv` | `6b59a1adb81d96897ab43e0cc2f24d533ca6e1bf3f79fc30e66c836adfd5b71d` |
| `admission/trace.tsv` | `b0c76bada819c62e165248eb51f4419792c53e526f53a78864567b80a00e7dcb` |
| `admission/hard-trace.tsv` | `0896b0c9cb4c0f6a471769eea7a51e803949ef48bfd54e1471f33cc66868504d` |
| `archive.tsv` | `6d8d20f4a1be53a73a48aea95740b61d28d4ccf56f1dd5b8b45845c79e2e22da` |
| `admission/archive-trace.tsv` | `ed9d6b60839679b01a3cb6721f4fc678b707350199eb12902933a93eb0820e95` |
| `probe/random-plate.tsv` | `0e6947dcb5d9ca40a3edf529fc3fc5bae2aaaef87290c66a7eaecc5f841da797` |
| `probe/probe.log` | `3b83536c93ac93e85429bc728f780eb6013da734ca2eede68d9703e59e7efd3f` |
| `proof/proof.log` | `08281b1d4d3823fb080e2eb59243e4373c2bc42979d39a9a2839461940690ee0` |
| `fixed/schedule.tsv` | `f0ec5a62eb5d4ef00c0121410c86891ef18fd97530ebabe82fbac867cea700a2` |
| `fixed/current.log` | `d825317d3126e55da29cdc853d7257b2a348d3b851e1ee4d86a128bfbd4e19a0` |
| `fast/fast.log` | `1560153ca7d25a9f0ea5039cf79b9c987a83fb018eaf6c58b052d1012cd04fbc` |
| `aligned/original7.log` | `729731a718c4e8d60a24f8649c1125d0258c3184b3d1a71fced74ae2fd394667` |
| `aligned/results.txt` | `c54864b604759f9d5dc8f16c615bccb765aaf1eef72e6a1760ef22673a4e43f8` |
| `independent.py` | `8b70f83f7fde4d3e2b0578da9c11cfc38802e9a4864673708a26955d09ae41e0` |
| `independent.log` | `9688847959ec6dd23665d32b68d18cf5143e16a0fd68bc89e4612f548125c37f` |

**Measured document checks.** Installed only the proposed row and manifest into scratch copies of joins and gates. From plugins-home, `tools/xtask/target/debug/xtask joins docs` matched the installed report byte for byte (787 lines). Only line 11 of the 101-line study differs from the installed study. It still has twelve columns, eight cases, one held clause and one null. `xtask seams <copy>/joins ..` verified 780. The VectorCraft gate rejected zero reviews and each single review. It accepted two temporary files containing only `Verdict VC010: accept 8fa5e4b8dfb67f56`. I removed both. This checks manifest mechanics only. Independent verdicts remain required.

## Round 7 · P10h, 13 December 2026 UTC

The proposed [VC010 row](vectorcraft.tsv#L11) hashes to `9f2c1bdbb785a370`. The [VG3/VC-R1 manifest](gates-vectorcraft.tsv#L2) names `RB119-vc-review.md` as the correctness review and `RB120-vc-review.md` as the recomputation review. Round 7 closes RB99's three passing faults and RB100's replay finding. It keeps every value RB99 and RB100 reproduced: the 480 fixed transitions and their 960 bands, clearance 0.002215006 pt, the 222 shared centres, the V6 points, the 14-vertex writer tie plate, the three reader files, draws 2 to 9 and the history pass. None of those clauses changed. [RB99](../RB99-vc-review.md) · [RB100](../RB100-vc-review.md)

Only line 11 differs from the installed `joins/vectorcraft.tsv`. Columns 9 (comparison), 10 (acceptance) and 12 (evidence) changed. The row still has 12 columns, 8 cases, one held clause and one null. The acceptance text grew from 41,969 to 52,263 characters.

### Findings and deciding clauses

| Finding | Round 7 clause | Measured or paper |
|---|---|---|
| RB99 1. A refresh that misses the outgoing segment of the compound's final stored anchor passes (≥ 0.609569 over eight draws) | Storage-position block: S1 stored first, third or last in the compound, from each of its five start slots, at all six prestates, with each star vertex moved once by a radial step of about 1 pt. 450 transitions. Each has one listed witness per incident segment. | Measured. Every one of the 60 (prestate, vertex, segment) witnesses exists. Weakest nine-sample clearance 0.002674037 pt (prestates 1111 and 0101, vertex 1, incoming). RB99's fault fails in every draw. |
| RB99 2. A zip-prefix Undo forgets an appended subpath (0.8⁸ = 0.167772) | Deletion-slot history: S2, S3, S4 or S5 stored first, third or last (12 files), deleted with one `edit.clear`, then Undo, Redo, Undo, with first deliveries. Saved order is compared after the final Undo. | Measured on the history model. All 29 deletion-history faults fail. |
| RB99 3. A writer rounding ties half up only below 10 SVG units passes | Complete writer tie plate: every odd sixteenth in (8,628) on x and (8,384) on y, each with its two f64 neighbours, 14,880 vertices. A random plate per draw. A fourth reader file over binade and digit-count cells. | Measured against the pinned formatter. The RB99 writer fails on 16 plate values, including 8.3125 → 8.313 where 8.312 is expected. |
| RB100 F1. Step 10 read literally gives draw 4 origin x 41.91 pt, not 63.89 pt | The generator below states step 10 in exact binary64 operations. Draw 4 is printed with every intermediate value. | Measured. All eight recorded draws regenerate exactly. Draw 4 gives ⌊100·hi.x⌋ = 16502 and origin x 6389. |
| RB99 hard question: Undo restoring several deleted subpaths in reverse order | Three double deletions in one `edit.clear` (S2 with S3, S2 with S4, S4 with S5), Undo, then save and export with the order compared. | Measured on the order model. Each of three reverse-order restorers changes the saved order for at least one pair. |

### Hard counterexample: reverse-order restore

**Before round 7 no clause deleted two subpaths in one step.** The walk deletes one subpath. Its third value deletes the other one only after Undo has restored the first. The fork deletes nothing. So a host whose Undo restores several deleted subpaths in reverse order passed every clause.

**Restored order is observable in the files, but not in the geometry.** R is the fill of the union under the fill rule, and neither nonzero nor even-odd winding depends on subpath order. So no geometric witness can see the order. The native file stores the compound's subpath order, which the file-fields check already compares (case 3). The SVG writer serialises subpaths in compound order in one `d` attribute (`crates/svg/src/export/output.rs:406–445`). The importer keeps that serialized order (`crates/svg/src/import/importer.rs:743–766`). Both reads therefore see a wrong order.

**Source.** At `98524ed58d7e`, `edit.clear` deletes direct-selected anchors as one undo step (`crates/engine/src/cmd/edit.rs:233–240`, body at 1351). A subpath left with one anchor is removed (`crates/engine/src/cmd/draw2/anchors.rs:222–224`). Undo swaps whole document snapshots (`edit.rs:826–855`), so the pinned host restores order. That a full anchor selection on two subpaths removes both in one step is a source reading. I did not run it.

**Model (measured).** I modelled three wrong restorers. Starting from F0 order S1…S5, the results are:

| Restorer | S2+S3 | S2+S4 | S4+S5 |
|---|---|---|---|
| Insert at the recorded indices, highest first | S1,S2,S4,S3,S5 | S1,S2,S3,S5,S4 | correct |
| Append in reverse | S1,S4,S5,S3,S2 | S1,S3,S5,S4,S2 | S1,S2,S3,S5,S4 |
| Reinsert as a reversed block | S1,S3,S2,S4,S5 | S1,S4,S2,S3,S5 | S1,S2,S3,S5,S4 |

Each one fails at least one pair, and the snapshot restorer keeps all three. Deleting three or more subpaths in one step is uncredited.

### X71

**(a) History operations at the pin.** `crates/engine/src/cmd/edit.rs` at `98524ed58d7e` registers four history commands:

- `edit.undo` and `edit.redo` (lines 131–132);
- `edit.clearHistory` (133–141, body 926–934). It empties both stacks and bumps the revision, but changes no art;
- `edit.newDocumentFromState` (142–150). It makes a new document from a History row.

The History panel jump runs `edit.undo` or `edit.redo` n times in one UI action (`crates/ui-egui/src/panels/history.rs:238–249`). `edit.undoGroup.begin` and `.end` (from line 151) group later edits into one step. They do not move through history.

Round 6 issued the first two commands and the jump. Round 7 adds `edit.newDocumentFromState`, run after the history pass from the pre-walk row, with the new document's first delivery compared to A2's input. It also adds `edit.clearHistory` at the end of the walk, with first deliveries for A and A2. Undo and Redo now also cross the 450 storage transitions and the 12 deletion-slot files. No clause issues a grouped step, so grouped steps are declared uncredited.

**(b) Axes and pairs.** These are VC010's axes for the cached anchor class and its history:

1. stored anchor index j in S1, 0 to 4, including first and last;
2. S1's slot in the compound: first, third or last;
3. geometric vertex, 0 to 4;
4. incident segment: incoming or outgoing;
5. edit axis and sign;
6. step class;
7. prestate;
8. history operation;
9. deleted subpath and its slot;
10. order on restore;
11. writer number range and tie class;
12. reader number range and tie class.

| Pair | Treatment |
|---|---|
| Stored index × vertex | Full product. Start slots 0–4 put each vertex at each stored index: 25 of 25. |
| Stored index × compound slot | Full product: 5 × 3 in every prestate. |
| Stored index or slot × prestate | Full product: 6 × 15 layouts. |
| Incident segment × each of the above | Full product. Each transition checks both segment witnesses. |
| Vertex × axis × sign × step class × prestate | Full product, unchanged from round 6 (480). |
| Storage axes × axis, sign and step class | Not enumerated. The storage block uses one radial step per vertex. Declared uncredited, along with compound slots second and fourth. |
| History operation × walk class, fixed step, storage transition, deletion slot | Full product for Undo and Redo. The jumps, `newDocumentFromState` and `clearHistory` run in the walk only (declared). |
| Deleted subpath × slot × Undo or Redo | Full product: 4 × 3 × 2. |
| Restore order × double deletion | Three pairs, with order compared in both files. Three or more at once is uncredited. |
| Writer range × tie class, per axis | Complete. Every exact binary tie in the range, plus both f64 neighbours. |
| Writer x × y | Factorised on a checkable invariant. `push_num` formats each coordinate in its own call (`lib.rs:728–744`, called per coordinate at `output.rs:406–413`). Faults that depend on the pair or on neighbouring coordinates are credited only at the scheduled deliveries (declared). |
| Reader binade × digit count × direction, per axis | Full product over the 9 x cells and 8 y cells. Other features of the literal are uncredited. |
| Offset plate × coordinate plate | Unchanged: declared uncredited. |

### Measured: storage-position block

The probe models S1 alone, as RB99 and RB100 did. Storage order does not change geometry, so the 60 witnesses serve all 15 layouts. For each (prestate, vertex, segment), the witness is the first main-grid point whose nine samples are filled in the moved state. Those samples are empty when only that segment stays at its prestate position, and both values are more than 2 eps from d. All 60 are filled after the move, as expected for an outward step.

Three fault families were tested. Each fault skips the incoming or outgoing segment of the moved anchor, keyed as follows:

- **F1**: on the stored index and the compound slot (30 faults);
- **F2**: on the stored index and the vertex (50 faults);
- **F3**: on the prestate and the compound slot (36 faults).

RB99's fault is F1 (outgoing, j=4, last).

| Schedule | F1 pass | F2 pass | F3 pass | RB99 final edge |
|---|---|---|---|---|
| Round 7 block | 0/30 | 0/50 | 0/36 | caught |
| Round 6 storage (S1 first, start 0) | 20/30 | 40/50 | 24/36 | passes |
| Without the final slot | 10/30 | 0/50 | 12/36 | passes |
| Without the interior slot | 10/30 | 0/50 | 12/36 | caught |
| Start slot 0 only | 0/30 | 40/50 | 0/36 | caught |
| Prestate 0000 only | 0/30 | 0/50 | 30/36 | caught |

The block is deterministic and runs in every draw on every sink. So the pass probability over eight draws is 0 for every listed fault. RB99 bounded it at no less than 0.609569 in round 6.

### Measured: deletion-slot history

The model runs delete, Undo, Redo, Undo in each of the 12 files. A stale step delivers the previous state. Every stale step changes the deleted subpath's case 1 witness, which has a margin of at least 0.1 pt at d=3.7 pt. The witnesses are S3's (43.6,150) at D=3.6 pt and S5's (150,150), which is D=10 pt while S5 is present and filled once it is deleted.

The faults are:

- zip-prefix Undo on all subpaths, on closed contours only (RB99's variant) and on open subpaths only;
- zip-suffix Undo;
- zip-prefix Redo;
- 24 cell faults, one per Undo or Redo × S2–S5 × slot.

| Schedule | Faults that pass (of 29) |
|---|---|
| Round 7 block | 0 |
| Without the last slot | 12: all three zip-prefix Undo, zip-prefix Redo and the 8 last-slot cells |
| Without the first slot | 9: zip-suffix and the 8 first-slot cells |
| Without Redo | 13: zip-prefix Redo and the 12 Redo cells |

RB99's zip-prefix Undo passed round 6 with probability 0.8⁸ = 0.167772. It now fails in every draw.

### Measured: writer and reader ties

**Complete writer plate.** The plate has 4,960 odd sixteenths on x and 3,008 on y. Each comes with t−δ and t+δ, where δ is the larger f64 ulp of t and t−64. That gives 23,904 coordinates.

- Every value is exact in document points, and adding 64 gives the listed SVG value exactly.
- The pinned `push_num` at Rust 1.100.0 matches the exact integer reference on all 23,904, with 0 mismatches.
- The ties fill all 34 cells of axis × integral digit count × binade × direction. Each cell has at least one tie.

| Writer | Plate mismatches |
|---|---|
| Pinned | 0 |
| Half-up ties only below 10 units (RB99) | 16, including 8.3125 → 8.313 |
| Same, plate without [8,10) | 0 (ablation passes) |
| Treats values within 1e-6 of a tie as ties | 7,968, all on neighbours, 0 on ties (needs the neighbours) |
| Rounds x·1000 in f64 ties to even | 0 (correct here; listed as a control) |

**Random plate.** One xorshift64 stream seeded 0x0b107a1e gives 256 coordinates per draw. That is 2,048 in all, each 8 + k/2²⁰ SVG units. The pinned writer equals exact rounding on all 2,048. The first vertex of each draw and its written pair are:

| Draw | x | y |
|---|---|---|
| 1 | 504.9446811676025390625 → 504.945 | 607.0063018798828125 → 607.006 |
| 2 | 617.90627574920654296875 → 617.906 | 177.11617565155029296875 → 177.116 |
| 3 | 417.46709537506103515625 → 417.467 | 357.35779857635498046875 → 357.358 |
| 4 | 420.06522655487060546875 → 420.065 | 290.50878620147705078125 → 290.509 |
| 5 | 103.2864475250244140625 → 103.286 | 72.089569091796875 → 72.09 |
| 6 | 521.42292118072509765625 → 521.423 | 604.83483982086181640625 → 604.835 |
| 7 | 525.49699878692626953125 → 525.497 | 197.5041675567626953125 → 197.504 |
| 8 | 212.0542755126953125 → 212.054 | 92.424785614013671875 → 92.425 |

All 2,048 values are in `random-plate.tsv` (SHA-256 `0e6947dcb5d9ca40…`). The columns are draw, index, k and the written string.

**Fourth reader file.** It has 18 triangles. Their first anchors are exact f32 midpoints in all 9 x cells and 8 y cells of binade × integral digit count: [8,10), [10,16), [16,32), [32,64), [64,100), [100,128), [128,256), [256,512), and [512,628] on x or [256,384] on y. Each cell has one tie rounding down and one rounding up per axis. Every literal parses to its midpoint and casts to the named f32. The round-6 reader files have no tie below 10 units, so a reader rounding half up only there passed round 6. It fails the fourth file.

### Earlier faults

**Round 6 controls (measured).** I reran P10f's prebuilt round-6 probe (SHA-256 `e5979183188a30b1…`) from a copy in `~/.cache/p10h-1213/r6probe/probe6`. It exited 0 in 16 s, and all ten summary checks were true: calibration, admission, enumeration, sweep, thresholds, tolerance key, case 4, writer, reader and history. Its `schedule.tsv` is byte-identical to P10f's. Every clause that probe models is unchanged in round 7.

**Round 5 controls.** These were rerun with P10e's binary (SHA-256 `728198d03f71bf4d…`) from `~/.cache/p10h-1213/p10e-rerun`. All 54 fault controls exited 1 as expected: 31 control, 5 history, 11 semantics and 5 delivery mutants, plus calibration-band-rounded and quantize-alternates. The 7 reference jobs exited 0: the replay, the reference, the history, semantics and delivery references, the ring margin and the reader-tie reference. The replay trace matched the inherited admission trace byte for byte. In total, 61 of 61 jobs gave the expected exit code. [Rerun exit codes](/home/ash/.cache/p10h-1213/p10e-rerun.out), SHA-256 `65a4aa67751d04ec…`.

Round 7 only adds clauses, plus the comparison-column exclusions that match them, so no earlier fault can now pass.

### Held draws: generator and recorded values

The verifier replays from the recorded values. A runner that regenerates from the seed uses this generator. It reproduces all eight recorded draws exactly (measured).

**RNG.** xorshift64 with state seeded to `0x12130b10`. `next`: x ^= x << 13; x ^= x >> 7; x ^= x << 17, all on u64, returning x. `int(lo, hi) = lo + next() mod (hi − lo + 1)`. Each call consumes exactly one `next()`, whatever the range. Attempts are numbered from 1, and one stream runs across all attempts.

**Units.** Offsets are integers in 0.0001 pt. Coordinates and lengths are in 0.01 pt. Rotation is in 0.1°. Scales are in 0.001.

**Draw order within an attempt:**

1. d: repeat `int(30000,60000)` until k mod 50 ∈ [20,30].
2. d′, d″ and d‴: the same, each also at least 500 from every earlier one.
3. S1 centre (`int(4000,8000)`, `int(4000,8000)`), ρ `int(3000,4000)`, rotation `int(−900,−181)`.
4. In order:
   - P0 (`int(11000,13000)`, `int(3000,4500)`);
   - P1−P0 (`int(5000,6500)`, `int(5500,7000)`);
   - P2−P0 (`int(−500,500)`, `int(5200,6400)`);
   - z (`int(3000,5000)`, `int(14000,16000)`);
   - S4 centre (`int(14000,16000)`, `int(14000,16000)`);
   - r4 `int(1500,2500)`;
   - counter-clockwise when `int(0,1)=1`;
   - r5 `int(m/100 + 201, r4−200)` in integer arithmetic, where m is the largest of the four offsets. This equals ⌈100·(m/10000+2)⌉, because m mod 100 is never 0.
5. Start anchors: S1 `int(0,4)`, S4 `int(0,3)`, S5 `int(0,3)`.
6. Subpath order: Fisher–Yates on [0,1,2,3,4], for i = 4 down to 1, swapping i with `int(0,i)`.
7. Vertex k `int(0,4)`. v: repeat (`int(−200,200)`, `int(−200,200)`) until vx²+vy² ∈ [2500, 40000] in integers. v′: the same until (v′x−vx)²+(v′y−vy)² ≥ 2500.
8. Deleted subpath `int(0,3)` (S2 to S5). Second deleted subpath: repeat until different.
9. s: repeat `int(850,1150)` until outside [951,1049]. s′: the same until |s′−s| ≥ 20.
10. Scale origin. The arithmetic here is exact IEEE 754 binary64 with round to nearest, ties to even, in this order:
    - Convert each grid integer n to n/100.0, and ρ to ρ/100.0.
    - S1 vertex k is (c.x + cos(a)·ρ, c.y + sin(a)·ρ), where a = (rot/10.0 + 72.0·k)·(π/180), with π/180 as the binary64 constant Rust's `f64::to_radians` uses.
    - P1 = P0 + (P1−P0) and P2 = P0 + (P2−P0), as absolute points. P3 = (P0 + P1) − P2. The S2 lead is P0 + (0, −15).
    - z is used as drawn.
    - For S4 with radius r and orientation sign σ (+1 clockwise on screen, −1 counter-clockwise), the cardinal anchors are (c.x + r, c.y), (c.x, c.y + σr), (c.x − r, c.y) and (c.x, c.y − σr). S5 uses r5 and the opposite sign.
    - lo and hi are the componentwise minimum and maximum over these 18 anchors.
    - The origin is `int(⌈100·lo.x⌉, ⌊100·hi.x⌋)`, then `int(⌈100·lo.y⌉, ⌊100·hi.y⌋)`, with 100·x evaluated in binary64.

    Over all eight draws every S1 coordinate lies at least 0.000117 pt from the 0.01 pt grid (measured with glibc cos and sin). So any faithfully rounded cos and sin give the same integers there. The grid-exact bounds come from the anchors other than S1, and the operations above fix them. This rule replaces "flattened at 0.001 pt". It reproduces the recorded origin of all eight admitted attempts.
11. Walk order: Fisher–Yates restarted from [0,1,2,3,4] as in step 6, repeated until the last element is not 1 (the fill rule).

**Then, in order:** the held clause's discard conditions at all four offsets, then its per-transition admission. A failure at either step moves on to the next attempt. Admission also rejects any offset exact in binary16. The generator's step 1 can emit one, for example 36875 (3.6875 pt), but the admission run rejects it, as RB99 confirmed in P10e's admission code. None of the 32 recorded offsets is binary16-exact. Attempts 2–9 were admitted. RB100 measured that attempt 1 fails the pair-distance discard: S1 to S2 is 10.761 pt, below 11.8358 pt.

**Draw 4, every intermediate of step 10** (exact decimal values of the binary64 results):

```text
S1 v0	x=104.0238755269154893312588683329522609710693359375	y=59.87053404104324982881735195405781269073486328125
S1 v1	x=93.3504434114939130040511372499167919158935546875	y=98.62018495199941980899893678724765777587890625
S1 v2	x=53.19906349649399857071330188773572444915771484375	y=100.443448444975871325368643738329410552978515625
S1 v3	x=39.05757812923577176889011752791702747344970703125	y=62.8206363431260115248733200132846832275390625
S1 v4	x=70.4690394358607790081805433146655559539794921875	y=37.74519621885547593365117791108787059783935546875
S2 lead	x=113.3700000000000045474735088646411895751953125	y=20.909999999999996589394868351519107818603515625
S2 P0	x=113.3700000000000045474735088646411895751953125	y=35.909999999999996589394868351519107818603515625
S2 P3	x=165.029999999999972715158946812152862548828125	y=29.780000000000001136868377216160297393798828125
S3 z	x=44.36999999999999744204615126363933086395263671875	y=159.259999999999990905052982270717620849609375
S4 east	x=156.719999999999998863131622783839702606201171875	y=143.44999999999998863131622783839702606201171875
S4 south	x=140	y=126.729999999999989768184605054557323455810546875
S4 west	x=123.280000000000001136868377216160297393798828125	y=143.44999999999998863131622783839702606201171875
S4 north	x=140	y=160.169999999999987494447850622236728668212890625
S5 east	x=151.469999999999998863131622783839702606201171875	y=143.44999999999998863131622783839702606201171875
S5 south	x=140	y=154.919999999999987494447850622236728668212890625
S5 west	x=128.530000000000001136868377216160297393798828125	y=143.44999999999998863131622783839702606201171875
S5 north	x=140	y=131.979999999999989768184605054557323455810546875
lo.x=39.05757812923577176889011752791702747344970703125 100*lo.x=3905.7578129235771484673023223876953125 ceil=3906
hi.x=165.029999999999972715158946812152862548828125 100*hi.x=16502.99999999999636202119290828704833984375 floor=16502
lo.y=20.909999999999996589394868351519107818603515625 100*lo.y=2090.99999999999954525264911353588104248046875 ceil=2091
hi.y=160.169999999999987494447850622236728668212890625 100*hi.y=16016.999999999998181010596454143524169921875 floor=16016
next=4380873735032228057 span=12597 mod=2483 origin.x=6389
next=17353650496804126728 span=13926 mod=9606 origin.y=11697
```

Draw 4 has P0 = (113.37, 35.91), P1−P0 = (50.66, 56.99) and P2−P0 = (−1.00, 63.12), with S4 centre (140.00, 143.45), r4 16.72 and r5 11.47. hi.x is P3.x, and in binary64 it lands below 165.03. That gives 16502, and origin x = 3906 + 2483 = 6389, which is 63.89 pt, the recorded value. Exact rational arithmetic would give 16503 and origin 41.91 pt, RB100's mismatch.

**Origin bounds of every attempt** (integers in 0.01 pt; attempt 1 drawn but not admitted):

| Attempt | ⌈100·lo.x⌉ | ⌊100·hi.x⌋ | ⌈100·lo.y⌉ | ⌊100·hi.y⌋ | Origin |
|---|---|---|---|---|---|
| 1 | 4115 | 18174 | 474 | 16498 | (52.51, 8.99) |
| 2 | 3603 | 17814 | 2643 | 15991 | (51.37, 139.11) |
| 3 | 3143 | 17392 | 1631 | 18102 | (45.65, 19.02) |
| 4 | 3906 | 16502 | 2091 | 16016 | (63.89, 116.97) |
| 5 | 3228 | 18856 | 1703 | 15981 | (175.18, 38.02) |
| 6 | 1149 | 16971 | 2641 | 16144 | (137.84, 55.73) |
| 7 | 3103 | 17529 | 990 | 16756 | (131.10, 121.30) |
| 8 | 812 | 18418 | 1267 | 16654 | (115.24, 150.64) |
| 9 | 3621 | 17247 | 2482 | 17967 | (96.25, 88.77) |

**Recorded values.** These are the eight lines of `recorded-values.tsv`, SHA-256 `6d8d20f4a1be53a73a48aea95740b61d28d4ccf56f1dd5b8b45845c79e2e22da`, unchanged since round 2. The columns are as listed in Round 6:

- attempt, d, d′, d″, d‴, ρ, rotation, r4, r5, ccw4, s, s′;
- S1 start, S4 start, S5 start, k, first deletion, second deletion;
- subpath order (5), walk order (5);
- then x,y pairs for the S1 centre, P0, P1−P0, P2−P0, z, S4 centre, v, v′, the scale origin and the S2 witness.

The S2 witness is computed, not drawn. The probe regenerates every other value of all eight lines.

```text
2 48177 38722 37679 53578 3061 -827 1964 1054 1 1113 858 0 0 3 4 2 3 2 4 3 1 0 1 0 3 4 2 6647 5936 12512 4143 5534 6300 232 6334 3603 14575 14621 14027 157 109 -82 -13 5137 13911 15222 5029
3 40471 41129 59224 49775 3488 -601 2361 1674 1 1096 929 3 0 0 3 0 3 2 4 0 3 1 1 0 3 2 4 7589 7465 12014 3131 5179 6869 -199 6242 3143 15652 14613 15741 -157 55 -76 -117 4565 1902 14747 4391
4 35571 59875 58420 45777 3419 -206 1672 1147 1 898 1131 3 0 2 1 2 0 2 1 3 0 4 0 3 1 4 2 7202 7190 11337 3591 5066 5699 -100 6312 4437 15926 14000 14345 -189 22 2 -119 6389 11697 13790 4122
5 54272 45173 51021 36170 3446 -590 1674 1104 0 1117 897 4 3 3 1 1 2 0 4 1 3 2 0 3 4 1 2 6946 6877 12642 3203 6082 5876 -132 5904 3227 14648 14516 14307 140 10 -9 79 17518 3802 15700 4123
6 33572 38279 57528 44673 3252 -475 2083 1811 1 1150 1083 4 3 0 1 3 2 4 3 0 2 1 0 3 4 1 2 4335 5756 11178 4141 5628 6133 -165 6146 3049 14086 14383 14061 129 -85 -6 -125 13784 5573 14022 5055
7 57480 40824 36471 45370 3763 -453 2039 1360 1 1103 927 0 0 2 3 1 2 4 2 0 3 1 0 3 2 1 4 6968 4333 11394 3325 6156 6312 21 5655 3103 14621 15453 14717 61 128 -88 81 13110 12130 14574 4613
8 55928 43270 32978 57073 3836 -430 2339 1465 1 1101 911 3 0 2 0 0 1 1 0 4 2 3 3 1 0 2 4 4619 4743 12192 4009 5960 6677 -266 5343 4960 15541 15013 14315 -5 76 -120 -117 11524 15064 15416 5656
9 47030 53573 32973 46223 3919 -621 2242 891 0 899 1054 2 3 3 1 1 2 2 1 3 4 0 1 2 3 0 4 7747 6357 11660 3982 5364 5627 -223 5718 3621 14473 14413 15725 -147 -27 -118 89 9625 8877 14369 4777
```

The walk admission of the recorded draws is unchanged from round 6. The storage, deletion-slot and tie clauses are fixed fixtures and do not depend on the draw. The random plate's stream is separate, so the draw stream is untouched.

### Capability trace

A user stores a star at the end of a compound path and moves its last stored anchor. Or they undo the deletion of the last subpath, or undo the deletion of two subpaths at once. Then they save and export SVG. All of this uses `vector.effect@1` with permission none. The app seams at `plugins-vectorcraft@98524ed58d7e` are:

- `crates/engine/src/cmd/addons/pathtools.rs:558–586`: setAnchor;
- `crates/engine/src/cmd/edit.rs:131–150,233–240,826–855,926–934`: history and edit.clear;
- `crates/plugins/src/effect.rs:126–163`: the cache key;
- `crates/svg/src/export/output.rs:406–445` and `crates/svg/src/lib.rs:681–744`: the writer;
- `crates/svg/src/import/importer.rs:743–766`: reimport order.

The falsifiable test is the storage block's 60 edge witnesses, the deletion-slot witnesses with saved order, and the tie plates. The null is a do-nothing guest. It leaves the input outline, so the 60 edge witnesses stay empty, because each lies about d outside the input fill, and z+(d−0.1,0) stays empty.

### Reproduction and limits

**Probe (measured).** The probe is in `~/.cache/p10h-1213/probe` and has no Cargo dependencies. Build it with `TMPDIR=~/.cache/p10h-1213/tmp CARGO_TARGET_DIR=~/.cache/p10h-1213/target cargo build -j 3 --offline`, then run `../target/debug/p10h-probe` from `probe`. It reads `recorded-values.tsv` and writes `random-plate.tsv`. It exited 0, with 22 of 22 checks true. [Output](/home/ash/.cache/p10h-1213/probe/probe.log)

| File | SHA-256 |
|---|---|
| `src/main.rs` | `38537583287612c0365464ec46199b51ac54b6bc542c095a56587c5f1dcf1a11` |
| `src/draws.rs` | `cf313ae831555cc01ba3c91e5eb618c2d3464165e7e25bd5eaf7f53ad6ace33a` |
| `src/exact.rs` | `c7bfe41faf8045e995d606f18eff0ee06c6f8bcfbdca77509d6251f625eadd56` |
| `src/star.rs` | `8666cafa8b54bce122664c4304060f09206d2d1297ee6e6abb3e11cace53e2da` |
| `src/hist.rs` | `9936462eea975cd82cdf7114540a156eebc11b4e03eda3295452c300805239b0` |
| `src/ties.rs` | `acb2a8afcb4c95c6fc5de58910cd118e91c9a5737e4f750f19c59cc1201f4a1c` |
| `src/pin_formatter.rs` | `36a7a52efe7123d20ef9a334a9e99e9ae13a3e5fe0d7183693b740c1a07e97c2` |
| `Cargo.toml` | `b0e8477eb0f8e78d3358115e34dc46686a7548bc20eb7032c02796cb2579e906` |
| `probe.log` | `135ca88af2883206a97d1cc57c16dd359961fdbd6cc11522abf8f400fe6249dc` |
| `random-plate.tsv` | `0e6947dcb5d9ca40a3edf529fc3fc5bae2aaaef87290c66a7eaecc5f841da797` |

`pin_formatter.rs` is P10f's copy of `crates/svg/src/lib.rs:681–744`. It differs from the pin only in comments and line wrapping.

**Structural (measured).** I ran this on a scratch copy of `joins` and `gates`, with the row and the manifest installed:

- `xtask joins docs` gave the same 787 report lines as the installed copy, with 0 changed.
- `xtask seams <copy>/joins ..` reported 780 verified.
- `--gates vectorcraft` exited 1 with no reviews and with each stand-in alone.
- It exited 0 with two stand-ins whose only line was `Verdict VC010: accept 9f2c1bdbb785a370`, listed in the manifest as correctness and recomputation. I then deleted the stand-ins.

[Validation script](/home/ash/.cache/p10h-1213/build/validate.py) · [Row builder](/home/ash/.cache/p10h-1213/build/make_row.py)

**Not verified.**

- The geometry model covers S1 only. The storage witnesses lie within 15 pt of a star tip. Their margin to S2–S5 is inherited from round 6 (at least 11.7 pt), not remeasured for the radial steps.
- The deletion-slot and double-deletion results come from an abstract model. The case 1 witnesses carry the geometry. That `edit.clear` on a full anchor selection removes whole subpaths in one step is a source reading.
- `edit.newDocumentFromState` and `edit.clearHistory` are source readings. Nothing ran them.
- No VectorCraft build, guest dispatch, real cache, History panel, native or SVG file, or importer ran.
- The reader model is `parse::<f64>` followed by `as f32`, as in round 6. usvg 0.48.1 was not run.
- The reopen, history and receipt claims need the frozen observers (`obs.first_delivery@1`, `obs.handoff@1`, `obs.native_state@1`, `obs.file_fields@1`). They stay proof owed.
- I did not rerun the walk admission of the eight draws. It is unchanged from round 6.

## Round 6 · P10f, 13 December 2026 UTC

The proposed [VC010 row](vectorcraft.tsv#L11) hashes to `9ccf3f3ff1240cc2`. The [VG3/VC-R1 manifest](gates-vectorcraft.tsv#L2) names `RB99-vc-review.md` and `RB100-vc-review.md`. Round 6 closes RB77's three findings and its wording fixes. It also applies the lead's X71 steer (history operations and interacting axes) and the replay steer. RB78 accepted round 5 with no findings. Every clause RB78 relied on is unchanged: the case 7 plates and witnesses, the 8.5 pt SVG witness, the 36 round-5 `dy` controls with their listed centres, and the held draw and replay rules. [RB77](../RB77-vc-review.md) · [RB78](../RB78-vc-review.md)

Only line 11 differs from the installed `joins/vectorcraft.tsv`. Columns 9 (comparison), 10 (acceptance) and 12 (evidence) changed. The row still has 12 columns, 8 cases, one held clause and one null.

### RB77 findings and deciding clauses

| RB77 item | Round 6 clause | Measured or paper |
|---|---|---|
| 1. Key rounds anchor x to 0.25 pt, y exact | Fixed anchor steps now run on all five S1 vertices, on both axes, both signs, in four step classes {0.05, 0.10, 0.20, 0.35} pt, from all six prestates: 480 transitions, each with two admitted bands. | Measured. All 960 bands admitted. Weakest nine-sample clearance 0.002215006 pt (prestates 0101 and 1111, vertex 1, dy −0.35). |
| 1, narrower variant: dirty check that ignores one non-top anchor | Every S1 vertex has its own 80 steps per prestate. | Measured. Without the other-vertex rows, all 12 vertex 1–4 variants pass. |
| 1, RB77's `dx` centres | The row lists them for 0000 and 1000. | Measured. My admission scan reproduces all six left centres as first eligible, and each right centre is the opposite-sign left centre mirrored to 120−x, at both prestates. |
| 2. Stale V6 rendition adopted on reopen with the package present | Case 4 now reopens V6 with the package installed. The first canvas delivery must come from a fresh dispatch on V6's current input, with a receipt bound to it. Fixed witnesses at d=3.7 pt: (56.50,24.00) pt empty and (64.25,24.00) pt filled. The stale V1 rendition has the opposite membership at both points. The moved anchor is now named: the top S1 anchor (60,25) to (61,25) pt. | Measured on the S1 model. Clearances 0.060383 pt and 0.297725 pt. The adopting host fails with the clause and passes without it. Real reopen is proof owed. |
| 3. Writer ties in two of seven binades | Case 8 adds a bypassed writer tie plate: 14 vertices whose projected coordinates are exact three-decimal ties, one rounding down and one up in every binade on each axis. The exact raw path data is in the row. | Measured against the pinned formatter code at Rust 1.100.0 (below). |
| Product claim | Comparison column now opens with RB77's exact list of uncredited distances and geometries. Evidence column now reads "geometry offset arm at the sampled distances only". Case 7 now reads "Any error at an unscheduled offset or coordinate remains uncredited" and "coordinates beyond these limits". | Text, as RB77 worded it. |
| Reader ties claimed on both axes, tested on x only | Case 8 adds a third runner-authored reader file. Its 14 closed triangles put exact f32 midpoints on both axes, both directions, in every reached binade. The two round-5 files stay. | Measured: every literal parses to the intended f64 and casts to the expected f32. |

### X70 closure by enumeration

**Anchor-step axis (measured).** The enumerated fault family is a cache key, or dirty check, that rounds S1 anchor coordinates to a cell. It has three axis choices (x only, y only, both) and six scopes (all five vertices, or one vertex only). That makes 18 variants. At RB77's 0.25 pt cell every one of them fails the round-6 fixed rows. Each is caught by a deterministic fixed row, so it fails all eight draws. The walk never catches any of them. Over every 0.01 pt walk vector with length in [0.5, 2] pt, at all ten vertex positions (five vertices, unscaled and at 1.10), the key always changes. Under the round-5 schedule 14 of the 18 pass: all six x-only variants and the twelve vertex 1–4 variants except the four that round y.

| Ablation | Variants that pass |
|---|---|
| Round-6 rows as written | 0 of 18 |
| Remove all `dx` rows | 6 (every x-only variant) |
| Remove vertices 1–4 | 12 (every vertex 1–4 variant) |
| Round-5 rows (top anchor, `dy`, three classes) | 14 |

**Cell sweep (measured).** For each of the 18 variants I tried cells from 0.001 to 8 pt at 400 phases each. Every cell above 0.10 pt is caught at every phase. At 0.10 pt one phase of the vertex 0 y-only variant escapes. At 0.08 pt, for example, vertex 0 x-only is caught at 300 of 400 phases. At 0.04 pt and below no phase is caught. The reason is simple. A pair of ±s steps from one position can both cross a cell edge only if the cell is at most 2s. The smallest step is 0.05 pt, so cells above 0.10 pt always keep one of the two steps inside the cell. Dirty checks that skip moves below a threshold t are caught exactly when t > 0.05 pt.

**Why 0.05 pt is the smallest class (measured).** On the 0.25 pt main grid the nine-sample rule admits both bands for every transition at 0.05 pt and above. At 0.03 pt, 32 of 240 bands have no centre. At 0.02 pt, 68 are missing. At 0.01 pt, 218 are missing. At 0.005 pt, all 240 are missing. A finer 0.01 pt witness grid for 0.01 and 0.02 pt steps did not finish within 110 s and was stopped, so I have no result for it. [Exploration transcript](/home/ash/.cache/p10f-1213/probe6/explore-transcript.txt)

**Declared band.** A cache key or dirty check that merges S1 anchor positions within a cell of 0.10 pt or less, or skips moves of 0.05 pt or less, is uncredited. A fault confined to step sizes between the classes is also uncredited. The row states both.

**Hard counterexample: a key rounded to 0.001 pt (measured).** No fixed row catches it, for any of the 18 variants at four phases. Every scheduled step is at least 0.05 pt, so the key always changes. After a 0.0009 pt user move inside one cell, the stale result moves D by at most 0.000900 pt on the main grid within 15 pt of the vertex. No grid point outside the eps band changes membership. So it is indistinguishable from a correct host under this oracle, because the error stays inside eps = 0.001 pt. Between 0.001 and 0.10 pt such a host is genuinely wrong, with errors up to 100 eps, but uncredited.

**Bands at the four non-top tips (measured, declared).** Under the round-5 band rule (feet inside the segment in both states, nine samples flip), 222 of the 480 transitions admit one point as the centre for both bands. All of them are at vertices 1–4: 29, 96, 96 and 1 at vertices 1, 2, 3 and 4. I also tried requiring that each band's segment is the nearest S1 segment for all nine samples. Then 136 transitions at vertices 1 and 4 have no pair, because a step along the horizontal chord leaves that chord's side boundary in place. So the row keeps the round-5 rule. It declares that a refresh fault confined to one incident segment of those vertices is credited only through the walk's per-part admission. The top anchor's centres stay on opposite sides of x=60.

**Classes, signs and anchors not in the anchor class.** Edits of S2–S5 anchors and of handles are not in the walk's anchor class, so the row leaves them uncredited for cache coverage.

### Writer and reader ties (bit-exact)

**Source.** At `98524ed58d7e`, `crates/svg/src/export.rs:105–117` sets the writer transform to a translation by (−x0, −y0) = (64, 64). `crates/svg/src/export/output.rs:406–413` applies it per point and calls `push_num` for x and then for y. `crates/svg/src/lib.rs:681–717` `push_num_scaled` returns false when |frac − 0.5| ≤ x·EPSILON (line 691). `lib.rs:728–744` `push_num` then formats with `{:.*}` (line 735). `rust-toolchain.toml` pins channel 1.100.0. My local `rustc` is also 1.100.0. The probe runs a copy of those two functions (`pin_formatter.rs`, taken from the P10e probe).

**Feasibility (measured, per TA1 and RB74).** Every plate vertex is an odd multiple of 1/16 pt in document points. Adding 64 is exact in f64. Multiplying by 1000 is exact, so the fraction is exactly 0.5 and the scaled path declines. The pinned formatter then rounds to even. All 26 ties gave the expected string. A writer that rounds ties away from zero at 256 units and above passes the four round-5 ties and fails the plate. For each binade on each axis, a writer wrong only there fails the plate in either direction. Removing that binade's down ties lets the away-from-zero writer pass. Removing its up ties lets a toward-zero writer pass.

| Axis | Binades (SVG units) | Ties, down then up |
|---|---|---|
| x | [8,16) … [512,1024) | 12.0625, 12.1875; 24.3125, 24.4375; 48.5625, 48.6875; 96.8125, 96.9375; 192.0625, 192.1875; 384.3125, 384.4375; 600.5625, 600.6875 |
| y | [8,16) … [256,512) | 12.0625, 12.1875; 24.3125, 24.4375; 48.5625, 48.6875; 96.8125, 96.9375; 192.0625, 192.1875; 300.3125, 300.4375 |

The credited geometries project into x from 8.3 to about 620 SVG units and y from 8.3 to about 376. So the plate covers every binade they reach. Below 8 units no credited geometry exists, and the row says writer faults there are uncredited. The plate is a bypassed conversion plate in the sense of X70 rule 3. It is not an offset, so the VC-R1 oracle does not apply to it. RB77 suggested placing ties at the S3 sites. Those sites span only about ±4.8 pt around five points, which reaches four of the seven x binades. That is why I used a whole-artboard plate.

**Reader (measured).** Each literal is the exact decimal of a binary32 midpoint, a + ulp/2. a has an even significand for the down case and an odd one for the up case. Rust's `parse::<f64>` gives the midpoint exactly, and `as f32` (round to nearest, ties to even) gives the expected value in all 26 cases. The svgtypes 0.16.1 parse path is P10e's source reading (`src/number.rs:97–103`). I did not re-read it, because the crate is not in the local registry. A reader that rounds every y tie up fails the new file. The round-5 files hold y = 203, 204 and 205, all exact f32, so they cannot see it.

### X71

**(a) History is an axis.** The pinned host exposes three history operations. `edit.undo` and `edit.redo` are registered at `crates/engine/src/cmd/edit.rs:131–132` (bodies at 826 and 875). The History panel jumps to a row by running `edit.undo` or `edit.redo` n times in one UI action (`crates/ui-egui/src/panels/history.rs:238–249`). After the five kept walk edits the row now runs a history pass, checking the first delivery after each operation:

1. one multi-step Undo of all five edits to the pre-walk row;
2. one multi-step Redo back to the fifth state;
3. five single Undo steps;
4. five single Redo steps.

Then the existing single Undo, third value and return pass follow. Every credited class is therefore undone and redone singly and inside both jumps. Each compared pair is either a kept-edit transition or a nonbaseline state against the pre-walk input. Both are already in the held admission, so the recorded draws stay admitted without change. Each of the 480 fixed anchor steps also issues Undo and Redo with the same two bands. Case 3 keeps its Undo and Redo file checks.

**History model (measured).** I modelled the walk history over the eight recorded walk orders. The classes are 0 offset, 1 fill, 2 anchor, 3 deletion and 4 scale.

| Wrong host | Round-5 walk: draws passed | Round 6 | Without jumps | Without single steps |
|---|---|---|---|---|
| Undo of a deletion is stale | 8 of 8 | 0 | 0 | 8 |
| Undo of a scale is stale | 4 of 8 | 0 | 0 | 4 |
| Redo keeps the Undo state's key (CV25) | 8 of 8 | 0 | 0 | 0 |
| Only a single Redo keeps the key | 8 of 8 | 0 | 0 | 8 |
| A jump recomputes only its first step | 8 of 8 | 0 | 8 | 0 |

Two of these are escapes in round 5 itself. The fixed fork undoes offset, fill and a top-anchor edit, but never a deletion or a scale. The walk's single Undo hits a given non-fill class with probability 1/4 per draw. So a stale Undo confined to deletion or to scale passes eight unconditioned draws with probability 0.75^8 = 0.1001. That is above X70's 0.05. On the recorded seed, no draw ends with a deletion, so the deletion fault passes the recorded run outright. Round 6 catches both in every draw. The model is an abstract state machine. The geometric side is the existing admission, which I did not rerun for the new operations.

**(b) Interacting axes.** These are the pairs and how the row treats each.

| Pair | Treatment |
|---|---|
| Vertex × axis × sign × step class × prestate | Full product: 5 × 2 × 2 × 4 × 6 = 480. The six prestates are the round-5 strength-2 covering array over four binary classes, and three-class faults stay uncredited. |
| History operation × walk class | Full product in every draw (Undo, Redo, both jumps × five classes). |
| Undo and Redo × fixed anchor step | Full product. Multi-step jumps × fixed steps are not run, and the row says jumps run only in the walk. |
| Sink × every case | Full product: each case runs on canvas, native and SVG. |
| Offset plate × coordinate plate | Not enumerated. Coordinate plates run only at d=3.7 pt and offset plates only at F0's S3 site. The row declares other pairs uncredited. |
| x binade × y binade on the tie plates | Not enumerated. The pinned writer formats each coordinate in its own `push_num` call, and the reader casts each one separately. The row lists the 14 pairs used and declares the rest uncredited. |
| Refresh part × step class at vertices 1–4 | Declared uncredited at the fixed steps (shared tip centres, above). The walk covers it for moves of 0.5 pt and more. |

### Held draws: generator and recorded values

The verifier replays from the recorded values, not from the seed. The generator is unchanged since round 2 (P10b). It is given here so a reviewer can regenerate it from the repository alone.

**RNG.** xorshift64 with state seeded to `0x12130b10`. `next`: x ^= x << 13; x ^= x >> 7; x ^= x << 17, all u64, returning x. `int(lo, hi) = lo + next() mod (hi − lo + 1)`. Attempts are numbered from 1. One stream runs across all attempts.

**Units.** Offsets are integers in 0.0001 pt. Coordinates and lengths are in 0.01 pt. Rotation is in 0.1°. Scales are in 0.001.

**Draw order within an attempt:**

1. d: repeat `int(30000,60000)` until k mod 50 ∈ [20,30].
2. d′, d″ and d‴: the same, each also at least 500 from every earlier one.
3. S1 centre (`int(4000,8000)`, `int(4000,8000)`), ρ `int(3000,4000)`, rotation `int(−900,−181)`.
4. P0 (`int(11000,13000)`, `int(3000,4500)`), P1−P0 (`int(5000,6500)`, `int(5500,7000)`), P2−P0 (`int(−500,500)`, `int(5200,6400)`), z (`int(3000,5000)`, `int(14000,16000)`), S4 centre (`int(14000,16000)`, `int(14000,16000)`), r4 `int(1500,2500)`, counter-clockwise when `int(0,1)=1`, and r5 `int(⌈100·(max d/10000+2)⌉, r4−200)`.
5. Start anchors: S1 `int(0,4)`, S4 `int(0,3)`, S5 `int(0,3)`.
6. Subpath order: Fisher–Yates on [0..4], for i = 4 down to 1, swapping i with `int(0,i)`.
7. Vertex k `int(0,4)`. v: repeat (`int(−200,200)`, `int(−200,200)`) until its length is in [0.5,2] pt. v′: the same until |v′−v| ≥ 0.5 pt.
8. Deleted subpath `int(0,3)` (S2 to S5). Second deleted subpath: repeat until different.
9. s: repeat `int(850,1150)` until outside [951,1049]. s′: the same until |s′−s| ≥ 20.
10. Scale origin: `int(⌈100·lo.x⌉, ⌊100·hi.x⌋)`, then the same for y, over the bounds of the input flattened at 0.001 pt.
11. Walk order: Fisher–Yates as in step 6, repeated until the last element is not 1 (the fill rule).

**Then, in order:** the held clause's discard conditions at all four offsets, then its per-transition admission. A failure at either step moves to the next attempt. Attempts 2–9 were admitted. Attempt 1 was not; its reason is in the round-2 search log, and I did not recheck it.

**Two differences from the row text (pre-existing, measured harmless here).** The generator does not test "inexact in binary16". It draws the scale origin inside the flattened-path bounds, not the anchor bounds. I checked all eight recorded draws. None of the 32 offsets is a multiple of 0.0625 pt (the only binary16-exact values the d grid allows), and every recorded origin lies inside its draw's anchor bounds. Because replay uses recorded values, neither difference changes the run. A runner that regenerates from the seed must use step 10 as written here.

**Recorded values.** These are the eight lines of `recorded-values.tsv`, SHA-256 `6d8d20f4a1be53a7…`. The columns are: attempt, d, d′, d″, d‴, ρ, rotation, r4, r5, ccw4, s, s′, S1 start, S4 start, S5 start, k, first deletion, second deletion, subpath order (5), walk order (5), then x,y pairs for the S1 centre, P0, P1−P0, P2−P0, z, S4 centre, v, v′, the scale origin and the S2 witness.

```text
2 48177 38722 37679 53578 3061 -827 1964 1054 1 1113 858 0 0 3 4 2 3 2 4 3 1 0 1 0 3 4 2 6647 5936 12512 4143 5534 6300 232 6334 3603 14575 14621 14027 157 109 -82 -13 5137 13911 15222 5029
3 40471 41129 59224 49775 3488 -601 2361 1674 1 1096 929 3 0 0 3 0 3 2 4 0 3 1 1 0 3 2 4 7589 7465 12014 3131 5179 6869 -199 6242 3143 15652 14613 15741 -157 55 -76 -117 4565 1902 14747 4391
4 35571 59875 58420 45777 3419 -206 1672 1147 1 898 1131 3 0 2 1 2 0 2 1 3 0 4 0 3 1 4 2 7202 7190 11337 3591 5066 5699 -100 6312 4437 15926 14000 14345 -189 22 2 -119 6389 11697 13790 4122
5 54272 45173 51021 36170 3446 -590 1674 1104 0 1117 897 4 3 3 1 1 2 0 4 1 3 2 0 3 4 1 2 6946 6877 12642 3203 6082 5876 -132 5904 3227 14648 14516 14307 140 10 -9 79 17518 3802 15700 4123
6 33572 38279 57528 44673 3252 -475 2083 1811 1 1150 1083 4 3 0 1 3 2 4 3 0 2 1 0 3 4 1 2 4335 5756 11178 4141 5628 6133 -165 6146 3049 14086 14383 14061 129 -85 -6 -125 13784 5573 14022 5055
7 57480 40824 36471 45370 3763 -453 2039 1360 1 1103 927 0 0 2 3 1 2 4 2 0 3 1 0 3 2 1 4 6968 4333 11394 3325 6156 6312 21 5655 3103 14621 15453 14717 61 128 -88 81 13110 12130 14574 4613
8 55928 43270 32978 57073 3836 -430 2339 1465 1 1101 911 3 0 2 0 0 1 1 0 4 2 3 3 1 0 2 4 4619 4743 12192 4009 5960 6677 -266 5343 4960 15541 15013 14315 -5 76 -120 -117 11524 15064 15416 5656
9 47030 53573 32973 46223 3919 -621 2242 891 0 899 1054 2 3 3 1 1 2 2 1 3 4 0 1 2 3 0 4 7747 6357 11660 3982 5364 5627 -223 5718 3621 14473 14413 15725 -147 -27 -118 89 9625 8877 14369 4777
```

The human-readable form of the same eight draws is in the Round 2 section below ("Witness: every drawn value of the eight admitted draws"). The replay trace (`replay-trace.tsv`, 1,328 lines, SHA-256 `8f94ca1df29d2589…`) stays under the cache and is not reproduced here.

### Capability trace

A user applies a live offset, nudges an S1 anchor by 0.05 to 0.35 pt on either axis, uses Undo, Redo or a History jump, saves, reopens with the plug-in installed, and exports SVG. That uses `vector.effect@1` with permission none. The app seams at `plugins-vectorcraft@98524ed58d7e` are:

- `crates/engine/src/cmd/addons/pathtools.rs:558–586`: setAnchor;
- `crates/plugins/src/effect.rs:126–163`: the current cache key;
- `crates/engine/src/cmd/edit.rs:826,875` and `crates/ui-egui/src/panels/history.rs:238–249`: history;
- `crates/svg/src/export/output.rs:406–445` and `crates/svg/src/lib.rs:681–744`: the writer.

The saved-rendition path is the proposed V15 (`apps/vectorcraft.md:347–350`), which does not exist at the pin. The falsifiable test is the new fixed rows, the V6 reopen and the tie plates. The null is a do-nothing guest. It leaves the input outline, so no band flips, and on V6 both (56.50,24.00) pt and (64.25,24.00) pt are empty.

### Reproduction and limits

**Probe (measured, 20:35 UTC).** The probe lives in `~/.cache/p10f-1213/probe6`. It has no Cargo dependencies. Build and run it with `TMPDIR=~/.cache/p10f-1213/tmp CARGO_TARGET_DIR=~/.cache/p10f-1213/target cargo build -j 3 --offline`, then `../target/debug/p10f-probe` from `probe6`. It exited 0. All ten checks were true: calibration, admission, enumeration, sweep, thresholds, tolerance key, case 4, writer, reader and history. It writes `schedule.tsv`, the 480 transitions with both centres and clearances. [Output](/home/ash/.cache/p10f-1213/probe6/probe.log) · [Schedule](/home/ash/.cache/p10f-1213/probe6/schedule.tsv)

SHA-256 of the probe files:

| File | SHA-256 |
|---|---|
| `src/main.rs` | `9a7652b78d97272c4d6f04cec4a02c72f2d01f1ce8a64a82c06d51af5d990aa1` |
| `src/admit.rs` | `d23307e4a1c153912884c2ae9dd48efcd110932c813ef3f1ffd592ba8bbfba29` |
| `src/geom.rs` | `1a98391b091eb6d851206bf16830ff8a368f22baae40b0cd8a176217ef65072b` |
| `src/keys.rs` | `12b2398a1fc7008de9454e31753702fa5fec2c1c2ea96b40b2494c224489cdde` |
| `src/history.rs` | `df6addce22f0856fdb3d3d370ec26765a858c07765e29d6bc194c18314bdd3bb` |
| `src/ties.rs` | `63c5d05f5c3134bf49cb11dfe254569e163212b6c3113eca0f2a0c0edf88a8aa` |
| `src/pin_formatter.rs` | `36a7a52efe7123d20ef9a334a9e99e9ae13a3e5fe0d7183693b740c1a07e97c2` |
| `Cargo.toml` | `ac09b0647019befd6de29830fbb154ce244d6f1edbbc6573c65eb53bc7621875` |
| `probe.log` | `3ced1bb12ae3d45149453367eab86265fd8e69a5b968281a733db381d47d9bbe` |

**Earlier faults (measured, rerun).** I copied the round-5 probe to `~/.cache/p10f-1213/p10e-copy` and ran its `run-probe.py` with the prebuilt binary (SHA-256 `728198d03f71bf4d…`). The reference passed. All mutant controls failed as expected, and the replay ended `FINAL 8 admitted`. In total, 61 of 61 jobs gave the expected exit code. The new clauses only add checks, so none of those faults can pass now. [Rerun exit codes](/home/ash/.cache/p10f-1213/rerun/run-probe.out)

**Structural (measured).** I ran this on a scratch copy of `joins` and `gates` with the row and manifest installed. `xtask joins docs` gave the same 787 report lines as the installed copy, with 0 changed. `xtask seams <copy>/joins ..` reported 780 verified. `--gates vectorcraft` exited 1 with no reviews and with each stand-in alone. It exited 0 with two stand-ins whose only verdict line was `Verdict VC010: accept 9ccf3f3ff1240cc2`. I then deleted the stand-ins. From plugins-home, `tools/xtask/target/debug/xtask joins docs --hash vectorcraft VC010 docs/system/plan/work/P10-vectorcraft-gates` prints `9ccf3f3ff1240cc2`. [Validation script](/home/ash/.cache/p10f-1213/build/validate.py)

**Not verified.**

- My geometry model covers S1 only. Every admission window stays at least 11.7 pt from S2–S5 in every prestate, more than twice the largest fixed offset of 4.8177 pt, so the other subpaths cannot change membership near D=d there.
- No VectorCraft build, guest dispatch, real cache, History panel, native or SVG file, or importer ran.
- The reopen, history and receipt claims need the frozen observers (`obs.first_delivery@1`, `obs.handoff@1`, `obs.native_state@1`, `obs.file_fields@1`). They stay proof owed, as in round 5.
- The svgtypes parse path is inherited from P10e, not re-read.
- The history model is abstract.
- X71 is proposed, not adopted. X67(11), counting a stated sample set as the credited range, is still the lead's call, as RB77 noted.

## Round 5 · P10e, 13 December 2026 UTC

The proposed [VC010 row](vectorcraft.tsv#L11) hashes to `acba408cb638692a`. The [VG3/VC-R1 manifest](gates-vectorcraft.tsv#L2) names `RB77-vc-review.md` and `RB78-vc-review.md`. Case 7 catches RB56's interpolation and two corresponding faults in the other gaps. It credits fixed and realized samples. A fault on an unsampled offset or coordinate remains outside the proof. The pinned route is executable in the reference model. Live credit still requires the adapter and independently reviewed recorder. [RB56](../RB56-vc-review.md) · [Runner obligations](../RN1-runner-observables.md#L106) · [Recorder review](../RN1r-review.md#L112)

RB57 accepted the round-4 paper specification and independently recomputed all 36 signed controls and seven old plates, plus two draws. It found one stale paragraph about the round-4 hash. The paragraph is corrected below. The new round uses a separate hash. Both x plates retain their exact source coordinates and their excursion tests. [RB57](../RB57-vc-review.md)

### Findings and deciding clauses

| Finding | Deciding clause or observable |
|---|---|
| RB56 interpolation in (8,9) pt | Case 7 sets d=8.5 pt. The reference east boundary at x=48.50 pt fills (48.40,150) pt. RB56's radius of 8.25 pt ends at x=48.25 pt and leaves it empty. The other signs and the two axial intervals also disagree. The 0.25 pt boundary error exceeds the 0.001 pt canvas/native tolerance and the 0.001751 pt SVG tolerance. |
| Other gaps in the old [3,9] pt claim | Case 7 fixes d=3.25 and 7 pt, with radius-3.20 and radius-6.90 pt witnesses. The same half-distance subtraction inside (3,3.5) and (6,8) pt yields radii of 3.125 and 6.50 pt. The nearest unsampled sub-interval can still hide a different fault. Case 7 limits credit to the tested offsets and coordinates in the tested fixtures. |
| RB56 transformed group geometry and root alignment | Case 8 checks absolute raw coordinates after the pinned writer projection, excludes art transforms, and requires the default `xMidYMid meet` whether it is implicit or explicit. `obs.file_fields@1` reads the actual XML. Visual equivalence cannot satisfy the raw coordinate and alignment checks. |
| RB56 stroke defaults, `xml:space` and retained SVG extras | Case 8 requires resolved no-stroke, the fixture title and empty retained SVG extras. Inert attributes can leave this fixture unchanged. Changed inherited paint, a retained class or data, event or foreign attribute, or page metadata that changes artboards fails the closed-file or reimport comparison. `obs.file_fields@1` and `obs.native_state@1` are required together for reimport. |
| RB56 stale first result under scaling | The 1.10× fixed warm prestates `1111`, `0011` and `0101` preserve d with Scale Strokes & Effects off. The first delivery must pass both incident bands and the full current-input and immutable-return checks. `obs.first_delivery@1` and `obs.handoff@1` must capture actual operands even if the receipt is rewritten. |
| RB56 native date, title and view state | Case 3 binds explicit created and modified dates to 1800000000 Unix seconds. The fixture and save-as destinations use the stem VC010. The view, open layer rows and transparency grid stay fixed. The native encoder and both equal-byte groups remain explicit. Live byte equality and reopened state require `obs.file_fields@1` and `obs.native_state@1`. |
| RB19 compound union and missing rings | Cases 1–2 and the current held S4 witness require the hole through S4 and S5. The independently defined F∪G oracle remains. After S5 deletion S4's centre fills. In draw 1 the margin for union is min(10.5400−4.8177, 4.8177) = 4.817700 pt. |
| RB19 needle cubic, miter joins, open-fill and cusp | Held oracle (1) subdivides contiguous control polygons and checks all explicit and implied edges. F0's open-fill point, cusp point, zero-length S3 and the two fill rules separate those wrong algorithms and the native Offset Path semantics. |
| RB19 settings-only key, mutable copy and stale saved rendition | The five kept classes and first changed deliveries verify complete current input and return. Both placements must pass after every walk step. Case 4 tests provider-absent reopen and the incompatible edit. Identical immutable return sharing is allowed subject to truthful per-object receipt envelopes. Live decisions need `obs.handoff@1`, `obs.first_delivery@1`, `obs.native_state@1` and `obs.file_fields@1`. |
| RB19 alternate offsets and scaling policy | Initial held admission still includes all four distances. The credited scale walk has Scale Strokes & Effects off. Case 6 remains uncredited pending the owner decision. |
| RB20 exact replay, origin, fill and reported margin | Held records exact values and hashes, fixes the (0,0) grid and 0.25 pt spacing, and specifies 1e−6 pt input flattening. The geometric F∪G definition explicitly gives S3 its point. The earlier S4 margin correction remains in the report. |
| RB21–RB22 | SoundCraft reviews. No VC010 findings. |
| RB23 short moves, split refresh and implied closure | The same six signed moves remain on every warm prestate and sink, with both dense rows on the first delivery. Oracle (1) checks the implied closing line, so the slit fails on its 3.62 pt residual. Reporting a later valid delivery cannot satisfy the first request. |
| RB23 fill shortcut after Undo and current-state witnesses | The equal-depth fork at d=4.8177 and 4.0471 pt still distinguishes a shared stale even-odd result, now with the four radius-4.50 pt witnesses. The held oracle derives witnesses from the current state through reflection, scale and deletion. |
| RB24 fixed precision, third value and fresh reverse return | Case 8 keeps the 4.8177 pt binary16 discriminator and adds a midpoint at 4.818359375 pt. Held keeps both signed short bands, the original and third values around Undo, then the fresh return pass and its per-part admission. |
| RB35 warm even-odd skip and missing bands | State `1000` and the five other prestates each require both incident dense rows for all six moves, at the first warm edited delivery. |
| RB35 narrow and broad clamps, coordinate clamps and two-decimal writer | Case 7 preserves d=3 and 6 pt with the 0.002 pt boundary error for the narrow clamp. The 9 pt plate preserves the radius-8.50 pt witness for the hard clamp. Both signs of x and y retain the outward coordinate excursions. Case 8 still expects 108.818 SVG units for the 4.8177 pt disk. |
| RB36 pairwise prestates and storage mapping | The six four-bit rows still cover the four fixed dependencies of the varied anchor edge. Case 7 preserves signed endpoint plates. Case 8 binds affine placement, decimal formatting, the reader's f32 conversion and closed-file fields. |

### Sample and conversion boundaries

**Paper.** The new fixed offset witnesses run on both signs of both axes at every credited plate width. The same applies to the coordinate plates and fixed precision controls. The smallest new reference clearance is 0.05 pt at d=3.25 pt. At d=3.25, 7 and 8.5 pt the mutant's inner witness clearances are 0.075, 0.40 and 0.15 pt on the empty side. A support interval identifies where a draw may come from. The eight admitted draws prove observations at their recorded values. They give no uniform lower bound on the chance of hitting an arbitrarily narrow fault. The exact historical witness at (48.40,150) pt remains in the hashed row.

**Source.** VectorCraft `98524ed58d7e:crates/svg/src/export.rs:105–117` supplies the artboard transform. `crates/svg/src/export/output.rs:406–445` passes transformed points to `push_num`. `crates/svg/src/lib.rs:681–744` dispatches exact half ties to Rust's decimal formatter. The four transformed cardinal vertices for d=4.8125 pt force decimal ties in both axes, 99.1875→99.188, 108.8125→108.812, 209.1875→209.188 and 218.8125→218.812 SVG units. The row checks the full serialized paths and both sets of storage paths.

**Source.** The pinned `svgtypes` 0.16.1 `src/number.rs:97–103` parses absolute path operands as f64. The pinned `usvg` 0.48.1 `src/parser/shapes.rs:26–66` casts them to f32 before app widening in `98524ed58d7e:crates/svg/src/import/convert.rs:130–143`. A three-decimal coordinate at this magnitude cannot land on a binary32 midpoint. If it is dyadic it is a multiple of 1/8 and exactly representable. The two separate importer controls therefore send exact midpoint literals through the frozen identity viewport. Each midpoint is tested in both axes. The first tie rounds down to the even operand and the second rounds up. The ties complement the real writer-profile checks, which retain the exact three-decimal limits.

**Source.** Native comparison uses `98524ed58d7e:crates/format/src/lib.rs:397–451` `save_to`, version 5, uncompressed and precision unset. Closed native bytes and reopened consumed fields remain distinct observations. SVG import uses `crates/svg/src/import.rs:183–190,246–255` with default options. `crates/svg/src/import/importer.rs:72–117,698–766` covers retained attributes and effective paint. `crates/engine/src/cmd/fileio/save.rs:124–133,929–968` covers saved dates and stems. The geometry-to-SVG conversion stays within the inherited additional 0.000751 pt allowance.

**Capability trace.** Applying a live offset, editing its source and checking canvas, native and SVG uses `vector.effect@1` with permission none. At `plugins-vectorcraft@98524ed58d7e:crates/effects/src/geometry.rs:543–576` the effect gets the source path and the current failure route returns that path. `crates/plugins/src/effect.rs:126–163` implements the existing key, `crates/engine/src/cmd/addons/pathtools.rs:558–586` sets the anchor and `crates/svg/src/export.rs:42–46` bakes the SVG geometry. The native materialized rendition is the proposed V15 path. Doing nothing leaves the source outline and no filled S3 inner witness. [SDK](../../kinds.md#L517) · [VectorCraft plan](../../apps/vectorcraft.md#L343)

### X67 and MX1

X67(1)–(8) remain in held admission, sink restores, five input classes, exact recorded replay, crossed bands, first deliveries, the distinct third value and eight draws. X67(9)–(12) are the fixed controls and precision samples, covering prestates, fixed sample limits and legal Undo/return order. X67(13)–(14) are post-storage excursions, fixed endpoints and the near-band witness at radius 4.8168 pt. X67(15) has no pixel padding, tile or device branch on this path. X67(16) names every consumed file field in cases 3 and 8. X67(17)–(18) compare the verified canvas or baked path, the converted native or SVG artifact and actual reopen. Named conversion settings and both signs on each tested width are part of the row. The writer decimal and reader binary ties have fixed inputs. [X67 amendments](../README.md#L65) · [MX1](../MX1-finding-classes.md#findings-by-class)

| MX1 class | Deciding check or limit |
|---|---|
| Fixture lookup or painted dots | Eight post-freeze walks, geometric boundary and grid checks. A finite prescribed family can be recognized. |
| Omitted dependency or weak identity | Closed five-class walk, full input digest, A2 and provider-absent save. `obs.handoff@1` supplies the actual operands. |
| Partial refresh or skipped direction | Both incident bands at each signed fixed move and every crossed part in the admitted walks. `obs.first_delivery@1` checks the first. |
| Undo counter collision or missing alternate | Undo, both edges to the third value, and the equal-depth fill fork. |
| Collapsed history or poisoned draft | Case 3 and the held Undo/fork/return transitions through `obs.native_state@1`. VC-R1 exercises no draft route. |
| Hidden damaged cache hit | Full return captured at the consumer before clipping and occlusion through `obs.handoff@1`. Each sink carries its own delivery. |
| Invisible edit or clock | Per-transition and per-part admission forces geometry changes. Case 3 freezes dates and view state. |
| Quantizer-grid coincidence | Off-grid distances, exact decimal and f32 ties, binary16 fixed values and the near-band calibration. |
| Within-tolerance error or sign of zero | Fixed calibrated witness, explicit numeric tolerances and exact file fields. Geometry within the comparator and signed-zero distinctions carry no additional credit. |
| Missing side, seam or endpoint | Both signs on both axes at each case 7 plate, explicit and inferred closures, and case 5 invalid return limits. Arbitrary unsampled sub-intervals have no claim. |
| Logging substitutes for actual use | `obs.handoff@1` and `obs.route_trace@1` at frozen operand seams. A guest echo only cross-checks the test guest. |
| Missing identity or stage | Receipt binds package, entry, occurrence, object, sink, attempt, full current input and whole return. Observation requires the frozen custody seams. |
| Wrong sink, route or reopen source | `obs.first_delivery@1`, `obs.route_trace@1`, `obs.file_fields@1` and `obs.native_state@1` tie each first delivery to the actual route and artifact from a fresh session. |
| Unchecked file fields | Native envelope and decoded document in case 3. XML, effective appearance and retained import fields in case 8. |
| Route outside the surface | `vector.effect@1`, permission none. Native anchor edits act on the source. UI interaction, Bake and PDF remain uncredited. |
| Normative condition outside the row | The hash binds sample sets, tie values, conversions, admission, the oracle and receipts. Executing the row requires the reviewed recorder. |
| Missing replayable witness | Recorded integer ticks, exact replay and independently recorded runtime hashes when the recorder exists. |
| Ambiguous domain, expected result or units | The row distinguishes document points, SVG user units, exact converted coordinates and the sampled support. |
| Observations cannot separate algorithms | Fixed witnesses reject the named interpolation, clamps, wrong fill, quantizers and slit. A piecewise error confined to unsampled inputs remains uncredited. |

### Reproduction and limits

**Measured reference.** The dependency-free reference exited 0 across ten plates, 36 signed transitions with 72 dense rows, and the fixed precision and history controls. The minimum nine-sample clearance in the fixed prestates is 0.002669253 pt. Both two-axis reader ties passed their separate positive control. The held replay exited 0, admitted attempts 2–9 of seed `0x12130b10`, and reproduced 1,296 comparison records byte for byte. Its weakest strongest grid flip is 0.040309 pt and its weakest dense-centre clearance is 0.022792 pt. [Reference output](/home/ash/.cache/p10e-1213/final-reference.log) · [Reader tie output](/home/ash/.cache/p10e-1213/checks/reader-tie-reference.log) · [Exact input records](/home/ash/.cache/p10e-1213/recorded-values.tsv) · [Replay trace](/home/ash/.cache/p10e-1213/replay-trace.tsv)

**Measured negatives.** All 54 wrong cases exited 1. The three interpolation mutations moved the east boundary to 43.125, 46.50 and 48.25 pt, respectively, and failed on the modeled canvas, native read-back and SVG. The separate faults cover the inherited settings, stale results and history mutations, signed and scaled short moves, shifted coordinate plates, rule and shape alternatives, closure, range and precision clamps, SVG field and rounding changes, and invalid return samples. [Exit codes](/home/ash/.cache/p10e-1213/verified-exits.tsv) · [RB56 mutant output](/home/ash/.cache/p10e-1213/checks/control-upper-gap.log)

**Measured structural checks.** Only line 11 differs in the 101-line copy of the installed VectorCraft table. Baseline and candidate `xtask joins docs <copy>` both exited 0 and produced the same 787 report lines. `--gates vectorcraft` exited 1 with neither review and with either individual stand-in. It exited 0 with both scratch stand-ins, which were removed. `xtask seams <copy> ..` reported 780 verified. [Validation](/home/ash/.cache/p10e-1213/validation.log) · [Gate refusal](/home/ash/.cache/p10e-1213/validation/candidate/gates-absent.log) · [Seams](/home/ash/.cache/p10e-1213/validation/candidate/seams.log)

From `~/.cache/p10e-1213`, build with `TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo build --release --offline -j 3`. Run `target/release/vc010-round5 reference`. Replay with `target/release/vc010-round5 replay replay-trace.tsv recorded-values.tsv`, or run `target/release/vc010-round5 control upper-gap` to reproduce RB56. The exit-code table gives the other arguments.

The probe uses no Cargo dependencies. The [copied round-4 probe](/home/ash/.cache/p10e-1213/inherited) remains intact. The round-5 copy uses a scratch f64 text/bit round trip for the native numeric control and runs the pinned SVG formatter with a modeled subset decoder. Probe receipts hash modeled input bytes using the local `sha256sum` command. The runner still owes actual app dispatch, warm cache-hit lineage, native bytes and fresh reopens, SVG bytes and actual importer state, real refusal and live custody. Host labels alone grant no credit. The gate requires independently reviewed and frozen seam operands, a verified recorder digest and build bytes, and test code without a recorder dependency. Until those hooks exist, the associated live claims are uncredited.

## Round 4 · P10d, 13 December 2026 UTC

The round-4 row hash was `ed1acafae080f10d`. Its manifest named `RB56-vc-review.md` and `RB57-vc-review.md`. RB56 rejected that row and RB57 accepted its paper proof. The row keeps the round-3 seams, held generator, Undo fork and fresh return walk.

### Review findings and deciding clauses

| Finding | Deciding clause |
|---|---|
| RB35 warm even-odd cache keeps the old result after a short anchor edit | Held fixed controls state `1000`. The nonzero F0 controls and the warm even-odd controls run all six signed moves. At −0.10 pt both dense rows change from empty to filled. The two full rows, whole geometry and recomputed current-input hash are checked on the first edited delivery on each sink. |
| RB35 small moves need both crossed bands in all covering states | Held fixed controls. Six separate moves from each of six restored and warm prestates. The row gives the fixed baseline centres and a deterministic search for the remaining centres. It requires an interior foot in both states and admits every point of each dense row. |
| RB35 offset clamp to [3.002,5.998] pt | Case 7 tests d=3 and 6 pt. The S3 radius misses by 0.002 pt at each end, which exceeds 0.001 pt before storage and 0.001751 pt after SVG projection. |
| RB35 offset clamp at 8 pt | Case 7 tests d=9 pt. At (48.50,150.00) pt, D is 8.50 pt. The radius-8 disk leaves this point empty. The margin is 0.50 pt for both disks before storage. |
| RB35 x clamp to [−40,540] pt | Case 7 tests S3 at x=−52 and 552 pt, with outward filled witnesses at x=−54 and 554 pt. The clamped centre moves by 12 pt on each plate. The outward witness is 14 pt from the clamped centre and 2 pt from the correct centre. |
| RB35 writer precision and transform | Case 8 binds the baked writer input and freezes artboard 0, the translation, three decimals and the reader transform. The fixed precision disk has writer-space east x=108.818. A two-decimal writer emits 108.82 and fails the decoded projection. |
| RB35 closed-return positive and slit negative | Held oracle (1) still checks implicit and explicit closures. An explicit straight closure and the same inferred closing line have the same fill and the same boundary check. The slit guest's chord misses d by 3.620000 pt at its midpoint in F0. |
| RB36 five cache classes paired with six-bit rows | Held fixed controls set the four bits in rule, offset, deletion, scale order. The anchor is the edge being tested. All four value pairs occur in each of the six column pairs of `0000, 1000, 1111, 0011, 0101, 0110`. The probe rejects the old six-bit rows. |
| RB36 missing finite coordinate endpoint and excursion | Case 7 fixes both x and both y endpoints within the artboard, with a 2 pt outward filled point and a 4.25 pt outward empty point at every coordinate plate. Each witness survives native reopen and SVG reimport. |
| RB36 writer's coordinate transform is outside the oracle | Case 8 projects the independently verified writer input into SVG user units before rounding. Compare the XML numbers to this projection and the imported numbers to its f32 projection, both with the effective rule and closure. Map back into document points to apply R and the witness checks. |
| X67(14) file fields used on reimport | Case 3 binds the native v5 envelope and every decoded fixture field. Case 8 binds the XML profile and the fields VectorCraft's importer derives from it. Cases 7–8 require the checks on fresh artifacts and their actual reopen or reimport. |

### File readers and the tested ranges

The ordinary held offsets are drawn in [3,6] pt. The credited positive interval is [3,9] pt. Case 7 checks both endpoints and 6 pt. The credited source positions are x in [−52,552] pt and y in [−52,308] pt. The four endpoint plates keep the visible S3 excursion inside the artboard. The y=−52 and 308 pt plates each give filled and empty outward samples. These dimensions are within the native document limit of 4,000,000 pt in absolute value at the pin (`crates/doc/src/limits.rs:3–4`). The offset range excludes signed insets.

**SVG source.** At `plugins-vectorcraft@98524ed58d7e`, `crates/svg/src/export.rs:105–117,199–224` selects the artboard, translates by the negative artboard origin and writes root dimensions and viewBox. The simple filled path uses the effective rule through `crates/svg/src/export/nodes.rs:200–249,972–988` and `crates/svg/src/export/paint.rs:373–381`. The baked fill receives its path rule in `crates/effects/src/bake.rs:992–999,1029–1035`. The coordinate formatter rounds after applying the affine and preserves the path commands and closing flag in `crates/svg/src/export/output.rs:406–445` and `crates/svg/src/lib.rs:681–745`.

The root's bare width and height make the importer use 72 DPI, pixel units and 1 pt per root user unit. The root viewBox and viewport are both 628 × 384 user units, making the viewBox transform identity. `crates/svg/src/import/layers.rs:78–151` reads the dimensions, units and viewBox. `crates/svg/src/import.rs:170–199,246–251` applies the resulting unit scale and tree transforms. `crates/svg/src/import/convert.rs:130–143` widens f32 path components and applies that transform. `crates/svg/src/import/importer.rs:698–705,743–766` reads the fill and fill rule, then builds a normal or compound path. The profile leaves native edit data, style overrides and resource lookups absent. The file's root title, actual layer and object fields and effective fill are part of the field comparison. `crates/engine/src/cmd/fileio/load.rs:749–794` routes SVG opening to this importer when the file has no variable data.

Each coordinate moves by at most 0.0005 pt in decimal rounding plus 0.000030518 pt in importing to f32 below 1,024 SVG units. The Euclidean bound is 0.000751 pt and applies along a line or Bezier piece by convexity. The first oracle uses one subdivision of corresponding segments for the observed SVG and validated writer input, including inferred closing lines, so both compare the same parameters. R supplies the independent shape expectation. The validated writer input supplies the particular anchors and controls for the writer reference, so the exact projection works for both cubic and polyline returns. Exact comparison with the independently projected numbers binds storage precision. The geometry check still covers R, the named and dense samples, and each closure. At d=4.8177 pt the precision probes sit 0.0011 pt either side of the boundary. The known disk survives three-decimal storage at both points. A second known return moves only S3's radius to 4.8168 pt with the input still 4.8177 pt. Its raw east vertex lies within the 0.001 pt tolerance by 0.0001 pt, and its three-decimal east coordinate is 108.817. Rounding that radius to 4.815 pt exceeds the raw tolerance and loses the inner point. Binary16 moves its raw radius to 4.81640625 pt and loses the inner point. Rounding d to 0.005 pt gives 4.8200 pt and fills the outer point.

**Native source.** `plugins-vectorcraft@98524ed58d7e:crates/engine/src/cmd/fileio/native.rs:160–176,234–237` sets the native options and leaves indentation to the encoder. `crates/engine/src/cmd/fileio/save.rs:124–133,929–964` stamps dates and can title a previously unnamed file from its stem. The gate fixes both dates and uses the same stem in separate directories so repeated bytes have a stable file profile. `crates/format/src/lib.rs:177–217,282–302,397–442,572–618` writes precision=None, decodes JSON document and envelope fields and checks envelope version and data. The pin uses serde_json 1.0.157 with float_roundtrip (`Cargo.lock:7292–7295`, `Cargo.toml:113`). The native field probe also uses that version and feature. The format number 5 and the envelope fields are defined at `craft-libs@6eb5aad6c738:crates/vectorcraft-format/src/lib.rs:51–73` and `crates/vectorcraft-format/src/stream.rs:40–63`. `crates/engine/src/cmd/fileio/load.rs:234–240` uses load_file. The proposed adapter's materialised result binds the exact current input and return in the file. Delivery attempt evidence stays in the receipt log.

### X67 and the 19 MX1 finding classes

The held clauses cover X67(1) through (8) with admission, independent restored sinks, five closed classes, recorded input replay, observed bands, first deliveries, a distinct third value after Undo and eight draws. The fixed signed moves, precision control and return pass carry (9). The four-bit covering controls carry (10), the input domains and plates carry (11), and the valid last-class order and reverse skips carry (12). Stored endpoint excursions and projection carry (13). The field profile, boundary-adjacent precision witness, tolerance scope and named fill rules carry (14).

| MX1 class | Clause or limit |
|---|---|
| Known fixture lookup or painted dots | Post-freeze held draws, whole-grid and boundary checks. Coverage stays within the declared input family. |
| Key omits a dependency or weakens identity | Held five-class edit walk, pairwise prestate controls, full current-input and return receipts, and case 4's saved-content invalidation. |
| Partial region refresh or skipped direction | Held signed small moves from all six prestates, both incident dense rows, every crossed part of the held geometric edits and the first delivery. |
| Undo counter collision or missing alternate | Held Undo and distinct third value, both comparison edges, and the equal-depth fill-toggle fork. |
| History collapses or a failed draft poisons the next action | Case 3 Undo, Redo and reopen, plus held Undo, alternate and return. The gate covers no proposal or draft approval. |
| Damaged hit hidden by the final mix | Held complete result capture before crop and verified result digest. Writer projection is derived from that checked result. |
| Invisible legal edit or clock change | Held admission requires a visible flip at every reachable transition and every required band. Time is outside this static fixture. |
| Input lands on a quantizer grid | Held d ticks exclude 0.005 and 0.01 blind spots. Case 8 provides the binary16 and two-decimal SVG discriminators. |
| Arithmetic wrong within tolerance or loses the sign of zero | Held signed residual and endpoint bounds, case 8 boundary-adjacent witnesses and exact profile, and exact f64 native input fields. Internal errors that preserve all observations are uncredited. |
| Missing side, seam, endpoint, block or limit | Cases 5 and 7 test invalid output limits and finite endpoints. Held oracle (1) checks both explicit and inferred boundaries. |
| Logger or declaration substitutes for use | Held priming readback hashes the guest's computation buffer. Cases 3 and 8 read actual files and check what is reopened. |
| Guard ignores one identity, stage or displayed value | Held envelope binds package, entry, occurrence, object, sink and attempt. It verifies current input and full return even when geometry appears right. |
| Wrong sink, route, reopen source or absent positive | Held first delivery per sink and cases 3–4, 7–8. The saved result comes from the file before regeneration. The SVG goes to both the independent decoder and VectorCraft's SVG importer. |
| Payload matches with an unchecked header or canonical field | Case 3 checks the native envelope and document fields. Case 8 checks SVG root, viewport, units, transform, path precision, rule and fixture reimport fields. |
| Operation or route outside the surface | Cases 1–2 use vector.effect with no permission. The held anchor edits are native host edits. Existing uncredited seams remain listed. |
| Unbound normative oracle or receipt | Cases 3, 7–8 and the held clause carry the full conditions on the hashed row. This report records evidence. |
| No replayable feasible input or rounded evidence | Held recorded-value replay and the fixed jointly admitted bands. The full integer tick records and transition trace are linked below. |
| Ambiguous expected behavior, domain or units | Held F∪G oracle, stated output tolerance, case 7 document-point domains, and case 8 user-space and app reimport conversions. |
| Samples cannot separate two algorithms | Cases 1–2 separate fill rules, S4/S5 union and cusp paths. Held closures expose the slit, and cases 7–8 distinguish clamps and quantizers after storage. |

### Probe results

**Measured.** The offline Rust reference exited 0. All 36 signed transitions admitted two dense rows and passed on the three modeled sinks (108 edited deliveries). The smallest clearance across the 648 sample positions was 0.002669253 pt. All seven range plates passed. The first scratch contour extraction at d=9 pt missed one oracle grid point. The final extraction uses a 0.125 pt lattice aligned with the 0.25 pt oracle grid at that endpoint, with the same oracle and tolerances. The reference exits 0 on the fixed precision disk and the existing closure and history controls. [Reference run](/home/ash/.cache/p10d-1213/reference-final.log) · [Control driver](/home/ash/.cache/p10d-1213/src/round4.rs)

The replay admitted attempts 2–9 of seed `0x12130b10` from their recorded integer ticks. It recomputed 1,296 comparison records. The weakest strongest grid flip was 0.040309 pt and the weakest dense centre was 0.022792 pt. The first draw's nested-ring margin was 4.817700 pt, the smaller of 5.722300 and 4.817700 pt. The four 0.005 pt rounding errors in that draw were 0.002300, 0.002200, 0.002100 and 0.002200 pt. [Recorded values](/home/ash/.cache/p10d-1213/recorded-values.tsv) · [Replay](/home/ash/.cache/p10d-1213/replay.log) · [Transition trace](/home/ash/.cache/p10d-1213/admission-trace.tsv)

**Falsifiers.** All 26 negative runs exited 1. They included unconditional and even-odd-only short-move skips, outward-only refresh, narrow and broad offset clamps, x and y coordinate clamps, a two-decimal writer, changed viewBox, units, transform and fill rule, reduced native precision, the old six-bit array, binary16, 0.005 and 0.01 pt rounding, the omitted closure slit, an equal-depth stale fill toggle, Undo revision reuse, a stale fresh return, copy aliasing, per-subpath union, a needle cubic, rounding the four recorded offsets, and rounding the fixed disk whose raw residual is 0.0009 pt. The conditional stale host model misses both rows even if the hash check is ignored. [Exit codes](/home/ash/.cache/p10d-1213/mutants/exit-codes.tsv) · [Additional controls](/home/ash/.cache/p10d-1213/mutants/extra-exit-codes.tsv) · [Near-tolerance control](/home/ash/.cache/p10d-1213/mutants/calibration-exit-codes.tsv)

From `~/.cache/p10d-1213`, build and run with `TMPDIR="$PWD/tmp" cargo run --release --offline -j 3 -- reference`. Replay with `target/release/vc010-round4 replay admission-trace.tsv recorded-values.tsv`. A named mutant uses `target/release/vc010-round4 control svg-2-decimals` or the matching mode and name in the exit-code table.

### Validation and evidence limits

**Measured.** `xtask joins docs --hash vectorcraft VC010 <scratch-joins>` printed `ed1acafae080f10d`. The scratch baseline and candidate joins reports both have 787 lines and are byte-identical. Only VC010 differs in the candidate TSV. The VectorCraft gate exited 1 without either review and 0 with both temporary accepting files. The temporary reviews were removed. `xtask seams <scratch-joins> ..` verified 780 seams. [Missing-review check](/home/ash/.cache/p10d-1213/validation/candidate/gates-absent.log) · [Stand-in check](/home/ash/.cache/p10d-1213/validation/candidate/gates-stand-in.log) · [Seams](/home/ash/.cache/p10d-1213/validation/candidate/seams.log)

The executable probe models cache delivery and its SHA-256 inputs, and uses an independent geometry reference. Its SVG subset writer uses the pinned numeric formatter and its decoder exercises the frozen coordinates, fields and f32 model. The native field probe uses float-roundtrip JSON around fixture geometry. No VectorCraft process, Wasm dispatch, actual live warm hit, native rendition codec or actual VectorCraft SVG importer ran. The adapter still owes that proof.

**Earlier seam amendment (17:42 UTC).** The lead restored the product seams VC-09 (PDF export) and VC-11 (raster effects at document resolution) in round 1, whose corrected hash was `72f271a0eabf618f`. Round 4 kept the seams and had hash `ed1acafae080f10d`. The SVG and geometry gate credits only the cases stated in VC-R1.

## Round 3 · P10c, 13 December 2026 UTC

**Result.** VC010 now rejects the short-anchor stale host and the open-output slit guest in the row itself. The scratch reference exits 0. Each of those two mutants exits 1. The eight held draws admit under X67(9), including the third value and reverse-order return. The reviewed line is [VC010](vectorcraft.tsv#L11), hash `8d84b634f61ff3d9`. The proposed [manifest](gates-vectorcraft.tsv#L2) names `RB35-vc-review.md` and `RB36-vc-review.md`. Their independent verdicts are pending.

### What decides each VectorCraft review

| Finding | Deciding clause and evidence |
|---|---|
| RB19 per-subpath offset union and missing ring | Cases 1–2 and the held baseline require the nested S4–S5 hole. At draw 1's S4 centre, reference D is 10.540000 pt, wrong D is 0 pt and d is 4.817700 pt. The smaller distance from d is **4.817700 pt** for the union or either lost circle. The 5.722300 pt figure is the reference's distance alone. |
| RB19 mitres and needle cubic | Oracle (1) bounds every piece by its control polygon, including the endpoints of the S1 tip and S2 corner. Round 2 measured the needle's residual at 28.858128 pt and the S2 mitre excess at 0.330719 pt for draw 1. The row states the bound as a residual `\|D−d\|` in pt. |
| RB19 settings-only keys, old saved rendition and copy alias | The five held edits change the reference and require full current input and return receipts. Current-input hashes separate the five classes even when revision counters repeat. A2's unchanged result must still pass after A changes. Case 4 tests the pre-edit rendition with the package removed, then prohibits delivery after an incompatible input edit. |
| RB19 intermediate alt offsets and scale policy | Initial constraints include d, d′, d″ and d‴. The credited uniform scale keeps d fixed with Scale Strokes & Effects off. The on case remains owner question 12 and uncredited. [Owner questions](../../README.md#L188) |
| RB20 seed replay, grid origin, printed accuracy and SVG wording | The held clause fixes the main grid at (0,0) with 0.25 pt spacing and replays recorded values and input hashes. SVG 2 supplies the fill rules. The row's offset uses F∪G and explicitly gives zero-length S3 its point. The report lists replay values and the margins now use their stated definition. |
| RB23 stale short anchor moves | The fixed controls restore and warm each sink for every signed displacement of 0.05, 0.10 and 0.20 pt. Both incident segments have admitted flips. The entire first edited delivery and current input receipt are checked before a repeat. The modeled stale host misses all 18 dense witnesses and has an old input SHA-256 on all 18 simulated deliveries. |
| RB23 implied output closures carving a slit | Oracle (1) synthesizes and checks every closing line used for filling, as well as every explicit segment, on canvas, the read-back rendition and decoded SVG. The old explicit-only verifier accepts the slit on F0. The closure-aware verifier finds 510 failed piece endpoints on each modeled sink, with a maximum residual of 3.620000 pt. The 401,040 ordinary grid checks and the named baseline witnesses still agree. The slit removes (40,150.10) pt from the fill. |
| RB23 fill-only shortcut after Undo | The fixed same-depth histories each Undo a temporary anchor edit and immediately toggle the fill rule. Their final offsets differ. A result reused from the first even-odd history fails the second S3 probe at (44.50,150.00) pt and the current input hash. |
| RB23 current-state witnesses | The oracle derives membership from current geometry. S4's centre fills once S5 is deleted. It checks S2 and S3 when present and carries their witnesses through scale or reflection. |
| RB24 fixed witnesses and admission | The held clause names every fixed step and both directions, a dense row per crossed part, a binary16 discriminator, the first delivery after Undo and after its third value, and every fresh reverse-order return edit. The tables give the full admission summary for every draw. |

A 0.10 pt move can lie wholly between rows of a 0.25 pt grid. The fixed controls use known exposed points of F0. The table gives the left band's grid centre. The right band's centre is its mirror at x=60 pt. Both centres have an interior perpendicular foot on their respective incident segment before and after the edit. Each dense row adds four points on each side at 0.0005 pt spacing. Every sample flips in the intended direction and has more than 0.002 pt clearance on either side of the threshold. The smallest measured clearance across all 108 distinct points is 0.002669253 pt. The 0.25 pt whole-output grid stays in use.

| dy (pt) | Left centre (pt) | D before (pt) | D after (pt) | Smallest clearance across both nine-point rows (pt) |
|---:|---|---:|---:|---:|
| −0.20 | (55.75,26.00) | 3.732973200 | 3.673440434 | 0.026956882 |
| −0.10 | (53.25,33.75) | 3.715732784 | 3.689698790 | 0.010698811 |
| −0.05 | (53.50,33.00) | 3.709731401 | 3.696521868 | 0.003875876 |
| +0.05 | (54.00,31.50) | 3.697728634 | 3.711324063 | 0.002669253 |
| +0.10 | (54.50,30.00) | 3.685725868 | 3.713670922 | 0.009469096 |
| +0.20 | (55.00,28.50) | 3.673723101 | 3.731164469 | 0.026674786 |

VC010 uses one dense row per crossed part, so the disconnected parts each carry their own witness. For a drawn geometric step, pick a main-grid flip nearest to each crossed part in at least one state. A clearance greater than 0.004 pt at the centre forces all nine points within 0.002 pt along the row to retain more than 0.002 pt of clearance, because D is 1-Lipschitz. Each delivery is checked against the whole oracle and those dense rows. For continuous precision, all 32 drawn offset values are inexact in binary16. Fixed F0 at 4.81770000 pt distinguishes half precision. Conversion to binary16 gives 4.81640625 pt and moves the S3 boundary by 0.00129375 pt, beyond eps. The separately rounded geometry check models three-decimal SVG coordinates.

Undo goes from the original fifth value to the four-edit state. The runner checks that first delivery, then chooses that class's third value from the same state. All drawn last classes admit a third value. The binary fill rule can occur earlier in the walk. The return reverses this exact sequence of kept edits while retaining the placement ID and its warm cache. Restoring the third value reaches the four-edit state, and each remaining return reaches the previous prefix. Restoring a class uses a fresh document edit. The scale and anchor returns write the stored pre-edit coordinates, and reinsertion restores the old subpath in its recorded slot. This makes the return the exact reverse of the admitted edge, even when scale and anchor edits do not commute. The last return reaches the input A2 kept. A truthful same-sink hit on immutable content may serve that value again. It must carry the new delivery receipt. The fixed equal-depth fork also exercises a fill toggle as the first edit after Undo. F0 at 4.8177 pt fills the S3 probe 4.50 pt from z. The second branch at 4.0471 pt empties it. Both branches still empty the even-odd star centre.

**Source → paper.** Applying the live offset, changing the source and reading canvas, saved geometry and SVG exercises `vector.effect@1`, permission none. The edits are on the host. At `plugins-vectorcraft@98524ed58d7e`, `crates/engine/src/cmd/addons/pathtools.rs:558–586` exposes `addon.pathtools.setAnchor` with f64 coordinates. Lines 213–217 and 358–373 show an in-place path update through `Session::edit` and `Document::node_mut` (`crates/doc/src/document.rs:579–585`). The return driver would use that document edit boundary for restoring path data on A. `crates/plugins/src/effect.rs:126–163` shows the pinned result key. `crates/effects/src/geometry.rs:571–576` invokes the effect and currently returns the input on failure. `crates/svg/src/export/output.rs:406–445` writes an SVG close only for an explicitly closed subpath. The do-nothing guest leaves S3's disk empty and keeps the old boundary at D=0. [Vector effect contract](../../../kinds.md#L517) · [VectorCraft's export and rendition proposal](../../../apps/vectorcraft.md#L343) · [RB23 source and slit construction](../RB23-vc-review.md#L39)

### MX1 failure classes

| Class | VC010 clause or limit |
|---|---|
| Known fixtures admit lookup or painted dots | The post-freeze eight draws change the inputs and the order. The whole-grid, full boundary and named witness checks make isolated painted dots insufficient. Finite support still leaves conditional implementations outside the declared input space. |
| Key omits a dependency or substitutes a weaker identity | The closed five-class walk, complete current input SHA-256 and first deliveries after each edit expose omitted dependencies. Case 4 checks stale saved content. Frozen paint and package variants get no cache coverage. |
| Partial refresh or skipped direction | The six signed short moves require both incident bands, with dense rows and first deliveries. Drawn offset, scale and delete transitions require a dense row in every named crossed part. |
| Undo restores a counter or the alternate is missing | The Undo and distinct third value are compared separately. Admission also separates the undone and alternate outputs. The return observes each edit in reverse order. The fixed fork checks the binary fill toggle immediately after Undo at equal history depth. |
| History collapses or a failed draft poisons the next action | Case 3 checks save, Undo, Redo and reopened identity. Held checks its own single Undo, the third value and all returns. A document proposal, approval retry or failed draft has no route in this gate. |
| Damaged return hidden by the final mix | The held receipt verifies the complete return before clipping or occlusion. Both A and A2 are then compared with independent references. |
| Legal edit or clock change is invisible | Admission forces observable reference changes in every reachable kept, Undo, alternate and return transition. No timeline or clock is part of this static effect. |
| Input or derived value on a rounding grid | The four drawn offsets exclude 0.005 and 0.01 rounding blind spots. Fixed F0 at 4.8177 pt tests half precision at S3's returned boundary. |
| Wrong arithmetic inside tolerance or loss of signed zero | The geometric distance comparator permits residuals within eps. Internal arithmetic and signed-zero distinctions are outside this output contract. The f64 saved offset is checked in case 3. |
| Missing side, seam, endpoint, block or limit | Oracle (1) checks each explicit segment and inferred closing line. The two-sided grid and named witnesses check coverage. Case 5 rejects NaN and oversize results. There are no audio blocks, video frames or tile seams here. |
| Declaration or log substitutes for the actual read | The held priming dispatch requires a test guest readback from its computation buffer, a capture of the actual input and recomputation against the current edit. Geometry and decoded outputs are observed at delivery. |
| Guard misses an identity, stage or displayed value | The held receipt binds object, sink, occurrence, package, entry, attempt and input and return digests. A mismatching receipt fails the gate even if shape comparison passes. Approval and displayed text diffs have no role. |
| Wrong sink, route, reopen source or missing positive | The held walk and fixed controls prime and observe first delivery independently in canvas, save and SVG. Case 3 reopens the actual V1 file and case 4 changes its package availability. |
| Payload agrees with unchecked header or canonical field | Case 3 verifies the placement identity, version, digest, schema and f64 offset in the saved record, hashes the actual saves, and decodes SVG. A general document or SVG metadata conformance profile is outside the offset gate. |
| Operation or route absent from declared surface | The positive path uses the declared vector effect and native fixture editing. Drag handles, Expand, PDF, raster effects and guest scale-on semantics carry no credit. |
| Oracle or receipt obligation outside the row | The geometry, witnesses, observed sinks, comparisons, receipts, first-delivery checks and validity conditions are in the hashed acceptance. Tables and logs are evidence. |
| No joint replay, infeasible constraints or rounded evidence | The report records every drawn value and both admission tables and endpoint traces. The model admits eight full inputs. Runtime replay requires captured app input digests. |
| Ambiguous comparison domain, behavior or units | F∪G, current-state witnesses and every distance use document points. Return semantics identify the exact input bytes to restore. Scale Strokes & Effects on is explicitly uncredited. |
| Sampling cannot separate wrong algorithms | S4/S5 reject separate-subpath offsets, F0 tests the zero-length point, open fill and cusp, and the complete closure check catches the slit that survives the grid. The inherited F0 and draw 1 checks distinguish the mitre, needle, wrong fill rule and quantized offsets. |

### Admission tables

**Measured.** The new driver keeps the round-2 Rust source byte-identical and uses its shape, walk and reference routines. Round 3 recomputes admission with 1e−6 pt input flattening and a 0.002002 pt cutoff (2 eps plus 1e−6 pt flattening and 1e−6 pt for grid arithmetic). The dense-row centre threshold adds 0.002 pt. The reported strongest flip is the maximum of the lesser of the two absolute residuals. Positive residuals beyond the distance search are conservatively capped at 1.2 pt. The tables list the minimum values over the indicated comparisons. A flip is counted only inside both oracle windows. A dense centre is counted only when its margin guarantees the entire row. Dashes indicate a comparison with no crossed-part requirement.

Each draw covers 46 distinct states, 92 distinct kept transitions and six distinct Undo/alternate branches, then prints the sampled Undo, third-value and return path separately. There are 325 ordered kept prefixes across all 120 permutations. The last kept class is never fill rule in the actual walk. Every alternate return reverses an admitted third-value edge, and every other reverse-order return reverses an admitted kept edge. Flips are symmetric under swapping endpoints. The summary and trace also verify all five returns in each chosen order.

**Draw 1, attempt 2.** 684x643 points over (28.00,7.50)–(198.75,168.00) pt. Weakest strongest flip **0.269994 pt**. Weakest dense centre **0.022792 pt**.

| Check | Comparisons | Fewest flips | Fewest dense centres per part | Weakest strongest flip (pt) | Weakest dense centre (pt) |
|---|---:|---:|---:|---:|---:|
| Offset | 20 | 9509 | 450 | 0.524778 | 0.519395 |
| Fill rule | 20 | 1185 | — | 1.200000 | — |
| Anchor | 16 | 564 | 268 | 0.918858 | 0.467534 |
| Delete | 20 | 16390 | 12927 | 1.200000 | 1.200000 |
| Scale | 16 | 59358 | 406 | 1.200000 | 0.931391 |
| A versus A2 | 45 | 612 | — | 0.524778 | — |
| Undo | 6 | 705 | 341 | 0.524894 | 0.467534 |
| To third value | 6 | 305 | 8 | 0.269994 | 0.022792 |
| Undone versus third value | 6 | 1015 | — | 0.794827 | — |
| Drawn Undo | 1 | 705 | 341 | 0.937914 | 0.467534 |
| Drawn third value | 1 | 305 | 8 | 0.401554 | 0.022792 |
| Return from third value | 1 | 305 | 8 | 0.401554 | 0.022792 |
| Other return steps | 4 | 1251 | 406 | 0.524778 | 0.519395 |

**Draw 2, attempt 3.** 680x777 points over (23.25,9.25)–(193.00,203.25) pt. Weakest strongest flip **0.465100 pt**. Weakest dense centre **0.306467 pt**.

| Check | Comparisons | Fewest flips | Fewest dense centres per part | Weakest strongest flip (pt) | Weakest dense centre (pt) |
|---|---:|---:|---:|---:|---:|
| Offset | 20 | 16549 | 863 | 0.937524 | 0.936675 |
| Fill rule | 20 | 1370 | — | 1.200000 | — |
| Anchor | 16 | 573 | 225 | 0.802160 | 0.306467 |
| Delete | 20 | 19005 | 13005 | 1.200000 | 1.200000 |
| Scale | 16 | 47302 | 1636 | 1.200000 | 1.200000 |
| A versus A2 | 45 | 573 | — | 0.802160 | — |
| Undo | 6 | 744 | 288 | 0.825920 | 0.358660 |
| To third value | 6 | 1347 | 416 | 0.465100 | 0.463304 |
| Undone versus third value | 6 | 1365 | — | 0.472435 | — |
| Drawn Undo | 1 | 53156 | 3495 | 1.200000 | 1.200000 |
| Drawn third value | 1 | 38530 | 3230 | 1.200000 | 1.200000 |
| Return from third value | 1 | 38530 | 3230 | 1.200000 | 1.200000 |
| Other return steps | 4 | 701 | 259 | 0.822290 | 0.306467 |

**Draw 3, attempt 4.** 625x681 points over (29.00,1.50)–(185.00,171.50) pt. Weakest strongest flip **0.510247 pt**. Weakest dense centre **0.211523 pt**.

| Check | Comparisons | Fewest flips | Fewest dense centres per part | Weakest strongest flip (pt) | Weakest dense centre (pt) |
|---|---:|---:|---:|---:|---:|
| Offset | 20 | 20028 | 984 | 1.142386 | 1.140909 |
| Fill rule | 20 | 739 | — | 1.200000 | — |
| Anchor | 16 | 1118 | 526 | 0.905134 | 0.889823 |
| Delete | 20 | 9741 | 7665 | 1.200000 | 1.200000 |
| Scale | 16 | 36992 | 716 | 1.200000 | 1.200000 |
| A versus A2 | 45 | 1229 | — | 0.916845 | — |
| Undo | 6 | 1261 | 609 | 0.937471 | 0.909945 |
| To third value | 6 | 648 | 148 | 0.510247 | 0.211523 |
| Undone versus third value | 6 | 1742 | — | 0.632067 | — |
| Drawn Undo | 1 | 1261 | 609 | 0.937471 | 0.909945 |
| Drawn third value | 1 | 648 | 148 | 0.582999 | 0.211523 |
| Return from third value | 1 | 648 | 148 | 0.582999 | 0.211523 |
| Other return steps | 4 | 1294 | 1056 | 1.142386 | 1.142049 |

**Draw 4, attempt 5.** 750x689 points over (9.25,8.25)–(196.50,180.25) pt. Weakest strongest flip **0.162508 pt**. Weakest dense centre **0.104584 pt**.

| Check | Comparisons | Fewest flips | Fewest dense centres per part | Weakest strongest flip (pt) | Weakest dense centre (pt) |
|---|---:|---:|---:|---:|---:|
| Offset | 20 | 3505 | 166 | 0.162508 | 0.158416 |
| Fill rule | 20 | 1580 | — | 1.200000 | — |
| Anchor | 16 | 512 | 76 | 0.662251 | 0.104584 |
| Delete | 20 | 641 | 641 | 1.200000 | 1.200000 |
| Scale | 16 | 56234 | 1309 | 1.200000 | 1.200000 |
| A versus A2 | 45 | 525 | — | 0.162508 | — |
| Undo | 6 | 618 | 100 | 0.162538 | 0.139183 |
| To third value | 6 | 780 | 355 | 0.385754 | 0.385754 |
| Undone versus third value | 6 | 1120 | — | 0.742514 | — |
| Drawn Undo | 1 | 618 | 100 | 0.682724 | 0.139183 |
| Drawn third value | 1 | 780 | 355 | 0.385754 | 0.385754 |
| Return from third value | 1 | 780 | 355 | 0.385754 | 0.385754 |
| Other return steps | 4 | 758 | 168 | 0.162508 | 0.158416 |

**Draw 5, attempt 6.** 781x675 points over (-14.00,15.50)–(181.00,184.00) pt. Weakest strongest flip **0.555032 pt**. Weakest dense centre **0.467610 pt**.

| Check | Comparisons | Fewest flips | Fewest dense centres per part | Weakest strongest flip (pt) | Weakest dense centre (pt) |
|---|---:|---:|---:|---:|---:|
| Offset | 20 | 24702 | 1088 | 1.197745 | 1.197455 |
| Fill rule | 20 | 1074 | — | 1.200000 | — |
| Anchor | 16 | 968 | 315 | 0.747089 | 0.467610 |
| Delete | 20 | 7669 | 1410 | 1.200000 | 1.199136 |
| Scale | 16 | 53213 | 1123 | 1.200000 | 1.200000 |
| A versus A2 | 45 | 968 | — | 0.747089 | — |
| Undo | 6 | 1290 | 437 | 0.754662 | 0.472829 |
| To third value | 6 | 1073 | 451 | 0.555032 | 0.554725 |
| Undone versus third value | 6 | 602 | — | 0.642745 | — |
| Drawn Undo | 1 | 1290 | 437 | 0.754662 | 0.472829 |
| Drawn third value | 1 | 1073 | 530 | 0.609179 | 0.599373 |
| Return from third value | 1 | 1073 | 530 | 0.609179 | 0.599373 |
| Other return steps | 4 | 1956 | 1088 | 1.197745 | 1.197455 |

**Draw 6, attempt 7.** 691x750 points over (14.00,-8.25)–(186.50,179.00) pt. Weakest strongest flip **0.444892 pt**. Weakest dense centre **0.149554 pt**.

| Check | Comparisons | Fewest flips | Fewest dense centres per part | Weakest strongest flip (pt) | Weakest dense centre (pt) |
|---|---:|---:|---:|---:|---:|
| Offset | 20 | 23874 | 904 | 1.050361 | 1.045501 |
| Fill rule | 20 | 1987 | — | 1.200000 | — |
| Anchor | 16 | 1128 | 518 | 0.685658 | 0.670533 |
| Delete | 20 | 590 | 590 | 1.200000 | 1.200000 |
| Scale | 16 | 52120 | 668 | 1.200000 | 1.200000 |
| A versus A2 | 45 | 1132 | — | 0.685756 | — |
| Undo | 6 | 590 | 590 | 0.687451 | 0.685870 |
| To third value | 6 | 787 | 163 | 0.566344 | 0.149554 |
| Undone versus third value | 6 | 882 | — | 0.444892 | — |
| Drawn Undo | 1 | 57993 | 2627 | 1.200000 | 1.200000 |
| Drawn third value | 1 | 39493 | 1651 | 1.200000 | 1.200000 |
| Return from third value | 1 | 39493 | 1651 | 1.200000 | 1.200000 |
| Other return steps | 4 | 648 | 549 | 0.695749 | 0.672029 |

**Draw 7, attempt 8.** 828x731 points over (-9.25,-7.75)–(197.50,174.75) pt. Weakest strongest flip **0.057245 pt**. Weakest dense centre **0.056691 pt**.

| Check | Comparisons | Fewest flips | Fewest dense centres per part | Weakest strongest flip (pt) | Weakest dense centre (pt) |
|---|---:|---:|---:|---:|---:|
| Offset | 20 | 20161 | 1019 | 1.147407 | 1.146124 |
| Fill rule | 20 | 2251 | — | 1.200000 | — |
| Anchor | 16 | 461 | 119 | 0.355024 | 0.148385 |
| Delete | 20 | 32633 | 20459 | 1.200000 | 1.200000 |
| Scale | 16 | 42373 | 1091 | 1.200000 | 1.200000 |
| A versus A2 | 45 | 477 | — | 0.356390 | — |
| Undo | 6 | 617 | 179 | 0.362875 | 0.154094 |
| To third value | 6 | 548 | 64 | 0.057245 | 0.056691 |
| Undone versus third value | 6 | 2500 | — | 1.088074 | — |
| Drawn Undo | 1 | 49549 | 1091 | 1.200000 | 1.200000 |
| Drawn third value | 1 | 40485 | 1038 | 1.200000 | 1.200000 |
| Return from third value | 1 | 40485 | 1038 | 1.200000 | 1.200000 |
| Other return steps | 4 | 563 | 159 | 0.355024 | 0.148385 |

**Draw 8, attempt 9.** 601x687 points over (30.75,17.25)–(180.75,188.75) pt. Weakest strongest flip **0.040309 pt**. Weakest dense centre **0.038904 pt**.

| Check | Comparisons | Fewest flips | Fewest dense centres per part | Weakest strongest flip (pt) | Weakest dense centre (pt) |
|---|---:|---:|---:|---:|---:|
| Offset | 20 | 14171 | 545 | 0.702799 | 0.699340 |
| Fill rule | 20 | 2151 | — | 1.200000 | — |
| Anchor | 16 | 487 | 166 | 0.713372 | 0.260997 |
| Delete | 20 | 105 | 104 | 1.200000 | 1.200000 |
| Scale | 16 | 34780 | 648 | 1.200000 | 1.200000 |
| A versus A2 | 45 | 494 | — | 0.702824 | — |
| Undo | 6 | 161 | 159 | 0.702799 | 0.260997 |
| To third value | 6 | 809 | 22 | 0.040309 | 0.038904 |
| Undone versus third value | 6 | 1009 | — | 0.586392 | — |
| Drawn Undo | 1 | 36836 | 2436 | 1.200000 | 1.200000 |
| Drawn third value | 1 | 23037 | 1661 | 1.200000 | 1.200000 |
| Return from third value | 1 | 23037 | 1661 | 1.200000 | 1.200000 |
| Other return steps | 4 | 494 | 227 | 0.702824 | 0.280762 |

Replay values for the eight draws are printed in the Round 2 witness block below. The weakest grid flip over all eight draws is 0.040309 pt, and the weakest dense centre is 0.022792 pt. The same eight attempts pass on this stricter replay with seed `0x12130b10`. Attempt 1 fails the initial gap constraint. The detailed trace records the best point, signed residuals and each band's best dense centre for every comparison. The trace records scratch request inputs. App-issued receipts are part of the in-app proof. [Recorded values](/home/ash/.cache/p10c-1213/recorded-values.tsv) · [Per-transition trace](/home/ash/.cache/p10c-1213/admission-detail-final.tsv) · [Admission run](/home/ash/.cache/p10c-1213/admission-final.log)

### Validation

- **Measured geometry.** The [round-3 Rust driver](/home/ash/.cache/p10c-1213/round3.rs) has SHA-256 `65b763f5aaea5f7c0902c8b342fa313d4d05f88efc5a9a7529c602a7218089e3`. It includes the unedited round-2 source, SHA-256 `d337108c31b28e635ddc608c269857464011746ec6029262e1b8618eae2a6175`. It was compiled with `rustc --edition 2024 -C opt-level=3 -A dead_code` in scratch with a scratch TMPDIR. It uses the system sha256sum for the modeled receipts. The reference exited 0. The stale-short-move, slit and binary16 modes each exited 1. The equal-depth fork's reference exited 0 and replacing its last result and digest with the first branch's exited 1, with 9313 wrong grid points. [Reference](/home/ash/.cache/p10c-1213/reference-final.log) · [Stale short moves](/home/ash/.cache/p10c-1213/stale-final.log) · [Slit](/home/ash/.cache/p10c-1213/slit-final.log) · [Binary16](/home/ash/.cache/p10c-1213/binary16-final.log) · [Fill fork reference](/home/ash/.cache/p10c-1213/fork-reference.log) · [Fill fork mutant](/home/ash/.cache/p10c-1213/fork-stale.log)
- **Measured admission.** The [admission driver](/home/ash/.cache/p10c-1213/round3-admission.rs) has SHA-256 `524111e97f67255f77efeccb178b4c1e8c9489f37cd4bf15008b40fbbc810c47`. Its `admission` and `replay` modes each exited 0. Replay read the 48 integer fields per draw, including the recorded S2 witness coordinates, from `recorded-values.tsv` without using the PRNG. All 1,296 comparison records and all summary metrics matched. [Replay log](/home/ash/.cache/p10c-1213/admission-replay.log)
- **Measured document checks.** From `plugins-home`, `tools/xtask/target/debug/xtask joins docs <copy>` exited 0 and matched the installed validator's 787-line report byte for byte. `joins docs --gates vectorcraft <copy>` exited 1 with both reviews absent, 0 with both stand-ins and 1 with the previous row hash in one stand-in. The stand-ins were removed. [Scratch validator output](/home/ash/.cache/p10c-1213/validation/candidate-report.tsv)

**Proof owed.** The scratch probes run reference geometry, rounded coordinates and modeled sink deliveries. App dispatch, real warm hits, native return edits, the actual saved rendition, an SVG serialization/decode, and runtime receipts still require a VectorCraft run. The in-row checks close the two reported escapes without requiring a new X68 mechanism.

## Round 2 · P10b, 13 December 2026, 17:53–18:18 UTC

**Answer.** Yes. VC010 can be fixed under X66 and the amended X67 so that every known wrong host or guest fails at an admitted witness and the correct reference passes. The revised row is in `vectorcraft.tsv` (line 11 only), hash **`b25dceb52a0d30ce`** (was `72f271a0eabf618f`). The manifest `gates-vectorcraft.tsv` names RB23-vc-review.md and RB24-vc-review.md, which do not exist yet. The seams VC-09 and VC-11 restored by the lead stay. Nothing is installed.

X67 gained four parts after my brief was written (README status row and LEDGER X67, commit 46f0ea6): band admission, the first delivery after each restore, an Undo then a different value, and eight draws. The row follows the current text.

### New finding: the round-1 model was not 1-Lipschitz (measured)

Round 1 defined D(p) as the distance from p to G outside F. G leaves out the implied closing segment of the open subpath S2, but that segment bounds F. So D jumped from 0 to more than d across S2's chord. That contradicted the row's own "Minkowski sum of F∪G" and broke the Lipschitz step in RB19's proof of fix A. My first contour builder looped on exactly that jump. Round 2 sets D(p) = distance to F∪G, so the chord bounds the offset but is not drawn. No F0 or witness value changes, because every witness is far from the chord. RB19's and RB20's probes used the round-1 definition and did not hit it, because their witnesses are also far from the chord.

### Closure table

| Finding | Source | Closed by (row clause) |
|---|---|---|
| Per-subpath offset then union passes, because subpaths are 2d+2 apart | RB19 attack 2, fix B | Cases 1–2 and held: S5, a circle concentric with S4 and drawn the other way (F0 r5 = 10, held r5 in [m+2, r4−2]). S4–S5 are exempt from the gap rule. New witnesses: S4's centre (not filled, D = r5) and the ring point. The null names the union guest. |
| A needle cubic between boundary samples passes, because a chord does not bound a cubic | RB19 attack 1, fix A | Held oracle (1): de Casteljau halving until each piece's control polygon is at most 0.05 pt, with every piece end checked. This bounds O's boundary within 0.051 pt of D = d. D is now 1-Lipschitz (see above), so RB19's argument holds. |
| A cache keyed on the effect's settings passes, because nothing but the offset is edited after a warm hit | RB19 attack 4, fix C, X67 | Held: the X67 walk on canvas, save and SVG export, each restored first. It applies five kept edits (offset d″, fill rule, an S1 anchor, a deleted subpath, a scale with Scale Strokes & Effects off), then an Undo and the class's other value. Reuse binds the SHA-256 of the full input. The saved rendition (V15) is the save sink's reuse. Case 4 now also edits an anchor while the package is missing, and requires the rendition to stop being served and the export to refuse. |
| Constraints were checked only at d | RB19 nit D | Held: every discard condition holds at each of d, d′, d″ and d‴. |
| Scale Strokes & Effects is unstated for the plug-in offset | RB19 attack 5 | New case 6, marked uncredited until the owner decides. Its default matches native Offset Path, so the offset scales: 3.7 becomes 7.4 at a 200% scale. The walk's scale runs with the option off, where the offset stays d either way. See the owner question below. |
| The held procedure cannot be replayed from the row (no seed, PRNG, mapping or grid origin) | RB20 | Held: "the runner … records every drawn value and every input hash, and the verifier replays the run from those recorded values, not from the seed alone". The grid is fixed at the points (0.25i, 0.25j) pt. Every drawn value is on a stated grid, and the witness below lists them all. |
| The H0 margin 15.6653 is off by 0.0005 pt because the witness was printed to 0.001 | RB20 | H0 is retired (it has no S5). Every witness is now on a 0.01 grid or printed to 1e-9, and every margin is printed to 1e-6 and computed from those printed values. |
| "SVG painting" wording suggests painted area, but G has no stroke width | RB20 | Held: "R is geometric and reads no paint … It is not SVG's painted area, because G is centrelines with no stroke width". The zero-length point is called the row's own convention. |
| Mitre joins | RB19 attack 3 (already caught) | Still caught, at a larger margin (below). The null now names it. |
| X67 (1)–(4): admission, per-sink restore, closed list, recorded replay | X67 | Held: admission covers all 92 one-edit transitions of the first draw (325 ordered over 120 orders), per-sink restore with receipts naming the sink, and a closed list of the five walk classes. Held at stated values and uncredited: no stroke, one solid black fill, opacity 100%, normal blend, no other Appearance row, one artboard, and the frozen package, entry and version. |
| X67 (5): band admission | X67 | Held: a geometric edit needs a flipped grid point nearest to every part it crosses: every subpath for an offset or scale change, both S1 segments at the moved vertex, and the deleted subpath. |
| X67 (6)–(8): first delivery after restore, Undo then a different value, eight draws | X67 | Held, verbatim. The fill rule cannot be last, because its only other value is the undone one. |
| Hard counterexample: a cache covering every walk class but sharing a result through a path ID after a duplicate | Brief | **Decision: duplication is not a cached input class.** It changes no input of either copy, so it can change no reference and could never pass admission. Object identity is not an input of R either. Sharing is checked with a copy instead. After each restore, A is copied and pasted in place as A2 (edit.copy and edit.pasteInPlace, engine/src/cmd/edit.rs:179,201 at 98524ed58d7e). A2 has A's anchors under its own ID and gets no walk edit, and both are checked after every step. Admission requires every walk state of A to differ from the pre-walk input that A2 keeps. Measured: A2 served A's step-1 result fails with 1,252 wrong grid points, the star centre wrong, and piece ends off by up to 4.817700 pt. |

### Owner question (product call)

Should Scale Strokes & Effects scale a plug-in effect's distance parameters? At 98524ed58d7e, `scale_effect` (crates/effects/src/params.rs:344-347) returns early for any id outside `catalog_index` (catalog.rs:930-936), which holds built-in effects only. So today a plug-in offset stays at d while native Offset Path becomes s·d. RULES 2 ("better than what it replaces") argues for scaling. The row's default scales (case 6), and no gate credits case 6 until the owner rules. A plug-in would need to declare which parameters are lengths. That is SDK surface this row does not define (`missing:effect.lengths`, hypothesis).

### Measured: probe p10b-1213

The probe is `~/.cache/p10b-1213/probe/src/main.rs` (SHA-256 `d337108c31b28e635ddc608c269857464011746ec6029262e1b8618eae2a6175`). It is dependency-free Rust with no comments, built with `cargo build --release -j 3 --offline` under a scratch target and TMPDIR. It ran in 95.2 s, and its output is `~/.cache/p10b-1213/probe-run.txt`. It is a new program and copies ideas, not files, from the round-1 and RB19 probes.

- **Distances.** D uses exact segment distances (cubics by 1,024 samples plus golden-section refinement) for witnesses, and polylines flattened at 2e-5 pt for grids.
- **Correct reference.** A real output: marching squares at 0.2 pt (offset 0.1 pt from the oracle grid), each crossing bisected onto D = d, then refined until every edge is at most 0.05 pt, with each vertex projected onto D = d.
- **Oracle.** All three parts of the row: hull piece ends, the full 0.25 pt grid inside the bounds of R_d grown by 1 pt, and the named witnesses.

**Correct outputs pass.** These all pass with 0 failed piece ends (max |D−d| 0.000000), 0 wrong grid points and 0 wrong witnesses:
- F0 under nonzero and under even-odd (401,040 and 401,036 grid points);
- draw 1's A, B, C, and A at d′;
- every step of draw 1's walk.

**F0 witnesses** (d = 3.7, both rules unless noted):
- Star centre: D = 0 under nonzero, 10.815595 under even-odd.
- (43.6,150) and (173.6,150): D = 3.6, in. (43.8,150) and (173.8,150): D = 3.8, out.
- S4 centre (150,150): D = 10, out. Ring point (165,150): D = 0, in.
- Beak (150,88.33): D = 3.33, in. S2 witness (149.92,49.3): D = 0, in.

The per-subpath union guest fails F0 under both rules, with 2,001 wrong grid points and S4's centre wrong.

**Wrong implementations on draw 1** (d = 4.8177; margin = the smaller distance of reference and wrong value from d, in pt):

| Wrong implementation | Witness | Reference | Wrong | Margin |
|---|---|---|---|---|
| Per-subpath offset, then union | S4 centre (146.21,140.27) | D = 10.540000, out | D = 0, in | 4.817700. The full output also fails with 1,643 wrong grid points. |
| Needle cubic, handles 100 pt, between grid rows on S4's right side | Hull piece ends | — | max \|D−d\| 28.858128 (3,414 ends fail) | The round-1 chord rule **passes** it (0 failures). The hull rule fails it. |
| Cache keyed on effect settings | Walk step 1 (fill rule toggled) | — | 1,252 wrong grid points, star centre wrong | It fails at step 1. It passes step 2 only because the offset edit recomputes, then fails steps 3–5 by up to 78,956 grid points. |
| Any cache serving the previous step | Every step | — | It fails at every step. The smallest failure is step 5 (anchor move): 710 grid points and 6,874 piece ends, max 1.911282. | — |
| Result shared with A2 through a path ID | A2 after step 1 | — | 1,252 grid points, star centre, piece ends max 4.817700 | — |
| Mitre joins | Mitre anchor at a star tip, and at S2's corner P0 | D − d ≤ eps | Star tips: D − d ≥ 10.772705. S2 corner: D − d = 0.330719. | 0.329719 at the S2 corner (0.330719 − eps) |
| Offset rounded to 0.005 or 0.01 (both give 4.8200) | Every piece end | \|D−d\| ≤ 0.001 | \|D−d\| = 0.002300 at all 39,196 ends, and 12 wrong grid points | 0.001300 over eps |
| Wrong fill rule | B's star centre (66.47,59.36) | D = 9.459010, out | D = 0, in | 4.641310 |
| Dropped zero-length subpath | z+(d−0.1,0) = (40.7477,145.75) | D = 4.717700 | D = 64.287076 | 0.100000 |
| Lost S4, or lost S5 | S4 centre | D = 10.540000 | D = 0 | 4.817700 |
| Open subpath stroked, not filled | S2 witness (152.22,50.29) | D = 0 | D = 15.765331 | 4.817700 |
| Normal offset without a cusp cap | Beak (153.528708819,93.098024403) | D = 4.335930 | nearest non-cusp foot or anchor 28.093557 | 0.481770 |
| Native Offset Path semantics | — | — | Differ on A at z+(d−0.1,0) and the S2 witness, and on B also at the star centre | — |

**Admission over every walk transition** (draw 1; threshold 2·eps plus the flattening tolerance, 0.002021 pt): 46 distinct states, 92 distinct one-edit transitions (325 ordered transitions over all 120 orders) and 6 Undo cases, on a 684×643 grid.

| Check | Transitions | Fewest flipped grid points | Fewest in any crossed part | Weakest transition's strongest flip |
|---|---|---|---|---|
| Offset to d″ | 20 | 9,509 | 450 | 0.524762 pt |
| Fill rule toggled | 20 | 1,185 | n/a (not geometric) | 3.767900 pt |
| S1 anchor moved | 16 | 564 | 269 | 0.918858 pt |
| Subpath deleted | 20 | 16,390 | 12,928 | 3.767900 pt |
| Scale, option off | 16 | 59,356 | 406 | 3.767900 pt |
| Each of 45 states against the pre-walk input (A2) | 45 | 612 | — | 0.524762 pt |
| Undo case, undone-from state against the other value | 6 | 305 | 11 | 0.269994 pt |
| Undo case, undone value against the other value | 6 | 1,015 | — | 0.794827 pt |

**Feasibility.** Eight draws were admitted out of nine attempts of seed 0x12130b10 (xorshift64). Attempt 1 failed the 2d+2 gap at three of its four offsets (smallest gap 10.664105 pt). The weakest flip over all checks, per admitted draw: 0.269994, 0.465117, 0.510244, 0.162508, 0.555032, 0.444901, 0.057240 and 0.040309 pt. Every one is above the 0.002021 threshold.

### Witness: every drawn value of the eight admitted draws

Units are pt, the rotation is in degrees, and the scales are factors. "start" is the start position: in S1's vertex cycle 0,2,4,1,3, and among the four cubics of S4 and S5 (0 is east).
- The walk lists edit indices: 0 offset d″, 1 fill rule, 2 anchor, 3 delete, 4 scale.
- The alternates used after Undo are d‴, v′, the second deleted subpath and the second scale factor.
- S2's lead point is P0+(0,−15).
- The S2 witness is recorded by the runner.

Draw 1 in full:
- d = 4.8177, d′ = 3.8722, d″ = 3.7679, d‴ = 5.3578.
- S1: centre (66.47,59.36), circumradius 30.61, rotation −82.7, start 0.
  - Vertices 0–4: (70.359447669,28.998111112), (96.547777702,53.676744903), (81.169641257,86.209444071), (45.477100217,81.637124112), (38.796033155,46.278575802).
- S2: P0 (125.12,41.43), P1 (180.46,104.43), P2 (127.44,104.77), P3 (178.14,41.09), lead (125.12,26.43).
- z (36.03,145.75).
- S4: centre (146.21,140.27), r4 19.64, counter-clockwise on screen, start 0. S5: r5 10.54, clockwise, start 3.
- Subpath order: S3, S5, S4, S2, S1. S2 witness (152.22,50.29).
- Walk: vertex 4 moved by v (1.57,1.09), v′ (−0.82,−0.13). Delete S4, then S5. Scale 1.113, then 0.858, about (51.37,139.11).
- Order: fill rule, offset, delete, scale, anchor.
- Beak at d: (153.528708819,93.098024403).

All eight (draw 1 repeated in the same form):

```
#1 att 2 | d 4.8177 d' 3.8722 d'' 3.7679 d''' 5.3578 | S1 c (66.47,59.36) rho 30.61 rot -82.7 start 0 | P0 (125.12,41.43) P1-P0 (55.34,63.00) P2-P0 (2.32,63.34) | z (36.03,145.75) | S4 c (146.21,140.27) r4 19.64 ccw start 0 | r5 10.54 start 3 | order S3,S5,S4,S2,S1 | vertex 4 v (1.57,1.09) v' (-0.82,-0.13) | delete S4 then S5 | scale 1.113 then 0.858 about (51.37,139.11) | walk 1,0,3,4,2 | S2w (152.22,50.29)
#2 att 3 | d 4.0471 d' 4.1129 d'' 5.9224 d''' 4.9775 | S1 c (75.89,74.65) rho 34.88 rot -60.1 start 3 | P0 (120.14,31.31) P1-P0 (51.79,68.69) P2-P0 (-1.99,62.42) | z (31.43,156.52) | S4 c (146.13,157.41) r4 23.61 ccw start 0 | r5 16.74 start 0 | order S3,S5,S1,S4,S2 | vertex 3 v (-1.57,0.55) v' (-0.76,-1.17) | delete S2 then S5 | scale 1.096 then 0.929 about (45.65,19.02) | walk 1,0,3,2,4 | S2w (147.47,43.91)
#3 att 4 | d 3.5571 d' 5.9875 d'' 5.8420 d''' 4.5777 | S1 c (72.02,71.90) rho 34.19 rot -20.6 start 3 | P0 (113.37,35.91) P1-P0 (50.66,56.99) P2-P0 (-1.00,63.12) | z (44.37,159.26) | S4 c (140.00,143.45) r4 16.72 ccw start 0 | r5 11.47 start 2 | order S3,S2,S4,S1,S5 | vertex 1 v (-1.89,0.22) v' (0.02,-1.19) | delete S4 then S2 | scale 0.898 then 1.131 about (63.89,116.97) | walk 0,3,1,4,2 | S2w (137.90,41.22)
#4 att 5 | d 5.4272 d' 4.5173 d'' 5.1021 d''' 3.6170 | S1 c (69.46,68.77) rho 34.46 rot -59.0 start 4 | P0 (126.42,32.03) P1-P0 (60.82,58.76) P2-P0 (-1.32,59.04) | z (32.27,146.48) | S4 c (145.16,143.07) r4 16.74 cw start 3 | r5 11.04 start 3 | order S1,S5,S2,S4,S3 | vertex 1 v (1.40,0.10) v' (-0.09,0.79) | delete S3 then S4 | scale 1.117 then 0.897 about (175.18,38.02) | walk 0,3,4,1,2 | S2w (157.00,41.23)
#5 att 6 | d 3.3572 d' 3.8279 d'' 5.7528 d''' 4.4673 | S1 c (43.35,57.56) rho 32.52 rot -47.5 start 4 | P0 (111.78,41.41) P1-P0 (56.28,61.33) P2-P0 (-1.65,61.46) | z (30.49,140.86) | S4 c (143.83,140.61) r4 20.83 ccw start 3 | r5 18.11 start 0 | order S5,S4,S1,S3,S2 | vertex 1 v (1.29,-0.85) v' (-0.06,-1.25) | delete S5 then S4 | scale 1.150 then 1.083 about (137.84,55.73) | walk 0,3,4,1,2 | S2w (140.22,50.55)
#6 att 7 | d 5.7480 d' 4.0824 d'' 3.6471 d''' 4.5370 | S1 c (69.68,43.33) rho 37.63 rot -45.3 start 0 | P0 (113.94,33.25) P1-P0 (61.56,63.12) P2-P0 (0.21,56.55) | z (31.03,146.21) | S4 c (154.53,147.17) r4 20.39 ccw start 0 | r5 13.60 start 2 | order S5,S3,S1,S4,S2 | vertex 3 v (0.61,1.28) v' (-0.88,0.81) | delete S3 then S4 | scale 1.103 then 0.927 about (131.10,121.30) | walk 0,3,2,1,4 | S2w (145.74,46.13)
#7 att 8 | d 5.5928 d' 4.3270 d'' 3.2978 d''' 5.7073 | S1 c (46.19,47.43) rho 38.36 rot -43.0 start 3 | P0 (121.92,40.09) P1-P0 (59.60,66.77) P2-P0 (-2.66,53.43) | z (49.60,155.41) | S4 c (150.13,143.15) r4 23.39 ccw start 0 | r5 14.65 start 2 | order S2,S1,S5,S3,S4 | vertex 0 v (-0.05,0.76) v' (-1.20,-1.17) | delete S2 then S3 | scale 1.101 then 0.911 about (115.24,150.64) | walk 3,1,0,2,4 | S2w (154.16,56.56)
#8 att 9 | d 4.7030 d' 5.3573 d'' 3.2973 d''' 4.6223 | S1 c (77.47,63.57) rho 39.19 rot -62.1 start 2 | P0 (116.60,39.82) P1-P0 (53.64,56.27) P2-P0 (-2.23,57.18) | z (36.21,144.73) | S4 c (144.13,157.25) r4 22.42 cw start 3 | r5 8.91 start 3 | order S3,S2,S4,S5,S1 | vertex 1 v (-1.47,-0.27) v' (-1.18,0.89) | delete S3 then S4 | scale 0.899 then 1.054 about (96.25,88.77) | walk 1,2,3,0,4 | S2w (143.69,47.77)
```

### Falsifiable test (measured, 18:15 UTC)

The copies are at `~/.cache/p10b-1213/plan/{joins,gates,work}`, taken from plugins-home at 80f4207. Every command used `tools/xtask/target/debug/xtask`, and no `tools/xtask/src` file is newer than that binary. Line 11 is the only line where the copy's vectorcraft.tsv differs from the installed join.
- `joins docs --hash vectorcraft VC010` gives `b25dceb52a0d30ce`, both in the copy and in this folder.
- `joins docs <copy>` without the manifest exits 1 with "converted rows need a gate manifest naming them".
- With the manifest, `joins docs <copy>` exits 0. Its 787-line report is byte-identical to the installed run, so no study or seam line changed.
- `--gates vectorcraft <copy>` gives these results:
  - It fails (exit 1) with both reviews absent.
  - It passes (exit 0, `VG3/VC-R1 1`) with two stand-ins containing `accept b25dceb52a0d30ce`.
  - It fails when one stand-in names `b25dceb52a0d30cf`, the hash with its last digit changed.
  - It fails when one stand-in names the round-1 hash `72f271a0eabf618f`.
- The stand-ins were deleted, and work/ in the copy is empty.

### Still open and unverified

- No app, guest, save, export, SVG decoder or receipt ran. Every case is paper until a host runs it, and the probe checks only the reference arithmetic and the oracle.
- The probe's flattening and f32 grids are checked against a 0.002021 pt threshold, not a proof. The weakest flip of draw 8 is 0.040309 pt, which is 20 times that threshold.
- The admission figures in the tables above are for draw 1. Draws 2–8 report only their weakest flip.
- These are proposals or design calls, not facts at the pin:
  - edit.pasteInPlace keeping a copy's anchors exact is read from its command text (edit.rs:201), not run;
  - the V15 rendition receipt that binds an input hash, and case 4's stale-rendition behaviour, are proposals;
  - case 6's default is a product call.
- Paint edits (stroke, fill) are held and uncredited. R reads no paint, so no paint edit can change the reference or expose a stale output.

# P10 · VC-R1 on VC010 (VectorCraft live offset)

**Answer.** Yes, the X66 template carries over to exact geometry. Pixel tolerances become a two-sided distance bound in points. One converted row is proposed: VC010 (Stylism, offset arm), status `paper+converted`, hash `4bc80585999ae71a`. It sits under one proposed gate, **VG3/VC-R1**. VG3 means the VectorCraft gate that closes §9 work package 3 (V3 live `vector.effect` plus the V15 live-record tests, apps/vectorcraft.md:583). This is the roadmap's "then a live offset" and "restore the missing offset" (roadmap.md:296). The reviews named are RB19-vc-review.md and RB20-vc-review.md. Neither exists yet.

Files here:
- `vectorcraft.tsv`: the full study. Only line 11 (VC010) differs from the installed join.
- `gates-vectorcraft.tsv`: the proposed manifest.
- This report.

Nothing is installed.

## Why VC010

VC010 is in the 100-row sample. Its old text was "compare offset … under reflection and nonzero winding". It is a `vector.effect`, so it needs a saved row, undo, save and reopen, and SVG export. Only an offset of the painted area makes the fill rule observable. VC109 (round corners) and VC032 (open offset) cannot make the fill rule matter. VectorCraft's §9 package 3 already names a live offset. The other operations in the brief (boolean, simplify, warp) have no sampled row (grep of joins/vectorcraft.tsv).

## Source (paper, cited at pinned revisions)

VectorCraft is plugins-vectorcraft@98524ed58d7e, which is also the seams pin. The work/main/vectorcraft HEAD is e45708978 and was not used.
- geometry.rs:571-576: a plug-in effect runs through `vectorcraft_plugins::effect::apply(…, ctx.rule, …)`. On any failure it returns `path.clone()`. So today a failing guest looks exactly like a do-nothing guest. The host does pass the object's fill rule to the plug-in.
- geometry.rs:586-593: native `path.offsetPath` calls `craft_pathops::offset_path`.
- craft-libs@6eb5aad6c738 `crates/pathops/src/offset.rs:213-226` (read by blob 0bd7c275 from the local mirror): "Closed subpaths are treated as a non-zero filled region; open subpaths are outlined with a stroke of width 2|delta| (butt caps)". On any error it keeps the input. Native Offset Path therefore ignores the object's fill rule, does not fill open subpaths, and drops zero-length subpaths. **It cannot be the oracle.** The row keeps it only for the timing and Expand comparison.
- svg/src/export.rs:42-46: SVG export bakes live geometry effects, so the exported `<path>` carries the effect result. Fill rule is written at export/paint.rs:380,459.
- format/src/lib.rs:364-420: `save_with` writes a header with `generator` = "VectorCraft <version>". No timestamp was seen in the lines read. Byte-identical resave is a requirement the row tests, not a verified property (**unverified**).
- craft-libs `crates/geom/src/path.rs:13-17,323-327,623-625` (blob e703bd8a): `FillRule {NonZero, EvenOdd}`, `SubPath {anchors, closed}`, `PathData {subpaths}`.
- The UI step of the offset field was not found (**unverified**). The held draw is kept off both the 0.01 and 0.005 grids.

## Reference model (public)

The row's model is SVG 2 painting, https://www.w3.org/TR/SVG2/painting.html. It was accessed 2026-12-13 as an excerpt: the first 40 kB were read verbatim, and the sections cited fall inside that excerpt.
- §13.4.1: open subpaths are filled "as if an additional closepath command were added".
- §13.4.2: the nonzero and evenodd definitions.
- §13.5.4: a zero-length subpath with round caps strokes as "a full circle centered at the subpath's point". With butt caps it has no stroke.

The model is defined as follows:
- F is the fill area under the object's rule.
- G is every drawn segment. Closed subpaths include their closing segment, and a zero-length subpath counts as its point.
- D(p) = 0 for p in F. Otherwise D(p) is the distance from p to G.
- R_d = {p : D(p) ≤ d}.

The oracle has three parts, with eps = 0.001 pt:
1. Every output anchor and every sample at chord ≤ 0.05 pt has |D − d| ≤ eps.
2. On a 0.25 pt grid over R_d grown by 1 pt, every point with |D − d| > eps is in the output fill exactly when D ≤ d.
3. Six named witnesses agree with R.

The verifier computes D from the input flattened at 1e-6 pt. The full text is in the row's held clause.

## Hard counterexample: flattening hosts

**Decision: accept, and the row says so.** A host that flattens curves to polylines, offsets them and returns polylines passes exactly when it meets the bound. The exact offset of a cubic is a degree-10 algebraic curve, not a cubic, so every implementation approximates. kurbo's stroker in the native path flattens at 1e-3 too (offset.rs:15). A "curves only" demand would therefore be arbitrary and would not tell a right host from a wrong one.

Anchor count and SVG size stay an uncredited comparison. Measured on the seed:
- Flattening the input at 4e-4 pt moves D by at most 0.000383 pt over 1,500 near-boundary points, which is under eps. It passes.
- Flattening at 0.05 pt moves D by 0.0411 pt. It fails.

## Measured: scratch probe

The probe is ~/.cache/p10-1213/probe: dependency-free Rust, no comments, built with `cargo build --release -j 3 --offline`, run time 42 s. Its output is in ~/.cache/p10-1213/probe-run.txt.

**Fixture F0** (the fixed cases, d = 3.7) under nonzero:
- Star centre (60,60): winding 2, 10.8156 pt from G, filled.
- (43.6,150) is in and (43.8,150) is out.
- (173.6,150) is in and (173.8,150) is out.
- Beak point (150,88.33) is at D = 3.33.
- Open-fill witness (149.92,49.3) is 16.2955 pt from S2's closed boundary.

Under even-odd only the star centre flips. The fixture is on the 0.1 grid, so the probe reports its rounding check as failing. That is expected: the fixed cases do not test rounding.

**Feasibility seed H0** meets every held constraint jointly, under both rules:

| Item | Value |
|---|---|
| d | 4.3627 |
| Pentagram | centre (57.31,63.82), circumradius 36.47, rotation −71.3° |
| S2 | P0 (118.62,37.15), P1 (176.94,103.48), P2 (121.07,98.66), P3 = P0+P1−P2 = (174.49,41.97), lead point (118.62,22.15) |
| z | (37.42,152.77) |
| Ring | centre (153.18,148.61), radius 17.93, counter-clockwise |

Each discriminator changes the result beyond tolerance at H0:

| Wrong implementation | Witness | Reference | Wrong |
|---|---|---|---|
| Wrong fill rule | Star centre (winding 2, 11.2698 pt from G) | Filled under nonzero, empty under even-odd | The opposite. Margin 6.9071 pt |
| Dropped zero-length subpath | z | D = 0 | D = 62.2471 |
| Lost subpath (S4) | Ring centre | D = 0 | D = 63.0994 |
| Open subpath stroked, not filled | (148.148,49.156) | D = 0 | D = 15.6653 |
| Normal-offset without a cusp cap | Beak (148.5488,89.6158), 0.9d past the tip (148.3925,85.6925) | D = 3.926430 | Nearest valid foot or anchor 41.2448 |
| d rounded to 0.005 or 0.01 | Boundary | — | Off by 0.0023 or 0.0027 pt, more than 2 eps |
| Native Offset Path semantics | Nonzero: z and the S2 witness. Even-odd: also the star centre | — | Differs |

Two more constraints hold at H0:
- The minimum gap between subpaths is 36.53 pt. The requirement is 2d+2 = 10.73 pt.
- z and the beak point lie outside the fill.

## Falsifiable test (measured, 17:40 UTC)

Run in the scratch copies at ~/.cache/p10-1213/plan/{joins,gates,work}, from plugins-home with tools/xtask/target/debug/xtask. No tools/xtask/src file is newer than the binary.
- `xtask joins docs <copy>` exits 0. Against the 787-line baseline only two lines change, both VectorCraft seams: VC-09 goes from 19 to 18 cases, and VC-11 from 4 to 3. The row drops the PDF and raster seams that it does not exercise. The vectorcraft study line is unchanged: 55 paper, 43 partial, 2 blocked, 32 missing, 82 distinct shapes, 0 repeated nulls.
- Before the manifest existed, the same command failed with "converted rows need a gate manifest naming them".
- `--gates vectorcraft <copy>` gives these results:
  - It fails with both reviews absent.
  - It passes with two stand-ins containing `accept 4bc80585999ae71a`.
  - It fails when one stand-in names a hash that differs by one digit.
- The stand-ins were deleted, and work/ in the copy is empty.
- **Seen but not mine:** the installed `--gates effectcraft` and `--gates filmcraft` now fail because their manifests name CV5 and CV6, which do not exist yet. My copy was taken earlier, when they named CV3 and CV4.

## Open and unverified

- No app, guest, save, export or SVG decoder ran. Every case is paper until a host runs it.
- Two things are required by the row but not verified:
  - Byte-identical resave (V0/V2 and V1/V3/V4).
  - The SaveOptions fields (no preview, no compression).
- The `placement` record and renditions are V15 proposals (apps/vectorcraft.md §6). They do not exist at 98524ed58d7e.
- Not credited:
  - `interact@1` drag handles.
  - Expand Appearance through bake_node.
  - The painted-shadow raster arm.
  - PDF output.
  - Timing against native.
- Reflection (object C) relies on R commuting with an isometry. The probe did not run C separately.
- The 0.25 pt membership grid can miss output features narrower than about 0.5 pt that lie away from both the output's own boundary samples and the witnesses. The boundary check covers spurious output edges. A missing reference feature narrower than the grid is possible only for features under 2d wide, and the draw has none.
- Process note: running `cargo --version` inside plugins-vectorcraft made rustup auto-install that repo's pinned toolchain, 1.100.0. That was an unintended install. The probe itself built with the default stable toolchain.
