# RB45 · SC038 round 5 time-reference review

Review date: 2026-12-13 18:52 UTC (`date -u`; local clock was 2026-12-14).

## Decision

The new clause identifies the serialized field correctly and rejects the requested wrong-reference mutations. It does not accept every file in the row as written: Session B is specified as a copy of Session A changing only sample rate and clip. The writer stores `timecode_start` in sample units and adds the range start directly. A copied 48 kHz start therefore remains 172,800,000 in B, while the clause expects 158,760,000 at 44.1 kHz. The row needs to set B's `timecode_start` again to its 44.1 kHz one-hour sample position, or change the clause/setup so those agree.

## Candidate and delta

`xtask joins docs --hash soundcraft SC038 docs/system/plan/work/P09-soundcraft-gates` printed `a0f2cb4d9b7b2ca5` from `plugins-home`.

`git -C plugins-home diff 9fa3f63 a0f2d56 -- docs/system/plan/work/P09-soundcraft-gates/soundcraft.tsv` shows the round 5 change in SC038 only: the header check adds a `bext` time reference equal to `3,600 × session rate + bounce range start`, and the failure list adds a wrong `bext` time reference. The Round 5 section of `report.md` records that delta and the hash.

The row's explicitly named bounce starts are zero: C1 uses `[0,4096)`, C2 reuses C1, and H's generated clip starts at sample 0 and covers N frames. Thus those bounces expect:

| Session / runs | Range start | Expected reference |
|---|---:|---:|
| A, 48,000 Hz: C1, C2, H | 0 | 172,800,000 |
| B, 44,100 Hz: H | 0 | 158,760,000 |

## Pinned writer and timecode units

SoundCraft `time_stamp` takes `s.timecode_start.saturating_add(at)` and converts that value to `u64` (`plugins-soundcraft@6d26c3317e52`, `crates/engine/src/io.rs:348–352`). `at` is the bounce range start (`io.rs:385–388`). The writer passes `s.sample_rate.hz()` to `FileEncoder::new` (`io.rs:391–394`), but it does not rescale the time reference to the file rate. The reference is in session samples, not file-rate samples or timecode frames. The existing bounce test sets `timecode_start = 3600 * sr` and verifies a bounce starting at `2 * sr` stores `3600 * sr + start` (`crates/engine/tests/it/bounce.rs:163–177`).

At the pinned craft-libs writer, the `bext` body starts with fields of 256, 32, 32, 10 and 8 bytes. It then serializes the low and high halves of `BwfInfo.time_reference` as little-endian `u32`s (`plugins-craft-libs@33da5638d006`, `crates/audio/src/write/wav.rs:29–38`). Their combined representation is the little-endian unsigned `u64` at body offsets 338–345. In a file with the pinned row layout, `bext` body begins at file offset 56, so these bytes are file offsets 394–401.

A textual `01:00:00:00` is not unconditionally 3,600 seconds in the timecode implementation. `Timecode::to_samples` first converts the label to a frame number, including drop-frame label subtraction, then maps that frame to the first integer sample at or after its rational position (`plugins-craft-libs@33da5638d006`, `crates/time/src/soundcraft/timecode.rs:166–185`, `:105–117`). At the default 24 fps, non-drop rate (`timecode.rs:7–10`), `01:00:00:00` is exactly 86,400 frames and maps to 3,600 × sample rate: 172,800,000 at 48,000 Hz and 158,760,000 at 44,100 Hz, with no rounding remainder. At 29.97 drop, the same label maps to 107,892 frames; at 48,000 Hz the frame boundary rounds up to 172,799,828 samples, not 172,800,000. The row does not specify a frame rate, so its arithmetic also relies on the default non-drop 24 fps or another compatible timecode setup.

For the explicit Session B copy operation, setting sample rate and replacing X does not itself replace the separate `timecode_start` field; the pinned writer uses that field verbatim plus the range start. With A initialized to one hour at 48 kHz, copied B therefore writes 172,800,000. This contradicts the row's 44.1 kHz expected value. Reinitializing B's timecode to 01:00:00:00 at 44.1 kHz would make the field match the clause, but it is an extra change beyond the row's stated “changes only” operation.

## Checker

I copied RB43's structural checker to `~/.cache/rb45-1213/` and extended the WAV parser to read the combined `bext` time reference at body bytes 338–345 and compare it with the expected value. The scratch writer emits the pinned JUNK/bext/fmt/fact/data layout and stores the reference as the writer does. It ran offline with three build jobs:

```text
cd /home/ash/.cache/rb45-1213 && cargo run --offline -j 3 -- /home/ash/.cache/rb45-1213/files
```

Output:

```text
correct-48000-c1.wav: PASS (rate=48000, frames=4096, stored=172800000, expected=172800000)
correct-44100-c1.wav: PASS (rate=44100, frames=4096, stored=158760000, expected=158760000)
correct-48000-h.wav: PASS (rate=48000, frames=8365, stored=172800000, expected=172800000)
correct-44100-h.wav: PASS (rate=44100, frames=8365, stored=158760000, expected=158760000)
off-by-one.wav: REJECT (bext time reference 172800001, expected 172800000)
other-rate.wav: REJECT (bext time reference 172800000, expected 158760000)
with-range-start.wav: PASS (rate=48000, frames=4096, stored=172896000, expected=172896000)
omitted-range-start.wav: REJECT (bext time reference 172800000, expected 172896000)
copied-session-b.wav: REJECT (bext time reference 172800000, expected 158760000)
```

The C1/H-style files with independently configured one-hour timecodes pass at both rates. The one-sample and other-rate mutations fail. Since all range starts named in the row are zero, omitting the range start is observationally identical on those exact cases; the checker also uses a 96,000-sample range start to show that the clause catches omission when the start is nonzero. The copied Session B case reproduces the row's mismatch.

## Summary and limits

Changed one file: this review report. The cache checker produced nine writer-layout files: five cases passed, four were rejected. The source establishes the field offset, encoding and sample units. The checker is a scratch model of writer layout, not an execution of SoundCraft's production bounce. No production bounce or drop-frame bounce was run.

Verdict SC038: reject a0f2cb4d9b7b2ca5
