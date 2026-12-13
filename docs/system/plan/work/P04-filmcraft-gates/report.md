# P04 · FilmCraft gate rows for W8 F0–F5

13 December 2026 UTC, writer B (Opus Medium). Proposal only. Base `9f5e36a`, FilmCraft pin `05825bc05f5a`. Files: [filmcraft.tsv](filmcraft.tsv) (full copy of the installed join, two rows changed) and [gates-filmcraft.tsv](gates-filmcraft.tsv) (manifest, 7 gate rows). No review has run yet.

## Rows chosen

| Row | New status | Gates (manifest) | Why |
|---|---|---|---|
| PR071 | `paper+converted` | F2/FC-R1, F3/FC-R1, F4/FC-R1, F5/FC-R1 | W8 lines 100, 105–106: FC064 (move clip, then adjust below a sentinel) has no join row. PR071 is the related glow control. Packages 41–43 and 45 need two different decoded live results with the upper sentinel fixed. Package 44 is not an F gate. |
| PR001 | `partial+converted` | F0/FC-P1, F1/FC-P1, F5/FC-P1 | W8 line 107: native preset library. Package 38 (F0) shows the marker with the preset enabled alone. Package 40 (F1) refuses a disabled target and undoes one apply. F5 reruns both. |

**Subset IDs live in the gate column, not as join IDs.** Source: `xtask joins` rejects any ID outside the study's 100-row sample (`tools/xtask/src/joins.rs:412–414`). So W8's "give the fixed-radius subset its own IDs" cannot add join rows. Each case in the converted cell starts with its subset tag. `[FC-R1]` and `[FC-P1]` cases are credited to the named gates. `[PR071-wide, uncredited]` cases and PR001's untagged chord cases stay in the row as the product claim, but no gate credits them. This is the W8 narrowing, applied by tag. The hash still covers the whole line, so any change to an uncredited case needs a re-review too.

**Seams.** All present at the pin, source: render `item_layer_ex`:580 and `adjustment_layer`:346, plan `plan_frame`:283, engine `Session`:584 and `edit`:1238, export `frame`:288 (`git --no-lazy-fetch show 05825bc05f5a:<path>`). `xtask seams` reports 780 verified. PR071 gains seam F-10 (`motion_matrix`) because its cases now translate the clip. That one change raises filmcraft `distinct_shapes` from 94 to 95. It is the only other difference in the report.

## Rows left uncredited

- **File parameter (W8 line 108): no FilmCraft gate. Decision-changing.** Its consumers are EffectCraft only (`project/src/props.rs`, `engine/src/cmd/prop.rs`), and its package 25 is E2. F4's broker is export custody, not `FileRef::read`. The FileRef rows PR024, PR082 and PR084 stay plain. A refusal-only form was not the problem: grant range A gives bytes A, range B gives bytes B, deny gives nothing. That makes two distinct outputs. Hypothesis: if the lead wants an FC File-parameter gate, W8 must name an FC seam first.
- **No FC row carries `asset.preset`.** Source, `grep` of the join. PR001 (`tx.apply_preset`, wasm, `document.edit`) is a related control, like PR071. It is not equivalent. PR008 has a `missing:` operation, so I did not use it. The reviewers should confirm the PR001 choice.
- PR064 (transition), PR031 (glow graph), and the PX63 pilots PR024, PR046 and PR047 gate no F0–F5 package. They stay unconverted here.

## Cheapest wrong plugin per row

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

## Validator runs (measured, 15:29–15:30 UTC)

Scratch copy at `~/.cache/p04-1213/{joins,gates}`, with prebuilt `tools/xtask/target/debug/xtask` (not rebuilt).

- `joins docs ~/.cache/p04-1213/joins`: exit 0. The diff against the installed run is only filmcraft `distinct_shapes` 94→95 and F-10 usage 22→23. `repeated_nulls` stays 0.
- `joins docs --gates filmcraft ~/.cache/p04-1213/joins`: exit 0. Counts: F0/FC-P1 1, F1/FC-P1 1, F2–F4/FC-R1 1 each, F5/FC-P1 1, F5/FC-R1 1.
- Hashes: PR071 `f77d2401d2bca508`, PR001 `86a86d184c79eb36`.
- Falsified: dropping PR001 from the manifest fails plain `joins` ("converted row PR001 is not named"). A one-digit hash change fails `--gates` ("stale hash for PR001"). Restoring the file passes.

## Not verified

No app, guest, render, export or decode ran. The text check cannot show that the cases are the right ones. Two blind reviews must try the cheapest wrong plugin on both rows (W8 line 98). The subset-tag convention is mine, and no tool enforces it.
