# RB44 · SC038 round 4 delta review

Reviewer RB44 (Opus Medium), 13 December 2026, from 18:45 UTC (`date -u`). Scope: the round-4 change to SC038 only. Hash printed with `tools/xtask/target/debug/xtask joins docs --hash soundcraft SC038 docs/system/plan/work/P09-soundcraft-gates`: `c6bc4e54bf67e5ae`. Round 3 is `f6278a5547a8a374` at plugins-home HEAD `39d67da`.

## Result

**Reject.** The round-4 header check closes RB27's chunk-list gap and all four of RB27's wrong files fail it. Nothing else in the row changed, and RB28's reasoning still holds. But the row still never reads the contents of the one `bext` chunk it now requires. A host that writes the exact chunk list with a wrong `bext` TimeReference passes every case, held clause and null. SoundCraft re-imports that bounce at the wrong time reference. That is the same harm RB27 rejected round 3 for, through a single `bext` instead of a second one. The fix is one more sentence in the header check (below).

## 1. What changed (measured)

I extracted the SC038 line from HEAD and from the working tree and diffed them word by word (`~/.cache/rb44-1213/r3.txt`, SHA-256 `ff286e51…`; `r4.txt`, SHA-256 `9984be5e…`). There are exactly two edits:

1. **Header check.** "finds exactly one fmt, one fact and one data chunk" became "finds a RIFF size equal to the file length − 8 and exactly the chunks JUNK, bext, fmt, fact and data in that order, with data ending at the end of the file".
2. **Failure list.** "… a +0 written for −0 or for a negative subnormal under either flush-to-zero mode, and a fact count other than the data frames" became "…, a fact count other than the data frames, and an extra or reordered chunk, a wrong RIFF size or bytes after data".

Every other row in `soundcraft.tsv` is byte-identical to HEAD (measured with `diff`). The other changes in the P09 folder are the manifest (`gates-soundcraft.tsv`: hash and the RB43/RB44 review names) and the new Round 4 section of `report.md`. This matches the report's own description.

## 2. Wrong files and their deciding clauses (measured)

I wrote the round-4 header check from the row text as a Python checker (`~/.cache/rb44-1213/hdr.py`, SHA-256 `21cf5a59…`). I ran it on RB27b's files with N = 8,365 frames, as RB27b built them for the witness. I also built two files of my own from `wav-good.wav` (in `~/.cache/rb44-1213/out/`).

| File | Bytes | Round-4 header check | Deciding clause | `bext` TimeReference |
|---|---|---|---|---|
| wav-good.wav (correct) | 67,646 | pass | — | 0 |
| wav-dup-bext.wav (RB27) | 68,256 | fail | "exactly the chunks JUNK, bext, fmt, fact and data"; also "data ending at the end of the file" | 642,956,163,160,227,173 (the last one, which the reader keeps) |
| wav-list-copy.wav (RB27) | 134,574 | fail | same two clauses (trailing `LIST`) | 0 |
| wav-short-riff.wav (RB27) | 67,646 | fail | "a RIFF size equal to the file length − 8" | 0 |
| wav-trailing.wav (RB27) | 71,742 | fail | RIFF size; chunk list (the stray bytes parse as a chunk); data at end of file | 0 |
| wav-fact-after-data.wav (mine) | 67,646 | fail | "in that order" (list is JUNK, bext, fmt, data, fact); data not at end of file | 0 |
| **wav-bext-tr.wav (mine)** | 67,646 | **pass** | none | **172,800,000** |

`wav-bext-tr.wav` is `wav-good.wav` with bytes 338–345 of the `bext` body set to 172,800,000 (one hour at 48 kHz). Its size, chunk list, RIFF size, `fmt`, `fact` and data bytes are all unchanged.

So RB27's finding is closed: each of its four files fails a named clause, and the failure list names each fault class.

## 3. RB28's accept reasoning still holds (paper)

RB28 accepted round 3 because the witness, the held draw and the WAV arithmetic are concrete and executable (RB28 lines 18 and 26). Round 4 keeps every clause RB28 relied on unchanged: "IEEE float 32-bit samples (format 3, or extensible with the float subformat), 2 channels, the session rate …, block align 8 bytes and byte rate 8 × the session rate", "fact.dwSampleLength equals data size / block align and equals the requested frame count (4,096 in C1 and C2, N in H)", and "the data chunk is exactly 8 bytes per requested frame and equals the writer input byte for byte". The frame check, zero rule, echoes, draw constraints, C1–C3 and the null are word-for-word unchanged. The new chunk list matches the pinned writer's layout as RB27b recorded it (`plugins-craft-libs@33da5638d006:crates/audio/write/wav.rs:174–217`: RIFF, JUNK 28, bext 602, fmt 40, fact, data), and RB27b's writer-shaped correct file passes my checker. So round 4 does not wrongly reject a correct host. I did not run the production writer itself (unverified).

RB27's closures of RB17, RB18 and RB21 (RB27 table, lines 93–97) rest on clauses that round 4 did not touch, so they remain closed.

## 4. Hard counterexample: a wrong single `bext` (source + measured)

**Host.** Writes exactly JUNK, bext, fmt, fact, data with correct sizes and correct samples, but stamps the `bext` TimeReference with a wrong value (for example 172,800,000, or anything other than the session timecode start plus the range start).

**Path to the user.**
- The correct value is defined by the host: `time_stamp` sets TimeReference to `timecode_start + r.start` (`plugins-soundcraft@6d26c3317e52:crates/engine/src/io.rs:350–352`, called at `io.rs:388`), and SoundCraft's own test pins it (`crates/engine/tests/it/bounce.rs:163–190`).
- The reader parses `bext` bytes 338–345 as the time reference (`craft-libs@33da5638d006:crates/audio/src/read/wav.rs:99–118`) and keeps it (`wav.rs:355–357`).
- Import copies it into the source (`plugins-soundcraft@6d26c3317e52:crates/engine/src/io/import.rs:190–191`).
- The edit window and the Spot dialog place the clip by it (`crates/ui-egui/src/edit_window/clips.rs:476`, `crates/ui-egui/src/dialogs/spot.rs:43,58,112–113`).

**Which clauses could catch it.** None:
- The header check reads the RIFF size, the chunk ids and order, `fmt` fields, `fact` and the data bytes. It never reads inside `bext` (the word "bext" occurs twice in the row, both as a chunk name; "time reference" and "timecode" occur zero times; measured).
- "The WAV is byte-identical to C1's" (C2) passes when the wrong stamp is the same in both bounces, because both bounce [0,4096).
- The bypassed bounces compare only the data chunk, and say why: "the bounce stamps a bext chunk the dry clip need not carry".
- "The file's SHA-256 is receipted" records the hash but compares it with nothing.
- The row does not fix Session A's timecode start, so even a reader of the stamp would have no expected value.

By the brief's rule (the time reference reaches the re-imported clip and no clause checks it), this is a reject. It is also the round-3 reject reason in a different shape. RB27 called binding the time reference optional because bounce timecode is outside SC038's claim. I disagree: RB27's own rejection of a second `bext` rested on exactly this re-import harm. Closing the chunk list removed one way to plant a wrong stamp, not the harm.

## 5. Minimal fix

Two short additions, both in held text that already exists:

- **Session A:** add "with timecode start 01:00:00:00 (3,600 × the session rate samples)". Session B is a copy of A, so it inherits the hour at 44,100 Hz. A non-zero start makes a host that always writes 0 fail as well.
- **Header check:** after "data ending at the end of the file", add "and the bext TimeReference (body bytes 338–345, little-endian u64) equals the session timecode start plus the bounce range start (engine/src/io.rs:350–352)".
- **Failure list:** add "a bext time reference other than the timecode start plus the range start".

With the bounces all starting at frame 0, the expected stamp is 172,800,000 at 48 kHz and 158,760,000 at 44.1 kHz. Under that fix a stamp of 0 (as in RB27b's `wav-good.wav`, built for timecode start 0) fails, and any other wrong stamp fails. My `wav-bext-tr.wav` happens to carry 172,800,000, so it would pass at 48 kHz as a correct file. I did not rebuild the scratch files for the fixed row. The rest of `bext` (description, originator, dates, UMID) is not read by import (`import.rs:190–191` copies only `time_reference`), so the row need not bind it. That is a hypothesis about every other reader path; I checked only import.

## Limits

- I did not run the production writer, the guest, the receipt verifier or SoundCraft. All app facts are from source at the pins above (paper/source). The checker results are measured on scratch files.
- I did not re-run RB28's probe or RB27b's exact-bit checks; round 4 does not touch the text they cover.
- I did not check what Session A's default timecode start is in the pinned session crate; the fix names it explicitly so the default does not matter.

Verdict SC038: reject c6bc4e54bf67e5ae
