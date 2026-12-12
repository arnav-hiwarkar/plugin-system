# Video and animation checks

12 December 2026 · D131–133 · [Roadmap](../../roadmap.md) · [FilmCraft workflows](filmcraft-workflows.md) · [AniCraft workflows](anicraft-workflows.md)

These are checks on the design. The calculations below ran in memory. They do not dispatch a plugin.
The most useful negative controls distinguish results that look right on a symmetric dissolve, an
opaque image, a forward-only clip or a single instance.

## Source pins

Three independent Codex reviews started at plugins-home `a63652f`, one per host. The app commits
match [the baseline ledger](../../../redesign/BASELINES.md). I checked the resolved sources in
each Cargo.lock against local Git objects. Craft UI and each named format are 0.1.0, egui is 0.37.0
and wgpu is 30.0.1 in all three locks. egui commit and tree ids resolved in the local reference
checkout. The three manifest blobs were unavailable there offline. No new dependency resolution,
feature check or build is implied.

| App and commit | craft-libs for UI and native format | egui |
|---|---|---|
| [EffectCraft](../../apps/effectcraft.md) `c365cc90aa69966e73eee78e0e95263078dd5b40` | `842aedc3b7fdd1500d095ba4fd62a7b60e8b04da` | `b9770908e0f304896f9658d239a7b29cf8af1564` |
| [FilmCraft](../../apps/filmcraft.md) `05825bc05f5a007b2925fc7d830aa86eacabacdc` | `51ae85bca957f42456c7759bb5f61da2787aabb4` | `c4550042e06a4bb43b2c453464b21e247e295dff` |
| [AniCraft](../../apps/anicraft.md) `3466648aa8061c1be02d08f400b600b4163254fd` | `75cec4842c5d1793851ee6a6cfe0a3c855c8b15f` | `861d60a65c50850e995bbb3dcee7c1f3b06815f6` |

- EC lock lines 1463, 1897, 3161 and 9117. Lines 1872 and 1881 additionally resolve craft-time
  and craft-timeline at `33be35625e252cc4f06aa375b3b428521faea37d`. Do not infer a single source
  for the whole dependency graph. The EC reviewer checked 368 distinct line endpoints in 122
  explicitly rooted Rust paths including five archived paths. Use the builtin-only binding at
  `crates/effects/src/lib.rs:741,1310`, not the property constructor at :950.
- FC lock lines 1802, 2484, 2493, 2515, 3455 and 10382. The reviewer resolved 120 local paths
  and the pinned format source and matched all 20 priority command registrations. Media already
  lists audio streams. The adapter still needs stable stream ids across relink.
- AC lock lines 1528, 2007, 2646 and 7667. The reviewer checked 219 numeric endpoints across
  61 files and matched all 20 original priority commands. Sampled ease repair and the player's
  truncating action path make validation **before** native conversion essential.

Path checks establish existence. For behavior follow each host's §3–4 anchors. The pinned library
files `crates/{ecproj-format,fcproj-format,anicraft-format}/src/lib.rs` give schema 2 (:66),
21 migrations to schema 22 (:16–22) and base 3 (:20) respectively. AniCraft's app writer can
already emit 6. Prove the proposed 3, 23 plus folder layout 3, and 7 against every reader before
offering bindings. The [earlier measurements](../../../redesign/pair/experiments.md) exercised
two typed records only. The dock exercise used a different library revision.

## First effect

I grouped the 378 [raw timing rows](../../../redesign/pair/cost.tsv) by process and sequence,
checking one positive total per path. For 126 triples the mean of sorted paired ratios at positions
63 and 64 was 8.316572 for guest pixels/direct and 1.014686 for guest plan/direct. The file repeats
one digest per triple. It cannot independently prove output equality. These are warm, scalar,
fuel-metered **emission** measurements. The [guarded SIMD measurement](../../research/engine-perf.md)
uses another implementation. See [the proof order](../../roadmap.md#first-dependency-graph).

The two formulas in [compute](../../compute.md#the-archived-21) agree on the opaque red impulse
but can disagree twice on partial coverage. At an associated red value of 2 with alpha 0.5,
threshold 1, the reference excess is 1. Straight-channel thresholding and reassociation gives
1.5. Separately, a black neighbor of alpha 0.25 receiving 0.5 light must reach alpha 0.625.
Taking the maximum gives 0.5. Compare downstream over white as well as upstream.

I checked the union equation against `1−(1−a)(1−min(1,light))` to 1e−12. Vary neighbor alpha
in quarters, impulse red in {1,2,5,10}, impulse alpha in {¼,½,1}, strength in {0,½,1}, radius
one with one bright tap. All 180 matched. Substituting straight extraction and maximum alpha
changed light or coverage in 95. This is why the paired graph uses explicit channel arithmetic.

## Cuts and retime

- For durations 1 through 48, every integer sample including the endpoint and both orientations,
  I checked 2,448 evaluations of `A+(B−A)p²` on A=3 and B=7 against `3+4p²` forward and
  `3+4(2p−p²)` reversed to 1e−12. At halfway expect 4 and 6. A plain dissolve cannot detect a
  double reversal. For one frame at 24, 25, 30, 50, 60 and 120 fps, binary32 rounded the
  last native tick's progress to 1 in all six cases. Check the [D131 bound](../../compute.md#time-and-stages)
  and exact endpoint separately on CPU and shader. Repeat the [builder](motion-contract.md#building-one-effect)
  on the [frame-coded cut](../../apps/filmcraft.md#transition-admission-and-dispatch).
- For i=0…19 use source 3+i or 22−i with and without a hold at 17, anchored speed 0, ½, 1 or 2,
  and presentation ticks 3,4,8,11,17,19,22. The host clock can freeze even when the effect's speed
  parameter excludes zero. Of 320 requests, 60 fell beyond the last bracket. The other 260
  reconstructed the target exactly by cross multiplication. Ordinary floating interpolation differed
  from the exact timestamp twice. Never infer an exact media key from an interpolated value.
  At target 14 require 11 and 17 with weight ½. Removing authority over 17 must fail the mix.
  Keep the source sample and the step for [feedback](motion-contract.md#temporal-history) distinct.
- For EC evaluate one bound property on two occurrences at different stretches. At 150%, native tick
  1 → 1 → 0 on a round trip. Keep the original tick. Compare authored base, evaluated value, disabled
  plan, diagnostic and matching bake per occurrence. FC offers keys only. AC saves sampled values.

## Edits

I compared right-to-left extraction after merging touching or overlapping cuts with filtering each
original frame by membership. All 6,084 ordered pairs of nonempty integer spans on [0,12) agreed.
For 23 fps, `tick_of(1)` is 11,044,173,914 while the truncated duration is 11,044,173,913
(pinned craft-time `crates/time/src/lib.rs:370–395`). An inward start inside frame zero must use
the former. Repeat with duplicate words in two occurrences and [locked links](../../apps/filmcraft.md#two-sequences-and-a-reviewed-ripple).

For linked speed changes with old ends 10 and 12 and deltas −5 and −6, the largest signed delta is
−5. A sync-only clip starting at 11 shifts to 6 only when the first clip is primary. Reorder the
request without changing the primary. Reject out-of-scope displacement before showing details.
An untouched linked partner or an extra undo event fails the exercise.

## Animation

- For child lengths 1–12, every valid first frame, all three modes, each interior split k on
  [0,16) and every remaining frame i, compare `f(f(first,k),i−k)` with `f(first,i)` using
  [the native clock rules](../../apps/anicraft.md#timing-and-geometry). All 28,080 agreed.
  Copying the old first frame unchanged failed 11,961 comparisons. This covers plain graphics
  without overflow. It proves nothing about tween subdivision or movie clip continuity.
- I evaluated [ease_out_back](../../sdk.md#58-exprfunction-and-tablefunction) with 1.7 at all
  257 grid points. All passed the numeric and endpoint bounds. I reproduced the 1,838 versus
  1,837 sample boundary and the 120 centiseconds for a 60-frame sheet at 60 fps from
  [the pinned formulas](../../apps/anicraft.md#audio-and-playback).
- I permuted a valid delivery, its duplicate, restart, replacement delivery and another player's
  delivery. In all 120 orders, a generation-bound consume-once slot accepted the old result iff
  either copy preceded restart and the replacement iff it followed restart. This models admission
  only. Still test jumps back to the same key, distinct callbacks at the same tick, missed budgets,
  discarded sounds, input replay and portable publication in the [real player](../../apps/anicraft.md#test-movie).
