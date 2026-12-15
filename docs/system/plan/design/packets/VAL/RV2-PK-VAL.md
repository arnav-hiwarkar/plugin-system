# RV2-PK-VAL · Second review of PK-VAL-r2 (validity and output routes, closing set)

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV2-PK-VAL, file written 09:04 UTC, sha256 of
> the original `c68ef004c10a8c0b…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 09:05 RV2-PK-VAL · w5/RV2-PK-VAL/RV2-PK-VAL-final.md · c68ef004c10a8c0b · THREAD
> STOPPED. 9 of 11 vote lines ready. Exact residual (text only): (1) gate FC web output at host.rs:182–202 once per
> item (fs.rs:377 only records the path; Saves::flush re-reads and sends unchecked); (2) tag each audio block with the
> epoch read before its final check, never re-read at queue; (3) name proxies.rs:883 ingest transcode beside :761; (4)
> say how CLI render learns of a revoke in another process, or disable affected CLI output. **Delivered, not
> accepted.** Votes are in the V records; findings in the [register](../../LIMITS.md).

2026-12-15 · RV2-PK-VAL · claude-opus-5-5 Medium · Archbox · role review · reduced Template R.
Editor pins: EffectCraft 212e73e0a0af, FilmCraft 9a5b06ca4b9f, PhotoCraft f488dbacd4bb (HEADs equal the pins).
Under review: X = w5/PK-VAL-r2/PK-VAL-r2-final.md, sha256 9fe69cf1ac9b7bad982c9673c0da52181cbfd78272f41661695cce388845677e.
Inputs relied on (sha256; cur/ files equal cur.MANIFEST.sha256):
PACKETS.md 0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445 ·
SINK1.tsv 0beb0cc3c2e1fa00bdd3597d6c6e073e3394f276780e0f30027e08a8a2bbce23 ·
cases.tsv 2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23 (300 ids loaded as a set) ·
D47-output-routes.md a597d5d082a778992228acc46ad7a7dbbe66cf4a533a61d4656829305a41a080 ·
w5/PK-VAL/PK-VAL-final.md 1e734bea7c1c0a83dfea1bc8d5860e986f88d5ebabf0ae74a109a6dec3172c90 ·
w5/RV-PK-VAL/RV-PK-VAL-final.md d7d5c32fb58c142765e0876aa1e259ec02d97119b7b3a8ef56f274a6020ef7e3.
Source reading and arithmetic only; nothing built or run. Milestones: RV2-PK-VAL-m1 … m4 in this folder.

## Findings in short

- **M1 citations.** 13 new or changed anchors opened: 13 exact, 0 moved, 0 wrong (count). Missed sibling:
  plugins-filmcraft/crates/engine/src/proxies.rs:883 (ingest transcode) is a second `reserve_unique_path` caller.
- **M2 numbers.** 12 claims, 5 new; 0 errors (count). 272 rows, 119 suspect, 43 replay rows all reproduce.
- **M3 replay.** 16 RV-PK-VAL items: 14 closed, 0 open, 2 closed in words only, one shared residual (ingest).
- **M4 breaks.** 4 attempts: same 1, refused 1, wrong 2 (count). Wrong: B9 web flush, B10 audio epoch tag.

## Strongest counterexample

B9. On FilmCraft web an affected export to `/out.mp4` passes X's guards at
plugins-filmcraft/apps/filmcraft-web/src/fs.rs:371 and :377. The hook only records the path
(plugins-filmcraft/apps/filmcraft-web/src/host.rs:168, :173–175). Bytes leave later in `Saves::flush`, which
re-reads memory by path (host.rs:190) and hands them to the page host (host.rs:202) with no check. Revoke before
frame end and the revoked bytes are delivered. SINK1 already lists this route (host.rs:182, covered_by none);
X preserves the ID but gates the wrong line. X:79's generic "reissue on dequeue" covers it only in words.

## Verdict per section

| X section | Verdict | Exact change |
|---|---|---|
| Opening (X:23–33) | accept | none |
| Which results qualify (X:35–54) | accept | none |
| Enforce at the exit (X:56–155) | revise | (a) S1 row: P gate at host.rs:182–202; queue WorkId plus leased bytes at :377, reissue per item before `host.files().write`; drop the separate hook guard. (b) X:87: "read the epoch with acquire before the final check and tag with it; never re-read at enqueue". (c) FC25 and X:320: name proxies.rs:883 beside :761 |
| Issue evidence (X:157–231) | accept | nit: state a cadence or I/O budget for the background full pass (X:215–216) |
| Native behavior (X:233–264) | accept | none |
| Paper replay (X:266–328) | revise | add rows B9 (web flush, expect F), B10 (producer held between check and enqueue, expect gap), ingest variant in B1 |
| RV-PK-VAL disposition (X:330–342) | accept with the ingest note | none beyond (c) |
| Vote sheet (X:344–358) | revise | Output row: add "revoke before web flush"; FC9/Output: name the CLI authority source (store generation under the store's file lock at rename, else affected CLI output disabled) |

## Residuals

1. Web hand-off gate on the wrong line (B9): host.rs:182–202. Owner: FilmCraft output owner; first release.
2. Audio epoch tag point unstated (B10). Owner: audio owner; first release. One sentence.
3. Ingest reservation caller unnamed (B12, M1-a). Owner: FilmCraft output owner. Text edit.
4. CLI revoke fixture tests an unused in-process hook (B11). Owner: PK-VAL author. Text edit.
All four are text edits with no new mechanism, author lines or permissions (count 0).

Not verified: runtime behavior, whether `Saves::flush` runs on every frame, CLI and GUI sharing one store,
cost of background revalidation, and SINK1 coverage beyond the sites opened.

**Residual for the leads:** not yet ready for vote as a whole. Nine of eleven vote lines are ready now (timed media,
history, models, adoption, reuse, recovery, rollout, reserved handles, source). Output and GPU/audio need
residuals 1 and 2: gate FilmCraft web output at host.rs:182–202 per item, and tag audio blocks with the epoch read
before the final check. Owner of the next change: PK-VAL author (Astra); affected release: first release.
