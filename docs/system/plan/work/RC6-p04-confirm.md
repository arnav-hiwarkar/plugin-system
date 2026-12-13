# RC6 · PR071 round 5 confirmation (FC-R1, F2–F5)

Opus High, 2026-12-13 16:08–16:20 UTC. Row: `~/.cache/lead-1213/p04rows/rows5.tsv` (sha256 prefix `c3d5e888e3d36b01`, byte-equal to line 71 of `P04-filmcraft-gates/filmcraft.tsv`). Manifest hash `bb17e73cd42bc9d5` did not match sha256, sha1, md5 or b2 of the line or of column 10. **Unverified**: the recipe is unknown.

**Verdict: reject.** The pixel values are correct, and so are the seeds. One wrong host passes: the hard counterexample. Fixes 1–3 close the gap. All are one-line edits.

## (1) Reference values, by hand (source: README:39–50, color/src/lib.rs:201–204)

| Draw | Pixel | Expected R (linear RGBA) | Code (R,G,B) |
|---|---|---|---|
| A: s=0.33, four red-10 impulses in the 3×3 box of clear p | p | (1.32, 0, 0, **1**). E=36, h=0.33·36/9 | (255,0,0) |
| A | an impulse touching two others | (10.99, 0, 0, 1). E=27 | (255,0,0) |
| B: s=0.37, border impulse L=6 at (0,40), black α=0.25 at (1,40) | (1,40) | (0.205556, 0, 0, 0.404167). h=0.37·5/9 | (125,0,0) |
| B | (0,40), lit border pixel | (6.205556, 0, 0, 1) | (255,0,0) |
| B | (0,41), clear border pixel | (0.205556, 0, 0, 0.205556) | (125,0,0). Clamp-to-edge gives h=0.411 and code 172 |
| Fixed: N2 (25,24) | s=0.25 / 0.50 / F3 c=0.5 / boolean mask / mask applied twice | 0.25 / 0.50 / 0.25 / 0.50 / 0.125 | 137 / 188 / 137 / 188 / 99 ✓ |

Tick values: 254,016,000,000/25 = 10,160,640,000 ticks per frame. Output frames 3–5 and source frames 0–2 match `track.rs:209-216` with speed 1 (**source**). The mask lerp matches `mask.rs:171-175` and `lib.rs:377-387`. The GPU-plan decline matches `plan.rs:338-345` (**source**).

## (2) Seed constraints (paper)

The cluster rule needs a summed excess of at least 9/s. At s=0.33 that is 27.27, so it needs 4 impulses (three L=10 impulses reach only 0.99). For s≥0.34, 3 impulses suffice. A witness that works for every s in [0.33, 0.40]: impulses (0,0), (1,0), (2,0) and (0,1) at L=10 around clear (1,1), which gives h=1.32. Add (3,3) for the distance-3 pair. That is k=5, so the plate is **satisfiable**. h=1 exactly occurs only when s·100·m=1800, which needs s∈{0.36, 0.40}. Three distinct strengths always include one plate with h>1 by at least 5.6e-4. So the alpha-clamp omission always fails.

## (3) Known wrong implementations (paper)

| Wrong impl. | Failing case: got vs expected |
|---|---|
| constant gain / pass-through | F2 (25,24): 0 vs 137 |
| baked-only | F2: no receipts. F4 frames 3–5 (25,24): 0 vs 137/188/137 |
| frame-keyed | F2 output 4: 137 vs 188 (keys read at seq frame 4 hold 0.25) |
| strength-keyed | F4 output 5 (98,14) G: 0 vs 188. Held swap: cache hit, not a fresh dispatch |
| fixed halo (0.5) | F2 output 3: 188 vs 137 |
| host rebuild | F5: module digest ≠ E8 freeze with equal pixels |
| first-plane replay / lag-by-one | F2 output 4: 137 vs 188 |
| (placement,tick,strength) cache | Held swap: pre-swap hash, not Q's. Plane ≠ R(Q) |
| one-sided halo | F4 (23,24) or (25,24): 0 vs 137. Held plane |
| binary mask | F3: 188 vs 137 |
| max-of-excess | Held draw A at p: 0.33 (155) vs 1.32 (255) |
| writer holds EXR frame 0 | F4 output 2: (98,14) 0 vs 188, (92,14) 188 vs bypass |
| strength-only stale guard | F4 refusal 2: publishes vs refusal |
| output-tick-only writer guard | F4 refusal 3: publishes vs refusal with a hash mismatch (see fix 3) |
| error only on lit border pixels | Held draw B (0,40): plane ≠ 6.205556 at 1e-5. Decode is 255 either way |
| Motion in the wrong order | Held clip plane R(T(P)) ≠ R(P) in source coordinates. **Passes if T=(0,0)**: 1/289 of seeds |
| light rounded to 0.01 | Held plane at 1e-5. Residual: every h lands on the grid if all excess·s/9 does (always at s=0.36). **Hypothesis**: about 1e-5 of seeds with uniform L |
| alpha clamp omitted | Held draw A: α=1.32 vs 1 |

## (4) Wrong implementation that passes: forged consumed-input hash

Host H_f has correct pixels. It writes the consumed-input hash as H(media item id ‖ source tick ‖ extent), from the request, never from the bytes it passed to the guest. It caches planes on (placement, media id, tick, strength).

- **F2/F4/F5:** it passes. Returned-plane hashes are honest. "Binds each consumed input hash again" holds trivially.
- **Refusals 1–3:** it passes, because the replace changes the media id. The guard reports "hash mismatch".
- **Held swap:** it passes. The media id changes, so the cache misses and a fresh dispatch runs. The hash differs from the first run's. "Is Q's" holds, because the row never defines Q's hash. It names no algorithm, no byte domain and no verifier recomputation.
- **Failure the row never runs:** rewrite an EXR frame in place (same path and item) before the F5 warm replay. H_f serves the stale plane under a receipt that names no bytes.

The same pattern hits the F3 route receipt. "Names the backend that ran" can be filled from the GPU toggle.

## Fixes (each is one line in the row)

1. Define the consumed-input hash as SHA-256 of the exact row-major RGBA32F bytes handed to the guest. The verifier recomputes it for **every** dispatch from an independent decode. A test-only guest echoes H(its own input) in-band, and the two must match. Before the F5 warm replay, rewrite source frame 1 in place. The replay must then dispatch afresh with the new hash, or refuse.
2. Draw T with dx≠0 and dy≠0.
3. F4 says "two more plan-route exports" and then lists three. Change it to "three". Fix the F3 route receipt to `cpu` for the masked adjustment in both runs.
