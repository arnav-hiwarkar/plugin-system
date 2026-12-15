# RV-CP1 · Independent review · 15 December 2026 · Archbox
**Revise with exact text.** Two blocking findings, three non-blocking. Accept the conditional byte arithmetic.
B1 blocks FP1 equivalence. B2 blocks speed qualification only. No installed performance evidence.
CP1-final.md SHA256 8bb15c31d545c1f378d6e8f778f339d399ecbc407983911b3e480c5980817f6d plus CP1-m1…m3.
FP1-first-working-path.md 24418803ccf476f3 and V07-first-picture-rulings.md 0391a0ff0e562739 verified.
EC 212e73e0a0af, FC 9a5b06ca4b9f, PC f488dbacd4bb. Repo-relative observations in RV-CP1-m1.md.
RV-CP1-m2.md reproduces every requested byte figure. RV-CP1-m3.md covers gate challenges.
All changes below are proposed for the integrator. No new author controls, permissions or guest work.

## B1 · Wrong picture at positive gain · P-016, L-053, L-057
CP1-final.md:27–34 vs FP1:47–65,94–100,141–144. At .5 on clear CP1 returns alpha .25 where FP1
requires .5. Even an exact native comparator can agree with a wrong shared recipe. Sigma also changes
the oracle. Direct full work goes from 73 to 145 terms per axis. Same two full planes, copies and
conversion counts. A materialized 256² tile with halo goes from 328²×16 to 400²×16 bytes.
Re-admit coefficient, repeated-read and scratch costs before timing. Kit and adapter owners replace L27–34.

> **Design schedule.** Static host graph, once per evaluation, zero guest calls. Use FP1 strength [0,1].
> Freeze signed crop and grid. Fetch full parent, area-reduce for half before testing straight Y709 ≥ .8
> at positive alpha. Use ordered binary32 separable Gaussian with clear exterior and full denominator.
> Full sigma/reach 24/72 stored px becomes 12/36 on the half grid. Match FP1:141–144 independently.
> Zero strength preserves exact original. Positive strength scales spread RGB only, retaining spread
> coverage for Halo. On clear, (.4,.4,.4,.5) at .5 yields (.2,.2,.2,.5). Keep output extent fixed.
> At full demand threshold into A, X into B, Y into A. Stream add and any admitted single linear mask
> mix into private finish. Verify store/reload. Budget the FP1 scan and charge every actual pass,
> staging allocation and retained result. Recheck admission for the larger reach.

## B2 · Timed work lacks independent proof · L-026, P6
CP1-final.md:131–155 and CP1-m3.md:11–45. Accept independent verifier, scalar oracle, same-recipe
control, separate parity capture and native/native noise arm. Unique submissions can reuse a cached
frame. A constant image can survive half-size processing. A profiler readback can fit inside +U.
Parity, latency and memory thresholds alone catch none reliably. QA adds after L136, governing m3 too.

> **Eligibility before thresholds.** For every timed pair independently join stimulus and expected key
> to observed parent occurrence, dimensions, grid, reduction, stage extents, cache decisions, producer
> completions, adoption where applicable and presented frame ID. Require matching full demand, factor 1,
> positive changed strength and fresh completed graph covering every interior once on both fresh arms.
> Split source hits/misses, result hits and PC ready reuse. Require zero new graph runs on ready PC Apply.
> Capture device copies, mappings, submits and waits below app instrumentation, including profiler work.
> Reconcile with the declared route through retirement. Any timed image readback, missing observation
> or route mismatch invalidates the run. In separate negative trials force a warm result under a new
> request ID, half-size processing upscaled to full and a profiler-only readback. Reject each even on
> a flat frame. Also require the FP1:121 checker on the separately labelled half route.

## N1 · Native control scope and small overcount · editor owners
CP1-final.md:38–45,53–60,67–75,95. EC pads and boxes, FC computes three scales, PC clamps a small
kernel and switches above radius 4 (PC crates/algo/src/separable.rs:24–29,83–97). Fair examples
of these branches only. FC crates/render/src/vfx.rs:462–476 skips encoding for alpha ≤1e−6.
Replace L95 “One encoded threshold calculation per native pixel removed.” with the next sentence.

> Removes one encoded threshold calculation per native pixel with alpha >1e−6.

Insert after L90 to prevent overgeneralizing the totals.

> These are selected copy families for these controls only. Require one non-interpolated FC frame and
> PC RGBA with populated shared tiles, content bounds equal to canvas and no selection. Count selective
> preservation separately. No total traffic, peak memory or matched-quality savings follow from these deltas.

## N2 · Carry the lead fixtures into the gate · L-046/O-012
CP1-final.md:9–12,43,73–85,106–107,142,165–167. No direct reversal of V07 in the selected rows.
The historical missing-input statement stands. “A profile race” underspecifies V07:14–18,22–25,28.
Adapter QA replaces L142, retaining the preceding sentence ending on L141.

> Carry FP1-G through P1 EC F4, P2 FC X14/F4, P4 PC F4/F9 and P5 F7. Include F6, wrong-key hits
> and cancellation. Recheck binding and rights at every transfer including warm hits and queued Apply.
> EC gamma change stales, unmatched 2.4 refuses. FC always fetches full parent before reduction.
> PC offers built-in sRGB RGB8 only. Refuse malformed tags or failed consumed profiles by name.
> Changing working RGB during queued Apply stales only the untagged twin. Replacing the consumed tag
> stales the tagged twin. Reject locked post-mask .001 over zero before rounding. Preserve hidden red
> 200 on stored zero→zero. Refusal or stale use publishes nothing and adds no history.

## N3 · Separate private proof and qualification · performance QA
CP1-final.md:129–155, CP1-m3.md:21–40. Per editor/route 20×400×2=16,000 warm requests and
200×2×2=800 cold launches before noise controls. Costly for iteration. No measured runtime.
Keep existing numerical ceilings. Insert before L143.

> First private picture requires admission, exact relevant parity, refusal, cancellation and stale-use
> checks. Run a small full/half witness first. Defer adoption, Undo and reopen to the writable route.
> Reserve the powered series, stress loops and advertised-device matrix for qualification.
> Predeclare sample order, presentation deadlines and finite drain timeout. Count late, dropped and
> missing presentations as misses. Never discard them as fast samples. Timeout before retirement fails.
> Apply p95 ends at first committed present, with adoption separately reported. Apply latency limits
> to simultaneous one-sided 95% upper bounds, including m3’s near-native stage p95. Keep unpowered
> tails unqualified. Freeze retained pools and history allowance before stress.

Next check for the lead is the revised oracle vector and three rejected shortcut traces before speed credit.
