# Is the audio contract realistic, and what must the proof set measure

12 December 2026 · Research for the design, not a plan of record · Part of `docs/system/needs/`, under
[the spine](../00-spine.md)

Nothing in the design is built. This file tests D9, D85 and D86 in [decisions.md](../decisions.md) and sections 4 and
12 of [limits.md](../limits.md) against public evidence. It follows the rules in [README.md](README.md): every fact has
a source beside it, and anything I could not open or confirm is marked unverified and listed again in section 8.

Section 5 now follows D109–110 and D115–122. Other sections record the earlier investigation and proposals.
Use the [workflow review](checks/audio-contract.md) for current limits and evidence.

## 1 Summary

1. The in-process Wasm path is realistic for filters, dynamics, delays, algorithmic reverb and moderate synths. Public
   figures put optimised Wasm at 1.2 to 1.7 times native for DSP. That agrees with the one local measurement.
2. No public benchmark covers oversampled saturation, a neural amp, a long convolution or a 384-oscillator synth in
   Wasm against native. The ten rows that "owe a proof" still owe it. Section 5 lists the 21 tests.
3. Wasm has three fixed handicaps against a native build: 128-bit vectors only, no fused multiply-add under D3, and
   no control of denormals from inside the guest. The first two cost most on machines with 256-bit vectors.
4. The native helper with one block of latency has shipping prior art. JACK's robust mode and Vienna Ensemble Pro's
   latency buffers do the same trade. Apple measured about 40 µs per render cycle for a synchronous process hop.
5. D85's late rule does not match what hosts do or can do. An in-process call that is late has already cost the
   device its deadline. Hosts meter, glitch and sometimes stop. None I found swaps in the dry signal.
6. D85's deadline is defined on the wrong quantity. Hosts split blocks and run tracks that are not live at larger
   buffers. The deadline must follow the device period of the path, not the frame count of one call.
7. D86 has the right outline. It is the LinuxSampler design: the audio thread posts commands, a disk thread fills
   buffers, the audio thread never blocks. It lacks preload, read-ahead, a copy budget, a decode owner and a page size.
8. Every documented sampler keeps the head of each sample in memory: 6 to 60 kB in Kontakt, 8,192 frames in HISE,
   2,048 to 4,096 frames in the Synchron Player. D86 does not mention preload at all.
9. The event list in D85 matches current standards in kind. It is missing note end, note identity, raw MIDI, ramps on
   expression and modulation, and a cap on events per block.
10. Stem separation does not fit a live path of any sort. A Wasm build of a current model took about six times the
    track length on one thread. Use an offline Job with a qualified model under [D123](../decisions.md).

## 2 Scope and method

The questions are those in the task: speed, existing sandboxed audio systems, out-of-process hosting, disk-streaming
samplers, real-time rules and event precision. Then a verdict for eleven product classes, a proof set, and changes to
the contract.

I read the local files first: [decisions.md](../decisions.md) rows D9, D85 and D86, [limits.md](../limits.md)
sections 4 and 12, [audio.md](audio.md), [checks/audio.md](checks/audio.md) and
[engine-perf.md](../research/engine-perf.md). Public pages were fetched and read on 12 December 2026. Where a page
would not open, I used the search engine's excerpt and say so. No query carried a name from this project.

Plugin standards and products are described in my own words from public prose documentation. I did not open SDK
headers or sample code. Arithmetic that is mine is marked "my arithmetic". Estimates that are mine are marked
"estimate".

Block periods used throughout, at 48 kHz: 32 frames is 0.667 ms, 64 is 1.333 ms, 128 is 2.667 ms, 512 is 10.667 ms.
At 96 kHz, 64 frames is 0.667 ms (my arithmetic).

## 3 Evidence

### 3.1 Speed of Wasm against native for DSP

**What is measured in public.**

| Source | Workload | Result |
|---|---|---|
| Local study, one laptop | Stereo biquad, per sample, guarded Wasmtime | 1.43× at 32 frames, 1.28× at 64, 1.22× at 128, 1.17× at 512 ([engine-perf.md §2.3](../research/engine-perf.md)) |
| WebCLAP project | Whole CLAP plugins on Wasmtime through its bridge | "approximately 1.5x the CPU" of native, self-reported, configuration not stated ([WebCLAP][webclap]) |
| Faust team, 2018 | A set of Faust DSPs, C++ and LLVM against Wasm in a standalone LLVM-based runtime | Wasm slower in most cases, "up to almost 66% slower" in the worst ([Faust paper][faust] §7) |
| Faust team, 2018 | The same set in Chrome against native | 4.8× slower for a filter bank that leans on `pow`, 2.8× for a tuned-bar physical model, near parity for a Karplus string ([Faust paper][faust] §6.7) |
| Jangda and others, 2019 | SPEC CPU in browsers | 45% slower in Firefox and 55% in Chrome on average, peaks of 2.08× and 2.5× ([arXiv 1901.09056][jangda]) |
| Firefox, 2021 | Five libraries compiled through Wasm and run in process | "modest overhead"; some parts judged too performance-sensitive for it ([Mozilla Hacks][rlbox]) |

The Faust and SPEC figures are old and scalar. They predate fixed-width SIMD in browsers. They still show the shape:
recursive filters and table reads sit near native, and code that leans on `pow`, `exp` or `tanh` falls far behind
unless the math is rewritten. The local study saw the same thing: a `powf` loop from the guest's standard library ran
8.9 times slower than native ([engine-perf.md](../research/engine-perf.md), decisions table row 2).

**What is not measured in public.** I found no published native-against-Wasm figure for oversampled saturation, a
neural amp model, partitioned convolution, an FFT with SIMD, or a polyphonic synth. The `pffft.wasm` port says its
SIMD build is "much faster" than its scalar build and offers a benchmark page, but prints no number
([pffft.wasm][pffft]). A public stress page compares JavaScript and Wasm string models in a worklet and also prints
no number ([karplus-stress-tester][karplus]).

**SIMD.** Wasm vectors are 128 bits wide. A toolchain that compiles 256-bit intrinsics to Wasm emulates each with two
128-bit operations, and fused multiply-add needs the relaxed SIMD extension ([Emscripten SIMD][em-simd]). D3 turns
relaxed SIMD off. So a native build with 256-bit vectors and fused multiply-add can beat the Wasm build by more than
the engine overhead on the same source. One native neural amp port states that its figures come from such a build
([nam-rs benchmarks][namrs]). On machines whose native vectors are also 128 bits wide this gap does not exist
(estimate; not measured).

**The host boundary.** One host-to-guest call costs 30 ns locally, 5% of one biquad at 64 frames
([engine-perf.md §2.3](../research/engine-perf.md)). I found no public per-call figure for Wasmtime to set beside it.
The cost of a process boundary is in section 3.3.

**Interruption checks.** Wasmtime documents epoch checks at "around a 10% slowdown" and fuel as costlier
([Wasmtime: interrupting][wt-interrupt]). The local study saw 17% to 43% on a tiny per-sample loop
([engine-perf.md §2.3](../research/engine-perf.md)). Short blocks pay more because the check sits at the loop head.

**Bounds checks.** Wasmtime states that explicit bounds checks have been measured at 1.2 to 1.8 times slower, and
that it removes them by reserving at least 4 GiB of address space per memory and letting guard pages trap
([Wasmtime: fast execution][wt-fast]). SpiderMonkey describes the same scheme and says it falls back to explicit
checks on 32-bit devices and memory-constrained phones ([SpiderMonkey blog][mem64]). The same post reports that
64-bit Wasm memories run 10% to over 100% slower because the trick is impossible there. That supports D3's 32-bit
choice and D86's page pool outside instance memory.

**Denormals.** Three facts matter.

- The guest cannot switch them off. Wasm SIMD "does not have control over managing floating point rounding modes or
  handling denormals", and the flush-to-zero macros are fixed off ([Emscripten SIMD][em-simd]). The Faust authors
  call this "a serious issue" and add software flush code to every recursive loop ([Faust paper][faust] §4.2.5, §8).
- The cost is real on x86. Subnormal operands "may take as many as 100 additional clock cycles, causing the fastest
  instructions to run as much as six times slower" ([Wikipedia: subnormal number][subnormal]). The Faust authors saw
  "a lot of float denormals" in physical models ([W3C audio list][letz]). The local study measured only +19% on one
  biquad ([engine-perf.md §2.3](../research/engine-perf.md)). A browser engineer wrote in 2017 that ARM has no
  penalty; that is his understanding, not a measurement ([W3C audio list reply][toy]).
- The host can fix it on desktop only. The local study found that code from Wasmtime's compiler obeys the calling
  thread's flush flags ([engine-perf.md §2.3](../research/engine-perf.md)). In a browser the worklet must keep
  denormals intact for JavaScript: a web platform test asserts exactly that ([WPT denormal test][wpt-denormal]).
  Chrome ran its built-in audio graph with flush-to-zero on in 2017 and called the same setting "problematic" for a
  worklet ([W3C audio list reply][toy]). Whether a Wasm module inside a worklet inherits a flushed thread today is
  unverified.

So D85's sentence "the host sets flush-to-zero where the engine can" is correct and incomplete. On the web the guest
must flush in software, and software flushing is "continuously a bit slower" ([Faust paper][faust] §6.5).

### 3.2 What sandboxed audio systems report

**Browser worklets.**

- Block size. The render quantum defaults to 128 frames. The 1.1 specification adds a size hint and requires support
  from 1 frame up to 6 seconds ([Web Audio API 1.1][webaudio] §2.5). At 48 kHz the default budget is about 2.67 ms
  ([Chrome profiling guide][chrome-profile]).
- Other block sizes. A Wasm routine that wants 512 frames sits behind two ring buffers inside the worklet
  ([Chrome design pattern][chrome-pattern]). That adds its own buffering delay.
- Thread priority. Chrome's guide says the worklet thread "is not a real-time priority", unlike the device thread
  ([Chrome profiling guide][chrome-profile]). Emscripten's guide says the callback runs "with real-time processing
  priority" ([Emscripten audio worklets][em-worklet]). The two disagree; I could not settle it.
- Known failures. Garbage collection runs on the worklet thread, and a collection longer than the budget glitches the
  stream. Missed render deadlines do the same ([Chrome profiling guide][chrome-profile]). Wasm is recommended because
  it makes no garbage ([Chrome design pattern][chrome-pattern], [Emscripten audio worklets][em-worklet]).
- Metering. Chrome shows "render capacity", the share of the budget used, and the specification adds playback
  statistics ([Chrome profiling guide][chrome-profile], [Web Audio API 1.1][webaudio]).
- The specification's own verdict on a miss: a glitch is "a catastrophic failure" that "MUST be avoided"
  ([Web Audio API 1.1][webaudio], "Audio Glitching").
- Voice counts. I found none published for a Wasm synth in a worklet.

**Native hosts that run Wasm plugins.** The WebCLAP bridge is the only one I found that publishes a figure: about
1.5 times native on Wasmtime. Its notes also say some engines cap a Wasm memory at 2 GB, and that its plugins may
start their own threads through shared memory ([WebCLAP][webclap]). D3 forbids the threads, so its figure may include
plugins that would not run here unchanged.

**A shipping time-stretcher in Wasm.** One time and pitch library ships an official Wasm and worklet build
([Signalsmith Stretch Web][stretch-web]). It is an existence proof that a phase-vocoder class effect runs live in a
worklet. No CPU figure is published.

### 3.3 Out-of-process plugin hosting in shipping software

**The cost of one hop.** Apple measured the overhead of talking to an out-of-process Audio Unit as "on the order of
40 microseconds per render cycle", and noted that at 32 frames this "could be significant at 5.5 percent"
([WWDC 2015 session 508][wwdc508], transcript and slide "IPC overhead ~40 µs per render cycle"). Since macOS 11 the
system loads Audio Units into a separate process depending on architecture or host preference, "to increase stability
and security" ([Apple: out-of-process audio units][au-oop]).

FL Studio's manual puts bridging at "approx 1-2% per plugin" of CPU and warns it "can also decrease stability for
some" plugins ([FL Studio wrapper][fl-wrapper]).

**Why one host refuses.** Ardour's developers argue that a synchronous hop per plugin does not scale. They put the
fixed cost of a context switch near 3 µs and the real cost for audio code between 10 and 300 µs. For 128 tracks with
three plugins each they count 256 to 768 switches a block, 7.7 to 23 ms at 30 µs each, against a 1.3 ms period at 64
frames ([Ardour: plugins in process][ardour]). These are their estimates, not measurements of a product.

**How latency is traded.**

- JACK's redesign describes two modes. In the synchronous mode the server waits for the client graph. In the "robust"
  mode it does not wait and uses "the output buffers produced during the previous cycle", which "adds a one buffer
  more latency". A slow or crashed client then yields an incomplete mix and an overrun notice, not a stalled device
  ([jackdmp paper][jackdmp] §3.4). This is the D9 native path exactly.
- Vienna Ensemble Pro lets the user choose. "None" adds no latency and "adds a lot of strain to the CPU". "2 buffers"
  adds two device buffers: at 256 samples the live latency becomes 768 samples. Playback is compensated
  ([VE Pro manual][vep], read through a search excerpt; the page did not open).

**Shared memory and wake-ups.**

- JACK keeps port buffers and graph state in shared memory and uses lock-free state changes
  ([jackdmp paper][jackdmp] §3.3, §4.2). The wake primitive per platform is unverified.
- yabridge moved to shared-memory audio buffers with socket messages for everything else, to cut copies
  (release note, read through a search excerpt). Its README says overhead "should" be minimal, "but you may still
  notice an increase in latency spikes and overall DSP load", and that the first fix is real-time scheduling. It adds
  that hosting all instances of one plugin in a single process can "greatly reduce overall CPU usage and get rid of
  latency spikes" ([yabridge README][yabridge]).
- Apple's audio workgroups let real-time threads in several processes share one deadline with the device thread.
  Only real-time threads may join ([Apple: audio workgroups][au-workgroups]).

**How crash isolation is presented.**

- Bitwig offers five modes: inside the engine, all plugins together, by manufacturer, by plugin, and each instance
  alone. More isolation "will require more computing resources". After a crash the device shows a notice with "Reload
  Plug-in" and "Reload All Plug-ins", and in many cases audio keeps playing ([Bitwig user guide][bitwig-guide],
  [Bitwig support][bitwig-support]). Bitwig publishes no latency or CPU figure.
- REAPER offers "Separate process" (one shared helper) and "Dedicated process" (one helper per plugin). A crash in a
  dedicated process takes down only that plugin ([Sound on Sound][sos-reaper]).

**What users report.** All of this is anecdotal and read through search excerpts: one Bitwig user saw CPU spikes with
each instance alone and fewer with plugins hosted together; Waveform users report that its sandbox process can hang or
crash and need killing by hand. Neither is verified.

**Reading for the design.** One helper per package per document (`helper.count`) matches the grouping that Bitwig's
"by plug-in" mode and yabridge's groups recommend. One block of latency matches JACK's robust mode. What the design
does not yet match is scheduling: every source that discusses it says the helper's audio thread must be real-time.

### 3.4 Disk-streaming samplers

**The common design.** LinuxSampler's own description: "the first part of each sample must be cached in RAM" for low
latency triggering; sample data for each active voice goes "from the disk thread to the audio thread using lock-free
ring buffers", so "the audio thread never blocks"; and "the audio thread issues commands to the disk thread which
start/stop the streaming of voices" ([LinuxSampler news][ls-news]). Logic's sampler says the same in one line: "only
the initial attacks of audio samples are loaded into the computer RAM; the rest of the sample is streamed in
real-time" ([Apple: avoid system overloads][logic-overload]).

**Preload and buffer sizes.**

| Product | Preload per sample | Stream buffer | Voices | Source |
|---|---|---|---|---|
| Kontakt | 60 kB by default; "as low as 6KB" on a fast SSD; per instrument or global | not stated | not stated | [Spitfire on Kontakt][spitfire-dfd], [Spitfire on SSDs][spitfire-ssd] |
| HISE | 8,192 frames; −1 loads the whole sample | 4,096, in "two streaming buffers which are swapped" | 256 hard limit by default, 20 ms fade when over | [HISE sampler settings][hise] |
| Spitfire's own player | "Preload Buffer Size", user set; raising it "can greatly reduce CPU strain" | "Stream Buffer Size", user set | "Maximum Voices"; do not go below 64 | [Spitfire plugin settings][spitfire-plugin] |
| Spitfire's own player, defaults | 12,288 | 65,536 | 512 | Forum posts in a search excerpt; unverified |
| Synchron Player and Pianos | Set per drive by a speed test: 4,096 under 100 MB/s, 2,048 over; "usually 3072" for the pianos; 32,768 the largest offered | not stated | per-microphone and per-key voice caps | [Synchron Player settings][vsl-player], [Synchron Pianos settings][vsl-pianos]; search excerpts, pages did not open |
| Keyscape | "Pre-Load Memory Size", 22,000 to 66,000 recommended, 60,000 default; the control ranges from 1,000 to 100,000 samples | "Num Bytes Per Read" and a "Stream Brake" that defers reads | not stated | [Keyscape streaming][keyscape] |
| LinuxSampler | 32,768 sample points by default, set at build time | one RAM buffer per stream | not stated | Mailing list in a search excerpt; unverified |

**Memory in practice.**

- At Kontakt's default, 50,000 samples preload 3.0 GB; at 6 kB they preload 0.3 GB (my arithmetic).
- An 88-key piano with 16 velocity layers and separate releases has 2,816 zones
  ([checks/audio.md §3.3](checks/audio.md), its estimate). With eight microphone positions that is 22,528 files. At
  8,192 stereo f32 frames each the preload is 1.38 GiB (my arithmetic).
- One Synchron piano user reports 13.88 GB resident with all microphones at a 16,384 preload (forum post in a search
  excerpt; unverified).
- A drum library vendor's staff say libraries made for its current sampler load "under 16GB" and that the samples are
  not streamed; a cached mode loads each sample when first hit, with a possible dropout on that first hit (forum posts
  in a search excerpt; unverified).
- Stream buffers are small beside preload. 512 streams with two 4,096-frame stereo f32 buffers each hold 32 MiB (my
  arithmetic).

**Voices and streams.** The documented defaults are 256 (HISE) and a floor of 64 (Spitfire). One Synchron piano user
saw 700 voices on the player's meter with all microphones (forum post in a search excerpt; unverified). The earlier
study found 20 signals in one orchestral library ([checks/audio.md §2](checks/audio.md), row 4). A stream count is
notes times layers times microphones, so 500 to 1,000 streams is the range to test (estimate). At 24-bit stereo, 512
streams read 147.5 MB/s from disk (my arithmetic).

**A missed read.** Vendors describe glitches and offer bigger buffers. Keyscape: raising preload makes it "less
likely that glitches will occur due to streaming problems", and deferring reads too far "may lead to streaming
glitches" ([Keyscape streaming][keyscape]). Spitfire: a larger buffer can "resolve issues with dropouts or clicks and
pops" ([Spitfire on glitches][spitfire-glitch]). Live: "if the disk cannot read or write audio quickly enough, you may
hear audio dropouts and see the Overload indicator flash" ([Live manual][live-manual]). Logic counts disk load on its
own meter and can raise an overload alert from it ([Apple: avoid system overloads][logic-overload]). No vendor
documents a graceful miss.

**Judging D86 against this.**

| D86 says | Prior art | Verdict |
|---|---|---|
| `process` posts page requests without waiting | The audio thread sends start and stop commands to a disk thread ([LinuxSampler news][ls-news]) | Right shape. Wrong grain: products stream ahead of a voice, they do not ask page by page |
| The host loader fills them | A disk thread refills a ring per voice ([LinuxSampler news][ls-news]); two swapped buffers per stream ([HISE][hise]) | Right. Needs a stated read-ahead distance |
| A page pool outside instance memory | Not comparable; native samplers have one address space | Sound, and needed: 64-bit Wasm memory costs 10% to 100% ([SpiderMonkey blog][mem64]) |
| Pages copied or mapped into the instance between blocks | Not comparable | Copy only, and bounded. See below |
| A miss is `Pending` and the voice fades | Products glitch | Better than practice, if the notice comes early enough to fade |
| Nothing on preload | Every product preloads the head of each sample | Missing, and it is the largest memory term |
| Nothing on decoding | Not confirmed from public pages | Missing: someone must decode compressed samples off the audio thread |

Copying whole pages on demand does not survive a chord. One hundred notes on eight microphones need 800 pages. At 64
KiB a page that is 50 MiB, and at the 6.5 GiB/s the local study measured for host-to-guest copies
([engine-perf.md §2.5](../research/engine-perf.md)) it takes 7.5 ms, more than five periods at 64 frames (my
arithmetic). Copying only the frames each stream will play this block is bounded: 512 stereo f32 streams at 64 frames
are 256 KiB, about 38 µs, 2.8% of the period (my arithmetic, from the same copy rate).

Mapping is not a portable alternative. Core Wasm has no way to map host pages into a memory; a proposal for memory
control is still "exploring" ([SpiderMonkey blog][mem64]). Wasmtime lets a host supply its own memory
([Wasmtime `MemoryCreator`][wt-memcreator]), but remapping pages is an operating-system call of unknown duration, the
thing the audio thread must never make ([Bencina][bencina]).

### 3.5 Real-time rules, overrun policies and meters

**What must never happen on the audio thread.** The standard reference lists them: anything that blocks (a mutex, a
semaphore, another thread, disk, network), memory allocation and release, any operating-system or library call whose
worst case is unknown, and algorithms with good averages and bad worst cases. Its rule is "If you don't know how long
it will take, don't do it." It also warns about page faults and suggests locking real-time memory into RAM
([Bencina][bencina]). Clang's real-time sanitizer enforces the same list at run time: `malloc`, `free`,
`pthread_mutex_lock` "or anything else known to have a non-deterministic execution time"
([RealtimeSanitizer][rtsan]).

The design already forbids all of these inside `process` ([sdk.md §5.9.3](../sdk.md)). The evidence adds one item:
the page-fault warning applies to a 4 GiB instance and to preload pages in the pool.

**What hosts do when processing is late.**

| Host | Documented behaviour | Source |
|---|---|---|
| Logic Pro | A "system overload alert that interrupts playback or recording" | [Apple: avoid system overloads][logic-overload] |
| Pro Tools | CPU overload errors, seen most at 32 and 64 sample buffers; playback stops, and an option ignores errors | [Sweetwater on -9171][sw-pt]; the stop and the option are from search excerpts, unverified |
| Ableton Live | Keeps playing with "audio dropouts or crackles"; the CPU overload warning is off by default | [Live manual][live-manual] |
| FL Studio | Counts underruns; "you will usually hear clicking, popping or crackling"; "Safe overloads" lowers the mixer thread's priority so the interface stays alive | [FL Studio audio settings][fl-audio] |
| JACK, robust mode | Mixes without the late client and notifies it of an overrun | [jackdmp paper][jackdmp] §3.4 |
| Browsers | Glitch; report render capacity | [Chrome profiling guide][chrome-profile] |
| macOS device thread | A late client "misses its deadline, which results in an audio overload and an interruption in audio playback" | [Apple: audio workgroups][au-workgroups] |

I found no host that documents replacing a late plugin's output with its dry input, and none that documents automatic
bypass of a slow plugin. FL Studio's "Smart disable" stops idle plugins, which is a different thing
([FL Studio wrapper][fl-wrapper]).

**How hosts avoid being late.** They give only live paths the small buffer.

- Logic has a separate "Process Buffer Range" beside the I/O buffer and advises a small I/O buffer when recording and
  a large one when mixing ([Apple: avoid system overloads][logic-overload]).
- Cubase and Nuendo process tracks that are not record-enabled or monitored ahead of time in a larger buffer, and
  keep live tracks on the device buffer ([Steinberg: ASIO-Guard][asio-guard], read through a search excerpt; the page
  did not open).
- FL Studio advises 10 to 20 ms buffers and offers a triple buffer that doubles latency
  ([FL Studio audio settings][fl-audio]).

**How hosts meter plugin cost.**

- Live "measures the time needed to process each audio buffer and compares it to the time it takes to play one audio
  buffer". It shows an average and a current (peak) value, bases its overload indicator on the peak, and shows a
  six-step impact meter per track ([Live CPU meter][live-cpu], [Live manual][live-manual]).
- Logic shows one meter per processing thread and a disk meter ([Apple: avoid system overloads][logic-overload]).
- REAPER shows CPU per track in its performance meter (search excerpt; unverified).
- Chrome shows render capacity as a share of the budget ([Chrome profiling guide][chrome-profile]).

`audio.meter` uses the same measure as Live. It differs in using the 99th percentile where Live uses the peak.

### 3.6 Event precision in current standards

| Standard | Automation | Per-note data | Source |
|---|---|---|---|
| VST 3 | The host sends points sorted by offset inside the block, enough for "a sample-accurate reconstruction of the underlying automation curve". The plugin decides "how much processing time to spend on automation accuracy" | Note expression per note identifier: tuning, volume, pan and custom types | [VST 3 parameters][vst3-params], [VST 3 note expression][vst3-noteexp] |
| CLAP | A "single event queue for all kinds of parameter changes, timing and MIDI" | "per-note automation and modulation"; modulation is a temporary, non-destructive offset; per-voice modulation of polyphonic plugins; a voice-information extension so the host knows the voice count; host tuning is a draft extension | [u-he on CLAP][uhe-clap], [CLAP README][clap-readme] |
| Audio Unit v3 | A scheduled change carries a sample time and a ramp length in frames; a parameter that cannot ramp ignores a nonzero ramp | not checked | [Apple: schedule parameter block][au-sched] |
| MIDI 2.0 | 32-bit controller data | 16-bit velocity, per-note controllers, 32-bit pitch | [MIDI Association][midi2] |
| MPE | Each note gets its own channel so pitch bend and controllers apply per note | pitch, pressure and one more axis per note | [MIDI Association: MPE][mpe] |

Sample-accurate automation is a cost hosts expose. Logic has a "Sample Accurate Automation" setting and tells users
to turn it off to save CPU ([Apple: avoid system overloads][logic-overload]).

**The control quantum.** Csound's default control period is 10 samples ([Csound manual][csound]). SuperCollider's is
64 ([SuperCollider ServerOptions][sc]). One open synth computes in 32-sample blocks and interpolates modulation
inside them; its modular port uses 8 ([Surge XT Rack manual][surge], read through a search excerpt; unverified). So
16 samples is inside the range real engines use. At 48 kHz it is a 3 kHz control rate.

**Judging the D85 list.** Notes, pressure, per-note expression, parameter set, parameter ramp, modulation, transport
and tuning each have a counterpart above. Four things the standards carry are not in the list:

- A note identifier separate from pitch, and a note end or choke. VST 3 keys expression on a note identifier
  ([VST 3 note expression][vst3-noteexp]). CLAP has a voice-information extension "important for polyphonic
  modulations" ([CLAP README][clap-readme]). The earlier SDK text had `Choke`; the D85 list does not
  ([sdk.md §5.9.2](../sdk.md), [revision-2.md](../revision-2.md) row "Audio").
- Raw MIDI. CLAP plugins "can receive and send any MIDI event on multiple ports" ([u-he on CLAP][uhe-clap]).
- Ramps on expression and modulation. Without them a host must send steps. Sixty-four voices with three dimensions at
  a 16-sample quantum are 6,144 events in a 512-frame block, 147 KiB at 24 bytes each (my arithmetic).
- A cap on events per block. No row in [limits.md §12](../limits.md) sets one.

## 4 Verdict by product class

"Fits Wasm" means in process under D9. "Helper" means the native helper with one block of latency. Every "fits" below
is conditional on the named proof in section 5. Confidence is mine.

| Class | Verdict | Evidence | Confidence |
|---|---|---|---|
| Dynamics and EQ | Fits Wasm. Linear-phase EQ with long filters belongs to the convolution row | Biquad at 1.17× to 1.43× locally. Recursive filters near native in the Faust set ([Faust paper][faust]). Gain computers need fast `log` and `exp`: `powf` ran 8.9× slower locally | High for minimum-phase; medium for linear-phase |
| Saturation and amp simulation with oversampling | Fits Wasm at low factors (estimate: up to 8×). 16× to 32× at 64 frames or below is helper or offline. A neural amp probably fits Wasm | No public Wasm figure. The check estimates 81 ns per channel-sample at 32×, "borderline" ([checks/audio.md §3.4](checks/audio.md)). A native port of a standard neural amp model reports 37 to 107 µs per 64-frame block, 2.8% to 8% of the period, with 256-bit vectors ([nam-rs benchmarks][namrs]). Wasm loses those vectors and fused multiply-add ([Emscripten SIMD][em-simd]) | Low. Owes P4 and P5 |
| Convolution reverb | Fits Wasm only with a non-uniform partitioned convolver whose transforms are spread over blocks. Otherwise helper, or accept one partition of latency | Two native libraries run long impulse responses on one thread with no added latency this way ([Zones Convolver][zones], [RTConvolve][rtconvolve]). The naive scheme "can yield dropouts" because a 65,536-sample partition lands in one block ([Zones Convolver][zones]). D3 allows no threads | Medium. Owes P6 |
| Algorithmic reverb | Fits Wasm | Delay lines and a few filters. The risk is denormals in a decaying tail ([Wikipedia: subnormal number][subnormal]); fixed by host flags on desktop, by software flush on the web ([Faust paper][faust]) | High on desktop; medium on the web |
| Spectral processing | Fits Wasm, with the transform's own latency. A very large transform must be spread over blocks | A SIMD FFT builds and runs as Wasm ([pffft.wasm][pffft]). A shipping stretcher spreads its work with "one extra interval of output latency" to avoid spikes ([Signalsmith Stretch][stretch]) | Medium to high. Owes P7 |
| Virtual analogue synth | Fits Wasm at modest polyphony. A flagship-quality model at 16 voices and 64 frames may need the helper | A physical model ran 2.8× slower than native in a browser in 2018; the worst standalone case was 66% slower ([Faust paper][faust]). One instance is one thread under D9. The earlier study notes that such synths use their own multicore voice engines ([audio.md §2](audio.md)) | Low to medium. Owes P9 |
| Wavetable synth with many voices | Fits Wasm if voices are computed four at a time | The check estimates 24,576 oscillator steps a block and about 130 µs for oscillators alone ([checks/audio.md §3.4](checks/audio.md)). No public Wasm voice count | Medium. Owes P10 |
| Sampled instrument with a large library | Does not fit today. Fits Wasm once D86 has preload, read-ahead, a copy budget and a decode owner. A vendor decoder or script engine needs the helper | The outline matches LinuxSampler and HISE ([LinuxSampler news][ls-news], [HISE][hise]). Mixing 500 streams is cheap; copying them in is about 3% of a 64-frame period (my arithmetic, section 3.4) | Medium on the design; low on numbers. Owes P12 to P14 |
| Drum sampler | Small kits fit Wasm with samples in instance memory. Large multi-microphone libraries need streaming and the pool | One vendor's large libraries sit in RAM, under 16 GB, not streamed (forum, unverified). That is over the 8 GiB pool ceiling | High for small kits; medium for large |
| Pitch correction and time stretch | Live correction and stretch fit Wasm, with latency. Note-level editing of a clip is a contract question (`clip@1`), not a speed question | An official Wasm worklet build of a stretcher ships ([Signalsmith Stretch Web][stretch-web]). A second library documents cheaper modes for limited CPU ([Rubber Band][rubberband]) | Medium to high. Owes P7 |
| Stem separation | Does not fit any live path. Offline Job only for inference. A native helper cannot bypass model admission | A Wasm build of a current model took about 41 minutes for a track of about 7 minutes on one thread, and about 9 minutes with eight workers; weights are 81 MB and 53 MB ([free-music-demixer][fmd]). D3 allows no threads | High |

## 5 The proof set

For matched kernels build the same workload twice with the machine's full native vector set and Wasm
under the D3 profile. Interleave on one pinned core, production guards enabled, with the host's flush
flags on. Use two CPU families, one with 256-bit vectors. Run graph, device and helper tests with
their actual reserved workers and bridge, including contention. Record placement and affinity.
Each timing run covers at least ten minutes of audio unless a longer soak is specified. Report the
ratio to native and the median, p99.9 and maximum share of the device period. Record isolated
kernel cost separately from end-to-end cycle completion.

Rates and block sizes for every row unless it says otherwise: 48 kHz at 32, 64, 128 and 512 frames; 96 kHz at 64
frames; 44.1 kHz at 128 frames; and one ragged run at 48 kHz whose calls vary from 1 to 512 frames.

These are proposed qualification tests. Compare [engine timing](../engine.md#116-live-audio-timing)
and [stream admission](../engine.md#66-stream-pages-streaming1) separately from speed. “The line” is p99.9
at 64 frames and 48 kHz. Report cycle shares and the worst call. The 25% targets below are fixture budgets.
The overload marker is above 100%. P1 has two independent gates. Even 100 calls at exactly 100 ns would
take 10 µs, over the 6⅔ µs chain budget. Include the production guard and validation costs.

| # | What is measured | Pass line | Confirms or breaks |
|---|---|---|---|
| P1 | Call floor: an empty `process` with 64 events, then 100 placements in series | 100 ns a call; 100 placements under 1% of a 32-frame period | D9, in-process calls |
| P2 | Channel strip: 16 biquads and a compressor with a `log` and `exp` gain computer, stereo, per sample | Ratio 1.5× at 64 frames and up, 1.75× at 32; the line under 2% | D85 fast math; the dynamics and EQ class |
| P3 | Denormal torture: a feedback delay network and a filter bank fed one second of noise, then 60 seconds of silence. Three runs: host flags on; flags off with the SDK's software flush; flags off with nothing | Silent blocks within 5% of loud blocks with flags; within 15% with software flush; the third run is recorded, not gated. Outputs of the first two agree within `audio.agreement` | D85 "flush-to-zero where the engine can"; the web path |
| P4 | Oversampled saturator: a `tanh` shaper with half-band filters at 2×, 4×, 8×, 16× and 32×, stereo | 8× under 10% on the line. Record the factor that crosses 25% at each block size | The saturation class; the `craft::dsp` oversampler and `tanh` |
| P5 | Neural amp: one public standard-size model, mono | Under 15% on the line; ratio to native recorded against the 37 to 107 µs reference ([nam-rs benchmarks][namrs]) | Wasm or helper for neural amps |
| P6 | Convolver: 1, 3 and 6 second responses, mono to stereo and true stereo, no added latency | 3 seconds stereo under 25% on the line; maximum block under twice the median; under 10% at 512 frames | The convolution class; "a partitioned convolver" in D85 must be non-uniform and time-distributed |
| P7 | Spectral: a 2,048-point transform with a hop of 512 and a spectral gate; a 65,536-point analyser spread over blocks; a phase-vocoder stretch at 0.5× to 2× | Under 15% on the line; maximum under twice the median | The `craft::dsp` FFT; spectral and stretch classes |
| P8 | Reverb: an eight-line feedback network with eight all-pass filters and modulation | Under 3% on the line | The algorithmic reverb class |
| P9 | Analogue voice: two oscillators into a four-pole feedback filter solved per sample with a capped iteration count, 2× oversampled; 1, 8, 16 and 32 voices | 16 voices under 25% on the line; ratio 1.7×. Record the voice count that fits at each block size | Wasm or helper for analogue models |
| P10 | Wavetable: 16 notes of 3 oscillators and 8 unison voices, one filter a note, four modulation routes at the 16-sample quantum; then the same with 1,000 events in the block | Under 25% on the line, under 50% at 32 frames; the event run within 10% of the plain run | The wavetable class; D85 event layout; `audio.quantum` |
| P11 | All 12 events. Step at 17, ramp ending at 190, pitch slide, channel pressure, tempo, retrigger and host-only end. Split at each offset including empty spans. Inject bad order, tags, unused bits and 4,097 events in either direction with a held note | Match exact frames, absolute 16-frame knot phase and endpoint. Compare bits for equivalent schedules. Accept 4,096 per direction across spans. Reject malformed batches. On overflow release owned notes and recover without a partial list | D120 and format 17 |
| P12 | Warm sequential stereo f32 voices at 256, 512 and 1,024, rates ½, 1, 2 and 4. Start up to 64 per block before measuring. Add a separate random-page run | 512 voices at unity under 20% on the line. Record scheduled and actual bytes including unused stop suffixes. Refuse over-cap cases and request 65 without moving the cursor | D121 and `stream.fill` |
| P13 | Cold synthetic 50 GB library, SATA SSD, NVMe SSD and hard disk. Test 256 and 700 stereo streams at unity with 2,048, 4,096, 8,192 and 16,384 preload frames | For admitted runs, no pending reads over ten minutes at 256 voices with 8,192 on SSD. Force a miss and check fade and disk count. Offline waits without fading. Cancel on the last page and revoke during decode. Publish nothing and drain charges once | K9 and offline publication |
| P14 | Ten distinct instruments × 1,024 disjoint stereo regions × 65,536 frames. Try one byte below total reservation. Repeat with a shared source, different authority, changed file and cancelled replacement | 5 GiB of heads alone in the distinct case. Round 2,048 frames up to one 32 KiB stereo page. Refuse before switch with byte counts. Keep prior program and all protected pages | `stream.pool` and `memory.pool` |
| P15 | Empty native ring with 1, 4 and 16 distinct package leases, idle and under CPU contention. Force completion either side of close and retire before handoff | Ready within 75% of the period at p99.9 and no miss in one hour at 64 frames without injection. Impulse arrives one fixed block later. One substitute per forced miss, no late replay | Native §8 |
| P16 | Ten P9 placements in ten independently admitted package helpers against ten Wasm instances. Attempt a second live lease for the same package and document | Compare full graph elapsed cost and require no miss in ten minutes. Refuse the conflicting lease without sharing mutable state | D117 and `helper.count` |
| P17 | Vary wall and thread CPU independently. Exercise ½, 1, 2, 10 periods, both sides of the stop, equality, preemption, split work, stale delivery and repeated spin with rearm | Only elapsed above P is late. Keep authorized valid output for an open slot. Two 0.7 P calls overload the cycle. At CPU ≥ max(20 ms, 2P) stop even on return. Bypass on one trap and disable package on third in session. Preemption alone never bypasses | D120 and `audio.traps` |
| P18 | Soak: 40 tracks with three Wasm effects each, four instruments, two convolution sends, one hour | No device underrun; the graph stays under 50% of the period at the 99.9th percentile; within 1.5× of the same graph in host code | D9 at session scale |
| P19 | Future trial of P2, P3, P8 and P10 in two browsers at each actual context quantum | Within 1.5× of desktop Wasm; no glitch in ten minutes; metering costs under 15% | D160 withholds live web audio. A passing performance test alone cannot open this route |
| P20 | Memory at arm: an instance that declares 1 GiB; ten minutes of `process` | No page fault and no growth after arm; time to arm is recorded | "fixed at arm" in [limits.md §3](../limits.md) |
| P21 | Agreement: the outputs of P2, P3, P8 and P10 from the desktop engine on two CPU families and from two browsers, compared sample by sample | Any two engines agree within `audio.agreement`; the same engine gives identical bits on both CPU families | `audio.agreement`; D3's ban on relaxed SIMD |

At 48 kHz run P17 at 32, 64 and 512. Ten periods at 64 are below 20 ms. At 512 the stop is 21⅓ ms.
Run P18 at 64 and 128. Include the [concurrent pressure cases](../research/performance-review.md#contention-and-deadlines). P19 uses the actual context quantum, testing 64 only if supported. Record
device callbacks independently. A calibrated work allowance cannot establish the CPU stop. Withhold live
qualification when the clocks, interrupt or residency cannot be proved. P21 reuses the named renders.

For P12 at 48 kHz the four fixed sizes give 48 cases. Thirteen exceed 1 MiB by construction.
At 512 voices × 64 frames × 4 × 8 bytes the budget is exactly full. For P13 at 48 kHz, 700 voices
fit at 64 but consume 2,867,200 bytes at 512. Test refusal, then separately prepare a graph with
maximum block size ≤187 for that workload. Never shrink a block after admission or count a reduced
voice set as a pass. Report deadline misses even on a successful render.

A failed gate withholds the tested offer. Record the limiting budget or missing mechanism, then
qualify a changed path independently. A benchmark cannot authorize an additional helper or new grant.

## 6 Changes to the contract

Each row says what the evidence shows is wrong or missing, and where the evidence is.

### D85

| # | Change | Why | Source |
|---|---|---|---|
| C1 | Define the deadline on the device period of the path a placement runs in, not on the frame count of one call | Hosts split blocks at loop points, so a 7-frame call would have a 146 µs deadline. Hosts also run paths that are not live at larger buffers | [engine-perf.md §7](../research/engine-perf.md) "Block sizes"; [Apple: avoid system overloads][logic-overload]; [Steinberg: ASIO-Guard][asio-guard] (excerpt) |
| C2 | Keep the output of a call that finished late. Substitute dry signal or silence only when there is no output: a trap, or a helper block that missed its slot | A late in-process call has already cost the device its deadline; throwing away valid audio adds a second break. Dry substitution is real only at a presentation boundary, as in JACK's robust mode | [Apple: audio workgroups][au-workgroups]; [jackdmp paper][jackdmp]; section 3.5 table |
| C3 | Say that automatic bypass is a product choice with no documented precedent, and put it to the owner | Hosts meter, glitch or stop. None found bypasses a slow plugin | Section 3.5 table |
| C4 | Count lateness so that a preempted thread does not convict an honest plugin | The local study saw 46 to 64 µs outliers from the system alone, and 0.5 ms with a ticker on the core. yabridge warns of latency spikes from frequency scaling | [engine-perf.md §2.3](../research/engine-perf.md); [yabridge README][yabridge] |
| C5 | State the web rule for denormals: the guest flushes in software, through `craft::dsp`, and the proof set prices it | The guest cannot set the flags and a worklet must keep denormals for JavaScript | [Emscripten SIMD][em-simd]; [WPT denormal test][wpt-denormal]; [Faust paper][faust] |
| C6 | Add to the event layout: a note identifier, note end and choke, raw MIDI, and ramps on per-note expression and modulation | Each exists in a current standard; without ramps the event count explodes | [VST 3 note expression][vst3-noteexp]; [u-he on CLAP][uhe-clap]; [CLAP README][clap-readme]; section 3.6 |
| C7 | Name the convolver as non-uniform with transforms spread over blocks, and give the FFT a split mode | A uniform or naive scheme spikes; D3 has no threads to hide the spike | [Zones Convolver][zones]; [Signalsmith Stretch][stretch] |
| C8 | Add fast `log` and `pow` to the `craft::dsp` list beside `tanh`, `exp` and `sin` | Gain computers and filter-bank code lean on them; the library `powf` ran 8.9× slower locally and `pow` made one Faust case 4.8× slower | [engine-perf.md](../research/engine-perf.md) row 2; [Faust paper][faust] §6.7 |
| C9 | Measure against a native build with the machine's full vector set, and record the gap that D3's ban on relaxed SIMD causes | 256-bit operations become two 128-bit ones and fused multiply-add is unavailable | [Emscripten SIMD][em-simd] |

### D86

| # | Change | Why | Source |
|---|---|---|---|
| C10 | Add preload: a declared head of every region, loaded before arm, pinned, counted against the pool | Every documented sampler does it, and it is the largest memory term | [LinuxSampler news][ls-news]; [HISE][hise]; [Spitfire on Kontakt][spitfire-dfd]; [Apple: avoid system overloads][logic-overload] |
| C11 | Add a stream form beside the page request: start at an offset with a rate, stop. The host reads ahead of the play head | Products stream ahead per voice. A request made in block n cannot be served before block n+1 | [LinuxSampler news][ls-news]; [HISE][hise] |
| C12 | Drop "or mapped". Copy only the frames a stream will consume in the block, and state the bytes-per-block bound | Whole-page copies of a chord take 7.5 ms; mapping is not portable and is a system call | Section 3.4; [SpiderMonkey blog][mem64]; [Bencina][bencina] |
| C13 | Define the miss: `Pending` is reported while at least one fade length of audio remains; offline render waits and never fades; misses show on a disk meter | Products glitch on a miss; hosts show disk load beside CPU | [Keyscape streaming][keyscape]; [Live manual][live-manual]; [Apple: avoid system overloads][logic-overload] |
| C14 | Say who decodes. The host loader decodes named lossless formats into pool pages; other direct decoders require [independent qualification within the same native placement](../native.md#sample-pages) | A pinned instance has only `process`, and decoding hundreds of streams there is audio-thread work | [sdk.md §5.9](../sdk.md); design reasoning, no public source |
| C15 | Require real-time scheduling for the helper's audio workers, and membership of the device workgroup where the system has one. A profile that cannot grant it is offline-only | Every source that treats the subject says so. [native.md](../native.md) starts the Linux worker at `SCHED_OTHER` | [yabridge README][yabridge]; [Apple: audio workgroups][au-workgroups] |
| C16 | Keep one helper per package per document, and say that its cost is per helper, not per placement | Grouping instances is what shipping bridges advise; a hop costs tens of microseconds | [WWDC 2015 session 508][wwdc508]; [Bitwig user guide][bitwig-guide]; [yabridge README][yabridge] |

### limits.md section 4

| # | Change | Why | Source |
|---|---|---|---|
| C17 | Say whether `stream.pool` is inside `memory.pool`. Each is a quarter of RAM today | Read apart, plugins may hold half of RAM; read together, one sampler starves every other plugin | [limits.md §4, §12](../limits.md) |
| C18 | Add that a live audio instance's committed memory and armed preload pages are touched before arm and kept resident | A page fault on the audio thread is a stall | [Bencina][bencina] |
| C19 | Note that `memory.declared` up to 4 GiB is a desktop figure | Some engines cap a Wasm memory at 2 GB | [WebCLAP][webclap] |

### limits.md section 12

| # | Change | Why | Source |
|---|---|---|---|
| C20 | `audio.deadline`: reword as in C1 | As C1 | As C1 |
| C21 | `audio.meter`: show the peak beside the 99th percentile | At 32 frames there are 1,500 blocks a second; the 99th percentile hides the worst 15, and one is a click. Live bases its warning on the peak | [Live CPU meter][live-cpu]; [Bencina][bencina] |
| C22 | Add `stream.page` in frames, a few thousand, separate from the 1 MiB `blob.page` | Products use 4,096-frame buffers; 512 streams at 1 MiB a page would hold 512 MiB for buffers alone | [HISE][hise]; section 3.4 |
| C23 | Add `stream.preload` (default and ceiling per region) and `stream.slots` (streams per placement) | Neither has a number; tests need 256 to 1,024 streams and 2,048 to 16,384 frames | Section 3.4 table |
| C24 | `stream.pool`: let the user raise the 8 GiB ceiling when prompted | User and vendor reports of 13 to 16 GB sessions, all unverified | Section 3.4 |
| C25 | Add `audio.events`, a cap on events per block, sized from C6 | No cap exists; step-wise expression reaches thousands of events a block | Section 3.6 |
| C26 | `audio.agreement`: require the test content to include a decaying feedback tail | That is where flushed and unflushed runs differ | [Faust paper][faust]; P3 |

## 7 Sources

All read on 12 December 2026. "Excerpt" means the page did not open and I relied on the search engine's excerpt.

| Label | What it is |
|---|---|
| [Faust paper][faust] | Letz, Orlarey, Fober, "FAUST Domain Specific Audio DSP Language Compiled to WebAssembly", 2018 |
| [arXiv 1901.09056][jangda] | Jangda and others, "Not So Fast: Analyzing the Performance of WebAssembly vs. Native Code", 2019 |
| [WebCLAP][webclap] | Project page of the Wasm CLAP effort |
| [Wasmtime: fast execution][wt-fast] | Wasmtime documentation |
| [Wasmtime: interrupting][wt-interrupt] | Wasmtime documentation |
| [Wasmtime `MemoryCreator`][wt-memcreator] | Wasmtime API documentation |
| [SpiderMonkey blog][mem64] | "Is Memory64 actually worth using?", January 2025 |
| [Emscripten SIMD][em-simd] | Emscripten porting guide |
| [Emscripten audio worklets][em-worklet] | Emscripten API reference |
| [W3C audio list][letz] and [reply][toy] | Public mailing list, July 2017 |
| [WPT denormal test][wpt-denormal] | Web platform test for denormals in a worklet |
| [Wikipedia: subnormal number][subnormal] | Section "Performance issues" |
| [pffft.wasm][pffft] | Author's post about the port |
| [karplus-stress-tester][karplus] | README of a worklet stress page |
| [Mozilla Hacks][rlbox] | "WebAssembly and Back Again", December 2021 |
| [Web Audio API 1.1][webaudio] | W3C specification |
| [Chrome design pattern][chrome-pattern] | Chrome developer blog |
| [Chrome profiling guide][chrome-profile] | web.dev article |
| [Signalsmith Stretch Web][stretch-web] and [Signalsmith Stretch][stretch] | READMEs |
| [Rubber Band][rubberband] | Integration notes |
| [WWDC 2015 session 508][wwdc508] | Apple slides; the transcript is at <https://nonstrict.eu/wwdcindex/wwdc2015/508/> |
| [Apple: out-of-process audio units][au-oop] | Apple developer documentation |
| [Apple: audio workgroups][au-workgroups] | Apple developer documentation |
| [Apple: schedule parameter block][au-sched] | Apple developer documentation |
| [Apple: avoid system overloads][logic-overload] | Apple support article 108295 |
| [Bitwig user guide][bitwig-guide] and [Bitwig support][bitwig-support] | Vendor documentation |
| [Ardour: plugins in process][ardour] | Project page |
| [yabridge README][yabridge] | Read from a mirror of the project's README |
| [FL Studio wrapper][fl-wrapper] and [FL Studio audio settings][fl-audio] | Online manual |
| [Sound on Sound][sos-reaper] | Article on REAPER's process options |
| [jackdmp paper][jackdmp] | Letz, Fober, Orlarey, Linux Audio Conference 2005 |
| [VE Pro manual][vep] | Excerpt |
| [Spitfire on Kontakt][spitfire-dfd], [on SSDs][spitfire-ssd], [plugin settings][spitfire-plugin], [on glitches][spitfire-glitch] | Vendor support articles |
| [HISE][hise] | Sampler settings documentation |
| [Keyscape streaming][keyscape] | Vendor manual |
| [LinuxSampler news][ls-news] | Project news page |
| [Synchron Player settings][vsl-player] and [Synchron Pianos settings][vsl-pianos] | Excerpts |
| [Bencina][bencina] | "Real-time audio programming 101: time waits for nothing", 2011 |
| [RealtimeSanitizer][rtsan] | Clang documentation |
| [Live CPU meter][live-cpu] and [Live manual][live-manual] | Vendor documentation |
| [Sweetwater on -9171][sw-pt] | Retailer support article |
| [Steinberg: ASIO-Guard][asio-guard] | Excerpt |
| [VST 3 parameters][vst3-params] and [VST 3 note expression][vst3-noteexp] | VST 3 developer portal, prose pages |
| [u-he on CLAP][uhe-clap] and [CLAP README][clap-readme] | Prose descriptions; no header was opened |
| [MIDI Association][midi2] and [MPE][mpe] | Articles |
| [Csound manual][csound] and [SuperCollider ServerOptions][sc] | Reference pages |
| [Surge XT Rack manual][surge] | Excerpt |
| [Zones Convolver][zones] and [RTConvolve][rtconvolve] | READMEs |
| [free-music-demixer][fmd] | README |
| [nam-rs benchmarks][namrs] | Benchmark notes of a third-party Rust port |

## 8 Unverified

Facts I could not open or confirm. None of the verdicts rests on one of these alone.

1. The Vienna Ensemble Pro latency settings, the Synchron preload thresholds and the ASIO-Guard description: the
   vendor pages did not open; excerpts only.
2. Default values of Spitfire's player (12,288, 65,536 and 512), LinuxSampler's 32,768 preload, the 13.88 GB piano
   report, the 700-voice report and the "under 16GB, not streamed" drum report: forum or mailing-list posts seen only
   in excerpts. I could not tie the drum report to one thread, so it has no link.
3. That Pro Tools stops playback on a CPU error and has an option to ignore errors: excerpts only.
4. REAPER's per-track CPU meter and its render-ahead option: excerpts only.
5. Whether Chrome's worklet thread is real-time: two official pages disagree.
6. Whether a Wasm module in a worklet runs with flushed denormals in any current browser. A change to Chromium in late
   2024 about denormals in worklets appeared in an excerpt; I could not open it.
7. That ARM processors pay no denormal penalty: one engineer's stated understanding.
8. The Surge block sizes: excerpt and forum.
9. Bitwig and Waveform user reports in section 3.3: excerpts.
10. The WebCLAP 1.5× figure is the project's own, with no configuration. The neural amp figures are a third-party
    port's own, and the machine for the 107 µs figure is not stated.
11. That a stem-separation model needs up to 4 GB in a browser: excerpt only, so it is not used above. Native CPU
    speed of the same model: not found.
12. That commercial samplers decode compressed samples on their disk threads: general knowledge, no public source
    found, so C14 rests on design reasoning.
13. Which wake primitive JACK uses on each platform, and the cost of a wake without a wait.
14. I did not find, for any product, a public count of files or zones in a large library. The preload totals in
    section 3.4 are arithmetic on assumed counts.
15. Every estimate marked as such, and every pass line in section 5.

[faust]: https://archive2010.grame.fr/ressources/publications/faust-thewebconf2018.pdf
[jangda]: https://arxiv.org/abs/1901.09056
[webclap]: https://github.com/WebCLAP
[wt-fast]: https://docs.wasmtime.dev/examples-fast-execution.html
[wt-interrupt]: https://docs.wasmtime.dev/examples-interrupting-wasm.html
[wt-memcreator]: https://docs.rs/wasmtime/latest/wasmtime/trait.MemoryCreator.html
[mem64]: https://spidermonkey.dev/blog/2025/01/15/is-memory64-actually-worth-using.html
[em-simd]: https://emscripten.org/docs/porting/simd.html
[em-worklet]: https://emscripten.org/docs/api_reference/wasm_audio_worklets.html
[letz]: https://lists.w3.org/Archives/Public/public-audio/2017JulSep/0006.html
[toy]: https://lists.w3.org/Archives/Public/public-audio/2017JulSep/0008.html
[wpt-denormal]: https://github.com/web-platform-tests/wpt/blob/master/webaudio/the-audio-api/the-audioworklet-interface/audioworklet-denormals.https.window.js
[subnormal]: https://en.wikipedia.org/wiki/Subnormal_number
[pffft]: https://0110.be/posts/pffft.wasm%3A_an_FFT_library_for_the_web
[karplus]: https://github.com/jackschaedler/karplus-stress-tester
[rlbox]: https://hacks.mozilla.org/2021/12/webassembly-and-back-again-fine-grained-sandboxing-in-firefox-95/
[webaudio]: https://www.w3.org/TR/webaudio-1.1/
[chrome-pattern]: https://developer.chrome.com/blog/audio-worklet-design-pattern
[chrome-profile]: https://web.dev/articles/profiling-web-audio-apps-in-chrome
[stretch-web]: https://unpkg.com/signalsmith-stretch@1.3.2/README.md
[stretch]: https://github.com/Signalsmith-Audio/signalsmith-stretch
[rubberband]: https://breakfastquay.com/rubberband/integration.html
[wwdc508]: https://devstreaming-cdn.apple.com/videos/wwdc/2015/508691kyzp/508/508_audio_unit_extensions.pdf?dl=1
[au-oop]: https://developer.apple.com/documentation/audiotoolbox/debugging-out-of-process-audio-units-on-apple-silicon
[au-workgroups]: https://developer.apple.com/documentation/audiotoolbox/understanding-audio-workgroups
[au-sched]: https://developer.apple.com/documentation/audiotoolbox/auscheduleparameterblock
[logic-overload]: https://support.apple.com/en-us/108295
[bitwig-guide]: https://www.bitwig.com/userguide/latest/vst_plug-in_handling_and_options
[bitwig-support]: https://www.bitwig.com/support/technical_support/what-is-plug-in-crash-protection-26/
[ardour]: https://ardour.org/plugins-in-process.html
[yabridge]: https://cdn.jsdelivr.net/gh/robbert-vdh/yabridge@master/README.md
[fl-wrapper]: https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/plugins/wrapper.htm
[fl-audio]: https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/envsettings_audio.htm
[sos-reaper]: https://www.soundonsound.com/techniques/project-recovery
[jackdmp]: https://archive2010.grame.fr/ressources/publications/Jackdmp-lac2005.pdf
[vep]: https://www.vsl.co.at/manuals/vep7/vep-plugin
[spitfire-dfd]: https://support.spitfireaudio.com/en/articles/11815484
[spitfire-ssd]: https://support.spitfireaudio.com/en/articles/11815486-reducing-ram-usage-when-using-ssds
[spitfire-plugin]: https://support.spitfireaudio.com/en/articles/11815478
[spitfire-glitch]: https://support.spitfireaudio.com/en/articles/11815476
[hise]: https://docs.hise.audio/working-with-hise/workspaces/sampler-workspace/sample-settings.html
[keyscape]: https://support.spectrasonics.net/manual/Keyscape/11/en/topic/streaming
[ls-news]: https://sourceforge.net/p/linuxsampler/news
[vsl-player]: https://www.vsl.co.at/manuals/synchron-player/settings
[vsl-pianos]: https://www.vsl.co.at/manuals/synchron-pianos/settings
[bencina]: http://www.rossbencina.com/code/real-time-audio-programming-101-time-waits-for-nothing
[rtsan]: https://clang.llvm.org/docs/RealtimeSanitizer.html
[live-cpu]: https://help.ableton.com/hc/articles/360019151379
[live-manual]: https://www.ableton.com/en/manual/computer-audio-resources-and-strategies/
[sw-pt]: https://www.sweetwater.com/sweetcare/articles/pro-tools-dae-error-9171-and-other-cpu-overload-errors-at-low-buffer-sizes/
[asio-guard]: https://www.steinberg.help/r/details-on-asio-guard-in-cubase-and-nuendo
[vst3-params]: https://steinbergmedia.github.io/vst3_dev_portal/pages/Technical+Documentation/Parameters+Automation/Index.html
[vst3-noteexp]: https://steinbergmedia.github.io/vst3_dev_portal/pages/Technical+Documentation/Change+History/3.5.0/INoteExpressionController.html
[uhe-clap]: https://u-he.com/fwd/clap/
[clap-readme]: https://github.com/free-audio/clap/blob/main/README.md
[midi2]: https://midi.org/the-state-of-midi-2-0-high-resolution-performance-and-the-rise-of-profiles-update-feb-2026
[mpe]: https://www.midi.org/articles/midi-polyphonic-expression-mpe
[csound]: https://csound.com/docs/manual/ksmps.html
[sc]: https://doc.sccode.org/Classes/ServerOptions.html
[surge]: https://surge-synthesizer.github.io/rack_xt_manual
[zones]: https://github.com/zones-convolution/zones_convolver
[rtconvolve]: https://github.com/grahman/RTConvolve
[fmd]: https://github.com/sevagh/free-music-demixer
[namrs]: https://docs.rs/crate/NeuralAmpModeler-rs/0.1.0/source/docs/benchmarks.md
