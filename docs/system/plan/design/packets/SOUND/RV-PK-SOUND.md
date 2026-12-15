# RV-PK-SOUND · Review of the host gain and EQ closing set

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV-PK-SOUND, file written 08:56 UTC, sha256 of
> the original `61a5c1db812b8677…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: (none) **Delivered, not accepted.** Votes are in the V records; findings in the
> [register](../../LIMITS.md).

15 December 2026 · RV-PK-SOUND · claude-opus-5-5 Medium · Archbox · role review (Template R). Editor pins verified as
commits: EffectCraft 212e73e0a0af, FilmCraft 9a5b06ca4b9f (PhotoCraft f488dbacd4bb not used: outside audio scope).
X = w5/PK-SOUND/PK-SOUND-final.md bd81c35f6d03a930772949a3092a0a686ff8cbedd3afa4ded2939651f8b52326 (written by Astra).
PACKETS.md 0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445. Inputs from cur/, digests matching
cur.MANIFEST.sha256: R32c-sound-r3-replay.md 08b645d47f1e5c1aef85c4003e6f66f66efea6316a73270ed4a669e743db017a,
D32-sound-r3.md 42a002bac07f9eebd1d27bb15893c45ef50bff82650e43c6a518e83065907728,
R31b-text-sound-r2-recheck.md d008049cf22652c233b3946a88e6c27c6fa5a14dbfeeae6e1216b03480e158fd,
D13b-runtime-permissions-r3.md 8285c21ab21da63a8ce3e37f1ed4c9a83099b54fcb71d8734359c0f6c37ea85b,
D36a-soundcraft.md 3419f68c74cbea6db13097dd778d6f546193f084ed4ff1729d895cb54e1d5e1c,
cases.tsv 2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23. A9-1-live-audio-kinds.md
(6dedee5b…) was not opened beyond X's quote. Source reading and arithmetic only; nothing built or run.

Milestones: RV-PK-SOUND-m1-citations.md, -m2-numbers.md, -m3-replay.md, -m4-breaks.md, -m5-simplicity.md.

## Findings, deciding first

1. **The reset anchor is undefined, and native FC already breaks cross-start parity (observed).** X demands identical
   indexed bytes in Program and writers and full-history reconstruction "from the same reset anchor" (X:77–78, :104).
   FC reuses mixer state only when `next_out == start` and otherwise warms fresh state with pre-roll capped at 3 s
   (plugins-filmcraft/crates/render/src/mixer.rs:932, :951, :505–507, :64). A mid-sequence export and continuous
   Program differ before any host EQ. Read literally, a seek to 50:00 needs 144,000,000 frames of history
   (arithmetic) and is refused. Minimum fix: anchor = span start − fixed H for every consumer; parity only per
   (anchor, span).
2. **Both editors already ship gain and parametric EQ (observed).** FC `amplify` and `parametric_eq` with Mix-strip
   inserts (plugins-filmcraft/crates/render/src/audio_fx.rs:41, :79–81, :149–151; mixer.rs:381–387); EC
   `ec.audio.parametriceq` (plugins-effectcraft/crates/effects/src/audio_fx.rs:151). A typed Change that inserts the
   native effect earns the same case credit (PR080 component, count 1) with no audio-path patch.
3. **Numbers and citations hold.** 20 of 41 citations opened (count): 17 exact, 1 exact but incomplete, 2 moved,
   0 wrong. Every number recomputes (0 errors). Case set: 300 distinct, 21 sound ids, 1 + 4 + 16 = 21 (counts).
4. **Unstated no-plugin regressions (observed source, inferred effect).** FC export mixes at the delivery rate
   (plugins-filmcraft/crates/export/src/audio_out.rs:65–67); EC Program mixes at Preview Sample Rate
   (plugins-effectcraft/crates/ui-egui/src/audio.rs:261), not `ProjectSettings.audio_sample_rate`
   (plugins-effectcraft/crates/project/src/settings.rs:217). X's canonical rate changes both unless gated on a placement.
5. **Undefined outcomes.** 5.1 FC master with a stereo insert (B3); saved EQ invalid after a rate change, before
   bypass (B4); author gain bounds missing (B5).

Break attempts (count): 8; same 1, refused 1, wrong 6. R32c replay (count): 12 items; closed 6, closed in words only 4,
open 2 (patch re-estimate; recipe counts kept beside the offer).

## Verdict per section of X

| X section | Verdict | Exact change or missing evidence |
|---|---|---|
| M1 Vote to narrow | Revise | Add host-owned control ranges (proposal: gain ≤ +12 dB, EQ ±18 dB, Q 0.1–10, 20 Hz–0.45r). Refuse bind on any non-stereo master. Name the Program behaviour of an inert, unbypassed node (proposal: aligned dry, labelled; export refuses). |
| M1 Case counts | Accept | Recomputed exactly. |
| M2 Observed paths | Revise | Add FC AAC and MP3 writers (plugins-filmcraft/crates/export/src/run.rs:148–149, aac_out.rs:86, mp3_out.rs:32) and EC's project rate field. |
| M2 Proposed patch | Block | Define reset anchors as a function of the span; claim parity only per (anchor, span); gate the canonical route on a placement existing; give patch count, sizes and order (R32c:213). |
| M2 Export exclusivity | Revise | Remove for host-only nodes, or justify with a contention case; it came from guest compute (D32 r3:99–104). |
| M2 Device owners | Revise | Keep only if Live 13 ms onset survives the vote; state that revoke mutes for level safety (B6). |
| M2 Fixture | Revise | State linear 0.5, not −6 dB. Add a same-anchor and a different-anchor pair, AAC/MP3, 5.1 refusal and a no-plugin byte-identity check per writer. |
| M3 Deferrals | Accept | Audition, live guests and sync are deferred with reopening evidence; numbers recompute. |
| M4 Limits | Accept | All cells recompute. Mark that the 44.1k and 96k ring columns only show why the live profile cannot be inherited. |
| Vote sheet | Revise | Add the native-insert option and the anchor decision (below). |

## Three required changes

1. Put "native insert via typed Change" beside "new host graph" as the launch choice, with patch counts for each.
2. Define the reset anchor once (span start − H for all consumers) and restate the parity claim per (anchor, span).
3. Gate every canonical-route change on a placement existing, and add no-plugin byte-identity fixtures for FC
   WAV/AIFF/FLAC, AAC, MP3 and movie, and EC movie, Opus and audio file.

## Ready for a two-lead vote

Not yet. The launch row and the feed row cannot be voted until change 1 gives both options a patch count and change 2
defines the anchor. M3 and M4 rows are ready now.

## Vote sheet

| Decision | Choose | Alternative | Installed editor must settle |
|---|---|---|---|
| Launch route | Typed Change inserting native gain/EQ | X's new host graph node and sealed feed; or no sound in release 1 | Native insert fits FC Mix strip and an EC comp-level slot |
| Reset anchor | Span start − fixed H, same for all consumers | Sequence-start anchor with full history | H that hides native warm-up audibly |
| Parity claim | Bitwise per (anchor, span) | Bitwise for any matching span | Same-anchor bytes across Program and each writer |
| Rate | Unchanged native rates when no placement | Canonical rate for everyone | No-plugin byte identity per writer |
| Export during play | Native behaviour | Exclusive after Stop | Contention with host-only DSP |
| Control ranges | Host-owned bounds | Author-declared bounds | Loudness at device with max settings |
| Non-stereo master | Refuse bind | Layout-aware node | — |
| Audition, live guests, sync | Defer (as X) | Ship | As X's M3 |

## Not verified

No device latency, PCM equality or contention. Whether EC has a comp-level master insert, and whether native playback
runs during export today, were not checked. A9-1 was not read beyond X's citation. plugins-home RULES, STATUS and
NEXT-WORK at 1ac31f9 were not read. Owner of next change: PK-SOUND author, with FC and EC audio owners for change 3.
