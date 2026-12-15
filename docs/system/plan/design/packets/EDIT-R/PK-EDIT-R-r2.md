# PK-EDIT-R-r2 · D44 structured edits · proposed closing revision

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-EDIT-R-r2, file written 09:01 UTC, sha256 of
> the original `b082e4eb43907990…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: (none) **Delivered, not accepted.** Votes are in the V records; findings in the
> [register](../../LIMITS.md).

15 December 2026 · PK-EDIT-R-r2 · gpt-6.3-astra Medium · Archbox · design · plugins-home 1ac31f9
plugins-effectcraft 212e73e0a0af · plugins-filmcraft 9a5b06ca4b9f · plugins-photocraft f488dbacd4bb
source reading and arithmetic only; nothing built or run
Input SHA256 values follow. Quantities are counts unless labelled arithmetic or estimates.
pk/PACKETS.md `0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445`  
cur/D44-structured-edits-r2.md `d6d5fed181583aeae85f548af71c34e0b3f574f5ef280ce7c3cb152c1bdcb5f7`  
cur/D19-placement-record-r4.md `6fe497455e65bde3fac6bd58b9fa0ab4638fe0f145f5499924dc1c2e296ef565`  
cur/R44-structured-edits-review.md `ef5e594c89bb79077d0d2c762d495e78d8f2163ffafdb37527098d4384002b95`  
cur/GAP1-capability-packages.md `c3912eeaabfefd331ddc4876e5089dcb8a8154a46f1a93c644c5befc2a87e00e`  
cur/cases.tsv `2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23`  
w5/PK-EDIT-R/PK-EDIT-R-final.md `84b5b9f112bc0c58b5cedd2515b70d00bed8e09391c21df307fddec431c59a4c`  
w5/XAE/XAE.tsv `4aa570a4723f70d5fb96ae6de0ddc57e8ea63fa8d2411837d0cb8260b2dc35f9`  
w5/XPR/XPR.tsv `76aa80ae6a807cdf00732b805cad165f28f7842b961f28bc13fe3fb8ee529c5a`  
w5/XPS/XPS.tsv `0100f8b7f0e6e48133033746ff641dc1fe47970f16507678301ae678e92f9e13`  

## Required change 1 · Closed in design · one revision vocabulary

Adopt these replacements together. D19 and D44 owners must carry them into the same D04 amendment.
Source locators below use the pinned cache files. The three edits resolve PK-EDIT-R-final.md:36–52.

|D19-placement-record-r4.md|Replacement text|
|---|---|
|53|Use the same checked identity for the placement snapshot, D40 evaluation revision and D44’s frozen evidence base. Adopt operations on the current checked head only after D44 witness validation.|
|77|Reject a stale whole candidate even after an unrelated edit. Discard the entire failed candidate including private cache writes.|
|96|Use D44’s scoped witness rule for submitted operations and D19’s whole-base rule for candidates. A touched-object check alone is insufficient.|

At D19:90 “competing Change” means a candidate based on the superseded head. Keep strict Result joins.
At D44-structured-edits-r2.md:42 include Result-only publications among writers. Advance the checked serial,
dirty state and affected dependent-input stamps even without authored history. Preserve disjoint evidence.
Never carry forward an old whole draft or rebind queued renders. A job returns operations and private data.
Under writer ownership validate original evidence, build from the current head, check before derived reads
and after normalization, then compare the complete base and expected Result heads again before atomic swap.
Burn abandoned serials. Refuse exhaustion. No-op and failed Changes leave visible state intact.

## Required change 2 · Closed in design · history and scopes

Replace D44:14–25,42–48. Release 1 accepts selection, placement owner or explicit occurrences only.
Bind exact authorized fields and verbs. Use explicit sequence or layer-stack owners for insertion.
Freeze the read and write projection including derived uses. Refuse incomplete or unbounded projections.
Keep four scoped stamp kinds outside history per admission.

|Kind|Coverage|
|---|---|
|Occurrence|Birth, deletion, parent and ordered membership. Bind an insertion gap to its explicit container and adjacent identities. A structural edit stamps the container even if later reversed.|
|Field|Consumed or written values and ticks. Track all authored fields of a tracked layer and its destination lane.|
|Dependent input|Source, clock, transforms, upstream chain and consumed Result heads. Native jobs and Result-only writers participate.|
|Selection|Membership, order, active occurrence and mask for selection-bound work.|

Include a single shared history stamp in every witness. Set it to the new publication serial on successful
undo, redo, whole-document replacement or external invalidation. Never rewind it or advance it for an
ordinary unrelated edit. New admissions invalidate all old evidence. Even unrelated undo now refuses work.
This costs one stamp update per history move without discovering which occurrences changed.
EC records snapshots and replaces the project on undo at plugins-effectcraft/crates/engine/src/session/edit.rs:93
and plugins-effectcraft/crates/engine/src/session/edit.rs:171. No history diff or per-step touched list is needed.
Reuse the checked allocation pattern at plugins-effectcraft/crates/engine/src/session/edit.rs:108–115.
Refuse stamp exhaustion. Renew the close token at plugins-effectcraft/crates/engine/src/session/edit.rs:223.

On ordinary writes stamp affected entries, including vacated slots before reuse. Retain referenced tombstones.
Check stamps and exact canonical values. Equal serial can skip content reconstruction only under full coverage.
Always verify admission, principal chain, pin, permissions, policy generations, review, live consumer,
cancellation and destination. Check current editability under guard. Withhold verbs needing lock history,
IME, query, range or view history. No such stamps, negative searches or document-wide selectors in release 1.
An explicit key list uses lane fields and exact ticks. View and queue activity alone cannot spoil owner work.
If a host cannot cover all writers, withhold that profile. These stamps confer no new access.

## Required change 3 · Closed in design · limits, replacement and refusal

Replace D44:37–38,99–112. Jobs stage expensive payloads outside writer ownership. Use count ceilings only
for final job adoption. Make no latency promise. Retain the separate D15 stroke deadline.
Per invocation including nested work, cap submitted records and expanded writes separately at 4,096 each.
Charge no-op submissions, primitive fields, membership edges, keys including removals, derived writes and
touched native tiles, including normalized-away writes. EC and FC allow 2,048 key records each and
268,435,456 additional bytes each. PC has no key writes. Its byte ceiling is four full tiled layers at
the admitted canvas rectangle and format. Use the smaller of each ceiling and the applicable host budget.
Check products and sums before allocation. Refuse overflow. Meter actual peak additional retained bytes
through retirement, counting shared allocations once across history, pages, snapshots, decoded payloads,
scratch and indices. Never use guest output dimensions to raise the limit.

**F8 arithmetic.** Assume a zero-origin 6,000 × 4,000 RGBA16 canvas and adequate host budget.
Use plugins-photocraft/crates/raster/src/lib.rs:29–35 for tile accounting with checked overflow,
plugins-photocraft/crates/geom/src/lib.rs:37 and plugins-photocraft/crates/color/src/lib.rs:116–131.
Each layer covers ceil(6,000/256) × ceil(4,000/256) = 24 × 16 = 384 tiles.
One layer costs 384 × 256² × 8 = 201,326,592 bytes. Two outputs cost 402,653,184 bytes and 768 tile writes.
The old limit refuses even their 384,000,000 logical bytes. Four tiled layers give 805,306,368 bytes.
With other counts clear, accept the split with exactly 402,653,184 further charged bytes, including history.
Refuse one additional byte or a host cap one byte lower. No hidden source or partial output on refusal.
Repeat the original key and write boundaries at D44:245. Six high-depth rows remain conditional on total
cost and fidelity. No assumption that real history or intermediates fit.

**FC replacement and F11.** Replace D44:159,248. PR004 uses only Bin with keepSourceIn enabled.
See plugins-filmcraft/crates/engine/src/clip_ops.rs:275 and
plugins-filmcraft/crates/engine/src/clip_ops/replace.rs:35–42,51–81.
Bind exact saved membership, compatible online media, equal clocks and sufficient legal spans.
Copy the new item, name, label and custom label colour to each member and native source channels to audio.
Keep each occurrence ID, links, timeline start, duration and original source_in. Reject holds, multicam,
missing or unauthorized mates, unsupported streams, short spans and any required clamp. Never skip a member.
Require approval for all metadata effects. For linked clips with distinct old names and offsets 12 and 19 ticks,
choose a new item with distinct metadata and In at 0. Expect both new names, labels and colours, new audio
mapping and offsets 12 and 19 through reopen. Undo restores both old records. A restricted minimum of 13 ticks
refuses the whole group. This catches default Bin resetting offsets and a source-only patch retaining labels.
For PR010 keep the deferral. Sequence time is at plugins-filmcraft/crates/project/src/find/markers.rs:57,
media and occurrence time at plugins-filmcraft/crates/project/src/find/markers.rs:59–61.

**Apply once.** EC and FC engine owners provide a private adapter entry named `apply_change`.
It reduces in submission order on a private candidate, allows only earlier local results and validates the
final direct and derived diff. Keep separate Read, Edit and input grants. A derived effect escaping scope
uses “It would change items outside the approved scope” in the existing D44:227–232 refusal message.
Disclose no inaccessible item. No retry or partial edits. Bypass rollback bumps at
plugins-effectcraft/crates/engine/src/cmd/batch.rs:108 and plugins-filmcraft/crates/engine/src/lib.rs:1456.
On failure discard staged events, history and pending work. On success install once with one nonmerging
undo step for a nonempty authored change. Redo restores native content without guest execution.
PC retains visibility metadata and excludes plugin Actions and Batch. Keep D44:114–142 staging returns.
No guest stamp, budget negotiation, extra author line or permission is introduced.

## Replay · row ledger

Loaded cases.tsv as a set of 300 IDs. Compared each crosswalk’s second block to the corresponding ID set.
All matched. Use (ID, block) for each row. T denotes the first 100 data rows, C the next 100, TC both.
Filter gap and routed-native-change. Apply GAP1-capability-packages.md:150–189 to the first needs word
(document-edits for EC, edits for FC, ordered PC exceptions including route, ID and owner before the remainder).
PC token tests use the first word only as GAP1:173 already specifies. PC059 has “checks” later in both rows
at XPS.tsv:28,154. Screening uses exact remaining words from GAP1:202–204.
Expanded D44:186–198 and compared sets per editor. No duplicates, missing or extra keys.
Every screened-out row is a gap. Counts below are design classifications only.

|Editor|Assigned|Screened out|Survive|Routed|Extra native work|Surviving gaps|Total gaps|
|---|---:|---:|---:|---:|---:|---:|---:|
|EC|24|17|7|4|1|2|19|
|FC|16|6|10|1|2|7|13|
|PC|35|0|35|17|7|11|11|
|Total|75|23|52|22|10|20|43|

|Editor|Disposition|Keys|
|---|---|---|
|EC|Routed|T-AE-022 T, AE057 TC, AE058 C|
|EC|Native|T-AE-068 T|
|EC|Surviving gap|AE066 C, AE100 C|
|EC|Screened out|AE058 T, AE063 TC, T-AE-005 T, AE064 TC, T-AE-013 T, T-AE-017 T, AE025 TC, AE060 TC, T-AE-092 T, T-AE-103 T, AE008 C, AE052 C, AE082 C|
|FC|Routed|PR012 C|
|FC|Native|PR004 TC|
|FC|Surviving gap|PR037 T, PR001 TC, PR006 TC, PR003 C, PR016 C|
|FC|Screened out|PR017 TC, PR010 TC, PR003 T, PR009 C|
|PC|Routed|PC121 TC, PC056 TC, PC058 TC, PC023 TC, PC022 T, T-PS-010 T, T-PS-018 T, T-PS-020 T, T-PS-021 T, PC012 T, PC060 TC, PC029 C|
|PC|Native|T-PS-011 T, PC116 TC, PC054 C, PC059 TC, PC057 C|
|PC|Surviving gap|T-PS-004 T, T-PS-005 T, PC103 TC, PC038 TC, PC055 TC, PC052 TC, PC066 C|

R44-structured-edits-review.md:129 overcounted EC. Both AE025 entries and AE082 C fail the screen.
Arithmetic gives 7 + 10 + 35 = 52. The earlier 53 was a recount error. The original bridge still gives
13 retained + 10 restored + 9 added = 32 = 22 routed + 10 native. PC118 remains with package 4.
PR004 at XPR.tsv:52,105 requires offset preservation and whole-group refusal. PC057 C at XPS.tsv:152
earns conditional clipping credit only for one direct configured invocation producing the ordered stack.
PC057 T at XPS.tsv:79 remains outside this package. If C requires Actions, move C to gap, giving
9 native and 44 gaps overall by arithmetic. No recipe, recording or Batch credit.

## Replay · proposed outcomes by inspection

Use independent trials starting with admission A, serial 10 and history stamp 6. These are example IDs.
Freeze owner P, layer L, isolated frames, upstream inputs, clock, transforms and destination lane.
Assume complete grants, empty lane, 500 valid key writes and sufficient budgets. No editor fixture ran.

|Trial|Sequence|Expected outcome|Wrong implementation exposed|
|---|---|---|---|
|F1 success|During 120 seconds edit independent B to head 11, toggle view and queue. Stamps and projection match. Build on 11 and swap at 12.|All 500 keys once. Undo at 13 advances history stamp to 13, removes the keys and retains B.|Requiring serial 10 loses the job. Installing a snapshot of 10 loses B.|
|F1 conflict|Edit L or include B in the consumed composite and edit B.|Changed field or input stamp refuses all keys. The user edit remains.|Checking the destination alone misses changed pixels.|
|F1 Result|Publish only a consumed Result at 11. Repeat with a disjoint Result.|First refuses. Second can build afresh on 11. A candidate already built on 10 always fails.|Ignoring Result writers or accepting an old candidate.|
|F1 cancellation|Cancel before swap after private validation.|Discard all candidate effects, preserve the current head, undo branches, dirty state and events.|A visible rollback bump fails.|
|F2 identical root|Edit L at 11 then undo at 12. Restore identical bytes and root. Repeat with B alone.|History stamp 12 differs from 6 in both trials. Zero keys. Redo also invalidates earlier evidence.|Root equality or per-object history checks admit stale work.|
|F2 reuse|Delete L then supply an identical occurrence with the same native number. Separately reopen the same file.|Birth or tombstone mismatch refuses reuse. Admission mismatch refuses reopen even with equal counters.|Numeric lookup or path equality silently retargets.|
|F2 invalidation|Invalidate external input or replace the whole head with equal bytes.|Shared stamp changes. Refuse the pending Change.|Rechecking bytes alone loses the intervening event.|

F1 and F2 address R44:94–117 and D44:238–239. The accepted cost is losing pending jobs across unrelated
history moves. Ordinary disjoint authored edits still compose. No automatic retry.

## Handoff

All three PK-EDIT-R requirements close in proposed text. None refused. Ready for independent recheck
and joint lead vote. No accepted chapter or release result follows. D44 r2 remains the baseline elsewhere.
The kit owner keeps typed staging and the existing three-line marker example. An explicit sequence owner
and its ordered membership witness the gap. The invocation tick stays fixed. No author-side ticket.
The three adapters must prove writer coverage, no changes on refusal, durable undo and redo, and actual
resource costs before offering release 1 profiles. Check F1 and F2 first, then F8 and F11 at the pins.
No source reading establishes timing, peak memory, permission races or save fidelity.

## Vote sheet

|Decision|Choose|Alternative|Installed editor check|
|---|---|---|---|
|D19 and D44|Scoped evidence and strict whole candidate together|Reject every serial mismatch|F1 landing frequency and preservation of B|
|History|One shared stamp on moves, replacement and invalidation|Discover touched objects on restore|F2 and cost of unrelated undo cancellations|
|Release scopes|Owner, selection and explicit occurrences with four scoped kinds|Retain broad selectors and extra stamps|First workflow needing a withheld scope|
|PC bytes|Four full tiled layers capped by host budget|Fixed cap and withdraw six high-depth rows|F8 peak storage and precision|
|Job adoption|Count limits only|Add a timed refusal|Owner thread stalls at 4,096 writes|
|FC source|Strict Bin keepSourceIn with native metadata|Preserve previous labels|F11 offsets and metadata after reopen|
|Scope escape|Specific anonymous reason|Generic invalid edit|User recovery without hidden details|
|Ledger|32 conditional routes including direct PC057 C|Move C to gap if Actions required|Configured clipping sequence and reopened stack|
