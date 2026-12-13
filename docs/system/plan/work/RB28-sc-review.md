# RB28 · SC038 independent review

Date: 2026-12-13 UTC. Scope: recompute the SC038 row from its text, then compare with Round 3 of `docs/system/plan/work/P09-soundcraft-gates/report.md`. Row hash from `tools/xtask/target/debug/xtask joins docs --hash soundcraft SC038 docs/system/plan/work/P09-soundcraft-gates`: `f6278a5547a8a374`.

## Result

I reproduced the published witness and the counts relevant to the two zeroing counterexamples. The seed is feasible. This probe found no wrong implementation that passes either counterexample, and no mismatch attributable to `exp10`, `sin` or `cos` at the recorded witness. The review accepts the row.

The independent Rust probe is dependency-free and lives at `~/.cache/rb28-1213/src/main.rs`; source SHA-256 is `46bfb4fba88b66d14642e2fd24a47cad4a5b5cf12702ef9d2c42d5c560767fa8`. The complete stdout below is also saved at `~/.cache/rb28-1213/probe-output.txt` (SHA-256 `94f912b246d39298f1afe36bf396f5cff40841bc88e0d812ead1ac05f74d2d4e`).

## Recomputed values

- The C1 reference rounds to `3F88A34C`, `3E008AE7`, `3DD4108E`, matching the row. Its f32-history discriminator is `3E008AE1` at frame 1, also as stated.
- C1 has 1,527 quiet normal outputs per channel at `|R| ≤ 2^-41`, 432 subnormals per channel, of which 217 are negative. Zeroing quiet normals and all subnormals fails 3,918 words with flush-to-zero off and 3,054 with it on. Flushing every subnormal to +0 fails 864 words with flush-to-zero off and 434 with it on. The latter are the 217 negative subnormals per channel, represented as −0 when flush-to-zero is on. This reproduces the report counts and exercises the sign rule.
- The splitmix witness seed `0x5C0381213B000816` regenerates N=8,365, B2=499, D=1,243, F=3,181.453 Hz, Q=1.7272, g_a=−7.103 dB, g_b=9.367 dB, s=988, L=1,914. The generated input SHA-256 is `bc79313f36d07e8ee1097d837352f1be7586ebe2ed6fc053c4308a54245e4830`; the ramp SHA-256 is `d36b986f66a224349532872daa193ca8dd7760e4a40e41d5109c1d75607476b3`. Both match Round 3.
- Reference output hashes match exactly: 48 kHz `bb1861a8dcd31cc01512f935aac9f0a34a1a9463da43134274b7f35c1eaa40cd`; 44.1 kHz `462023b7e9715c26e3cf8c43af8d00d11bb56411d7d11314e66e100e899ca91a`. The first three left-channel words match at both rates. No math-function rounding difference appeared in these outputs using the system `powf`, `sin` and `cos` calls; the probe did not independently prove correct rounding for every possible input.
- Expected input blocks hash across N+D−1. At the 1024 sink there are ten blocks (last 392 frames); at B2 there are twenty (last 127 frames). Frames at and after N are +0. The full per-block digests are in the stdout below. Input digests are rate-independent because B changes only the session/WAV rate and retains X.
- WAV arithmetic agrees at both rates. H has 66,920 data bytes, block align 8, byte rate 384,000 at 48 kHz and 352,800 at 44.1 kHz, and fact count 8,365 = 66,920 / 8. C1/C2 have 32,768 data bytes for 4,096 frames at 48 kHz. A falsifiable fact check accepts the requested count and rejects 8,364 for the 8,365-frame witness.

The public W3C Audio EQ Cookbook (read in full, accessed 2026-12-13) supports the peaking biquad coefficient family and direct form I used for the recomputation. It does not specify the row's exact rounding contract. The row supplies that contract. [W3C Audio EQ Cookbook](https://www.w3.org/TR/audio-eq-cookbook/)

Product context: SoundCraft checkout HEAD is `ccb07e4539fa38a63793b11e21ced3a2f914e5fe`; the pinned `plugins-soundcraft` source is `6d26c3317e52ffeee9b5b4bf55086c2207a1b4f5`. At that pin, `crates/dsp/src/biquad.rs` stores coefficients and filter state as f32 and performs f32 sample processing. This supports the row's explicit distinction between a frozen reference twin and current native DSP; it is not evidence that an app or guest ran. The SDK ramp text at `docs/system/sdk.md:1949-1954` matches the row's f64 interpolation followed by one f32 rounding.

## Executability and limits

The fixed witness and fact relation are executable as written. The held draw is reproducible from its receipt because the row requires the generator, seed, every draw, input bytes and their hashes to be recorded; the report's seed and draw algorithm reproduce the fixture exactly. The twin input echo and parameter echoes name concrete bytes and values, so the listed drain faults have executable rejection conditions. The WAV chunk profile and count are also concrete.

I did not reproduce the report's full 32-draw mutant sweep, production WAV parser/writer, Wasm guest, receipt verifier, or application run. The report itself marks those runtime items unverified. The probe's libm calls are not a proof of the correctly-rounded functions for all future draws. These limits do not change the counterexample result or feasibility of the published seed. No changes to X66/X67 are called for by this review; the row and inherited review evidence say these offline sinks do not reuse rendered results.

## Probe command and output

Commands were run from `plugins-home`; the project contains no probe files. Build/run used Cargo offline, `-j 3`, with no dependencies:

```sh
cargo run --quiet --manifest-path /home/ash/.cache/rb28-1213/Cargo.toml -j 3 --offline -- fact
cargo run --quiet --manifest-path /home/ash/.cache/rb28-1213/Cargo.toml -j 3 --offline -- c1
cargo run --quiet --manifest-path /home/ash/.cache/rb28-1213/Cargo.toml -j 3 --offline -- witness 0x5C0381213B000816
```

```text
fact test requested=8365 correct=8365 passes=true one-short=8364 passes=false
C1 bits=3F88A34C 3E008AE7 3DD4108E
C1 per-channel quiet-normal=1527 subnormal=432 negative-subnormal=217 negative-zero=737 positive-zero=731
C1 two-channel quiet-zero failures flush-off=3918 flush-on=3054 subnormal-to-+0 failures flush-off=864 flush-on=434
C1 planar-input sha256=560c126827787c869c21ba1d19c293d4fbefd37ebe8b3767ad012c0e2f92e284 data_bytes=32768 block_align=8 byte_rate=384000 fact=4096
witness seed=0x5C0381213B000816 N=8365 B2=499 D=1243 F=3181.453 Q=1.7272 ga=-7.103 gb=9.367 s=988 L=1914
input frame0=(-0.35351563,0.3203125) last=(0.3076172,0.43847656)
input interleaved_bytes=66920 sha256=bc79313f36d07e8ee1097d837352f1be7586ebe2ed6fc053c4308a54245e4830
gain sha256=d36b986f66a224349532872daa193ca8dd7760e4a40e41d5109c1d75607476b3
input rate=48000 block=0 frames=1024 sha256=496adf7c848e3c8955f3b4c099902f942505aca62eca1210919398d2e02580e9
input rate=48000 block=1024 frames=1024 sha256=9fabd229af0037d4fde9dd3bf32fca2c6fb467a287061fb6e6f08c72050fbe84
input rate=48000 block=2048 frames=1024 sha256=bceba0eaa004183a9bb3f9a520460bd434923cb3dc7de74e916f2055714d8a2f
input rate=48000 block=3072 frames=1024 sha256=abe568c085d5468a5e2bfe69fb94ddbe005e7e439156b6927f683ef437e4047d
input rate=48000 block=4096 frames=1024 sha256=101c9736cd7fbc4a7a8d433056073c34c7e1b0e2bd4d23de9a98bba18443cdd3
input rate=48000 block=5120 frames=1024 sha256=260f439ef9452181b53dbaec677dad8bc523abd5ff5bf787df15f005330eef7d
input rate=48000 block=6144 frames=1024 sha256=60a35893cfc4cca2e079973de8dca2ce609ccd666d515040b50b0797a5f43c4c
input rate=48000 block=7168 frames=1024 sha256=8c0831e763849292986de0b4d3b0d0a9523742c8dd044f519a1bda5b8a037553
input rate=48000 block=8192 frames=1024 sha256=cb80f1ad7fb607282d0d46d0373a1ca9e4f7d34b1f2e5a3981840af2427d1c51
input rate=48000 block=9216 frames=392 sha256=b00cd820a573181c37db022786eec519e6440cc3643181e0449da9c3f8f3e271
input rate=48000 block=0 frames=499 sha256=9c9c2e18e9a5cb1c0ee6911a38b98b29202ba820e1ed4f3682afd3bd74a4b1d2
input rate=48000 block=499 frames=499 sha256=baa86ea889161cbadc2e502ebaa50ef779e4bea3e6f08100d4d88882586bc7ca
input rate=48000 block=998 frames=499 sha256=ebba5aeff2b40e83f39bf350aff49b0bbe70d85d067ba250e928e1d2c344bc95
input rate=48000 block=1497 frames=499 sha256=b5c6ccdc3146667d51e89fa85774ae2d3655c7b2f944b8bc17b1b1f31ba7b880
input rate=48000 block=1996 frames=499 sha256=7d4452e008bf8105fe240e6d98bf366ffad1f5ce42bdca5cfeb7f4d2764575c4
input rate=48000 block=2495 frames=499 sha256=08daddf16d389055869c29a50d406eb2152ab41bc90d69117e8b5184183da374
input rate=48000 block=2994 frames=499 sha256=08a971160b570dd7cdc266f60a5d1ca25019c51c968d6ce8a21fa61244b7de65
input rate=48000 block=3493 frames=499 sha256=76eb6960b0c0db5a0ada290ba4e02047756c13429df8bec83f03a6e61f6278b3
input rate=48000 block=3992 frames=499 sha256=893ce3500e434fe7ef555a62b0cb0c9c3f4767399fdae2cde2475aec7d1b573d
input rate=48000 block=4491 frames=499 sha256=072f1f4d45a8bc94babf917882bb293211fbabcf42a19ab04de59d6698251e4a
input rate=48000 block=4990 frames=499 sha256=9ebd82403898aeb2632b11ddfd0a52981154eeb7dad7a45c70c34f00bc828bcb
input rate=48000 block=5489 frames=499 sha256=486dcfde0adc8fa369975cfb24820acda2d59822df32c73f29cd097af3b520b7
input rate=48000 block=5988 frames=499 sha256=843dd08cd48828478bafbdcc3bdfdad42cf670dd2ed1775626e1350352052dec
input rate=48000 block=6487 frames=499 sha256=3c0413d46e25f2bbcaa0e3663fc471f2c2a5411be15a4744f63ae8aadfc17879
input rate=48000 block=6986 frames=499 sha256=68760c167e3a78e5f93a9d2a53e865183e8af4095f7ed56cf199cd4f7e38a81c
input rate=48000 block=7485 frames=499 sha256=84f027d4de600bb7600124b7540121709eefd8c67912ca3a618caf7bfb572755
input rate=48000 block=7984 frames=499 sha256=f21ceb3d17c794e1eb7dc93875f66769e083aa17de4eb22512bb4c9cfc96ec5a
input rate=48000 block=8483 frames=499 sha256=1a9cbca4abed806186882182da15882fabbcb412d841487d0f0a6dda71b7bf5e
input rate=48000 block=8982 frames=499 sha256=1a9cbca4abed806186882182da15882fabbcb412d841487d0f0a6dda71b7bf5e
input rate=48000 block=9481 frames=127 sha256=5817bc65840cf706e658b883fc8a08c91551deb915ac9f5844e0cf807cf0b705
reference rate=48000 sha256=bb1861a8dcd31cc01512f935aac9f0a34a1a9463da43134274b7f35c1eaa40cd first_left=BEA5D9AD 3D7AC4E6 3D883157
reference rate=44100 sha256=462023b7e9715c26e3cf8c43af8d00d11bb56411d7d11314e66e100e899ca91a first_left=BEA4CCC5 3D80CD05 3D82D205
wav rate=48000 data_bytes=66920 block_align=8 byte_rate=384000 fact=8365 relation=66920/8=8365
wav rate=44100 data_bytes=66920 block_align=8 byte_rate=352800 fact=8365 relation=66920/8=8365
```

Verdict SC038: accept f6278a5547a8a374
