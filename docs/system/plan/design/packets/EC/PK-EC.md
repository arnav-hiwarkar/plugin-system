# PK-EC · Independent review of D06 r3, the EffectCraft adapter

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-EC, file written 08:52 UTC, sha256 of the
> original `00e09fa71f5614bf…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 09:02 THREAD PK-EC STOPPED after RV2 · residual for the leads: D06 r4 not vote-ready on 4 text
> fixes, no new mechanism: (1) source line per exit row in §3; (2) with a kit placement refuse Skip Existing at queue
> time, sequences publish only into a new empty directory; (3) refuse storage overflow at queue time; (4) depth
> fixture counts the shared nest counter from 0; integer fixture with wide margins (RV2 m2). Open: FC/PC Skip Existing
> analogue; XAE owner merges case-block lookup; public S1 owner. **Delivered, not accepted.** Votes are in the V
> records; findings in the [register](../../LIMITS.md).

15 December 2026 · packet PK-EC (Template R) · Opus 5.5, medium effort · review role · pins plugins-effectcraft
212e73e0a0af, plugins-filmcraft 9a5b06ca4b9f, plugins-photocraft f488dbacd4bb, plugins-home 1ee6f19 for cases.tsv.
Inputs (SHA-256 prefix): D06-effectcraft-r3.md 76855fdef761 (w5/D06r3; not in cur), R06b-d06r2-recheck.md
6299db0cd61a, R47-output-routes-review.md d620a8565461, D47-output-routes.md a597d5d082a7, cases.tsv 2b9705b1b5a2,
D04-contract.md 4e20d1182b48, D04-contract-r3.md 52645a8eb2d5, XAE.tsv 4aa570a4723f, SINK1.tsv and R11 from cur.
Source reading and arithmetic only; nothing built or run.

Milestones: PK-EC-m1-citations.md, -m2-numbers.md, -m3-replay.md, -m4-breaks.md, -m5-simplicity.md (same folder).

## Deciding finding

D06 r3 is accurate (95 sampled citations: 88 exact, 5 moved, 2 wrong in role, 0 wrong; no arithmetic error), but it
never says where each route's irreversible step is or what the host re-reads there. Patch G guards one function,
plugins-effectcraft/crates/engine/src/output_guard.rs:906, that 20 call sites in 13 files reach (count). Queue export,
autosave, Watch status, viewer, clipboard and devices do not. N5 binds to `Out::finish`
(plugins-effectcraft/crates/export/src/out.rs:38), after `File::create` has already truncated the target at :26.
This is R47's finding, and it holds for EffectCraft.

**Strongest counterexample (M4 B1).** `out.mov` exists. A queued render with guest C starts; out.rs:26 truncates it.
The user revokes C at frame 40. A patch faithful to the N5 anchor refuses at `finish`, but yesterday's file is gone.
D06 §6 promises "old set intact".

## R47 reconciliation

| R47 point | EffectCraft at the pin | Close by |
|---|---|---|
| `Out::finish` too late for files | Agreed. Create truncates at out.rs:26; bytes leave through `Write` at :55-60; `finish` is the exit only for the in-memory sink (:45-49) | N5: `create` writes a private temp beside the target; `finish` = flush, epoch re-read, rename. Re-anchor N5 and D47 EC row (S23–27, 68) to out.rs:19-29 and :38 together |
| Per-file web sink | `Sink` is called from render threads per file (out.rs:8-10); frames publish one by one | Kit placements do not run in the web app in release 1 (removes 11 rows) |
| Async, thread, callback exits | `export_async` at render_queue.rs:497 crosses awaits; audio device at ui-egui/src/app/playback.rs:73 | One revocation epoch per item or session, re-read just before rename, enqueue, postMessage or device submit. Guest audio stays withheld (§14), so devices need no guest rule now |
| H patches are visible changes | N1–N5, A, B all change no-plugin behaviour (R47 §6 lists EC a, b, c) | Rename "plain hardening" to "behaviour change"; one no-plugin regression fixture and a release note each |
| Native fallbacks outside the guarantee | sample.rs:128 returns zero; no D06 patch owns it (M4 B5) | Add to patch B: error, not zero, when the sampled stack holds a kit placement |

## Verdict per section

| § | Verdict | Exact change or what is missing |
|---|---|---|
| 0 Scope | accept | — |
| 1 Corrections | accept | — |
| 2 Entry and removal | accept | — |
| 3 Output index | revise | Re-anchor S9 (frames.rs:2195 is a disk put), S15 (scene_detect.rs:41/:54), S28 (export/src/lib.rs:388), S58 (watch_folder.rs:57-74). Add an "exit" column: the irreversible line per row |
| 4 Peer stages | revise | Replace "chain of 30" with: depth 9 gives a named refusal and no publish; returning `None` fails (B4) |
| 5 Signal | revise | Drop the author opt-out and "exactly once"; host quantises after every 8/16 bpc step as pipeline.rs:966 does (B3). Re-anchor raster/src/lib.rs:41 → :34-54 |
| 6 Settlement | revise | Name the revocation epoch and where it is re-read per exit kind (rename, sink call, enqueue). Fixture B8 |
| 7 Identity and edits | accept | — |
| 8 Recovery and cutover | accept for design; owner hold | Re-anchor file.rs:62 → :65-66. Public S1 still needs the owner (R06b, D06 §13 O) |
| 9 GPU | block (unchanged) | Measurements on an installed editor; CPU only until then |
| 10 Patches | revise | G = a list of exits, not output_guard.rs:906 alone. N5 at out.rs:19-29 and :38. B also covers sample.rs:128. Rename H to behaviour change |
| 11 Probes | revise | Add a no-plugin regression fixture per N1–N5, A, B (R47 §6) |
| 12 Coverage | revise | XAE grades 5 ids two ways (AE029, AE035, AE048, AE077, AE094); D06 shows AE029 as R by case and N by rank. One row per id, then recount 7/17/76 |
| 13 Disposition | accept | — |
| 14 Contract r3 | revise | Move to the r3 vote record; the chapter governs under D04 r2 only |

Counts (count): accept 6, revise 8, block 1. M3: of R06b's 3 required changes, 0 fully closed, 1 closed except the
owner, 2 in words only. M4: 8 attempts, wrong 4, refused 2, refused in words 1, same 1.

## Three required changes

1. **Bind at the real exit.** Add an exit column to §3 and make G a list of those exits. Move N5 to create plus
   finish (temp, epoch re-read, rename). Name one revocation epoch and re-read it at each irreversible step.
2. **Remove, don't add.** Drop the integer-finish opt-out and "exactly once"; keep kit placements out of the web app
   in release 1; move §14 to the vote record. Give the depth fixture an expected refusal.
3. **Own every native fallback and label behaviour changes.** Extend B to sample.rs:128. Call N1–N5, A, B behaviour
   changes with no-plugin regressions. Fix XAE's 5 double-graded ids before the coverage counts are quoted.

**Ready for a two-lead vote:** not yet. Ready after change 1 (wording plus re-anchors, no new mechanism beyond
R47's epoch). Changes 2 and 3 are small and can be voted with it.

## Vote sheet

| Decision | Chosen | Alternative | Only an installed-editor run settles |
|---|---|---|---|
| Where N5 checks | temp at create, epoch re-read and rename at finish | check at finish only (as anchored) | temp-file disk headroom and rename cost on large movies |
| What G covers | explicit exit list from §3 | one guard function | whether any writer was missed (a fault-probe run of all 96 rows) |
| Revocation mechanism | one epoch re-read before each irreversible step | scoped Checked token only | latency between revoke and refusal on a long queue |
| Integer finish | host quantises every 8/16 bpc step, no opt-out | per-placement finish with author opt-out | none; idempotence follows from source |
| Web app | kit placements Missing in release 1 | per-route browser refusals | — |
| sampleImage on a failed guest | error, layer Failed | zero sample (today) | how many existing projects show new errors |
| Peer depth | named refusal at depth 9 | silent `None` (today) | — |
| H patches | labelled behaviour changes, each with a no-plugin regression | "plain hardening" | user-visible fallout on real media (missing PTS, failed renders) |
| §14 | move to r3 vote record | keep conditional rows in D06 | — |
| XAE grading | one status per id | two halves graded separately | — |
| Public S1 | owner decides (unchanged) | — | whether healthy legacy users see any change |

## Not verified

The other 95 citations; R46's peer ceiling 21; FilmCraft and PhotoCraft analogues of B1; any cost or timing.
Observed: citations, counts and source lines above. Inferred: quantise idempotence, B1–B8 outcomes. Proposed:
every fix. Owner of next change: D06 author (Astra) for §3, §5, §6, §10; XAE author for the double grades.
Affected release: S1 (G, N5, B) and the first private preview.
