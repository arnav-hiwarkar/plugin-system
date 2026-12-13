# RB8 · Reject PR071 / FC-R1

**Measured** · 2026-12-13 16:04 UTC. FNV-1a of `rows4.tsv:1` matches `gates-filmcraft.tsv:2–5` at `ec42fc183191d04f`. **Paper** review, no host or codec run.

**Source · wrong alpha.** Coverage v1 (`docs/redesign/pair/README.md:39–50`, `roadmap.md:163–168`) sums nine positive excesses with zero padding. Add red h unchanged. Alpha is **a + (1−a) min(1,h)**. N2:74 only shows unsaturated examples. Put red 10 at (20,20), (22,20), (21,19), (25,20) px with distant controls. At clear (21,20), h = 0.36 × 27/9 = 1.08. R rejects correct RGBA (1.08,0,0,1) by 0.08 against 0.00001. Half mask weight gives alpha 0.50 where R demands 0.54.

**Source** · FilmCraft `05825bc05f5a`, under `crates/`. Clip effect then Motion, adjustment on placed backdrop and one normal RGBA mix are correct (`render/src/lib.rs:346–387,655–663`, `mask.rs:68–73,94–98,124,171–175`). At 25 fps, 254,016,000,000 ticks/s gives 10,160,640,000 ticks/frame. C1/C4 live output 3–5 maps to source 0–2. EXR occupies 0–2 (`time/src/lib.rs:4`, `project/src/track.rs:194–216`, N2:133). Replace changes the whole item (`engine/src/clip_ops/replace.rs:56–76`). Use media differing only at n, then restore P before testing T(P).

**Paper · wrong → expected.** C1–C5 follow row order. Held H has red 5 at x = 20+10i+{0,2,5}, y = 20 px, strengths 0.33/0.36/0.39. Q moves frame 0 impulses down 5 px. Black α=0.5 at (80,60), grey 0.5 at (85,60), sentinel red 5 at (100,70), T=(1,0) px, mask edge 64 px, weight 0.5. Fixed red codes at (25,24) allow ±8 (N2:74,137–139, `color/src/lib.rs:201–203`).

| Implementation | Case and observable |
|---|---|
| Pass-through, gain only, baked only, display clamp | C3 frame 4 red 0 → 188 codes. |
| Fixed 0.25 halo, first-plane replay, one-frame lag | C1 frame 4 red 137 → 188. No constant fits frames 3 and 4. |
| One-sided halo missing west tap | C3 frame 3 red 0 → 137. |
| Frame, strength or (placement,tick,strength) cache | H swap (21,20) red 0.293333 → 0. Missing fresh dispatch on hit. |
| Maximum excess, light rounded to hundredths | H initial (21,20) red 0.146667 or 0.29 → 0.293333. |
| Binary or double mask | C2 red 188 or 99 → 137. |
| Motion before clip effect | H dispatch (20,20) red 0.146667 → 5.146667. Motion after passes correctly. |
| Held EXR 0 or swap 0/2 with correct PTS | C3 frame 2 (98,14) green 0 → 188. |
| Strength-only guard, host rebuild | C4 accepts 3 for 5 → refuse. C5 changed digest → E8 digest. |
| Writer checks only output tick | **Passes** both C4 refusals and all valid handoffs. Inject old P₀ for Q at same tick. Accepts stale red 0.293333 at (22,20) → refuse. |
| Add 0.00002 red only on lit clear borders | **Passes** H and fixed FC cases. Move first cluster to x={0,2,5}. At (0,19) red 0.146687 → 0.146667. Unconditional border error fails H. |
| Correct through six impulses only | **Passes** in scope. Two impulses cannot realize both distances. Draw 3–6. |

**Paper · class a.** No b–e finding (`joins/README.md:18–22,40–42`, `kinds.md:377,1753`). Force saturation, lit borders and same-tick stale delivery. Fixed red scope is honest (W8:100–106, FC064:110). F2–F5 still require two moving sources, partial HDR extraction, white backing, cached versus forced CPU, retiming, proxy and failure routes and full installed replay (`roadmap.md:82–85,191–219`, W8:84–88).
