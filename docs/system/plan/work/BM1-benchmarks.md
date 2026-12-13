# BM1 · When can a host replace its current path?

13 December 2026 · Design recommendation and audit of existing measurements

**No host is cleared for cutover.** The strongest candidate for the first comparison is a fused host recipe. It took 1.094× a direct full-frame native loop in B2. The tiled three-pass graph took 1.707×, guarded Wasm calls 1.839× and staged Wasm 2.544×. All four produced the same pixels in that experiment. Its glow preserved alpha. The first editor proof must change alpha, execute both entries independently and reach the actual writers.

Use **one paired user operation per claimed route**, with counters, faults and deadlines attached. Keep the small runtime probes for choosing implementations. They cannot certify an editor. The unit of decision is host × build × target × workflow × entry/slot × implementation × intent × sink. Never average across these cells. [Owner priorities](../../../goals.md) · [Rules 1–3 and 21](../../../../RULES.md) · [Roadmap](../../roadmap.md)

## Decision rule

1. **Correct and installed.** Require 100% of applicable positive, denial, recovery and deliberate failure cases to give their expected observations. Zero unexpected outcomes. Missing evidence leaves the cell open. A positive must fail when fed a no-op. Run headless and operator paths where required, using the installed release candidate, normal consent and the same package bytes.
2. **Complete and simple.** Before retiring an ingress, compare separate old and removal binaries for every trigger, capability, saved artifact, recovery path and author workflow. Require zero lost capabilities, zero surviving old plugin dispatches and one active system. Preserve ordinary native automation. Record author steps and host-specific code, enforce `adapter.lines` ≤2,500 handwritten non-test lines under the spine counting rule. Estimates do not settle this. Losing a capability such as an old network feature blocks equivalent retirement. It grants no new permission.
3. **Fast enough.** Apply H, then only the relevant rows below. Distinguish a working feature from permission to remove its predecessor. A failure blocks the affected claim and its dependent gates. A diagnostic miss alone calls for investigation. Never weaken validation, authority or deadlines to regain time.

[Roadmap:280–305,345–371](../../roadmap.md) requires independent review of the exact trees and a repeated failing control. [M1](M1-adoption.md) inventories replacement work. [Limits:284](../../limits.md) sets the size cap.

### Reading the tables

**measured-pass** and **measured-fail** describe the named experiment under its own scoring rule, including historical probes. **contradicted-by-design-doc** marks a proposed shortcut or older threshold incompatible with a controlling chapter. **guess** means no equivalent qualifying measurement, even when the design already specifies a number. A design default still binds an implementation claiming that profile. BM1 proposals below need adoption. They do not silently amend the design.

Use candidate/control time, lower is better. Unless specified, compare paired medians in **each** of three batches. Maxima and exact counts apply to every attempt. The native control implements the same work in the same app. Where absent, build a private direct implementation through the same adapter and sink. Without a matched control leave the ratio open. A disabled effect is a negative control.

## Benchmarks for the installed candidate

| ID | Measurement | Native control | Fixture and required observation | Metric and statistic | Threshold | Status | Source |
|---|---|---|---|---|---|---|---|
| H | Demand to usable result, separately cold, warm miss, verified hit and edit | Direct equivalent in that host, then separate old binary for retirement | Host cases below. Require full matched output, actual consumption and changed-input response | Median elapsed ratio for each case. Also p95 ratio for recurring interactive operations. Record worst, CPU and peak bytes | BM1 proposes ≤1.10× direct on each metric. For replacement also require a demonstrable win on the declared primary operation against the retired path, median <1.00× and absolute saving above noise in all batches, no confirmed secondary regression. If retiring the direct path itself the stricter test applies | guess | RULES:8–15, goals:46–52, roadmap:351–362. The 10% margin borrows sensitivity from compute:1645, which defines regression only |
| R | Change within one implementation | Previous accepted build of that path, same target | Repeat H with the same quality, witnesses, counters and conditions | Median paired ratios and differences, or separate p95s for tails | Flag only if >1.10× **and** increase > noise floor. 3/3 flags reject, 1–2 withhold, 0 shows no confirmed regression | guess | compute:1666–1701 |
| S | Activation, cache, instance and call | Matched native first useful tile for H. Absolute phase clocks for the engine | Frozen 1 MiB compile module plus small pointwise module. Authenticate exact bytes, reject tamper, check ABI, init, allocation, executed call count and first nonidentity tile | Median per phase, including authentication and binding for load. Record first validated result separately | Cold compile ≤1 s/decimal MB on 4 cores (1.048576 s for 1 MiB), authenticated load ≤1 ms if offered, small instance ready ≤50 µs, bare call ≤100 ns | guess | compute:1640, engine:659–662,2405–2408,2416, performance-review:184 |
| O | Project open and reuse | Same inert native project and evaluated host graph | 30 modules, 200 placements, 1080p serial and 20 chains of 10. Inert lookup to placeholders. Evaluate, repeat, edit #100, reopen. Verify every dependency and suffix against fresh execution | Median warm plugin work, max guest calls on open and simultaneous CPU calls | ≤50 ms, exactly 0 on open, ≤8 concurrent with 8 workers, lower under pressure. First and subsequent results also H | guess | compute:1563–1568,1641, performance-review:186 |
| C | Graph and guarded compute | Fused native frame and full-vector Rust per kernel | Coverage, dense plate, stitched 4K. Also 256² and 1080p gain, glow, blur, gather, LUT, power, noisy selects. Check every output, pass trace and seam against independent reference | Warm median plan time excluding probe execution, paired per-kernel and graph ratios | Plan ≤1 ms. BM1 carries G1 ≤1.30× fused for the glow graph. Guarded in-cache SIMD each ≤2×. Optimization goals only, SIMD median ≤1.15× and each ≤1.30×, comparable scalar SDK ≤1.50× | guess | compute:1619–1638, engine:2403–2404,2417, B2 G1 |
| D | Data movement, memory, cancellation | Same native producer, consumer and cancellation points | Dense 4K, 8 workers. Cancel at dispatch, inside call, staging, after submit and before publish. Include unrelated queued work and both register-only and memory-touching runaways | Exact copies and bytes, peak commitments, p95 cancel to last affected worker release, max delivered ticks to stop observation | Edge counts below, 0 warm fixed-size host allocations after preparation, 0 late publications, 0 unreleased charges after drain. ≤10 ms p95 CPU release, ≤3 delivered ticks in ordinary Wasm loops | guess | compute:1642–1651,1738–1744, engine:1417–1449,2410–2414 |
| U | User input to echo, correction and commit | Identical native panel with local echo | 240 drag samples in 1 s then release, 24 thumbnails plus export, 9 simultaneous swaps. Require exact final value, one terminal per admitted gesture, one edit and undo, correct focus and accessible state | Median frame cost ratio, p95 visible rendering, total service, echo and correction | ≤1.20×. At 60/120 Hz respectively ≤2/1 ms rendering and ≤4/2 ms total. Echo ≤1 frame and correction ≤2 frames. H times delivered action separately | guess | [ui:2287](../../ui.md), performance-review:126–143 |
| G | GPU pass and residency | Same trusted shader on same device | Halve R, G, B in order, alpha fixed. GPU input, CPU and GPU sinks, mixed and resident, up to 8K. Compare actual values and crossing ledger. Force late fence and device loss | Paired median checked pass including guards and validation. Separate cold compile, creation, draw and waits | ≤1.10×. 0 resident pixel readbacks. GPU→CPU→GPU has 2 logical crossings, 3 ending back on CPU. No successful lost-device output | guess | compute:1636,1705–1708,1729–1731,1741–1744 |
| W | Browser execution | Full-vector native on same physical machine | C through real Worker bridge. Verify results, ownership and lost-worker retirement. Force stale worker response | Median SIMD ratio per case. Record round trip and termination separately | ≤1.50×. Zero stale results or uncharged outstanding buffers | guess | compute:1639,1694–1695, engine:1442 |
| N | Native helper and inference when offered | Same body in process, or same model and precision in trusted runtime | Four 540-row 4K bands with independent snapshot. For inference, odd tiled versus full, ragged attention, masks and exact token IDs, each offered model/device | H plus helper p50/p99 exchange, model warm maximum per tile/token, cold load, peak bytes | Exact copy counts below and 0 isolation or agreement failures. No separate helper latency ceiling. Compare models at equal admitted memory, lowest worst warm cost then cold load | guess | [native:518–531](../../native.md), compute:1468–1484,1622–1623 |
| A | Audio processing and delivered cadence | Full-vector native DSP and actual host mixer | Stateful stereo biquad, events, device callback and relevant P cases below. Compare samples, offsets, tails and scheduled slots | Median guarded kernel ratio, cycle peak, p99, p99.9, max, misses | Biquad ≤1.50× at ≥64 frames. Zero unexpected misses, underruns, callback allocations, locks, imports or system calls. Apply P lines independently | guess | compute:1626,1638, engine:2386, limits:219–232 |
| T | Replay and history | Independently computed expected output and native history, same Wasm corpus across runtimes | 1,000 sequential states versus seek, reverse, eviction and restart. Shuffle 64–512 tiles and 1–16 workers, poison retained state and vary grants | Max differences and wrong settlements | 0 differing finite bytes on exact paths, 0 divergent discrete outcomes, 0 unauthorized state reuse. Audio and GPU rules below | guess | compute:1583–1588,1721–1728, engine:2151–2161,2391–2393 |

H is a proposed native comparison, because the chapters have **no general host slowdown allowance**. Predeclare the primary operation before seeing data. Use first usable presentation, verified destination close or adopted edit as appropriate. A no-regression result alone cannot demonstrate “faster”. A new capability without a predecessor can qualify against a private reference but earns no replacement claim.

### Host fixtures for H

Each row inherits H, R and the applicable absolute limits. Compare each named host with its own direct implementation, including native composition, save and reopen. These are first falsifiers. Repeat for every capability being retired. [Roadmap:102–193,219–278](../../roadmap.md) and [O1](O1-originals.md) describe the variants.

| Host | Timed native operation and independent check that must detect omission |
|---|---|
| EffectCraft, FilmCraft | Direct Rust Coverage v1 through the same layer, clip and adjustment writers. Use the decoded test below. Compare graph and custom SIMD separately. |
| WordCraft, DesignCraft | Native selected-paragraph scan through the same review and tracked edit. `été été` gives exactly one finding at UTF-8 [0,11) and deletion [5,11). Clipped “the the” in “the theater” gives none. Accept once, expire the sibling, undo, redo and reopen. Fail reflow after the first mutation with zero retained changes. DesignCraft also needs its native object through screen, still and PDF. |
| PhotoCraft, LightCraft | Invert and masked Smart Filter against the native stack, then calibrated scene-stage RAW against the native developer. Break one halo. Interrupt adoption and retry with exactly one delivered file and one import. |
| AniCraft, FigCraft | Native AC075 inbetweens and sibling exposure clock. Native layer output and exact offline vote tally in both merge orders. Change exposure or audience and refuse stale playback. |
| VectorCraft, MaterialCraft, TextureCraft | Native painted path and offset at two resolutions, seeded graph at two parent sizes, stitched stroke across unequal tiles and batch sizes. Check winding, branches and each changed pixel. Corrupt one branch or revoke on release. |
| SoundCraft, LoopCraft | Native keyed EQ at track, clip and master, then rack, patterns and mixer. Shift one sample, hold a note, revoke a stream and check tail alignment after bounce. LoopCraft source still needs verification. |
| GridCraft, DeckCraft, PdfCraft | Native statistic with exact spill and blocked spill, native slide revisit with no private notes, native bookmark write with signed bytes intact. Change source, visit or last child and reject stale or partial results. |
| MailCraft, NoteCraft, Craft Anything | Native local compose fix, synchronized body/ink edit, README check in desktop, headless and rebuild. Switch account, introduce a newer generation or omit a required check. Zero unintended sends, overwrites or approvals. |
| CADCraft, SolidCraft, StencilCraft | Native hatch plot and snap identity, exact gear topology after regeneration, nested paths and marks through sheet output. Invalidate a face or sheet and require zero dependent export or device handoff. |

Study-only rows require a writable target, verified baseline and real artifact before scoring. The text pair follows F5. A matching archive or two matching pass-throughs prove no cross-host behavior.

## What the measurements actually decide

Sources are the [W09 report](W09-runtime.md) and [TSV](W09-runtime.tsv), [B2 report](B2-runtime.md) and [TSV](B2-runtime.tsv), and [objections X3, X4, X10, X23, X30 and X41](../LEDGER.md). These shared-machine results screen choices. They lack quiet-runner calibration, production adapters and the complete guard and sink costs.

| ID | Measurement | Control | Fixture and correctness pair | Statistic and threshold | Observation | Status | Source |
|---|---|---|---|---|---|---|---|
| M1 | Replay metering cost | Epoch, same Wasmtime guest and native output | SIMD glow and box, LUT, biquad, branches. Match bytes and require fuel use | Median paired fuel/epoch ≤1.05× each | Worst 1.03568× glow | measured-pass | W09 M1, X4 |
| M2a | Serial fresh lifecycle | Native initial bytes and sum, 24 fps budget | 4 MiB guest, 135 interiors of 256² at 4K, first read. Check all returns and clean memory | 135 × median ≤5% of 41.7 ms = 2.085 ms | On demand 2.922 ms, 7.01% | measured-fail | W09 M2, X3 |
| M2b | Same with allocator pool | M2a | Same, new Store and instance each time | Same | 1.499 ms, 3.59% | measured-pass | W09 M2 |
| M2c | First touch | M2a | Dirty 1,023 pages, validated sums | Same | On demand 509.96%, pool 500.87% | measured-fail | W09 M2 |
| M3 | Staging | Same epoch kernel, native tile | Check all 1,183,744 input and 1,048,576 output bytes | Paired median (write + read)/kernel ≤25% | 24.116%, p10–p90 21.258–43.704%. 4/9 process medians failed. Share of total was 19.430% | measured-pass | W09 M3, pooled only |
| M4a | Interactive kernels | Same-source native | Resident 256² glow and 64-frame stereo biquad, matching outputs | Median epoch/native ≤2× and ≤1.5× | 1.212× and 1.492×. Biquad failed 2/9 processes | measured-pass | W09 M4, pooled only |
| M4b | Interpreter | Same native | Same guest and outputs | Same | wasmi 14.793× and 7.088×, with fuel 15.102× and 7.265× | measured-fail | W09 M4 |
| M5 | Plan overhead | Fused native output, invalid-plan controls | Fixed 3-node 1080p planning, reject bad edge, dimensions, budget and NaN | Median ≤2.085 ms in probe | 9.004 ns. Whole unfused graph 2.369× fused | measured-pass | W09 M5, planning only |
| G1a | Graph execution | Fused native full frame | All 2,073,600 pixels byte-equal. Radius-two seam mutant with halo one must differ | Paired median ≤1.30× | Full graph 2.389×, tiled 1.707×. Mutant changed 1,039 pixels | measured-fail | B2 G1, X23 |
| G1b | Fused tile loop | Same | Same full-frame check | Same | 1.094×. Direct hand-fused recipe only | measured-pass | B2 G1 |
| G1c | Custom alternative | Same | Same frame and check, prepacked source | Compare against G1’s 1.30× alternative screen | Calls 1.839×, with staging 2.544×. Neither measures the in-cache gate | measured-fail | B2 G1, BM1 comparison |
| G2a | Cold module compile | Fresh engine, native 17 kernels | 243,549 B resident guest, 27,657 B code. Execute all 17 after every load | p95 <150 ms | 38.557 ms, 123 compiles total, descriptive only | measured-pass | B2 G2 |
| G2b | Cached load subtotal | Same engine and authenticated in-memory artifact | 299,016 B. Check HMAC known answer, altered bytes/context and 17 outputs | Median ≤1 ms screen including authentication | 1.575 ms, p95 1.975 ms, deserialize alone 0.190 ms median | measured-fail | B2 G2 against compute:1640, different fixture |
| G3 | Guarded audio under sibling glow | Native stateful trace, 45,000 scheduled slots per minute | 3 × 60 s, 64 frames at 48 kHz. Check completed blocks and every scheduled slot | p99.9 <20 µs **and** max <100 µs, zero lost slots for delivery | p99 10.410 µs, p99.9 17.564 µs, max 2,870.101 µs. 1,269/135,000 skipped, 16 late completions, max release to completion 4,043.348 µs | measured-fail | B2 G3, W08:149, X41 |
| G4a | FP agreement | Two Wasmtime modes and wasmi, scalar and SIMD controls | 12 exports × 10⁶ lanes per engine per process, signed zero and special cases | 0 differences after projecting NaNs | 0. Raw NaN digests diverged on 12/12 operations | measured-pass | B2 G4, X10 |
| G4b | Canonicalization cost | Wasmtime off and native glow bytes | 256² resident tile, both modes match | Paired median on/off ≤1.05× | 2.266×, +126.6% | measured-fail | B2 G4 |
| G5a | Replay fuel | Fresh Store, native first-read and dirty sums | Fixed CoW, vary allocator, record instantiation and call | Max fuel spread 0 over 123 repetitions/configuration | 0 within setting. Calls cost 8 and 14,229 units | measured-pass | B2 G5, X4 |
| G5b | Replay across configurations | Same | Flip CoW alone with 64 KiB active segment | Same | Off adds 65,538 units at instantiation. First read total 65,546 versus 8 | measured-fail | B2 G5 |
| X30 | Frame identity | Changed-content miss | Store B at revision 7, query 8. Require no reuse on a changed dependency without proof | 0 unvalidated hits | Isolated EC key retrieved B, changing content missed. No app disclosure demonstrated | measured-fail | [K1:95–104](K1-permissions.md) |

[W08:146–150](W08-allocation.md) proposed different screens. The full AVX2 comparison (median ≤1.3× and p95 ≤1.5×), 10,000 archive-sized lifecycles (p95 <25 µs, RSS back within 5%, 1/64/512 live instances subject to admission), and archived Lumen compile p95 <150 ms remain **guess**. G1, M2 and G2 used different workloads. G3's p99 is descriptive. Its maximum also exceeds W08's explicit 300 µs failure line.

W09 checked the final block of 512 identical biquad calls and the final plan in a batch. Repeat with changing inputs, observable per-operation counts and a checked running result before crediting batched throughput. A shared-machine pass near a limit cannot outweigh a failing process in a qualifying series.

### Which written claims break?

Line numbers refer to the design chapters under `docs/system/`. [Performance review](../../research/performance-review.md) rechecks the [earlier engine study](../../research/engine-perf.md). Resource limits take precedence under [limits:6–11,322–324](../../limits.md). [Compute §14](../../compute.md) owns `bench.*`.

| File and lines | Disposition | Evidence and consequence |
|---|---|---|
| engine.md:613–616,643,659–662,745–751 | measured-fail against X3 | On-demand and a narrower grant imply fresh instances. M2a exceeds 5% before useful work. Even pooling fails dirty pages. Keep work coordinates inside identical authority only. A narrower grant still requires isolation. The 5% screen is separate from ≤50 µs small readiness. |
| research/engine-perf.md:910–914 and compute.md:1619,1635–1638 | measured-fail against X23 | “Host kernels 1.0×” cannot price a whole graph. M5 and G1 disprove parity for unfused passes. The design's 1.30× SIMD figure is an optimization goal. G1 supplies the distinct graph screen. Neither proves a 4K editor ratio. |
| engine.md:2413 and research/performance-review.md:16 | measured-fail | All 378 old 1 MiB finite scans exceeded the 100 µs diagnostic goal, medians 125.998, 117.107 and 130.031 µs. Measure fused validation with a bad final lane. Never drop the check. |
| research/engine-perf.md:922,953 versus compute.md:1640 and engine.md:2407 | contradicted-by-design-doc | Pricing mapped deserialization alone or adding digest cost outside 1 ms is obsolete. G2b already exceeds 1 ms before disk, key retrieval and binding. Pinned private snapshot still untested. G2a's 150 ms screen differs from the four-core compile target. |
| research/engine-perf.md:948,955,964 versus engine.md:613–623,1424–1444 and native.md:518–531 | contradicted-by-design-doc | An unguarded lane, memory-poison stop and unconditional zero helper copies cannot qualify the specified release path. Apply delivered ticks, real retirement and actual snapshot counts. |
| research/engine-perf.md:950,933 versus compute.md:1638 and limits.md:219–225 | contradicted-by-design-doc | A universal 1.5× synth line or 2 ms stop policy would misgrade current workloads. P9 uses 1.7×, CPU stop uses max(20 ms, 2 periods). G3 fails its own 100 µs maximum and cadence. No real device was tested. |
| engine.md:622–623,2048–2056,2151–2160 | guess for cross-target parity | G4 refutes raw NaN equality, which line 2159 already excludes. G5 refutes fuel portability across CoW. Pin CoW off and charge initialization for the X4 fuelled Wasmtime trial. Compare traps, exhaustion and migration to the independent evaluator. M4 does not disqualify offline wasmi. Keep ordinary desktop guards. |

Other [engine §17](../../engine.md) diagnostic medians remain guesses for production. Empty eligible import ≤50 ns with verified request count, idle local reply ≤5 µs or pump ≤1 display frame + 1 ms with correct ticket, guarded empty audio ≤150 ns with late disposition, and admitted sample staging ≤5% of 128/48,000 s (133⅓ µs) with exact page bytes. Check 100,000 warm audio blocks for zero allocations and refused growth. The historical 30 ns bare call, 4.8 ns import and 7.3 µs small no-op lack full production conditions. A forced empty-call benchmark needs an observed dispatch count and a separate nonempty result through that same binding.

## Rejection tests before any timing verdict

**Wrong result or skipped work.** For every timed success require a host-observed request, eligible dispatch or independently authorized hit, complete unique work coverage, actual downstream consumption, and an independent expected result. Validate production output inside the clock. Decode and compare independently after stopping it. A failure invalidates the entire scored case. Keep its raw row. Never divide by only successful calls. Inject passthrough, previous result, skipped final unit and duplicate work separately. If any faulty version passes a positive, reject the driver. For naturally inert paths such as open, check zero guest execution and follow with a changed, nonempty operation through the same binding.

**Writer discriminator.** [W10 §7](W10-base.md), [N2:72–143,159–179](N2-writer-path.md) and [roadmap:61–86](../../roadmap.md) define the gate sequence and commands. [Lead resolution](LEAD-base-resolution.md) supersedes the earlier metadata failures only. EC `c365cc90aa69` and FC `05825bc05f5a` resolved 1,398 and 1,502 packages under lock. Neither graph includes the kit. Fail Base on mismatched tree, lock, features, overridden dependency or wrong kit revision in a consumer. No writer run or staged proof driver follows from metadata.

1. At E0 and R save, close and reopen private native controls. EC Glow radius 8, intensity 0.5 then 1.0 through `render-frame` and `render`. FC Alpha Glow 8, brightness 64 then 128 through `render` and `export`. Require disabled < weak < strong halo on each decoded route with matching conversions. Reject stale files, wrong pixels, absent control or unavailable claimed device. These effects differ from Coverage. At A, after E0, D-read and R, establish the direct Rust Coverage control in both compositors.
2. E1–E3 require reproducible bytes, inert inspection, install off and independent guarded activation. E4–E6 compare separate graph and SIMD dispatch, two occurrences, edits, mask, undo and restored placement. At E7/E8 verify every EC sink and freeze the exact package. F0–F3 use it unchanged with fresh FC grants, flat and folder recovery, a clip before Motion and a masked adjustment above moving underlays with an untouched upper sentinel. F4/F5 require both export branches, full originals under proxies and clean-profile repeat. A missing required route blocks advancement.
3. At 128×96, 25 fps, linear Rec.709 D65 associated RGBA32F, zero outside, radius 1, threshold 1, drive strengths 0.25, 0.50, 0.25. Red 10 at (24,24) yields (10+s,0,0,1), neighbor (25,24) yields (s,0,0,s). The second neighbor with initial alpha 0.25 ends at 0.625 for s=0.50. Check moving frame markers and stable patch. Require three fresh EC EXRs, all nonnegative bridge samples within absolute 1e−5. Keep signed-plane checks before conversion.
4. Decode the closed FC `ap4h` MOV independently, six ordered timestamps i/25, matched color tags and zero audio tracks in this fixture. First three frames use baked EC EXRs, last three raw plus live FC. Calibrate against a same-codec reference. In **each** segment require ≤8 code error per sentinel channel, red high minus low ≥32, low minus freshly encoded bypass ≥100. Replace baked input then bypass live processing separately. Each must fail only its segment. A fast input clone gives a zero bypass difference. Check both caption states at the adjacent clear pixel within 8 codes and require the caption at its opaque pixel. Timed audio cases separately check one program track, interior cues and tail. These are N2 proposals, still **guess**.
5. Repeat on dense and seam fixtures at 1920×1080, 3840×2160 and 3841×2161, 64² and 256² interiors, bands, irregular crops and whole where admitted, 1, 2 and 4 workers, fusion on/off. Use [performance-review:167–188](../../research/performance-review.md) for seeded inputs. Exact CPU paths require finite byte equality. For tolerant GPU comparisons and float tensors require per-plane/frame or tensor max normalized error ≤0.001 and RMS ≤0.0001, including alpha, with error = abs(actual − reference)/max(1, abs(reference)). Exact IDs, topology, masks where discrete and offsets. Reject NaN/Inf before successful publication.

**Stale publication or leak.** Require all applicable [K1 T01–T22](K1-permissions.md) vectors and full permission negatives. Zero unknown routes, forbidden resolutions, reads, observable hidden changes, writes, prompts or commits. Test declarations, parameters, grants and scopes independently, including dev mode, file read versus write, substituted inputs and a disabled required sibling. This last control already failed in the [S2 stub challenge](S2-core-challenge.md) when the dependent staged a correct-looking pixel with its required sibling off (20 other tests passed). Observe service activity, guest-visible bytes and final side effects separately. Check revision, occurrence, digest and authority generation before reuse, fill and handoff. Warm 0.25, change only placement two to 0.50 and compare with cold. Revoke at unchanged revision after lookup, then regrant. Reject old insertions, deferred input clones, earlier planes, draft frames and late completions even with valid dispatch receipts.

Before durable handoff require unchanged old files and sidecars on failure. Revoke just after handoff and between moves, lose acknowledgement, interrupt and restart. Only the broker may reconcile the original set under the original object guards. Zero duplicate deliveries or overwrite of outside replacements. A marked fallback, explicit warning or expected refusal never earns a successful timing. Refuse old-reader loss, partial history, corrupt recovery or failure to restore the exact digest. See [roadmap:314–345](../../roadmap.md).

### Absolute boundaries attached to the same runs

The following are **guess** as performance budgets and enforceable as proposed conformance limits. Use the lower effective host/user ceiling, record admission and high water, and exercise just below, exactly at and one unit above each applicable bound. Refusal is correct only for the designated negative. A ratio cannot authorize excessive memory, a late reply or unbounded teardown.

- **Call envelope.** [Limits:46–95](../../limits.md) specifies default MiB and work/elapsed milliseconds. Preview 128 and 100/250, offline 128 and 5,000/15,000, command and ordinary provider 128 and 1,000/5,000, keystroke 128 and 20/50, view/tool 64 and 100/500, Job unit 256 and 30,000/60,000 with 600 s outer wall time, notify 32 and 50/250, check 32 and 250 each with 2,000 total per event. Charge from admission through validation with only authorized exclusions. No per-tile reset. At expiry close delivery. Test the one permitted offline doubling separately. Zero Processor imports. For keystroke after one read, a batch of 15 fits and 16 must perform zero service.
- **Capacity.** Desktop plugin pool defaults to RAM/4 clamped to 1–16 GiB, web ≤1 GiB including concurrent staging, streaming and retirement. Desktop stream pool defaults to RAM/4, both pools together ≤¾ RAM. Default span 64 MiB, declared whole-frame ≤1 GiB. GPU new allocations default 256 MiB per step, declared ≤2 GiB within half the adapter budget. Charge overlap and retained buffers. Use every applicable shape, count, output, shader, stream and framing row in [limits](../../limits.md) as parameterized boundary data. For example one tight 4K float frame is 132,710,400 bytes. Two exceed a 128 MiB instance before heap. Tile or obtain valid admission.
- **Copies.** Assert [engine:1424–1449](../../engine.md) per actual edge. Desktop direct producer or consumer and valid same-instance chain 0, separate cache, staging or instance edge 1 each, output clears 0. Web app↔guest 2 each way, same worker between instances 1, across workers 2. Add actual bridges. Four native bands cost 265,420,800 bytes for copied input and snapshot, 132,710,400 for direct input plus snapshot, 0 only with direct input and verified frozen consumption. Add 132,710,400 if assembled. Track transfer, pitch, initialization and validation separately. Too few copies without a proved route also fail.
- **Pressure and stop.** Share 4 ms UI service across all mounts and 2 ms default pump slice per frame, show loading by 250 ms, preserve built-in interaction. Test promotion every 500 ms through retries. On cancellation close publication immediately. Separate 1 ms epoch target, 100 ms cooperative return target and 500 ms escalation from D’s p95. Measure worst delay, last fence, teardown and refund. Require baseline workers and charges plus successful next work. Never count replacement workers as recovery. Non-live 3 consecutive budget overruns pause, 3 traps within 60 s or 8 per session suspend under defaults. [Limits:283,332–342,393–399](../../limits.md)

### Live audio has a separate veto

All lines below remain **guess** for a real device. Keep offline bounce separate. Apply [P1–P21](../../needs/audio-proof.md) to the offered workloads, including their full fixture variations. The reference line is p99.9 share of a 64-frame period at 48 kHz (1,333⅓ µs). Compare native and guest output sample by sample including a decaying tail. Same engine gives identical bits, different engines agree within −120 dBFS. Zero unexplained missing events, samples, voices or callbacks.

| Cases | Timing or capacity threshold | Work witness and rejection |
|---|---|---|
| P1–P3 | 64-event call ≤100 ns and 100 placements <1% of 32-frame period (6⅔ µs at 48 kHz). Strip ≤1.5× at ≥64, ≤1.75× at 32 and <2% on line. Silent cost within 5% with flags, 15% software flush | Count all calls and events. Check impulse response, compression and 60 s decay. A 100 ns call alone cannot clear the chain |
| P4–P8 | 8× saturation <10%, amp <15%, 3 s stereo convolution <25% and <10% at 512, spectral <15%, reverb <3%. Convolution and spectral max <2× median | Compare harmonics, response including last partition, stretch length, transform bins and reverb tail |
| P9–P11 | 16 voices <25% and ≤1.7×, wavetable <25% and <50% at 32 frames, 1,000-event run within 10%. 4,096 events per direction, 16-sample knots | Verify every note, exact step at 17 and ramp end at 190. Reject 4,097, release held notes with no partial batch |
| P12–P14 | 512 unity voices <20%. 1 MiB fill and 64 requests per block/placement. SSD 256 voices, 8,192 preload, 0 pending reads over 10 min. 5 GiB distinct-head case | Verify cursor and page bytes. Request 65 or reserve one byte short, preserve prior state. Force miss and check live fade versus offline wait |
| P15–P17 | Helper ready p99.9 ≤75% of period and 0 misses in 1 h at 64. Ten P9 helpers versus ten Wasm instances, 0 misses in 10 min | Impulse one block later. One substitute per injected miss. No late replay. Check split cycles and CPU stop independently |
| P18–P21 | 40 tracks × 3 effects, 4 instruments, 2 sends at 64 and 128 for 1 h. 0 underruns, p99.9 <50%, ≤1.5× host. Future web ≤1.5× desktop Wasm, metering <15%, 0 glitches in 10 min. Armed 1 GiB, 0 growth or faults for 10 min | Compare mixed stems and tails. Verify residency, cross-CPU bits and cross-engine agreement. Web live audio remains withheld |

Meter summed elapsed/period per placement per cycle, overload >1. Keep valid late output for an open slot. Trap at thread CPU ≥max(20 ms, 2 periods), including on return. One trap bypasses, third in session disables the plugin. Reject false stops from preemption. This runtime behavior cannot convert missed qualification deadlines into passes.

## Reusable measurement protocol

Follow [compute:1653–1701](../../compute.md) and [roadmap:280–305](../../roadmap.md). Use relation tests and exact counters on shared CI. Reserve timing decisions for isolated runners.

1. **Freeze the claim.** Name the case, oracle, negative controls, eligible path, baseline, primary metric, threshold and changed variable before running. Record clean source and tree IDs, locks, actual feature resolution, release flags, binary and package digests, fixtures, grants, path, engine settings, CPU features, target, device, display rate and sink. Use production batching, guards, validation, worker count and cache policy. Compare full-vector native on the same machine. Separate disabled, old, direct, plan, custom and shader series.
2. **Quiet the runner.** Record UTC, OS, CPU topology, governor, power/thermal state, load, free RAM, paging, I/O and competing work before and after each batch. Fix power, affinity and physical cores. Keep SMT siblings idle except in declared contention runs. No competing builds. Repeat pressure cases separately with identical background load. Reject drift, throttling or unplanned contention as inconclusive, retain the batch and repeat the complete comparison. Profile separately to locate the limiter and check elapsed against bandwidth, CPU and work counts.
3. **Calibrate A/A first.** Identical builds and schedule. Per metric use the larger of clock resolution and largest absolute batch difference as noise floor. Batch sub-resolution calls identically with observable work. If A/A exceeds the relative threshold, clocks or denominator are unresolved, or work differs, withhold timing. Do not subtract noise from hard deadlines.
4. **Run A/B.** Three independent process-pair batches alternating AB/BA on identical seeded inputs. Warm each with 8 unscored pairs then 32 scored pairs (minimum 31). Cold uses 32 fresh pairs per batch, empty specified caches and zero warm-ups. Record OS page-cache state. Keep first use separate. Use a persistent session for warm requests and fresh output directories for every attempt. Force changed-input misses apart from verified hits. For tails collect ≥400, 2,000 or 20,000 observations **per side per batch** for p95, p99 or p99.9 respectively. Repeat gestures to obtain enough corrections. For long tests complete the full duration on each side of all three batches, alternating first side.
5. **Score.** Preserve ordered rows, pair IDs, status, expected/actual units, independently computed digests, first mismatch, refusals, retries, faults, drops, peaks and teardown. Time request through actual presentation or completed destination including staging, scheduling, validation and final close. Split CPU, queue, dispatch, conversion, device and writer phases without summing concurrent medians. Report per-batch median of paired ratios and paired differences, ranges, p10–p90, nearest-rank tails per side with ratio and difference, maxima and misses. Average middle two for even medians. Apply each qualification ceiling in every batch. R alone uses the three-flag rule. No deleted outliers, extrapolated tail passes or replacement of a failed attempt by its retry.

### Replay the existing local probes

BM1 checked the retained source/binary manifests and matched both cached TSVs to the report copies. **No benchmark, build or app was rerun.** These are future Bash commands for the retained Linux binaries. They read the existing cache, create a fresh result root and direct each summarizer to its own new raw files. The B2 script resolves files relative to its own location. Running the original script beside old results would silently rescore those. For reconstruction and expected hashes use [W09 reproduction](W09-runtime.md#reproduction-and-artifact-identity) and [B2 reproduction](B2-runtime.md#reproduction-and-artifact-identity). The scratch binaries are local dependencies.

```bash
set -euo pipefail
mkdir -p "$HOME/.cache/bm1-1213"
run=$(mktemp -d "$HOME/.cache/bm1-1213/replay.XXXXXXXX")
export TMPDIR="$run"
w="$HOME/.cache/craft-plan/W09"
b="$HOME/.cache/craft-plan/B2"
mkdir -p "$run/W09" "$run/B2/final"
date -u
uname -srnm
uptime
nproc
lscpu
free -m
getconf PAGESIZE
cat /sys/devices/system/cpu/cpu6/{cpufreq/scaling_driver,cpufreq/scaling_governor,topology/thread_siblings_list}
(cd "$w" && sha256sum -c hashes)
(cd "$b" && sha256sum -c final/sources.sha256 && sha256sum -c final/binaries.sha256)
cd "$run/W09"
for pass in {1..9}
do
  timeout 880 taskset -c 6 "$w/target/release/w09" "$pass" >"run$pass.raw" 2>"run$pass.log"
done
"$w/summary" >W09-runtime.tsv 2>combined.log
cd "$run/B2"
cp "$b/summarize.py" .
for test in G1 G4 G5 G2 G3
do
  bin="$b/final/b2"
  prefix="final/${test,,}"
  if [ "$test" = G3 ]
  then
    bin="$b/b2-g3"
    prefix=g3
  fi
  for pass in 1 2 3
  do
    timeout 880 taskset -c 6 "$bin" "$test" "$pass" >"$prefix-$pass.raw" 2>"$prefix-$pass.log"
  done
done
python3 summarize.py >B2-runtime.tsv 2>summary.log
uptime
free -m
printf '%s\n' "$run"
```

W09 had 9 × 41 samples after 5 warm-ups, floor((n−1)p) quantiles. B2 had 3 × 41 short samples, five warm-ups for G1/G4, fresh engines for G2, fresh Stores for G5 and three one-minute G3 windows. B2 uses nearest rank. Both used logical CPU 6 on an i5-8350U with 7,784 MiB RAM and variable frequency. G3 loads sibling CPU 2 and monitors on CPU 0. Retain those schedules only for reproduction. The isolated K1 identity check is retained as `"$HOME/.cache/k1-1213/key_check"` without its scratch source. Re-extract the pinned implementation before treating it as reproducible evidence. The [older scalar commands](../../../redesign/pair/benchmark/REPRODUCE.md) and earlier engine comparison are historical controls. For the latter use `(cd "$HOME/.cache/craft-engine-perf-1212/bench" && timeout 880 taskset -c 2 target/release/engine-perf final)` with the retained guest artifacts. Do not pool these data with W09 or B2.

## Minimum evidence elsewhere

- **Installed editors first.** On a quiet build-capable runner, stage the real driver, fixture, CLI and installed artifacts. Run native Base/E0/R, D-read and A before spending time on full comparisons. Repeat on each offered target and host. This laptop supplied CPU components and locked metadata only.
- **GPU and OS.** Run software GPU correctness per change. For each offered hardware route run G and D plus actual writers on Linux x86-64 Vulkan, Windows x86-64 DX12 and macOS arm64 Metal nightly. Include GPU loss, guards, late fences, residency and CPU sink. On macOS exercise actual crash reporter, interruption, helper containment and exit. Repeat the CPU replay corpus on arm64 and x86-64. No hardware claim from software emulation.
- **Audio.** Use actual low-latency device callbacks, real-time priority, proven residency and thread clocks on two CPU families including one with 256-bit vectors. Run A under concurrent rendering and stream pressure for ≥10 minutes per side per batch unless longer specified. Use 48 kHz at 32/64/128/512 frames plus ragged 1–512, 96 kHz at 64 and 44.1 kHz at 128 unless overridden. Use a dedicated external soak runner for hour-long cases. A timerfd process cannot establish glitch-free playback.
- **Browser.** Run W on matching native hardware and each offered browser build, including foreground mobile separately. Repeat parity in Chromium, Firefox and WebKit where available, WebGPU or fragment-only as offered. Measure actual Worker transfer, round-trip clock resolution, termination, lost-worker accounting and offline reopen. P19/P21 need two browsers at actual audio quantum. No web live offer follows.

A skipped platform stays unqualified. Repeat affected consumers when any dependency, binding, package, policy, fixture or target changes.
