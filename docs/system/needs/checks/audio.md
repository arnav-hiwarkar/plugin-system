# Check of audio.md

12 December 2026 · Independent check of [audio.md](../audio.md) · Read-only, nothing built or run

This check describes an earlier registry. Its object metadata references below are historical.
Use the [current audio cases](audio-workflows.md#three-distinctions-that-change-the-test)
for the narrower spatial offer and the [revised grades](audio-contract.md) for the 30 products.

## 1 Verdict on the research file

1. Trust the product facts. Of 32 claims checked on the web, none was wrong, one is outdated and three could not
   be confirmed. The arithmetic in the file (19 figures recomputed by hand) is all correct.
2. Trust the gaps as real, and treat them as understated. The two largest holes are missing from the list: the
   file caps that keep a library out of reach, and the memory ceilings (§5, G-AUD-21 and G-AUD-22).
3. Trust the citations as pointers. Of 35 "the design provides this" claims, 26 hold, six are weak, two miss a
   chapter line that changes the picture and one cites the wrong extension.
4. Trust section 6. Eleven of its twelve contradictions are confirmed from chapter text. One is refuted: the
   engine does not checkpoint audio state. Five more contradictions are added here.
5. Do not read "Buildable" as "fast enough". The file says so itself (audio.md:61–62). The only audio measurement
   in the design is one stereo biquad on one laptop. No synth, convolution, oversampling or sampler was measured.
6. Disk streaming is a gesture, not a contract. It is one registry row, two struct fields, one undefined type and
   two plan rows. The author chapter has no streaming API at all.
7. The native path is weaker than the file assumes. One helper per plugin per document, one logical CPU and one
   live audio worker mean ten heavy instances of one instrument share one core.
8. The deadline rules disagree by a factor of four between chapters. The file found this; it is worse than it says.
9. The verdicts move little: one up, two down. Most stand because the file was already cautious.
10. Every gap is marked as an owner decision. Five are plain engineering alignment and do not need the owner.

## 2 Product facts checked

Method: web search on vendor pages, manuals and trade reviews, read on 12 December 2026 through search results and
page excerpts. No query carried our names. Where only a secondary page showed the figure, the row says so.

| # | Claim in the file | Where | Verdict | Source (§7) |
|---|---|---|---|---|
| 1 | Pro-Q 4 linear-phase settings span 3,072 to 66,560 samples at 44.1 kHz | audio.md:160 | Confirmed (3,072 / 5,120 / 9,216 / 17,408 / 66,560) | S1 |
| 2 | Pro-Q 4 spectral bands use linear processing | audio.md:160 | Confirmed, with a limit: dynamic and spectral bands work in linear phase only up to "High" | S1 |
| 3 | Keyscape is about 80 GB Full and 29 GB Lite | audio.md:379 | Confirmed within the vendor's own spread (80/30 in the specification, 75/27 in the installer notes) | S2 |
| 4 | BBC SO Professional has 20 signals, Core has one | audio.md:396–397 | Confirmed | S3, S4 |
| 5 | BBC SO Professional is roughly 600 GB | audio.md:397 | Confirmed (630.3 GB) | S5 |
| 6 | BBC SO has up to eight round robins | audio.md:396 | Confirmed | S3 |
| 7 | BBC SO has three dynamic layers | audio.md:396 | Unsupported: not found | none |
| 8 | Superior Drummer 3: over 230 GB of samples, 35 mixer effects | audio.md:416 | Confirmed (also seven kits) | S6 |
| 9 | Valhalla distributes a keyfile | audio.md:233 | Confirmed | S7 |
| 10 | Dolby Atmos Music Panner is a Mac plug-in needing Renderer 5.0 or later | audio.md:545 | Confirmed | S8 |
| 11 | Serum 2 has three oscillators with several source types and reads older presets | audio.md:302–304 | Confirmed | S9 |
| 12 | Omnisphere 3 exists and SC054 should be refreshed | audio.md:45 | Confirmed (October 2025). A patch-versus-multi browser split was not confirmed | S10 |
| 13 | RX 12 has public documentation | audio.md:47 | Confirmed (released 29 April 2026) | S11 |
| 14 | Ozone 12 Stem EQ belongs to Advanced | audio.md:491–492 | Confirmed | S12 |
| 15 | soothe3 has public documentation | audio.md:47 | Confirmed (released May 2026) | S13 |
| 16 | Novation FLkey 2 37 exists | audio.md:47, 654 | Confirmed | S14 |
| 17 | FL Studio separates four stems, six with guitar and piano | audio.md:46, 621 | Confirmed (four stems in Producer, six in All Plugins) | S15 |
| 18 | VFX Sequencer has up to four pages of sixteen steps | audio.md:584 | Confirmed (0 to 64 steps) | S16 |
| 19 | Plini X lists six virtual microphones and needs iLok | audio.md:267 | Confirmed. The one-octave transpose range was not confirmed | S17 |
| 20 | Diva's manual warns against host and instrument multicore together | audio.md:94 | Confirmed in substance | S18 |
| 21 | A unified AutoTune product exists in newer release notes | audio.md:49 | Confirmed (AutoTune 2026 replaces Access and Artist) | S19 |
| 22 | AutoTune Pro 11 is the product to tear down | audio.md:450 | Outdated: AutoTune Advanced launched on 25 September 2026 as the Auto-mode flagship. Pro 11 remains the Graph-mode product | S20 |
| 23 | Scaler 3 hosts third-party instruments and effects | audio.md:561–577 | Confirmed. A need for connectivity at activation was not confirmed | S21 |
| 24 | The UAD-2 1176 "Legacy" is a DSP-only variant tied to registered hardware | audio.md:282–284 | Unsupported from search. The file's own help-centre sources were not reached | S22 |
| 25 | Pro Tools integrates Melodyne, RX Spectral Editor and Synthesizer V as clip editors | audio.md:35 | Confirmed | S23 |
| 26 | Wolflow chart: 82,307 projects, 74.5% FL Studio | audio.md:33 | Could not check: search found nothing about the site | none |
| 27 | Kontakt disk playback preloads attacks | audio.md:341 | Confirmed (per-sample preload buffer). File types and the multiprocessor setting were not re-checked | S24 |
| 28 | Pro-L 2 offers up to 32× oversampling | audio.md:178 | Confirmed from a retailer listing. The vendor help page was found but the figure was not in the excerpt | S25 |
| 29 | A SPAN release note documents a 65,536-point option | audio.md:528 | Confirmed from a secondary news page. The vendor press release for that version does not list it | S26 |
| 30 | Spitfire licence: single user, two installations | audio.md:397 | Confirmed on two pages. One older help article says "No" to a second computer | S27 |
| 31 | Trackspacer uses a 32-band response | audio.md:215 | Confirmed | S28 |
| 32 | Vital's text-to-wavetable uses a web service | audio.md:322 | Confirmed | S29 |

Totals: 32 checked. 28 confirmed (six of them with a part left unconfirmed), 0 wrong, 1 outdated, 3 unsupported
or not checkable. No verdict in the file depends on rows 7, 24 or 26. Row 22 only renames a test case.

## 3 Design citations checked

### 3.1 Claims that the design provides something

| # | Claim in the file | Where | Verdict | Chapter text |
|---|---|---|---|---|
| 1 | One pinned instance per placement; native is a node with one block of latency | audio.md:81–111 | Confirmed | decisions.md:17 "one instance pinned to its placement… Native audio is a node with one block of latency" |
| 2 | K §1.7 allows a p99 of one quarter of the block per processor | audio.md:83–84 | Confirmed | kinds.md:214 "`process` p99 ≤ 25 % of block duration, zero allocations" |
| 3 | S §4 targets half the period for the whole graph | audio.md:83 | Confirmed, and it is a target | soundcraft.md:569 "Graph budget (50%)" |
| 4 | Epoch ticks are one millisecond | audio.md:85 | Confirmed | engine.md:1211 "whole ticks"; compute.md §8 "`ceil(period / 1 ms) + 1` ticks" |
| 5 | The engine study reports a guarded biquad at 1.28× native at 64 frames | audio.md:90 | Confirmed. The next sentence about "a tiny synth" is loose: no synth was measured | engine-perf.md:168 "669 (1.28×)"; the synth is a planned benchmark, engine-perf.md:944 |
| 6 | D3 allows simd128 only: no relaxed SIMD, threads, shared memory or memory64 | audio.md:92 | Confirmed | decisions.md:11 |
| 7 | N §8 fixes a quantum; the helper target is ready below 75% of the period at p99.9 | audio.md:104–108 | Confirmed, unmeasured | compute.md:1168 "Native audio · Unmeasured · ready p99.9 <75% of period" |
| 8 | D53 clock is 705,600,000 ticks per second | audio.md:126 | Confirmed | decisions.md, row D53 |
| 9 | D10 puts cross-placement controls in the next block | audio.md:130 | Confirmed | decisions.md:18 "applies from the start of the next block" |
| 10 | A feed carries 4,096 floats; 32 KiB per block | audio.md:135 | Confirmed | soundcraft.md §3.12 (lines 467–487) |
| 11 | F §2 caps: 1 MiB state, 8 MiB frame, 16 MiB placement data, 64 MiB aggregate | audio.md:139 | Confirmed | persistence.md:378; decisions.md:40 "at most 16 MiB" |
| 12 | A processor starts at 128 MiB | audio.md:141 | Confirmed | engine.md:1180; permissions.md:1036 |
| 13 | "None is a multi-gigabyte library allowance" | audio.md:142 | Missed: there is also an app-wide ceiling for all plugin memory | engine.md:1192 "the smaller of 1 GiB and one eighth of RAM"; permissions.md:1051 |
| 14 | A helper is capped at 512 MiB | audio.md:141 | Confirmed | native.md:892 |
| 15 | Session reads default to 4 MiB | audio.md:143 | Confirmed | document-api.md §10 |
| 16 | F §9 defines a single `.craftpreset` | audio.md:146–147 | Confirmed | persistence.md:851 |
| 17 | `files` is always a picker handle | audio.md:75 | Confirmed | permissions.md:574 "One broker-owned immutable snapshot, fixed extent" |
| 18 | "Program": D32 and P §2 require `document.edit` to write placement data | audio.md:79 | Weak. P §2 says so; D32 does not; sdk.md says the opposite (§6, A1) | permissions.md:146; decisions.md:40 "write it in a transaction"; sdk.md:2047 "`common::OwnData`… none" |
| 19 | A matching freeze plays, otherwise the bus is silent; dry bypass is explicit | audio.md:77 | Confirmed | persistence.md §4 (lines 521–523, 596–600) |
| 20 | 3.4: `sidechain@1` plus the SDK connection flag | audio.md:219–221 | Confirmed | kinds.md:1857; sdk.md:1203 `key_input`; sdk.md:1235 "`connected(port)`" |
| 21 | 3.1: a dock with `taps@1` and `media.read` can compare buses in S | audio.md:169 | Confirmed for SoundCraft only | kinds.md:1876 hosts "EC, FC, PC, LC, SC" |
| 22 | 3.5: declare a tail or Infinite | audio.md:240 | Confirmed; the two chapters name the variant differently | kinds.md:891 "`Samples(u32)`"; sdk.md:1178 "`Frames(u32)`" |
| 23 | 3.9: `note-expression@1`, `modulation@1` and optional `streaming@1` on an instrument | audio.md:310 | Weak. All three are registry rows; the SDK has no modulation event and no streaming API | kinds.md:1859, 1863, 1864; sdk.md:1257–1258 |
| 24 | 3.11: `scripts@1` does not cover instruments | audio.md:351 | Confirmed | kinds.md:1874 attaches to "`command`, `note.effect`, `hook.event`" |
| 25 | 3.11: S §8.1 K9 supplies streaming | audio.md:348 | Weak: K9 is one plan row with a target | soundcraft.md:754 |
| 26 | 3.16: K puts the clip editor on an effect; S and L put it on an element | audio.md:441–444 | Confirmed | kinds.md:1809; ui.md:769; soundcraft.md:70; loopcraft.md:67 |
| 27 | 3.17 and 3.25: an effect has a "core note input" | audio.md:459, 609 | Weak: allowed in kinds, absent from the author surface | kinds.md:922–923 "may declare note input ports"; sdk.md:1194 "A main audio input and a main audio output" |
| 28 | 3.21: keep the large FFT private; the 16,384-point service is not for the callback | audio.md:537 | Confirmed | compute.md §9; sdk.md:1290 "`Fft`, `Window`; sized in `prepare`" |
| 29 | 3.24: a note effect delivers notes in the same block | audio.md:596 | Confirmed | kinds.md:972 "exact sample offsets"; the next-block rule covers control outputs only (decisions.md:18) |
| 30 | 3.26: `job` with `inference@1` and `asset.model` | audio.md:628 | Weak: neither audio app is a host. The file flags this itself in section 6 | kinds.md:1854 first hosts "EC, FC, PC, LC, WC" |
| 31 | 3.27: `files` for a scoped scan; "Picked-folder scan… fit" | audio.md:647, 651 | Weak: the caps make a real collection unreachable (§3.3) | permissions.md:632–635 |
| 32 | 3.27: `command` with `preview@1` in the audition build sheet | audio.md:645 | Wrong citation: `preview@1` is a staged document preview for a dialog | kinds.md:1871 "Staged live preview while its dialog is open; Cancel restores" |
| 33 | 3.30: a job prepares a bounded impulse response stored as placement data | audio.md:702–703 | Confirmed: six seconds of stereo f32 at 48 kHz is 2.3 MB, under 16 MiB | decisions.md:40 |
| 34 | 3.22: there is no object sink or metadata contract | audio.md:558 | Missed: the registry already names object metadata | kinds.md:1860 "object position metadata as an automation stream"; kinds.md:2009 "the final object renderer stays a host stage" |
| 35 | Foreign binaries have no kind; `nest@1` takes Craft children only | audio.md:745 | Confirmed | kinds.md:1855; 00-spine.md:160 |

Totals: 35 checked. 26 confirmed, 6 weak (18, 23, 25, 27, 30, 31), 2 missed (13, 34), 1 wrong (32).

### 3.2 Gap citations

| Gap | Real? | Cited chapters say what the file says? |
|---|---|---|
| G-AUD-01 | Yes | Yes. Understated: five different thresholds, see §3.5 |
| G-AUD-02 | Yes | Yes. persistence.md:851 has one file per preset; soundcraft.md:407 says "a bank is a folder"; no index, no dependency list |
| G-AUD-03 | Yes | Yes. Missed: soundcraft.md:798 already states the default, "offline licence file picked by the user works" |
| G-AUD-04 | Yes | Yes. compute.md:934 allows "1 through the negotiated maximum frames"; sdk.md:1233 allows zero; the helper quantum is fixed (native.md §8) |
| G-AUD-05 | Yes | Yes, and worse: the author chapter has nothing (§3.3) |
| G-AUD-06 | Yes | Yes. Neither route is specified: no `clip@1` call in sdk.md §5.9; the element route is an open item in kinds.md |
| G-AUD-07 | Yes | Yes for history. Bus comparison already exists through `taps@1` in SoundCraft (kinds.md:1876) |
| G-AUD-08 | Yes | Yes. kinds.md:1854 lists no audio app; compute.md §9 limits stand as quoted |
| G-AUD-09 | In part | `aux_output(name, layout)` has no stated count limit (sdk.md:1204). Core layouts run "mono to 7.1.4" (kinds.md:922) |
| G-AUD-10 | Yes | Yes. See §6 rows 2 and 3 |
| G-AUD-11 | Yes | Yes, but it is the `devices` grant, refused until after the core (00-spine.md §8) |
| G-AUD-12 | Yes | Yes. kinds.md:1831 reserves `device.script` "after the core, with the `devices` permission" |
| G-AUD-13 | Not a gap | It restates a rule. Foreign binaries are excluded by RULES.md rule 1 and 00-spine.md:160 |
| G-AUD-14 | In part | kinds.md:1860 already carries object metadata. The SDK call, the host renderer and the export receipt are missing |
| G-AUD-15 | Not retested | I did not read document-api.md §7.7 closely enough to confirm or refute a grouped edit |
| G-AUD-16 | Yes | Same root as G-AUD-12: device input and its touch lifecycle |
| G-AUD-17 | Yes | Yes. persistence.md §4 gives a missing effect "matching frozen audio or silence" |
| G-AUD-18 | Yes | Yes. `preview@1` is not an audition bus (row 32 above) |
| G-AUD-19 | Yes | Yes. kinds.md:1874 |
| G-AUD-20 | Not a gap | It restates RULES.md rule 16 and 00-spine.md §8: no network or local service until the owner decides |

### 3.3 Streaming: contract or gesture

It is a gesture. Everything the design says about disk streaming is this:

- One registry row: "the processor reads prefetched regions from a lock-free ring; misses return silence and a
  flag" (kinds.md:1864).
- One sentence: large content "stays outside, found by identity via `streaming@1` or `files`" (kinds.md:1797), and
  an open item that says the shared content store is undecided (kinds.md:2262).
- Two struct fields, `stream_slots` and `stream_slot_frames` (soundcraft.md:193–194), and a method that returns
  `Option<Streams<'_>>` (soundcraft.md:249). The `Streams` type is never defined.
- Two plan rows with targets: K9, "200 voices streaming at 64 frames with no late slot on an SSD"
  (soundcraft.md:754), and S20 (soundcraft.md:789).
- One rule: "Stream through prepared bounded rings only" (compute.md §8).

sdk.md §5.9 has no streaming call, slot, request or flag. Under D51 that chapter is the author surface
(decisions.md:59), so today an author cannot write a streaming sampler.

A host-owned service can feed a pinned instance without breaking D9. The host copies prefetched pages into
pre-declared guest slots before each call, and reads a bounded request list from guest memory after it. The file's
proposal (audio.md:847–852) has this shape and is the right smallest change. What is missing: the request record,
page identity, slot lifetime, the miss flag, seek preload, offline behaviour (wait, never print silence), memory
accounting and how the host is allowed to read the library at all.

That last point is not in the file. The only route to a user's library is the `files` grant, and its caps are:
"512 MiB cap per file and 1 GiB per action", "at most 1,000 matching entries per enumeration", recursion to depth
eight under "the same total enumeration cap" (permissions.md:632–635), with each input copied "into a bounded
private snapshot while hashing" (permissions.md:625). A 630 GB library cannot be copied, hashed or listed under
those caps. A page protocol alone therefore unblocks nothing. This is G-AUD-21.

Memory is the third wall. An instance has 128 MiB (engine.md:1180). All plugin memory in an app shares "the
smaller of 1 GiB and one eighth of RAM" (engine.md:1192). A helper has 512 MiB (native.md:892). There is no
memory64 (decisions.md:11). My estimate: a resident attack of 0.25 s of stereo f32 at 48 kHz is 96,000 bytes, so
128 MiB holds about 1,398 zones. An 88-key piano with 16 velocity layers and separate releases has 2,816. The app
plan still says "native for libraries over ~3 GiB resident" and "memory64" (soundcraft.md:823). This is G-AUD-22.

### 3.4 Do the measured numbers carry heavy audio

What was measured (engine-perf.md:93, 164–170): one stereo biquad, per sample, on one Intel i5-8350U laptop under
Linux. At 64 frames: native 523 ns, Wasm without checks 572 ns (1.09×), guarded Wasm 669 ns (1.28×). At 32 frames
the guarded figure is 1.43×. Zero host allocations in 100,000 calls. Nothing was measured on aarch64, macOS,
Windows or in a browser (engine-perf.md:909; engine.md §12.3 "Nothing here is measured").

What was not measured: a synth (planned, engine-perf.md:944), convolution, oversampling, an FFT in the callback, a
voice bank, the web metering cost (target under 15%, soundcraft.md:618), the helper round trip
(engine-perf.md:722). The same study shows what happens off the happy path: `powf` from the guest's standard
library ran 8.70 to 8.86 times slower than native (engine-perf.md:121), and epoch checks cost 28% to 85% on tight
SIMD loops (engine-perf.md §2.2).

The tools an author gets are thin for these classes. `craft::math` is scalar and has `exp2`, `log2`,
`pow_positive` and `sin_cos` (sdk.md:1838); it has no `tanh`, `exp` or `tan`. `craft::simd` has no math functions
and no fused multiply-add. `craft::dsp` has an `Oversampler` and an `Fft` (sdk.md:1289–1290) but no convolver and
no saturator.

The figures below are my estimates from the one measurement, for 48 kHz and 64 frames, where one processor may use
333 µs (25% of 1,333 µs). They are not measurements.

| Class | Estimate | Reading |
|---|---|---|
| Filters, EQ, dynamics, delays, algorithmic reverb | 333 µs / 0.669 µs ≈ 498 stereo biquads in one processor | Supported by the evidence at 64 frames and above |
| Wavetable or FM synth, 16 notes × 3 oscillators × 8 unison | 24,576 oscillator steps a block (audio.md:307–308). At the biquad's 5.2 ns per channel-sample that is about 130 µs for oscillators alone | Plausible, unproven. The app plan itself says such an instrument "needs a core of its own" at 64 frames (soundcraft.md:577) |
| Dense analogue models, granular clouds, neural amps | No basis for an estimate. They lean on `tanh`, solvers and wide SIMD | Unproven on either path |
| Long convolution, 6 s at 48 kHz | Uniform 64-frame partitions: 4,500 partitions × 65 bins × 8 operations ≈ 2.3 million operations a block, about 7 billion a second to fit 333 µs | Does not fit as written. It needs non-uniform partitions with the large transforms spread over blocks, because the profile has no threads |
| 32× oversampled limiter or saturator | 4,096 channel-samples a block (audio.md:182) leaves 81 ns each for both filters and the gain stage; 41 ns at 96 kHz | Borderline live at 48 kHz, likely over at 96 kHz. Fine offline |
| Streaming samplers | Mixing 200 voices is cheap; the cost is content and memory | Blocked by §3.3 whatever the CPU |

So the numbers support the filter class and nothing else. Which classes need native is not known, and native has
its own ceiling that the file does not test. There is "one helper per plugin per document" (native.md:286), and
"Twenty placements of the same effect in one document use one process" (native.md:299). That process gets one
logical CPU, "one dispatcher and two precreated workers", with one worker reserved for live audio (native.md:896).
On Linux the worker starts at `SCHED_OTHER` (native.md:844). The Wasm path spreads placements over cores
(soundcraft.md §4.5). So for several heavy instances of one instrument, native is the slower path, not the escape
hatch. This is G-AUD-24.

### 3.5 Deadline enforcement

The chapters do not agree on what an overrun is, when a placement is suspended or what happens to the late block.

| Rule | Text | At 48 kHz, 64 frames |
|---|---|---|
| Per-processor budget | kinds.md:214 "p99 ≤ 25 % of block duration" | 333 µs |
| Graph budget | soundcraft.md:569 "Graph budget (50%)" | 667 µs |
| Overrun | soundcraft.md:585 "exceeded its share"; no share is defined | unknown |
| Suspend on one call | kinds.md:214 "one over twice the budget" | 667 µs |
| Suspend on one call | compute.md:946 and soundcraft.md:585 "twice the… graph budget" | 1,333 µs |
| Suspend on one call | engine.md:1197–1198 "one over twice the deadline" | 2,667 µs |
| Runaway trap | engine.md:1211 "twice the block deadline rounded up to whole ticks" (1 ms ticks) | 3 ms |
| Runaway trap | compute.md §8 `ceil(period / 1 ms) + 1` ticks | 3 ms |
| Late block | engine.md:1335 "The block's output stands, late" | kept |
| Late block | soundcraft.md:601–602 "unfinished at 90% of the deadline is late… its result is discarded" | dropped |
| After a trap | soundcraft.md:584 "faulted for the session" versus engine.md:1285 three strikes | differs |

At 96 kHz and 64 frames the period is 667 µs and the trap fires at 2 ms. A runaway costs three periods before it
is stopped. The file is right that a 1 ms tick cannot contain a call inside one period (audio.md:85–86).

Two corrections to the file. First, no host can prevent the first miss of arbitrary code; the honest goal is one
definition, measured admission and fast containment. Second, the proposal to "reject or offer freeze before
arming" (audio.md:845–846) needs a calibration run. That run must happen when the user arms or plays, never when
the document opens (00-spine.md §9).

## 4 Verdicts retested

The file excludes activation and CPU proof from its verdicts (audio.md:61–62). I keep that rule and add a column
for it, so a verdict never hides an unmeasured budget.

| # | Product | File | Mine | Proof owed | Reason |
|---|---|---|---|---|---|
| 3.1 | Pro-Q 4 | Loss | Loss | Yes | Stands. Maximum linear phase and spectral bands are unmeasured |
| 3.2 | Pro-L 2 | Loss | Loss | Yes | Stands. High oversampling live is borderline (§3.4) |
| 3.3 | Renaissance Compressor | Loss | **Buildable** | No | The only loss named is the vendor's licence manager, which the file's own rule excludes. VintageVerb has a keyfile and is rated Buildable |
| 3.4 | Trackspacer | Buildable | Buildable | No | Could not break. Key input and connection flag exist in the SDK; a 32-band bank is the measured class |
| 3.5 | VintageVerb | Buildable | Buildable | No | Could not break. Delay memory fits 128 MiB |
| 3.6 | EchoBoy | Loss | Loss | Yes | Stands. Saturation has no vector math in the library |
| 3.7 | Plini X | Loss | Loss | Yes | Stands, barely. The live neural amp is unproven on both paths |
| 3.8 | UAD-2 1176 | Blocked | Blocked | n/a | No rescue: hardware needs `devices`, refused until after the core |
| 3.9 | Serum 2 | Loss | Loss | Yes | Stands. Three wavetables fit placement data; multisamples do not |
| 3.10 | Vital | Loss | Loss | Yes | Stands |
| 3.11 | Kontakt 8 | Blocked | Blocked | n/a | No rescue. Add G-AUD-21 and G-AUD-22 to the reasons |
| 3.12 | Omnisphere | Blocked | Blocked | n/a | No rescue for the library product. The synth engine alone is a different row |
| 3.13 | Keyscape | Blocked | Blocked | n/a | No rescue: 29 GB Lite is still over every cap |
| 3.14 | BBC SO Professional | Blocked | Blocked | n/a | No rescue |
| 3.15 | Superior Drummer 3 | Blocked | Blocked | n/a | No rescue |
| 3.16 | Melodyne | Blocked | Blocked | n/a | Rescue failed. An offline rendition editor needs the element route, which kinds.md leaves open, or `clip@1`, which has no SDK call |
| 3.17 | AutoTune Pro 11 | Loss | Loss | Yes | Stands, with one more loss: MIDI target notes need an effect note input (G-AUD-25) |
| 3.18 | RX 12, RX Connect | Loss | Loss | No | Stands |
| 3.19 | Ozone 12 Advanced | Loss | Loss | Yes | Stands. The offline assistant cannot use host inference in SoundCraft today (kinds.md:1854) |
| 3.20 | Youlean Loudness Meter | Loss | Loss | No | Stands |
| 3.21 | SPAN | Buildable | Buildable | Yes | Could not break. A private 65,536-point FFT must be spread over blocks |
| 3.22 | Dolby Atmos Music Panner | Blocked | Blocked | n/a | No rescue for this product: it talks to an external renderer. A panner for a host renderer would be Loss, because kinds.md:1860 already carries object metadata |
| 3.23 | Scaler 3 | Loss | Loss | No | Stands |
| 3.24 | VFX Sequencer | Buildable | Buildable | No | Could not break. All LoopCraft code facts are "from study, not verified" |
| 3.25 | ShaperBox 3 | Buildable | **Loss** | No | The MIDI trigger needs a note input on an effect. The author surface has none (sdk.md:1194, 1199–1208). Audio and sidechain triggers work |
| 3.26 | FL Stem Separation | Blocked | Blocked | n/a | Rescue failed in LoopCraft. In SoundCraft a native offline job could do it slowly if the model fits 512 MiB; unverified |
| 3.27 | XO | Loss | **Blocked** | n/a | The map over a user's collection is the product. A scan stops at 1,000 entries and copies every file (permissions.md:625, 632–635). If one job may page through enumerations, this returns to Loss |
| 3.28 | FLkey 2 scripts | Blocked | Blocked | n/a | No rescue: `devices` |
| 3.29 | Komplete Kontrol | Blocked | Blocked | n/a | No rescue: foreign hosting and `devices` |
| 3.30 | Space Designer | Loss | Loss | Yes | Stands. Long tails need the scheme in §3.4 |

| | Buildable | Buildable with loss | Blocked |
|---|---:|---:|---:|
| File | 5 | 14 | 11 |
| After retest | 5 | 13 | 12 |

Changed upward: 1 (3.3). Changed downward: 2 (3.25, 3.27). Rescues tried and failed: 11 of 11 Blocked rows.
Ten rows owe a performance proof that no chapter has.

## 5 Gaps: confirmed, corrected, rejected, added

### 5.1 What changed

- **Confirmed as written:** G-AUD-02, 04, 06, 08, 10, 19.
- **Corrected:**
  - G-AUD-01. Split it. Aligning the definitions is small and needs no owner. Measured admission is large and does.
  - G-AUD-05. It cannot be closed alone; it depends on G-AUD-21 and G-AUD-22.
  - G-AUD-03. The default already exists in the app plan (soundcraft.md:798). What is left is the owner's
    yes or no, and a plain statement that dongles, account managers and machine activation daemons stay out
    (native.md §1 refuses a dependency that "calls a licence server, starts a daemon").
  - G-AUD-07. Keep the history widget. The bus comparison half exists already.
  - G-AUD-09. Narrow it to stated bus count limits.
  - G-AUD-14. The registry row exists. The gap is the SDK call, the host renderer and the receipt.
  - G-AUD-17. Smaller than stated. An analyser slot can name a pass-through fallback, since slot offers name
    their own fallback (kinds.md:33). Only the host dither stage is a product choice.
  - G-AUD-18. Keep the audition voice. The folder index half moves to G-AUD-21.
- **Merged:** G-AUD-11 and G-AUD-16 into G-AUD-12. All three are device access after the core.
- **Rejected as design gaps:** G-AUD-13 (foreign binaries are excluded by rule; the open question is §6 row 12)
  and G-AUD-20 (network and local services are excluded by rule 16 until the owner decides). Staged interchange
  through files, as the file proposes, needs no new mechanism.
- **Not retested:** G-AUD-15. Kept as the file states it.
- **Added:** G-AUD-21 to G-AUD-26.

No proposal in the file conflicts with decisions.md or the spine. Two need care: G-AUD-01 admission must not run
on open, and G-AUD-08 must keep model download out of the guest (the file already says so, audio.md:631).

The file marks all twenty gaps as owner decisions. G-AUD-09, 10, 15, the definitions half of G-AUD-01 and the
new G-AUD-25 are engineering alignment under decisions already taken.

### 5.2 The gap list I stand behind

| Rank | Id | Gap | Products blocked or cut | Proposed change | Owning chapter | Size | Owner |
|---:|---|---|---|---|---|---|---|
| 1 | G-AUD-05 | Disk streaming has no contract and no SDK surface | 09, 11–15, 29 | Define stream slots, a per-block request list in guest memory, page identity, miss flag, seek preload and offline wait | sdk.md §5.9, kinds.md §3.2, engine.md §11 | L | Yes |
| 2 | G-AUD-21 | File caps and snapshot copies keep a library or sample collection out of reach | 09, 11–15, 27, 29 | A read-only content root on a picked folder: host reads by offset, no snapshot copy, identity from a manifest digest, paged listing | permissions.md §6, kinds.md open item 2 | L | Yes |
| 3 | G-AUD-01 | Five different overrun and suspend rules; no admission of a whole graph | Every live placement | (a) One definition of budget, overrun, late block and trap. (b) Measured cost per placement at arm time, refuse or freeze when over | engine.md §§10–11, compute.md §8, kinds.md §1.7, soundcraft.md §4 | S then L | No for (a), yes for (b) |
| 4 | G-AUD-23 | Only a biquad is measured; no vector math, convolver or saturator | 02, 06, 07, 09, 10, 19, 30 | Run the planned synth benchmark; add convolution, oversampling and voice-bank benchmarks on two CPU families; add `tanh`, `exp` and `sin` to `craft::simd`; add a partitioned convolver to `craft::dsp` | engine-perf.md, compute.md §14, sdk.md §§5.9.3, 6.4 | M | No, unless relaxed SIMD is reopened (D3) |
| 5 | G-AUD-22 | 128 MiB an instance, 1 GiB an app, 512 MiB a helper, no memory64 | 11–15, 30, large sessions | A host-owned page pool outside instance memory with its own per-document ceiling; a declared raise per entry; fix the app plan's 3 GiB text | engine.md §10, permissions.md §13, soundcraft.md §9 | M | Yes |
| 6 | G-AUD-06 | The clip editor has two owners and no contract in either | 16, 17, 18 | Choose effect with `clip@1` or element; then specify split, copy, time map and render spans in the SDK | kinds.md §§3.1–3.2, sdk.md §5.9, both app plans | L | Yes |
| 7 | G-AUD-10 | Event sets differ; no ramp on expression; control clock depends on block size | 06, 09–15, 17, 23–25 | One generated event layout with modulation and expression ramps; a fixed control quantum for D10 | sdk.md §5.9.2, engine.md §8 | M | No |
| 8 | G-AUD-02 | No bank: one file per preset, no index, no dependency list | 01, 06, 09–15, 19, 23–25, 29 | A bank index with ordered programs, tags and content digests; resolve before replacing the playing patch | persistence.md §9, kinds.md §2.13 | M | Yes |
| 9 | G-AUD-04 | The fixed helper quantum clashes with split calls and same-block notes | 07, 09, 11–15, 17, 19, 30 | Fixed presentation delay in samples; refuse helper note effects that feed a same-block consumer | native.md §8, soundcraft.md §4.8 | L | Yes |
| 10 | G-AUD-24 | One helper, one CPU and one live worker per plugin per document | Native path of 07, 09, 11–15, 30 | Scale the CPU share and live workers with armed placements; measure the round trip | native.md §§4, 8–9 | L | Yes |
| 11 | G-AUD-03 | Vendor licensing has no supported form | 16 commercial rows | Owner states: offline licence file only; no dongle, account manager or activation daemon | permissions.md §9, native.md §1 | M | Yes |
| 12 | G-AUD-25 | An effect cannot declare a note input; a note effect cannot declare a key input | 17, 25, retrigger tools | Add the two builders to `AudioLayout` | sdk.md §5.9.1 | S | No |
| 13 | G-AUD-08 | No audio app offers inference or a model asset | 18, 19, 26 | Add the offers; qualify one real model fixture | kinds.md §3.2, compute.md §9, both app plans | L | Yes |
| 14 | G-AUD-09 | Extra bus counts and layout conversion have no stated limits | 07, 11–15, 22, 27, 30 | State per-bus and total limits and the conversion pairs | kinds.md §2.5, sdk.md §5.9.1 | M | No |
| 15 | G-AUD-07 | No history feed; no explicit link between instances | 01, 09, 10, 17, 19–21 | A bounded history widget; a scoped comparison group | ui.md §§3–4, soundcraft.md §3.12 | M | Yes for the link |
| 16 | G-AUD-15 | A multi-clip edit may land in part (not retested) | 15–18, 26, 27 | One checked group of sources, handles and results | document-api.md §§5, 7.7, 10 | M | No |
| 17 | G-AUD-17 | A missing meter silences the master; dither can run twice | 02, 19–21 | Analyser slot falls back to pass-through; optional host final dither stage | soundcraft.md §2, persistence.md §4 | S | Yes for dither |
| 18 | G-AUD-14 | Object metadata has a registry row but no SDK call or renderer | 22 | Timed object records, a host renderer and an export receipt | kinds.md §3.2, sdk.md §5.9 | L | Yes |
| 19 | G-AUD-19 | Script controls and generated parameters have no stable ids | 09, 11, 29 | Predeclared macro slots with typed assignments | sdk.md §§3, 5.9 | M | Yes |
| 20 | G-AUD-18 | Audition has no private voice | 18, 19, 23, 27, 29 | A host preview voice on a private bus | ui.md §3.5 | M | Yes |
| 21 | G-AUD-26 | Chapters disagree on the grant needed to write placement data | Every editor that stores a program | Pick one answer and state it in all three chapters | sdk.md §7.6, permissions.md §2, document-api.md §5 | S | Yes |
| 22 | G-AUD-12 | No device access: surfaces, hardware DSP, touch lifecycle (merges 11 and 16) | 08, 28, 29 | Nothing in the core. After the core: paired port leases and a typed surface action set | permissions.md §9 | L | Yes |

## 6 Confirmed contradictions between chapters

The file's twelve rows (audio.md:887–898), in its order.

| # | Verdict | What each chapter says |
|---:|---|---|
| 1 | Confirmed | kinds.md:884–892: `activate`, `Tail::Samples`, `Status` with `Error`, `min_block`. sdk.md:1164–1179: `prepare`, `Tail::Frames`, no error status ("There is no error status", sdk.md:1273). soundcraft.md §3.3: three traits. sdk.md:1233: frames "possibly zero"; compute.md:934: "1 through the negotiated maximum" |
| 2 | Confirmed | kinds.md:972–973: a note effect has "No audio buses unless `sidechain@1` adds an analysis input". sdk.md:1196: "A note input and a note output; no audio". kinds.md:922–923: an effect "may declare note input ports". sdk.md:1194: an effect has "A main audio input and a main audio output" and no note builder |
| 3 | Confirmed | soundcraft.md §§3.5–3.6: `Modulation`, `Midi2` and `Param` with a ramp. sdk.md:1257–1258: eight event bodies, neither of those. loopcraft.md:107–108: a "`Tuning` expression ramp". engine.md:920: "sorted 24-byte records" with no layout |
| 4 | Confirmed | Set: kinds.md:860 "flush-to-zero set by the host"; engine.md:1334; sdk.md:1271. Cleared: compute.md:941 "Restore IEEE subnormal handling on Wasm entry"; soundcraft.md:458–459 "saves and clears". Tolerance: engine.md:1432 "peak difference ≤ −120 dBFS" on web; soundcraft.md:734 "bit-identical on desktop and web" |
| 5 | Confirmed, and wider | See §3.5: three suspend thresholds, two trap formulas, late output kept (engine.md:1335) or discarded (soundcraft.md:601–602), a trap ends the session (soundcraft.md:584) or counts to three (engine.md:1285) |
| 6 | Confirmed | decisions.md:17 "Web audio runs in the worklet from a metered module"; engine.md:1407, 1412. soundcraft.md:614–618: "renders on the page's main thread… Moving the web mixer into an AudioWorklet is an app change outside L1". loopcraft.md:161–163: "wherever the web render runs" |
| 7 | **Refuted** | engine.md:598 limits checkpoints to pooled stream state. engine.md:606: the audio instance "is never checkpointed". kinds.md:192: "Audio: the pre-grown instance memory, never checkpointed". The two chapters agree |
| 8 | Confirmed | Effect: kinds.md:1809, kinds.md:1937, ui.md:769. Element: soundcraft.md:70, soundcraft.md:817, loopcraft.md:67. Grants: kinds.md:1937 "None: the clip is the kind input" against permissions.md:146 |
| 9 | Confirmed | kinds.md §2.6 hosts `asset.source` in every app but one, with `files` for a picked folder. soundcraft.md:74 and loopcraft.md:70–71 drop it: "need `network`" |
| 10 | Confirmed | kinds.md:1854: `inference@1` first hosts "EC, FC, PC, LC, WC". loopcraft.md:302 builds stem separation from "`job` + `asset.model`" with no model slot in its §2 |
| 11 | Confirmed | decisions.md:51 makes `anim@1` a registry extension; decisions.md:72 lists "add `anim@1` to section 3.2" as pending. kinds.md §3.2 has 40 rows and none is `anim@1` |
| 12 | Confirmed | soundcraft.md §4.9 and loopcraft.md §4 keep foreign plugin formats in process. RULES.md rule 1: "One plugin system: ours". 00-spine.md:160: no in-process native tier. persistence.md:1092 marks foreign inserts "unavailable" |

Added here.

| # | Files | What each says |
|---|---|---|
| A1 | sdk.md §§5.14, 7.6 · permissions.md §2 · document-api.md §5 | sdk.md:1590 and 2047: writing own placement data is `common::OwnData`, permission "none". permissions.md:146: "in a transaction with `document.edit`". document-api.md:536–537: "must declare `document.edit`" |
| A2 | kinds.md §4 · sdk.md §7.6 · soundcraft.md §3.13 | kinds.md:1937, case 30: permissions "None". sdk.md:2053: `media::Samples` needs `media.read`. soundcraft.md §3.13: the clip editor uses scoped `media.read` |
| A3 | soundcraft.md §9 · engine.md §10 · native.md §9 · decisions.md | soundcraft.md:823 "native for libraries over ~3 GiB resident… memory64"; soundcraft.md:826 "Native for library size". engine.md:1180: 128 MiB. engine.md:1192: 1 GiB for all plugins. native.md:892: 512 MiB. decisions.md:11: no memory64 |
| A4 | kinds.md §1.7 · soundcraft.md §4.3–4.4 | kinds.md:214: each processor may use 25% of the block at p99. soundcraft.md:569: the whole graph gets 50%. soundcraft.md:585 counts a call that "exceeded its share" and defines no share. Three processors at the kinds limit exceed the graph budget |
| A5 | soundcraft.md §3 · sdk.md §5.9 · decisions.md | soundcraft.md:193–194, 249 define stream slots and `streams()`. sdk.md §5.9 has neither. decisions.md:59 makes sdk.md "the single author-facing API" |

Confirmed: 11 of the file's 12, plus 5 added. Refuted: 1.

## 7 Sources

All web sources were read on 12 December 2026 through search results and page excerpts, not full downloads.

| Id | Source |
|---|---|
| S1 | https://www.fabfilter.com/help/pro-q/using/processingmode |
| S2 | https://support.spectrasonics.net/manual/Keyscape/11/en/topic/system-recommendations |
| S3 | https://support.spitfireaudio.com/en/articles/11815936 |
| S4 | https://www.soundonsound.com/reviews/spitfire-audio-bbc-symphony-orchestra |
| S5 | https://www.spitfireaudio.com/pages/product-comparison |
| S6 | https://www.toontrack.com/product/superior-drummer-3/ |
| S7 | https://valhalladsp.com/faq/installation/how-do-i-download-the-plugins-and-authorize-them-with-the-keyfile |
| S8 | https://professional.dolby.com/product/dolby-atmos-content-creation/dolby-atmos-music-panner/ |
| S9 | https://xferrecords.com/products/serum-2 |
| S10 | https://www.soundonsound.com/news/spectrasonics-omnisphere-3-arrives |
| S11 | https://www.izotope.com/en/learn/rx-12 · https://www.soundonsound.com/news/izotope-rx-12-here |
| S12 | https://www.soundonsound.com/reviews/izotope-ozone-12-advanced |
| S13 | https://oeksound.com/manuals/soothe3 |
| S14 | https://www.soundonsound.com/news/novation-unveil-flkey-2 |
| S15 | https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/playlist_stemseparation.htm |
| S16 | https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/plugins/VFX%20Sequencer.htm |
| S17 | https://neuraldsp.com/plugins/archetype-plini |
| S18 | https://u-he.com/downloads/manuals/plugins/diva/Diva-user-guide.pdf (through indexed excerpts) |
| S19 | https://help.antarestech.com/hc/en-us/articles/47967370217620-AutoTune-2026-Release-Notes |
| S20 | https://www.soundonsound.com/news/antares-release-autotune-advanced |
| S21 | https://www.soundonsound.com/news/scaler-music-introduce-scaler-3 |
| S22 | https://www.uaudio.com/1176-collection.html |
| S23 | https://www.avid.com/plugins/ara-plugins · https://www.avid.com/resource-center/synthesizer-v |
| S24 | https://support.native-instruments.com/support/solutions/articles/69000879768-what-is-dfd- |
| S25 | https://www.fabfilter.com/help/pro-l/using/oversampling · https://www.zzounds.com/a--3978574/item--FABPROL |
| S26 | https://rekkerd.org/?p=48497 · https://www.voxengo.com/press/voxengo-span-2-6-fft-spectrum-analyzer-plugin-released-247/ |
| S27 | https://www.spitfireaudio.com/bbc-symphony-orchestra-discover/ · https://spitfireaudio.zendesk.com/hc/en-us/articles/4404661113885 |
| S28 | https://www.musictech.com/reviews/wavesfactory-trackspacer-review/ |
| S29 | https://vital.audio/ · https://forum.vital.audio/t/text-to-speech-only-online/3335 |

Design files read in full: audio.md, decisions.md, 00-spine.md, apps/soundcraft.md, apps/loopcraft.md. Read in the
cited sections: kinds.md §§1.5–1.7, 2.5, 2.6, 2.8, 2.10, 2.13, 3.1–3.2, 4; sdk.md §§5.9, 5.14, 6.4–6.5, 7.6–7.8;
engine.md §§6, 8, 10–13; compute.md §§8, 9, 14–15; native.md §§1, 4, 8, 9, 11; permissions.md §§2, 6, 9, 13;
persistence.md §§2, 4, 9, 15; document-api.md §§5, 7.7, 10; ui.md §§3.5, 6.1–6.3; research/engine-perf.md §§2, 7;
RULES.md rules 1 and 16.

What I could not check:

- Rows 7, 24 and 26 of §2: no source found.
- Parts of rows 12, 19, 23, 27, 28 and 29 of §2, as marked.
- G-AUD-15: not retested against document-api.md §7.7.
- Every figure in §3.3 and §3.4 marked as an estimate is my arithmetic, not a measurement. Nothing was run.
- LoopCraft code facts: the app plan marks them "from study, not verified", and I did not open the app's source.
