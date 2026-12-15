# PK-STORE · Native lanes and a small placement stub

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-STORE, file written 08:51 UTC, sha256 of the
> original `9a413ef7c2724e60…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 09:04 RV2-PK-STORE · w5/RV2-PK-STORE/RV2-PK-STORE-final.md · 331332b9aef5390b · THREAD STOPPED.
> Exact residual for the leads: PK-STORE-r2:162–163 must stage the PC placing.rs:345 cache write (a cache shared
> across documents, source.rs:85,131–150) in the draft until adoption, and move the child check before execute.rs:336
> (action recording already mutates history there, action_history.rs:90–92). All other sections ready for the storage
> vote. Note: signed PSD receipt contradicts prefer-removal; say whether FC source-handle keys are covered.
> **Delivered, not accepted.** Votes are in the V records; findings in the [register](../../LIMITS.md).

15 December 2026 · PK-STORE · GPT-6.3 Astra Medium · Archbox · design
EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb
source reading and arithmetic only; nothing built or run
Input SHA-256 values, verified against the snapshot manifest for cur files
pk/PACKETS.md 0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445
cur/D19-placement-record-r3.md 49022fb881dd262456174a67fb9d78bba4b6698510bd6140628413e9e868484b
cur/D19-placement-record-r4.md 6fe497455e65bde3fac6bd58b9fa0ab4638fe0f145f5499924dc1c2e296ef565
cur/R19d-d19r3-recheck.md a5d83276423a8c3596e86f7337f11ed08cf71b1ec4abdbe5f99b550b6958dca7
cur/R19e-d19r4-recheck.md 424026a5159c2a8f02cbb5e32e5ace1e2195d6b1bc10d1f114911d4e3732791e
cur/R19c-d19r2-review.md a00a9d6e87cf59720bcc2a952063b8d62c134b67d181745c0cf4baa0a054cc56
cur/D44-structured-edits-r2.md d6d5fed181583aeae85f548af71c34e0b3f574f5ef280ce7c3cb152c1bdcb5f7
cur/R44-structured-edits-review.md ef5e594c89bb79077d0d2c762d495e78d8f2163ffafdb37527098d4384002b95
cur/D46-peer-inputs.md 2d34d041a320c4598f184528ee7fbe228cf917a976e0fed1c8e351b8501098c0
cur/R46-peer-inputs-review.md 39e198231594da6d3241fa4a5a0bd55f6512475db59527167da38843e2638971
cur/D40-validity-rule-r2.md 0bcc05c1246992d562ab90c28a67f74367199dfe6857f0e54013f26c20fcee54
cur/cases.tsv 2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23

## Decision for both leads

Vote yes on owner layout with the amendments below. Withhold codec freeze and every release gate.
Counts are marked or given in tables. Pins, dates, issues, fixture IDs and line numbers are labels.
Loaded cases as a set of 300 IDs (count). No coverage claim. No acceptance assumed for D04 revision 3.

Keep authored values once in EC effect group children, FC clip or transition parameters and PC static
Smart Object filter entries. Use group UID in EC and fresh occurrence IDs in FC and PC. Project native bypass.
The ordered owner carries exact package and entry pin, versions, profiles, seed, retired parameters,
display and inline timeless State or detached indication. Keep remappable links and members typed outside it.
Root holds namespace, independent high marks, members and the authoritative durable Result table.
Preserve unknown payload octets without execution. Missing pin shows saved name and remedy. Never save grants.
See cur/D19-placement-record-r3.md:18–64. Ordinary gain authors declare a default and read the value.
No storage hooks or file grant. Only Result producers declare schema, support, inputs and ownership.
A second attachment store would duplicate lookup and still need owner checks. Cost moves to host adapters.

## Continuity

proposal replacing cur/D19-placement-record-r4.md:11–35.
cur/R19e-d19r4-recheck.md:32–48 breaks blind rekey. A signed owner N cannot be edited to N′.

Keep N on ordinary writable reopen only with a trusted local continuation record outside the file.
Bind N to stable carrier identity, committed generation and exact manifest/member root, plus reservation floors.
Require exclusive writer ownership across aliases and a conditional head switch serialized with provider changes.
Reconcile all committed, recovery and retained marks before issue. Persist reservation block ceilings before use.
On ambiguous crash or missing record refuse continuation. A path, timestamp, matching bytes or a lock alone fails.
Use a new disjoint destination with exclusive creation if the carrier cannot enforce that contract.
Allow unchanged read-only open. Never infer replacement of a newer primary. No in-place cloud overwrite by default.

Always renew incarnation. Local edges resolve relative to the captured Root with kind, birth, scoped ID,
full instance path, stage/stop and typed channel. External edges pin an explicit immutable capture plus path.
Recheck actual source and rights. Missing required targets block use. Never follow a mutable alias or infer by N.
Check expanded native and peer graph before use. See cur/D46-peer-inputs.md:50–78.

On continuation keep stub, local IDs, immutable heads, pages and receipts byte exact. Verify signed owner,
generation, exact producer, support, current parents, bytes, issuer and profile under fresh authority.
A changed document slice invalidates its container receipt independently. Old jobs, handles and leases die.
On fork rewrite known local edges and retained history only. Keep foreign pins fixed. Never edit sealed bytes.
Owner-bound proofs whose address changed become historical and unavailable. Recompute to a new revision.
Only independently valid address-free semantic evidence can lend under a new checked binding.
Refuse operations requiring an unavailable Result or unknown rewrite. No implicit reseal.
See cur/D19-placement-record-r3.md:366–392 and cur/D40-validity-rule-r2.md:217–226.

Fixture: save signed owner plus local and external peer. Close and reopen under matching ownership.
Expect identical receipt, correct peers and denied stale handle. Force twin bytes at a new identity.
Expect distinct fork, remapped local edge, unchanged external pin and no current owner proof.
Remove trust on normal reopen to distinguish address continuity from permission.

## Checked content and freshness

Observed counter and writer seams at the assigned pins. Rightmost column is proposed.

| Editor | Existing revision and session noise | Checked publisher |
|---|---|---|
| EC | plugins-effectcraft/crates/engine/src/session/edit.rs:117 increments even on restore. State alone returns at plugins-effectcraft/crates/engine/src/session/edit.rs:85. Queue status writes at plugins-effectcraft/crates/engine/src/render_queue.rs:729 and bumps at plugins-effectcraft/crates/engine/src/render_queue.rs:898. | Exclude queue progress and transport. Include keys from plugins-effectcraft/crates/engine/src/analysis/tracking.rs:355 and consumed backing swaps at plugins-effectcraft/crates/engine/src/footage/availability.rs:275. Check before sync and again before history and swap at plugins-effectcraft/crates/engine/src/session/edit.rs:98. |
| FC | plugins-filmcraft/crates/engine/src/lib.rs:1661 increments even via bump_view at plugins-filmcraft/crates/engine/src/lib.rs:1064. Subtracting display revisions at plugins-filmcraft/crates/engine/src/lib.rs:1676 still conflates changes. | Separate playhead and follow-selection at plugins-filmcraft/crates/engine/src/lib.rs:1716. Include consumed rendition changes and mask keys at plugins-filmcraft/crates/engine/src/masks.rs:780. Check after cleanup before plugins-filmcraft/crates/engine/src/lib.rs:1331 and plugins-filmcraft/crates/engine/src/lib.rs:1364. |
| PC | plugins-photocraft/crates/engine-core/src/doc_state.rs:445 increments on selection and view through lines 455 and 464. Selection undo increments at plugins-photocraft/crates/engine-core/src/session/history.rs:45. | Split before side effects at plugins-photocraft/crates/engine-core/src/session/execute.rs:334. Check before child compose, refresh and swap at plugins-photocraft/crates/engine-core/src/session/execute.rs:371. Include authored visibility, masks and pixels. Keep channel eyes and selection separate. |

Replace cur/D19-placement-record-r4.md:75–96 with cur/D44-structured-edits-r2.md:12–55 for long Changes.
Per cur/R44-structured-edits-review.md:94–105 the native counters cause false conflicts.
Keep a single editor publisher. Only validation creates an immutable checked view of native content,
expanded graph, placements, joined heads, members and input generations. Freeze before any derived read.
Recheck after each dependency-changing write before the next read and after final normalization.
Issue increasing serials per incarnation outside history for changed candidates including content undo/redo,
Result joins and invalidated consumed inputs. Burn losers. Refuse overflow. No public advance on failure or no-op.
Retain existing dirty semantics separately. A durable Result-only join dirties without an authored undo step.

Fresh means same live admission, principal, pin, rights and policy epochs, review, consumer and uncancelled
ticket AND unchanged exact witnessed projection plus monotone stamps. Include births, ordered edges, gaps,
negative queries, target fields, write set, affected uses, input ranges, parents and expected Result heads.
Witness selection order, active item, mask, view and locks when relevant. Preserve vacated stamps while held.
Advance affected and dependent evaluation generations even on undo to equal bytes. Refuse incomplete tracking.
Apply this rule at every use including hits and handoff. Rebuild semantic evidence independently of serials.
Check full interpolation support. At instant 38.5, cubic samples 37 through 40 include invalid 40
(fixture indices, cur/R46-peer-inputs-review.md:124–135). Block before commit or cancellation too.

The serial identifies the original frozen input. A changed serial forces scoped comparison.
An unchanged serial never exempts external or live checks. Live evaluation may lend only under fresh scope
and current rebuilt equality. Queues use their own pinned view with live rights, never mutate the live head.
For a Change, take only witnessed operations and private payloads. Under bounded writer ownership recheck
freshness, build on the latest head, validate and compare that entire publication base again at swap.
Never transplant an old project. Strict Result installs require their captured full base and expected head.
No guest work under lock. Discard private history, events, caches and jobs on any failure. No public rollback.

Fixture counts: 500 tracker keys over 120 seconds. Independent B edit survives apply and Undo of keys.
B used in composite or targeted lane edit then Undo refuses. A competing required Result head refuses.
Fail after child cache staging. Expect unchanged public history, head and caches. Revocation blocks a warm hit.
Overlay-only playback repeats no scan. Each distinct dragged candidate needs validation even in merged history.
Arithmetic: 5,000 placements × 2 freezes = 10,000 visits plus as many expected inserts without edges.
8,192 slots × (8 key + 1 control) bytes = 73,728 scratch bytes before padding, reusable between scans.
At 50,000 placements and assumed 7/8 maximum load, 65,536 power-of-two slots × 9 = 589,824 bytes.
See cur/R19e-d19r4-recheck.md:81–103. No latency estimate follows.

## Transfer and delivery

proposed F3 and F7 additions to cur/D19-placement-record-r4.md:110–155 and :184–202.

Select by frozen clipboard, source occurrence and placement. Show label and stack position.
Plan every linked destination, closure, mask, companion, key and required solve before committing any.
On failure or cancellation preserve both sides and history. Burn reservations. Publish no caches.
Name accessible destination, placement, failed lane/port and reason. Say “Nothing changed.”
Offer explicit supported occurrence, narrower selection or new solve only where available. No silent subset.
Refuse unsupported curves, authored roto, timed private State, ambiguous inverse, changed nonlinear or hold map,
unsupported reverse, missing support and cross-editor live transfer. PC stays static. Drop local analysis caches.
A playback-only move keeping its media clock may retain keys. Paired points need matching times and interpolation.
EC uses comp offsets from earliest key, destination playhead and inverse stretch with truncation toward zero
at native scaling steps. Require supported ease and side swap on reversal. Refuse unqualified mappings.
See plugins-effectcraft/crates/engine/src/cmd/effect.rs:1144.

FC presently scales with floating point and falls through on nonpositive source span
at plugins-filmcraft/crates/engine/src/clip_ops/common.rs:194. For Craft use checked signed 128-bit
intermediates and signed 64-bit native tick output (type widths). Compute destination in plus offset.
For scaling require positive spans. Multiply source offset by destination span then divide by source span.
Round magnitude to nearest, ties away from zero, before adding origin. Refuse overflow at any step,
out-of-support or collapsed distinct keys, or divergence from required native mapping. Include masks.
Arithmetic in ticks: offset 1 × 3 / 2 rounds to 2. Offsets 1 and 2 scaled by 1/2 both round to 1, refuse.
Plain copy arithmetic at 24 frames/s on identical source and clock, frame indices expressed as tick multiples:
source in 10, destination in 12, keys 14 and 18 become 12 + (14 − 10) = 16 and 12 + (18 − 10) = 20.
Assume both spans cover all keys and required peer inputs qualify. Preserve values and internal mapping.
Same rate with different footage and required computed tracking refuses the whole batch. No qualified schema.
Future projections require forward mapping once, full exact or bracket support, parent and order equality,
or a verified solve from restart. Matching rate alone never permits transfer.

PC today flattens via plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:346 and saves at
plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:364. That supplies no export provenance.
Keep editable PSD refusal even on bypass. Offer only explicit Export Baked PSD Copy to a new folder.
Candidate profile: lossless RGB, 8 bits per channel (count), fixed sRGB profile bytes, straight alpha,
one raster layer (count) and matching merged composite. Gate until transparent samples round-trip exactly.
Render checked full canvas with proved nested contributors, actual tiles, masks, blend, bypass and conversion.
Independently decode both images against expected encoded samples including transparent RGB, dimensions,
profile, depth and alpha. Reject hidden layers, extra channels, descriptors, links and private payloads.

Publish PSD and detached versioned host receipt by atomic no-replace directory publication on capable carriers.
Sign domain, version, baked-only purpose, issuer, final byte count, SHA-256 of entire PSD, profile and canvas.
Use trusted host verification independent of document data. No path, editable payload or grant in receipt.
Recheck head, rights, cancellation and destination before publish. Fail signing or second decode: publish nothing.
Show “Baked copy · no editable filters” on verified pair. Missing, swapped, revoked or damaged receipt means
“Origin unverified” even with identical-looking pixels. A detached PSD alone makes no origin claim.
A valid receipt attests those bytes were exported, never unique physical file ancestry or current eligibility.
Test changed PSD metadata with unchanged pixels, wrong composite, missing receipt and existing sentinel.
Refuse unsupported atomic carriers. No implicit overwrite. See cur/R19e-d19r4-recheck.md:132–153.

## Proposed replay outcomes

counts: 6 partial or missed breaks of 12 attempts, then 8 lineage sequences.
See cur/R19c-d19r2-review.md:159–162, cur/R19d-d19r3-recheck.md:13–82 and cur/R19e-d19r4-recheck.md:18–25.

| Break | Walk and decisive observation |
|---|---|
| EC-1 F2/F3 | Copy to half stretch → declared tracker State refuses. Timeless control → map group and child IDs before lookup, retime supported keys, edit original and require independent copy. Native renumber alone at plugins-effectcraft/crates/project/src/props.rs:589 lacks map. False declarations remain undetectable from opaque bytes. |
| EC-2 F6/F8 | Duplicate p → install r → undo at plugins-effectcraft/crates/engine/src/session/edit.rs:171 → duplicate q. Require q above p and next record above r. Never attach r to q. Repeat in FC and PC. |
| EC-3 F7 | Inject compact encoding failure at plugins-effectcraft/crates/project/src/item.rs:389 via plugins-effectcraft/crates/engine/src/settings/session_settings.rs:385 and :395 → crash → previous verified bytes, pointer and slot survive. Reject delayed completion after reopen. |
| FC-1 F4/F9 | Restore historical cut → join historical Root before typed extraction at plugins-filmcraft/crates/format/src/project_folder/recovery.rs:205. Max live, historical and retained floors per stream. Allocate new source, placements and records, remap readers and verify sole page beyond native sidecars at :215. G1 refuses. G2 requires qualified re-ownership using independent semantic evidence or fresh computation with new proof. Refuse required restore if only an old owner seal exists, page missing or folder head raced. |
| FC-2 F3 | Select later same-pin occurrence at plugins-filmcraft/crates/engine/src/clip_ops/edit_menu.rs:316 → paste to 3 clips → 1 original + 3 new = 4 distinct occurrences (arithmetic). Paste again to same clip gets fresh IDs. Last mask failure or timed State leaves all targets untouched. |
| PC-4 F7 | Export editable PSD including bypass → refuse before warning path at plugins-photocraft/crates/io/src/smart_map/export.rs:369. Absent file stays absent and sentinel survives. Explicit bake is separate. |

| Lineage | Walk and expected result |
|---|---|
| File twins | Open original with proof → continue. Other identity → fork for editing. Force equal N and numbers across machines. Reject both union orders. Import into third capture with independent source maps. |
| Save As | Stage new fork plus rebased history → conditionally commit → switch all attached views together, retire tickets, leave old queues pinned. Failure before commit leaves original. Ambiguity preserves both and blocks writes. Save a Copy never switches. |
| Backup | Older head fails continuation → validate retained floors and pages → restore as untitled fork to new destination only. Never replace newer primary. |
| Cloud conflict | Open replicas separately → no proven provider ownership means read-only or disjoint fork. Provider replacement before switch fails conditional commit. Never adopt by filename. |
| Read-only promotion | Keep old capture immutable → Make Editable checks current exclusive continuation or offers Save As fork → fresh incarnation only on admission. Cancel stays read-only. |
| Shared windows | Attach to same admission → reserve through shared service → competing whole drafts compare same base → one wins (count), loser burns IDs. Independent open cannot share write authority. |
| Recovery | Load at plugins-photocraft/crates/ui-egui/src/prefs/prefs_ui/startup.rs:183 → validate and fork before install at :190 → untitled baseline. Open primary separately. Old completion cannot rotate slots or clear dirty. |
| Round trip | A → B → A reserves fresh IDs each way keyed by capture, scoped definition and copy. Remap closed peers before lookup. Boundary peer needs authorized exact target or explicit broken state blocking output. Refuse required missing edges. No ancestry lookup. |

Bind pending writes to kind, admission, frozen revision, destination lineage, expected head, slot and epoch.
Serialize adoption with close, rotation and Save As. Refuse a retired completion even on matching path.

## Exact residuals and owners

- Kit and format owners, G1. Freeze frame grammar, bounds, D08/D34 epoch and floor alignment.
  Resolve B9 correction 7 independently of sample row 7. See cur/D19-placement-record-r4.md:230–233.
  Keep new protected carriers fenced from old readers. No legacy composite or preview for protected work.
  Keep unsupported templates, interchange, collection and editable exports closed before writing.
- Editor owners, G1. Prove carrier identity, exclusive conditional replacement, crash-safe floor reservation
  and recovery reconciliation per filesystem. Without those, only disjoint forks or read-only access.
  Exercise every landing in cur/D19-placement-record-r4.md:157–182, including replay and nested refresh.
  Require zero invalid guest calls or cache accesses (count). Measure scans, elapsed time and peak memory.
  Reject uncovered writers. Validate native rounding, reversal and masks before offering those routes.
- Result owners, G2. Verify historical retention and re-ownership. R19d's positive FC-1 remains conditional.
  A valid old owner signature cannot prove a new owner. Keep required computed transfers unavailable pending
  schema, support and fresh proof tests. Recheck grants on restore. Never roll back issuer trust with history.
- Delivery owners, F7 and G3. Prove receipt trust, independent decode and D20 replay per dependency.
  Require G2 for Result inputs and G3 for protected footage. Test damaged declared full versus undeclared full
  and warm stale inputs per cur/D19-placement-record-r4.md:218–228. No positive delivery credit yet.
  These are proposals. No chapter, migration, editor performance or installed behavior is verified.

## Vote sheet

| Decision | Choose | Alternative | Installed editor check still owed |
|---|---|---|---|
| Storage | Native lanes plus small stub and Root | Parallel value store | Missing-pin save, undo and raw round trip |
| Continuity | Proven exclusive continuation, otherwise fork | Rekey every reopen | Signed reopen, twin, alias and crash races |
| Proof | Historical on changed owner unless newly proved | Rewrite signed address | Restore transcript and reject stale owner |
| Freshness | Scoped long work, strict final swap and Result join | Whole-job global veto | Tracker survives B, fails relevant undo and head race |
| Transfer | Atomic supported authored subset | Partial paste | Native clock parity and last-target failure |
| PSD | Explicit baked folder with detached signed receipt | Unmarked flat file | Transparent read-back, receipt swap and interrupted publish |
