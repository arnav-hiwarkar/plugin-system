# R38 · Review of the simple base

> **Integrator note (Fable, 15 December 2026).** Task R38 (Opus 5.5 Medium, Archbox), returned 08:01 UTC. Independent
> review of [D38](D38-simple-base.md). Of twelve removals: eight safe with a condition, two undecided (probe rounds,
> the native helper tier), two unsafe as written (the sink tag in place of the receipt graph; dropping the census). It
> traced 15 output routes. A single list of output routes is task SINK1. Checked on receipt: no private paths, line
> lengths, links. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task R38 · pins checked by command before reading: plugins-effectcraft `212e73e0a0af`,
plugins-filmcraft `9a5b06ca4b9f`, plugins-photocraft `f488dbacd4bb`, plugins-soundcraft `5497ed5a0b3b`, wordcraft
`26fd9123a6e3`, design branch `design/three-editor/medium-ed2af48` (resolves to `ed2af48d7617`) · Opus Medium
independent review; source reading and arithmetic only. I wrote no part of D38. Nothing was built or run. All
pins matched. Drafts under review are cited as `w4/<name>`; committed chapters by file and section.

Labels: **(count)** counted by me in the cited text or source, **(arith)** arithmetic on printed inputs,
**(est)** my estimate. Source lines were read at the pins with `grep -n`; a cited range is the code I read.

## 0. Answer

D38's author contract is a real improvement and most removals survive, but three are not safe as written, and
the first-plugin guide breaks the run's own rule on hidden passes and colour reinterpretation.

- **12 removals (count):** 0 safe without conditions, 8 safe with a stated condition, 2 undecided, 2 unsafe as
  written (the receipt graph replaced by a buffer tag, and the census as contract). Probe rounds and the native
  helper are the undecided ones.
- **The sink tag cannot see a producer that did not run.** Three native failure paths hand on the earlier
  buffer or skip the filter (EC `run_slot`, PC `apply_to_surface`, FC GPU fallback). A tag on that buffer is
  valid, so the sink accepts a picture that is missing the effect. A receipt graph would notice that the
  placement has no receipt.
- **The input digest is sound in principle.** Removing `plan` and probes makes most entries R20's class A, where
  a transcript digest is complete by construction. It still accepts stale results in 8 named cases and refuses
  valid ones in 7. Five of each close with stated digest rules.
- **Glow, as written, hides two passes and a transfer-function guess in EffectCraft.** An unmanaged comp is the
  default there. PhotoCraft adds a premultiply round trip on straight alpha. `inspect` shows a conversion only for
  PhotoCraft, and its cost line says "3 host operations" in all three editors.
- **The six ideas need a schedule.** A live insert fits only if Function gains R36's `Once | Armed` schedule.
  The protected text edit and the transition slot fit if Change and Hand-off are amended.

## 1. Removals, one row each

Strongest workflow: searched in `cases.tsv` (300 rows, count) and D17's 18, not only D38 §2.
Kinds of harm: **WP** wrong picture, **RF** refusal, **SL** slower or blocks playback, **AC** more access,
**UN** lost undo.

| # | Removal | Strongest workflow tried | What goes wrong | Verdict |
|---|---|---|---|---|
| 1 | Probe rounds | PC015 Portraiture (auto skin mask, then smoothing inside it); PR052 SmoothKit; PC4 | A region found from pixels, then a statistic inside it, needs a chained read. A declared statistic cannot chain. The choices are over-requesting (SL: 253.125 MiB of whole-frame copies, arith §4) or tile-grid statistics (WP: a box quantized to 256 px tiles unless declared) | **Undecided.** Test: D38 §9 item 6 on PC015 and on auto levels inside a selection. Compare bytes and output against a 3-round probe reference |
| 2 | `plan` as a step | AE004/PR033 Mocha: patch from distant clean frames; EC4 | Clean frames are picked from the track's Result data, so it is a value pick. D38 keeps a guest call before resolve only "for bodies that pick frames" | **Safe with condition:** the pick call may read State and Result data and keyed values, inside the declared window and the 4-anchor cap. A pick from pixel data falls under row 1 |
| 3 | Two of five time bases | EC4 clean plate at a keyed anchor; FC1 reversed trail | `SourceAt` merges D13a's SourceTime (bracketing) and Anchor (exact hit). R13a §"Bases" shows one undecorated `SourceAt(100)` cannot return both. An exact clean-plate port given a 5/12–7/12 blend is WP | **Safe with condition:** `SourceAt` ports declare `exact` or `bracket(interp)`, with no default (like edge) |
| 4 | Key model and binding grammar | FC6/PR063 third track drives a wipe; PR021 Motion Bro rebuilds after a trim; cross-editor paste (`w4/D27` §6) | Pasting an animated placement into another editor gives constants or refuses. FC6's third-track binding becomes "an input bound by a reference", and nothing says it survives reopen | **Safe with condition:** cross-editor paste refuses or bakes visibly, never pastes a constant. A by-reference input saves its referent and fails as Missing on reopen |
| 5 | Observation proof (→ input digest) | PR041/FC1 five-frame denoise; PC1 smart filter | See §2: 8 accept-stale and 7 refuse-valid cases | **Safe with condition:** the five digest rules of §2.3 |
| 6 | Receipt graph (→ tag at each sink) | FC5 highlight pass at the writer; EC/PC skip-on-failure | A tag proves who made a buffer, not that a required producer ran. Failure paths pass the earlier buffer (§3). Byte-typed hand-offs (FC `Vec<u8>`, EC disk `Frame8`, PC `SmartObject.cache`) carry no tag | **Unsafe as written.** Safe if the tag carries the expected-placement set and every failure path poisons (§3, change 1) |
| 7 | Census as contract (→ seam binding and bypass list) | PC File › Export As, Layer › Export As, Convert to Layers (R08b §0 item 3); FC warm previews | R08b found six routes the census missed. Two of them export pixels. A seam binding finds only routes that pass through the seam. A missed route exports unchecked pixels (WP) | **Unsafe now.** D38 itself defers it behind `w4/A6` V7 item 4. Keep the census until the PC Export-As and FC5 fixtures pass |
| 8 | Saved `LastIssue` | PC5 batch replay after reopen; H11's "viewer ready, export failed" | No wrong picture if every writer re-evaluates. After reopen, an export-only failure has no badge until export runs, and batch replay learns of it at the first file | **Safe with condition:** every writer and batch preflight re-evaluates each placement for its own route, and the badge is advisory only |
| 9 | Native helper tier | FC4 lazy multistream import (in D17's 18; D38 §1 H43 says "none of 18"); PR084 Influx; AE095 AfterCodecs | A decoder in guarded Wasm that runs below real time stops playback (SL) for an original container. R03 §2.10's "misses twice native" has no route | **Undecided.** Test: a UHD long-GOP decode in guarded Wasm against real time on a signed macOS build. FC4 stays Partial either way |
| 10 | Seven permission families | PC093–PC095 controllers (host-only), AE088 (blocked); assistant and checker commands (AE100 PreFlight) | Grades are unchanged. Risk: D38 merges "proposal" into Change (merge 7), so a checker that only proposes may need `Edit<..>` (AC) | **Safe with condition:** `Propose<T>` stays a capability distinct from `Edit<T>`, with review before commit |
| 11 | `Entry` trait, kinds, shapes | FC2 asymmetric A/V transition; a colour transform in FC clip, EC adjustment layer and PC adjustment layer | The signature `Image -> Image` does not say "pointwise", so slot rules cannot offer a colour-transform slot or fuse it. The transition's progress and reverse owner have no home. One algorithm becomes two entry ids | **Safe with condition:** the signature carries reach (0 = pointwise) and a two-input transition port with progress. Test D38 §9 item 10 |
| 12 | Runner first | FC1/§5.1 Smooth at UHD; PC4 | Custom kernels run interpreted in process on macOS. Smooth's 759.375 MiB per frame (arith, D04 §3) on an interpreter is very unlikely to play in real time (est) (SL) | **Safe with condition:** `inspect --cost` labels the kernel tier "not for playback", no grade credits a kernel route, and memory caps are enforced in process |

Verdict count (count): safe with condition 8 (rows 2, 3, 4, 5, 8, 10, 11, 12); undecided 2 (rows 1, 9); unsafe
as written 2 (rows 6, 7).

**Concrete attempts where I conclude "safe with condition".** Row 8: I traced PC5. The batch journal reruns
the command, so a stale badge cannot leak pixels. Row 10: of PC093–PC095 and AE088, none is graded above blocked
or host-only today (count, `cases.tsv`). Row 12: the shader route of Smooth costs 41,472,000 visits, under the
268,435,456 cap (arith, D38 §3.3), so the runner is needed only for speed.

## 2. Input digest against the observation proof

### 2.1 Where the digest accepts a stale result

D38 merge 1 hashes "every message the kit frames to the guest, with pixels bound by identity". It inherits R20
§7's rule 2 but not rule 1 (the closed profile). It also absorbs the cache key, the D22 stamp and the receipt
seal.

| # | Case (source) | Why the digest matches | Fix |
|---|---|---|---|
| S1 | Same-id reinstall (R08b §0 item 2, §3 walk 1) | Under the same id, B's messages equal A's. The digest misses the module unless the pin is the installed package's content digest. In D38's dev profile the pin is "development build", which follows each staged build | Hash the installed package content digest, also for dev builds |
| S2 | LUT file overwritten in place (R20 §3 item 1) | The file is bound by handle, and the handle is unchanged | Hash file content, or a host content id |
| S3 | Font substitution (R20 §3 item 3) | The font is a handle | Hash the face digest |
| S4 | Source replaced under the same descriptor (R22: `plugins-effectcraft/crates/engine/src/analysis/frames_key.rs:86`; EC camera tracker "equal signature can keep stale data") | Pixels are bound by identity (index revision, decoder ordinal), and identity survives an in-place replace | The identity must change when bytes change: file mtime plus size at the least, content hash in tests |
| S5 | Carried state or a pooled instance (R20 rows 32, 19; `plugins-effectcraft/crates/effects/src/plugin.rs:317-319` per R20) | Memory is not a message | A result from an entry with carried state is never reused from a digest |
| S6 | Tile order, `memory.grow`, NaN bits, cancel (R20 rows 31, 33–35) | These are engine channels, not messages | Adopt R20 rule 1 as written: fresh instance per call, fixed reservation, canonical NaN, `cancelled()` meaning "no ticket remains" |
| S7 | A Job record with an undeclared input (R20 row 18) | Jobs are session functions that read a snapshot through host calls. "Framed messages" names no rule for host-call answers | Frame each answer the Job receives into its Result-data digest |
| S8 | Two entries with different grants and the same digest (R22 §4.6 gate) | The grant is not a framed message | Put the grant generation in the lookup and deny the unbound entry on a hit |

### 2.2 Where the digest refuses a valid result

| # | Case (source) | Effect |
|---|---|---|
| R1 | An edit inside the window that the guest never read (D38 §2) | Accepted cost. It is rare for a median, which reads every tap |
| R2 | Unread context framed into every message: span, comp duration (R20 row 12) | A trim anywhere refuses every frame of every placement. Frame only declared context |
| R3 | Raw range or time-map in every chunk hash (R22 §4.4) | A trim with identical decoded samples refuses |
| R4 | Error text framed per locale (R20 row 30) | Refuses across locales. Use canonical codes |
| R5 | One grant generation per package | Granting the package's command refuses its pure effect. Scope generation per entry |
| R6 | Digest stored in params in PhotoCraft (R08b §0 item 1; `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:54`) | `filter_key` hashes all params, so writing the digest changes the key and nothing ever matches. Store it outside params |
| R7 | Placement id framed (R08b §6) | Duplicating a smart object refuses its filters. If ids are reused after undo, it is S-type instead. Do not frame the id unless the guest reads it |

R22's loss points (FC save `commands.rs:5797`, autosave `autosave.rs:706`, old flat decode
`format/src/lib.rs:101`, undo across install `engine/src/lib.rs:1560`, all `plugins-filmcraft/crates/`, cited
via R22 §"Survival") lose the record itself. A digest neither causes nor fixes that. A lost record must read as
Missing (a Job reruns), never as "no input, digest matches". This is a carrier condition on D38 merge 2.

### 2.3 Is "reuse gets narrower" acceptable?

- **Five-frame denoiser (Smooth, PR041).** Yes. It reads all five taps everywhere, so the proof could reuse
  nothing the digest refuses (R1 is empty for it, est). Moving the clip keeps identities. A trim changes the
  edge taps of the last two frames correctly. Neat Video's noise profile is State data in the digest. The
  condition is R2: the span must not be framed unless declared.
- **PhotoCraft smart filters.** Yes, with R6 and R7 fixed and S1 closed. Filters read the whole layer, so the
  proof's finer reuse rarely applies. The real costs are false refusals from R6 (every reuse) and R7 (each
  duplicate, possibly at 16384²). Equalize-style coverage dependence is already in native keys
  (`stack_cache.rs:56-57`) and goes into the digest as a declared mask input.
- **Five rules close S1–S3, S7 and S8 and R2–R6:** the package content digest, file and font content, declared
  context only, framed Job answers, and the grant per entry on lookup. S4–S6 need R20's closed profile and a
  native identity fix, and R7 needs a native id rule. I require all of them before amendment 4.

## 3. Sink tag against the receipt graph

The tag is checked where a buffer reaches a sink. It fails in two ways. (a) A required producer did not run,
the earlier buffer goes on, and its tag is valid. (b) The buffer crosses a byte-typed or persisted boundary and
loses the tag. (c) A route is not bound as a sink at all.

| # | Route | file:line | Way |
|---|---|---|---|
| 1 | EC effect slot on error returns `before` and clears the error | `plugins-effectcraft/crates/effects/src/plugin.rs:724-731` | a |
| 2 | EC disk layer cache: put and get of `Buf` by `u128` key | `plugins-effectcraft/crates/render/src/cache.rs:294`, `:338` | b |
| 3 | EC disk frame cache, `Frame8` bytes | `plugins-effectcraft/crates/render/src/disk_cache.rs:1308`, `:1361` | b |
| 4 | EC Save Frame As (gated by `refuse_export`) | `plugins-effectcraft/crates/engine/src/cmd/comp_more.rs:273-278` | c unless bound |
| 5 | FC direct RGBA8: GPU bytes, then `limit_rgba8`, returned as `Vec<u8>` | `plugins-filmcraft/crates/export/src/pipeline.rs:297-317` | b |
| 6 | FC GPU miss falls back to the CPU reference renderer | `plugins-filmcraft/crates/export/src/pipeline.rs:319` | a, if the two renderers differ in plugin support |
| 7 | FC preview segment frames from disk | `plugins-filmcraft/crates/engine/src/previews.rs:530` | b |
| 8 | FC Export Frame still writer | `plugins-filmcraft/crates/engine/src/keyboard.rs:624` | c |
| 9 | FC AAF/OMF video mixdown | `plugins-filmcraft/crates/engine/src/aaf_omf.rs:365` | c |
| 10 | PC smart-filter rerun returns `None` and the filter is skipped "as for other unknown filters" | `plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:164-169` | a |
| 11 | PC ORA solo layer and merged image over the cache | `plugins-photocraft/crates/io/src/ora.rs:592`, `:684` | b |
| 12 | PC thumbnail and 1024 composite at save | `plugins-photocraft/crates/io/src/lib.rs:1439`, `:1442` | b |
| 13 | PC PSD unmix of the cache | `plugins-photocraft/crates/io/src/psd_export.rs:1256` | b |
| 14 | PC `.pcraft` saves `SmartObject.cache` | `plugins-photocraft/crates/format/src/convert.rs:188` | b |
| 15 | PC Duplicate Layer › New Document, no edit commit | `plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs:649` | c |

**Count:** 15 routes (count). 3 are way (a), 8 are way (b), 4 are way (c). Way (a) is the structural one: no tag
design that marks only *poison* can catch it. The receipt graph catches it because a receipt is missing for an
expected placement. The smallest repair keeps D38's cheap check. The tag carries a digest of the
expected-placement set (placement id, pin, grant generation), the sink compares that with the document's set at
the snapshot, and routes 1, 6 and 10 become typed failures (D38 §7 item 10). Way (b) needs the tag stored beside
the persisted bytes and read back, or the persisted cache refused for final output. This is change 1 in §7.

## 4. Statistics input against probe rounds

**Workload:** auto levels inside a region, at UHD RGBA32F. Inputs: 3840 × 2160 = 8,294,400 px. Plane =
126.5625 MiB, f32 mask = 31.640625 MiB, region box = 25 % of the frame (est), 135 tiles of 256 px (arith, D04 §3).

**(A) The region is a given mask (selection).**

| | R: probe rounds | C: declared statistic |
|---|---|---|
| Host passes before run | 2: mask bounds; histogram inside bounds | 1: mask-weighted histogram, whole frame |
| Host bytes read | 31.640625 + 31.640625 = 63.28125 MiB (arith) | 126.5625 + 31.640625 = 158.203125 MiB (arith) |
| Guest calls | 3 plan rounds + W | W |
| Run, kernel route | 1 in + 1 out = 253.125 MiB copied (arith) | same |
| Run, shader route | 0 copies when resident | same |
| Check | 1 pass | 1 pass |
| Output | exact | exact **only if** the statistic takes a weight input |

C is acceptable here: one fewer pass and two fewer guest calls, at 2.5× the stat bytes (arith: 158.2 / 63.3).
Native PhotoCraft already weights Equalize by coverage
(`plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:281`).

**(B) The region is found from pixels.** Example: the box of pixels above the 95th luminance percentile, then a
histogram inside it (PC015, PC019, AE035 shape).

| | R: 3 probe rounds | C, over-request | C, whole-frame call |
|---|---|---|---|
| Host passes | 3: histogram, threshold box, histogram in box | 1: tile-grid histograms | 0 |
| Host bytes read | 126.5625 × 2 + 31.640625 = 284.765625 MiB (arith) | 126.5625 MiB | 0 |
| Answer to guest | about 4 KiB per round | 135 × 4,096 B = 540 KiB (arith) | none |
| Guest copies | none before run | none before run | 253.125 MiB of loans, above the 128 MiB default; needs `needs` |
| Output | exact | box quantized to 256 px tiles: up to 255 px wrong per side (arith); differs from the exact result | exact |

**Finding.** Case (B) is the deciding case D38 §9 item 6 asks for. C either changes the picture (tile-quantized)
or takes the whole-frame route at a stated cost. That is acceptable only if the tile approximation is a declared
statistic the author picks by name ("per-tile histogram"), never a silent stand-in. Content-aware fill search is
not a good test of either side: its patch search reads across the whole image in a data-dependent way, so both
designs use a whole-frame call or a Job (`plugins-photocraft/crates/engine-core/src/content_sampling.rs:17`).

## 5. Do the six ideas carry the three cases?

| Case | Fits Function, Inputs, Change, Job, Grant, Hand-off? | What is missing |
|---|---|---|
| Live audio insert (FC3, PR078, SoundCraft inserts per D36a §1) | **No, not without a schedule.** Function says "pure"; D38 §3.4 admits FC3 "loses its own first idea". Arming, reset on discontinuity, latency and tail fixed at prepare, never wait, and a declared dry fallback are in a table cell, not in an idea | R36's `schedule: Once | Armed` as an axis of Function, plus carried state. Otherwise it is a seventh idea in all but name |
| Protected text edit (D36b) | **Yes, with an amended Change.** Change commits "if its targets and grant still hold". D36b also needs a protection generation, tracking forced on under "trackedChanges", and a principal ("made by <plugin> for <user>") | Change states that the host may refuse inside the hand-off for document policy, as a terminal outcome (D37 clause 4) |
| Transition slot (FC2, FC6, PR021) | **Yes for video; no for the paired A/V cut.** Two media inputs plus progress fit Function and Inputs. FC2 needs audio and video published together or not at all, which is two consumers | Hand-off "to one consumer" becomes "to one consumer or one linked group, all or nothing" |

**Against D37's five clauses.** D38's six ideas are the author's view. D37's clauses are the host's guarantee,
and D38 §3.1 cites them but does not carry two of them. *Bound* survives only as "reserve" in a table.
*End once with one reason* is reduced to "a failure is an error, never pixels". Revision 3 needs both texts: six
author ideas, and the five clauses verbatim as the host contract. **Against R36.** D38 already has "one life
cycle" (three steps), "a result" (Function result vs Change, matching R36's Evaluation | Change) and "data
profiles" (named input profiles). It lacks the schedule. Adding `Once | Armed` costs Glow authors nothing, since
Once is the default and never written.

## 6. First-plugin recount

**Colour task (R03 (a), ten parameters), recounted under C.**

- Steps: install, new, dev, edit, enable (first dev run), pack, install file, enable = **8 (count)**. I agree,
  if two things hold. `inspect` must be optional (the guide lists it as step 3). The development profile must
  need no separate developer-mode switch (R03 row 14 bundled one).
- Concepts: package, id, parameters, units as types, profile, body form, body, fixture, enable, where it runs =
  **10 (count)**, against D38's 8.
  - *Units:* D38 §7 item 6 says they must stay explicit, so they are a concept.
  - *Body form:* D38 shows no colour body. Lift, gamma and gain over ten parameters are not among Glow's host
    operations. The author must pick host operations, a shader or a pointwise kernel. A kernel adds tile and
    reach, which gives 12 (count, D38 §5.1 method).

**Glow (D38 §4.1).** 13 non-blank lines and 4 typed (count). Both confirmed. What the count hides:

1. **Generated files: 6 (count).** One is `rust-toolchain.toml`, which can trigger a toolchain download on first
   build (a project learning, plugins-vectorcraft). The four template tests include goldens at two scales. The
   guide never says where the goldens come from. If the first run records them, they prove nothing.
2. **EffectCraft colour, silently reinterpreted.** EC's defaults are `linearize: false` with no working space
   (`plugins-effectcraft/crates/project/src/settings.rs:206-213`, defaults at `:258-259`).
   - `Image<LinearRgb>` therefore needs a decode and an encode by an assumed transfer function: two passes
     outside "3 host operations".
   - The glow then differs from a native glow in comp space.
   - `inspect` prints this conversion for PhotoCraft only.
3. **PhotoCraft alpha.** PC hands plugins straight alpha
   (`plugins-photocraft/crates/plugins/src/apply.rs:12-13`). The premultiplied profile adds a premultiply and an
   unpremultiply, two passes (count). `add_light` adds colour where alpha is 0, so the unpremultiply divides by
   zero or drops the halo. Nothing states which.
4. **Range.** `add_light(.., 1.0)` exceeds 1.0. On an 8-bit PC document the round trip clips it with no message.
5. **Edge and extent.** `blur` names no edge mode. The guide does not say whether the glow grows the layer
   bounds (EC pads layers, `plugin.rs:711-717`) or is clipped at them.
6. **Threshold meaning.** `highlights(0.8)` is in scene-linear units, so its look changes with HDR white. That
   is fine if stated, but the guide states none of items 2–6.

So the guide **fails the brief's rule** on hidden passes (items 2, 3) and silent colour or alpha
reinterpretation (items 2–4). Fix: `inspect --cost` prints the conversion passes per editor. EC on an unmanaged
comp refuses with a message, as PC does for CMYK, or names the assumed transfer function. The `blur` edge and the
alpha policy become visible defaults in `inspect`. Then 8 stays the Glow concept count. Colour plus alpha policy
is one concept, "profile", which is already counted.

## 7. Verdict per D38 section

| Section | Verdict | Exact change or what is missing |
|---|---|---|
| Answer | Revise | Narrow "no hard workflow changes grade" to the 18. Drop "costs no pass, copy or grant" (§6 items 2–3) |
| §1 Inventory | Revise | H43 "none of 18": FC4 needs a decoder route. Mark A19 "contested" in the table, not only in the text |
| §2 Removal trials | Revise | Add trials: skip-on-failure at the sink (§3 way a), propose vs edit, chained statistics (§4 B), cross-editor paste |
| §2 Merges 1, 4, 7 | Revise | 1: R20 rule 1 and the five digest rules of §2.3. 4: `SourceAt` exact or bracket. 7: keep `Propose` apart from `Edit` |
| §3.1 Clean sheet | Revise | Function gains `Once \| Armed` and opt-in carried state. Change gains a policy refusal in the hand-off. Hand-off allows a linked group. Add D37's five clauses as the host text |
| §3.2–3.3 | Revise | Add rows for profile conversion passes per editor and for the tag's expected-set check |
| §3.4 | Revise | FC4 differs in route under C (no native helper); say so |
| §3.5 Pick | Accept with conditions | C for the author contract, R's host rules kept, amendments 4, 7 and 8 held |
| §4 Guide | Revise | §6 items 1–6: conversions in `inspect` for each editor, EC unmanaged-comp message, edge and alpha visible, golden provenance |
| §5 Expert path | Revise | `frames` port declares exact or bracket. Smooth's kernel cost carries "not for playback" |
| §6 Diagnostics | Accept | Add mistake 11: "profile converts this document: 2 extra passes" |
| §7 Must not remove | Accept, extend | Add 15 "every required producer is present at the sink" and 16 "propose is not edit" |
| §8 Amendments | Revise 4 and 7; block 8 | 4 after the §2.3 rules. 7 after the expected-set tag and the 15-route fixture. 8 after R08b's six routes are bound |
| §9 Open questions | Accept | Add: §4 (B), the FC4 Wasm decode, and the 3-route skip fixture |

**Three changes required before D38 feeds revision 3.**

1. **Tag with an expected set, and keep the census until it passes.** The sink tag carries a digest of the
   placements expected to contribute, with their pins and grant generations. Native failure paths
   (`plugins-effectcraft/crates/effects/src/plugin.rs:728`,
   `plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:164-169`,
   `plugins-filmcraft/crates/export/src/pipeline.rs:319`) become typed failures. Persisted caches store the tag or
   are refused for final output. Census and receipts stay until a fixture passes over all 15 routes of §3 plus
   FC5's poisoned plane.
2. **Specify the digest.** Hash the installed package content digest (dev builds too), file and font content,
   declared context only, and every answer a Job receives. Check the grant per entry on lookup. Adopt R20 rule 1:
   no carried state in reusable results, a fresh instance per call, canonical NaN and errors. Store the digest
   outside PhotoCraft params. Tests: S1–S8 must refuse and R2–R7 must reuse.
3. **Make the schedule and the profile cost explicit.** Function gains `Once | Armed` (default Once) and opt-in
   carried state. Change and Hand-off take D37's clauses 4 and 5 verbatim. `Propose<T>` stays distinct from
   `Edit<T>`. `SourceAt` declares exact or bracket. `inspect --cost` prints every conversion pass per editor, and
   an unmanaged EffectCraft comp is refused or named, never silently decoded.

## 8. Limits of this review

I read D38 in full. I read R08b §0, §3 and §6, R20 §0 to §4 and §7, R22's survival and verdict sections, D37 §3
to §6, R36's smallest-set section, R09a's stage table, D17's workflow sections, and D13b §4.2 at the committed
branch. I grepped `cases.tsv`. I did not read D04, R03, D20, D21, D22 or QUALITY in full. Claims about those
come through D38, R08b, R20 and R22. Citations to R22's FC lines were not re-read at source. All other file:line
citations were. The verdicts rest on paper; nothing was run. The 25 % box is an estimate, and all other figures
are counts or arithmetic on printed inputs.
