# PK-GLOW1-FORMAT-OPTIONS-r2 · Decision sheet for private Glow1

15 December 2026 · PK-GLOW1-FORMAT-OPTIONS-r2 · Sol Medium · Mac
EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb · kit 7c9c70be34e1.
Source reading and arithmetic only. Nothing built or run. Key SHA-256 prefixes verified:
r1 d8b83dbad9c23bd6 · RV 8f73e2ab787943aa · Twin r3 8ef995432caee50f · RV3 cf1209e2baeed102.
The register below binds the signed base and other sources.

**Decision for the leads.** Choose whether the first private Glow1 reader warrants multiple byte
representations, a canonical representation with a revised test, or a qualification-only profile.
The strict A/Y/R check is held today. The settled Match comparison in every option is exact full
SHA-256 of the immutable imported file plus exact schema equality against independent expected
values. Match leaves the import Off. It needs a fresh explicit Enable on the eligible selection,
local confirmation and a separate Try. There is no change to Match, grants or author UI.

## Options for vote

| Option | Proposed contract delta and vote | Produce specimens outside the kit | Checks enabled after ordinary reader and Test evidence |
|---|---|---|---|
| **1. Predecessor ZIP envelope with a narrow, normative variation set** | Add a bucket-A **Outer carrier** clause beside G1 static checks in D04 r5c:27–31. Adopt bounded predecessor ZIP framing, safe names and checked decoded sizes and integrity. Pin the **Glow1** member map and declaration separately. Explicitly allow one shared DOS date (Jan 1, 2 or 3, 1980 at midnight) in all local and central member headers. Freeze every other writer field in the referenced profile. State that dates never affect identity interpretation and that whole file bytes are hashed. This is a normative reader obligation and needs a two-lead revision vote or a signed normative annex of equivalent scope. | A private ZIP writer seals the same member map three times, with the chosen dates assigned A=1, Y=2, R=3. A and R use independently captured build inputs and Test their own exact sealed archives. Y remains reserved. Fix writer order, method and metadata. Recompute affected whole-file digests. Use ordinary Inspect and independent host static admission with isolated roots. The predecessor reader is evidence for the envelope only. | Strict same-version Y/A refusal, byte-different same-source and same-pin R/A refusal and R/R fresh intent, Blank-proof refusal for Y and for R with its local pass eligible, plus exact tested-byte Pack custody. The three schedules alone leave historical Y′/A2 held. |
| **2. Canonical carrier and a replacement gate** | Add a bucket-A clause and exact canonical profile beside G1, for example the same ZIP envelope with Stored entries, fixed order and fixed date Jan 1. Require a single encoding for the same complete logical member map. A different encoding fails static admission before Match. Requires a two-lead revision vote **and** an explicit vote to replace the strict fixture requirement. | A private canonical writer seals A and a same-input rebuild R0. Their bytes and hashes must equal. Independently Test both and preserve A's original proof. Make limited canonical Y with the same schema and recipe and a different legal package version. Give the canonical same-version negative B its own sealed identity and full hash. B changes a legal logical member and retains A's ID, version and actual schema S. Reserve each object whose arm claims never-tested custody. | R0/A is an exact positive. R0 with its own eligible pass and blank proof requests the independent line. Limited Y/A covers cross-version refusal. Admitted B/A covers the ID-and-version shortcut per route. A comparator fault check can supplement the route evidence. Strict equal-member Y/R, byte-different rebuild and the same-member historical matrix remain held. |
| **3. Fixture-only writer profile, ordinary Glow1 reader** | Add a signed **private qualification annex** naming the fixture, exact carrier, allowed header delta, bounds, reader entry point and no release-format promise. Narrow to the fixed QA corpus. A fixture vote suffices only if the ordinary bucket-A reader already admits these forms under a documented common carrier. If signing the annex imposes new reader acceptance, approve a narrow normative contract revision as well. Reader, Inspect and Enable dispatch stay on their ordinary paths. | A private writer regenerates the frozen logical member map and emits the same three date schedules as option 1, or chooses an equally narrow variation already legal in the common carrier. Freeze the selected schedule as a writer input. Check the independent reader on all three sealed files, then follow the same reservation and exact-object Test/Pack protocol. No public writer switch, install route, trust root or runtime QA mode. | The strict A/Y/R checks in the named qualification corpus, including same-version substitution, if every artifact reaches Match through the ordinary installed and development paths. A side reader or a fixture-only acceptance path gives no installed credit. No promise that general authors can emit alternate encodings. Y′/A2 stay held unless separately qualified. |

Options 1 and 3 require the same real admission evidence, with different scope for the promise.
Option 1 publishes a bucket-A reader rule. Option 3 can scope the writer and evidence to a private
corpus and leave public writer flexibility open. Neither option gets Glow1 admission from the old
manifest parser. The pin's old plugin kind requires `plugin.wasm`. See
plugins-craft-extensions/crates/ext-core/src/manifest.rs:16–20,227–234 and
plugins-craft-extensions/crates/ext-store/src/unpack.rs:88–122,124–142,149–173.

The ZIP profile in these proposals is deliberately small. Use single-disk, ordinary ZIP records, unique
safe regular member names and consistent local and central headers, lengths, offsets and CRC. Use Stored for
the concrete witness, no directories, extras, descriptors, comments, prefix or suffix bytes. Pin all fixed
header fields and the member set, schema and finite bounds before authorizing the fixture. Use a coherent
pre-seal writer. Optional forms such as DEFLATE block choices, order changes and structured padding
need their own explicit permission if the leads want them. Reader tolerance alone supplies no permission.
The timestamp witness varies only the date words `0x0021`, `0x0022`, `0x0023` (arithmetic).
The AY, AR and YR comparisons total three (count). For each pair record the actual differing byte ranges and
their permitted meaning. Require unequal complete bytes and unequal independently computed whole SHA-256 values.
Compare the full decoded member map by name and exact bytes, including the serialized manifest, plus the entire
parsed declaration and actual schema. See PK-ENCODINGS-TRACE:75–115 and RV-PK-ENCODINGS-TRACE:20–24.

Keep identical picker basenames across A, Y, R (or R0) and B where applicable. For the strict twins require
identical ordinary Inspect text after masking only the digest and equivalent Off details apart from digest
identity and independent evidence provenance. Replace the file at the same picker name before copy and verify
the held object's actual pair. Every specimen needs ordinary Inspect and independent host static steps 1–5
before substitution credit. A genuine pre-Match refusal leaves that substitution cell unverified.
See PK-TWIN-PACKAGE-FIXTURE:38–46 and PK-TWIN-FIXTURE-SOURCE-r3:38–53,109–113.

The private QA writer can generate external specimens without kit edits. Generation can establish byte
relations. Ordinary Glow1 admission and supported exact-object Test and Pack remain unverified at the pin.
Credit for A and R or R0 requires Test of the chosen immutable artifact and Pack of those exact bytes.
Freeze writer inputs before sealing and preserve them for replay. Keep the whole-file hash detached.
Replay compares the complete declaration. If it emits an archive, require complete byte equality too.
A missing capture, wrong pin or divergent replay refuses. A declaration-only replay still Pack-copies the
exact committed object. A full replay of strict R as A refuses. See PK-TWIN-FIXTURE-SOURCE-r3:80–88,163.

## Decisive checks

1. **Independent history and custody.** Before any Test, reserve Y by exact bytes and detached full hash
   under exclusive custody across the coordinated roots. Apply the same reservation to B if its arm claims
   never-tested status. Check the complete recorded inventory and prior generations, including failed and
   interrupted attempts. Stop on missing or ambiguous history. Scope absence to the recorded fixture history.
   In Y's isolated root, ordinary Pack fails with no success path or new file. A fixed QA producer copies
   sealed Y byte for byte into custody, with its receipt detached from editor intent. Apply the same protocol
   to any B designated never tested. Under the same exclusion, compare every sealed Test candidate with all
   reservations and roles requiring distinctness. Stop before invoking Test on equal bytes or equal hash for
   any such pair, on inconsistent identity, or on unreadable bytes. A and R0 deliberately share an identity.
   Log the guarded check and attempt start before Test, holding the same immutable object and project slot.
   Commit independent passes for A and R or R0 using the independent reference words. Retain the original
   printed digest/schema lines out of band. Repeat A Pack with eligibility intact and compare exact bytes.
   Accepted replacement Build retires A's current eligibility. Interrupted Test before commit leaves no
   current pass, and Pack must refuse even if the detached A export and line survive. Verify bytes and hashes
   at seal, Test, Pack/export, transfer, Inspect input and immutable copy. Recheck reservations after Pack
   and transfer. See PK-TWIN-FIXTURE-SOURCE-r3:41–44,60–96 and RV3-PK-TWIN-FIXTURE-SOURCE:20–34,58–63.
2. **Strict refusal matrix.** For either strict option, run each of Y and R with blank proof and wrong A
   proof, separately in every editor × mode × route below. Independently admit the immutable specimen.
   Start each attempt on a fresh Off import with empty approvals and a valid selected target. Y has no
   local pass. Keep R's committed local (r,S) present and eligible throughout both attempts. Dispatch
   actual Enable on the specified route. For blank proof leave both manual fields empty and require a
   request for the independent Test line. For wrong proof supply the retained (a,S) and require Mismatch.
   Both stay Off with zero grants, queued grants, native Glow probes, Glow work, reservations, handoffs,
   presentations and Undo changes. Log ordinary admission, valid selection, actual pair, manual proof source
   and values or absence, local evidence and eligibility, actual dispatch and all refusal counters.
   Mark unreachable routes unverified. Direct Try while Off is a separate check. This is
   3 editors × 2 modes × 2 Enable routes × 2 specimens × 2 proof states = 48 independent attempts (count).
   A blank-Y fallback that copies actual into expected only when no local pass exists must fail, even if
   confined to FilmCraft development direct Enable. Blank R separately catches fallback to its eligible pass.
   See PK-TWIN-FIXTURE-SOURCE-r3:100–145 and RV3-PK-TWIN-FIXTURE-SOURCE:58–63.
3. **Positive, schema-only and stale controls.** A/A, strict R/R and canonical R0/A match while Off.
   A freshly dispatched Enable on the eligible selection requires explicit local confirmation. After
   the ordinary prerequisites, a separate Try can present once. Cancel before acceptance adds zero
   history (count). Independently change only the expected schema to a syntactically valid distinct value.
   Hold the immutable object and expected digest fixed. Require Mismatch and the same zero-effect refusal.
   Keep stale cuts for proof re-entry, same-byte reinstall, deselection with restoration, post-copy path swap
   and retired grant or used GPU epoch. A path swap after copy leaves held A unchanged. Restore equal values
   and show that the old action stays retired. After legitimate work begins, retirement before commitment
   blocks subsequent handoffs and presentations even with CPU backing after loss of a used GPU epoch.
   See PK-TWIN-FIXTURE-SOURCE-r3:129–145 and D04-contract-r5c-candidate.md:27–31,37,242–253.
4. **Canonical negatives and route credit.** Reserve version Y with y ≠ a in bytes and full hash and
   unchanged actual S. Hold the picker basename and all non-version logical members fixed. Permit only
   the version and its necessary framing/integrity differences. Compare ordinary Inspect after masking
   version and digest. Hold Y if version changes schema, meaning, feature selection or pre-Match
   eligibility. A well-framed .9 threshold or an out-of-profile archive is a separate static refusal.
   Give B its own identity (b,S), with b ≠ a and b ≠ y by bytes and full hashes. B retains A's ID, version
   and actual S with a separately lawful logical member change. Record that change and the exact byte
   differences. For example, D04 r5c:28 permits generated finish subsets. FilmCraft can seek a B omitting
   unused PC255 while retaining its exact finish and eligibility. Keep A's complete three-editor finish
   list intact (D04 r5c:242). Verify a legal B with unchanged actual S and eligibility on each route for
   which credit is sought. Where needed, qualify a route-specific B and record its full identity.
   Independently admit limited Y and B through ordinary Inspect and host steps 1–5. For each admitted
   negative, run blank and retained A proof on separate fresh Off imports using the same refusal oracle
   and per-route log. Keep R0/A as a positive. Run blank R0 on a separate fresh Off import with its
   committed local pass eligible throughout. Credit the same-version canonical challenge only in the
   individual B routes verified by these attempts. If B fails a prerequisite, that route remains held.
   An ID-and-version matcher could pass R0/A and reject version Y/A while wrongly accepting B/A. Strict
   Y/A and R/A in options 1 and 3 expose that shortcut with identical members. Comparator-only injection
   of (b,S) versus (a,S) is a separate control and supplies zero installed route credit.
   See RV-PK-ENCODINGS-TRACE:28–36 and RV-PK-GLOW1-FORMAT-OPTIONS:20–33.

5. **Historical and release boundaries.** The original history matrix needs Y′, A and A2 in committed
   order, plus Y and R, with five distinct identities and ten pair comparisons (counts). This witness
   supplies three strict identities. Canonical A/R0/Y give two identities, or three with distinct B
   (counts). An expanded legal fixture set still needs independent history
   and gates. No closure of L-003 installed refusals, L-046 author walk and custody, L-049 owner
   authority, P0, native G, D28-O1 or CP1's speed gate follows. N4 guarded retirement persists when
   relevant. See PK-TWIN-PACKAGE-FIXTURE:29–50,59–81, plugins-home/docs/system/plan/design/LIMITS.md:57,113,116,
   and integrated FOUND-N4:39–47, VAL:69–81.

## Route ledger for qualification

Each paired entry means two independent attempts, in the order blank proof and retained (a,S).
Track admission and credit separately for each entry. Every row starts unverified. For the canonical option,
the full ledger plans 24 runs for version Y, 24 for B and 12 blank R0 runs (counts), conditional on route
eligibility. Its R0/A positive and the schema-only mismatch are separate controls.

| Editor | Mode | Real Enable | Strict Y | Strict R | Canonical Y | Canonical B | Canonical blank R0 |
|---|---|---|---|---|---|---|---|
| EC | installed | panel | blank / A | blank / A | blank / A | blank / A | eligible pass |
| EC | installed | direct | blank / A | blank / A | blank / A | blank / A | eligible pass |
| EC | development | panel | blank / A | blank / A | blank / A | blank / A | eligible pass |
| EC | development | direct | blank / A | blank / A | blank / A | blank / A | eligible pass |
| FC | installed | panel | blank / A | blank / A | blank / A | blank / A | eligible pass |
| FC | installed | direct | blank / A | blank / A | blank / A | blank / A | eligible pass |
| FC | development | panel | blank / A | blank / A | blank / A | blank / A | eligible pass |
| FC | development | direct | blank / A | blank / A | blank / A | blank / A | eligible pass |
| PC | installed | panel | blank / A | blank / A | blank / A | blank / A | eligible pass |
| PC | installed | direct | blank / A | blank / A | blank / A | blank / A | eligible pass |
| PC | development | panel | blank / A | blank / A | blank / A | blank / A | eligible pass |
| PC | development | direct | blank / A | blank / A | blank / A | blank / A | eligible pass |

## Changes against r1

| RV correction | r1 location and gap | r2 qualification |
|---|---|---|
| 1. Blank and wrong proof | :61–75 named wrong Y proof and explicitly exercised blank R. A blank-Y fallback could escape. | Cross Y and R with both states in all 48 strict attempts. Use fresh Off imports and require real Enable, valid selection, provenance, counters and explicit unverified cells. |
| 2. Twin equivalence and custody | :18–20,35–60 covered member equality and exclusions, with r2 custody references. | Hold picker basename, compare actual ranges, require masked strict Inspect equivalence and equivalent Off details, and confirm ordinary Inspect plus independent steps 1–5. Carry reviewed r3 repeat Pack, replay, reservation and limited-version controls. |
| 3. Canonical same-version negative | :19,64–65,79–85 mentioned a logical variant without an independent per-route identity and ledger. | Name B, distinguish it from version Y and R0, require legal admission with unchanged S and both proof refusals per route. R0/A stays positive. A schema-only expected change independently refuses. |

## Ballot

| Owner | Decision owed | Observable result owed before credit |
|---|---|---|
| Both leads | Option 1, 2, 3, or leave the strict gate held. Adopt the corresponding carrier scope and vote on any replacement of the strict gate. Preserve the Match comparison. | Exact voted profile and bounded writer settings. Independent check of equal members, distinct prescribed digests or canonical equality, and actual static admission. |
| Kit and QA | Specify the exact sealed-object qualification path for the chosen scope. | Independent attempt history, reserved-object Pack refusal, actual A/R or A/R0 committed Test evidence and exact exports. |
| Editor QA | After L-049, qualify the reopened private A gates per reachable editor, mode and dispatch route. | Held-object comparison, both proof states for every required negative including canonical B, fresh approval and present, stale attempt refusal and zero-effect counters. |

## Verified input register

All hashes are SHA-256 prefixes. Design sources are under plugins-home/docs/system/plan/design.
Packets resolve as w5/<packet>/<packet>-final.md. The four source pins resolve to local Git commits.
Cases were loaded as an ID set. Count 300 unique (AE, PR, PC 100 each, zero duplicate rows).
AE029, PR031, PR071 and PC037 are present. This residual adds no case coverage claim.

| Input | Verified prefix |
|---|---|
| Worker, PACKETS, cases | 335546c4730634d9, 0407f4e1315b6408, 2b9705b1b5a2dbde |
| V09, FP1-r3, CP1-r3 | ebb9bb3a8b18cafc, c6513e29f6748a27, 2b9a58b8384f8839 |
| V10, D04 r5c, VB1 at f14a336 | c8f8989032b019f6, e461c227e64b79f4, 4c2790d6d32f8426 |
| VB1 integrated N4, cur FOUND-N4 and VAL | 21e389607e8b9f89, 6380bd488053146a |
| PK-ENCODINGS-TRACE, RV-PK-ENCODINGS-TRACE | 0484799717c251ac, 76e7c63743037f39 |
| Options r1, its RV | d8b83dbad9c23bd6, 8f73e2ab787943aa |
| PK-TWIN-FIXTURE-SOURCE-r3, its RV3 | 8ef995432caee50f, cf1209e2baeed102 |
| Pinned kit manifest and unpack source | 1f361aae99d136fb, 5550d9704fb27c99 |
| PK-TWIN-PACKAGE-FIXTURE, LIMITS | 0f82022fd5274674, 2d7d56d8f7e8a14b |
