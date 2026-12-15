# RV2-CP1 · 15 December 2026 · Archbox
**REVISE · one residual in the private witness.** All figures reproduce. Design review only.
Verified SHA256 prefixes under CACHE, paths relative to w5 unless marked otherwise.
CP1-r2/CP1-r2-final.md ef57f9468c1a6596 (C), RV-CP1/RV-CP1-final.md 72f9b99c32fe2080 (RV),
CP1/CP1-final.md 8bb15c31d545c1f3 and ../cur/FP1-first-working-path-r2.md 542ab5d27049b966 (F).
C:4 explicitly cites earlier FP1 24418803ccf476f3. Its FP1 line references use that numbering.

## Review edits against RV, with candidate lines
- B1 applied literally C:15–23, costs C:25–47 replace CP1:27–34. No contrary gain or reach remains.
  C:115–122 is a separate box challenge. F:53–62,80–84 agree. Strength zero returns exact input,
  including hidden words. For 0<s≤1 use (sR,sG,sB,A) for spread before Halo. On clear at s=.5,
  (.4,.4,.4,.5) gives (.2,.2,.2,.5). Scaling alpha to .25 fails even if both arms agree.
- B2 applied literally C:130–139. No reversal. C:171–172 permits capture only in separate parity trials.
- N1 applied literally C:97–99,104. C:109–110 remains scoped to selected copies. No contradiction.
  Pin checks under crates/ confirm FC 9a5b06ca4b9f render/src/vfx.rs:462–476 skips alpha ≤1e−6,
  PC f488dbacd4bb algo/src/separable.rs:24–29,83–97 switches above 4, and EC 212e73e0a0af
  effects/src/misc.rs:284–295 keeps coverage in RGB mode. C:80 interrupts C:79,81 without changing meaning.
- N2 applied literally C:144–150. Binding, refusals and stale twins agree with F:97–99,114–119,145–169.
  Warm-hit checks apply where enabled. C:162 makes a warm handoff mandatory in A, addressed below.
- N3 applied literally C:152–159. C:164–172 retains qualification separately from private parity.
  C:161–162 adds obligations outside A despite the separation. See the single replacement below.

## Independent arithmetic for C:25–47
N=WH, 16 B per RGBA pixel. K=2r+1 per axis. Full σ24 r72 gives 145, half σ12 r36 gives 73
(old full also 73). Increase 145−73=72. Per build K exponentials and K ordered additions.
Weights 4×145=580 B, 4×73=292 B, Δ288 B. With denominator add 4 B → 584 and 296 B.
Binary32 left fold of expf(−i²/(2σ²)), i=−r…r, gives 60.00752258300781 full and 30.008975982666016 half.
Halo 16(256+2r)² gives 16×400²=2,560,000 B and 16×328²=1,721,344 B, Δ838,656 B.
Enumerated each axis and tile independently. Terms count RGBA per axis. All other result columns are bytes.
T(d)=Σ over 0≤i<d of min(d,i+r+1)−max(0,i−r). R=16[H T(W)+W T(H)] counts dense tap reads.
S=16(W+2r⌈W/256⌉)(H+2r⌈H/256⌉) counts materialized slots including exterior.
L(d)=Σ over tile starts i=0,256,…<d of min(d,i+256+r)−max(0,i−r). E=16[L(W)L(H)−WH].
E counts extra clipped input reads once per tile, excluding intermediate traffic. No DRAM inference.

| W×H / r | KN | scratch 32N | R | S | E |
|---|---:|---:|---:|---:|---:|
|1920×1080 / 36 old|151,372,800|66,355,200|4,779,993,600|57,507,840|16(2424×1368−2073600)=19,878,912|
|1920×1080 / 72|300,672,000|66,355,200|9,369,216,000|88,473,600|16(2928×1640−2073600)=43,653,120|
|960×540 / 36|37,843,200|16,588,800|1,179,014,400|15,095,808|16(1176×676−518400)=4,425,216|
|4000×3000 / 36 old|876,000,000|384,000,000|27,882,816,000|318,517,248|16(5080×3792−12000000)=116,213,760|
|4000×3000 / 72|1,740,000,000|384,000,000|55,091,328,000|476,884,992|16(6160×4584−12000000)=259,799,040|
|2000×1500 / 36|219,000,000|96,000,000|6,933,408,000|79,629,312|16(2504×1860−3000000)=26,519,040|

EC/PC sweeps 4+1+2=7 full, 7+1=8 half. FC 4+1=5 full, 5+1=6 half (F:83–84).
FC UHD half before finish/extras gives 16×3840×2160 + 3×16×1920×1080 + 4×74
=132,710,400 + 3×33,177,600 + 296 = 232,243,496 B.

## Gate verdict and exact residual
Accept P6 eligibility as specified, pending installed evidence (L-026). On identical flat output C:130–139
rejects a new ID with a warm result by absent fresh producer completion and cache decision, half upscaling
by reduction and stage extents despite final dimensions, and profiler-only readback by below-app tracing
through retirement. Missing evidence fails. Ready PC Apply consumes the same checked result once under
guard (C:90,134), with zero reruns. It earns no fresh evaluation credit. No speed claim follows.

R1 · Kit and adapter QA replace C:161–162 after “Half yields .5 before threshold and” at C:160.
F:6–9,70,145–147,174,208 fixes one partition and worker and excludes reusable Glow results from A.
Even a correct fresh-only host cannot vary workers in A. A warm upstream lookup may also be absent.
No author or permission change. Keep C:137–139 as forced negative trials for qualification.

> no bloom. Compare an impulse on clear at both demands against independent fixed-grid goldens with
> one worker and one partition. Check Halo and zero identity. Force budget and offer refusals, cancel
> before completion and invalidate a fresh checked result before preview handoff. Require zero handoffs
> on each closed exit. Guard any upstream hits. Require two splits and worker counts in C before variable
> scheduling. Test stale warm Glow transfers only if a future reuse route is proposed.
