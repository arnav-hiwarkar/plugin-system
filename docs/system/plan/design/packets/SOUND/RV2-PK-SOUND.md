# RV2-PK-SOUND · Second review of host gain and EQ (PK-SOUND-r2)

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV2-PK-SOUND, file written 09:05 UTC, sha256 of
> the original `15209a5a7baa28d1…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 09:05 RV2-PK-SOUND · w5/RV2-PK-SOUND/RV2-PK-SOUND-final.md · 15209a5a7baa28d1 · THREAD
> STOPPED. Residual: correct PK-SOUND-r2:66–67 (EC precomp layer carries the whole inner mix and its effects run on
> it, render/src/audio.rs:252–259,293–313, so native EQ reaches the full mix when the output comp has one audible
> precomp layer; refuse otherwise) and reword :130–131 (forbid only state carried between calls; EC re-renders up to
> 30 s history). Then ready. Patch counts native 3 vs graph 7 confirmed; FC already refuses a 6th master insert
> (mixer.rs:865–866); native EQ works on FC 5.1 master, graph re **Delivered, not accepted.** Votes are in the V
> records; findings in the [register](../../LIMITS.md).

15 December 2026 · RV2-PK-SOUND · claude-opus-5-5 Medium · Archbox · role review (reduced Template R). Editor pins
verified as commits: EffectCraft 212e73e0a0af, FilmCraft 9a5b06ca4b9f (PhotoCraft f488dbacd4bb outside audio scope).
X = w5/PK-SOUND-r2/PK-SOUND-r2-final.md cb008e8480c5ee9a7a60123c163d365e0a2babca6cc626b6a6901b9f7893f259 (Astra).
Previous review RV-PK-SOUND-final.md 61a5c1db812b86770d1ac4524f8c0298a4657967e3ab318baac66be193b7ea96.
PACKETS.md 0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445. From cur/, matching cur.MANIFEST.sha256:
cases.tsv 2b9705b1…, D32-sound-r3.md 42a002ba…, D13b-runtime-permissions-r3.md 8285c21a…, R32c-sound-r3-replay.md
08b645d4…. Source reading and arithmetic only; nothing built or run.

Milestones: RV2-PK-SOUND-m1-citations.md, -m2-numbers.md, -m3-replay.md, -m4-breaks.md.

## Findings, deciding first

1. **X's case against the native route in EffectCraft is overstated (observed).** X:66–67 says EC has no final slot
   and a layer EQ misses the second speaker. A precomp layer carries the inner comp's full mix and its layer effects
   run on it (plugins-effectcraft/crates/render/src/audio.rs:252–259, :293–313). Native EQ covers every speaker
   when the output comp has one audible precomp layer; refuse otherwise (B9).
2. **FC already refuses a full master (observed).** plugins-filmcraft/crates/engine/src/mixer.rs:865–866. N2 shrinks.
   Route the Change through that command; the render path silently drops slot 6+ (render/src/mixer.rs:392).
3. **X:130–131 conflicts with EC pre-roll (observed source, inferred effect).** EC re-renders up to 30 s of
   pre-roll on every call (render/src/audio.rs:43, :300–313); a 1 s delay at feedback 0.5 needs 10 s (arithmetic).
   Forbidding it changes upstream sound; allowing it breaks "the only reset anchor" wording (B10).
4. **Native covers FC 5.1 where the graph refuses (observed).** Master DSP is built at strip width
   (render/src/mixer.rs:567–569) (B12).
5. **Citations and numbers hold.** 14 new or changed citations opened: 14 exact (count). 21 number groups, 0 errors.
   Patch counts 3 versus 7 (3 M + 4 L) recompute; with findings 1–2, native is 3 small-to-medium patches.

Required changes replay (count): 3; closed 3, open 0, words only 0. Breaks (count): 4; wrong 2, refused 1, split 1.

## Verdict per section of X

| X section | Verdict | Exact change |
|---|---|---|
| M1 narrowing, limits, permissions | Accept | Say keys suffice for automation bounds with host dB interpolation (B11) |
| M1 launch choice (X:61–77) | Revise | Replace X:66–67 with "EC native = the single audible precomp layer, else refuse"; N2 reuses mixer.addInsert; note native keeps 5.1 |
| M2 observed paths and routing gate | Accept | — |
| M2 reset and comparison | Revise | X:130–131: forbid only state carried between calls; keep each editor's stateless per-call pre-roll; add EC delay to the X:171 fixture |
| M2 device owners, fixture table | Accept | — |
| M3 deferrals | Accept | — |
| M4 qualification arithmetic | Accept | — |
| Review replay | Accept | — |
| Vote sheet | Revise | Launch row: native 3 (2 M, 1 S/M) with layout refusal and 5.1 support, versus graph 7 (3 M, 4 L) with stereo-only |

## Residuals for the leads

- Launch route is a genuine choice, now tilted further to native: fewer, smaller patches, no audio-path change,
  5.1 works; cost is a layout refusal in EC and no shared final-pair guarantee across editors.
- If graph is chosen, X:130–131 must be reworded first (finding 3).

ready for vote, after the one-line X:130–131 rewording and the X:66–67 premise correction; the launch row is the
leads' decision.

## Not verified

No installed run, PCM, latency or undo path. Whether a typed Change can add a layer effect in EC with undo today
was not checked. A9-1 not opened. plugins-home at 1ac31f9 not read. Owner of next change: PK-SOUND author for
both rewordings; FC and EC audio owners for N2 and N3 if native is chosen.
