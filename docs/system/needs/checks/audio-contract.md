# Audio workflows after the timing and streaming review

12 December 2026 · Design review against D120–122. Read the [original build sheets](../audio.md),
[earlier objections](audio.md), [SoundCraft plan](../../apps/soundcraft.md) and
[LoopCraft plan](../../apps/loopcraft.md) together. The verdict covers a new local implementation of
the named workflow. It says nothing about matching vendor sound, files, binaries or throughput.

## What each rewrite has to demonstrate

Each row numbers a build sheet in §3. The tests below are design requirements. Links in the table
identify manuals checked again in this pass. Other product requirements come from the sheets and
remain subject to primary verification. The Keyscape streaming page was blocked and the Scaler and
Youlean guides could not be rechecked. The counts are **8 buildable, 17 with loss and 5 blocked**.

| ID and workflow | Operation and app responsibility | Discriminating test or gap |
|---|---|---|
| 01 Pro-Q 4 · change [phase mode](https://www.fabfilter.com/help/pro-q/using/processingmode) | Reprepare the keyed insert with new latency and compensate parallel paths | Align a dry impulse after switching. A selected bus tap cannot edit a peer instance. |
| 02 Pro-L 2 · limit and [dither](https://www.fabfilter.com/help/pro-l/using/dithering) | Prepare look-ahead and oversampling before playback | A gain or resampler after the insert invalidates final dither. The host must own the last conversion. |
| 03 Renaissance Compressor · ride gain | Detector in the insert, reduction trace through telemetry | Reopen with the view closed. Verify attack and release through denormal decay under P2–3. |
| 04 Trackspacer · [duck from another track](https://www.wavesfactory.com/audio-plugins/manuals/Trackspacer-User-Manual.pdf) | Bind compensated key and main buses explicitly | Disconnect the key. Distinguish absence from connected silence. Reject feedback. |
| 05 VintageVerb · decay past input | Preallocate delay lines and declare tail | Bounce an impulse and compare the last nonzero samples with playback. Bound an infinite tail explicitly. |
| 06 EchoBoy · [tap tempo](https://www.soundtoys.com/wp-content/uploads/EchoBoy-Manual.pdf) and recall style | Editor writes a delay target, transport supplies tempo, local bank recalls controls | Change tempo inside a split block. No timer or preset read in process. |
| 07 Plini X · monitor a guitar | Fixed-layout amp chain and prepared cabinet response | Check mono input on a stereo return. Refuse implicit expansion and report helper delay before monitoring. |
| 08 UAD-2 1176 · external processing | Requires a device queue and clocked return | No device authority. Keep this separate from a software compressor such as SC071. |
| 09 Serum 2 · expressive layered synthesis | Voice-local modulation, indexed multisamples and stable occurrence IDs | Retrigger a pitch before its old release. Check P10–12 and name the supported voice and region bounds. |
| 10 Vital · edit wavetable | Keep a local table and per-note curves in the placement | Restore edits offline. A remote text service stays unavailable. |
| 11 Kontakt 8 · load a multi and change [preload](https://www.native-instruments.com/ni-tech-manuals/kontakt-manual/en/options-dialog) | Bind all regions, returns and preset values before switching | Fail the last digest, retain the playing multi. User instrument scripts remain unavailable. |
| 12 Omnisphere · layer patches | Reserve every part, onset and offset read before arm | Seek outside the pinned head. Exercise a live fade and offline wait. External synth control stays closed. |
| 13 Keyscape · release sustained notes | Sustain events, repeated keys and release voices share the placement budget | A synthetic 65-start burst exceeds 64. A synthetic 88 × 32 map needs 2,816 regions. Neither number describes a vendor bank. Test a resident release table separately. |
| 14 BBC Symphony Orchestra Professional · mix microphones | Use a common source clock for selected signals and compensate returns | Delay one microphone after seek. Independent page readiness cannot preserve the entire acoustic group. |
| 15 Superior Drummer 3 · replace hits and retain bleed | Analysis writes approved notes, player drives multiple outputs | Undo the detected hits together. A delayed room layer has the same group limitation as 14. |
| 16 Melodyne · [edit clips across tracks](https://helpcenter.celemony.com/M5/doc/melodyneEssential5/en/M5tour_ProTools_ARA_IntroHub?env=proTools) | Bound Job, source-indexed model, lane and prepared effect | The manual also analyzes beyond trimmed edges. Extending a Craft clip can expose unanalyzed sound. Test independent split owners and the missing joint edit below. |
| 17 AutoTune Pro 11 · switch live targets to graph correction | Optional note port for live pitch, ordered scan for graph edit | Reprepare on latency change. An unindexed range needs a new scan. Keep the previous curve on conflict. |
| 18 RX and RX Connect · repair selected dialogue | Authorized sample read, private analysis and an effect or an existing replacement asset | Change selection during repair. Discard stale output. External round-trip remains blocked. |
| 19 Ozone 12 · suggest and apply mastering controls | Qualify the exact offline model under D114 and stage parameter changes | Refuse unsupported graphs, leave the chain unchanged. No inference call on the live thread or final sink guarantee. |
| 20 Youlean · inspect loudness history | Maintain integrated values in signal state and rescan authorized audio for a report | Hide the panel and drop telemetry. Gaps cannot become a continuous measured log. |
| 21 SPAN · view spectrum and correlation | Spread the private transform across calls and reduce data for the view | P7 with the panel stalled must leave sound and frame alignment unchanged. |
| 22 Atmos Music Panner · deliver objects | A bed can use spatial buses. The task also needs external renderer delivery | Withhold the object workflow on a bed-only host. |
| 23 Scaler 3 · audition and commit chords | Local note chain plus a checked region or pattern `NotePatch` | Preview a shared pattern and undo once. Hosting an arbitrary instrument remains excluded. |
| 24 VFX Sequencer · [skip, tie and restart steps](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/plugins/VFX%20Sequencer.htm) | Persist pattern and seed. Generate occurrence IDs before the instrument in the same block | Tie across wrap, jump while held and release once. Reject a helper path that delays the note. |
| 25 ShaperBox 3 · restart envelope | Note-triggered effect with keyed audio and transport | Trigger at the last sample. Apply locally there even though an exported control takes effect next block. |
| 26 Stem separation · [extract to child tracks](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/playlist.htm) | Local inference plus new assets, tracks and aligned clips | Cancel during the last of six writes. File export alone cannot produce the editable playlist. |
| 27 XO · find and audition a sample | Paged authorized scan and durable digest index, then bank binding | Revoke mid-scan. Drop outstanding pages. There is no isolated preview voice with its own stop and routing. |
| 28 FLkey 2 · update pads and lights | Requires device input, feedback and controller scripting | A note port cannot claim the hardware. Refuse device integration. |
| 29 Komplete Kontrol · browse and load from hardware | Local preset index can display programs | No guest scanning of foreign binaries or device ownership. Keep missing entries inert. |
| 30 Space Designer · replace a long impulse response | Prepare a partitioned convolver and reserve both states during overlap | If the new kernel cannot fit, keep the old kernel or render offline. Check the complete P6 tail. |

## Missing operations

- **Joint clip edits.** [D122](../../sdk.md#bound-audio-clip) covers one placement. A multi-track editor
  still needs a host-selected set of targets, pinned maps and per-target read scope. Require
  `document.read`, scoped `media.read` and `document.edit` for cross-target work. Stage edits privately,
  compare every source and destination revision at adoption and commit or reject together. Test a slip
  on the second target during analysis. Removal needs an explicit keep-rendered or discard choice with
  restoration on undo. A shared package identity supplies none of this scope.
- **Editable stems.** [Audio edits](../../document-api.md#77-audio) can place an existing asset on an
  existing track. A future writer must bind each declared role to a rate, channel layout, source origin
  and length. Accept bounded non-overlapping pages, reject holes or non-finite samples and seal each
  result privately. Stage the assets, ordered child tracks, aligned regions, routing and optional source
  mute in one draft. Recheck grants, source stamp, destination topology, quota and all roles on resume
  and at adoption. One undo restores the original. A checkpoint can retain private work but cannot
  publish half a set. These operations remain proposals. Withhold SC027 and LP039 until both the model
  and the edit have proofs.
- **Correlated sounds.** A grouped start would need one reservation and one readiness decision across
  every microphone, one aligned fade on failure and explicit offline cancellation. Model the whole group
  against the existing command and byte limits before considering an extension. A larger region directory
  alone cannot solve simultaneous release traffic.

## Inventory reconciliation

Expanded every §3 heading and §4 range in [the study](../audio.md) against the three original tables.
34 direct IDs plus 266 grouped IDs cover SC001–100, PT001–100 and LP001–100 once each. Several product
rows have no inventory tag. Treat the class verdicts as leads. The following corrections take precedence
for these tasks. Pass 24 adds [one proposed test per ID](audio-workflows.md) and separates
three cases below. Individual source verification and host execution remain open.

| IDs | What a recreation requires beyond the class label |
|---|---|
| SC002–004, SC078–079, SC082, PT100, LP042, LP084 | A small imported kit can stay resident. A large one needs D121 admission and repair. Allow bounded local sets with loss. Refuse a missing layer before switch. |
| SC021, SC088, LP010, LP013, LP082 | Distinguish a compiled transform from user-authored note or DSP code. No general script engine in the audio callback. Do not mark those scripting tasks covered by a fixed effect. |
| SC028, SC031, LP011 | A note patch does not expose a chord track, change project tempo or edit arbitrary channel step attributes. Require the corresponding typed host operation or report limited output. |
| SC051, SC072, LP019, LP080, LP083 | Save internal graphs by value. Recheck child authority, cycles and missing children on reopen. Foreign hosting stays excluded. |
| SC053, PT015–020, PT066 | Inspect the actual graph and weight rights. Separate a compiled local filter from a model Job. A successful offline test says nothing about live inference. |
| SC097, PT001–002, PT005, PT013 | Pin guide and target independently. A reference on another track requires its own scope. Recheck both at adoption. No companion link. |
| PT006–007, PT067, PT070 | Writing a reviewed lane interval is distinct from acquiring live write ownership or a physical control surface. Test a competing edit before adoption. |
| PT038, PT042–043, PT061, PT065 | Compare main layouts and each extra bus before arm. A separate LFE return cannot authorize a change in main channel count. |
| PT053–055, PT059, PT079 | Host export must identify the last gain and bit-depth conversion. Refuse a last-stage guarantee after an insert if any gain remains. |
| PT087 | A recorded drum trigger needs compensated audio. Prove detector-to-sample alignment across a block cut or use an offline note pass. A bare instrument note port cannot detect an incoming audio transient. |
| LP050 | A vocoder needs a modulator and a carrier. Bind the synth bus as a compensated key or route notes to an internal synth. A hit detector would discard the sustained input. |
| SC034, PT030 | Match surround or ambisonic layouts. Withhold moving objects without a timed metadata event and sink. See the [three controls](audio-workflows.md#three-distinctions-that-change-the-test). |
| LP015, LP017 | A note effect has one output. Independent destinations and per-note color groups need explicit support. Releasing one of two identical pitches must reach its original destination. |
| SC024, LP018, LP025–028, LP070–071 | Route exported envelopes at the next block. Same-sample modulation stays inside one processor. |
| LP040, LP062, LP089 | Distinguish authorized analysis from transport capture, private audition and writing library metadata. Test each independently. |
| SC019–020, SC035–037, SC099, LP022–024, LP030–031, LP063, LP091–097 | Separate local mapping from physical, virtual or network delivery. Do not turn a note event, panel or native helper into device access. |

## Timing evidence

[Live's CPU guide](https://www.ableton.com/en/manual/computer-audio-resources-and-strategies/) motivates
recording peaks and scheduling interruptions. [Web Audio 1.1](https://www.w3.org/TR/webaudio-1.1/)
distinguishes the context quantum from system callback buffers. [Apple's overload guide](https://support.apple.com/en-us/108295)
separates drive and CPU pressure and describes keeping attacks resident. The stop, budgets and gate
thresholds here are Craft design choices.

SoundCraft `6d26c3317e52`, `crates/playback/src/callback.rs` lines 431–432, 674–708, 753–760 and
819–846 plus `lib.rs` line 46, derives the source quantum from device frames, the session/device
rate ratio and speed, rounds up and clamps to 1–512. At 64 device frames and 48 kHz, a 96 kHz session
at double speed asks for 256 source frames. Even a loop split after seven frames shares the 1⅓ ms
device period. In `crates/mix/src/offline.rs` lines 46 and 99–130 the first block can retry four times
and still warn. A required plugin page needs a cancellable wait or an explicit failure before publication.
LoopCraft `ecb7062f08ea` remains study evidence with no local checkout.

## Bounded checks run

Scratch Rust checks on x86-64 Linux, outside the repositories. These exercise layout, arithmetic and
state predicates only. [P1–P21](../audio-proof.md#5-the-proof-set) remain unrun qualification work.

| Check | Input and observed result |
|---|---|
| Event storage | Native C layout for two u16 tags after a u32 offset, then two u32 fields, f32, u32 and f64. Size 32, alignment 8, offsets 0, 4, 6, 8, 12, 16, 20, 24. Wire codecs and other targets still need fixtures. |
| Split precision | All 257 cuts of 256 frames with an empty span at each cut, unit ramp over [17,190). Absolute phase matched 44,461 f32 evaluations. Restart from a rounded intermediate changed 1,088 samples. Restarting the knot clock changed 162 splits. |
| Two clocks | 375 feasible elapsed and CPU pairs at 44.1, 48 and 96 kHz, six sizes from 32 to 1,024. Checked equality and both sides of deadline and stop. No monitor latency measured. |
| Retirement | Enumerated 80 orders of ready, close, duplicate close, retire and handoff with a close before handoff. Exactly one batch was eligible iff ready preceded first close and retirement followed handoff. Real concurrent resource lifetime remains unproved. |
| Supply | 72,864 cuts including fractional phases, rates ¼ through 4 and lengths 1–1,024. Adjacent ceiling differences always added to the full interval. 13 of 48 P12 reservations exceeded the cap. |
| Bank | Parsed four [Bells](../../sdk-examples.md#l-bells-a-streaming-instrument-with-a-preset-bank) TOML fragments, recomputed both SHA-256 values from 65,580-byte WAVs and rejected 13 mutated fixture or binding cases including duplicate keys, wrong program, malformed hash and reversed expected order. This checked the example's own expected digests, not a product loader. |
