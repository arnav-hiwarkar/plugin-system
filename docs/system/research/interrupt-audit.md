# Can the host reclaim a runaway worker?

12 December 2026 · Independent review of [engine.md](../engine.md) at working blob `d9a633ac`.
This memo evaluates the proposal. No app or benchmark was run. The measurements below come from the existing study.

**Retire unguarded in-process Wasm.** Amend [D37 and the fast clause of D48](../decisions.md) and remove
`fast.park`, dual caches, parked-worker recovery and the guarded retry switch. Keep D48's five budgets and web
binding rule. Use one desktop Wasmtime configuration with Cranelift, SIMD, epochs and store limits. Keep
trusted host kernels for common work. Use the browser's own workers on web and reserve wasmi for replay.
Native code stays in a qualified, killable helper. No plugin or platform may opt out of interruption.

## Why the proposed stop fails

- **Scope drift.** Section 5.4 also grants fast execution to geometry and value processors. D37 and the
  compute chapter name only pixel tiles and offline audio.
- **The worker can outlive its task.** [POSIX memory protection](https://man7.org/linux/man-pages/man3/mprotect.3p.html)
  restricts page access. A register-only loop can continue indefinitely. Lowering priority still leaves a
  runnable thread with a live stack, store and memory charge. A digest policy cannot bound concurrent calls
  or distinct packages. Engine §11.2 waits for every scoped task. Returning early would require proof that
  no abandoned task retains borrowed state. Replacing the worker proves neither exit nor reclamation.
- **The watchdog lacks a handoff.** In §10.4 the worker can observe `Poisoned` before the watchdog finishes
  changing permissions. The protocol provides no acknowledgement before restoration, drop or address reuse.
  [The four Linux trials](engine-perf.md#83-stopping-a-stuck-call-on-the-fast-engine) timed a finite glow
  from the end of protection to return. They excluded the scheduling delay and protection call itself.
  Benchmark 8 explicitly accepts a surviving loop. Passing it would still leave this failure.
- **Epochs allow interruption, with qualifications.** [Wasmtime 51's contract](https://docs.rs/wasmtime/51.0.0/wasmtime/struct.Config.html#method.epoch_interruption)
  requires arming each store. Epochs and fuel cannot wake a blocked host import. A bulk copy checks once at
  entry. [The memory ceiling](../limits.md#4-memory) permits 4 GiB, so a tick interval alone cannot prove
  maximum stop latency. Bound each import separately, cap admitted bulk work for latency-sensitive paths,
  and reject stale results before publication. Require process isolation where forced exit is essential.

## Audio needs a separate clock

[D109](../decisions.md) and [the audio limits](../limits.md#12-audio) keep completed late output and meter it.
Sections 10.3 and 11.6 now reflect that rule. Use the device period even
for split blocks. The stop threshold is the greater of two device periods and 20 ms of **call-thread CPU
time**. A wall-clock epoch trap can fire while the thread has done almost no work. A worklet instruction
allowance also measures a different quantity.

Keep the per-call CPU baseline and a generation-tagged stop flag checked by the store at an epoch boundary.
Qualify the clock and trap path per platform, including real-time constraints. POSIX makes
[thread CPU clocks](https://man7.org/linux/man-pages/man3/pthread_getcpuclockid.3p.html) optional.
Offer offline processing only where the live contract cannot be met. Any alternative web stop policy needs
an explicit decision.

## Acceptance tests before advertising support

1. **Reclamation.** On Linux and Windows x86-64 and macOS arm64 with crash reporting enabled, saturate the
   pool with register-only loops, memory loops, growth, maximum admitted bulk copies and recursion. Repeat
   across digests. Include initialization, allocator and teardown calls. Race return with timeout and
   revocation. Require one terminal result per call, no published partial output, all scopes joined, zero
   leaked workers or leases, charges back to baseline and a successful unrelated call on the same pool.
2. **Cancellation.** Delay the ticker and withhold an app reply. Verify host wait expiry independently.
   Measure request to worker release separately from expiry to trap. Keep the 4K eight-worker cancellation
   target of p95 ≤10 ms. Under the revised [clock policy](../engine.md#103-the-clock-thread)
   distinguish CPU sampling from checking a stop already signalled. Measure detection within
   three delivered ticks of that signal in ordinary loops. Record actual unwind after the
   decision on the qualified workload. Record worst wall delay too. Apply cancellation grace separately.
3. **Audio.** At 48 kHz test 64 and 1,024 frames, including split callbacks. Inject preemption and three
   completed late blocks within one second. Preserve their exact outputs, meter overload and keep processing.
   Cross each CPU threshold in a running loop. Require a trap, dry signal or instrument silence, placement
   bypass and package shutdown on trap three. A missed helper slot substitutes once. Count zero allocations,
   locks or system calls on the audio thread, including failure.
4. **Speed.** [Study §2](engine-perf.md) reports guarded gain at 1.85× native, falling to 1.35× with eight
   pixels per iteration. Full-frame glow measured 1.02×. The original ratios use the baseline target.
   Repeat 31 or more interleaved release pairs against fully vectorized native code per target. Check output
   first, then apply [`bench.guarded`](../compute.md#14-performance-contract) to in-cache SIMD and
   the reference biquad. Check each whole workload against its own audio line.
   Include validation, copies, ticker contention and p99.9 callback latency in end-to-end results.
   Keep the faster target as an optimization goal. A cost overrun calls for a better kernel.
