# RB48 · SC038 round 6 header review

## Result

The round-6 header clause accepts the writer-shaped stereo float files tested at both session rates and rejects all six specified wrong-file variants. The pinned writer source matches the clause: each row bounce uses 32-bit float, which forces the extensible format. It does not write plain format 3 for these runs.

The session starts are reachable. `setup.session` obtains `timecode_start` through `position_param` and assigns it directly to `s.timecode_start` (`plugins-soundcraft@6d26c3317e52:crates/engine/src/cmd/options.rs:114–124`). Integer position parameters return the integer unchanged in samples (`crates/engine/src/cmd.rs:307–315`). The bounce stamp is that start plus the range start (`crates/engine/src/io.rs:348–352`). With the row’s zero range start, the expected references are 172,800,000 at 48,000 Hz and 158,760,000 at 44,100 Hz.

## Round 6 delta

From `plugins-home`, `git diff a0f2d56 d4ebe06 -- docs/system/plan/work/P09-soundcraft-gates/soundcraft.tsv` changes the SC038 row only (`--numstat`: 1 insertion, 1 deletion). The round-6 report says it adds the two sample-based session starts, binds the extensible header fields and leaves nonzero bounce-range starts uncredited. The joined hash command printed `ad79817586c4d2b6`; the manifest names RB48 and RB49.

## Pinned writer format

At `craft-libs@33da5638d006`, `crates/audio/src/write/wav.rs:187–205` sets the extensible condition when `bits > 16`, writes tag `0xFFFE`, `cbSize` 22, valid bits equal to the container bits, the supplied/default channel mask, and the format tag plus `GUID_TAIL`. The row requests stereo 32-bit float, so `bits > 16` is always true. Its subtype tag is IEEE float 3 (`crates/audio/src/wav.rs:3–7`), producing GUID `00000003-0000-0010-8000-00AA00389B71`. The stereo main mix is selected for a mono or stereo source and its mask is passed to the encoder (`plugins-soundcraft@6d26c3317e52:crates/engine/src/io.rs:380–393, 607–615`); the default stereo channel mask is `0x3` (`craft-libs@33da5638d006:crates/audio/src/layout.rs:199–212`). The checker’s writer-layout headers use mask 3. No plain format-3 path is reachable because the writer’s extensible condition is already true for every 32-bit sample format.

## Checker

I copied RB45’s dependency-free checker to `~/.cache/rb48-1213/src/main.rs` and changed only that copy. Its extensible-format clause now checks `0xFFFE`, `cbSize` 22, valid bits 32 and the exact float subtype GUID. The source file SHA-256 is `4d4c9e48621f125c17b7408d9e09d0e352f563587c6af9ebfa4658c1e298de5e`. The command was:

```text
cargo run -j 3 --offline --manifest-path ~/.cache/rb48-1213/Cargo.toml -- ~/.cache/rb48-1213/files
```

The command completed successfully. The checker output was:

```text
correct-48000-c1.wav: PASS (rate=48000, frames=4096, stored=172800000, expected=172800000)
correct-44100-c1.wav: PASS (rate=44100, frames=4096, stored=158760000, expected=158760000)
correct-48000-h.wav: PASS (rate=48000, frames=8365, stored=172800000, expected=172800000)
correct-44100-h.wav: PASS (rate=44100, frames=8365, stored=158760000, expected=158760000)
off-by-one.wav: REJECT (bext time reference 172800001, expected 172800000)
other-rate.wav: REJECT (bext time reference 172800000, expected 158760000)
copied-session-b.wav: REJECT (bext time reference 172800000, expected 158760000)
cbsize-zero.wav: REJECT (fmt does not match float32 stereo rate/alignment)
cbsize-24.wav: REJECT (fmt does not match float32 stereo rate/alignment)
valid-bits-24.wav: REJECT (fmt does not match float32 stereo rate/alignment)
pcm-subformat.wav: REJECT (fmt does not match float32 stereo rate/alignment)
start-off-by-one.wav: REJECT (bext time reference 172800001, expected 172800000)
```

The correct files are synthesized writer-layout files at both rates with the round’s C1 and H frame counts and correct references. The malformed cases are copies with the named fmt field or time reference changed. No SoundCraft executable was run to emit a bounce; the format conclusion is from the pinned writer and SoundCraft call sites.

Verdict SC038: accept ad79817586c4d2b6
