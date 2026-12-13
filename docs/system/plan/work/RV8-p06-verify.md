# RV8 · AE029 / EC-R1 round 2 · Reject

**2026-12-13 · Opus High · independent.** **Measured:** `ec2.tsv` is byte-equal to `effectcraft.tsv:30`. It has 12 fields, and FNV-1a 64 over the line is `25c65e538322a466`, which matches E4, E6, E7 and E8. A scratch probe (`~/.cache/RV8-1213/p.rs`) gives 0.041111 single-pass and 0.080793 two-pass at all four rotated probes; zeroing ring 2 moves the two-pass value by 1.5e−3. No app run. **Source @c365cc90aa69:** the 2 px linear feather is a 3-tap box (`masks.rs:109–117`); stamps are size+mtime only (`reads.rs:18–35`); the writer takes a plain `Image` (`export/lib.rs:376–467`). Nothing in the row contradicts the pin or Coverage v1. R's red-only alpha equals Coverage v1's `max(light)` on the declared red-only domain.

| Point | Round-2 text · verdict |
|---|---|
| RB9 feather-blind cache | H: "Change only horizontal feather 0→2 px then restore 0 … s_n/27 feathered" · **closed** (paper) |
| RB9 one-direction seams | H: "rotate … by each quarter turn … forcing west, north, east and south reads" · **closed** (measured) |
| RB9 comp clock | C2: shift to comp frame 1; "comp Tick 20,321,280,000, layer and source Tick 10,160,640,000 … green 0.50 at (95,14), zero at (99,14)". The marker is at 92+3i (N2:74) · **closed** |
| RB10 no export after rewrite | C5: "for preview, CLI export and queue export … Replay that sink … warm … after … reopen" · **closed** |
| RB10 second seam ring | H: companion at (−2,−1), "a/9+b(1+2a/9)/9" · **closed** (measured) |
| RB10 E7 evidence | C4: direct writer, A for B, duplicate tile, stale attempt, draft, cold and warm, restored control · **closed** |
| RB10 operations | Field 2 now lists `plan,raster::kernels` · **closed** |
| RB10 red-only scope | "Only red impulses exceed threshold"; field 12 "red-impulse plates only" · **closed** |
| RB10 per-gate open items | No row text names E4 timing, E6 revocation, E7 viewer/still/decline/revocation or E8 denial/missing digest/recovery as open. The `/EC-R1` label only implies it · **open (nit)** |
| Check 2: E7 vs roadmap 198–201 | All six items are present · **yes** |
| Check 3: E8 per-sink rewrite | Each sink is primed, rewritten, then replayed warm and after reopen. The verifier hashes the current file. "No earlier hit … for another sink counts" · **yes** |
| **New wrong host (passes)** | **Measured on the reference:** the host zero-pads beyond x<0 and y<0 but clamps beyond the right and bottom edges, an easy asymmetry in usize index code. For an impulse at (127,40), red at (127,41) comes out 0.74 against the correct 0.37. Every forced probe is interior or on the left border. **Fix:** also require a right-border and a bottom-border impulse, each with a clear lit border neighbour. |
| Hard counterexample | **Passes; the distinct-plate rule does not stop it.** Distinct plates separate frames and versions only. The cold, warm, route, sink and reopen repeats are byte-identical by design. C4's stale-attempt and draft cases "keep B's pixels correct", so they test only a plane the kit labels honestly. Inside EC-R1 the relabelled plane cannot be told apart from an allowed warm hit. It matters once authority or quality changes without changing pixels. Revocation is open (E6/E7). State that custody is proven only for planes the kit labels (paper). |
