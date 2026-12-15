# R20 · Can every observation be captured? Review of saved-result reuse

> **Integrator note (Fable, 15 December 2026).** Task RD20 (Opus 5.5 High, Archbox), written 07:24 UTC. Completeness
> check of saved-result reuse in [D20](D20-saved-results.md): 38 channels by which a value reaches a guest, 21 missed
> by the schema. The census rests on design chapters and the old kit, because the kit snapshot has no guest interface.
> Checked on receipt: no private paths, line lengths, links. The author kept temporary copies of design chapters while
> reading and deleted them. D20 revision 2 is queued. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task RD20 · plugins-home `946c1c9` (D20 under review; D04 r2, D13a, D13b, D13c, D19, D21,
LIMITS L-031, sdk.md), EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`, kit
`7c9c70be34e1` (new) and `68bd8c3e27f5` (old, read with `git --no-lazy-fetch show` only), private drafts D22 and
R03. Independent review, not a lead position; source reading and arithmetic only. Nothing was built or run.

Labels: **O** observed in a document or source, **I** inference, **P** proposal. Every number is marked
(arithmetic) or (estimate). Short forms used in tables and lists, expanded exactly:

- `S:<n>` is `docs/system/sdk.md:<n>` at plugins-home `946c1c9`.
- `OK/<path>:<n>` is `plugins-craft-extensions@68bd8c3e27f5/crates/<path>:<n>` (old kit).
- `EC/<path>:<n>` is `plugins-effectcraft/<path>:<n>` at `212e73e0a0af`.

## 0. Answer in brief

- **D20's principle is right and its schema is not complete.** §4 says capture every eager and implicit input.
  But 21 of the 38 channels in the table below are misses. In 8, the host could re-read the value but the §5
  `Query` enum and the §6 budget leave it out. In 13, the value cannot be re-evaluated without the guest or the
  original machine. The schema names 4 of those 13.
- **The L-031 fixture would not catch these misses.** The cheapest selector-only verifier refuses the
  probe-picture edit and accepts the unchanged document. It also accepts a trimmed layer whose fade-out depends on
  the layer span.
- **Capture is provable by construction for one class.** The guest must get nothing except the messages the kit
  frames, and every guest-visible engine effect must be fixed. Then "every observation" is the ordered message
  transcript plus a profile, and a selector per field only has to rebuild those messages. §4 below defines three
  classes and their restrictions.
- **Cost.** D20's 384 B/frame and 6.59 MiB are correct (arithmetic). With every missing channel added, the example
  needs 528 B/frame, 9.06 MiB for ten minutes at 30 fps. With an answer digest per event it needs 1,168 B/frame,
  20.05 MiB (arithmetic). Bytes do not decide this. Verification work does (§6).
- **Verdict:** principle accepted. §2, §4, §5, §6 and §8 need revision. Final delivery with the guest missing
  stays **blocked**, as D20 itself says. The rule I would adopt is in §7.

## 1. Inputs and one finding about the kit

**O.** All pins match the brief: plugins-effectcraft `212e73e0a0af`, plugins-filmcraft `9a5b06ca4b9f`,
plugins-photocraft `f488dbacd4bb`, plugins-craft-extensions `7c9c70be34e1`. The old kit commit `68bd8c3e27f5`
and plugins-home `946c1c9` resolve as commits. The design docs were read by commit only.

**O. The new kit has no guest interface.** At `7c9c70be34e1` the kit has two crates (`ext-core`, `ext-store`).
It has no host call, no wire type and no import list. A plug-in package states only
`compat.interface: Option<u32>` (`plugins-craft-extensions/crates/ext-core/src/manifest.rs:62`). Its
`permissions` must be empty (`plugins-craft-extensions/crates/ext-core/src/manifest.rs:93,174`). So the census
below rests on the SDK chapter, D04, D13b and the old kit. No interface that would carry the missing channels has
been frozen yet. **I.** That makes this the cheapest moment to close them.

**O. The old kit had one import, multiplexed.** `craft.host_call` is linked at
`OK/plugin-host/src/runtime/wasm.rs:169`. During a render it served layer reads, off-time params, locale, the
package cache, files, the clipboard, data, the scene and the cancelled flag
(`OK/plugin-host/src/runtime/serve.rs:327–469`). D13b keeps the same single import, with no WASI, no clock and
no randomness (D13b §6). S:1264 says processors make no host calls.

## 2. Channel census

Columns. **Sch:** does D20 §5 (`Query`, `Demand`, `StateSelector`, `ContextField` as exemplified) name a selector
for it? **Re:** can a host with the guest absent re-evaluate it on the current document and machine and get an
answer comparable to the capture? A "No" in either column is a miss (§3). Rows 1–30 are values the host delivers
or resolves. Rows 31–38 are channels of the engine or of session code. Old-kit paths below drop the
`plugin-host/src/runtime/` and `plugin-sdk/src/` prefixes where the file name is unique: `wasm.rs`, `serve.rs`
and `locale.rs` are under `OK/plugin-host/src/`, and `wire.rs` and `wire/context.rs` under `OK/plugin-sdk/src/`.

| # | Channel | Carrier | Sch | Re |
|---:|---|---|:-:|:-:|
| 1 | Declared pixel reads, region and halo | S:861 `Graph::read`; S:961 `KernelNode::input`; D13a | Yes | Yes |
| 2 | Reads at other times: `at`, `frame`, `around`, `anchor`, `atlas` | S:995–1000, S:1058–1062 | Yes | Yes |
| 3 | Params at the request time, one struct | S:833, S:968; `wire.rs:980` `RasterCx.params` | Yes | Yes |
| 4 | Params at other times | S:625; `serve.rs:464`; EC/crates/effects/src/plugin.rs:307 | Yes | Yes |
| 5 | Lane structure: `is_animated`, key times | S:627; EC/crates/effects/src/plugin.rs:309 | No | Yes |
| 6 | Expression values under EC's 5 s wall budget | EC/crates/expr/src/lib.rs:59,62–66 | Yes | No |
| 7 | Input metadata: bounds, grid, format, rate, `source_time` | S:849–853 | Yes | Yes |
| 8 | Other layers at a stage | S:1065 `layers.layer`; EC/crates/effects/src/plugin.rs:305 | Yes | Yes |
| 9 | Selection, mask, pre-effect source, id matte, aux planes | S:1066, S:1196–1200 | Yes | Yes |
| 10 | Sound of a bound input | S:1067 `sound.sound` | No | Yes |
| 11 | Time, frame index, frame rate | S:834 | Yes | Yes |
| 12 | Layer span, comp duration, shutter | `wire.rs:1004–1015` `TimeCx`; EC `plugin.rs:326`; S:1000 | No | Yes |
| 13 | Grid, scale, pixel aspect, request region | S:835–837 | Yes | Yes |
| 14 | Quality, delivered layout | S:838, S:840 | Yes | Yes |
| 15 | Working-space scalars: primaries, transfer, HDR white | `wire/context.rs:16–21` | No | Yes |
| 16 | Seed and counter-based rng streams | S:839, S:970 | Yes | Yes |
| 17 | Placement data, `data_state`, blobs | S:842, S:868 | Yes | Yes |
| 18 | Derived records (D22) read as inputs | D22 §4.1 `RecordStamp.settings` | Yes | No |
| 19 | Feedback history and arrays | S:1063–1064 | Yes | Yes |
| 20 | File-parameter content: `cx.file`, `decode_image` | S:561, S:843 | No | Yes |
| 21 | Fonts behind a `Font` param and the `shape` service | S:555, S:3461, S:3527 | No | Yes |
| 22 | Package assets and models inside the package | D19 package identity; S:1069 | Yes | Yes |
| 23 | Model results inside the graph (`Op::Infer`) | S:1069; D13c lines 246–247 | Yes | No |
| 24 | Host offer: `app`, `slot`, `kind_version`, `has`, `limits` | S:371, S:845 | No | Yes |
| 25 | Entitlement: licence state, trial dates | S:844, S:4624–4627 | No | Yes |
| 26 | Host build, kernel, decoder and colour revisions | D20 §4; D19 identity | Yes | Yes |
| 27 | GPU route, adapter, driver | S:942–950, S:3543 | No | No |
| 28 | GPU readback of a package compute pass into `plan` | S:942 `device.readback` | No | No |
| 29 | Native probe answers | S:1117–1140 | Yes | Yes |
| 30 | Errors and absence returned to the guest | S:841, S:1058–1069; `serve.rs:216` free text | Yes | Yes |
| 31 | Tile rectangle, tile order, worker count | S:977, S:983; D04 admit "shrink tiles" | No | No |
| 32 | Residual instance memory; order and number of calls | S:1264; D13b §1.2; `wasm.rs:173–190,300` | No | No |
| 33 | `memory.grow` outcome under a shared pool | `wasm.rs:25,77–83` | No | No |
| 34 | Cancellation flag, deadline, epoch, fuel | S:973, S:4497; D13b §3 | No | No |
| 35 | NaN payloads, relaxed SIMD, CPU architecture | S:3543; `wasm.rs:131–136` | No | No |
| 36 | Wall clock, random, environment, locale in processors | D13b §6; S:1264; `serve.rs:447`; `locale.rs` | No | No |
| 37 | Session reads (clipboard, OCR, fonts, store) reaching renders as data | `serve.rs:425–469`; S:3516 | Yes | No |
| 38 | Package cache during render: `CacheGet`, `CachePut` | `serve.rs:380–399` | No | No |

Totals (arithmetic): 17 rows are Yes/Yes. 21 rows have at least one No: 8 are No/Yes, 4 are Yes/No and 9 are
No/No.

**Notes on the rows.**

- Row 3. D20 §4 says to record the whole struct when the guest gets the whole struct. S:833 does deliver
  `&E::Params`, so per-id `Param` selectors are enough only if every field is selected. D20 §6 budgets six
  control selectors. That is enough only for a six-field struct, or with one struct-wide selector.
- Row 6. EC stops an outermost evaluation after `MAX_TIME`, measured with `Instant::now`
  (EC/crates/expr/src/lib.rs:59,65). A value that timed out at capture can evaluate on a faster verifier, or the
  reverse. The re-evaluation is not a function of the document.
- Row 12. EC's shipping host already gives plug-ins the layer's span (EC/crates/effects/src/plugin.rs:326). The
  old kit sent `span` and `comp_duration` in every `TimeCx`. `Demand.time` is the local time, which a trim of the
  far end leaves unchanged.
- Row 18. A D22 record is `Valid` when its stamp matches. The stamp hashes only the *declared* result-affecting
  parameters (`settings`). An undeclared input of the producer Job leaves a stale record valid. D20 inherits that.
- Rows 27, 28, 31–36 and 38 have no host-side answer to compare. They are safe only if the capture profile makes
  them constant (§4). The new SDK already closes rows 36 and 38 on paper. The old kit shows they existed.
- Row 30. The old kit returned free text to the guest, for example "the render was called off". If error answers
  are recorded, they must be canonical codes, or every re-evaluation on another locale or build refuses.
- Row 32. EC's own host documents the practice: "Plug-ins that keep state between frames pool their native
  instances by it" (EC/crates/effects/src/plugin.rs:317–319). D13b §1.2 item 4 proposes a fresh instance per
  Call. But one Call carries a frame's whole tile list (D04 §4), so statics still cross tiles within a call.

## 3. Counterexamples for every miss, ranked by plausibility

Each item gives the plug-in, the change, the true current result and what D20 would deliver. **FA** is a stale
result delivered as current. **FR** is a refusal of a result that is still right. Rank 1 is the most plausible in
shipping products. **I:** the ranking is judged from what EC already offers and what effect vendors commonly ship.

1. **Row 20, file content.** A LUT loader with a `FileRef` param. The colourist overwrites `show.cube` in place,
   with the same name and size. The true result uses the new LUT. D20 compares the param value (the broker handle)
   and the pixel needs, which are unchanged, and delivers the old grade. **FA.**
2. **Row 12, layer span.** A "fade out over the last 30 frames" effect, or a typewriter that finishes at the layer
   end. The editor trims the layer's end from frame 1,000 to frame 920. Frame 900's local time, params and reads
   are unchanged, but the true frame 900 is now inside the fade. D20 delivers the unfaded frame. **FA.**
3. **Row 21, fonts.** A title generator with a `Font` param, shaped by the host's `shape` service. The project
   opens on a machine with a newer version of the font, or a substitute face. The true result has the new metrics
   or the substitute. D20 compares only the handle and delivers the old glyphs. **FA.**
4. **Row 25, entitlement.** A commercial effect that draws a watermark under `Entitlement::None`. It was rendered
   while licensed. The trial ends, or the project moves to an unlicensed machine. The true result is watermarked
   or refused. D20 delivers the clean frames. **FA**, and a licence bypass for the vendor.
5. **Row 10, sound.** An audio-reactive spectrum visualiser. The editor replaces the music bed on the bound input.
   The true bars change. The `Query` enum has no audio selector. D20 delivers the old bars. **FA.**
6. **Row 32, residual instance memory.** A port that caches its last LUT, or a running mean, in a static keyed by
   the EC-style instance key. The saved frames were rendered in scrub order. A fresh export order leaves different
   statics, so the true export differs. No selector sees memory. **FA**, and the "true" result depends on order.
7. **Row 18, record with an undeclared input.** A tracker Job whose solve depends on a search-area param it forgot
   to declare in `settings`. The artist widens the search area. The true track changes. The record stays `Valid`,
   so D20 accepts the stabilised frames. **FA.**
8. **Row 24, offer.** A plan picks a two-pass algorithm when `offer().limits()` allows a 1 GiB device array, and
   a one-pass approximation otherwise. The project moves to a laptop. The true result uses the approximation. D20
   has no offer selector, and its route check covers the host's choice, not the guest's. **FA.**
9. **Row 5, lane structure.** The plan uses `is_animated(RADIUS)` to choose a precomputed separable blur for a
   constant radius, as S:627 invites. The artist adds a second key with the same value. The true path changes, and
   so do the low bits. No `Param` value changed. **FA.** It also shows that D20's "unrelated key edit" arm is
   unrelated only when no guest asked about lane structure.
10. **Row 15, working-space scalar.** A tone mapper scales by the project's HDR reference white. The project's
    white changes from 100 to 203 nits with no change to any pixel source. The true result is darker. **FA**,
    unless a Need identity happens to include the colour pipeline digest. The scalar itself is not selected.
11. **Row 27, GPU device.** A shader-route glow rendered on GPU A is verified on GPU B. The true result differs
    within tolerance T. D20's `RouteProfile` names the route, not the device. D20 either accepts A's bytes as B's
    answer (**FA** at byte level) or refuses everything cross-device (**FR**). It does not say which.
12. **Row 28, GPU readback.** A particle plan reads back a package compute pass's live-particle count (64 KiB) to
    size the next pass. The source changes, so the count changes. D20 would refuse it as an "executable-only probe"
    (§8 Missing information). A verifier that hashes the saved answer and skips re-evaluation gives **FA**.
13. **Row 23, model results.** A segmentation matte from `Op::Infer` on a GPU. D13c lines 246–247 promise only
    same-machine tolerance. Verified on another device, the true matte differs. D20 refuses under "Hardware"
    (**FR**) only if the device was recorded. The device is not in the schema, so a naive verifier gives **FA**.
14. **Row 33, `memory.grow`.** A kernel uses `try_reserve` and falls back to a smaller radius when allocation
    fails. The old kit's pool was shared across instances (4 GiB, `wasm.rs:25`). At capture other placements were
    heavy, so the fallback ran. The true result now takes the full path. D20 accepts the degraded frames. **FA.**
15. **Row 31, tiling.** A grain kernel seeds `rng(stream)` from the tile origin, which S:983 forbids but nothing
    enforces. Admission later shrinks tiles under memory pressure (D04 §1). The true grain moves. D20 accepts. **FA.**
16. **Row 6, expression budget.** A param expression times out on a slow machine and evaluates on a fast one.
    Capture had the timeout fallback. The verifier evaluates it and refuses (**FR**). If both machines time out,
    the verifier accepts a value that a fast machine would not produce (**FA**).
17. **Row 37, session reads.** A Job writes placement data from OCR of a frame and the installed font list. The
    machine changes. The data bytes are unchanged, so the render observation is unchanged. Whether the data is
    still current is the Job's question, not D20's. **FA** only if the product promises freshness. D22 must own it.
18. **Row 34, cancellation.** One execution serves two tickets (D04 §1). The first ticket cancels. If
    `cancelled()` is per ticket, the kernel returns a partly filled tile with `Ok`, and the second ticket publishes
    and saves it. D20 later accepts the saved partial frame. **FA.** Closed if `cancelled()` means "no ticket
    remains".
19. **Row 35, NaN payload.** A noise kernel hashes `x.to_bits()` where `x` can be `0/0`. NaN payload bits are
    unspecified (S:3543). The old engine set deterministic relaxed SIMD (`wasm.rs:135`) but no NaN
    canonicalisation. Captured on x86, verified on ARM. The true noise differs. **FA.**
20. **Row 36, ambient values.** Closed in processors on paper. With the old `Locale` host call (`serve.rs:447`), a
    caption burner picked number formats by locale, and a locale change would be **FA**. Keep it closed, and make
    the runner trap on any host call in plan and run.
21. **Row 38, package cache.** Closed in processors on paper (S §8.5: "A Processor has no settings call and no
    store"). The old kit served `CacheGet` during a render, so a memoised probe result could outlive its inputs
    (**FA**). Keep it closed.

## 4. Classes of plug-in

**I. The key observation.** A processor makes no host calls (S:1264), and the runner can enforce that by trapping
`craft.host_call` in plan and run. With a fresh instance per call, its whole observation is:

- (a) the bytes of every message the kit frames to it: plan requests with context and probe answers, run headers,
  args and tile lists, and lent pixel regions;
- (b) the module and its initial state, fixed by the package pin;
- (c) the engine's guest-visible effects: `memory.grow` results, NaN bits, traps and the cancel flag.

Capture of (a) is a single choke point in the kit's framing code. The host can therefore *prove* completeness by
construction instead of by census. Selectors are needed only to *rebuild* each message on the current document.
Lent pixels are bound by D21 `SampleId`, not hashed, because hashing them is unaffordable (§6).

**Class A · closed and static.**

- *Members.* Static port reads (R03 §4.5), host-kernel graphs or Wasm kernels on the E profile. No probes, no
  `Temporal` beyond port-declared bases, no `layers`, `sound`, `file`, `Font` or `offer` reads.
- *Why provable.* The transcript (a) is a function of listed host data, and (b) and (c) are fixed by the profile.
- *Restrictions.* R1–R6 below.

**Class B · closed and dynamic.**

- *Members.* Class A plus native probes (two rounds), off-time params, other layers, sound, files, fonts,
  placement data, D22 records, seeded rng and rooted feedback.
- *Why provable.* As class A, with a typed regenerator for every message field, including rows 5, 10, 12, 15, 20,
  21, 24 and 25.
- *Restrictions.* R1–R10.

**Class C · not provable.**

- *Members.* A GPU readback into plan (row 28). Guest decisions fed by T-route or model values (rows 23, 27).
  Unrooted feedback. `Nested::Own` children of a missing package that are not captured. Any session-produced
  result judged on freshness (row 37). Expression values that hit a wall budget (row 6).
- *Why not.* Some observation has no host-side regenerator, or the request has no unique true answer.
- *Route.* Only a native Bake or Freeze (D20 §8).

**Restrictions (P).** Each one moves a plug-in up a class. The cost to authors is given with it.

- **R1. No host call in processor phases.** The runner traps on `craft.host_call` during plan and run. Cost: none
  on paper, since S:1264 already says so. Ports of the old surface lose `ParamsAt`, `LayerAt` and `CacheGet` and
  must use declared reads.
- **R2. A fresh instance per call, and one tile per call or a proof of tile independence.** D13b's fresh instance
  per call is not enough while one call carries many tiles. The cheapest closure resets guest memory from the
  module image between tiles. Cost: D13b measured 21.6 µs per on-demand instance. At 30 fps × 8 workers that is
  30 × 8 × 21.6 µs = 5.18 ms of CPU per second of video (arithmetic on an estimated 8 workers). A reset per tile
  multiplies that by the tiles per call. Authors lose static caches and must put tables in plan `args` or
  placement data.
- **R3. A deterministic engine.** NaN canonicalisation on, deterministic relaxed SIMD (old `wasm.rs:135` already
  had it), no threads, and a fixed per-instance memory reservation granted at admission. Then `memory.grow`
  succeeds up to the declared maximum and never depends on a shared pool. Cost: some engine speed for NaN
  canonicalisation (unmeasured), and authors must declare peak memory.
- **R4. Tiling is a function of demand and profile, or invisible.** On a captured route, admission may change the
  tiling only by refusing, never by "shrink tiles". Alternatively the kit runs a conformance render at two tilings
  (`craft-ext test`) and records the pass. That is qualification, not proof. Cost: less admission flexibility.
- **R5. No fuel, deadline or clock in processors, and `cancelled()` true only when no ticket remains.** Cost: none
  for processors. Session code keeps `deadline()` and stays class C for freshness.
- **R6. Normalised host facts.** `offer()` shows a captured processor only the slot's declared fields, and the
  normalised offer is part of the transcript. `limits()` returns the slot's declared tiers, not the machine's.
  Cost: a plan cannot adapt to the device beyond its declared tiers.
- **R7. Native probes only.** A probe recipe is host operations over inputs. No package shader or kernel output
  feeds a later plan round on a captured route. Cost: particle and simulation plans that size work from a readback
  stay class C or bake.
- **R8. Entitlement is a captured field.** The licence state the plan saw is recorded and re-evaluated against the
  host snapshot at delivery. Cost: reuse refuses after a trial expires, which is an FR by design. Vendors get no
  bypass.
- **R9. Content identity for files, fonts and sound.** A `FileRef` answer is the file's content digest at use. A
  font answer is the resolved face's file digest. A sound answer is a D21-style decoded sample identity. Cost:
  hashing at capture and at verification (§6).
- **R10. Records carry a complete producer stamp.** D22's `settings` covers every param the producer Job reads,
  enforced as R1 is for the Job's processor parts. Otherwise records are class C for reuse.

## 5. Non-determinism, and consistency with D21

**I. Meaning.** Let Ans(R, P) be the set of outputs that execution profile P may produce for sealed request R.

- **E profile.** Ans is a single value, except for NaN payloads, which R3 removes. "The saved result answers the
  request" then means two things. The transcript rebuilt on the current snapshot has the captured digest. The
  capture's profile is E-qualified on the current host build. Cross-machine reuse is then sound, because E
  promises equal bits across qualified machines (S:3543).
- **T profile (GPU, model).** Ans is a tolerance ball around a CPU reference only when no *discrete* guest
  decision depends on a T value. A threshold on a GPU-computed statistic can flip a branch and put the output far
  outside the ball. So a T capture qualifies only if every guest-observed value came from an E route. The output
  pixels may be T. The consumer must also accept a T contract. D20 §8 rightly calls tolerance-only delivery "a
  different promise", and that decision is still open.

**P. What the record must carry.**

```text
ExecutionProfile {
  hostBuild, kitBuild,
  engine: { wasmtime, nanMode, simdMode, memoryReservation },
  arch: ArchClass?,              // only while nanMode is not canonical
  route: E | T,
  device: { backend, adapter, driver }?,   // T only
  tolerance: ToleranceClass?,    // compute.agreement: 0.001 max, 0.0001 RMS
  tiling: TilingDescriptor, observedFromT: bool
}
```

Store it once per placement in the shared tables, with an 8 B index per row (§6).

**Consistency with D21: partly consistent, three gaps.**

1. **The same block.** D21 §3 "A4-O2 and loss" blocks dynamic rendition delivery pending D20. D21 asks for a
   validator that rebuilds "negative reads, probe choices, time mappings, quality, coverage and current
   authority". D20 matches that list. Neither names the channels of rows 5, 10, 12, 15, 20, 21, 24 or 25.
2. **Profile and device are missing from D20's record.** D21 binds `Route { hostBuild, path, device, … }` and
   `Seal.profile` to every receipt. D20's `SavedRenditionV2` stores no reference to the capture's `Seal` or
   `Route`. D21 says to "record a verified reuse as its own route", and its `Route` has `cacheSource: H?`. D20 must
   store `Ref<Seal>` and `Ref<Route>` of the capture, so the reuse receipt can name its source and device.
3. **Two records of the same facts.** D20's `Need` answers and D21's `Read { need, resolved, samples }` plus
   `Seal.probes` encode the same resolved inputs differently. **P.** Make the D20 proof a projection of the D21
   seal and actual reads, plus the fields D21 lacks: context, lane structure, entitlement, offer and profile. That
   keeps one source of truth. D21 notes hardware tests that allow sparse one-level YUV differences
   (`plugins-effectcraft/crates/gpu/src/yuv.rs:198`). D20's render equality is at the placement handoff, before that
   path. The two do not conflict as long as the reuse receipt is taken at the placement handoff.

## 6. Cost

**Arithmetic, D20's figure.** Row overhead 64 B, five 32 B need selectors, six 16 B control and metadata
selectors, and two 32 B probe references: 64 + 160 + 96 + 64 = 384 B/frame. 600 s × 30 fps = 18,000 rows.
384 × 18,000 = 6,912,000 B = 6.59 MiB. With 13 event digests: (384 + 416) × 18,000 = 14,400,000 B = 13.73 MiB.
Both match D20 §6.

**Arithmetic, every missing channel added.** Add a context-struct selector (span, comp duration, shutter, working
space) 16 B, a lane-structure selector 16 B, entitlement 16 B, the normalised offer 16 B, one file or LUT 16 B,
one font 16 B, a profile index 8 B, a tiling index 8 B, and one sound window 32 B. That is
16 × 6 + 8 × 2 + 32 = 144 B. D20's six 16 B controls are taken to include one struct-wide param selector (row 3),
so they stay as they are.

| Variant | B/frame | Ten minutes at 30 fps |
|---|---:|---:|
| D20 compact | 384 | 6,912,000 B = 6.59 MiB |
| D20 with 13 event digests | 800 | 14,400,000 B = 13.73 MiB |
| All channels, one root per row | 384 + 144 = 528 | 9,504,000 B = 9.06 MiB |
| All channels, 20 event digests (13 + 7; the indices are not events) | 528 + 640 = 1,168 | 21,024,000 B = 20.05 MiB |
| Add a feedback predecessor reference | +32 | +576,000 B = +0.55 MiB |
| Add `Ref<Seal>` and `Ref<Route>` indices (§5) | +16 | +288,000 B = +0.27 MiB |

All rows are arithmetic. The selector sizes are D20's own compact sizes, applied to the new channels.

**What verification must decode or re-render, per channel.** The bytes are small. The work is not.

- **Pixel needs (rows 1, 2, 8, 9).** Re-resolve them. With identity by provenance: one digest of the source file,
  the decoder pin, the stream index and the time map. Upstream processed peers need their own proof, recursively,
  or a re-render.
- **Pixel identity by content instead.** Decode and hash 18,004 distinct UHD RGBA16F frames × 66,355,200 B =
  1,194,659,020,800 B, about 1.09 TiB hashed (arithmetic, from D20's sliding window and D04's plane size).
- **Params, lanes and context (rows 3–5, 11–15).** Evaluate lanes and expressions at each sampled time. Cheap,
  unless an expression samples images (EC/crates/expr/src/sample.rs), which means rendering.
- **Probes (row 29).** Re-render the probed graph upstream and reduce it: two per frame in the example.
- **Files, fonts and package assets (rows 20–22).** Hash each file once per snapshot. Memoise by path, generation
  and size.
- **Sound (row 10).** Decode the audio window, or use provenance as for pixels.
- **Entitlement, offer, profile, tiling (rows 24–26, 31).** Compare constants. Verify the licence signature once.
- **Records (row 18).** Recompute the D22 fingerprints from host data. No decode.
- **Feedback (row 19).** Verify the chain from the origin. Frame t needs t predecessor rows. Memoised over a clip,
  that is N rows in total.
- **Rows 23, 27, 28 and class C.** Cannot be verified. Refuse.
- **Rows 32–36.** Nothing at verification. The profile enforces them at capture, and the verifier checks the
  profile flags.

## 7. Verdict per D20 section, the rule, and the cheapest wrong implementation

Each item gives the verdict, then the smallest deciding test.

- **§1 Decision and scope · accept.** Define "observation" as the message transcript of §4 here. *Test:* two
  captures of one request on one profile give equal transcript digests, and a span-only trim changes the digest.
- **§2 Plan classes · revise.** Add an eager-context class. Put instance discipline (R2, R3) into "Stateful".
  *Test:* a static-cache kernel rendered in scrub order and in export order gives different bytes, so capture must
  refuse it unless R2 holds.
- **§3 Candidates and failures · accept the analysis, revise (c)'s cost** to §6 here. *Test:* add the span-trim
  arm. Candidate (c) with the §5 schema as written accepts it, which is an FA.
- **§4 Soundness and minimality · revise.** The induction assumes a deterministic observable execution. Rows
  31–35 break that unless R2–R5 hold. The 2^(2^n−1) argument stands. *Test:* a memory-pressure fixture, the same
  request with other placements holding the pool. The bytes must be equal, or capture must refuse.
- **§5 Durable shape and verifier · revise.** Add `Context`, `Lanes`, `File`, `Font`, `Sound`, `Entitlement`,
  `Offer`, `Profile` and `Tiling` selectors, plus D21 `Ref<Seal>` and `Ref<Route>`. Derive the proof from the D21
  seal. *Test:* a schema round trip with each new selector, and refusal on a LUT overwritten in place.
- **§6 Costs and limits · revise** to 528 B/frame and 9.06 MiB, or 1,168 B/frame and 20.05 MiB. Keep D20's caps.
  *Test:* the arithmetic here, then a measurement on the §8 fixture.
- **§7 Native check points · accept as observation.** I spot-checked EC `crates/render/src/cache.rs:792`, FC
  `crates/engine/src/previews.rs:530` and PC `crates/doc/src/lib.rs:877`. All three match. *Test:* none needed
  for the decision.
- **§8 Experiment and refusal boundary · revise.** The arms test only the probe channel, and L-031's test inherits
  that. *Test:* add arms for a span trim, a file overwrite, a font substitution, a licence expiry, pooled-instance
  order and memory pressure. Each must refuse.
- **Delivery with the guest missing · blocked**, as D20 says, until class A passes the revised §8 on EC. *Test:*
  the first class A fixture passes every arm, including the new ones.

**The rule I would adopt (P, ten lines).**

1. Deliver a saved result with the guest missing only from a capture made under a closed profile: no host call
   in plan or run, a fresh instance per call with no state crossing tiles, a deterministic engine, a fixed memory
   reservation, and no guest-observed value from a GPU, model or package-code route.
2. The capture is one ordered digest per output sample over every message the kit framed to the guest. Each
   message field is bound to a host selector that rebuilds it. Pixel payloads are bound by D21 sample identity.
3. Verify by rebuilding every message from the current snapshot, on a host build the profile qualifies, and
   compare digests. Receipt the reuse as its own D21 route that names the capture's seal and route.
4. A field with no regenerator, a changed answer or an unqualified profile refuses. Bake or Freeze is the only
   other path. A refusal is never replaced by a substitute picture.

**The cheapest wrong implementation.** Hash only the selectors D20 §5 lists today (params by id, needs, probes,
seed, state) and trust pooled instances. It passes L-031's test as written: it refuses the probe-picture change
and accepts no change. It then delivers stale frames for a trimmed fade, an overwritten LUT, a substituted font or
an expired licence. A close second hashes the plan messages but not the run headers, so a kernel `args` value
computed from a field outside every selector escapes. **P.** Change L-031's test to "change only the layer's end,
or only a file's content: the reuse is refused".

## 8. What this review did not do

- I ran nothing and built nothing. The `MAX_TIME` and pool behaviours are read from source, not observed.
- I did not check D20 §7's native line references beyond the three spot checks.
- The new kit has no guest interface to check. Rows that cite the old kit show what a fuller surface carried. They
  do not show what the new one will carry.
- The plausibility ranking is my judgement of shipping products. It is not a survey.
- D22 and R03 are private, unreviewed drafts. I used D22's `RecordStamp` and R03's "answered for nodes and
  recipes". R03's claim holds for class A only. Static reads do not cover the context, lane, entitlement or
  engine channels.
