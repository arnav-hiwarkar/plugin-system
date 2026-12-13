# RV6 · PR071 round 6 · Reject

| Check | Finding |
|---|---|
| RC6 rounding · paper | **Open.** “excluding 0.36” permits .33/.34/.35 with red 10 at (0,0),(1,0),(2,0),(0,1),(3,3). Add distant black α=.25 and vary a distant grey pixel across all four plates. Clear (1,1) gets 4s ≥ 1.32. Every box with m impulses gives h=ms, already in hundredths, even after integer translation. N2 also uses red 10. Require some h farther than 1e−5 from a hundredth. |
| RC5 Motion, frames, swap · paper | “dx and dy each in [-8,8] and both nonzero” and “P_0, P_1, P_2 and Q pairwise different”. |
| RC5 alpha · paper | “every decoded RGB pixel” and “alpha is checked only in the linear planes” preserve Coverage v1’s clamped alpha. |
| RC6 hashes · paper | “SHA-256 of the exact row-major RGBA32F bytes handed to the guest” and “the verifier recomputes both for every dispatch” reject metadata hashes. Correct receipt but previous-frame buffer fails “a test-only guest echoes the hash of its own input, which must equal the receipt”. |
| RC6 F3 · source | “cpu for the masked adjustment in both runs” rejects a toggle-derived GPU claim. Confirmed at 05825bc05f5a render/src/plan.rs:286–288,320–322,338–345,386–392. |
| RC6 F4/F5 · paper | “three more plan-route exports” matches three refusals. After the warm control, “then one source frame rewritten in place with different pixels” precedes a replay that “dispatches afresh with the new consumed-input hash or refuses”. |
| Manifest · measured | Scratch xtask full-row hash `2a5f84fc6e4ecc72` matches F2–F5. No renders run. |
