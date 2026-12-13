# RB43 · SC038 round 4 header review

**Measured.** From `plugins-home`, `tools/xtask/target/debug/xtask joins docs --hash soundcraft SC038 docs/system/plan/work/P09-soundcraft-gates` printed `c6bc4e54bf67e5ae`. This is the round-4 row. Commit `9fa3f63` installs it; its parent has round 3 (`f6278a5547a8a374`). Round 4 changes the header check to bind the RIFF size to file length, require the exact `JUNK, bext, fmt , fact, data` sequence and require `data` to end at EOF. It also adds extra/reordered chunks, wrong RIFF size and trailing bytes to the failure list ([report.md](P09-soundcraft-gates/report.md), Round 4; `git show 9fa3f63 -- docs/system/plan/work/P09-soundcraft-gates/soundcraft.tsv`).

## Source check

**Source.** At SoundCraft pin `6d26c3317e52`, `crates/engine/src/io.rs:385–394` unconditionally fills `opts.bwf` with `time_stamp` when it is empty, then passes those options to `FileEncoder`. The SC038 cases request a float WAV bounce. So every bounce in these cases gives the writer a `bwf` value and gets `bext`; this does not depend on a session setting.

**Source.** At craft-libs pin `33da5638d006`, `crates/audio/src/write/wav.rs:208–244` adds `bext` only when the supplied `bwf` is `Some`, writes `JUNK` for RIFF and `ds64` for RF64, then writes metadata, `data` and its length. The total size is checked at lines 219–224. `JUNK` is not universal across all uses of this writer: RF64 uses `ds64`. Every SC038 file is far below the 4 GiB RF64 threshold, so these runs use RIFF and get `JUNK`. I found no optional-chunk counterexample for the row's runs.

For stereo float32, these chunks produce a 726-byte file prefix before sample bytes: RIFF/WAVE (12), JUNK (36), bext (610), fmt (48), fact (12), and the data header (8). Data is `8 × frames` bytes, so total file length is `726 + 8N`, and the RIFF size is `718 + 8N`. At 4,096 frames that is 33,494 file bytes and RIFF size 33,486. For H, this formula holds for every admitted N; at RB27b's witness N = 8,365 it is 67,646 file bytes and RIFF size 67,638. The sample rate changes the fmt rate and byte-rate fields, not the size.

## Checker

**Measured.** I wrote a dependency-free Rust checker at `~/.cache/rb43-1213/src/main.rs` (SHA-256 `6ebc6cd4d5e4c4a8bd0c1c019f9ae887894b75c320acc64a35349877bb11fa1e`). It checks RIFF length, exact chunk IDs and order through EOF, float32 stereo format and sample rate, block align, byte rate, fact count, data length and equality to the expected input bytes. It also creates small files following the pinned writer's RIFF layout at both rates and checks them.

Command:

```text
cd ~/.cache/rb43-1213 && cargo run --offline -j 3 -- /home/ash/.cache/rb27b-1213/out
```

Output:

```text
wav-good.wav: PASS
wav-dup-bext.wav: REJECT (chunk list ["JUNK", "bext", "fmt ", "fact", "data", "bext"], expected JUNK,bext,fmt ,fact,data ending at EOF)
wav-list-copy.wav: REJECT (chunk list ["JUNK", "bext", "fmt ", "fact", "data", "LIST"], expected JUNK,bext,fmt ,fact,data ending at EOF)
wav-short-riff.wav: REJECT (RIFF size != file length - 8)
wav-trailing.wav: REJECT (RIFF size != file length - 8)
generated-48000-4096.wav: PASS (rate=48000, frames=4096, file_bytes=33494, RIFF_size=33486)
generated-48000-8365.wav: PASS (rate=48000, frames=8365, file_bytes=67646, RIFF_size=67638)
generated-44100-4096.wav: PASS (rate=44100, frames=4096, file_bytes=33494, RIFF_size=33486)
generated-44100-8365.wav: PASS (rate=44100, frames=8365, file_bytes=67646, RIFF_size=67638)
```

The correct RB27b file is its 44,100 Hz, 8,365-frame witness WAV; the checker compared its sample payload with `witness-e44-interleaved.f32`. All four malformed files were rejected. Generated files passed at 48,000 and 44,100 Hz, for both 4,096 frames and the witness H length 8,365.

**Not run.** I did not run SoundCraft or the production encoder. The layout check is derived from the pinned writer source; the generated files are checker fixtures, not production bounces. The pinned writer's code path and the five supplied files decide this review.

Verdict SC038: accept c6bc4e54bf67e5ae
