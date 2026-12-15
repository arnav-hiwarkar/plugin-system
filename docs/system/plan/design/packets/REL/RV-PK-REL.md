# RV-PK-REL · Independent review of the release plan revision 2

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV-PK-REL, file written 09:02 UTC, sha256 of the
> original `91fe6a215c334687…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 09:11 done RV2-PK-REL · w5/RV2-PK-REL/RV2-PK-REL-final.md · f421059c408c8cbb · RV-PK-REL's 12
> items closed; graph recomputed (74/115/0 cycles); but r2 ignores PK-P0-EC split and D06 r4 residuals, and pulls r4's
> whole-directory switch into P0. Breaks 3 wrong: Skip Existing N1, storage overflow N2, sequence into a non-empty
> folder N4. **Delivered, not accepted.** Votes are in the V records; findings in the [register](../../LIMITS.md).

2026-12-15 · RV-PK-REL · Opus 5.5 Medium · host Mac · Template R review of PK-REL (writer Astra).
Pins EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb. Source reading and arithmetic only; nothing built or run.

Inputs relied on (SHA-256, all match `cur.MANIFEST.sha256`; D06 r3 also identical in `w5/D06r3/`):

```
0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445  pk/PACKETS.md
b5cd78a9e84be6a9dbbe511cdb0d46257c37c7590c1fa8e010816fcd85029110  D11-release-plan.md
bcbf82a0d6d887902f5c77c48f8089871183d17c19dcf70f4af39097a27c353f  R11-release-review.md
a597d5d082a778992228acc46ad7a7dbbe66cf4a533a61d4656829305a41a080  D47-output-routes.md
d620a85654610ed55db652fe91963fda2052d5b5e863aedc9a628d0a64712ce8  R47-output-routes-review.md
17d3f4b42a5cd7e4af88d57ab48aba522c8381fdaaa4f214fe3c28887b6b407d  D07-filmcraft-r3.md
d5cf1d9bdda158334d12705b22eb39024b423a58d3eb0e49b03fdc4af8be1d1a  R07c-d07r3-recheck.md
6d5c00e90fc853542dfaefb6095253504b4d468d789524350ff3fcc1fb25c281  D08-photocraft-r3.md
6dc28da17f5e287cfc708d2bdac199853caaa1545132785852bb729ae652e3bc  R08c-d08r3-recheck.md
76855fdef7616c846e41e4afc321a3e70229b92ddd96a35461c0b83288f35dad  D06-effectcraft-r3.md
6299db0cd61a86f7e6c6721cfbfc8c574c143b3b8d36d47fae2e254d9248b147  R06b-d06r2-recheck.md
43899f985c5812d5fcc720ff82eb8ab9c47c1a8ea6cc53790dd5cc1f7e39f743  OD1-owner-decisions.md
27fe25958d8d7dacc42e79226fc29427a2d4d4ab15d2a28497634abfcecfc892  OD2-decision-sheet-check.md
2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23  cases.tsv
```

Under review: `w5/PK-REL/PK-REL-final.md` and m1–m5. Milestones are verbatim sections of the final.
Cited as F:<line>.
Case ids loaded as a set from cases.tsv: 300 distinct (count). No case status changes here.
Milestones: RV-PK-REL-m1-Citations.md, -m2-Numbers.md, -m3-Replay.md, -m4-Breaks.md, -m5-Simplicity.md.
Scratch for replay: table.tsv (F's patch table) and graph.py (wave and cycle recomputation).

## Findings in one place

- **Arithmetic is sound.** 20 of 20 numeric claims reproduce (count): 93 patches, phase counts, all 93 waves,
  34 cumulative, acyclic, no later-phase need, 120 families, 280 keys, 1200/2800 assertions, 35 owner decisions.
- **Citations mostly exact.** 32 opened, 26 exact, 3 moved by 2–5 lines, 1 wrong step, 1 inflated count (count).
  The wrong step matters: FC W15's guard is placed at the screenshot file write, after the capture (M4 B6).
- **R11 replay.** 23 items: 13 closed, 6 closed in words only, 4 open (count). Open: unlike-host exercise before
  shared freezes, engineer-week critical path, fourth-host reuse, slip tripwires.
- **Breaks.** 8 attempts: 1 same, 2 refused, 4 wrong, 1 same-or-wrong (count). Deciding finding: B2. F:272 sets
  rename and device-submit revoke negatives as a P1 gate, but P1 has no writer or delivery (F:333), so the test is
  vacuous and nothing re-lists it at P3 or P5. Strongest counterexample: a preview-only epoch check passes P1 and
  ships unchanged into EC.P2w and FC.P7 durable writes.
- **Simplicity.** Author side adds nothing (accept). Plan side grew 78 → 93 patches (count). Strict P4 barrier adds
  5 waves to EC and FC delivery (arithmetic). P7–P9 (19 patches, 8 waves) are optional and can leave this plan.

## Verdict per section

|F section|Verdict|Exact change or what is missing|
|---|---|---|
|Inventory and ownership (F:28–148)|revise|Add PC.Recovery to PC.P needs (B1). State D06 r3 is unreviewed (R06b covers r2). Add a collision line for EC.G, FC.C, FC.G, PC.C, PC.G, PC.Recovery, SL.3a|
|Hardening without guest code (F:150–231)|revise|W15: capture check at plugins-filmcraft/crates/automation/src/server.rs:456 plus a reply check; :205 is publication (R07c:57). Replace "all 11 write_file_new callers" by the 3 production callers and their tests (M1 s6). Define an X2a "cell"|
|Sequence and critical path (F:233–323)|revise|Move "revoke between staging and rename" to EC.P2w and FC.P7 exits (P3) and "device submit" to EC.P5, FC.P8 and PC.W exits (P5). Name PK-VAL's checked-type closing set as K.06's entry input. Add the unlike-host row from R11:415–427 with host, fixture and fail rule|
|Author capabilities by exit (F:325–346)|accept|—|
|Owner decisions and holds (F:348–376)|accept|Note OD2:10 puts OD-5 at "Now"; F's "ahead of P1 evidence" is compatible if X1a booking waits on it|
|Vote sheet (F:377–391)|revise|Mark Runtime (OD-5), PC default (OD-31) and Public scope (OD-7, OD-12, OD-19) as owner-gated; leads vote only their pass rules. Add rows for the P4 lane and for removing P7–P9|

## Three required changes

1. **Make every gate testable where it sits.** Per-writer revoke negatives at P3 and P5 instead of P1 (B2); W15
   capture site (B6); PC.Recovery → PC.P edge (B1). Each is a text or one-edge change, no new mechanism.
2. **Separate owner questions from lead votes** in the vote sheet (B3), and add the two removal rows below.
3. **Close R11 change 3d.** Put the unlike-host bind/refusal exercise in P2 as a row with an owner, the AniCraft
   fixture from R11:417–421, and its fail rules (app-name branch in the kit, dummy raster demand, changed digest).

**Ready for a two-lead vote: not as written.** Ready after changes 1 and 2, which are edits to F's text. Change 3 can
be voted as an open row. Nothing here is an execution or performance claim.

## Vote sheet

|Decision|Choose|Alternative|Only an installed-editor run settles|
|---|---|---|---|
|Accept F's arithmetic and phase graph as the design baseline|accept, with the PC.Recovery edge|rebuild again|none (paper check)|
|Where per-writer revoke negatives sit|at the phase whose writer lands (P3, P5)|keep in P1 K.06|revoke after staging, before rename, on a real EC and FC save|
|W15 guard site|capture at server.rs:456 and again before reply|file write at control.rs:205|capture of a plugin-affected FC view refused before bytes leave|
|PC P4 barrier|PC lane beside P5; P6 waits on all three|strict P4 barrier before EC/FC delivery|none for order; PC.A–PC.L effort in weeks|
|P7–P9 in this plan|remove to a backlog (19 patches, 8 waves)|keep as optional phases|none|
|Runtime row|owner OD-5 decides; leads vote X1a pass rule|leads choose interpreter|X1a trap, identity, latency and peak on signed EC|
|Unlike-host exercise|P2 row with AniCraft fixture before wire freeze|P2 clause only|bind and refusal on a real fourth host|
|Engineer-week critical path|re-estimate after P0 red records, as F says|price now from sizes|first red records' actual effort|

Remaining uncertainty: D06 r3 has no independent review; the 120-family census is a floor (R08c:93); OD-9 must
authorize installed runs before any P0 evidence exists.
