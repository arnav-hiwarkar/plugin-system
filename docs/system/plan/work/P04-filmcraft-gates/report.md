# P04 · FilmCraft gate rows for W8 F0–F5

## Round 3 (P04c, 13 December 2026, 15:49–15:55 UTC)

Writer P04c (Opus Medium). Proposal only, not committed. Only PR071 changed. Every other line of [filmcraft.tsv](filmcraft.tsv) equals the installed join (diff checked). [gates-filmcraft.tsv](gates-filmcraft.tsv): the same 4 gates F2–F5/FC-R1, new hash **`d0c39755cdd79b52`** (was `5967b8fd8b8d7699`). Answers [RB3](../RB3-p04-review.md) and [RB4](../RB4-p04-review.md). PR001 stays `partial`.

**Validation (measured, 15:53 UTC).** On a fresh copy in `~/.cache/p04c-1213/`: `xtask joins docs <copy>/joins` exit 0, and `--gates filmcraft` exit 0 with 4 gate rows. The hash came from `--hash filmcraft PR071`. xtask was not rebuilt. The first attempt failed because the validator splits clauses on every `;` (`tools/xtask/src/joins.rs:360`). The new clauses therefore use `.` inside a clause.

### What changed in PR071

| Point | Change |
|---|---|
| 1 One-sided halo (RB4) | Both held cases check the entry plane within 1e-5 at **all nine box samples** and the **16-sample ring** at Chebyshev distance 2. They also check the decoded codes at all 8 neighbours and the ring, on **both routes** (plan and Wasm `Raster::kernels`). |
| 2 Source swap (RB3, RB4) | Held F2 first runs the frozen plate at the drawn n and s. Then `clip.replaceFromBin` with `keepSourceIn` swaps **only the source** in the same session, instance, placement, tick and strength. The halo must move, (33,24) must return to bypass, and the second run needs a fresh dispatch receipt (not a cache hit) whose input hash is the new plate's. **Source:** at FilmCraft `05825bc05f5a`, replace keeps the track item, its effects and keys and changes only `item` and `source_in` (`engine/src/clip_ops/replace.rs:48–86`, command at `clip_ops.rs:268`). No new host feature is needed. Whether plugin placement data survives replace is **hypothesis** and is W8 package 44's `G stamps-FC`. |
| 3 Held strengths | 0.33–0.40 on a 0.01 grid. Oracle codes are 155–170 (my sRGB arithmetic, which reproduces N2's 137 and 188; **paper**). The ±8 bands [147,178], [129,145] and [180,196] are disjoint, so the "8 codes away" clause is gone. Distance is Chebyshev. |
| 4 Masked F3 | Case 5 now runs frames 0–2 and checks 188 ±8 at (29,64), (25,64) and (21,64), and bypass at the copy's partial neighbours (77,64), (73,64) and (69,64). Held F3 draws an integer edge x_m in [36,92] and a row y in [32,80]. It puts impulses at (x_m−2,y) and (x_m+1,y), so every edge is probed on both sides of itself. |
| 5 F4 | Absolute codes 137/188/137 ±8 per segment on each route. A third run hands the writer frame 3's receipted plane for frame 4. It must refuse before publication: a typed failure naming placement and tick 4, no file at the target, and the prior target's bytes unchanged. |
| 6 Cells and routes | Operations `raster.effect,anim@1`. Compute `host-kernel,gpu-plan,wasm`. Case 5 needs a route receipt per run. GPU work is credited only where a receipt names it, because masked adjustments decline the GPU plan (`render/src/plan.rs:338–345`, **source**). |

### Wrong implementations (paper; no app, guest or codec run)

| # | Wrong implementation | First case it fails · expected value |
|---|---|---|
| 1 | Constant gain | F2 translated: (33,24) at frames 0/1/2 is 137/188/137 ±8 and frame 1 ≥ frame 0 + 32. |
| 2 | Baked only | F4: live (33,24) low frame ≥100 codes over a fresh bypass decode, and 137 ±8 absolute. |
| 3 | Pass-through | F2 identity: (25,24) is 188 ±8 and ≥100 over bypass, and plane alpha at (73,24) is 0.625 ±1e-5 (not 0.25). |
| 4 | Keyed by frame only | F3 case 4: frame 1 at strength 0.25 gives 137 ±8 at (33,24) and (81,24). Case 3 at the same frame gives 188. |
| 5 | Plane keyed by strength | F2 translated: green marker at (100,14) on frame 0 and (106,14) on frame 2. Held F2: plane (s,0,0,s) ±1e-5 for s in 0.33–0.40. |
| 6 | Fixed halo position | Held F2 after the swap: (33,24) within 8 codes of bypass, and 155–170 ±8 at all 8 neighbours of (x+8,y), with y ≥ 32. |
| 7 | Host-only rebuild | F5: kit, package and module digests equal the E8 freeze. F4: cold receipt per live frame bound to the consumed plane hash. |
| 8 | First-plane replay | F2 translated, one instance: plane (s,0,0,s) at (25,24) with s 0.25 then 0.50 ±1e-5. Held F2 swap: the second run's plane is (0,0,0,0) at (25,24). |
| 9 | One-sided halo at unseen strengths (RB4) | Held F2: plane (s,0,0,s) ±1e-5 at (x−1,y−1), (x−1,y) and the other left and corner samples, and decoded 155–170 ±8 at (x+7,y). Held F3: the pre-mask plane's nine box samples of both impulses. |
| 10 | Cache keyed by (placement, tick, strength), exact at every strength (hard counterexample) | Held F2 swap: (33,24) at bypass ±8 (the stale halo gives the code for s), (x+9,y) at the code for s ±8 (stale gives bypass), and a non-hit receipt whose input hash equals the new plate's frame n. |

**Compactness.** Case 5 now carries the moving-copy offsets and the route receipts. Case 6 carries the absolute codes and the stale-plane refusal. The two held cases carry the nine-sample boxes, the source swap and the edge-relative probes. No two cases share a discriminator.

**Not credited and open.** These stay outside the credited cases: the PR071-wide spread and intensity cases; the F2 retime, reverse, speed and Hold Filters checks; F3 timed audio; F4 caption order, missing middle exposure, failed tile, sidecar and revocation; and F0/F1 and the preset half of F5. That makes the same 4 gates as round 2.

**Unverified (hypothesis).** No runner exists that can hand the writer an earlier plane. This uses the same driver substitution seam as N2's raw-plate substitution. The route-receipt fields are as specified in N2 and are not yet implemented. Codes 155–170 are uncalibrated arithmetic. No reviewer has rerun this row.

**Decision-changing observation.** None. Every wrong implementation above is defeated with host features the chapters and the pin already have.

## Round 2 (P04b, 13 December 2026, 15:37–15:45 UTC)

Writer B (Opus Medium). Proposal only, not committed. Base `a41ce67`, FilmCraft pin `05825bc05f5a`. Answers [RB1](../RB1-p04-review.md) and [RB2](../RB2-p04-review.md), both of which rejected both rows, and applies X65. [filmcraft.tsv](filmcraft.tsv) is now the installed join with **one row changed (PR071)**. [gates-filmcraft.tsv](gates-filmcraft.tsv) has **4 gate rows**, down from 7.

### Decision: PR001 is dropped and the native preset gate is left uncredited

PR001 goes back to its installed text (`partial`, not converted). Both reviewers say it is the wrong row. Its cells claim `wasm`, guest `document.edit` and no `asset.preset`, but the FC-P1 cases test a host action with zero guest calls (RB1 trace, RB2 coverage). No other FC row carries `asset.preset` (grep of the join). The chapters do support a fair held-out case: personal presets go through the same validator (`persistence.md` §9, line 1086 onward), and `roadmap.md:187–190` defines the disabled-target refusal. **What is missing is a join home.** `xtask joins` rejects IDs outside the 100-row sample (`tools/xtask/src/joins.rs:427–428`). **Decision-changing for the lead:** F0, F1 and the preset half of F5 have no FC credit until W8 names a row or the manifest can point at a non-join test. Ready text for that row (hypothesis):

- **F0.** Install off, then enable only the frozen preset (strength 0.50, pinned to the disabled glow entry). The library shows it with a missing-target marker. Applying it to either placement refuses: pair (0.25,0.25), zero history entries, zero guest calls. Disable it, reopen offline: the preset is hidden.
- **F1.** After Draft, enable the entry separately. Run A selects placement 1: (0.50,0.25). Run B selects placement 2: (0.25,0.50). Cancel and undo each restore (0.25,0.25). Reopen after a reorder keeps the committed pair by placement ID.
- **held.** After freeze, a seed draws N in 2–5 placements, each start strength in [0.05,0.45], a target k and a personal preset value v in [0.05,0.95]. Only k reads v. The others keep their drawn values exactly. Undo restores k. Flat and folder reopen keep the result.
- **Cheats.** The RB1 "always edit the last duplicate" adapter fails run A and the held case whenever k is not N. The RB2 lookup keyed by values 5 and 7 (or 0.50) fails the held v. Editing a disabled target fails F0. The old disabled-target *edit* case, which contradicted the roadmap, is gone.

### PR071 · FC-R1 (hash `5967b8fd8b8d7699`)

| Reviewer point | Change |
|---|---|
| RB1: keep the identity Motion run; translation cannot prove blur order | Case 1 is identity Motion. Case 2 also requires the entry's own output plane to equal the oracle (s,0,0,s) at the untranslated (25,24), so the halo is checked before Motion. |
| RB1: partial alpha 0.625 | Case 1: plane alpha 0.625 ±1e-5 at (73,24) before flattening. The MOV cannot show it, because the writer flattens over black (N2 line 128). |
| RB1: fix the adjustment tick | Cases 3 and 4 are separate runs at the same clip frame 1, with strengths 0.50 and 0.25. A frame lookup gives one answer for both. |
| RB1: two moving sources, half mask, forced CPU | Case 5. Mask x<64, plus a second copy keyed x 4/0/−4 px. The plate's own (81,24) and the copy's (73,64) fall outside the mask. GPU and CPU must agree within 8 codes. FC opacity masks on adjustments exist at the pin (`render/src/lib.rs:377`). |
| RB1/RB2: F4/F5 receipts, both segments, six frames, identities | Case 6: both segments' high−low ≥32 and low−bypass ≥100 codes, i/25 s, each substitution fails only its own segment, plan and Wasm `Raster::kernels` routes, and a cold receipt per live frame bound to placement, tick, strength, route, attempt and plane hash, with E8 digests. Case 7 (F5): repeat, warm replay names its cold predecessor, and a host rebuild fails the digest match. |
| RB1: move the impulse after freeze; RB2: change source at the same frame | Held 1: a seed draws (x,y), y in [32,80], s in [0.32,0.43] and n in {0,1,2}. A fresh one-impulse plate replaces the source at frame n. Held 2: a seed draws the adjustment s and the mask edge. |

At these strengths the codes fall between about 153 and 175. That is my arithmetic with the sRGB curve, which reproduces N2's 137 and 188. It is a hypothesis, not calibrated.

| Cheating plugin (source) | Fails |
|---|---|
| Fixed-position halo at local (25,24) and (33,24) (RB1) | Held 1: y is never 24, so its dots sit more than one sample from (x+8,y) and must be at bypass. It also fails case 1, where (73,24) needs alpha 0.625. |
| Pre-rendered frame keyed by frame number (RB2) | Held 1: same n, new source, so the halo moves and the code is for an unseen s. Cases 3 and 4: one tick, two outputs. Case 6: no attempt receipt. |
| Lookup keyed by strength 0.25 and 0.50 | Held 1 and 2: s is drawn from [0.32,0.43], at least 8 codes from both table values. |
| Constant gain | Case 2: frame 1 must be ≥32 codes above frame 0. Also case 4. |
| Host-specific rebuild (RB1) | Case 7: digests differ from E8 even with equal pixels. |
| Baked-only, bypass or adjustment over the sentinel | Case 6 (live segment ≥100 over bypass) and cases 3 and 4 ((41,60) at bypass). |

**Rejected or deferred.** RB1's decisive repeat (impulse at x=48) is replaced by held 1, which is stronger because nobody knows the position before freeze. RB1's `anim@1` and compute-cell trace: I left the product cells (`host-kernel,gpu-plan`) as they are and put both routes in case 6. Changing them would restate PR071's product claim. Seam F-10 stays added from round 1.

### Not credited by these rows (explicit gaps)

- **F0, F1, F5-preset:** everything above (no row). Also cross-app revocation, historical items, detached checkpoints and unsafe-write refusal (RB2).
- **F2:** Motion scale (no oracle for resampled codes), origin, reverse, speed, Hold Filters, refused growth, two placements before Motion (W8 package 41).
- **F3:** timed audio and preview/monitor branches. The FC064 product row itself has no join ID.
- **F4:** sink inventory beyond MOV, proxies, failed or duplicate tile, stale attempt and draft plane, revocation cuts, sidecar failure, caption order, interrupted switch (W8 package 43, N2 item 4).
- **F5:** the L1 adapter count with its L2 projection (X7), refusal pairs and the N2 timing series.
- **PR071-wide:** spread and intensity (4 uncredited cases).

### Validation (measured, 15:40–15:41 UTC)

The scratch copy is at `~/.cache/p04b-1213/{joins,gates}`, using the prebuilt xtask (not rebuilt).

- `joins docs`: exit 0. Compared with the installed run, the only differences are filmcraft `distinct_shapes` 94→95 and F-10 22→23.
- `joins docs --gates filmcraft`: exit 0. F2, F3, F4 and F5 under FC-R1 have one row each.
- **Falsified:** turning the two `held:` clauses into `case:` fails ("needs a held: case"). A hash changed by one digit fails ("stale hash for PR071").

**Not verified:** no app, render, decode or receipt ran. The seed-drawn codes and the GPU/CPU agreement are predictions. The tags (`[FC-R1, F3]`) are my convention, and no tool checks them. Fresh blind reviews are owed.

---

## Round 1
13 December 2026 UTC, writer B (Opus Medium). Proposal only. Base `9f5e36a`, FilmCraft pin `05825bc05f5a`. Files: [filmcraft.tsv](filmcraft.tsv) (full copy of the installed join, two rows changed) and [gates-filmcraft.tsv](gates-filmcraft.tsv) (manifest, 7 gate rows). No review has run yet.

### Rows chosen

| Row | New status | Gates (manifest) | Why |
|---|---|---|---|
| PR071 | `paper+converted` | F2/FC-R1, F3/FC-R1, F4/FC-R1, F5/FC-R1 | W8 lines 100, 105–106: FC064 (move clip, then adjust below a sentinel) has no join row. PR071 is the related glow control. Packages 41–43 and 45 need two different decoded live results with the upper sentinel fixed. Package 44 is not an F gate. |
| PR001 | `partial+converted` | F0/FC-P1, F1/FC-P1, F5/FC-P1 | W8 line 107: native preset library. Package 38 (F0) shows the marker with the preset enabled alone. Package 40 (F1) refuses a disabled target and undoes one apply. F5 reruns both. |

**Subset IDs live in the gate column, not as join IDs.** Source: `xtask joins` rejects any ID outside the study's 100-row sample (`tools/xtask/src/joins.rs:412–414`). So W8's "give the fixed-radius subset its own IDs" cannot add join rows. Each case in the converted cell starts with its subset tag. `[FC-R1]` and `[FC-P1]` cases are credited to the named gates. `[PR071-wide, uncredited]` cases and PR001's untagged chord cases stay in the row as the product claim, but no gate credits them. This is the W8 narrowing, applied by tag. The hash still covers the whole line, so any change to an uncredited case needs a re-review too.

**Seams.** All present at the pin, source: render `item_layer_ex`:580 and `adjustment_layer`:346, plan `plan_frame`:283, engine `Session`:584 and `edit`:1238, export `frame`:288 (`git --no-lazy-fetch show 05825bc05f5a:<path>`). `xtask seams` reports 780 verified. PR071 gains seam F-10 (`motion_matrix`) because its cases now translate the clip. That one change raises filmcraft `distinct_shapes` from 94 to 95. It is the only other difference in the report.

### Rows left uncredited

- **File parameter (W8 line 108): no FilmCraft gate. Decision-changing.** Its consumers are EffectCraft only (`project/src/props.rs`, `engine/src/cmd/prop.rs`), and its package 25 is E2. F4's broker is export custody, not `FileRef::read`. The FileRef rows PR024, PR082 and PR084 stay plain. A refusal-only form was not the problem: grant range A gives bytes A, range B gives bytes B, deny gives nothing. That makes two distinct outputs. Hypothesis: if the lead wants an FC File-parameter gate, W8 must name an FC seam first.
- **No FC row carries `asset.preset`.** Source, `grep` of the join. PR001 (`tx.apply_preset`, wasm, `document.edit`) is a related control, like PR071. It is not equivalent. PR008 has a `missing:` operation, so I did not use it. The reviewers should confirm the PR001 choice.
- PR064 (transition), PR031 (glow graph), and the PX63 pilots PR024, PR046 and PR047 gate no F0–F5 package. They stay unconverted here.

### Cheapest wrong plugin per row

All of these are hypotheses, reasoned from the fixture. The expected codes come from N2 lines 74 and 139 (137 codes at 0.25, 188 at 0.50, ±8, high minus low ≥32, low minus bypass ≥100). Nothing was rendered.

| Row | Wrong plugin | Fails case |
|---|---|---|
| PR071 | **Constant gain** (one fixed halo, for example the 0.25 halo at every strength). This is the cheapest. | The clip-frame-1 case. Red at (33,24) must reach 188 and be ≥32 above 0.25. It passes frames 0 and 2. |
| PR071 | Baked-only (FilmCraft plays the EffectCraft EXR, and the live entry does nothing) | Clip frame 0. The live (33,24) must be ≥100 codes above bypass. |
| PR071 | Pass-through or do-nothing | Same frame-0 case. It also fails the null. |
| PR071 | Ignores Motion (halo at source coordinates) | Frame 0: (25,24) must stay at bypass, and (33,24) must show the halo. |
| PR071 | Adjustment also applied above the sentinel | The adjustment cases: (41,60) must stay at bypass. |
| PR001 | **Fixed-value apply** (always writes 5). This is the cheapest. | The threshold-7 case needs (2,7). |
| PR001 | Do-nothing | The first case needs (2,5) and the marker. |
| PR001 | Applies without checking enabled state or cancel | The disabled-preset refusal and the cancel case, each needing (2,2). |
| PR001 | Runs guest code for a host apply | Zero guest calls while code is unapproved. |

**Equal-output controls** (RF1 counterexample): PR071 clip frame 2 matches frame 0, because both have strength 0.25. Only the green marker moves. The sentinel pixel is unchanged at both adjustment strengths. Each control sits beside at least two cases with distinct outputs.

**New fixture parts, hypothesis.** Two parts are mine, not N2's: the +8 px translation (N2 line 133 only says "at F2 add a translated case") and the sentinel, an opaque red (10,0,0,1) at (40,60) on an upper track. The sentinel is above threshold, so a wrongly applied adjustment would put a halo on it. The moved coordinates (33,24) and green (106,14) follow from N2's geometry. The undo-after-reopen order is kept separate because FC undo uses in-memory snapshots (seam F-05 "today" text). Whether undo survives a reopen was not checked.

### Validator runs (measured, 15:29–15:30 UTC)

Scratch copy at `~/.cache/p04-1213/{joins,gates}`, with prebuilt `tools/xtask/target/debug/xtask` (not rebuilt).

- `joins docs ~/.cache/p04-1213/joins`: exit 0. The diff against the installed run is only filmcraft `distinct_shapes` 94→95 and F-10 usage 22→23. `repeated_nulls` stays 0.
- `joins docs --gates filmcraft ~/.cache/p04-1213/joins`: exit 0. Counts: F0/FC-P1 1, F1/FC-P1 1, F2–F4/FC-R1 1 each, F5/FC-P1 1, F5/FC-R1 1.
- Hashes: PR071 `f77d2401d2bca508`, PR001 `86a86d184c79eb36`.
- Falsified: dropping PR001 from the manifest fails plain `joins` ("converted row PR001 is not named"). A one-digit hash change fails `--gates` ("stale hash for PR001"). Restoring the file passes.

### Not verified

No app, guest, render, export or decode ran. The text check cannot show that the cases are the right ones. Two blind reviews must try the cheapest wrong plugin on both rows (W8 line 98). The subset-tag convention is mine, and no tool enforces it.
