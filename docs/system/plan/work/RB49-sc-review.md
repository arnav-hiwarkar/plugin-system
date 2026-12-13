# RB49 · SC038 round 6 delta review

Reviewer RB49 (Opus Medium), 13 December 2026, 18:59–19:02 UTC (`date -u`). Candidate: SoundCraft SC038 round 6. From `plugins-home`, `tools/xtask/target/debug/xtask joins docs --hash soundcraft SC038 docs/system/plan/work/P09-soundcraft-gates` printed `ad79817586c4d2b6`, both at `d4ebe06` and again at `af507c0` (no P09 file changed between them). Pins: SoundCraft `plugins-soundcraft@6d26c3317e52`; craft-libs `33da5638d006` (read from `plugins-craft-libs` with `git --no-lazy-fetch`). Scratch: `~/.cache/rb49-1213/`.

## Result

**The round-6 change is complete and safe.** It closes RB45's finding (Session B's timecode start) and RB46's fixes 1–3 word for word. RB21, RB27, RB28, RB43 and RB44 still hold. I found no new passing wrong host and no new failing correct host. Two non-blocking notes follow in section 6.

## 1. What changed (measured)

`git diff a0f2d56 d4ebe06 -- docs/system/plan/work/P09-soundcraft-gates/soundcraft.tsv` changes one line, the SC038 row. A per-column compare shows only column 9 (comparison) and column 10 (acceptance) differ. The word diff has exactly these edits:

1. Column 9: "…save and reopen" becomes "…save and reopen, a bounce range that does not start at 0 (time reference offset)".
2. C1: "Session A at 48,000 Hz." becomes "Session A at 48,000 Hz at frame rate 30 with timecode start 172,800,000 samples (01:00:00:00)."
3. H: "Session A at 48,000 Hz" gains the same phrase.
4. H: Session B "changes only the session rate to 44,100, sets its timecode start to 158,760,000 samples (01:00:00:00 at 44,100 Hz) and changes X to X′".
5. Header check: "extensible with the float subformat" becomes "extensible (0xFFFE) with cbSize 22, valid bits 32 and the float subformat GUID 00000003-0000-0010-8000-00AA00389B71".
6. Failure list: "…bytes after data, a wrong bext time reference, and an extensible fmt with cbSize other than 22 or valid bits other than 32". Only the "and" moved; no failure class was removed.

These are RB46 fixes 1, 2 and 3 as written. They match the Round 6 section of `report.md`. In P09, the commit also changes `gates-soundcraft.tsv` (hash `ad79817586c4d2b6`, reviews RB48 and RB49) and `report.md`. Nothing else in `soundcraft.tsv` changed.

## 2. The timecode starts are reachable, and they are set before any bounce (source)

- **Named command.** `setup.session` takes `{frame_rate?, bit_depth?, timecode_start?: position, name?}` (`plugins-soundcraft@6d26c3317e52:crates/engine/src/cmd/options.rs:72–80`). `session_setup` sets `s.frame_rate` from a label in `FrameRate::ALL` and `s.timecode_start` from `position_param` with no rescaling (`options.rs:100–128`). `position_param` takes a JSON integer as samples unchanged (`crates/engine/src/cmd.rs:307–311`). It clamps to ±2^40 (`craft-libs@33da5638d006:crates/time/src/soundcraft/mod.rs:24`), far above 172,800,000. The label "30" is `FrameRate::Fps30` (`crates/time/src/soundcraft/timecode.rs:81`). So `setup.session {"frame_rate":"30","timecode_start":172800000}` on A and `{"timecode_start":158760000}` on B reach both values exactly. `setup.current_timecode` is a second route (`setup_more.rs:383`); the row needs neither by name.
- **Frame rate.** A new session already defaults to frame rate 30 and timecode start 0 (`craft-libs@33da5638d006:crates/scraft-format/src/session.rs:433–434`). RB45 said the default is 24 fps; at these pins it is 30. The frame rate does not enter the stamp, because the writer stamps `timecode_start + range start` in samples (`io.rs:348–352`, per RB45 and RB46). Naming it only makes "01:00:00:00" exact: 108,000 frames × 1,600 = 172,800,000, and 108,000 × 1,470 = 158,760,000.
- **Order.** The row states each session's setup (rate, frame rate, timecode start, track, insert) before "In one host process run in order, for A and then for B, the bounce…". C1 states it before "Bounce [0,4096)". C2 and C3 are "C1 with…", so they inherit A's start. No bounce in the row runs before its session's timecode start is set. Nothing else at the pin writes `timecode_start` during a bounce (`git grep 'timecode_start *='` finds only `options.rs:123`, `setup_more.rs:383` and the AAF/interchange import paths).

## 3. RB46's reader table, re-walked with the round-6 text (source + measured)

Import path as in RB46 §4: `decode_import_bytes` → `craft_audio::decode` → `wav::parse` → `place_import` (`plugins-soundcraft@6d26c3317e52:crates/engine/src/io/import.rs:141–206`).

| Field (craft-libs `read/wav.rs`) | Effect on reimport | Deciding clause in round 6 |
|---|---|---|
| RIFF tag, `WAVE` | not read as WAV | "parses the WAV itself and finds a RIFF size…" plus the exact chunk list |
| RIFF size | can empty the data | "a RIFF size equal to the file length − 8" |
| chunk walk | picks fmt, bext, data | "exactly the chunks JUNK, bext, fmt, fact and data in that order, with data ending at the end of the file" |
| fmt tag (55, 65, 84–85) | PCM, float or foreign | "IEEE float 32-bit samples (format 3, or extensible (0xFFFE) with … the float subformat GUID …)" |
| fmt channels (56) | clip width, new track format | "2 channels" |
| fmt sample rate (57) | resample, stamp rescale | "the session rate (48,000 or 44,100 Hz)" |
| block align (58) | logged only | "block align 8 bytes" |
| bits per sample (59, 283–297) | f32, f64 or unsupported | "32-bit samples" |
| byte rate | not read | "byte rate 8 × the session rate" |
| **extensible cbSize (73–75)** | below 22: `Malformed`, import refused | **round 6:** "cbSize 22"; failure list "cbSize other than 22" |
| **extensible valid bits (76–81)** | above bits: `Malformed`, import refused | **round 6:** "valid bits 32"; failure list "valid bits other than 32" |
| extensible subformat (sub at 24, tail at 26–40; 84–86) | float GUID: native float; else foreign | **round 6:** "the float subformat GUID 00000003-0000-0010-8000-00AA00389B71" |
| extensible channel mask (87) | `info.layout` only; import uses the channel count | none (section 4) |
| bext length ≥ 346 (100) | shorter: stamp lost | implied by "bext body bytes 338–345" |
| bext time reference (103–104, 117) | clip placement | "equal to 3,600 × the session rate plus the bounce range start in samples" |
| bext text fields, UMID (106–116) | read, then dropped by import | none needed (RB46 §4) |
| iXML fallback, ds64 | only without bext / RF64 | excluded by the exact chunk list |
| data offset and length | samples, clip length | "exactly 8 bytes per requested frame and equals the writer input byte for byte" |
| fact | not read | "fact.dwSampleLength equals…" |

**No field that changes the reimported clip or makes reimport fail is still unbound.** The only unbound reader-consumed field is the channel mask, and import never uses it (section 4).

The new clause does not fail a correct host. The pinned writer writes cbSize 22, valid bits = bits = 32, then the float tag and `GUID_TAIL` (`craft-libs@33da5638d006:crates/audio/src/write/wav.rs:200–205`; `crates/audio/src/wav.rs:7`). RB27b's writer-shaped file, restamped by RB46 (`c44-ok.wav`), has these fmt bytes (measured): `feff 0200 44ac0000 20620500 0800 2000 1600 2000 03000000 0300 0000 0000 1000 8000 00aa 0038 9b71`. That is cbSize 22, valid bits 32, mask 3, and bytes `03 00 00 00 00 00 10 00 80 00 00 AA 00 38 9B 71`, which is the stated GUID in standard GUID notation.

I wrote the round-6 header check as a scratch checker (`~/.cache/rb49-1213/chk6.py`). Next to it I put a Python copy of the pinned `parse_fmt` decision (`read/wav.rs:51–89`, `pcm_layout` 282–294). I mutated only fmt bytes of `c44-ok.wav` (44,100 Hz, N = 8,365, start 0). This is a model of the reader. I did not run the Rust reader.

| File | Row (round 6) | Reader model |
|---|---|---|
| `c44-ok` (writer-shaped) | PASS | native f32, 2 ch |
| `cb0`, `cb18` | fail: fmt | `Malformed` cbSize → import refused |
| `valid40` | fail: fmt | `Malformed` valid bits → import refused |
| `cb24`, `valid0`, `valid24` | fail: fmt | native f32 (harmless; stricter than the reader, never written by the pinned writer) |
| `guid-pcm-sub1` (sub 1, float tail) | fail: fmt | PCM tag with 32 bits: not f32 |
| `guid-text-order` (GUID bytes in printed order) | fail: fmt | foreign decoder |
| `mask-mono4`, `mask-5.1-3F`, `mask-0` | PASS | native f32, 2 ch; mask goes to layout only |
| `format3-16` (plain format 3, 16-byte fmt, RIFF size fixed) | PASS | native f32, 2 ch |

Every RB46 wrong host (`cb0`, `valid40`) now fails. The correct file passes.

## 4. Hard counterexample: a wrong channel mask, and plain format 3 (source + measured)

**Wrong channel mask (mono 0x4, 5.1 0x3F, or 0).** The row names no mask, so these files pass (table above). That is right for this claim. The reader stores the mask only as a layout: `Fmt::layout` → `ChannelLayout::from_mask_and_channels(mask, 2)` (`read/wav.rs:42–48`). A mask whose speaker count is not 2 gives `unordered(2)` with no error (`craft-libs@33da5638d006:crates/audio/src/layout.rs:191–194`). No sample moves: `pcm_track` keeps the file's order and only copies the layout into `info` (`read/native.rs:661–684`). `decode_with` keeps the decoded channel count (`read/mod.rs:426–475`). SoundCraft import reads the channel count, not the layout: `channels = audio.buffer.channels.len()` and `ChannelFormat::for_channels(channels)` (`plugins-soundcraft@6d26c3317e52:crates/engine/src/io/import.rs:178,198`). `git grep '\.layout\b'` in `crates/engine/src` finds no import use. So the reimported clip is the same 2 channels, samples, rate and placement for any mask. A wrong mask does not change what the row claims, so accepting it is not a passing wrong host.

**Plain format 3.** The row accepts "format 3" with 2 channels, 32 bits, block align 8, byte rate 8 × rate and the stamp. The reader maps (3, 32) straight to native f32 and uses `default_for(2)`, which is stereo (`read/wav.rs:47, 294`; `layout.rs:199–212`). Reimport gives the same clip. The row accepts it (`format3-16` PASS), and that is correct. A format-3 host with bits other than 32, or any other format, fails "32-bit samples". The pinned writer itself never writes format 3 for 32-bit float (`write/wav.rs:187`, `bits > 16`), so no correct host depends on the extensible branch alone.

So the row accepts the correct file in each case and rejects every fmt that changes reimport. The mask is the one field a host can get wrong and still pass, and it has no effect here.

## 5. Earlier closures (paper + measured)

Round 6 only adds text (section 1).

- **RB44** (time reference): the clause is unchanged, and the sessions now really start at 01:00:00:00 at each rate. RB45's `copied-session-b` mismatch is gone: B's start is set to 158,760,000.
- **RB43** (writer layout JUNK, bext, fmt 40-byte body, fact, data): `c44-ok` passes with the new fmt clause (section 3).
- **RB27** (duplicate bext, LIST copy, short RIFF, trailing bytes): the chunk-list and RIFF-size clauses are unchanged.
- **RB28** (witness, held draw, WAV arithmetic): the frame check, zero rule, echoes, draw constraints, C1–C3 and the null are word for word as in round 5.
- **RB21** (fact count bound to data): unchanged.

**Range start.** Column 9 now ends "…save and reopen, a bounce range that does not start at 0 (time reference offset)". No case bounces from a non-zero start. C1 bounces [0,4096). C2 and C3 are C1 with other insert settings. H's clip is at sample 0, and the input check fixes the consumed input to "the clip frames below N", so its range is [0,N). The pink-noise and impulse cases are uncredited. The null compares bounces of the same session and range.

## 6. Non-blocking notes

1. **GUID notation (fails safe).** "00000003-0000-0010-8000-00AA00389B71" is standard GUID text. The first three groups are stored little-endian. A verifier that compares the bytes in printed order would reject a correct host (`guid-text-order` shows the bytes differ). That can only fail a correct host. Optional sentence to paste after the GUID: "(file bytes 03 00 00 00 00 00 10 00 80 00 00 AA 00 38 9B 71)".
2. **Channel mask.** If a later row claims interchange with other tools, add "channel mask 3" to the header check. The pinned writer writes 3 for a stereo bounce (measured in `c44-ok`; `io.rs:390`, `write/wav.rs:187, 202`), so this would not fail a correct host. SC038 does not need it.
3. **Clerical.** RB46's Limits section lists `c44-ok.wav` as `97770ad6…` and `c44-48krate.wav` as `7a34654b…`. In `~/.cache/rb46-1213/` it is the other way round: `c44-ok.wav` is `7a34654b…`, with stamp 158,760,000 (measured). The results in RB46 §2 are unaffected.

## Limits

- I did not run SoundCraft, the writer, the guest, the receipt verifier or the Rust reader. The reader results in section 3 come from a Python copy of `parse_fmt` and `pcm_layout` at the pin. They are a model, not a run.
- Scratch files are in `~/.cache/rb49-1213/files/` (SHA-256 prefixes: `c44-ok` `7a34654b`, `cb0` `43b7fe36`, `valid40` `4b3f5881`, `mask-mono4` `9d4f0fdb`, `mask-5.1-3F` `3a692f23`, `format3-16` `8cb21a16`).
- I did not check the report's statement that "validation on scratch r23 matches round 5".
- I did not check how B's session rate itself is set at the pin. That text predates round 6 and earlier rounds reviewed it.

Verdict SC038: accept ad79817586c4d2b6
