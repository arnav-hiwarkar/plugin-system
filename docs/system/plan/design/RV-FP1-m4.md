# RV-FP1 M4 · Fixture mutation checks and one control

15 December 2026. FP1:133–144; A15-astra-ballot.md:28–34,42,85,88,97,99;
V07-first-picture-rulings.md:14–18; V08-a15-countersign.md:65–72.

1. **Tagged twin** (:137) would fail an implementation comparing current working RGB to the
   captured setting for both twins only if “embedded stays valid” means the already queued operation
   succeeds exactly once without a new Try; a silent cache miss/retry otherwise passes. Pause after
   final candidate construction and test before handoff/adoption in warm/cold cases. Tagged success:
   observe one write/history step and an expected changed raster word. Untagged: typed STALE, zero
   write, history/dirty/cache change; fresh Try names Adobe RGB. Inject a new embedded digest with
   ordinary document revision held fixed to catch an implementation checking only ordinary revision.
   Invalid present tag and failed working lookup must have distinct reasons with no pixel access.
   With no reusable result cache in base, the warm-cache arm moves to whichever phase enables caching.

2. **Locked alpha** (:138) catches a store-code-only comparison: float .001 is positive and stores
   as 0; refusal must precede scratch store and publication, with no repair. Quarter-alpha blue
   over locked hidden red (255,0,0,0), at mask 1, checks a whole-code difference separately.
   Instrument the comparison and zero stores/dirty/history; “Apply if reachable” is insufficient
   for the stale/queued Apply arm. Fail at Try on the bad candidate, and inject independently into
   staged Apply to test the guard. A synthetic fractional-coverage case (.002 mixed at k=.5 into
   alpha 0) verifies placement of the compare without offering artist partial selections.

3. **Hidden straight native colour** (:139) catches black-zero implementations only when the stored
   layer words are read directly. On a 161×161 clear RGB U8 layer use opaque unit-white at (80,80),
   hidden red 200 at (100,80), strength 1 and no mask. X then Y, rounded x20 and y0 coefficients
   0.011775994673371315 (0x3c40f01a) and 0.016664577648043633 (0x3c888427) multiply to
   0.00019624197739176452 (0x394dc64e), alpha ×255 ≈ .05004 then stores 0. D 60.00752258300781
   (0x427007b4), binary32 expf and left fold −72…72, rounded per primitive. Assert positive tail at
   pre-finish tap and native RGBA (200,0,0,0) after scratch write/read; confirm Image reads clear.
   This differentiates no-op, black-zero, fill-with-new-straight-RGB and leakage into Image.
   File reopen repeats on qualified save only. Synthetic finish input with native alpha code 1
   and changed canonical alpha 0 must yield black; Glow Halo alone cannot reduce coverage.
   Separately inject nonblack associated RGB at alpha 0 and require refusal before identity/mask fast paths.

**Source** (:44–56) is 13 nonblank lines. Four authored (:47–48 and :51–52) on the stated nine-line scaffold
assumption. A15:97 and V08:11 have saved sigma and one Inputs derive, FP1 has saved strength and Params.
V08:65–72 provisionally endorses fixing sigma and a distinct second-rung schema. Counter-sign one
replacement keeping Inputs as the single derive, fixed sigma 24 stored px and saved dimensionless
strength [0,1], default 1. Zero identity, positive gain scales light only, positive Halo coverage rule
unchanged. Use distinct schema IDs and never reinterpret saved sigma/strength. Observe bits across
0, .5 and 1 at a clear in-domain neighbour; positive alpha is the same at .5 and 1 while RGB scales,
and zero exactly preserves source and native hidden bytes. No installed proof or runtime speed claim.
