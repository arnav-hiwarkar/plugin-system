# RB2 · P04 FilmCraft gate review

13 December 2026 UTC. Paper review; no app or candidate gate was run. Only `[FC-P1]` and `[FC-R1]` cases count.

| Row | Verdict and cheapest wrong implementation | Class / falsifiable check |
|---|---|---|
| PR001 → F0/F1/F5 | **Reject.** A fixture-specific host lookup keyed by the known preset/value and shortcut passes every credited output: `(2,5)`, `(2,7)`, marker on the second placement, cancel/undo `(2,2)`, reopen `(2,5)`, disabled refusal, and mapped opacity `0.5` plus undo. It does not establish general preset data or F5 live guest behavior. | **a**: keyed lookup/host rebuild ignores general preset and guest behavior. No b–e: no missing operation, chapter contradiction, seam mismatch or blocked positive. Falsifier: apply an independently authored preset with unseen threshold `9`; require `(2,9)` and the same after flat and folder save/reopen. Current cases only test 5 and 7. |
| PR071 → F2/F3/F4/F5 | **Reject.** The hard counterexample is pre-rendered frames keyed by frame number/setup. It can return all six credited outputs: clip `R(33,24)=137,188,137` at frames 0–2; adjustment `188` then `137` with sentinel unchanged; EXR handoff `R(25,24)=188`. No case requires cold dispatch or a placement/tick/parameter-bound receipt. | **a**: frame lookup ignores live source/dispatch. No b–e: `raster.effect` is defined; no chapter/seam contradiction or blocked positive. Falsifier: at the same frame number, change source and strength to `0.50`; require `R(33,24)=188` and a positive receipt for that attempt. The cached frame misses the changed-source result or has no receipt. |

These values match N2’s decoded MOV discriminator: 137 at strength 0.25, 188 at 0.50, tolerance 8 (N2 lines 137–143). FC-R1 follows the fixture and F2/F3 raster seams, but pixel checks alone leave the lookup pass.

**Coverage gaps.** PR001 is a useful host-action probe for the native preset library, but not a fair F0/F1/F5 stand-in: no disable/reopen or cross-app revocation; no flat and folder forms, historical items, detached checkpoints or unsafe-write refusal; no F5 identity, cold/warm dispatch, refusal or L1 count with L2 projection. It does not claim `asset.preset` guest support, consistent with the join.

PR071 omits F2 scale/reverse/speed/Hold Filters/refusal; F3 masks and cached/forced CPU; F4 sink inventory, proxies, tile fault, revocation, sidecar failure and interrupted switch. F5 needs same-candidate paired dispatch/refusal evidence. W8 rows 38, 40–45; roadmap F0–F5; FC064 lines 110–112; and seams F-04/05/10/11/12/16/27/33 at pin `05825bc05f5a` support these gaps. Pin confirms distinct clip/adjustment CPU paths, GPU/CPU planning, and export direct-byte/fallback paths.

Could not verify actual guest dispatch, decoded output, persistence, revocation, or writer behavior; this is a paper review of the proposed cases. The manifest’s hashes and case text were read, not run through the proposed validator.
