# RV2-PK-EC · Second Template R pass on D06 r4 (PK-EC-r2), the EffectCraft publication and refusal delta

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV2-PK-EC, file written 09:01 UTC, sha256 of the
> original `0e20342dbe2719a2…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 09:02 done RV2-PK-EC · w5/RV2-PK-EC/RV2-PK-EC-final.md · 0e20342dbe2719a2 · replay: 2 closed, 1
> in words only (exit column has verbs, no source line on 96 rows); new breaks 3 wrong: K2 Skip Existing
> (export/src/lib.rs:388) deletes old frames 1–50 and reports success; K3 native nest counter shared with precomps (10
> render, fixture expects 9th fail); K4 integer fixture 129 vs 128 can't discriminate. **Delivered, not accepted.**
> Votes are in the V records; findings in the [register](../../LIMITS.md).

15 December 2026 · RV2-PK-EC · Opus 5.5, medium effort · review · pins plugins-effectcraft 212e73e0a0af,
plugins-filmcraft 9a5b06ca4b9f, plugins-photocraft f488dbacd4bb. Inputs (SHA-256 prefix): pk/PACKETS.md
0407f4e1315b6408; w5/PK-EC-r2/PK-EC-r2-final.md 53821e381bd706f3, -XAE.tsv 70998983a8ff1a46, -m1-exits
d64645eb71c1a1b3, -vote-transfer 2e42d8b04915ba6b; w5/D06r3/D06-effectcraft-r3.md 76855fdef7616c84;
w5/PK-EC/PK-EC-final.md 00e09fa71f5614bf; w5/XAE/XAE.tsv 4aa570a4723f70d5; cur/cases.tsv 2b9705b1b5a2dbde;
cur/SINK1.tsv 0beb0cc3c2e1fa00 (all cur digests match cur.MANIFEST.sha256). Source reading and arithmetic only;
nothing built or run. Scope by dispatch: replay of PK-EC's three changes plus four new breaks (not eight).
Milestones: RV2-PK-EC-m1-replay.md, RV2-PK-EC-m2-breaks.md (same folder).

## Deciding finding

r4 closes PK-EC's substance: N5 now stages privately and publishes once, one revocation epoch is compared under
the revoke guard at each exit, all 96 EffectCraft routes (count) have a row, the 13 re-anchors (count) are exact,
and the XAE recount 7/17/76 reproduces from sets. What is left is fixture precision and two sequence settings
that r4 never names. Skip Existing (plugins-effectcraft/crates/export/src/lib.rs:388) under a whole-directory
switch silently deletes the skipped frames (K2), and both r4 depth and integer fixtures state numbers that the
pinned code contradicts (K3, K4).

**Strongest counterexample (K2).** `shot/` holds frames 1–50. Re-render 1–100 with Skip Existing and a kit
placement. 1–50 are filtered before render, staging holds 51–100, the item switch replaces `shot/`, success is
reported, and 1–50 are gone. Every r4 fixture passes.

## Replay of PK-EC's required changes

| PK-EC change | State | Residual |
|---|---|---|
| 1 Bind at the real exit | closed in words only | Exit column has verbs, 0 file:line in 96 rows (count); N5, epoch and re-anchors closed |
| 2 Remove, don't add | closed | Depth fixture counter disagrees with native (K3); B3 numbers wrong (K4) |
| 3 Native fallbacks, labels, XAE | closed | XAE owner merge pending (local lookup only) |

## New breaks

| K | Attempt | Outcome | Minimum fix |
|---|---|---|---|
| K1 | Storage overflow to a second volume mid-sequence | refused (late; quota blind to staging) | Refuse Use Storage Overflow at admission when a kit placement is in the item |
| K2 | Skip Existing plus directory switch | wrong (silent loss) | Refuse Skip Existing at admission; sequences publish into a new empty directory only |
| K3 | Native depth starts at 0, shared with precomps; refusal at depth > 8 | wrong (L10 renders natively; r4 says L9 fails) | Define the counter as native renderer depth; fixture L10 ok, L10→L11 refused; 3-deep precomp leg |
| K4 | B3 arithmetic: per-step 129, final-only 128, 16 bpc leg identical | wrong as written | Thresholded fixture with ≥ 0.13 code margin (m2) |

Counts: replay closed 2, words only 1, open 0. Breaks refused 1, wrong 3, same 0.

## Verdict per changed section

| r4 section | Verdict | Exact change |
|---|---|---|
| §3 exit column | revise | Add each S id's irreversible source line (text only, no new rule) |
| §6 publication and epoch | accept | — |
| §10 G | accept with §3 change | G = the lined table |
| §10 N5 | revise | Add: with a kit placement, refuse Skip Existing and Use Storage Overflow at admission; a sequence publishes only into a new empty directory (switch creates, never replaces). Fixture from K2 |
| §4 depth fixture | revise | Counter = native renderer depth from 0 (plugins-effectcraft/crates/render/src/pipeline.rs:193, :332, :441), refusal at first read with depth > 8 (fx_host.rs:72); legs per K3 |
| §5 integer finish | accept rule; revise fixture | Replace B3 values with K4's thresholded fixture at 8 and 16 bpc |
| §10 H, §11 regressions | accept | — |
| §12 coverage | accept | XAE owner merges PK-EC-r2-XAE.tsv before shared totals change |
| §14 removal and vote transfer | accept | — |
| Web release 1 | accept | — |

## Ready for a two-lead vote

Not yet; ready after one text revision with these exact residuals: (1) a source line per S id in §3; (2) the N5
admission refusals for Skip Existing and Use Storage Overflow plus "new empty directory only" for sequences;
(3) restated depth counter and the K3 fixture; (4) the K4 fixture. None adds a mechanism; (2) removes two settings
for kit items. Each is small enough to vote with the revision.

## Vote sheet

| Decision | Chosen | Alternative | Only an installed-editor run settles |
|---|---|---|---|
| N5 publication | private staging, one atomic publish per item | per-member rename | replacement support, staging peak, old bytes under fault |
| Skip Existing with kit items | refuse at admission | merge old frames into staging | none for the rule; how many users hit the refusal |
| Use Storage Overflow with kit items | refuse at admission | stage on every overflow root | none for the rule |
| Sequence target | new empty directory only | switch replaces existing directory | rename-into-place behaviour on each platform |
| Depth counter | native renderer depth, > 8 refused, precomps counted | separate kit peer counter | nested error propagation in real comps |
| Integer finish fixture | thresholded, wide margins | r4's half-step doubling | intermediate codes at 8 and 16 bpc |
| Exit column | one source line per S id | verbs per group | whether any writer was missed (fault probe on all 96) |
| Epoch, web, H, §14, XAE | as r4 | as PK-EC alternatives | as PK-EC-r2 vote sheet |

## Not verified

The 83 S rows without a re-anchor (only 13 anchors and 3 SINK1 rows opened); whether a precomp nest uses
pipeline.rs:441 for every precomp kind; FilmCraft and PhotoCraft analogues of K2. Observed: source lines and
counts above. Inferred: K1–K4 outcomes. Proposed: every fix. Owner of next change: D06 author (Astra) for §3, §4,
§5 fixture and N5; XAE owner for the merge. Affected release: S1 (G, N5) and the first private preview.
