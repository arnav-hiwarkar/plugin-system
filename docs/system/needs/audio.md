# Audio production in Logic Pro, Pro Tools and FL Studio

12 December 2026 · Research for the design, not a plan of record · Part of `docs/system/needs/`, under [the spine](../00-spine.md)

The [current workflow review](checks/audio-contract.md) reassesses the 30 rows and the grouped inventory
under D120–122. Pass 24 adds [300 individual tests on paper](checks/audio-workflows.md).
Keep the original verdicts and proposed gaps below as the research baseline.

## 1 Summary

- Nothing in the design is built. These verdicts cover proposed workflows, without binary or sound compatibility.
- Of 30 teardowns, 5 are Buildable, 14 Buildable with a named loss and 11 Blocked.
- The 300 source rows divide into 34 covered directly and 266 classified in §4. Several products occur twice.
- Keep D9 for bounded inserts, internal modulation and live notes. A guarded call can still miss the device deadline.
- A 64-frame block at 48 kHz buys 1.33 ms. Two serial Native nodes add 2.67 ms before device and algorithm delays.
- A helper cannot make a vendor's disk workers, activation daemon, device driver or window legal in the sandbox.
- The missing sampler contract is how a future voice requests, receives and keeps the right decoded pages.
- The missing clip contract is who owns the source map, edit generations and playback after a cut.
- A live processor cannot use the inference service. Split learned analysis from the live path or render ahead.
- First exercise a keyed EQ, an expressive synth, a step sequencer, a streaming drum kit and a pitch editor.

## 2 Inventory check

### What counts as evidence

I compared the [Logic-led inventory](../../redesign/apps/soundcraft.tsv), [post-production
inventory](../../redesign/apps/soundcraft-protools.tsv) and [pattern inventory](../../redesign/apps/loopcraft.tsv)
with the accompanying [SoundCraft](../../redesign/apps/soundcraft.md), [Pro
Tools](../../redesign/apps/soundcraft-protools.md)
and [LoopCraft](../../redesign/apps/loopcraft.md) studies. Each contributes 100 workflows. The older needs and access
columns mix built-ins, products, standards and host features. The unit here is a user task on the new contracts.
The hard cases H24–H30 are in Part 4 of [requirements](../research/requirements.md). Part 5 adds useful
cross-app tests, especially B03, B05, B07 and B08. Its earlier worker assumption for all audio is obsolete under D9.

| Signal on the read date | What it supports | Bias |
|---|---|---|
| [M1] Wolflow, all time, 82,307 projects | Pro-Q 3, Kickstart and VintageVerb lead. Serum, Nexus, Ozone 11, ValhallaRoom and Pro-Q 4 are also in the first ten. Keep old-session and new-author cases separate. | 74.5% FL Studio, 6.6% Logic, 1.9% Pro Tools. Only 19 users shown for Kickstart. Repeated placements and templates can dominate. |
| [M2] Plugin Boutique bestseller section | Scaler 3, Decapitator, ZENOLOGY PRO and KORG Collection 6 were listed. A single-instrument test misses suite installation and recall. | Retail shelf during promotions. No unit counts, time window or all-channel ranking. |
| [M3] Avid's integrated editors and processing rules | Melodyne, RX Spectral Editor and Synthesizer V justify testing clip attachments and handles apart from inserts. | Compatibility evidence, no adoption rate. |
| [M4] Apple validation and [M5] Image-Line legacy manual | Discovery failures are operator workflows. Minihost Modular is explicitly retired in the manual. | Neither is a core DSP workload. |

**Add rows** for Kickstart retrigger and old VolumeShaper4 sessions, ValhallaRoom, ZENOLOGY PRO bank recall and
KORG collection updates [M1–M2]. Add a lyric-to-note vocal editor such as Synthesizer V [M3] and a layered
separation tool such as SpectraLayers [M6]. Separate the UAD-2 1176 from the native SC071. Add Renaissance Compressor,
Trackspacer, Keyscape, BBC Professional, Plini X and Komplete Kontrol [03,04,07,08,13,14,29]. Test managed presets
and hardware browsing separately from LP078. Add a dedicated host scan failure, quarantine and rescan row [M4].
These are additions to the study, without assigning official row IDs.

**Refresh** SC054 to cover Omnisphere 3 and keep 2 as a recall case [12]. Keep SC082 Core separate from
Professional's selectable signals [14]. Retain LP020 only as a legacy host case [M5]. Expand LP039 with the
six-stem option [26]. RX 12, soothe3 and FLkey 2 have public documentation [18,M9,28]. Rename SC072 to
StudioVerse Audio Effects with a StudioRack recall case [M10]. Keep SC065 and LP086 for the two-mode workflow.
Add a separate test for the unified AutoTune product described in the newer release notes [M11].
SC032–037, LP019, LP032–038 and LP093–099 include app features and protocols.
Their presence cannot be counted as evidence that a third-party entry can implement them.

### How to read the sheets

Bracket numbers identify public sources in §9. Product actions and product quantities come from those sources.
Needs, resource estimates, proposed saved fields and failure behavior below are engineering deductions. The latter
describe the proposed Craft host. There is no assumption about how another host recovers an absent binary.

**Buildable** means the described production task has a contract. **Buildable with a named loss** keeps a useful
main workflow but drops an identified feature. **Blocked** means the defining result cannot be promised. All
three assume a willing author with rights to the algorithm and content. Exact preset compatibility, activation and
CPU performance require separate evidence. A local redesign can be feasible while the shipping commercial port
is refused. The same rule applies to first-party built-ins. A host feature has no guest verdict in §4.

The following references apply to every sheet. S and L refer to [SoundCraft](../apps/soundcraft.md) and
[LoopCraft](../apps/loopcraft.md). A section number on a letter names that chapter. The [decisions](../decisions.md)
and spine take precedence. App slots are proposals. L §§1,6,8 explicitly need source verification and the UI move.

| Reference | Contract inherited wherever used |
|---|---|
| K | [Kinds](../kinds.md) §§1.5–1.7, 2.5, 3.2. Version 1 throughout. Bind required extensions per slot before code runs. S/L §2 gives the actual proposed slots. |
| C | [Compute](../compute.md) §§8–9,14 and [SDK](../sdk.md) §§2–5.9. Kernel means guarded Wasm live, one prepared placement and linked DSP. Session means Wasm off the callback. Graph services in jobs run via session calls. No audio Shader path. |
| E, N | [Engine](../engine.md) §§6,8,10–13 and [Native](../native.md) §§1,7–9,11. Native always requires the separate `native` grant and an admitted desktop profile, even when only an alternative. |
| D | [Document API](../document-api.md) §§1,3,5,7.7,8,10. None means no document calls. Common means placement data. Family means audio reads or staged edits. App means additionally exposed commands. These are independent of adoption levels L0–L3 in spine §13. |
| P | [Permissions](../permissions.md) §§1–4,6,9,13. None covers routed inputs, declared controls and private settings. `files` is always a picker handle. `document.read` for metadata, `media.read` for extra samples, `document.edit` for transactions. Grants attach to the session entry doing the work. |
| U | [UI](../ui.md) §§2–4,6,9,12,15 and K §2.8. Inspector means `ui.inspector` in the plugin window. Instrument page means `ui.page` in `instrument-window`. Dock means `ui.panel`. Generated controls at L1, custom views at L2. |
| F | [Persistence](../persistence.md) §§2–9 and S/L §7. Every placement pins kind, state version, package version and digest. Store stable parameter IDs, lanes and seed. Keep unknown bytes. Opening runs nothing. A matching freeze plays, else affected audio buses go silent. Dry bypass is explicit. Block affected final output without matching coverage. |
| F notes, F job | F §4 and K §§2.5,2.10. Keep instrument input notes. Missing note transformers use saved results or reset and pass input with notice. Block unverified transformed output. Missing jobs leave committed native edits intact. Pending results cannot publish. |
| Program | D32, P §2, F §§2,9 and S §3.8. A session writer needs `document.edit` for same-package typed placement data. The processor gets only committed inputs. Presets use `asset.preset` (K §2.13). No transaction for signal history. |

### Reality check on D9

**The callback has one deadline.** S §§4.2–4.5 targets half the device period for the whole graph. K §1.7 permits
a p99 of one quarter per processor. Three serial processors at that limit already consume three quarters.
At 96 kHz and 64 frames, the entire period is 667 µs and that graph share is 333 µs. One millisecond epoch ticks
cannot contain a bad call inside it. A trap prevents a permanent hang and can still ruin the take. An allocation
counter in the SDK cannot see a custom allocator recycling a private arena. Seal growth, bound work and measure
worst blocks, including faults. A legal loop doing too much DSP suffices to fail.

The [local engine study](../research/engine-perf.md) §§2.3,7 reports a guarded biquad at 1.28 times native for
64 frames. A tiny synth and a filter do not establish a convolution, library or 16-channel mastering budget.
D3 permits SIMD128, four f32 lanes, without relaxed SIMD, threads, shared memory or memory64. Vectorize independent
voices, channels or bins. A single feedback loop often depends on its own previous sample. Wider native code,
threaded voice engines and special math need separate measurements. Diva's manual even warns that enabling both
host and instrument parallelism can hurt [M7]. S §4.5 schedules placements across cores, leaving one heavy voice
engine serial. Simultaneous live and bounce playback also require disjoint signal histories.

Diva's circuit simulation and zero-delay feedback [M7] and Sytrus's FM matrix and unison [M8] make useful tests
alongside §3.9. For SC058, vary solver work with resonance and accuracy, cap iterations and test finite output
at the cap. For LP044, order operators by dependency, bound feedback and test a change to the modulation ratio
at a nonzero offset. Internal phase modulation remains sample synchronous. Neither case should use a host
control link between operators. Both are Kernel candidates. Retaining a nonportable solver may force Native.

**The cost of Native.** N §8 fixes a quantum B. Each serial process boundary costs B/R seconds at rate R.
At 48 kHz, 128 frames add 2.67 ms, 512 add 10.67 ms. Parallel branches pay the maximum path delay. Look-ahead,
conversion filters, interfaces and outboard round trips add their own delays. The four-slot rings add capacity,
not permission to play late. A 64-frame helper must be validated and ready below 1 ms at p99.9 for N's 75%
target, maximum below 1.33 ms and zero misses for an hour under load. That includes copying, dispatch and wakeup.
At a late block, ramp to aligned dry or instrument silence, invalidate stale work and fail offline publication.
S §4.8 requires user acceptance on monitored, armed tracks. Delay compensation cannot advance a live player's hand
[M12].

| Class | Path I would offer | Refusal |
|---|---|---|
| Filters, internal LFOs, delays, modest synths, arps | Kernel, with measured rate, layout, voice and quality limits | No helper for same-block note output. Refuse the live configuration if it misses. |
| Wide high-order filters, long multichannel convolution, dense analogue or granular engines | Kernel first. Native required to reuse a machine-only SIMD backend or when only it meets the admitted budget. | A failed helper budget leaves freeze or offline only. No evidence that every instance in any class needs Native. |
| Large commercial samplers | Native for nonportable decoders or script engines that can take memory inputs. A portable player can use Kernel with host streaming. | Neither path admits an unchanged vendor disk pool, JIT or account manager. |
| Neural separation, learned restoration and polyphonic analysis | Job with host inference if the model fits. Native offline for otherwise indispensable CPU libraries or custom operators. | No service calls from a live processor. Native cannot grant a GPU driver or new file rights. |
| Hardware DSP, surface scripts, external renderers, native plugin wrappers | A host integration or a separate product decision | Neither processor path supplies these rights. |

### Size and timing tests

- S §§3.2–3.7 require explicit speaker roles, planar f32, key and aux routing, a fixed generation delay and tail.
  S §4.6 compensates every join up to 2²⁰ samples. Verify dry, key, return and print with simultaneous impulses.
  Reprepare structural controls. Align both generations before a 5 ms fade. A fade between unequal delays combs.
- D53's processor clock has 705,600,000 ticks/s, exactly 14,700 per sample at 48 kHz. Keep LoopCraft's musical ticks
  separate. S §3.5 orders simultaneous events by type. L §3.2 turns pattern identities into sounding identities. Keep
  automation in plain units, per-note offsets separate, and tempo changes sample-stamped. Test duplicate pitches,
  same-offset retriggers, sustain, note theft, 1,024 outstanding notes, overflow and stop. Check every release.
- D10 puts cross-placement controls in the next block. If a 64-sample stream precedes a 7-sample loop fragment,
  the receiver cannot consume 64 values in seven frames. Define the control clock independently of call sizes.
  Internal modulation and a routed audio key can affect the current sample.
- U §§1,3.5,4,15 and S §3.12 allow host-drawn meters at display rate. A 60 Hz frame is 16.67 ms. At 64/48k
  there are 750 blocks/s. The latest frame discards about 11 or 12 updates between draws. Accumulate peaks and
  loudness before publication. A 4,096-float feed is 16 KiB. Two fill the 32 KiB per-block allowance. Copying the
  maximum every block costs 24.576 MB/s per placement, even if only 60 updates/s are seen. Hide and throttle.
  Repainting a full 1,920 × 1,080 RGBA8 bitmap 60 times/s would move about 498 MB/s. Use retained paths, curves,
  hit targets and host animation. A canvas shader needs a fallback under D6.
- F §2 allows 1 MiB opaque state, 8 MiB placement frame, 16 MiB typed data and 64 MiB aggregate decoded frames
  and placement data. Four full-size blobs leave no room for their records. Use external immutable dependencies
  and managed renditions. E §10 and P §13 start a processor at 128 MiB. N §9 initially caps a helper at 512 MiB
  including code and stacks. None is a multi-gigabyte library allowance.
- One minute of stereo 48 kHz f32 is 23.04 MB. D §10 defaults session reads to 4 MiB. Read bounded windows,
  keep overlap and source time, and commit only after rechecking revision and permissions. S §3.13 allows offline
  per-clip or continuous processing. Pro Tools' handle availability varies by mode [M3]. Never assume extra audio.
- Preserve bank selection, program dependency versions, macro mappings and empty reference slots. F §9 defines
  a single `.craftpreset`. D54 specifies TOML at authoring and the packed preset at runtime. It cannot be assumed to
carry external samples or convert proprietary banks. No DSP
  instance should parse a picked file, load a preset or authorize an account during playback.

## 3 Teardowns

The public workflow precedes the proposed implementation. The gap numbers refer to §6. A secondary path in a
sheet is conditional on its own binding. No alternate silently replaces a missing feature.

### 3.1 FabFilter Pro-Q 4 · SC038 LP088

**Anatomy** [01] Insert on two tracks. Sketch a bell, turn it into a dynamic cut and choose the key. Compare spectra,
find masking and change the other track from the instance list. Switch between zero latency and linear phase. The
published 44.1 kHz linear settings span 3,072 to 66,560 samples. Spectral bands use linear processing. The vendor
supports .ffp presets and a personal key.

**Needs** Main and external audio, band shape, stereo placement, phase, automation and detector timing in. Filtered
audio, band activity and spectra out. Reserve up to 24 band identities. A visible list cannot imply permission to hear
or edit every other track. At maximum delay a dry path needs about 1.51 seconds of alignment.

**Build sheet** K §2.5 `audio.effect` on both insert slots, `sidechain@1`, `telemetry@1`, Kernel filters and FFT. S
§§3.6–7,4.6 fix latency per generation. No document access for one EQ. U inspector, curve and spectrum. A dock with
`taps@1` plus `media.read` in S can compare selected buses at reduced rate. D family and `document.read` list inserts.
Save stable bands, lane IDs and phase under F. No other placement's internal detector comes with a tap.

**Verdict** Buildable with a named loss. Independent EQs work. Linked instance editing and internal spectral sharing
need G-AUD-07. Importing old banks needs G-AUD-02.

### 3.2 FabFilter Pro-L 2 · SC039

**Anatomy** [02] Put the limiter on the final bus, raise gain, choose style and ceiling, adjust attack, release and
look-ahead. Check true peaks and loudness, then choose oversampling and output dither. The manual offers up to 32× and
a license key.

**Needs** Audio, sample rate, channel linking and automation control limiting. Return aligned audio plus peak,
loudness and reduction history. A 64-frame stereo block at 32× presents 4,096 internal channel-samples before filter
work. True-peak checks, detector delay and oversampling filters must all agree with the wet delay.

**Build sheet** K §2.5 `audio.effect`, `telemetry@1`, S master or L final mixer insert. Kernel with preallocated rate
converters and look-ahead. S §§3.7,3.11–12, offline activation for higher quality. U inspector with meters. None for D
and P. Save ceiling, style, channel links, quality and dither seed under F. Recalculate delay before bounce. A second
gain stage or rate change after dither defeats the intended output.

**Verdict** Buildable with a named loss. Limit and meter locally. No binding to the last quantization stage or
guarantee against double dither, G-AUD-17.

### 3.3 Waves Gold, Renaissance Compressor · addition

**Anatomy** [03] Choose the compressor from the bundle, lower threshold, set ratio and recovery, compare Opto and
Electro behavior and Warm versus Smooth coloration. Level-match while watching reduction. Waves Central activates
licenses to a computer or USB storage.

**Needs** Read routed samples and parameter changes. Write linked audio and a gain-reduction trace. Keep detector
envelope, release memory and coloration state per channel group. A bundle purchase and a track's single insert have
different lifetimes. Do not make the USB path a sample dependency.

**Build sheet** K §2.5 `audio.effect` with `telemetry@1` on S/L inserts. Kernel detector, gain and saturation with
bounded history. U generated controls and meter under S §3.12. D none, P none. F stores parameters and preset,
rebuilds envelopes on reset and preserves either channel's alignment. A package may contain multiple independent
entries under spine §3.

**Verdict** Buildable with a named loss. The compressor fits. Central-managed entitlement and portable USB activation
have no equivalent, G-AUD-03.

### 3.4 Wavesfactory Trackspacer · addition

**Anatomy** [04] Insert on backing music. Feed the vocal as key. Set amount, limit the active frequency range and
adjust attack and release. Audition the key and move processing toward mid or side. The manual describes an inverse
32-band response and local registration.

**Needs** Key and music must refer to the same sample even when the vocal path contains a latent insert. Extract a
smoothed band envelope from the key. Write attenuated music and two curves. Disconnecting a required key must be
visible. Use SDK §5.9.2's connection flag to distinguish an absent route from a silent singer.

**Build sheet** K §2.5 `audio.effect` with `sidechain@1` and `telemetry@1`. Kernel bank and internal envelope, no
cross-plugin control link. S §§3.2,4.6 and L §3.5 negotiate a required key and align it. U inspector, two plots. D
none, P none on both bound buses. F saves key binding, limits, amount and stereo mode. Check a bypassed latent key
with clicks.

**Verdict** Buildable. The host binds an explicit key before playback. No need to expose the entire mixer to a DSP
entry.

### 3.5 Valhalla VintageVerb · SC068

**Anatomy** [05] Insert on an aux, feed several tracks, select a mode and color, adjust timing and decay and blend the
return. Changing mode changes algorithm. Color also changes processing. The Cathedral discussion explicitly connects
the design to delay memory. Valhalla distributes a keyfile.

**Needs** Input samples and time controls drive a stateful stereo tail. Return a wet bus even after all sends go
quiet. Treat feedback, diffusion, modulation and damping history as transient. Size delay memory from the admitted
rate and longest supported delay. Never cut the tail merely because the source ended.

**Build sheet** K §2.5 `audio.effect` in S aux or L insert. Kernel delay network, S §§3.3,3.7,3.11. Preallocate each
supported mode or swap generations. Generated controls with `asset.preset` need no D or P. F saves mode, color, decay
and wet mix. Declare a conservative tail or Infinite with an explicit bounce end. A matching frozen return includes
the decay.

**Verdict** Buildable. A local algorithmic send and its tail fit. No claim of bit-identical emulation or an exact
commercial keyfile reader.

### 3.6 Soundtoys EchoBoy · SC066

**Anatomy** [06] Sync to the song, select single, dual, ping-pong or rhythm operation, place taps and adjust feel,
feedback and saturation. Save a style for reuse. The style editor separates feedback coloration from output drive.
Soundtoys documents code redemption and iLok licensing.

**Needs** Main stereo audio, tempo, transport changes and tap edits drive fractional reads and nonlinear feedback.
Return stereo repeats and preserve spill across ordinary blocks. Size the delay for the slowest admitted tempo. Smooth
tap changes and test tempo jumps and seek reset separately.

**Build sheet** K §2.5 `audio.effect` in S/L insert. Kernel with S §§3.5,3.7,3.11. U inspector with rhythm grid. D
common, Program for tap arrays, `document.edit` only on the editor. F saves timing, taps, style and automation, with
tail coverage. Local `asset.preset` can recall the complete setup.

**Verdict** Buildable with a named loss. Repeats and saturation fit. Independent style-bank interchange and vendor
licensing remain outside the local preset, G-AUD-02 and G-AUD-03.

### 3.7 Neural DSP Archetype Plini X · addition

**Anatomy** [07] Monitor guitar, choose amp and effects, move virtual microphones, load an impulse response or
transpose by up to an octave. Record while listening. The product lists six virtual microphones and requires an iLok
account and License Manager. Do not infer a particular neural model from the brand.

**Needs** Low-latency input, pedal changes, amp parameters and cabinet response in. Processed audio, tuner and levels
out. Nonlinear shaping, cabinet convolution and optional pitch conversion compete on the same serial path. Even with
zero look-ahead, an inserted helper costs a quantum.

**Build sheet** K §2.5 `audio.effect` with `telemetry@1`, S/L matching-layout insert. Kernel first. Native only for a
measured machine-only backend, N §§1,8. A `job` with `files` and Program under D common prepares chosen IR data
off-thread. U inspector and cabinet canvas. F retains controls, IR digest and approved dependency, never an ambient
path. Refuse a missing IR.

**Verdict** Buildable with a named loss. A bounded local rig fits. Existing iLok integration does not, G-AUD-03.
Native-only monitoring incurs G-AUD-04. Test mono-to-stereo routing under G-AUD-09.

### 3.8 Universal Audio 1176 Legacy on UAD-2 · addition

**Anatomy** [08] Choose the DSP-only Legacy variant. Drive input, set attack, release and ratio, then match output
while checking reduction. A DAW sends audio to hardware and receives it back. Apollo Console monitoring uses a
different path. Authorization includes registered hardware. SC071's UADx case cannot test this.

**Needs** Reserve a specific device, DSP capacity, clock and live channels. Match round-trip and algorithm delay to
the print. Surface disconnection and capacity refusal. Recall parameter values independently of ownership of the
device. A software model changes the defining execution path.

**Build sheet** Closest shape is K §2.5 `audio.effect` with `telemetry@1` in S/L and U inspector. D none. Kernel can
simulate compression. Native plus `native` still has no driver access under N §1. P §§2,9 defer `devices`. F would
need settings, route identity and a timed print. No valid live binding today. Never reinstate a hardware lease from a
session.

**Verdict** Blocked. No accelerator reservation, clock and return protocol or qualified real-time print, G-AUD-11. A
helper would add its own block before hardware delay.

### 3.9 Xfer Serum 2 · SC060 LP073

**Anatomy** [09] Start from a patch, choose among wavetable, sample, multisample, granular and spectral sources on
three main oscillators. Convert a sample to a table, route modulation, play the arpeggiator and adjust effects. Serum
2 reads older .fxp presets. Machine authorization has a downloadable license path.

**Needs** Read note identity, pitch, expression, parameter ramps, tempo, tables, sample zones and matrix. Emit sound
and visible envelope and oscillator activity. As a stress case, 16 notes × 3 oscillators × 8 unison voices × 64 frames
is 24,576 oscillator steps before filters, grain overlap or oversampling. This is a fixture, not a vendor CPU figure.

**Build sheet** K §2.5 `audio.instrument`, `note-expression@1`, `modulation@1`, `telemetry@1`, optional `streaming@1`.
Kernel SIMD over voices. S §§3.5–6,3.9, L §§3.1–2. U instrument page and table canvas. A `job` with `files` imports
picked audio. D common, Program with `document.edit` stores table edits, zone references and matrix. F keeps macros,
note lanes and freeze. A proprietary vector engine may require Native at the cost in §2.

**Verdict** Buildable with a named loss. A resident synth fits. Large streamed multisamples and seamless old-bank
recall do not, G-AUD-05 and G-AUD-02. No proof of full editor speed or voice count.

### 3.10 Vital · SC063

**Anatomy** [10] Browse patches by tag, set spectral warp, route an envelope or audio-rate oscillator to a target and
play overlapping MPE notes. Watch individual modulation paths. Paid content includes extra wavetables and LFO shapes.
Text-to-wavetable uses a web service. Filter frequency modulation here must follow the internal signal, including
within a block.

**Needs** Read per-note pressure, pitch and timbre, velocity, aftertouch, wavetable and host ramps. Write audio plus
animated control and waveform data. Keep per-voice phase and modulation local. Sending a modulator through D10 would
audibly shift the result. Test repeated keys on different channels.

**Build sheet** K §2.5 `audio.instrument`, `note-expression@1`, `modulation@1`, `telemetry@1`. Kernel internal sample
loop. S §§3.5–6,3.9, L §3.2. U instrument page, hit targets and feed-backed curves. D common, Program with
`document.edit` for matrix and shapes. `files` for user banks. F stores references, base controls and mapping, never
the instantaneous offset.

**Verdict** Buildable with a named loss. Synthesis and MPE fit. No portable indexed bank with live, per-voice editor
bindings across every view, G-AUD-02 and G-AUD-07. The online text tool is unavailable under G-AUD-20.

### 3.11 Native Instruments Kontakt 8 · SC050 LP077

**Anatomy** [11] Install or activate a library in Native Access. Browse instruments, load a multi, select MIDI
channels and separate outputs, play scripted articulations and recall snapshots. The user manual describes .nki
instruments, .nkm multis, .nkb banks and disk playback that preloads attacks. It also exposes multiprocessor settings.

**Needs** An arbitrary note can immediately start several zones. Resolve velocity layers, scripts and round robins
before reading tails. At 200 stereo voices of f32 at 48 kHz, decoded demand is 76.8 MB/s before pitch-up, crossfades
and extra microphones. Even a fast disk cannot predict the first sample of a live random note. Keep attacks resident.
Loader progress, cancellation, purge and unresolved samples belong outside the voice loop.

**Build sheet** K §2.5 `audio.instrument`, `streaming@1`, `multi-out@1`, `modulation@1` and `note-expression@1`. S
§§3.9,8.1 K9 and L §3.5 route returns. Use Native for a nonportable decoder accepting buffers, Kernel for bounded
voices. U instrument page, D common Program and `files` on a library job, `document.edit` for zone changes. F saves
multi, snapshot and content identities with per-output freeze. K §3.2 `scripts@1` does not cover instruments. Native
cannot start the vendor's loader.

**Verdict** Blocked. G-AUD-05 lacks a playable page protocol. G-AUD-02, G-AUD-03 and G-AUD-19 also prevent commercial
library and instrument-script reuse.

### 3.12 Spectrasonics Omnisphere · SC054 LP075

**Anatomy** [12] Choose patches and a Multi, layer parts by MIDI channel, mix and recall the setup. The architecture
guide describes eight parts, streaming samples, granular and FM synthesis. The newer version 3 browser separates
patches and multis. Licensed Keyscape sounds can also be authorized inside the instrument.

**Needs** Read per-part notes and controller streams, tempo, patch graphs and source audio. Mix audio and independent
returns while changing sounds. Random grain starts defeat simple sequential prefetch. A held layer should not suddenly
reference another patch's sample pages. Track readiness and retain old resources through release.

**Build sheet** K §2.5 `audio.instrument`, `multi-out@1`, `streaming@1`, `modulation@1`, `telemetry@1`. Kernel for a
bounded resident oscillator program. Native for required machine-specific sample code. U instrument page with browser
and mixer. D common, `job` with `files` and `document.edit` installs a Program, S §§3.3,3.8. F pins part maps,
controllers, FX and external identities. Freeze all returns from a coherent preset generation.

**Verdict** Blocked. A small FM patch is insufficient for the multi-library workflow. G-AUD-05, G-AUD-02 and G-AUD-03.
The eight-part evidence describes the documented architecture, not an audit of every v3 mode.

### 3.13 Spectrasonics Keyscape · addition

**Anatomy** [13] Load a grand or electric keyboard, select a variation, adjust character and effects, then sustain a
dense passage. Choose stand-alone library content or use an authorized installation inside Omnisphere. The vendor
describes roughly 80 GB for Full and 29 GB for Lite on Mac. Lite includes fewer keyboards.

**Needs** Read velocity, releases, sustain controller and repeated pitches. Output piano and release tails without
stealing the held pedal layer too early. Keep attack frames available before reporting ready. After pedal-up many
releases may start at the same sample. Test that burst with simultaneous note-on and background patch replacement.

**Build sheet** K §2.5 `audio.instrument` with `streaming@1`, S §§3.5,3.9. Kernel voices, Native only for nonportable
memory decoder. U instrument page, velocity curve and library readiness. `job` plus `files` resolves a picked
installation off-thread. D common Program via `document.edit`. F saves variant, pedal response and library version. A
keyboard absent from Lite must stay missing.

**Verdict** Blocked. G-AUD-05 needs admission for attacks and releases plus generation-safe page reuse. Shared content
and entitlement also need G-AUD-02 and G-AUD-03.

### 3.14 Spitfire Audio BBC Symphony Orchestra Professional · addition

**Anatomy** [14] Load an orchestral part, select techniques, shape dynamics and mix microphone signals. The comparison
describes up to eight round robins and three dynamic layers for Core and Professional. Core has one signal.
Professional offers 20 and roughly 600 GB compressed. The FAQ describes a single-user license with two installations.

**Needs** Resolve switches, controller curves, transition context and randomized variants. A single musical voice may
spawn multiple sample streams. Preserve timing and phase across enabled microphones and release samples. Even four
stereo signals at the 200-voice stress rate above imply 307.2 MB/s of decoded data if all contribute. That is a
hypothetical load.

**Build sheet** K §2.5 `audio.instrument`, `streaming@1`, optional `multi-out@1` and `modulation@1`. Kernel for
mixing, Native if a proprietary codec requires it. S §3.2 and L §3.5 negotiate actual buses, not one output per
recorded mic by assumption. U instrument page. D common, `files` job and Program with `document.edit`. F retains
technique map, seed, mic balances and library digest. Freeze phase-related outputs together.

**Verdict** Blocked. No grouped readiness, seek preload or overflow policy for correlated voices under G-AUD-05.
G-AUD-02 and G-AUD-09 cover library identity and routing limits.

### 3.15 Toontrack Superior Drummer 3 · SC077 LP085

**Anatomy** [15] Install with Product Manager, select a kit and groove, route mixer outputs and drop recorded drum
audio into Tracker. Audition detected MIDI and blend replacement hits. The product page lists seven kits, more than
230 GB of samples and 35 mixer effects.

**Needs** Velocity and articulation events start close and room voices together. Deliver phase-coherent mixer buses,
tempo-locked grooves and editable trigger notes. Preserve choke groups, bleed choices and routing. A kit swap and
media analysis can be slow. Neither belongs inside a hit. Test a cymbal choke as its channel is muted and a room tail
still rings.

**Build sheet** K §2.5 `audio.instrument` with `multi-out@1` and `streaming@1`. Kernel for voices, Native for
machine-only decoding. K §§2.7,2.10 `job` and `command` with `preview@1` for detection and groove placement. D family
notes, `document.read`, `media.read`, `document.edit`, `files` for kit. U instrument page and PianoRoll. S §4.6, L
§3.5 align returns. F saves kit and mixer Program, F job keeps committed notes.

**Verdict** Blocked. A small kit and groove writer are feasible. The full instrument depends on G-AUD-05 and G-AUD-09.
Authorizing an existing installation also needs G-AUD-03.

### 3.16 Celemony Melodyne · SC064 LP087

**Anatomy** [16] Select several clips in Pro Tools and open the integrated note editor. Inspect note separations,
change pitch or timing and play in context. Move a clip or change timing in the DAW and continue editing. A track can
use Melodyne for tempo adjustment. Celemony documents account activation.

**Needs** Analyze source samples beyond a playback block. Keep note boundaries in source time and distinguish source,
region trim, project tempo and user warp. A cut may bisect a note whose detector needs context on both sides. Render
only dirty spans with overlap. Preserve separate edits on duplicates. A previous render is invalid as soon as a mapped
dependency changes.

**Build sheet** K §§2.5,2.8,2.10,3.2 suggest `audio.effect`, `job` and `ui.lane` with `clip@1` on each. U §6
`clip-editor` with PianoRoll. D family, `document.read`, `media.read`, `document.edit`. Kernel reads prepared spans
only, Native offline if required by the analyzer. S §3.13 and L §7 instead attach `element.object` at L3. F stores
model, warp, dependencies and aligned rendition. Never read a random file on the callback.

**Verdict** Blocked. G-AUD-06 must choose an owner and define split, copy, seek and revision rules before this can be
a live clip editor. A rendered correction alone loses the editable notes.

### 3.17 Antares AutoTune Pro 11 · SC065 LP086

**Anatomy** [17] Choose low-latency Auto mode on a vocal, select targets and retuning behavior or feed MIDI. Switch to
Graph mode for tracked pitch and time edits. The manual describes ARA2 workflows in Logic. AutoTune Central manages
license activation.

**Needs** Read mono voice, optional target notes and correction ramps. Write corrected audio, detected pitch and
confidence display. Decide fixed latency per mode. A low voice may need more analysis history than a single short
block. Graph edits also require a source waveform, time mapping, curve handles and random reanalysis.

**Build sheet** K §2.5 `audio.effect` with core note input and `telemetry@1` on S/L. Kernel with fixed history and S
§§3.5,3.7 delay reporting. None for D and P in Auto. U inspector with live trace. Graph adds `job`, `ui.lane` and
`audio.effect` with `clip@1`, D family and `document.read`, `media.read`, `document.edit`. F saves target and
settings. Preserve clip curves and covered correction render if supported.

**Verdict** Buildable with a named loss. Live correction is plausible. Linked Graph editing and Central licensing need
G-AUD-06 and G-AUD-03. Do not sell a helper as zero-latency monitoring.

### 3.18 iZotope RX 12 and RX Connect · SC048 PT003

**Anatomy** [18] Find a noise in the spectrogram, select it, listen and interpolate or attenuate the damaged area.
Compare before accepting. In the external Pro Tools workflow, send a selection through AudioSuite, repair in RX, send
it back and render. The integrated RX Spectral Editor is a distinct case [M3]. Product activation varies with account
and edition.

**Needs** Read selected channels, source offsets, neighboring audio and FFT window settings. A lasso picks
time-frequency cells. The edit needs complex phase and context beyond display pixels. Return exactly aligned samples
and preserve the original take. For a ten-minute stereo 48 kHz f32 source, process 230.4 MB in bounded chunks. Cancel
without publishing a half-repaired file.

**Build sheet** K §2.10 `job` with `batch@1` when needed. C §9 FFT and Kernel reconstruction off-thread. U dock with
Spectrogram and preview. S §§3.13,5.1, D family with `document.read`, `media.read`, `document.edit` and `files` only
on external export. F job keeps managed repair and undo. Optional `clip@1` needs G-AUD-06. Native offline for
unsupported analysis libraries only.

**Verdict** Buildable with a named loss. Local repair on SC048 works within bounded selections. PT003's external round
trip is blocked by G-AUD-20. Exact handle and audition semantics need G-AUD-15.

### 3.19 iZotope Ozone 12 Advanced · SC045

**Anatomy** [19] Play representative material to Master Assistant or load a reference. Compare the suggested chain,
change tone, width and dynamics, adjust a separated component with Stem EQ and set the Maximizer. The published
edition comparison assigns Stem EQ to Advanced. License management depends on the distribution channel.

**Needs** Read master channels, reference audio, level target and analysis span. Return a proposed chain plus metered
mastered audio. Preserve order and settings. A moving-window suggestion cannot silently mutate automation. Look-ahead,
limiter oversampling and separated sources need a common clock. No evidence identifies the vendor's exact models or
operator set.

**Build sheet** K §§2.5,2.10 `audio.effect` and `telemetry@1` plus `job` with optional `inference@1` and
`asset.model`. C §9 service for admitted models. Kernel local chain, Native offline for a required custom runtime. U
inspector and comparison dock. D family, `files` for reference or `document.read`, `media.read` for mix,
`document.edit` to accept Program. F stores target, ordered modules, result and matching print.

**Verdict** Buildable with a named loss. A fixed chain and offline assistant survive. No live service-backed Stem EQ
or guaranteed last output stage, G-AUD-08 and G-AUD-17.

### 3.20 Youlean Loudness Meter 2 PRO · SC091

**Anatomy** [20] Insert after processing, reset, play the programme, inspect integrated and short-term readings, true
peak and the history graph. Drop an audio or video file for faster analysis in PRO. The PRO product has its own
license.

**Needs** Read every sample and channel role, start and reset positions, transport discontinuities and optional file
stream. Emit unchanged audio and measurements. Maintain the gate and histogram even when hidden. Do not derive
integrated loudness by averaging the UI. Define whether replaying a section replaces its previous measurement.

**Build sheet** K §2.5 `audio.effect` with `telemetry@1` in analyser slot. Kernel reductions, U inspector or dock. S
§3.12 meters carry present results. D none, P none for insert. K §2.10 `job` plus `files` and C §9 decode for
supported files. F saves thresholds and layout. F job preserves exported results. A missing insert follows F even if
the host calls it an analyser.

**Verdict** Buildable with a named loss. Live summary and a fresh scan work. Seekable, continuous review history
across a closed view lacks a lossless channel, G-AUD-07. A transparent missing meter needs G-AUD-17.

### 3.21 Voxengo SPAN · SC092

**Anatomy** [21] Insert this free analyser on a bus. Choose FFT block size, overlap and display slope. Compare two
channels or groups, switch to mid/side and check correlation. A release note documents a 65,536-point option.

**Needs** Audio passes unchanged. Maintain overlap and smoothing independent of host partition size. A real
65,536-point transform has 32,769 unique bins including both endpoints. Those will not fit a feed. Reduce in the
processor to visible extrema and map frequencies to the current view. Keep the full transform for local analysis.

**Build sheet** K §2.5 `audio.effect` with `telemetry@1` on S/L analyser insert. Kernel incremental FFT using private
scratch, U inspector with two Spectrum feeds and correlation meter. S §3.12 and C §8. No D or P. F stores grouping,
window, averaging and slope. Do not require C §9's 16,384-point service from the callback. Test no-data and silent
channels.

**Verdict** Buildable. Two reduced traces and correlation fit the feed contract. Verify the largest private FFT
separately and watch the missing meter rule in G-AUD-17.

### 3.22 Dolby Atmos Music Panner · PT030

**Anatomy** [22] Assign audio objects, move a source in space and tempo-sync movement. Audition through the linked
Dolby Atmos Renderer. Dolby lists a Mac plug-in requiring Renderer 5.0 or later. A stereo preview of a pan position is
insufficient for delivery.

**Needs** Read object assignments, tempo, transport, channel roles and automation. Keep position metadata synchronized
with object audio through compensation, punch and offline export. Preserve object identity through track reorder. A
renderer must know the coordinate basis, interpolation, bed ownership and frame clock. Validate preview separately
from the delivered object master.

**Build sheet** K §3.2 `audio.effect` with `spatial@1` in S, U inspector with XY and height, Kernel for position math.
D family for selected lane read and write with `document.read` and `document.edit`. F preserves assignment and
automation. A reference downmix is preview only. S §3.2 lists speaker, discrete and ambisonic layouts, no object
transport. L has no promised spatial slot. P §9 defers `local-service`.

**Verdict** Blocked. G-AUD-14 lacks an object sink and metadata delivery contract. A helper does not grant renderer
access, G-AUD-20.

### 3.23 Scaler 3 · SC095 LP056

**Anatomy** [23] Detect chords from MIDI or audio. Explore scales, arrange a progression, audition voicings, then drag
captured MIDI to the arrangement. The product includes MIDI and instrument configurations and can host instruments and
effects on its own tracks. Its guide requires connectivity for license activation.

**Needs** Read selected notes or captured audio, key, tempo and meter. Emit performance notes to a synth and
optionally write a pattern. Preserve note length and articulation when crossing the tick and sample clocks. Store
chord choices and rhythm without replacing other channels. A chord sequence and the sound used to audition it are
separate dependencies.

**Build sheet** K §§2.5,2.7,2.10 `note.effect`, `command` with `preview@1` and optional `job` for audio detection.
Kernel live note mapping. D family notes with `document.read`, `document.edit`, `media.read` only for analysis and
`files` for MIDI import. L §5 or S §5.2 applies one NotePatch. U dock with PianoRoll and chord canvas. F notes and F
job. Route to a host instrument.

**Verdict** Buildable with a named loss. Note generation and committed MIDI fit. No guest scan or arbitrary nested
instrument hosting, G-AUD-13. Online activation needs G-AUD-03. A native command for insertion is safer than an
implicit file drop.

### 3.24 Image-Line VFX Sequencer · LP012

**Anatomy** [24] Connect the note source through the sequencer to an instrument in Patcher. Hold a chord, program note
selection, velocity and octave per step, choose restart behavior and play. The matrix has up to four pages of sixteen
steps. Fixed pitches also work as a step sequence.

**Needs** Read held notes, project clock, loop and pattern restart, current preset and step lanes. Emit sample-stamped
attacks and releases to the next instrument. A step extending beyond this call needs a pending release owned by this
placement. A seek, bypass or overflow cannot leave it sounding.

**Build sheet** K §2.5 `note.effect`, L §3.3 before the built-in arp, S §3.10 before the synth. Kernel, no extra
extension required. U inspector with bounded grid and generated choices. D common Program and `document.edit` for
pattern edits, no project read for playback. F notes stores step choices, gate and restart policy. Host chain takes
the place of a wired Patcher route for this case.

**Verdict** Buildable. The single-route pattern task has same-block note delivery. Test a 64-step wrap and a stop on
the last sample. A full modular graph is a different row.

### 3.25 Cableguys ShaperBox 3 · LP072

**Anatomy** [25] Draw a repeating level curve, split bands and set the timing. Trigger from MIDI or detect transients
in the main signal or external sidechain. Audition each band and change the shape against the beat. The manual also
describes FXP export and remote preset synchronization.

**Needs** Read audio, tempo position, note offsets, sidechain and a curve per band. Write shaped sound and timing
feedback. Keep crossover filters aligned, smooth control points and reset phase on the accepted sample. An external
modulation bus with a block delay would miss the requested transient.

**Build sheet** K §2.5 `audio.effect` with `sidechain@1`, `telemetry@1` and core note port. Kernel local envelopes. S
§§3.2,3.5–6 and L §3.5. U inspector with curve canvas and scope. D common Program and `document.edit` on the editor, P
none for playback. F pins curves, crossover and trigger mode. `control-out@1` is only relevant to a separate
next-block link.

**Verdict** Buildable. Current-sample shaping can stay in the instance. This verdict covers the triggered multiband
workflow, without promising optional modules or online preset sync (G-AUD-20).

### 3.26 FL Studio Stem Separation · LP039

**Anatomy** [26] Select an audio clip, request extraction, obtain the model on first use, choose parts and allow
processing to finish. The four outputs are drums, bass, instruments and vocals. The six-part model adds guitar and
piano. Result clips occupy separate playlist tracks for editing.

**Needs** Read the exact source range, rate, channels, trim and timeline anchor. Infer overlapping windows,
reconstruct edges, remove model padding and create equal-length, phase-aligned outputs. Ten minutes of six stereo f32
stems at 48 kHz would occupy 1.3824 GB before packaging. Use bounded staging and check free space. Keep the source if
cancelled.

**Build sheet** K §§2.10,2.13 `job` with `inference@1` and `asset.model`, C §9 host service with Kernel overlap
processing. Native offline for a required unsupported runtime. Host job progress and cancel, D family with
`document.read`, `media.read`, `document.edit`. F job stores new native media, origin and settings. S §5.1 can create
regions. L §5 has no explicit compound playlist operation. No guest network download.

**Verdict** Blocked. G-AUD-08 needs a qualified model binding in L. G-AUD-15 needs one atomic track and clip result. A
split into exported files alone does not satisfy LP039.

### 3.27 XLN Audio XO · SC080 LP061

**Anatomy** [27] Add sample folders and scan them. Navigate a similarity map, swap nearby sounds, build a kit and
program a beat. Drag individual samples, processed audio, stems, the entire beat or MIDI to the DAW. The vendor also
documents monitoring folders for changes and account-based installation and authorization.

**Needs** Read selected folders, file identities and decoded examples. Compute compact features and a point layout in
the background. The editor needs low-latency audition while the song runs. A clicked candidate may not be part of the
saved kit. Write pattern notes or bounced audio and retain the chosen sample identities.

**Build sheet** K §§2.5,2.7,2.10 `audio.instrument`, `multi-out@1`, `job`, `command` with `preview@1`. Kernel resident
one-shots. U instrument page with canvas. D family notes, `files` for scoped scan and staged output, `document.read`
and `document.edit` for placement. S/L §5. F pins kit and steps. F job preserves MIDI. A user-initiated rescan can
replace a persistent watcher.

**Verdict** Buildable with a named loss. Picked-folder scan and sequencing fit. No independent temporary audition
route and managed background index, G-AUD-18. A drag to the file system requires explicit publication.

### 3.28 Novation FLkey 2 37 controller scripts · LP030 LP092

**Anatomy** [28] Select the MIDI and DAW scripts in FL Studio, pair input and output ports and enable the controller.
Focus a plugin, use eight encoders on its mapped page, then bank through mixer channels. The controller, application
focus and outgoing feedback must follow one another.

**Needs** Read only authorized control messages and focused targets, distinguish performance notes from surface
gestures, and write typed mixer changes and bounded feedback. Preserve mappings, bank offsets and pickup mode per
profile. Disconnect ends a held touch and invalidates queued feedback. Never replay a stale gesture into the new
foreground plugin.

**Build sheet** D16 reserves `device.script`. No current binding. Closest partial implementation is a U dock and
`command` with D app mixer operations, `document.read` and `document.edit`. A future `devices` grant under P §9 would
need a host worker. No processor compute or device access through Native. L §§2,5,9. Store profile maps only. On
absence clear ownership and leave keyboard notes on their ordinary route.

**Verdict** Blocked. G-AUD-12 and G-AUD-16. Learn-and-link covers a fixed knob, without the bidirectional script,
focus transition or gesture lifecycle.

### 3.29 Native Instruments Komplete Kontrol · addition

**Anatomy** [29] Select browser filters for brand, character, library and bank. Preview a sound, favorite it and load
the associated instrument. The manager lets users select plug-in directories and rescan. Keyboard browsing, sound tags
and installed instruments together determine what can actually be played. Native Access handles setup and serial
registration.

**Needs** Discover compatible installed entries without running unknown code in the editor. Read preview assets, tags
and hardware pages. Resolve child dependencies and mappings before loading. Keep favorites local. Preserve exact child
state, routing and parameter identity even if a library, scanner result or controller later disappears.

**Build sheet** Host-owned chains of installed Craft entries and `asset.preset` supply a narrower local rack.
Kernel only for its own sound. U instrument page and host Plugins window under U §9. D common Program with
`document.edit`, `files` only for picked data. F pins children and freeze. No permission gives a session general
global inventory or foreign scanning rights. Hardware requires deferred `devices`.

**Verdict** Blocked. G-AUD-13 rules out the foreign manager, G-AUD-02 and G-AUD-18 leave gaps in browsing, G-AUD-12
prevents device parity. LP078 is a related standard, not this application.

### 3.30 Logic Pro Space Designer · SC008

**Anatomy** [30] Load a sampled impulse or synthesize one, change its length and envelopes and listen on an aux. Apple
documents mono or stereo AIFF and WAV among accepted inputs in the cited Logic version. The response is recalculated
before convolution. This is a built-in host effect.

**Needs** Read source channels, IR, processing rate and envelope. Return wet sound, delay and tail. Example: a
six-second response at 48 kHz has 288,000 taps. Direct convolution is 13.824 billion multiply-accumulates/s per
input-output pair. A dense 16 by 16 matrix would need about 295 MB just for f32 taps. Neither figure describes Apple's
implementation.

**Build sheet** K §2.5 `audio.effect` in S aux or L mixer. `job` with `files` and D common Program via `document.edit`
prepares a bounded IR. Kernel partitioned FFT with preallocated head and tail, U inspector with envelope canvas. S
§§3.3,3.7 swap prepared generations. F saves source digest, edits and full tail. Native for a measured SIMD-only
backend, never for unrestricted background threads.

**Verdict** Buildable with a named loss. Short bounded responses fit. Large matrix tails and simultaneous generation
changes can exceed both callback and memory limits, G-AUD-01 and G-AUD-09. Render offline on refusal.

## 4 The rest of the inventory

The 34 IDs in §3 and these 266 IDs partition the three inventories. A range retains the initial prefix.
Each verdict concerns the workflow column, not every feature of the brand. Gaps use the numeric suffix of
G-AUD-. A gap beside a feasible workflow identifies a limit or proof requirement. Host marks a task performed
by the application itself. “With loss” abbreviates Buildable with a named loss.

| Class | Row IDs | Kinds and extensions | Verdict | Gaps |
|---|---|---|---|---|
| Resident synthesis, physical models, analogue, FM and additive | SC001 SC005–006 SC052 SC056–059 PT099 LP044–045 LP047–048 LP069 LP079 | `audio.instrument` `note-expression@1` `modulation@1` `job` | Buildable at admitted quality. Image and sample import off-thread. | 01 |
| Resident zones, pads and triggered slices | SC002–004 SC055 PT087 PT098 LP041 LP043 LP060 LP076 | `audio.instrument` `multi-out@1` `command` `job` | Buildable with bounded content. No unattended library expansion. | 02 05 |
| Large patches and acoustic kits | SC078–079 SC082 PT100 LP042 LP084 | `audio.instrument` `streaming@1` `multi-out@1` `command` | Blocked at streaming scale. | 02 05 |
| Pack browsers and subscription content | SC083 LP046 LP074 LP090 | `audio.instrument` `asset.preset` `asset.source` | With loss for local sets. Online acquisition blocked. | 02 03 18 20 |
| Filters, dynamics, distortion, pitch and delay | SC007 SC009–010 SC012–015 SC041–043 SC061 SC067 SC069–071 SC073–074 SC076 SC081 SC098 PT021–022 PT024 PT029 PT041 PT060 PT068 PT078 PT080–086 PT088 LP049 LP051 LP064 | `audio.effect` `modulation@1` | Buildable at bounded factors and delay. SC071 stays a software case. | 01 04 |
| Keyed and note-triggered processors | SC040 SC044 SC085 PT058 PT062–064 LP050 | `audio.effect` `sidechain@1` `telemetry@1` | Buildable on aligned explicit inputs. | 09 |
| Profile matching, analysis and assistant chains | SC011 SC026 SC046–047 SC053 SC084 | `job` `inference@1` `audio.effect` `telemetry@1` | With loss for inter-track sharing and unsupported models. | 07 08 |
| Simulated spaces and transformed Foley | PT023 PT025 PT045–047 PT089–090 | `audio.effect` `spatial@1` `job` | With loss for large IR banks and live changes. | 01 02 09 |
| Levels, spectra, pitch, range | SC016–018 SC049 SC093 PT051 PT057 LP053 | `audio.effect` `telemetry@1` | Buildable for instantaneous and accumulated measures. | 07 17 |
| Logging and monitor comparisons | SC090 SC094 PT004 PT052 PT056 | `audio.effect` `telemetry@1` `job` `ui.panel` `taps@1` | With loss for history and independent monitor. External feed blocked. | 07 18 20 |
| Outboard I/O, rack recall and analogue returns | SC019–020 SC099 PT071–075 | Host, no core kind | Blocked for physical control and clocked return. | 11 12 |
| Scripted note transforms | SC021 LP010 LP013 | `note.effect` `scripts@1` `command` | With loss for script-defined parameter pages and language compatibility. | 19 |
| Arps, note stacks and pitch maps | SC022–023 SC025 SC062 PT091–097 LP014–017 LP057 LP067–068 | `note.effect` `note-expression@1` | Buildable with bounded queues. Verify remapped releases. | 10 |
| Controller sources and XY links | SC024 LP018 LP025–028 LP070–071 | `note.effect` `audio.effect` `control-out@1` `modulation@1` `ui.panel` | With loss for same-sample links and device sends. | 10 12 |
| Stem extraction to new tracks | SC027 | `job` `inference@1` `asset.model` | Blocked pending model and atomic result offer. | 08 15 |
| Arrangement generators | SC028 SC096 LP001–009 LP011 LP058–059 LP066 | `command` `preview@1` `note.effect` | Buildable over selected notes. Cross-suite live linking loses sync. | 10 20 |
| Warp, pitch and alignment | SC029–030 SC097 PT001 PT005 PT008 PT010–014 | `job` `clip@1` `audio.effect` `ui.lane` | With loss as offline edits. Live attachment and companion link blocked. | 06 15 20 |
| Tempo, clip gain, matching and transient replacement | SC031 PT002 PT006 PT009 LP089 | `job` `command` `preview@1` | Buildable on approved spans. Verify linked-channel scope. | 15 |
| Installation and graph delay | SC032–033 | Host U §9, S §4 | Host. Guest management blocked. | 04 13 |
| Objects and picture-relative pan | SC034 PT031–032 PT048–050 | `audio.effect` `spatial@1` `ui.inspector` | Blocked for scene delivery or external tracking. Local bed pan feasible. | 12 14 |
| Surround processing and analysis | PT034–037 PT039–040 PT044 | `audio.effect` `spatial@1` `telemetry@1` | With loss beyond supported layouts and for protected monitor paths. | 09 14 |
| Layout transforms and splits | PT038 PT042–043 PT061 PT065 | `audio.effect` `spatial@1` `multi-out@1` | With loss for asymmetric main buses. Fixed extra exits feasible. | 09 |
| Headphones and listener orientation | SC075 PT033 | `audio.effect` `spatial@1` | With loss for tracking and monitor-only output. | 12 18 |
| Surface integrations and external MIDI | SC035 LP022–024 LP029 LP031 LP063 LP091 LP095 | Reserved `device.script`, host ports | Blocked as a hardware integration. | 12 16 |
| Remote transport, live links and external audio | SC036 PT026 PT076 LP036 LP065 LP096 | Host, `ui.panel` for local controls | Blocked for external connection. | 20 |
| Foreign hosts, bridge and export-as-plugin | SC037 SC087 SC089 SC100 LP020 LP037–038 LP081 LP099 | [No foreign kind or audio nesting](../research/platform-review.md#foreign-records) | Blocked. LP020 legacy. | 13 |
| Modular instruments, cables and racks | SC051 SC072 SC086 PT069 PT077 LP080 LP083 | `audio.instrument` `audio.effect` | With loss. Fixed internal modules or host-owned chains only. No nested audio host. | 13 19 |
| User audio code | SC088 LP082 | `audio.effect` `note.effect` `scripts@1` on notes only | With loss for fixed programs. No user DSP script contract. | 19 |
| Automation writing and controller passes | PT007 PT067 PT070 | `audio.effect` `command` | With loss. Offline lane edits possible. Live write needs ownership. | 16 |
| Dialogue restoration, separation and adaptive space | PT015–020 PT066 | `audio.effect` `job` `inference@1` on `job` only | With loss. Live unsupported model calls blocked. | 01 08 |
| Click and isolated timecode | PT027–028 | `audio.instrument` or host clock | With loss. No dedicated pre-roll and isolated sync route. | 09 11 |
| Final processing and measured delivery | PT053–055 PT059 PT079 | `audio.effect` `telemetry@1` `job` | With loss for final sink placement and single dither. | 17 |
| Host graph and performance controls | LP019 LP032–035 LP093–094 LP097–098 | Host, `note-expression@1` for receiving instruments | Host. Network and virtual ports outside core. | 10 12 13 20 |
| Control pages and notes | LP021 LP054 | `ui.panel` `command` | Buildable for local UI. Gesture recording needs more. | 16 |
| Recording, sample editing and browsing | LP040 LP062 | `job` `ui.panel` `command` | With loss for capture and preview routing. | 15 18 |
| Video output and picture sync | LP052 LP055 | No L raster slot. Host video needed | Blocked in L. | 20 |
| Controller preset standard | LP078 | `asset.preset` and host mappings | With loss. No native bank or hardware mapping parity. | 02 12 |
| Mobile project exchange | LP100 | `io.importer` | With loss. Requires a supported file grammar and validation. | 02 |

## 5 Capability matrix

Numbers in the second column refer to §3. Other identifiers are inventory rows. The last column distinguishes
what a host promises from limits requiring a decision. Gaps use the suffix convention from §4.

| Need | Products | Provision or gap |
|---|---|---|
| Inspect and bind without running vendor code | All, especially 29 | Spine §3, D1, K §1.5, U §9. No foreign scanner, 13. |
| Place once, move, preserve lane targets | All live entries | S §§3.6,7, L §§7–8 A5, F §§2–3. Use placement and parameter IDs. |
| Pinned feedback state, scratch, reset and sleep | 01–17,19–21,23–25,27,30 | D9, K §2.5, SDK §5.9, S §§3.3–4. Simultaneous bounce and live isolation, 01. |
| Guarded deadline, no wait or growth | All live entries | E §§6,10–11, C §8, S §§3.14,4.1–5. Aggregate admission and fault bound, 01. |
| Portable vector loops and fixed voice pools | 02,07,09–15,30 | D3, SDK §5.9.3, S §3.9. No guest worker pool, 01. |
| Profiling heavy synthesis and convolution | 07,09–15,30, SC058 | C §§14–15, S §8.1 K7. Need realistic cases, 01. |
| Platform-specific math or custom neural runtime | 07–19,26,30 where needed | N §§1,7–9,11. Desktop only. Requires `native`. No guaranteed scheduling, 04. |
| Worklet and metered runaway stop | All live entries on web | D9, SDK §5.9.3, S §4.7, E §12 conflict, 01. |
| Parameter ramps across calls, smoothing and base units | 01–10,12,17,19,22,25,30 | S §3.6, SDK §5.9.2, L §8 A5. Wire and offer mismatch, 10. |
| Choke, expression, aftertouch and repeated notes | 09–15,23–25,27 | S §§3.5,3.9–10, L §§3.1–3, K §3.2 `note-expression@1`. Test release reservation, 10. |
| User-owned pattern, seed and transport | 06,09,12,15,22–25,27 | S §3.5, L §§3.1,3.6, D §7.7. |
| Same-block generated note delivery | 23,24, LP057 | K §2.5, S §3.10. Native would violate this, 04. |
| Per-voice control and audio-rate internal modulation | 09,10,12,25 | K §3.2 `modulation@1`, S §3.6, SDK §5.9.2. Internal modulation stays local. |
| Routed modulation without order dependency | 25 as source, LP018, LP025–027, LP070 | D10, K §3.2 `control-out@1`, L §3.4. Variable quanta, 10. |
| Key input, optional disconnect and alignment | 01,04,25 | S §§3.2,4.6, L §3.5, SDK §5.9.2. |
| Aux instruments, negotiated output limits, group freeze | 11–15,27 | K §3.2 `multi-out@1`, S §§3.2,3.9, L §3.5. No guaranteed counts, 09. |
| Main layout change, speaker roles, ambisonic order | 07,14,22,30, PT032–043 | K §2.5 and S §3.2. Asymmetric mains and capacity, 09. |
| Objects, renderer, timecode and monitor isolation | 22, PT027, PT031 | K §3.2 `spatial@1`, S §3.5. Metadata sink, 14. Preview, 18. |
| Stable look-ahead, reported delay, matched bypass | 01,02,04,07,17,19,30 | S §§3.3,3.7,3.11,4.6. Rebuild at generation change. Helper boundaries, 04. |
| Oversampling, subnormals, quality parity and tail | 02,05–07,19,30 | SDK §5.9.3, S §3.11, C §8. Float and fault conflict, 01. |
| Prepared disk queues, content sharing and background loading | 09,11–15 | K §3.2 `streaming@1`, S §8.1 K9. Request and retention missing, 05. |
| Scoped folder scan, file identity and relocation | 07,09–15,27,29,30 | P §§2,6, D §10. Active bank index and reauthorization, 02,03,18. |
| Instrument scripts and changing macros | 09,11,12,29, SC021 | D1, K §3.2 `scripts@1`. No dynamic descriptor or instrument script authority, 19. |
| Portable preset, version migration and bank metadata | 01–15,19,23–25,27,29,30 | F §§2,3,7,9, S §3.8. Bank manifest, 02. |
| Entitlement, offline key, dongle and account | 01–09,11–20,23,27,29 | P §§2,9, N §1. Picked bytes possible. Vendor-backed authorization, 03. |
| Large editor, pointer gestures and keyboard | 01,07,09–19,22–25,27,29 | U §§2–4,6,12,15. No embedded foreign window. Animation data, 07. |
| Latest meter and spectrum, peak hold | 01–04,07,17,19–21,25 | K §3.2 `telemetry@1`, S §3.12. Host display and bounded summaries. |
| Persistent history, hidden views and linked analysis | 01,19,20, SC046, SC090 | U §§3.5,4, K §3.2 `taps@1`. History and cross-placement binding, 07. |
| Note editing, scale context and preview | 15,23,24,27 | D §7.7, S §5, L §5, K §2.7 `preview@1`. |
| Whole source, cut-aware maps, region-linked pitch edits | 16–18 | D §§7.7,10, K §3.2 `clip@1`, S §3.13 disagree, 06. |
| Spectral and note selection | 16–18,23 | U §3.5 Spectrogram and PianoRoll. Source coordinate precision and invalidation, 06. |
| Handle length, multichannel overlap, audition and grouped commit | 15–19,26,27 | S §3.13, D §§5,7.7,10. Exact operations, 15,18. |
| Offline FFT and audio codecs | 09,15–20,23,26,27,30 | C §9, K §2.10. Decode granted sources on workers only. |
| Admitted model, padding, inference chunking and output identity | 18,19,26 | C §9, K §§2.10,2.13,3.2. Audio-specific binding and model proof, 08. |
| Opinionated mastering order and transparent analysis | 02,19–21 | F §§4,6, S §2. End of delivery and missing analyser, 17. |
| Freeze, seek, recall, absent dependency, offline failure | All saved entries | F §§4–8, S/L §7, N §8. Separate live fault from absence. |
| User-approved transfer to external editor or renderer | 18,22, PT005 | P §9. No generic process launch or partner transaction, 20. |
| Child scan, arbitrary external formats, portable rack | 23,29 | Host chains only. No audio `nest@1` or third-party binary binding, 13. |
| Independent audition without changing the mix | 18,19,23,27,29 | U §§3.5,6 and S §3.13. Generic short sound audition, 18. |
| Accelerators, analog loops, hardware authorization | 08, PT071–075 | P §9, N §§1,8. External DSP reservation, 11. |
| Script ports, dynamic focus, output lights | 28,29 | D16, P §9. No core device binding, 12. |
| Write-arm, origin and automation pass | 28, PT007, PT067 | D §7.7, S §§3.5,5.2. No live touch lifecycle, 16. |

## 6 Ranked gaps

Rank reflects reach, then loss of the defining workflow, then availability of a useful substitute. The count is
distinct §3 products affected by that specific failure, including partial losses and proposed stress cases. It is
not a count of failed products. A ubiquitous proof obligation comes first. Hard failures in fewer flagship products
outrank optional features. IDs are stable references, independent of sort. Size covers the smallest proposed
change, excluding vendor DSP. Owner means a product, authority or author-facing change needs a decision.

| Rank | Gap and failure | Products at risk | Smallest change and owner chapter | Size | Owner |
|---|---|---|---|---|---|
| 1 | G-AUD-01 · One legal slow call or coincident peaks ruin a take. No hard guarantee follows from no imports. | 26 live candidates, 01–15,17,19–25,27,29–30 | E §§10–11, C §§8,14 and S §4. Admit by measured path, rate, quantum and quality. Include worst simultaneous peaks and an off-thread fault receipt. | Large | Yes, live eligibility |
| 2 | G-AUD-05 · Unpredictable notes and jumps starve the stream. | 6, 09,11–15 | K §3.2, SDK §5.9 and S K9. Extend the existing ring to typed page requests and generation-scoped ready ranges. | Large | Yes |
| 3 | G-AUD-02 · Preset recall loses programs, library references or dependent banks. | 14, 01,06,09–15,19,23–25,29 | F §§2,9, K §2.13. Index a bank as a collection of presets, add portable typed data and content slots, preflight size and missing dependencies. | Medium | Yes |
| 4 | G-AUD-03 · Existing authorizations cannot be assumed to work offline in containment. | 16 commercial cases, 03,06–09,11–13,15–19,23,27,29 | P §§2,9, N §1. Start with session-side verification of a picked offline entitlement and an unavailable state. Keep vendor daemons and USB access out. | Medium | Yes |
| 5 | G-AUD-04 · Helper quantum conflicts with split calls, live latency and same-block notes. | 10 high-cost candidates, 07,09,11–15,17,19,30 | N §8, S §§3.3,4.8 and L §3.1. Negotiate fixed presentation distance in samples and split event spans. Reject incompatible live bindings. | Large | Yes, Native |
| 6 | G-AUD-06 · Pitch models, re-edits and playback diverge after a cut. | 3, 16–18 | K §§2.5,3.2, S §3.13, L §7, U §6 and D §7.7. One clip placement, versioned time maps and host-rendered spans. | Large | Yes |
| 7 | G-AUD-10 · Event sets and modulation clocks disagree. Dropped releases or shifted controls change music. | 12, 06,09–15,17,23–25 | SDK §5.9, E §8, C §8 and S §§3.5–6. Generate one event layout, define fixed control clock and reserve releases. | Medium | Yes |
| 8 | G-AUD-08 · A downloaded or incompatible model cannot be assumed runnable. | 3, 18,19,26 | C §9, K §3.2, S/L §2. Offer validated audio model shapes on jobs and one real model fixture. Keep unsupported operators offline or refuse. | Large | Yes |
| 9 | G-AUD-07 · Latest-value display loses history. Cross-instance editing has no explicit link. | 7, 01,09,10,17,19–21 | U §§3–4, S §3.12. Add a bounded host history widget, scoped comparison group and time-stamped reductions. | Medium | Yes |
| 10 | G-AUD-09 · Extra buses lack minimum counts. Asymmetric or high-order layouts have no reliable route. | 9, 07,11–15,22,27,30 | K §2.5 and S §3.2. Advertise per-bus and aggregate limits, explicit conversion pairs and verified bypass matrices. | Medium | Yes |
| 11 | G-AUD-15 · A multi-file or multichannel edit may return to the wrong take or only partly land. | 6, 15–18,26,27 | D §§5,7.7,10 and S §3.13. Add a checked group of source spans, handles, destinations and managed audio results. | Medium | Yes |
| 12 | G-AUD-13 · A rack cannot load arbitrary installed binaries or manage their windows. | 2, 23,29 | K §3.2, U §9 and app offers. Resolve installed Craft entries by pin. Omit foreign scanning and report unsupported destinations. | Large | Yes, foreign hosting remains outside core |
| 13 | G-AUD-12 · No focus-following bidirectional surface path. | 2, 28,29 | P §9 and D16. After approval, provide paired port leases, bounded feedback and a typed surface action set. | Large | Yes, devices |
| 14 | G-AUD-14 · Object movement has no accountable audio and metadata sink. | 1, 22 | K §3.2 and S §§3.2,5. Add timed object records to the spatial extension and require a host renderer and export receipt. | Large | Yes |
| 15 | G-AUD-11 · Real hardware cannot be reserved, recalled and printed. | 1, 08 plus PT071–075 | N §1, P §9 and S §4. Host-owned device reservation and real-time print, separate from Native. | Large | Yes, devices and external code |
| 16 | G-AUD-18 · Audition can pollute the mix, folder index cannot stay current safely. | 5, 18,19,23,27,29 | U §3.5, K §2.6 and P §6. Host preview voice on a private bus and host-managed incremental rescan for authorized roots. | Medium | Yes |
| 17 | G-AUD-17 · Dither can run twice. A missing read-only meter can silence an entire master. | 4, 02,19–21 | S §2, F §§4,6. Offer a host-owned final reduction stage and a validated tap-only insert whose signal path stays host-owned. | Medium | Yes |
| 18 | G-AUD-19 · Script controls and program-generated parameters lack stable IDs. | 3, 09,11,29 | SDK §§3,5.9, K §3.2 and D1. Predeclare macro slots and typed assignments. Keep scripts bounded, separate and interpreted. | Medium | Yes |
| 19 | G-AUD-20 · External editor, text synthesis service or renderer cannot be contacted. | 4, 10,18,22,25 | P §9, D §10. Offer explicit staged interchange first. Any later named integration needs a reviewed host action. | Medium | Yes, network or local service |
| 20 | G-AUD-16 · Controller focus changes can write the wrong parameter. | 1, 28 plus PT007, PT067, PT070 | D §7.7, S §5 and L §5. Capture begin, value, end, origin and arm state on a stable target. Terminate on disconnect. | Medium | Yes |

### What the first eight changes have to guarantee

1. **G-AUD-01** Measure whole graph deadlines with hidden and visible editors, both branches of a quality
   crossfade, long decays, simultaneous voice starts, a full event queue and intentionally slow DSP. Count
   deadline failures and report maximum and tail percentiles per configuration. No per-insert p99 is a graph
   proof. Give overlapping offline work a separate generation and memory admission. Reject or offer freeze
   before arming an over-budget path. The current watchdog limits disruption after the first missed deadline.
2. **G-AUD-05** A session job resolves a picked root to library version, source digest, format and decode plan.
   Prepare reserves attacks, release starts and a page pool. Each block may write a bounded list of future
   source intervals, direction, rate and need-by sample. The host validates, coalesces, prioritizes, decodes
   and fills slots before the next call. Never ask the host from inside the call. Use generation and sequence
   to reject stale slots. Retain pages through declared consumption, retire on seek or revocation. Silence and
   count just an uncovered voice live. Wait off-thread or fail offline. Never print the live miss as music.
3. **G-AUD-02** Give each bank a version, ordered programs, tags, stable parameter pages, preview identifiers,
   required content hashes and a declared portable Program payload. Store references once. Resolve dependencies
   before replacing the playing patch. An authorized converter can transform picked files off-thread. Neither
   the host nor a file extension promises proprietary decoding. Show unresolved dependencies before replacement.
4. **G-AUD-03** The host's enablement decision and vendor rights are different. Validate a user-provided offline
   proof privately during preparation. Store no credential in a project, captured call or exported bank. Report
   denial without an audio-thread prompt. Untrusted Wasm cannot provide a vendor with a protected secret or
   reliable anti-tamper environment. Vendors requiring continuous validation remain unsupported. No online check
   or background renewal follows from this proposal.
5. **G-AUD-04** Keep a fixed B-sample delay even if the engine calls a 7-frame fragment and the next call has
   57 frames. Index output by source sample and generation. Split a quantum into bounded subspans at a loop
   wrap, with explicit discontinuities. Flush on seek and prime without exposing previous audio. If a backend
   cannot submit enough work before presentation, refuse it at that partition. Account for every extra buffer.
   Serial helper note effects cannot serve a same-call consumer. Offer Kernel or explicit offline conversion.
6. **G-AUD-06** Use the K clip placement as identity. A job reads scoped source windows on workers and records
   an edit model. The host projects source intervals through trim, warp and tempo maps. A cut creates two
   views with explicit ownership of crossing notes. A copy takes independent edits unless deliberately linked.
   Invalidate by source, model, map, channel, rate and overlap. Playback consumes only prepared ranges. During a
   pending edit show stale coverage, never present it as a completed export. Revalidate before each swap.
7. **G-AUD-10** Represent base segments by start, target and half-open sample span. Carry the remainder across
   calls without restarting interpolation. Preserve note, port and expression identity through retriggers and
   reserve room for every release before admitting note-ons. Disambiguate raw MIDI from translated events to
   avoid double triggering. Apply D10 at a fixed logical quantum and delay control streams by exactly that many
   samples across fragments. Test a change one sample before the loop and under different worker orderings.
8. **G-AUD-08** Validate a fixed sample/channel/tensor map, context, stride, padding and trim for a licensed
   local fixture. C §9 starts at 128 MiB weights, 512 operators, 64 MiB per tensor and eight billion multiply-adds
   per invocation. Its restricted static f32 operator list cannot stand in for arbitrary separation networks.
   Reject an incompatible model before work. Verify aligned stems and a reference reconstruction tolerance
   specific to that model. Never assume all stem models sum exactly to the input.

### Contradictions to settle before implementation

| Locations | Consequence and resolution |
|---|---|
| K §2.5, SDK §5.9 and S §§3.3–4 | K uses activate, sample tails and an error status. SDK uses prepare, frame tails and no error status. S splits three traits. SDK permits zero frames, C §8 and S start at one. D51 settles the author surface in favor of SDK. Align the wire and test zero and final calls. |
| K §§2.5,3.2 and SDK §5.9.1–3 | A note effect can take an analysis sidechain in K. SDK requires no audio buses. K permits notes on effects while the shown SDK layout has no clear effect note-input builder. Require typed optional ports before promising keyed note generators or MIDI-fed effects. |
| S §§3.5–6, SDK §5.9.2, E §8 and L §3.2 | S has separate modulation and MIDI 2 events, SDK's ordering omits them and L calls for an expression ramp absent from S's Expression event. A 24-byte event needs an explicit packed layout and range proof. Generate fixtures for each variant and equal-time sorting. |
| K §2.5, E §§11.5,13, SDK §5.9.3 versus C §8 and S §§3.11,4.2 | One side sets flush-to-zero, the other clears it on Wasm entry. E allows a web tolerance while S §7 targets bit identity. Choose IEEE at guest entry and explicit feedback cleanup. Qualify offline repeatability separately. |
| E §§10–11 versus C §8 and S §4.4 | Different runaway thresholds and first-overrun behavior. Distinguish a late block from a trap, count misses under D9 and agree on suspension and retry. F §4 missing-entry silence is separate from emergency live dry bypass. |
| D9, E §12, S §4.7 and L §4 | Worklet plus install-time metering wins. A main-thread call or closing a wedged context is insufficient. Refuse live web until both worklet and metering pass. D48 separately limits session calls on web. |
| E §6 and K §2.5 | Generic stream checkpoints include audio in E. K never checkpoints audio signal state. Save the program and seed. Rebuild history by pre-roll or a matching freeze, never copy mutable voices out during playback. |
| K §§3.1,4 case 30, U §6 versus S §3.13 and L §§2,7,9 | The clip owner alternates between an effect and an element. K case 30 says no grants. D32 and P §2 still require a session edit grant for placement data. Grant extra media separately. |
| K §§2.6,4 case 29 and S/L §2 | The shared local asset shelf can use selected folders. Both apps exclude it on network grounds. Offer the local subset explicitly. A script on a separate note processor cannot manage a sampler's internal voices. |
| K §3.2, S/L §2 and L §9 | The stem example assumes model assets and inference. L lists neither a model slot nor a specific model offer there. K names other first hosts. Require an actual L offer before claiming support. |
| D43, U §2 and K §3.2 | The decision names `anim@1` for automation. At the checked revision the registry table still lacked its row. Do not ship separate automation discovery mechanisms. |
| S §4.9, L §4 and repository RULES §1 | D163 excludes foreign hosting on all paths. Preserve unavailable records under F §15. Keep the capability loss visible. |

## 7 Author experience

These are relative engineering estimates for an experienced vendor who controls its algorithms and assets.
No vendor was interviewed. “Refusal” is my prediction of the point where the port ceases to serve the existing
customer. Cost includes packaging, saved sessions, UI and qualification on every offered runtime.

### Kontakt · very high, a player and library platform rewrite

A memory-based mixer and the idea of note-triggered zones transfer. Catalog, licensed installation, streaming,
round-robin and script behavior, custom instrument views and multi-output templates have to work together.
The vendor would have to remove direct disk access, partition its loader into host-managed workers and public
playback buffers, expose program changes as transactions and prove timing on legacy libraries. Rewriting every
third-party instrument as a separate note effect is implausible. I would expect refusal without verified author
rights, reusable scripts, a content cache shared across placements and a representative licensed library playing
from the same saved presets. A faster helper does not do any of this.

### Serum 2 · high, two performance ports plus an editor

Filters, table interpolation and oscillator arithmetic can be isolated and benchmarked. Port the hot voice loops
and compare the same patch at several unison and oversampling settings before building the editor. The visual
modulation matrix, hundreds of gestures, animated feedback and browser must then be rebuilt around retained
widgets and small feed records. Preserve content links and bank translation. An experienced vendor would likely
decline a live path that requires another buffer for ordinary patches or drops modulation at block boundaries.
The Native option helps only when reuse of optimized code justifies a separate desktop build and added delay.

### Melodyne · very high, host integration dominates the algorithm port

A file-to-file pitch job is a reasonable prototype. A user expects analysis to survive reopening a session,
moves between tracks, changing the tempo, splitting through a syllable and returning to an earlier edit. Each host
needs a trustworthy source clock and an unambiguous dirty interval. A large analysis result must live in managed
media outside the small placement record. A vendor will likely refuse to maintain two incompatible attachment
models or to reanalyze a long performance after every trim. Require a cut, move, undo and offline export harness
before asking anyone to invest in the pitch editor UI.

### RX · high for local repair, very high for the complete suite

Many deterministic repair operators can start as offline kernels on windows with overlap. The largest cost is
matching the spectrogram selection, preview loop, handle policy, linked channels, undo and return to the correct
source take. Learned modules need conversion or a qualified Native job and model packaging. A vendor relying on
its standalone editor would likely reject a claim of complete integration without a durable handoff and a rule
for stale returns. A self-contained repair subset remains useful without granting external process access.

### Omnisphere · very high, cross-product compatibility dominates

Port one synthetic part first. That tests MIDI routing, FM, arpeggiation and a modest effects chain. The commercial
cost starts with deterministic patch recall across products, streaming several layers while browsing, shared
content versions, proprietary decoding and authorization. Grain seeks and live patch changes require data-dependent
prefetch and retention beyond the lifetime of a browser view. The vendor would likely decline duplicated libraries
per placement, broken Multi references or an arbitrary polyphony reduction. A partner evaluation needs a full
multi-part arrangement, cold launch, a content move and a missing entitlement, all with editable recovery.

## 8 What we should build first to prove this ecosystem

These are original fixtures for the host. Run the same package bytes in both apps where they offer the slot.
Use the real mixer, controller path, saved project and bounce. Passing a simulated host alone would leave the
integration unverified. For each, open without executing, evaluate after permission, revoke, save, reopen, inspect
the preserved record and compare a fresh bounce against a known reference. A failed case must become visible.

1. **Keyed dynamic equaliser.** Start with a single band, then add a delayed parallel path, a key, a spectral
   display and selectable look-ahead. At 44.1, 48 and 96 kHz render clicks with the key delayed upstream.
   Bypass, replace and reorder. Confirm alignment to one sample, no allocation on trap or normal execution,
   no invalid samples on release, working automation after reorder and equal output with the graph hidden.
   Compare the whole path under load at 64, 128 and 512 frames and with two serial Native boundaries.
2. **Expressive oscillator bank.** Drive overlapping equal pitches from a pattern and an MPE controller. Exercise
   a table, FM, granular reads from resident data, unison, a driven filter, envelope and per-voice modulation.
   Repartition at 1, 7, 64 and 512 frames. Check the same absolute event times, follow one stolen voice through
   release and compare ramp output. Render while changing patches and dragging the matrix at 60 Hz. Record CPU,
   faults, p99.9, worst case, committed memory and display cost with the window open, obscured and closed.
3. **Chord step sequencer.** Feed a four-note chord, edit a 64-step pattern, swing its last pair and route to
   the oscillator bank. Repeat with a tempo change one sample before wrap, seek, reset, event overflow, unplug
   and a forced fault. Assert no orphan or double note. A shared NotePatch writes a preview into a region or
   pattern and undoes once. Add a separate controller output and verify the exact D10 shift under split calls.
4. **Streamed multi-output drum kit.** Use a synthetic library larger than admitted memory. Keep only attacks
   resident. Attempt S K9's 200 voices with eight routed outputs, including phase-correlated room signals and
   cymbal chokes. Force random seeks, slow reads, denied roots, a changed file, an old page arriving after a
   program swap and two simultaneous placements. Verify no I/O on the callback, timely releases, exact output
   alignment and no successful export of a miss. Compare cold and warm caches. Restore a relocated root by digest.
5. **Clip pitch editor.** Analyze an original vocal fixture, edit one note, split through it, move one copy, change
   tempo and undo. Render dirty ranges only and compare with a full rerender. Fail a revision check while a preview
   is pending and cancel after staging one output. Confirm no half-edited take, no stale audio in a final bounce,
   original source integrity and a useful absent-plugin rendition. Add a two-output offline reconstruction test
   for the same staging path before attempting learned separation.

## 9 Sources

The source key matches the anatomy paragraph or the market signal. Each link was read on the date shown, either
from the public page or its indexed text. PDF page anchors identify relevant passages. Several indexed extracts
were accessible when a direct open was unavailable. They support only the described feature. No plugin binary,
SDK implementation, vendor source code or protected preset format was inspected.

| Key | Topic | Public source | Read |
|---|---|---|---|
| M1 | Wolflow community project usage | [1](https://wolflow.pro/pluginchart) | 12 December 2026 |
| M2 | Plugin Boutique retail listings | [1](https://www.pluginboutique.com/) | 12 December 2026 |
| M3 | Avid integrated editing and AudioSuite handles | [1](https://www.avid.com/plugins/ara-plugins) | 12 December 2026 |
| M3 | Avid integrated editing and AudioSuite handles | [2](https://apps.avid.com/ProToolsHelp/versioncurrent/enu/Content/Pro%20Tools%20Reference%20Guide/Part8_Processing/Conditions_for_AudioSuite_Rendering_with.htm) | 12 December 2026 |
| M4 | Apple Plug-in Manager | [1](https://support.apple.com/en-gb/122179) | 12 December 2026 |
| M5 | Image-Line Minihost Modular | [1](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/plugins/Minihost%20Modular.htm) | 12 December 2026 |
| M6 | Steinberg SpectraLayers | [1](https://download.steinberg.net/downloads_software/SpectraLayers_12/help/Pro/_unmix_song.html) | 12 December 2026 |
| M7 | u-he Diva voice scheduling and circuit models | [1](https://u-he.com/downloads/manuals/plugins/diva/Diva-user-guide.pdf#page=8) | 12 December 2026 |
| M7 | u-he Diva voice scheduling and circuit models | [2](https://u-he.com/products/diva/) | 12 December 2026 |
| M8 | Image-Line Sytrus matrix | [1](https://cluster.image-line.com/fl-studio-learning/fl-studio-online-manual/html/plugins/Sytrus.htm) | 12 December 2026 |
| M9 | oeksound key routing | [1](https://oeksound.com/manuals/soothe3/) | 12 December 2026 |
| M10 | Waves StudioRack renaming | [1](https://www.waves.com/downloads/release-notes) | 12 December 2026 |
| M11 | Antares release history | [1](https://help.antarestech.com/hc/en-us/articles/47967370217620-AutoTune-2026-Release-Notes) | 12 December 2026 |
| M12 | Logic delay compensation | [1](https://help.apple.com/logicpro/mac/10.4/en.lproj/lgcpe11997ba.html) | 12 December 2026 |
| 01 | FabFilter Pro-Q 4 manual, phase, presets and license | [1](https://www.fabfilter.com/downloads/pdf/help/ffproq4-manual.pdf#page=3) | 12 December 2026 |
| 01 | FabFilter Pro-Q 4 manual, phase, presets and license | [2](https://prod.fabfilter.com/help/pro-q/using/processingmode) | 12 December 2026 |
| 01 | FabFilter Pro-Q 4 manual, phase, presets and license | [3](https://www.fabfilter.com/downloads/pdf/help/ffproq4-manual.pdf#page=51) | 12 December 2026 |
| 01 | FabFilter Pro-Q 4 manual, phase, presets and license | [4](https://prod.fabfilter.com/help/pro-q/purchase/license) | 12 December 2026 |
| 02 | FabFilter Pro-L 2 manual, look-ahead and license | [1](https://www.fabfilter.com/downloads/pdf/help/ffprol2-manual.pdf#page=12) | 12 December 2026 |
| 02 | FabFilter Pro-L 2 manual, look-ahead and license | [2](https://www.fabfilter.com/help/pro-l/using/advancedsettings) | 12 December 2026 |
| 02 | FabFilter Pro-L 2 manual, look-ahead and license | [3](https://www.fabfilter.com/downloads/pdf/help/ffprol2-manual.pdf#page=38) | 12 December 2026 |
| 03 | Waves Gold, compression modes and licenses | [1](https://www.waves.com/bundles/gold) | 12 December 2026 |
| 03 | Waves Gold, compression modes and licenses | [2](https://www.waves.com/which-compressor-plugin-should-i-choose-for-my-mix) | 12 December 2026 |
| 03 | Waves Gold, compression modes and licenses | [3](https://www.waves.com/support/activate-licenses) | 12 December 2026 |
| 04 | Wavesfactory Trackspacer manual | [1](https://www.wavesfactory.com/audio-plugins/manuals/Trackspacer-User-Manual.pdf#page=8) | 12 December 2026 |
| 05 | Valhalla modes, Cathedral and registration | [1](https://valhalladsp.com/2022/10/21/the-more-you-know-valhalla-modes-algorithms/) | 12 December 2026 |
| 05 | Valhalla modes, Cathedral and registration | [2](https://valhalladsp.com/2021/11/23/valhallavintageverb-updated-to-2-2-0-cathedral-mode/) | 12 December 2026 |
| 05 | Valhalla modes, Cathedral and registration | [3](https://valhalladsp.com/support/) | 12 December 2026 |
| 06 | Soundtoys EchoBoy and licensing | [1](https://store.soundtoys.com/wp-content/uploads/EchoBoy-Manual.pdf#page=8) | 12 December 2026 |
| 06 | Soundtoys EchoBoy and licensing | [2](https://www.soundtoys.com/wp-content/uploads/EchoBoy-Manual.pdf#page=38) | 12 December 2026 |
| 06 | Soundtoys EchoBoy and licensing | [3](https://support.soundtoys.com/article/62-redeeming-an-activation-code) | 12 December 2026 |
| 07 | Neural DSP Plini X | [1](https://neuraldsp.com/plugins/archetype-plini) | 12 December 2026 |
| 08 | UA 1176 Legacy, latency and device registration | [1](https://help.uaudio.com/hc/en-us/articles/4419447352980-UA-1176-Classic-Limiter-Collection-Manual) | 12 December 2026 |
| 08 | UA 1176 Legacy, latency and device registration | [2](https://help.uaudio.com/hc/en-us/articles/56351033003156-DSP-Latency-Delay-Compensation) | 12 December 2026 |
| 08 | UA 1176 Legacy, latency and device registration | [3](https://help.uaudio.com/hc/en-us/articles/206351056-Why-is-there-latency-when-I-try-to-record-through-UAD-plug-ins-in-my-DAW) | 12 December 2026 |
| 08 | UA 1176 Legacy, latency and device registration | [4](https://help.uaudio.com/hc/en-us/articles/360000805523-UAD-2-Live-Rack-Installation-Registration-Authorization) | 12 December 2026 |
| 09 | Xfer oscillators, conversion, presets and authorization | [1](https://static.xferrecords.com/Serum%202%20What%27s%20New.pdf#page=4) | 12 December 2026 |
| 09 | Xfer oscillators, conversion, presets and authorization | [2](https://support.xferrecords.com/article/59-converting-samples-to-wavetables) | 12 December 2026 |
| 09 | Xfer oscillators, conversion, presets and authorization | [3](https://support.xferrecords.com/article/62-can-i-still-purchase-serum-1) | 12 December 2026 |
| 09 | Xfer oscillators, conversion, presets and authorization | [4](https://support.xferrecords.com/article/46-serum2-machine-authorization) | 12 December 2026 |
| 10 | Vital features and web service | [1](https://vital.audio/presskit/) | 12 December 2026 |
| 10 | Vital features and web service | [2](https://vital.audio/) | 12 December 2026 |
| 11 | Native Instruments Kontakt player, disk, files, scripts and activation | [1](https://docs.native-instruments.com/pdf-guides/kontakt/Kontakt_8_6_User_Guide_English.pdf#page=115) | 12 December 2026 |
| 11 | Native Instruments Kontakt player, disk, files, scripts and activation | [2](https://docs.native-instruments.com/online-guides/kontakt-player-manual/en/options-dialog.html) | 12 December 2026 |
| 11 | Native Instruments Kontakt player, disk, files, scripts and activation | [3](https://docs.native-instruments.com/ni-tech-manuals/kontakt-manual/en/overview) | 12 December 2026 |
| 11 | Native Instruments Kontakt player, disk, files, scripts and activation | [4](https://docs.native-instruments.com/pdf-guides/kontakt/Kontakt_User_Guide_English.pdf#page=197) | 12 December 2026 |
| 11 | Native Instruments Kontakt player, disk, files, scripts and activation | [5](https://support.native-instruments.com/support/solutions/articles/69000879750-kontakt-error-message-not-activated-or-full-kontakt-required-) | 12 December 2026 |
| 12 | Spectrasonics architecture, streaming, browser and authorization | [1](https://support.spectrasonics.net/manual/Omnisphere/concepts/all.htm) | 12 December 2026 |
| 12 | Spectrasonics architecture, streaming, browser and authorization | [2](https://support.spectrasonics.net/manual/Omnisphere/concepts/arch_hierarchy/page02.html) | 12 December 2026 |
| 12 | Spectrasonics architecture, streaming, browser and authorization | [3](https://support.spectrasonics.net/manual/Omnisphere/system/streaming/index.html) | 12 December 2026 |
| 12 | Spectrasonics architecture, streaming, browser and authorization | [4](https://www.spectrasonics.net/support/knowledgebase/article/browser%2Blocations%2Bin%2Byour%2Bspectrasonics%2Binstruments/53/21) | 12 December 2026 |
| 12 | Spectrasonics architecture, streaming, browser and authorization | [5](https://www.spectrasonics.net/support/knowledgebase/article/view/219/11) | 12 December 2026 |
| 13 | Spectrasonics Keyscape editions and authorization | [1](https://www.spectrasonics.net/products/keyscape/) | 12 December 2026 |
| 13 | Spectrasonics Keyscape editions and authorization | [2](https://www.spectrasonics.net/support/knowledgebase/article/view/26/15) | 12 December 2026 |
| 13 | Spectrasonics Keyscape editions and authorization | [3](https://www.spectrasonics.net/support/knowledgebase/article/view/219/11) | 12 December 2026 |
| 14 | Spitfire signals, editions, license and storage | [1](https://support.spitfireaudio.com/en/articles/11815941-what-are-the-microphones-available-in-the-bbc-symphony-orchestra-professional) | 12 December 2026 |
| 14 | Spitfire signals, editions, license and storage | [2](https://support.spitfireaudio.com/en/articles/11815936-which-features-are-different-between-editions-of-bbc-so) | 12 December 2026 |
| 14 | Spitfire signals, editions, license and storage | [3](https://support.spitfireaudio.com/en/articles/11815831-bbc-symphony-orchestra-professional-faq) | 12 December 2026 |
| 15 | Toontrack library, mixer and installation | [1](https://www.toontrack.com/product/superior-drummer-3/) | 12 December 2026 |
| 15 | Toontrack library, mixer and installation | [2](https://www.toontrack.com/faq/how-do-i-route-multichannel-outputs-from-my-toontrack-plug-in-to-my-daw/) | 12 December 2026 |
| 15 | Toontrack library, mixer and installation | [3](https://www.toontrack.com/product-manager/) | 12 December 2026 |
| 16 | Celemony integrated editing, note tools and activation | [1](https://helpcenter.celemony.com/M5/doc/melodyneEssential5/en/M5tour_ProTools_ARA_IntroHub?env=proTools) | 12 December 2026 |
| 16 | Celemony integrated editing, note tools and activation | [2](https://helpcenter.celemony.com/M5/pdf/melodyneStudio5/en?env=logic#page=6) | 12 December 2026 |
| 16 | Celemony integrated editing, note tools and activation | [3](https://helpcenter.celemony.com/M5/doc/melodyneEssential5/en/M5tour_InstallationActivation?env=live) | 12 December 2026 |
| 17 | Antares modes, ARA and activation | [1](https://www.antarestech.com/documentation/auto-tune-pro-11) | 12 December 2026 |
| 17 | Antares modes, ARA and activation | [2](https://www.antarestech.com/documentation/auto-tune-pro-11/ara-audio-random-access/ara-features) | 12 December 2026 |
| 17 | Antares modes, ARA and activation | [3](https://help.antarestech.com/hc/en-us/articles/41076506074772-How-To-Activate-Your-License-With-Auto-Tune-Central) | 12 December 2026 |
| 18 | iZotope RX, Connect and licensing | [1](https://izotope.com/products/rx-standard) | 12 December 2026 |
| 18 | iZotope RX, Connect and licensing | [2](https://www.izotope.com/products/rx-standard?variant=46357444100267) | 12 December 2026 |
| 18 | iZotope RX, Connect and licensing | [3](https://support.izotope.com/hc/en-us/articles/47669779825549-How-to-use-RX-Connect-with-Avid-Pro-Tools) | 12 December 2026 |
| 18 | iZotope RX, Connect and licensing | [4](https://support.izotope.com/hc/en-us/articles/47669563497869-Welcome-to-iZotope-Product-Portal) | 12 December 2026 |
| 19 | iZotope Ozone editions, assistant and licensing | [1](https://www.izotope.com/products/ozone-standard) | 12 December 2026 |
| 19 | iZotope Ozone editions, assistant and licensing | [2](https://www.izotope.com/en/products/ozone/engineers) | 12 December 2026 |
| 19 | iZotope Ozone editions, assistant and licensing | [3](https://izotope.com/community/blog/how-to-use-master-assistant-in-ozone) | 12 December 2026 |
| 19 | iZotope Ozone editions, assistant and licensing | [4](https://support.izotope.com/hc/en-us/articles/47669563497869-Welcome-to-iZotope-Product-Portal) | 12 December 2026 |
| 20 | Youlean measurement, history and PRO activation | [1](https://cdn.youlean.co/wp-content/uploads/2021/02/Youlean-Loudness-Meter-2-MANUAL.pdf#page=13) | 12 December 2026 |
| 20 | Youlean measurement, history and PRO activation | [2](https://docs.youlean.co/youlean-loudness-meter/introduction/license-activation) | 12 December 2026 |
| 21 | Voxengo SPAN and large FFT option | [1](https://www.voxengo.com/product/span/) | 12 December 2026 |
| 21 | Voxengo SPAN and large FFT option | [2](https://www.voxengo.com/press/voxengo-span-2-6-fft-spectrum-analyzer-plugin-released-247/) | 12 December 2026 |
| 22 | Dolby panner requirements and motion | [1](https://professional.dolby.com/product/dolby-atmos-content-creation/dolby-atmos-music-panner/) | 12 December 2026 |
| 22 | Dolby panner requirements and motion | [2](https://professional.dolby.com/dolby-at-namm-2020/) | 12 December 2026 |
| 23 | Scaler modes, detection, export and plugin hosting | [1](https://downloads.scalermusic.com/Scaler-3_User_Guide.pdf#page=16) | 12 December 2026 |
| 23 | Scaler modes, detection, export and plugin hosting | [2](https://downloads.scalermusic.com/Scaler-3_User_Guide.pdf#page=29) | 12 December 2026 |
| 23 | Scaler modes, detection, export and plugin hosting | [3](https://scalermusic.com/wp-content/uploads/2025/06/Scaler-3-User-Guide-Print-Version.pdf#page=25) | 12 December 2026 |
| 23 | Scaler modes, detection, export and plugin hosting | [4](https://downloads.scalermusic.com/Scaler-3_User_Guide.pdf#page=9) | 12 December 2026 |
| 23 | Scaler modes, detection, export and plugin hosting | [5](https://downloads.scalermusic.com/Scaler-3_User_Guide.pdf#page=10) | 12 December 2026 |
| 24 | Image-Line sequencer manual | [1](https://www.image-line.com/fl-studio-learning-content/fl-studio-online-manual/html/plugins/VFX%20Sequencer.htm) | 12 December 2026 |
| 25 | Cableguys triggers, bands and sidechain | [1](https://downloads.cableguys.com/Cableguys-ShaperBox-3-Manual.pdf?v=3.6#page=42) | 12 December 2026 |
| 25 | Cableguys triggers, bands and sidechain | [2](https://downloads.cableguys.com/Cableguys-ShaperBox-3-Manual.pdf?v=3.6#page=44) | 12 December 2026 |
| 25 | Cableguys triggers, bands and sidechain | [3](https://downloads.cableguys.com/Cableguys-ShaperBox-3-Manual.pdf?v=3.5.6#page=33) | 12 December 2026 |
| 26 | Image-Line separation and edition changes | [1](https://www.image-line.com/fl-studio-learning-content/fl-studio-online-manual/html/playlist_stemseparation.htm) | 12 December 2026 |
| 26 | Image-Line separation and edition changes | [2](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/basics_new.htm) | 12 December 2026 |
| 27 | XLN XO, sample folders, export and installer | [1](https://www.xlnaudio.com/products/xo/) | 12 December 2026 |
| 27 | XLN XO, sample folders, export and installer | [2](https://www.xlnaudio.com/blog/endless-inspiration-with-xo) | 12 December 2026 |
| 27 | XLN XO, sample folders, export and installer | [3](https://support.xlnaudio.com/hc/en-us/articles/16920660349085-Adding-your-own-samples) | 12 December 2026 |
| 27 | XLN XO, sample folders, export and installer | [4](https://support.xlnaudio.com/hc/en-us/articles/16920459331485-Export-WAV-MIDI-Panel) | 12 December 2026 |
| 27 | XLN XO, sample folders, export and installer | [5](https://www.xlnaudio.com/release_notes?filter=online_installer) | 12 December 2026 |
| 27 | XLN XO, sample folders, export and installer | [6](https://support.xlnaudio.com/hc/en-us/articles/6435603158557-Installation-for-Windows) | 12 December 2026 |
| 28 | Novation FLkey 2 setup and encoder modes | [1](https://userguides.novationmusic.com/hc/en-gb/articles/35710499423890-Working-with-the-FLkey-2-37-in-FL-Studio) | 12 December 2026 |
| 28 | Novation FLkey 2 setup and encoder modes | [2](https://support.novationmusic.com/hc/en-gb/articles/34988081390866-FLkey-Comparison-Chart) | 12 December 2026 |
| 29 | Native Instruments browser and plugin management | [1](https://docs.native-instruments.com/online-guides/komplete-kontrol-manual/en/browser-and-presets.html) | 12 December 2026 |
| 29 | Native Instruments browser and plugin management | [2](https://docs.native-instruments.com/ni-tech-manuals/komplete-kontrol-manual/en/preferences) | 12 December 2026 |
| 29 | Native Instruments browser and plugin management | [3](https://www.native-instruments.com/pages/kontrol-setup) | 12 December 2026 |
| 30 | Apple Space Designer impulse response controls and files | [1](https://support.apple.com/en-ae/guide/logicpro/lgcef2af4d05/mac) | 12 December 2026 |
| 30 | Apple Space Designer impulse response controls and files | [2](https://support.apple.com/en-ae/guide/logicpro/lgcef2af4d05/10.7/mac/11.0) | 12 December 2026 |

## 10 Unverified

- Retail rankings move and unit sales are private. No representative market share, unique producer count,
  Pro Tools studio ranking or adoption across all three hosts can be inferred. Row-only classes in §4 use
  the supplied workflow descriptions. I did not separately confirm every product edition or continued sale.
- No end-to-end runtime, audio interface, account, hardware return, project save, foreign plugin scan or browser
  test was run. Local figures from the earlier study are limited to its fixtures. Every workload multiplication
  here is a scenario or an arithmetic bound. There are no vendor-specific CPU, disk throughput or latency results
  beyond the cited public numbers. In particular, no measured claim that a heavy synth fits either runtime.
- Vendor DSP topology, model weights and operators, SIMD widths, internal threads, sample codecs, actual page
  sizes, protected bank layouts, private messaging and activation internals are unknown. The proposed computations
  and failure states describe equivalent tasks. Exact missing-plugin behavior in each source DAW is unverified.
- No assumption of an Internet requirement for routine playback. The public material distinguishes several
  account, keyfile, manager and hardware workflows. Continuous connectivity, offline grace periods and exact
  entitlements for all editions remain unverified. The setup path for a Craft port is hypothetical.
- No detailed activation evidence used for ShaperBox, Vital's local engine, host-bundled effects or each individual
  controller package. XO installer notes do not establish its runtime checks. Omnisphere architecture and streaming
  pages span versions. The Logic file list refers to the cited version. A historical SPAN option is a stress case.
- UI budgets, script compatibility, audio worklet interruption, post-cut response under S's 50 ms target, output
  counts, interoperability, simultaneous offline/live isolation and platform-specific Native admission remain open.
  L's implementation facts are inherited study assumptions. The app plans and contracts are being edited.
- Vendor willingness, cost and refusal points in §7 are judgments. No interviews, licensing agreements, algorithm
  equivalence, transferred customer libraries or delivery certification are implied.
