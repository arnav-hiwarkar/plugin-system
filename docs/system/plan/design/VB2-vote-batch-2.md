# VB2 · Vote batch 2 · reviews returned 10:59–11:30 UTC

15 December 2026 · the lead (Opus 5.5 High) · written by 11:33 UTC · paper only, no builds, nothing installed.
**Signed by both leads by 11:36 UTC: 4 decisions and 21 rows.** Astra's vote: [VB2-astra-vote](VB2-astra-vote.md) (cache original `b9c97480df73d7ca…`, 0 objections, 0 abstentions; D1 and D2 need no amendment). A design vote gives no installed credit. Digests are the first 16
hex of SHA-256 of the cache finals (`CACHE/w5/<name>/<name>-final.md`), recomputed by the lead at 11:33.
Indexes used: PK-VB2-CANDIDATES-r5 (`ade34caedbdbb70a…`, Mac) and the Archbox ledger to 11:30.
VB2-dependent guide changes go to GUIDE-r8 **after** AU8; GUIDE-r7c stays frozen for AU8.

## Lead decisions that the rows below rely on

| # | Decision | Lead choice | Why | Astra |
|---|---|---|---|---|
| D1 | G1 pack duty | Keep **frozen-source replay at Pack**: Pack re-lowers the source frozen at Test and refuses if the result differs from the tested bytes. Sealed-only pack is not adopted | Literal reading of signed r5c S:32–36 ("Build and pack check the whole grammar") and K:63–72 ("The packer lowers only the fixed expression"); no amendment. After loss of the frozen source, recovery means a rebuild as a new candidate |Countersign |
| D2 | Image in the SDK | The compile-only Image facade is a reading of r5c S:32 "Image handles reference graph nodes"; no amendment | The facade never holds pixels; it names recipe nodes |Countersign |
| D3 | SDK names | Ratify the six prelude exports and the five derived names (`Inputs` derive with `param`, `bright`, `light`, `blur`, `plugin!`) as in PK-KIT-SDK-PRELUDE-DESIGN-r2 (`83185e00b9582534…`) | The 13-line, 343-byte recipe compiles unchanged |Countersign |
| D4 | Source of the Match expectation | **Manual paste (M) only** for the first private picture. Not adopted: per-digest record (L1), latest pass (L2), explicit test-to-editor handoff (H) | All three save 4 tasks (27 → 23 to preview for all three) but L1 admits an earlier-tested Y, L2 rejects a deliberately chosen older A, and H cannot report a swapped export and has no verified delivery at any pin (PK-AUTO-MATCH-COMPARE `e4332d58c60aa289…`, PK-OPEN-TESTED-COMPARE `ab77456482e9d4c6…`). The owner may still choose otherwise; this is a design default, not an owner decision |Countersign |

Mandatory Match before every local Enable, including direct and queued activation, is already signed (V11).

> **Label correction by 11:57 UTC (supervisor 11:55).** D3's "compiles unchanged" holds **on paper only**: the 13-line, 343-byte recipe type-checks against the specified prelude in review. RV2-PK-KIT-SDK-PRELUDE-DESIGN (`bbb4504c4387691f…`) lines 100 and 106 say compiling it from a separate dependent crate is still owed, and there is no installed evidence. The signed decision is unchanged; only this label is corrected.

## A · First working path (Mac)

| # | Review (final) | SHA-256 | Adopts | Still owed | Lead | Astra |
|---|---|---|---|---|---|---|
| 1 | RV-PK-KIT-CLI-DESIGN | `a58db1c20d08eeb5` | PK-KIT-CLI-DESIGN (`2a10d60ec47ba0bc`): five author verbs, exact outputs, one immutable tested snapshot per project, manual Match; under D1 | Kit implementation (absent at `7c9c70be34e1`) | Adopt |Countersign |
| 2 | RV2-PK-KIT-SDK-PRELUDE-DESIGN | `bbb4504c4387691f` | SDK prelude r2: public prelude paths, compile-only Image facade, CLI rejects `Err(loop {})` and the listed mutations; under D2–D3 | Kit implementation | Adopt |Countersign |
| 3 | RV2-PK-RETAINED-A-RECOVERY | `8b724d80e83a1af6` | Exact recovery of A only with verified bytes plus independent original full digest and schema; otherwise start fresh; no retest of an overwritten slot | Installed recovery trial | Adopt |Countersign |
| 4 | RV3-PK-J-FIRSTPATH-PC | `7d151ac5c2cb3fa2` | PhotoCraft order review Off → Background → Enable → Try; a grant advances the approval generation atomically, so a stale queued Enable grants nothing | Installed PC walk | Adopt |Countersign |
| 5 | RV3-PK-TWIN-FIXTURE-SOURCE | `cf1209e2baeed102` | Private A twin fixture: 12 empty-proof Enables stay Off with zero grants | A genuinely valid same-metadata Y for the installed trial | Adopt |Countersign |
| 6 | RV-PK-ENCODINGS-TRACE | `76e7c63743037f39` | The container-format trace at the kit pin; strict Glow1 qualification stays held | Glow1 format decision (PK-GLOW1-FORMAT-OPTIONS running) | Adopt trace |Countersign |

## B · Editor adapters (Mac)

| # | Review (final) | SHA-256 | Adopts | Still owed | Lead | Astra |
|---|---|---|---|---|---|---|
| 7 | RV3-PK-FC-QUEUE-OBS | `64d44a7ef7bd7e40` | FC guards an ordinary Metal present on proven transaction mode at drawable acquisition | FC installed proof | Adopt |Countersign |
| 8 | RV3-PK-EC-PRESENT-STATUS | `c3991b2e385c415d` | EC Ready needs proved current configure plus an exact joined synchronous Good; old-config Good cannot qualify | EC A/P1 held; installed qualification | Adopt |Countersign |
| 9 | RV3-PK-B-VALIDITY | `d978e26caea78480` | B-validity r3 within the adopted N4 scope: a completed CPU descendant after GPU epoch retirement is refused even with an identical profile | Installed check | Adopt |Countersign |
| 10 | RV-PK-REG-FIX-r2 | `1747654bf188a20e` | The G03 register delta (342 rows, 3 aliases) | None on paper | Adopt |Countersign |
| 11 | RV3-PK-WRITER-CUSTODY-DESIGN | `59747fe6f181bf45` | Shared writer custody: a typed "Durability unconfirmed" to the original live caller after EIO; success effects need confirmed publication | Per-route and per-volume installed trials | Adopt |Countersign |

## C · Archbox

| # | Review (final) | SHA-256 | Adopts | Still owed | Lead | Astra |
|---|---|---|---|---|---|---|
| 12 | RV-PK-W16-DRIVER | `b138082dfb1a0095` | One parameterised driver for the 16 FC W16 trials (32 IDs) | Installed trials | Adopt |Countersign |
| 13 | RV2-PK-B912-HOLD | `a440664e5b3fd7d5` | The four hold decisions, with B11/B23 as a **scoped** automation admission hold: it stops CLI effects only; desktop cache cleanup can still unlink a valid project open in another desktop | FC-P8 caption fixes before the clean picker path qualifies; reopening needs full writer coverage | Adopt (scope as stated) |Countersign |
| 14 | RV-PK-CHECKS-ADDENDUM | `89830dee55e13036` | Installed-check overlay: 114 rows, 44 families, 96 assignments, with the option the review recommends | Run at release | Adopt |Countersign |
| 15 | RV2-PK-FIXTURE-INDEX-r3 | `bd1eb7459b6d32e5` | Fixture index r3 (row 97 fix) | The three PC oracle decisions are not in this batch | Adopt |Countersign |
| 16 | RV2-PK-A15C-COVERAGE | `271f7fc063e40f56` | Bucket-C coverage at 11:08: 36 = 8 adopted / 13 ready / 4 residual / 7 owner / 2 Mac / 2 decided | Residual follow-ons | Adopt |Countersign |
| 17 | RV2-PK-RELEASE-SCOPE-RESIDUAL | `724f412a9af8d9c4` | Release-1 scope residual (S65 menu refusal, S13 Proxies stop) | Installed checks | Adopt |Countersign |
| 18 | RV2-PK-REFUSAL-COPY | `77a2dcb295f27af4` | Refusal copy (PK-REFUSAL-COPY-r2 `2d074d0d36f6ed78`) | None on paper | Adopt |Countersign |
| 19 | RV2-PK-SAFETY-COMPOSE | `452716d983f33605` | Safety composition (PK-SAFETY-COMPOSE-r2 `068c146cd82943ae`) | Installed check | Adopt |Countersign |
| 20 | RV2-PK-FC-CAPTION-PICKER-r3 | `211452942bfdad69` | FC caption picker answer guard (r3 `bff2ea2072fc74e6`) | Installed check | Adopt |Countersign |
| 21 | RV2-PK-CUR-SYNC-CHECK | `225d0d977d62a22b` | Release-1 reconciliation of `cur/` against reviewed finals; the integrator refreshes the five stale pairs and records SUBMIT under A (VB1) | Integrator action | Adopt |Countersign |

## Not in this batch

- The three PC oracle decisions (FIXTURE-INDEX), OD-5 (PK-OD5-DECISION-SHEET) and the owner sheet R7: they go to the
  owner or a later batch.
- GUIDE-r8: edits that follow from this batch, after AU8.
