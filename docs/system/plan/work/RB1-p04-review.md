# RB1 · FilmCraft package 04

**Reject both rows.** Blind desk review, 13 December 2026 UTC. Home `e7bcd5108ef5`, FilmCraft `05825bc05f5a`. All 7 references in `P04-filmcraft-gates/gates-filmcraft.tsv:2–8` match the two proposed 12-field lines in `~/.cache/lead-1213/p04rows/rows.tsv:1–2` by FNV-1a (`tools/xtask/src/joins.rs:616–620`). Case numbers below count only the 6 tagged cases per row, in order. No runtime, codec calibration or delivery proof. Paths below start at `docs/system`, FilmCraft paths at `crates`. W8 and N2 refer to `plan/work/W8-implementation-order.md` and `plan/work/N2-writer-path.md`.

## PR001 · FC-P1 · Reject for a and c

**A host that always edits the last duplicate passes all 6 cases.** It copies the supplied value and marker, checks only preset enablement and uses normal history. It ignores selection and target approval. No guest runs. A no-op fails case 1 at (2,5). Always writing 5 fails case 2 at (2,7).

- **1–2, F0.** Both demand the wrong edit. With only the preset enabled, show its library marker and unavailable target. Applying must refuse, with (2,2), zero history entries and zero calls. N2:74 fixes threshold at 1. Changing a packaged preset from 5 to 7 also changes its digest. See `roadmap.md:187–194`, `../redesign/pair/README.md:41` and `plan/work/D1-core.md:56–57,218–224`.
- **3–5, F1.** Cancel, undo and reopen are useful after Draft and separate target approval. Prove a valid preview before cancel. With one frozen strength 0.50 preset and two unkeyed 0.25 placements, select each in turn. Expect (0.50,0.25) then (0.25,0.50) in independent runs. The shortcut fails the first. Cancel or undo restores (0.25,0.25). Reopen preserves the committed pair by ID after reorder.
- **6.** Disabled preset refusal is useful. Also disable and reopen offline at F0. A disabled target with an enabled preset needs its own refusal. F5 must replay the same bytes (W8:81–83,88,107).

**Trace.** No installed FilmCraft operations cell lists `asset.preset`. PR001 is a related shortcut only (`plan/joins/filmcraft.tsv:2`). Give FC-P1 a distinct native library contract with `asset.preset`, no guest scope or compute. Keep command, keymap, fragment and own-data transaction outside credit (`kinds.md:1210,1664,1673`, `document-api.md:1200–1206`, `persistence.md:1134–1142`). F-04/05/10/33 resolve at `project/src/effect.rs:106`, `engine/src/lib.rs:1238,1449`, `engine/src/keyframe_move.rs:43` and `ui-egui/src/menus.rs:383`. Trace activation and saves too via F-01/31/32 (`engine/src/lib.rs:584`, `format/src/lib.rs:110`, `format/src/project_folder/checkpoint.rs:80`).

## PR071 · FC-R1 · Reject for a and c

**Copy the input and paint associated red (s,0,0,s) at (25,24) and (33,24) regardless of highlights.** Motion moves those dots to x=33 and 41 on the clip. The adjustment leaves the extra dot at x=25 unchecked. The sentinel is on another scanline. With a genuine EC handoff this passes all 6 stated probes, including raw substitution.

- **1–3, F2.** Translation and codes agree with the added run in N2:74,133–139. Keep the identity Motion run too. Baked-only or bypass misses the 100-code rise in case 1. Constant 137 misses 188 ±8 codes and the 32-code rise in case 2. Case 3 checks recurrence and marker x=106. A prerender indexed by frame reproduces all three. Translation alone cannot prove blur order. Check the local plane before Motion.
- **4–5, F3.** Both strengths and the upper sentinel are useful. Fix the same adjustment tick for both, or a frame lookup can use frames 1 and 0. At one tick a single cached 188 fails 137 ±8. A table per input layout and strength still passes. Add two moving sources, a half mask once and a forced CPU comparison (`roadmap.md:83,195`, `../redesign/pair/queue.md:47`).
- **6, F4/F5.** Correct high handoff probe only. Require both segments' low, high and fresh bypass deltas, separate live bypass, six decoded frames at i/25 seconds, cold receipts and identical E8 kit and guest identities. A host rebuild passes every pixel check (W8:138–141).

**Decisive repeat.** At clip frame 1 keep strength 0.50 and Motion +8 px. Move only the first impulse from x=24 to 48. Require (33,24) within 8 codes of bypass and (57,24) at 188 ±8. Both shortcuts miss both probes. Vary the position after freeze. Check partial alpha 0.625 before flattening (`roadmap.md:208–213`).

**Trace.** Keep wider spread uncredited (`needs/checks/filmcraft-workflows.md:110`, `plan/joins/filmcraft.tsv:71`). Supplied input needs no grant. Add `anim@1` and separate CPU `plan` and Wasm `Raster::kernels` runs (`kinds.md:401–407,1753`, `compute.md:35,865`, W8:104–106). F-10/11/12/16/27 resolve at `render/src/lib.rs:346,363,472,580,655–663`, `render/src/plan.rs:269,283`, `render/src/colorman.rs:70` and `export/src/pipeline.rs:132,288`. Native definition filters can skip external entries.

**Coverage.** All six gate names occur. The native preset and live raster controls remain unsound. No additional FC product ID follows from W8:94–110. Keep recovery, retiming, proxy and writer failures, stamps and paired replay as separate runner obligations (W8:80–88). Neither row declares a missing operation or block, and both retain their paper or partial status. No b, d or e finding (`plan/joins/README.md:18–25,40–41`, `plan/work/R9-light-review.md:20–24`, `plan/work/R7-records-review.md:44–48`).
