# W4: audio joins (LoopCraft, SoundCraft, SoundCraft Pro Tools)

13 December 2026, 13:50–14:05 UTC. Worker W4 (Claude Opus 5.5). Files: [W4-joins/](W4-joins/).

## Answer

The joins were mostly right about what each case needs. They were wrong about how to tell a working plugin
from a do-nothing one. Nearly every row shared one of about ten template nulls, so `repeated_nulls` was 96,
95 and 94. Each null now names the fixture, the value a pass-through plugin leaves, and the value a working
plugin must reach. `repeated_nulls` is now 0, 0 and 0.

Live callback timing is not the core value of most audio cases. 17 changed rows need it, plus PT132, which W3
owns: 18 of 300. Six of them cannot deliver their product value at all without a live device callback:
SC074, SC075, SC098, PT024, PT025 and LP086. The other 12 use live monitoring or display for part of their
value, and a bounded offline subset carries the rest. 18 is under the threshold of 25, so audio stays in the
shared kit's first gates as offline rendering. Live audio stays a later, separately qualified profile (X41:
guarded Wasm missed a 100 µs block bound by up to 2.87 ms).

## What changed

| Class | Rows | What |
|---|---:|---|
| null | 299 | Case-specific null: fixture, pass-through value, required value |
| live-timing | 17 | Positive case is now a bounded offline subset; refusal states the live route is withheld (X41). SC075 is blocked |
| wrong-claim | 14 | "During playback" or "live" tests that an offline render covers equally, and generic meter tests that did not fit the product |
| scope | 7 | Status blocked: foreign plugin hosting (SC087, SC089, LP081), user script execution (SC088, LP082), a remote library (LP090), a head-tracker device (SC075) |
| operation | 3 | `missing:codec-preview` for the level-matched codec preview (SC122, PT056, LP131) |

Statuses: SoundCraft 95 partial and 5 blocked (was 99 and 1). Pro Tools unchanged at 94 and 6. LoopCraft
97 paper and 3 blocked (was 100 paper). PT132 is byte-identical to the installed row.

R3's sampled verdicts hold. Of its 21 `ok` rows in these studies, 20 keep their positive acceptance and get only a new
null; SC054 swaps a live fade for an offline wait. Its two doubtful rows are fixed: SC063 now checks the saved warp and table digest, and SC094 checks the
printed mix digest and a -6 dB matching gain.

## How the nulls defeat the counterexamples

Each null fails three wrong implementations.

- **Pass-through, input copied to output.** Each null states the measured value a copy leaves. For effects, that
  value is the input's band level, THD, crest factor, tail or correlation. For instruments it is silence,
  because an instrument has no audio input to copy. For note effects it is the input notes, and for meters the
  missing telemetry.
- **Silence.** Every required value is a level, a ratio between two settings, or a correlation with a known
  sample. Silence has no such value.
- **A stale buffer.** Requirements sit at sample positions (echo at 24,000 ± 1, a gate step every 6,000 samples)
  or differ between two settings. A repeated previous block puts features at the wrong positions or makes the
  two settings equal.

A few rows are refusal tests, where the correct output is unchanged audio: SC087–SC089, LP081, LP082, LP090, the
hardware rows and the metering rows' audio half. There the null names what a wrong host does: constructs the
child, writes a file or sends samples. Each metering row also requires telemetry values that pass-through cannot
emit.

## Falsifiable test

The validator passes on the merged copy: `xtask joins docs <scratch>` exits 0. It reports loopcraft 100 rows,
97 paper, 3 blocked, 0 repeated nulls; soundcraft 95 partial, 5 blocked, 0; soundcraft-protools 94 partial,
6 blocked, 0. `xtask seams <scratch> ..` reports 240 verified. I added no seams.

The 10 changed rows with the lowest SHA-256 of `W4:<id>` are below. No plugin exists at the pin for any of them,
and LoopCraft has no checkout. So the "passing" column is the value the fixture requires, derived by hand from
the fixture, not a measurement. The pass-through column is exact, because a copy returns the input.

| Row | Quantity | Passing value | Pass-through value | Silence or stale buffer |
|---|---|---|---|---|
| LP060 Playbeat 4 | steps changed by mutation | ≥ 1, from verified samples | 0 | silence: no kit; stale: 0 changed |
| PT078 AE600 | reduction on a 3 kHz tone at -6 dBFS, threshold -20 | ≥ 4 dB (7.0 dB for a 2:1 reference) | 0.0 dB | silence: no level to measure |
| LP166 Sylenth1 | arp onsets per bar at 120 BPM, sixteenth steps | 16, at multiples of 6,000 ± 1 samples | 0 (instrument has no input) | stale: onsets at wrong samples |
| LP071 MidiShaper | controller events in the two-pulse block | 2, at the pulse offsets | 0 | silence: 0 |
| LP064 Effectrix 2 | gate level changes per bar at step boundaries | the pattern's count, each at a multiple of 6,000 samples | 0 (constant envelope) | stale: changes off the step grid |
| LP136 Repro | simultaneous fundamentals, mono then poly | 1, then 2 | 0 and 0 | silence: 0 |
| LP084 EZdrummer 3 | groove notes on 3/4 beats (every 24,000 samples) | notes on the new beats; stale drop writes 0 | 0 notes written | silence: 0 notes |
| PT056 MasterCheck | preview integrated loudness, -14 LUFS target | -14 ± 0.5 LUFS | -9 LUFS | silence: no loudness |
| PT023 Speakerphone 3 | attenuation outside the device band | ≥ 15 dB | 0 dB | silence: no ambience RMS |
| LP111 Decapitator | harmonic energy, 80% versus 20% mix | ≥ 8 dB (12.0 dB if only the wet path adds harmonics: 20·log10(0.8/0.2)) | 0.0 dB, both settings equal | silence: no harmonics |

LP060 and LP084 also contain a refusal half (revocation, stale drop) that a no-op passes. The mutation half and
the meter recheck are what fail it.

## Not verified

- I read all 300 rows and checked 299 (PT132 excepted). Each was compared with its workflow in
  `docs/system/needs/checks/audio-workflows.md` or `docs/system/products/additions.tsv`. No unchecked IDs.
- Fixture numbers (levels, thresholds, sample positions) are design choices for a test that does not exist yet.
  None was run. Thresholds were checked by hand for self-consistency, for example SC072's two-branch sum of
  +9.4 dB and PT111's 7.4 dB mix ratio against its 6 dB bound.
- Product behaviour was not checked against vendor pages again: no network was used. The workflow text comes
  from the inventories cited above.
- Correction to the brief: SoundCraft seams use only the SC prefix (SC-01 to SC-16 at `6d26c3317e52`). SO-01 to
  SO-14 are SolidCraft seams at `fbbba21c490a`.

## Changed rows

`live` is `strict` when the product's value needs a live device callback, and `broad` when live monitoring or
display is part of the value and an offline subset covers the rest.

| Row | Class | live | Note |
|---|---|---|---|
| SC038 | null,wrong-claim | no | Acceptance said "during playback"; now an offline range render with the switch at sample 48,000. |
| SC039 | null | no |  |
| SC040 | null | no |  |
| SC041 | null | no |  |
| SC042 | null | no |  |
| SC043 | null,wrong-claim | no | Playback-versus-bounce comparison now split-block versus continuous offline renders. |
| SC044 | null | no |  |
| SC045 | null | no |  |
| SC046 | null | no |  |
| SC047 | null | no |  |
| SC048 | null | no |  |
| SC049 | null | no |  |
| SC050 | null | no |  |
| SC051 | null | no |  |
| SC052 | null | no |  |
| SC053 | null,live-timing | broad | Offline reamp of a recorded DI is the positive case; the monitored tracking route stays withheld. |
| SC054 | null,wrong-claim | no | Live fade replaced by a complete offline render; the live fade stays withheld. |
| SC055 | null | no |  |
| SC056 | null | no |  |
| SC057 | null | no |  |
| SC058 | null | no |  |
| SC059 | null | no |  |
| SC060 | null | no |  |
| SC061 | null | no |  |
| SC062 | null | no |  |
| SC063 | null,wrong-claim | no | R3 doubtful: adds the saved warp value and table digest check. |
| SC064 | null | no |  |
| SC065 | null,live-timing | broad | Live half withheld; narrowed to graphical correction in a bound Job. |
| SC066 | null | no |  |
| SC067 | null | no |  |
| SC068 | null,wrong-claim | no | Live comparison replaced by a split-block render. |
| SC069 | null | no |  |
| SC070 | null | no |  |
| SC071 | null,wrong-claim | no | Positive case was a refusal only; adds the local compressor case. |
| SC072 | null | no |  |
| SC073 | null | no |  |
| SC074 | null,live-timing | strict | Product value is low-latency tracking; offline correction is the bounded subset, tracking withheld. |
| SC075 | null,live-timing,scope | strict | Head tracking needs a device: status blocked, scopes devices, adds missing:head-tracker-input. |
| SC076 | null | no |  |
| SC077 | null | no |  |
| SC078 | null | no |  |
| SC079 | null | no |  |
| SC080 | null | no |  |
| SC081 | null | no |  |
| SC082 | null | no |  |
| SC083 | null | no |  |
| SC084 | null | no |  |
| SC085 | null | no |  |
| SC086 | null | no |  |
| SC087 | null,scope | no | Core value is hosting foreign plugins, which the kit excludes: status blocked. |
| SC088 | null,scope | no | Core value is running user DSP and MIDI scripts, which the kit excludes: status blocked. |
| SC089 | null,scope | no | Core value is a graph of foreign plugins, which the kit excludes: status blocked. |
| SC090 | null,wrong-claim | no | "Seek during live metering" replaced by an offline scan with a seek gap. |
| SC091 | null | no |  |
| SC092 | null,live-timing | broad | Real-time spectrum narrowed to spectra over a captured range. |
| SC093 | null | no |  |
| SC094 | null,live-timing | broad | A/B listening is live audition; R3 doubtful fixed with a printed-mix digest check and a -6 dB gain estimate. |
| SC095 | null | no |  |
| SC096 | null | no |  |
| SC097 | null | no |  |
| SC098 | null,live-timing | strict | Product value is playing guitar while tracking; offline reamp of a recorded DI is the subset, tracking withheld. |
| SC099 | null | no |  |
| SC101 | null | no |  |
| SC102 | null | no |  |
| SC103 | null | no |  |
| SC104 | null | no |  |
| SC105 | null | no |  |
| SC106 | null | no |  |
| SC107 | null | no |  |
| SC108 | null | no |  |
| SC109 | null | no |  |
| SC110 | null | no |  |
| SC111 | null | no |  |
| SC112 | null | no |  |
| SC113 | null | no |  |
| SC114 | null | no |  |
| SC115 | null | no |  |
| SC116 | null | no |  |
| SC117 | null | no |  |
| SC118 | null | no |  |
| SC119 | null | no |  |
| SC120 | null | no |  |
| SC121 | null | no |  |
| SC122 | null,live-timing,operation,wrong-claim | broad | Adds missing:codec-preview; the generic "invert one channel" meter test is replaced by a level-matched codec preview test. |
| SC123 | null | no |  |
| SC124 | null | no |  |
| SC125 | null | no |  |
| SC126 | null | no |  |
| SC127 | null | no |  |
| SC128 | null | no |  |
| SC129 | null | no |  |
| SC130 | null | no |  |
| SC131 | null | no |  |
| SC132 | null | no |  |
| SC133 | null | no |  |
| SC134 | null | no |  |
| SC135 | null | no |  |
| SC136 | null | no |  |
| SC137 | null | no |  |
| SC138 | null | no |  |
| PT001 | null | no |  |
| PT002 | null | no |  |
| PT003 | null | no |  |
| PT005 | null | no |  |
| PT006 | null | no |  |
| PT007 | null | no |  |
| PT008 | null | no |  |
| PT013 | null | no |  |
| PT014 | null | no |  |
| PT015 | null | no |  |
| PT016 | null | no |  |
| PT017 | null | no |  |
| PT018 | null | no |  |
| PT019 | null | no |  |
| PT020 | null | no |  |
| PT021 | null | no |  |
| PT022 | null | no |  |
| PT023 | null | no |  |
| PT024 | null,live-timing | strict | Performing through a monitored microphone; offline processing of a recorded voice is the subset. |
| PT025 | null,live-timing | strict | Performing from a live guide; a recorded guide offline is the subset. |
| PT026 | null | no |  |
| PT030 | null | no |  |
| PT031 | null | no |  |
| PT032 | null | no |  |
| PT038 | null | no |  |
| PT039 | null | no |  |
| PT040 | null | no |  |
| PT041 | null | no |  |
| PT042 | null | no |  |
| PT043 | null | no |  |
| PT044 | null,live-timing | broad | Real-time inspection narrowed to offline analysis of a captured range. |
| PT045 | null | no |  |
| PT046 | null,wrong-claim | no | "During playback" automation now an interior-sample change in an offline render. |
| PT047 | null | no |  |
| PT048 | null | no |  |
| PT049 | null | no |  |
| PT050 | null | no |  |
| PT054 | null | no |  |
| PT055 | null | no |  |
| PT056 | null,live-timing,operation,wrong-claim | broad | Adds missing:codec-preview; encodings compared offline instead of switched during playback. |
| PT057 | null | no |  |
| PT058 | null | no |  |
| PT060 | null | no |  |
| PT066 | null,live-timing | broad | Monitoring use withheld; offline denoise of a recorded vocal is the subset. |
| PT067 | null | no |  |
| PT068 | null | no |  |
| PT069 | null | no |  |
| PT070 | null | no |  |
| PT071 | null | no |  |
| PT072 | null | no |  |
| PT076 | null | no |  |
| PT077 | null | no |  |
| PT078 | null | no |  |
| PT079 | null | no |  |
| PT080 | null | no |  |
| PT081 | null | no |  |
| PT082 | null | no |  |
| PT083 | null | no |  |
| PT084 | null | no |  |
| PT085 | null | no |  |
| PT086 | null | no |  |
| PT087 | null | no |  |
| PT094 | null | no |  |
| PT096 | null | no |  |
| PT101 | null | no |  |
| PT102 | null | no |  |
| PT103 | null | no |  |
| PT104 | null | no |  |
| PT105 | null | no |  |
| PT106 | null | no |  |
| PT107 | null | no |  |
| PT108 | null | no |  |
| PT109 | null | no |  |
| PT110 | null | no |  |
| PT111 | null | no |  |
| PT112 | null | no |  |
| PT113 | null | no |  |
| PT114 | null | no |  |
| PT115 | null | no |  |
| PT116 | null | no |  |
| PT117 | null | no |  |
| PT118 | null | no |  |
| PT119 | null | no |  |
| PT120 | null | no |  |
| PT121 | null | no |  |
| PT122 | null | no |  |
| PT123 | null | no |  |
| PT124 | null | no |  |
| PT125 | null | no |  |
| PT126 | null | no |  |
| PT127 | null | no |  |
| PT128 | null | no |  |
| PT129 | null | no |  |
| PT130 | null | no |  |
| PT131 | null | no |  |
| PT133 | null | no |  |
| PT134 | null | no |  |
| PT135 | null | no |  |
| PT136 | null | no |  |
| LP056 | null | no |  |
| LP057 | null | no |  |
| LP058 | null | no |  |
| LP059 | null | no |  |
| LP060 | null | no |  |
| LP061 | null | no |  |
| LP062 | null | no |  |
| LP063 | null | no |  |
| LP064 | null | no |  |
| LP065 | null | no |  |
| LP066 | null | no |  |
| LP067 | null,live-timing | broad | "Live" strumming withheld; a sequenced chord in an offline render is the subset. |
| LP068 | null | no |  |
| LP069 | null | no |  |
| LP070 | null | no |  |
| LP071 | null | no |  |
| LP072 | null | no |  |
| LP073 | null,wrong-claim | no | "Live and bounce" positions now split-block and continuous offline renders. |
| LP074 | null,wrong-claim | no | "While playing" now an offline render. |
| LP075 | null,wrong-claim | no | "Protected live fade" replaced by complete offline samples or explicit failure. |
| LP076 | null | no |  |
| LP077 | null | no |  |
| LP079 | null | no |  |
| LP080 | null | no |  |
| LP081 | null,scope | no | Core value is hosting foreign plugins: status blocked. |
| LP082 | null,scope | no | Core value is running user scripts: status blocked. |
| LP083 | null | no |  |
| LP084 | null | no |  |
| LP085 | null | no |  |
| LP086 | null,live-timing | strict | Live pitch correction; offline correction with MIDI harmonies is the subset. |
| LP087 | null | no |  |
| LP088 | null | no |  |
| LP090 | null,scope | no | Auditions a remote loop library: needs the network, status blocked. |
| LP101 | null | no |  |
| LP102 | null | no |  |
| LP103 | null | no |  |
| LP104 | null | no |  |
| LP105 | null | no |  |
| LP106 | null | no |  |
| LP107 | null | no |  |
| LP108 | null | no |  |
| LP109 | null | no |  |
| LP110 | null | no |  |
| LP111 | null | no |  |
| LP112 | null | no |  |
| LP113 | null | no |  |
| LP114 | null | no |  |
| LP115 | null | no |  |
| LP116 | null | no |  |
| LP117 | null | no |  |
| LP118 | null | no |  |
| LP119 | null | no |  |
| LP120 | null | no |  |
| LP121 | null | no |  |
| LP122 | null | no |  |
| LP123 | null | no |  |
| LP124 | null | no |  |
| LP125 | null | no |  |
| LP126 | null | no |  |
| LP127 | null | no |  |
| LP128 | null | no |  |
| LP129 | null | no |  |
| LP130 | null | no |  |
| LP131 | null,live-timing,operation,wrong-claim | broad | Adds missing:codec-preview; generic meter test replaced by a codec preview test. |
| LP132 | null | no |  |
| LP133 | null | no |  |
| LP134 | null | no |  |
| LP135 | null | no |  |
| LP136 | null | no |  |
| LP137 | null | no |  |
| LP138 | null | no |  |
| LP139 | null | no |  |
| LP140 | null | no |  |
| LP141 | null | no |  |
| LP142 | null | no |  |
| LP143 | null | no |  |
| LP144 | null | no |  |
| LP145 | null | no |  |
| LP146 | null | no |  |
| LP147 | null | no |  |
| LP148 | null | no |  |
| LP149 | null | no |  |
| LP150 | null | no |  |
| LP151 | null | no |  |
| LP152 | null | no |  |
| LP153 | null | no |  |
| LP154 | null | no |  |
| LP155 | null | no |  |
| LP156 | null | no |  |
| LP157 | null | no |  |
| LP158 | null | no |  |
| LP159 | null | no |  |
| LP160 | null | no |  |
| LP161 | null | no |  |
| LP162 | null,live-timing | broad | "During playback" display narrowed to captured-range analysis. |
| LP163 | null | no |  |
| LP164 | null | no |  |
| LP165 | null | no |  |
| LP166 | null | no |  |
| LP167 | null | no |  |
