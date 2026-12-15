# VB1 · Vote batch 1 · reviews returned 10:23–10:59 UTC

15 December 2026 · the lead (Opus 5.5 High) · written by 11:02 UTC · paper only, no builds, nothing installed.
**Signed by both leads by 11:05 UTC: 13 of 13 rows and the export-stage decision.** Astra's vote: [VB1-astra-vote](VB1-astra-vote.md) (cache original `ebb78c5eb5dcfe18…`, 0 objections, 0 abstentions). Integrator action done at the same time: the active `CACHE/cur/` export-stage copy is now A (`431d6759`); B (`d9b21a8d`) is kept beside it as `PK-CHECK-EXPORTSTAGE-r2-final.B-d9b21a8d.md`, and the cache manifest lists both. A design vote gives no installed credit: every row
keeps its installed proof owed. Digests are the first 16 hex of SHA-256 of the cache finals
(`CACHE/w5/<name>/<name>-final.md`), recomputed by the lead at 11:02.

## Ready-for-vote reviews

| # | Review (final) | SHA-256 | What the vote adopts | Still owed | Register | Lead | Astra |
|---|---|---|---|---|---|---|---|
| 1 | RV2-PK-FC-AUDIO-CLOCK | `7e2ccfeacd1af6fa` | FC playback publishes 128 device frames once; ring advances 192 checked slots (96 source frames); 32 frames padded with silence and skipped; nothing fabricated. Typed audio adapter check outside the raster base; G6 unchanged | Installed check at FC desktop P9 | L-012, L-038 | Adopt |Countersign |
| 2 | RV3-PK-FC-SAME-PTS | `1a9368f3b5432723` | Both FC fetch arms refuse a wrong-original plane and record before reduction, even when every field and RGBA word matches; keep G2 and G6 | Installed fetch-arm checks | none (FC adapter) | Adopt |Countersign |
| 3 | RV4-PK-ADAPT-FC | `81ee92d68f80568a` | FC GPU submit and implicit upload flush close in P2a through direct private staging | Installed proof | L-004 | Adopt |Countersign |
| 4 | RV2-PK-EC-ADAPT-RECONCILE | `2eb3919531caf03a` | EC earns Ready once, on the first matching accepted present; a revoke between submit and present drains with zero success; a capture overflow is refused before enqueue; a native success for the exact checked batch is required | EC A/P1 held: installed qualification of callback and whole-call bounds (PK-EC-SUBMIT-BOUNDS-STEPS running) | L-004 | Adopt |Countersign |
| 5 | RV2-PK-REVOKE-WORDING | `0832670a7ccddbaf` | Revoke and stale wording for EC/FC/PC; X7 only after an accepted native present, XP7 when Off wins first; unbounded work opens Details | Guide integration in GUIDE-r7; installed walk | L-049 | Adopt |Countersign |
| 6 | RV2-PK-PERM | `a95ecbad7c16821e` | Permissions design, text fixes only | Installed proof | L-058 | Adopt |Countersign |
| 7 | RV-PK-ERRORS-RETRY | `29f52a57c2fe8491` | Trusted Retry only after the host sees the instance dropped and pending work retired; Retry runs fresh admission under current authority; 39 reasons and 14 statuses, no overlap | Retry on qualified routes only (Retry stays withheld on unqualified routes in release 1) | none | Adopt |Countersign |
| 8 | RV2-FP1C-VAL-B10 | `ff3aca1e76dfa602` | Immutable stream with epoch tags; a device cursor refuses repeated or misplaced intervals; a per-fill geometry check (128 → 256 frames withdraws eligibility); plugin PCM closed through P6 | P9 desktop gain conditional on device qualification, or omit Live | L-012 | Adopt |Countersign |
| 9 | RV2-PK-RESIDUAL-FIXTURES | `13ef2f8840f88f33` | Fixture residuals of STORE-G1, RASTER-B68, PC101, FC-B23, GA-2 and PC-FV4 | Installed fixtures | none | Adopt |Countersign |
| 10 | RV-PK-DIAG-PRIORITY | `b563f5ec7d65ac86` | Option A: the existing settling gate, no new reason. Revocation at a pending authority check gives PERMISSION_REVOKED; a settled DEVICE_LOST survives later revocation | Installed check | none | Adopt A |Countersign |
| 11 | RV2-PK-SEQGEN-FIXTURE-FIX | `3dcdd5b833d1e4b0` | EC launch fixture: 5 refusals and 1 approved movie control | Installed proof; EC overflow logging defaults on at the pin | none | Adopt |Countersign |
| 12 | RV-PK-RELEASE-CHECKS-RESIDUAL | `1d2f5905582dab44` | Release check schedule: 109 rows, 43 families, 93 assignments | Run at release, per editor | L-035 | Adopt |Countersign |
| 13 | RV2-PK-N4-EDIT-CHECK | `2b11783e2c6b8336` | The N4 normative edits in PK-N4-EDIT-CHECK-r2 (`8bc0f6e6775487a2`): guarded epoch-loss retirement; FC clean PNG to a startup project refused before `Backend::open` | The integrator applies the 15 edit pairs after this vote | L-031 | Adopt |Countersign |

## One decision: which EffectCraft export-stage text governs

RV-EXPORTSTAGE-CUR (`eae91f9a5ccc15ce`) recommends A, the reviewed text `431d6759`. B, the current `cur/` copy
`d9b21a8d`, omits four sentences: stage binding, matching seals, failure retirement and a definite switch outcome.
In its counterexample, swapping two valid sealed stages lets B publish the wrong movie under a valid claim.
RV-PK-INTEGRATOR-PACK (`c1af7228cbe242be`) adds that refreshing `cur/` to A also changes the rule the original
SUBMIT packet reads, so this is one decision.

| Decision | Lead | Astra |
|---|---|---|
| A (`431d6759`) governs export staging everywhere, including the original SUBMIT packet; the integrator replaces the `cur/` copy and records the switch | Adopt |Countersign |

## Not in this batch

- The r5c walkthrough erratum: PK-R5C-WALKTHROUGH-ERRATUM-r2 is running, then a narrow recheck. It gets its own
  vote (V11) as a separate file. The signed r5c bytes (`e461c227e64b79f4`) never change.
- Open owner questions (PK-OWNER-SHEET-R6 `67fd68f2726f87fc`) go to the owner through the supervisor.

## Integration done by 11:06 UTC

N4 (row 13): the lead applied all 15 whole-block edits of PK-N4-EDIT-CHECK-r2 (`8bc0f6e6775487a2`) as one unit, each checked as Before once and After zero times, then the reverse. Results, first 16 hex of SHA-256:

| Key | Document | Before | After | Edits |
|---|---|---|---|---|
| D | [D40-validity-rule-r2](D40-validity-rule-r2.md) (repo and `CACHE/cur/`) | `0bcc05c1246992d5` | `684020534a2a0fb3` | 1 |
| B | `CACHE/cur/FP1C-FOUND-N4-r2-final.md` | `802834858a613f03` | `21e389607e8b9f89` | 2 |
| V | `CACHE/cur/PK-VAL-r2-final.md` | `9fe69cf1ac9b7bad` | `6380bd488053146a` | 4 |
| S | `CACHE/cur/FP1C-VAL-SOURCE-r2-final.md` | `90774ed4c295e103` | `17925b6d5185b564` | 1 |
| F | `CACHE/cur/FP1C-VAL-B912-r2-final.md` | `33b4fb8eb0b6a3e2` | `9772de7d8e219fb0` | 7 |

Each original is kept beside its integrated copy as `<name>.pre-N4.md`, and the cache manifest lists both. The w5 writer finals are unchanged. The export-staging import E stays `431d6759`, as the sheet requires.
