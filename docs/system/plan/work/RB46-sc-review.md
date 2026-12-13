# RB46 · SC038 round 5 delta review

Reviewer RB46 (Opus Medium), 13 December 2026, 18:52–19:00 UTC (`date -u`). Scope: the round-5 change to SC038, plus every field the pinned reader consumes when SoundCraft reimports a bounce. From `plugins-home`, `tools/xtask/target/debug/xtask joins docs --hash soundcraft SC038 docs/system/plan/work/P09-soundcraft-gates` printed `a0f2cb4d9b7b2ca5`. Pins: SoundCraft `plugins-soundcraft@6d26c3317e52`; reader `craft-libs@33da5638d006` (read from the `plugins-craft-libs` object store with `git --no-lazy-fetch`).

## Result

**Reject, on one small gap that predates round 5.** The round-5 change itself is correct. It closes RB44's finding, and every earlier closure still holds. But the pinned writer emits an extensible `fmt`, and the row's format clause never binds two extensible fields that the reader checks: `cbSize` and the valid-bits word. A host that writes `cbSize` below 22, or valid bits above 32, passes every clause. The pinned reader then refuses the bounce, so SoundCraft cannot reimport it. The brief's rule makes that a reject: the reader consumes the field, the field changes what reimport produces, a wrong host can write it wrong, and no clause checks it. The fix is two sentences (section 6).

## 1. What changed (measured)

`git -C plugins-home diff 9fa3f63 a0f2d56 -- docs/system/plan/work/P09-soundcraft-gates/soundcraft.tsv`: one line changed (`1 file, 2 +-` in `--stat`). That line is SC038. A word diff shows exactly two edits:

1. **Header check.** After "with data ending at the end of the file," the row inserts "a bext time reference (bext body bytes 338–345, little-endian unsigned) equal to 3,600 × the session rate plus the bounce range start in samples, since every session in this row starts its timecode at 01:00:00:00,".
2. **Failure list.** "…, and an extra or reordered chunk, a wrong RIFF size or bytes after data" became "…, an extra or reordered chunk, a wrong RIFF size, bytes after data, and a wrong bext time reference". Only connectives moved ("and" and "or" became commas).

No other row in `soundcraft.tsv` changed. The other P09 changes in `a0f2d56` are the manifest (`gates-soundcraft.tsv`: hash `a0f2cb4d9b7b2ca5`, reviews RB45 and RB46) and the new Round 5 section of `report.md`. Both match the report's description. The commit also touches other planning folders (P07, P08, P10, P11, CV14, RB33), but no SoundCraft file.

## 2. RB44's wrong host now fails (measured)

The deciding clause is "a bext time reference (bext body bytes 338–345, little-endian unsigned) equal to 3,600 × the session rate plus the bounce range start in samples".

I wrote the round-5 header check as a scratch checker (`~/.cache/rb46-1213/chk.py`, SHA-256 `22bd912e…`). It runs at 44,100 Hz, N = 8,365 and range start 0, so the expected stamp is 158,760,000. I ran it on the earlier files and on four variants of RB27b's correct `wav-good.wav`. Each variant differs only in bext bytes 338–345.

| File | Stamp | Result |
|---|---|---|
| RB44 `wav-bext-tr.wav` (exact chunk list, wrong stamp) | 172,800,000 | **fail**: time reference |
| RB27b `wav-good.wav` (built for timecode start 0) | 0 | fail: time reference |
| `c44-ok.wav` | 158,760,000 | pass |
| `c44-plus1.wav` | 158,760,001 | fail: time reference |
| `c44-48krate.wav` (A's samples kept on B) | 172,800,000 | fail: time reference |
| `c44-hi-word.wav` (low word correct, high word 1) | 4,453,727,296 | fail: time reference (the clause reads all 8 bytes) |
| RB27 `wav-dup-bext`, `wav-list-copy`, `wav-short-riff`, `wav-trailing`; RB44 `wav-fact-after-data` | — | fail: chunk list or RIFF size, as in rounds 4 and RB44 |

The byte range matches the reader exactly. `parse_bext` reads `lo = le_u32(c, 338)` and `hi = le_u32(c, 342)` and returns `(hi << 32) | lo` (`craft-libs@33da5638d006:crates/audio/src/read/wav.rs:103–104,117`).

## 3. Earlier closures still hold (paper)

Round 5 adds text and deletes none. The connectives changed, but no failure class was removed.

- **RB43** (writer layout JUNK 36, bext 610, fmt 48, fact 12, data; prefix 726 bytes): the layout clause is unchanged. A writer-shaped file with the right stamp passes (`c44-ok.wav`). So round 5 does not reject a correct host on layout.
- **RB27** (second `bext`, `LIST` copy, short RIFF, trailing bytes): these still fail on the unchanged chunk-list and RIFF-size clauses (table above).
- **RB28** (witness, held draw, WAV arithmetic): the frame check, zero rule, echoes, draw constraints, C1–C3 and the null are word for word the same as in round 4.
- **RB21** (fact count bound to data): the `fact.dwSampleLength` sentence is unchanged.

## 4. Every field the pinned reader consumes on reimport (source)

The import path is `decode_import`/`import_audio_bytes` → `decode_import_bytes` → `craft_audio::decode` → `place_import` (`plugins-soundcraft@6d26c3317e52:crates/engine/src/io/import.rs:141–206`). For WAV, `decode` opens `wav::parse` (`read/native.rs:639–650`). An `Err` from `parse` becomes the decode error (line 643), and import returns `EngineError::Io` (`import.rs:150`). `place_import` uses:

- the decoded channel count (`import.rs:178,198`);
- `info.sample_rate`, both to resample (`at_rate`, line 151) and to rescale the stamp (`stamp_at_rate`, lines 112–118, 191);
- `info.container`, through `FileFormat::of` (craft-libs `crates/scraft-format/src/source.rs:31–47`);
- `info.bwf.time_reference` (`import.rs:190–191`);
- the samples.

It sets `media_identity: None` (`import.rs:103`). No other SoundCraft code reads `info.bwf` except the CLI's `info` and `convert` commands (`apps/soundcraft-cli`).

| Field (reader line) | Effect on the reimported clip | Clause in SC038 round 5 |
|---|---|---|
| RIFF/RF64 tag, `WAVE` (wav.rs:220–221, 306) | wrong tag: not read as WAV | "parses the WAV itself and finds a RIFF size…" plus the exact chunk list; the verifier must parse RIFF/WAVE |
| RIFF size (wav.rs:275, only when the data size is 0) | can make the data empty | "a RIFF size equal to the file length − 8"; also "the data chunk is exactly 8 bytes per requested frame" |
| chunk walk, ids and sizes (wav.rs:321–374) | decides which `fmt`, `bext` and `data` count | "exactly the chunks JUNK, bext, fmt, fact and data in that order, with data ending at the end of the file" |
| `fmt` tag (wav.rs:55, 65, 84–85) | PCM, float or the foreign decoder | "IEEE float 32-bit samples (format 3, or extensible with the float subformat)" |
| `fmt` channels (56, 380) | clip width and new track format | "2 channels" |
| `fmt` sample rate (57, 383) | resampling and stamp rescale | "the session rate (48,000 or 44,100 Hz)" |
| `fmt` block align (58, 389–390) | only logged; the reader computes its own | "block align 8 bytes" (checked although unused) |
| `fmt` bits per sample (59, 283–297) | f32, f64 or Unsupported | "32-bit samples" |
| byte rate | not read | "byte rate 8 × the session rate" (checked although unused) |
| **extensible `cbSize`** (67, 73–75) | below 22 → `Malformed`, import refused | **none** |
| **extensible valid bits** (67, 76–81) | above bits → `Malformed`, import refused; ignored for float otherwise | **none** ("32-bit samples" names `wBitsPerSample`, not this word) |
| extensible channel mask (87) | goes to `info.layout` only; import ignores layout (`import.rs:178,198` use the count) | none, and none needed |
| extensible subformat GUID tail (70, 84–88) | float GUID → native float; ambisonic tail → unordered layout (ignored); other → foreign decoder | "with the float subformat" |
| `bext` body length ≥ 346 (100) | shorter → the `bext` is dropped and the stamp is lost | implied: the clause reads body bytes 338–345 |
| `bext` time reference (103–104, 117) | clip time reference → placement (`import.rs:190–191`) | **round 5 clause** (section 2) |
| `bext` description, originator, originator reference, origination date, origination time (112–116) | read, then dropped by import | none, and none needed |
| `bext` UMID (106–111) | read; import sets `media_identity: None`, and nothing in SoundCraft reads `.umid` at the pin | none, and none needed |
| `iXML` time-reference fallback (360–366, 376–378) | used only without a `bext` | excluded by the exact chunk list |
| `ds64` (368) | RF64 sizes | excluded by the exact chunk list (and the tag is RIFF) |
| `data` offset and length; frames = len / (4 × channels) (332–345, 392–393) | samples and clip length | "data chunk is exactly 8 bytes per requested frame and equals the writer input byte for byte" |
| `fact` | **not read** by the reader | bound anyway ("fact.dwSampleLength equals…") |
| `JUNK` | skipped | the chunk list fixes its place |

Two rows decide the verdict: `cbSize` and the valid-bits word. The pinned writer always takes the extensible path for 32-bit float: `extensible = channels > 2 || bits > 16 || …` (`craft-libs@33da5638d006:crates/audio/src/write/wav.rs:187`). It writes `cbSize` 22 (line 201). RB27b's writer-shaped `wav-good.wav` has tag 0xFFFE, `cbSize` 22, valid bits 32, mask 3 and GUID `03000000-0000-1000-8000-00aa00389b71` (measured). A wrong host that writes `cbSize` 0, or valid bits 40, with the same GUID bytes at body offset 24 satisfies "extensible with the float subformat" for any verifier that reads the GUID where it sits. Then `parse_fmt` returns `Malformed` (wav.rs:73–78), and reimport fails. The pinned writer refuses to emit such a header itself (`write/wav.rs:283–286`), so a correct host never trips this check. No other clause catches it. C2's byte equality compares the host with itself. "The file's SHA-256 is receipted" compares nothing.

How severe this is (hypothesis): the failure is loud (a typed import error), not a silent misplacement like RB44's. It predates round 5. I did not build the reader to run the mutated file through it. The reject rests on the source lines above.

## 5. Hard counterexample: correct-looking stamp from a wrong timecode start (measured + source)

**A different start on Session B.** The expected value is a number the verifier computes: 3,600 × session rate + range start. The host cannot change it. A host that copies A's start in samples to B stamps 172,800,000 at 44,100 Hz. The same goes for a host whose timecode start differs from 01:00:00:00 in any other way. Either host fails the round-5 clause (`c44-48krate.wav`, section 2). The clause decides it.

**A range start measured in the file rate.** Every bounce writes at the session rate. `FileEncoder::new(…, s.sample_rate.hz(), …)` (`io.rs:393`), so file rate and session rate are the same number. Every bounce in the row also covers a range from 0: C1 and C2 bounce [0,4096), and H bounces N frames from frame 0. So the "plus the bounce range start" term is always 0. A host that drops the range start, or scales it, writes the right stamp on every run here and is not caught. It also does no harm on these runs. It is a gap only outside the claim (non-blocking; fix 3 below records it).

**Runner-side ambiguity (non-blocking, fails safe).** SoundCraft stores `timecode_start` in samples (`craft-libs@33da5638d006:crates/scraft-format/src/session.rs:356`). Its default is 0 at frame rate 30 (lines 432–434). `setup.session` sets it without rescaling (`plugins-soundcraft@6d26c3317e52:crates/engine/src/cmd/options.rs:114–124`). The row says "Session B is a copy of A that changes only the session rate". Read literally, B keeps 172,800,000 samples, which is not 01:00:00:00 at 44,100 Hz. A correct host would then stamp 172,800,000 and fail. The row also never names the frame rate. 01:00:00:00 is 3,600 s only at integer rates, and the default is 30. Both risks can only fail a correct host; neither lets a wrong host pass.

## 6. Minimal fix (paste-ready)

1. In the header check, replace "IEEE float 32-bit samples (format 3, or extensible with the float subformat)" with "IEEE float 32-bit samples (format 3, or extensible (0xFFFE) with cbSize 22, valid bits 32 and the float subformat GUID 00000003-0000-0010-8000-00AA00389B71)".
2. In the failure list, after "a wrong bext time reference", add ", an extensible fmt with cbSize other than 22 or valid bits other than 32".

Optional, to remove the runner ambiguity and record the uncovered term:

3. After "Session A at 48,000 Hz" in H (and in C1), add "at frame rate 30 with timecode start 172,800,000 samples (01:00:00:00)". After "changes only the session rate to 44,100", add "and sets its timecode start to 158,760,000 samples (01:00:00:00 at 44,100 Hz)". Add "a bounce range that does not start at 0 (time reference offset)" to "Open and not credited here".

Fixes 1 and 2 match the pinned writer's output, so no correct host fails. A more lasting alternative to fix 1: "each bounce, decoded by the pinned reader (craft-libs 33da5638d006 `craft_audio::decode`), returns 2 channels, the session rate, the requested frames, the writer input samples and the expected time reference". That closes every reader-consumed field at once.

## Limits

- I did not run SoundCraft, the production writer, the guest, the receipt verifier or the pinned reader. App and reader facts are from source at the pins (source). The section 2 checker results are measured on scratch files in `~/.cache/rb46-1213/` (`c44-ok.wav` `97770ad6…`, `c44-plus1.wav` `207c195d…`, `c44-48krate.wav` `7a34654b…`, `c44-hi-word.wav` `90dd5ce3…`; SHA-256 prefixes).
- I did not build a `cbSize` 0 file and run it through the reader. The `Malformed` result is read from `wav.rs:73–78` and `native.rs:643`.
- The claim that nothing else reads the UMID or the `bext` text fields covers SoundCraft at `6d26c3317e52` (`git grep` for `bwf`, `.umid`, `BroadcastWave`). Other apps were not checked.

Verdict SC038: reject a0f2cb4d9b7b2ca5
