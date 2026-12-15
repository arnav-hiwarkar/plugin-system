# PK-RASTER · Whole-image raster closing set

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-RASTER, file written 08:53 UTC, sha256 of the
> original `12f7f5dcfe60c31f…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 09:01 RV-PK-RASTER · w5/RV-PK-RASTER/RV-PK-RASTER-final.md · 5ccf0ba8b2f19b80 · READY FOR VOTE
> with three amendments the leads adopt in the vote (no r2): (1) freshness check in save.rs:265 encode and each file
> writer (PC batch_run.rs:518/519 writes after revoke; only check at :583); FC plugin frames take CPU route on direct
> RGBA8 export until qualified; (2) masked min/max only, drop sum/mean/moments/histogram; (3) define repeated tap vs
> shared work in limits.md; second two-colour PR051 case to catch FMA. 16/16 numbers, 58-row census reproduced.
> **Delivered, not accepted.** Votes are in the V records; findings in the [register](../../LIMITS.md).

15 December 2026 · PK-RASTER · gpt-6.2-sol Medium · EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb.
Source reading and arithmetic only; nothing built or run. Operating and register pin plugins-home 1ac31f9.
Input SHA-256 (the four assigned drafts and cases verified against snapshot manifest, crosswalks from fallback):
- PACKETS.md 0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445
- D45-global-raster.md c207f068acc723a76cf762e9fec0c3c6e8a90eacdc0dc8bac5460e891b39a368
- R45-global-raster-review.md 4d51b88d1daf4ac53db8ae290b5bbf6671402ffb122263ab2fb5340df4773091
- D41-host-operations.md f77654499519b2d4dec40f027150e41efff8107d6b5213f47940991b88017b04
- D14-gpu-memory.md 72346002f060e11d328eac715d5684d366eaff27a59854060ce2b52d43c96e56
- cases.tsv 2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23
- GAP1-capability-packages.md c3912eeaabfefd331ddc4876e5089dcb8a8154a46f1a93c644c5befc2a87e00e
- XAE.tsv 4aa570a4723f70d5fb96ae6de0ddc57e8ea63fa8d2411837d0cb8260b2dc35f9
- XPR.tsv 76aa80ae6a807cdf00732b805cad165f28f7842b961f28bc13fe3fb8ee529c5a
- XPS.tsv 0100f8b7f0e6e48133033746ff641dc1fe47970f16507678301ae678e92f9e13

## Disposition

Ready for a two-lead vote on the design delta. Keep closed typed host reductions, one named pull-push
candidate, existing explicit bounded probes and the fixed inclusive visit cap. Keep PR051 and PR041 GPU
delivery blocked pending their distinct evidence. PhotoCraft starts with proven leaf rasters and supported
native compositions of proved inputs. Refuse unsupported compound descendants before reading or writing.
Attach proof to the actual encoder or derived edit and check it again at publication.

The census uses the set of 300 case IDs, with 100 per editor (counts), verified against the second half of each
crosswalk. Rank-two primary blockers total 58 rows (4 EC, 5 FC, 49 PC; 32 gap and 26 native change). Target
and case keys are distinct. Direct reach estimate is three candidate rows, C PR061 and T/C PR051. Four more
(T/C PC025 and T/C PC113) require distinct noise/HDR profiles and corresponding stages and final sinks.
An eighth row, T T-PS-009, requires a separate masked spatial fit and a bounded deterministic solver.
All estimates are conditional. Delivery credit is zero. The 22 PC coordinate/extent and local candidates
identified separately by R45 need the full-resolution native adapter and independent references, not a
generic global reducer. Merge stress has zero crosswalk rows. PR033, PR101, PC059, PC101 and PC114 stay
outside the package.

Use M2's ID-level reach criteria in the register. The listed checks do not demonstrate multipass for
C PC012, PC037, PC045, PC047 or PC108, proxy/full tests independently govern T/C PC104, and C PC016
requires the same profile across bands. T/C PC026 requires recovery and application, with iteration open.
T/C PC110 checks protected cleanup and seams, with donor search open. T/C AE050 checks animated islands,
requiring schedule and connectivity cases beyond static PR051. Reconcile under L-050, and attach PC101/PC114
to L-033 (stale smart cache), L-054 (sink qualification) and L-061 (validity), with L-044 for peer readers of
saved composites. L-053 covers canonical equivalence, L-057 the precision-offer consequence. Register:
plugins-home/docs/system/plan/design/LIMITS.md:92 and plugins-home/docs/system/plan/design/LIMITS.md:117.

## Resource decision

Arithmetic below uses UHD 3840×2160 and 45 MP 9000×5000, P=16N bytes, M=4N bytes, N=width×height. New and live
columns count named payloads, before backend padding, unlisted state, transitive dependencies, converter
copies, history and retirement overlap. Graphics must bound these at actual admission. New allocation
ceiling defaults to 256 MiB, separate adapter and pool peak admission applies, and the per-placement
evaluation/sample device visit limit remains 268,435,456. Retiling, passes, reallocation and dispatch
boundaries can never reset visits. Count repeated shared taps, reuse backing only after the last fence,
and charge fresh allocations again after free. See plugins-home/docs/system/limits.md:111 and D41:133–151.

| Schedule, resident inputs unless named | Visit steps (arithmetic) | Total visits UHD / 45 MP | New MiB UHD / 45 MP | Peak MiB UHD / 45 MP | Host-route decision |
|---|---|---:|---:|---:|---|
| Global statistic | masked scan 2N, map N, check N | 33,177,600 / 180,000,000 | 126.566 / 686.649 | 284.770 / 1544.956 | UHD named defaults pass; 45 MP needs declaration and residency |
| PR051 pull-push | S push, 1 root, ≤5S pull, N check, S=sum(nonroot levels) | 74,650,207 / 405,006,391 | 210.941 / 1144.442 | 284.766 / 1544.952 | UHD named defaults pass; 45 MP fails visits |
| Exhaustive search | validate mask N, initialize N, ceil(N/100)(9+9N) score, N check | 6,191,762,052,096 / 182,250,139,050,000 | 126.563 / 686.646 | 284.766 / 1544.952 | Refuse both GPU cases |
| Aligned merge stress | 3N fuse, N check | 33,177,600 / 180,000,000 | 126.563 / 686.646 | 506.250 / 2746.582 | UHD named defaults pass; 45 MP needs larger declaration and residency. 45 MP cold route with 4N extra copy reads fails. |
| Row deflicker stress | 5N statistic, N apply, N check | 58,060,800 / 315,000,000 | 126.731 / 687.031 | 759.544 / 4120.258 | UHD named defaults pass; 45 MP fails visits |
| PR041 staged binary32 schedule | upload+preload+230N repeated taps+N output staging | 2,052,140,400 / 11,133,507,600 | 12.553 / 12.553 for one device slot | 771.94 / 4132.44 including host, one group's local scratch | Refuse both GPU cases under inclusive cap. D14's external-only arithmetic is counterfactual. |

PR051 cold adds N reads and P new before staging (UHD rises to 337.503 MiB new). Hold original and pushed
levels to their last reader. Push each level at ceil-halved dimensions. Retire a coarser filled and fine
push plane after their pull fence before scheduling further pulls in the named peak ledger. Finest pull
peaks at 16(2N+n1) bytes. Root divides by positive coverage or refuses. Pull uses globally phased bilinear
taps with edge clamps. Preserve original positive-alpha words through final sink, including partial alpha.
Exact binary32 order, no contraction and subnormal behavior require an oracle and actual adapter proof.
All named arrays in the statistic and row examples are under the default 64 MiB each. Whole guest loans
fail 64 MiB per span and 128 MiB aggregate defaults at both sizes; a separately qualified tile map has
≤2 MiB pixel loans live plus heap/staging, and 2P cumulative. CPU needs its own work, memory and deadline
admission. Merge and row stress remain budget examples. Before offering merge, pin alpha, exposure,
finite nonnegative weights and zero-sum refusal. For row deflicker define exact gain and empty-row refusal
and keep estimator exclusion independent of the correction domain. Graphics and FilmCraft adapter own P7.

## Edits for integration

- D04 §3/D28 §4 use the placement evaluation/sample as the cumulative boundary. Record each pass's stage,
  extent, precision, support, arithmetic, live and cumulative resources, transfers, fence/last use and
  exact result demand. Reject the whole offer if any required consumer has no qualified schedule.
- D04 Resolve and D41 bind the kind and version, stage, exact scope, colour domain and mask before reads.
  Use closed extrema first, with finite samples, binary training mask, canonical zero and empty refusal.
  A mean declaration can name source, luma selector, extent and mask in one line. Fix logical partition,
  sample order, merge and rounding for non-order-invariant float kinds. A custom fold would add metered
  guest calls and leases, accumulator schema, bounds/fuel and stable merge order. It supplies at most three
  further candidate rows (1 T-PS-009 and 2 T/C AE065), with solver or temporal coverage and native writer
  still needed. Native typed fit and occupied bounds can earn those same rows later with fewer author
  concepts. Neither fold supplies a repair, motion field or spatial pyramid.
- D07 §2 and §5/§7 keep training separate from frame evaluation. Bind profile revision and actual trained
  stage, five exact stage-matched pictures for PR041 and current work/deadline, including trim refusal.
  For PR033 a sealed solve record can select an authorized exact plate without probing. A bounded adaptive
  program permits at most two rounds and 16 B total reply per probe including token, across the existing
  anchor/visit limits. Seal all controlling observations and actual selected plate through writer handoff.
  Do not infer pixel-derived plate choice from equal histograms. Opposite checkerboards inside a common
  summary cell can share value, row and column summaries with opposite upper-left occlusion.
- D08 §§3,5,6 check demanded descendant closure before acquiring reference pixels, flattening or reducing.
  At the PC pin, the source cache returns on outer content/decode identity and the active linked watcher
  excludes embedded links. A child-only edit can leave all inherited cache inputs unchanged; recomposing
  stale pixels even on a miss cannot recover proof. Bind the actual occurrence, stage, dimensions, ordered
  content identities, leases and current authority. Check reference and dependent target for Match Color
  and Apply Image, and the source before a clipped Data Set can bake it. Gate the recorded Save snapshot
  when closed or another document is active, and the exact post-action active document otherwise. Bind
  validation to encoder, then check again at commit, including unique, nested and direct writes. Use
  private result and atomic visibility per affected operation. Keep frozen snapshot semantics separate
  from live source changes. Missing proof is a named refusal; a cancelled ticket can only retire.
- Exact and explicitly quantized sinks are separate profiles. All intermediates and mask/mix use the
  declared working float layout. Require a canonical exact round trip in the actual sink for float-exact,
  including any integer sink offered as representable. For explicitly quantized U8/U16 apply one final
  destination transform, check finite values, clamp and encode nearest ties up in binary64 from binary32,
  using floor((2^b−1)×clamp(v,0,1)+1/2). Pin the quantized profile separately from native binary32 legacy.
  The FC direct RGBA8 route returns before the regular float finishing path and needs its own evidence.
  See plugins-filmcraft/crates/export/src/pipeline.rs:288 and plugins-photocraft/crates/raster/src/lib.rs:489.

Native PC anchors: plugins-photocraft/crates/engine-core/src/link_watch.rs:49,
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:384,
plugins-photocraft/crates/engine-core/src/cmd/variables_cmds.rs:224,
plugins-photocraft/crates/engine-core/src/cmd/adjust_cmds.rs:1033,
plugins-photocraft/crates/engine-core/src/cmd/channel_cmds/calc.rs:47,
plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:516 and
plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:1394. The native paths are evidence for
where a bad result can escape, with no existing closure claim. PC engine owns the reference and both
encoding gates, kit owns the shared validity token, and actual sinks own visibility checks in P4/P5.
For EC's future AE065 extent, expression consumers already have their own cache at
plugins-effectcraft/crates/expr/src/sample.rs:65; use the common validity token at derived readers too.
The integrator owns L-050 update and independent review of the revised text before the first affected offer.

## Eight installed fixture groups

| Group | Input, oracle and wrong implementation to reject |
|---|---|
| Global masked statistic | Place the global maximum on a far tile and a larger maximum under zero training mask. With asymmetric tint, every tile uses the same range and tint survives. Retile and then revoke at publication. Reject local extrema, wrong mask or a fresh cached result after revoke. |
| PR041 motion and budget | D14:112–123 odd grid, tied shifts and asymmetric impulses. Check raw words, wrong decoded neighbor, textured training patch and a missing frame across trim. At UHD demand GPU sentinel and before-submit inclusive refusal. Reject separable approximations, tap undercharge and CPU substituted for GPU. |
| PR051 pass and parity | Odd 259×5 grid as arithmetic fixture input, sole donor (-2, 0.25, 3, alpha 0.5) on one side of a 256-pixel seam. All holes get exactly those RGB words and alpha one, donor retains its raw words. Add signed-zero donor preservation and multi-donor edge/seam oracle with shuffled scheduling and donorless refusal. Reject per-tile pyramid, overwriting partial-alpha donors and sampling tile-local edges. |
| PR033 outside package | Opposite checkerboards in one common summary cell, then revoke a contributing observation and remove winning anchor in separate arms. Select exact plate with explicit bounded observations; sealed solve needs zero probes. Refuse changed dependency with no alternate frame or stale plate. |
| PC101 outside package | Make a warm outer embed whose leaf changes to a different signal at the same size. Keep outer bytes equal. Exercise clipped replacement and both writer paths. Nested captured + flat active tests closed Save. Flat captured + same document changed to nested tests post-Save active. Exact destination sentinel stays unchanged on refusal. A flat control emits correct captured vs post-edit pixels respectively. |
| PC114 outside package | Same compound through named-layer and merged reference, cold and warm, and a failing dependent target with flat reference. Reference refusal keeps target and undo unchanged. A proved flat pair succeeds with correct selected output. Revoke after private work and before publication to isolate stale handoff. |
| Precision | Use two 0.4/D increments, true half and adjacent binary32 values, signed and over-range channels. Final-only integer emits 1 from the two increments; per-pass encodes return 0. A float-exact offer checks next-reader words or refuses. Native legacy U16 at f32(0.5/65535) can yield 1 where the named edition gives 0. |
| Merge/row stress | Distinct exposure labels/weights, missing sample and zero total weight; separate excluded stationary stripe and drifting row, with empty estimator row. Bind explicit oracle before offering. Reject repeated substitutes, estimator-mask leakage and local gain. |

## Vote sheet

| Decision | Chosen | Alternative | Installed editor deciding evidence |
|---|---|---|---|
| Reduction API | Closed typed reductions and independent named schedules | Author-defined tile fold | Retiled far masked statistic, stable tint and unchanged words under scheduling, with real consumption and measured cost |
| Spatial fit and crop | Consider later named typed operations with case-specific constraints | General fold for fixed accumulators | Masked world-coordinate slope and complete alpha outlier scan through actual native crop without exceeding temporal offer |
| PR051 | Named exact profile, qualify first at admitted resolution | Arbitrary pass graph or tile-local fill | Whole-grid odd resolution oracle, raw donor words, fence/peak trace and final-effect writer parity |
| PR041 cap | Inclusive fixed cap, refuse the shown UHD and 45 MP GPU schedules | Exclude shared taps or increase cap | Qualified changed lowering with exact search/gather sentinel and real ticket trace, including trim refusal |
| Adaptive plate | Sealed solve or existing explicit bounded observations | Implicit pixel discovery by reduction | Opposite-occlusion branch selects exact anchor, then stale observation prevents write |
| Compound freshness | Proof for demanded leaves, refuse unsupported descendants, guard actual consumers | Immediate recursive resolver | Flat success and warm nested refusal at both snapshots and derived reads, with cancellation after private encoding |
| Precision | Exact round trip for float-exact and separately named quantized edition | Implicit native conversion | Actual installed encoder and subsequent reader preserve admitted words or visibly refuse; deliberate U8/U16 matches pinned rule |
| Coverage | Credit zero delivered; publish 3 direct and 5 contingent candidates as scenarios | Credit all 58 primary-blocker rows | Independent installed successes through real sinks and negative controls for each advertised case |
