# RV2-PK-REL · Second review of the release plan revision 2

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV2-PK-REL, file written 09:09 UTC, sha256 of
> the original `f421059c408c8cbb…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 09:11 done RV2-PK-REL · w5/RV2-PK-REL/RV2-PK-REL-final.md · f421059c408c8cbb ·
> RV-PK-REL's 12 items closed; graph recomputed (74/115/0 cycles); but r2 ignores PK-P0-EC split and D06 r4 residuals,
> and pulls r4's whole-directory switch into P0. Breaks 3 wrong: Skip Existing N1, storage overflow N2, sequence into
> a non-empty folder N4. **Delivered, not accepted.** Votes are in the V records; findings in the
> [register](../../LIMITS.md).

2026-12-15 · RV2-PK-REL · Opus 5.5 Medium · host Mac · second Template R pass on w5/PK-REL-r2 (writer Astra),
revising w5/PK-REL. Previous review w5/RV-PK-REL. Pins EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb.
Source reading and arithmetic only; nothing built or run. Scope by dispatch: replay plus four new breaks, and a
check against PK-P0-EC and RV2-PK-EC. Cited as R2:<line> = PK-REL-r2-final.md.

Inputs relied on (SHA-256; cur files match cur.MANIFEST.sha256):

```
0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445  pk/PACKETS.md
d964ddd30fa76886265b65356dd8e5373894ffe4aeb982e4997317ae7c0bc9b1  w5/PK-REL-r2/PK-REL-r2-final.md
50f32c4125f0a629f3b65ac63fdcfd87877d75865f6095dd2f9034420d558045  w5/PK-REL-r2/PK-REL-r2-m6-Replay.md
91fe6a215c334687437f1a14e6cf7fca6800eb2278d0d9c8d1008e987c520070  w5/RV-PK-REL/RV-PK-REL-final.md
ff46689784c8d5f82571a32b0b4faaee56a0a494170db2d3009fecee4a808dbc  w5/PK-P0-EC/PK-P0-EC-final.md
0e20342dbe2719a2eec6547ba65b5666f8ab6609dd6402c2ec6132d8734b78ce  w5/RV2-PK-EC/RV2-PK-EC-final.md
2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23  cur/cases.tsv
27fe25958d8d7dacc42e79226fc29427a2d4d4ab15d2a28497634abfcecfc892  cur/OD2-decision-sheet-check.md
d5cf1d9bdda158334d12705b22eb39024b423a58d3eb0e49b03fdc4af8be1d1a  cur/R07c-d07r3-recheck.md
```

Milestones: RV2-PK-REL-m1-Replay.md, -m2-Breaks.md, -m3-EC-split.md. Scratch: g.py, inv.md (graph recount).
Case ids loaded as a set: 300 distinct (count). No case status changes.

## Deciding finding

R2 closes every RV-PK-REL item: 12 of 12 closed, 0 open, 0 in words only (count). The graph reproduces exactly
(74 patches, 115 edges, 0 cycles, waves 3/8/11/14/16·21/19·22/24, count and arithmetic). But R2 predates PK-P0-EC
and RV2-PK-EC and imports D06 r4's set-level switch into P0 (R2:249–254), where no kit exists. Strongest
counterexample (m2 N1): a user with no plugins re-renders frames 1–100 with Skip Existing into `out/` that holds
1–50 (plugins-effectcraft/crates/export/src/lib.rs:388). Either Skip Existing silently stops working, or the
switch deletes 1–50 and reports success. Use Storage Overflow breaks the same way (N2; pipeline.rs:1043–1058).

## Break attempts (m2)

|N|Attempt|Outcome|Minimum fix|
|---|---|---|---|
|N1|P0 N5 switch plus Skip Existing, no plugins|wrong|P0 = PK-P0-EC N5a per-file temp plus rename at pipeline.rs:1006; set switch and Skip Existing refusal only for kit items (G, EC.P5)|
|N2|P0 N5 switch plus Use Storage Overflow, no plugins|wrong|Same N5a; refuse overflow at admission for kit items only|
|N3|Revoke then regrant same digest while a P1 preview is queued|wrong at P1, refused at P5|"Reissue only if enqueue epoch equals current, else refuse 'grant changed since queued'"; add leg to K.07|
|N4|P5 sequence into a folder holding other files|wrong (EC), refused (FC, not offered)|Sequences publish only into a new empty directory; existing folder refused at admission for kit items|

Counts: 4 attempts, 3 wrong, 1 wrong-at-P1/refused-at-P5, 0 same. Every fix removes or narrows; none adds a mechanism.

## Verdict per changed section

|R2 section|Verdict|Exact change|
|---|---|---|
|Inventory and ownership (R2:41–154)|revise|Split EC H rows per m3 (N1a, N2a, N4a, N5a, A-h, B-h; N3a dropped or label); refusal halves into EC.G, strict PTS into EC.P4. Cite RV2-PK-EC at R2:57–58. Counts 21/74 or 20/73 if N3a dropped; waves unchanged|
|Hardening without guest code (R2:156–258)|revise|Replace R2:249–254 by N5a for P0; add ledger legs: B-h unknown native ID renders unchanged with named warning; N5a seeded-bytes, Skip Existing and overflow fixtures (m2 N1, N2). Move admission refusals and new-empty-directory rule to G|
|Sequence and critical path (R2:260–374)|revise|R2:301 add the enqueue-epoch condition (N3). R2:354 add "a sequence switch only creates a new empty directory" (N4)|
|Author capabilities (R2:376–394)|accept|Optional: P5 row names the two refused settings and the new-folder rule for plugin items|
|Owner decisions (R2:396–427)|accept|—|
|Review disposition and replay (R2:429–455)|accept|Confirmed 3 of 3 closed; 8-break replay consistent|
|Vote sheet (R2:457–475)|revise|Add the three rows below marked new|

## Three required changes

1. **Split EC P0 per PK-P0-EC.** No-plugin halves only at P0; the set switch, Skip Existing and overflow refusals,
   unknown-ID stop and strict PTS apply only to kit-tagged items (G, P4/P5). Text and row edits; no new edge.
2. **Carry RV2-PK-EC's queue-time refusals** into EC.G and the P5 exit: refuse Skip Existing and Use Storage Overflow
   at admission for kit items; sequences only into a new empty directory (K1, K2, m2 N4).
3. **Bind dequeue to the enqueue epoch** at P1 with a same-digest revoke/regrant leg in K.07 (m2 N3).

**Ready for a two-lead vote: not as written.** Exact residual: changes 1–3, all text edits to R2's inventory,
R2:249–254, R2:301 and R2:354; plus RV2-PK-EC's own residuals (§3 source lines, depth counter K3, fixture K4) which
belong to D06 r4, not R2. Owner, author and sequencing sections can be voted now.

## Vote sheet

|Decision|Choose|Alternative|Only an installed-editor run settles|
|---|---|---|---|
|R2 replay and graph as baseline|accept|rebuild|none (paper check)|
|new: EC P0 patch shape|no-plugin half at P0, refusal half in G or later|D06 r3/r4 patches whole at P0|no-plugin fallout on real projects|
|new: P0 N5 publication|per-file temp plus atomic rename, settings unchanged|r4 set switch at P0|rename over open targets; fsync cost; peak disk|
|new: Skip Existing, overflow, existing folder with kit items|refuse at admission, before enqueue|merge old frames or stage per overflow root|how many users hit the refusal|
|Queued work after revoke and regrant|refuse unless enqueue epoch is current|reissue from current grant|revoke/regrant timing under real queue load|
|N3a|drop or label only|protect edited lanes|whether users rely on re-create overwrite|
|Other R2 rows (runtime, authority, compatibility, FC delivery, PC default, saved result, public scope, P4 lane, P7–P9, unlike host, estimate)|as R2|as R2|as R2|

## Not verified

FC and PC analogues of the split (PK-P0-EC covers EC only). Whether "no skip" at R2:67 was meant as reading A or B
(both fail). The 83 unanchored EC S rows. Observed: pins, cited lines, counts. Inferred: all break outcomes.
Proposed: every fix. Owner of next change: PK-REL author (Astra) for changes 1–3; D06 r4 author for its residuals.
Affected release: P0 hardening, P1 preview, P5 EC delivery.
