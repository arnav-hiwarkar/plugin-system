# RV-PK-VAL · Review of PK-VAL-final (validity and output routes, closing set)

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV-PK-VAL, file written 08:58 UTC, sha256 of the
> original `d7d5c32fb58c1427…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 08:58 RV-PK-VAL · w5/RV-PK-VAL/RV-PK-VAL-final.md · d7d5c32fb58c1427 · Revise; 7 of 10 vote
> lines votable now (timed media, history, models, adoption, reuse, recovery, rollout). B2: FC web OPFS export passes
> guard at fs.rs:365 then writes unchecked at opfs.rs:98; B1 reserved handle truncated in place (output.rs:95–105). 3
> over-refusals have smaller fixes. Leads: refuse affected work on reserved handles and OPFS; smaller rules; witness
> signature, verified-content handle cache, encoding tag table. PK-VAL-r2 queued for next seat. **Delivered, not
> accepted.** Votes are in the V records; findings in the [register](../../LIMITS.md).

2026-12-15 · RV-PK-VAL · claude-opus-5-5 Medium · Archbox · role review · Template R.
Editor pins: EffectCraft 212e73e0a0af, FilmCraft 9a5b06ca4b9f, PhotoCraft f488dbacd4bb. HEADs matched the pins and
the three working trees were clean. Read with `git --no-lazy-fetch … show HEAD:<path>`.
Under review: X = w5/PK-VAL/PK-VAL-final.md, sha256 1e734bea7c1c0a83dfea1bc8d5860e986f88d5ebabf0ae74a109a6dec3172c90.
Inputs relied on (sha256, each equal to cur.MANIFEST.sha256):
PACKETS.md 0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445 ·
R47-output-routes-review.md d620a85654610ed55db652fe91963fda2052d5b5e863aedc9a628d0a64712ce8 ·
R40b-validity-r2-replay.md 5c431df34803226f80ad99e8efdc0e566cf4fd0a477805a6645e4489a66cee16 ·
D40-validity-rule-r2.md 0bcc05c1246992d562ab90c28a67f74367199dfe6857f0e54013f26c20fcee54 ·
SINK1.tsv 0beb0cc3c2e1fa00bdd3597d6c6e073e3394f276780e0f30027e08a8a2bbce23 ·
cases.tsv 2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23 (300 ids loaded as a set).
Source reading and arithmetic only; nothing built or run. Milestones: RV-PK-VAL-m1 … m5 in this folder.

## Findings in short

- **Citations (M1).** 29 of 45 opened (count): 27 exact, 2 moved by a few lines, 0 wrong. Two exact citations hide
  unguarded branches: FC caller-reserved export handle and FC web `/opfs/` write_file.
- **Numbers (M2).** 12 claims recomputed, 0 errors (count). One misreading of R47's H-bundle count, no effect.
- **Previous reviews (M3).** R47: 16 of 17 items closed, 1 in words only. R40b: 13 items, 0 open; 3 closed in words
  only (encoding, completion witness, executable binding); 2 closed by removal (portable reuse, latest-at-commit).
- **Breaks (M4).** 8 attempts: same 2, refused 4, wrong 2 (count). Wrong: B1, B2. Over-refusals with smaller
  fixes: B4 live reacquisition, B5 live audio, B6 display ban.
- **Simplicity (M5).** 0 author lines or permissions added (count). 12 owner concepts; 2 removable now.

## Strongest counterexample

B2. An affected export to `/opfs/x` on FilmCraft web passes the S1 guard at
plugins-filmcraft/apps/filmcraft-web/src/fs.rs:365. Line :367 enqueues `opfs::write`
(plugins-filmcraft/apps/filmcraft-web/src/opfs.rs:67–69) and :379 returns Ok. The user revokes. The queued write at
plugins-filmcraft/apps/filmcraft-web/src/opfs.rs:98 then writes the bytes with no check. X's own replay row R47 10
says to disable OPFS output, so X contradicts itself. B1 is the desktop twin:
plugins-filmcraft/crates/export/src/output.rs:95–105 truncates and rewrites a caller-reserved handle in place, where X's "private open, guarded rename" cannot apply.

## Verdict per section

| X section | Verdict | Exact change or what is missing |
|---|---|---|
| Opening decision (X:21–31) | accept | none |
| Which results qualify (X:33–52) | accept | Nit: cite craft_source.rs:2059–2060 for the fallback, not :2056 |
| Enforce at the exit (X:54–134) | revise | (a) S1 web row: "OPFS paths disabled for affected work; memory insert :371 and hook :377 guarded". (b) FC25: "caller-reserved `output_file` refused for affected work before frame 0". (c) Serialize only comparison plus rename; fsync before, directory fsync after. (d) Replace X:79 display ban with "readback APIs only in the output crate, CI-checked; other editor readback outside the guarantee". (e) Replace X:80–81 with an atomic epoch check in the fill callback, one buffer outside the guarantee. (f) Status carries an opaque work ID for K |
| Issue evidence only on completion (X:136–204) | revise | (a) X:182: reacquire on hint change, watcher, refresh, reopen, relink and export; background full revalidation with provisional status; no per-edit hash. (b) Give the completion witness one signature: minted only by the private producer after successful copy and correlation, consumed once, no public constructor. (c) Key the executable handle cache by verified root. (d) Cut X:196–204 to one line: "portable and upgrade reuse disabled; own review" |
| Native behavior before rollout (X:206–237) | accept | none; matches R47 §5–6 |
| Paper replay (X:239–293) | accept | Add rows for B1 and B2 (expected F) |
| Vote sheet (X:295–308) | revise | Change "GPU and audio" row to the (d) and (e) rules; add a row "Reserved handles and OPFS for affected work: refuse"; add the CLI `.await` revocation fixture to the Output row |

## Three required changes

1. **Close the two unguarded FC exits.** Refuse affected work on caller-reserved export handles
   (plugins-filmcraft/crates/export/src/output.rs:28–31, :95–105) and on web `/opfs/` paths
   (plugins-filmcraft/apps/filmcraft-web/src/fs.rs:366–367). Make the S1 row agree with replay R47 10.
   Fixture: revoke after the S1 check on `/opfs/x`; expect no OPFS bytes and an error, not Ok.
   Wrong implementation it rejects: a guard at fs.rs:365 that returns Ok before the queued write.
2. **Replace three over-refusals with smaller rules.** Live reacquisition only on change signals plus background
   revalidation (B4; 40 s per edit on 40 GB at an estimated 1 GB/s otherwise). Atomic epoch check in audio
   callbacks with one buffer outside the guarantee (B5; X already accepts submitted audio). Readback confined to
   the output crate instead of a display ban (B6; X:60 already excludes dishonest native code).
3. **Turn the three words-only R40b closures into checkable text.** A completion-witness signature like
   Checked's, a handle cache keyed by verified root, and the v1 tag table with golden vectors named as a
   contract-freeze deliverable with an owner (kit qualification owner) and release (first release).

**Ready for a two-lead vote: not yet as a whole.** Seven of ten vote lines are ready now: timed media, history,
models, adoption, reuse, recovery, rollout. Output, GPU and audio, and Source need changes 1 and 2, which are text
edits with no new mechanism. Owner of the next change: PK-VAL author (Astra); affected release: first release.

## Vote sheet

| Decision | Chosen | Alternative | Only an installed editor run can settle |
|---|---|---|---|
| Accept X's qualification rules (timed media, history, models, adoption) | accept as written | R40b's untimed exact-row witness | duplicate-PTS reorder on VideoToolbox; revoke during scrub |
| Reserved handles and web OPFS for affected work | refuse before work | private staging copied into the handle | revoke after S1 check on `/opfs/x`; proxy export with reserved handle |
| Commit serialization scope | comparison plus rename | whole write including fsync | revocation latency on a slow network volume |
| Live source reacquisition | on change signals, background revalidation | every live evaluation | edit latency on a 40 GB clip; equal-stamp rewrite detection time |
| Live audio | atomic epoch in callback, one buffer outside guarantee | host silence until a device protocol exists | late block after revocation at the shipped buffer size |
| Presentation readback | confined to output crate by CI | disable affected GPU display | none for the rule; CI edge check proves it |
| Portable and upgrade reuse | disabled, no process text in this vote | X:196–204 qualification process | restart recompute cost |
| H bundles | split, no-plugin fixtures first (as X) | land together as hardening | each no-plugin pair |

Not verified: runtime behavior, timing, buffer sizes (512 frames is an assumption), fsync cost, whether other
callers than proxies pass `output_file`, and SINK1 coverage beyond the sites opened.
