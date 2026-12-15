# PK-STORE-r2 · Native lanes and a small placement stub

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-STORE-r2, file written 09:00 UTC, sha256 of
> the original `ae013bc878c1047d…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 09:04 RV2-PK-STORE · w5/RV2-PK-STORE/RV2-PK-STORE-final.md · 331332b9aef5390b · THREAD
> STOPPED. Exact residual for the leads: PK-STORE-r2:162–163 must stage the PC placing.rs:345 cache write (a cache
> shared across documents, source.rs:85,131–150) in the draft until adoption, and move the child check before
> execute.rs:336 (action recording already mutates history there, action_history.rs:90–92). All other sections ready
> for the storage vote. Note: signed PSD receipt contradicts prefer-removal; say whether FC source-handle keys are
> covered. **Delivered, not accepted.** Votes are in the V records; findings in the [register](../../LIMITS.md).

15 December 2026 · PK-STORE-r2 · GPT-6.3 Astra Medium · Archbox · design · home 1ac31f9
EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb
source reading and arithmetic only; nothing built or run

```text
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
w5/RV-PK-STORE/RV-PK-STORE-final.md 3029c5b1089d11f76db850d7d30e957796eb98a0a9261efc3b6ba08905f198b1
w5/PK-STORE/PK-STORE-final.md 9a413ef7c2724e60f735a3947c2a4343a78a0aa38430ac8639e333a7f28ac161
w5/RV-PK-STORE/RV-PK-STORE-m4-break-attempts.md ec50f98a76238956c8cd96a1f65e1e46be2d88321aaa09da945925547a51bb1a
.projectash/design-worker-1215.md 335546c4730634d9ef5570a7f9945d772928069b627fc29673681c2f59e0b3d0
plugins-home/RULES.md 24bdede6a85469f76a1749141ecca3945f212f2f7e26ad844e15f18b416b14a9
plugins-home/STATUS.md 43adac9aab5519378dd43336bc29f4645240a1378602803e31f97d693407c55a
plugins-home/docs/NEXT-WORK.md 534be560210efe7cb2f138cddf7a5732855c59fc7f29c9cf17d7f7649cba3e89
plugins-home/docs/system/plan/design/PARALLEL.md ff5f8b42c5dd1293d9ca1e8d73a769f42cb730c9814053bdbc1bf20e6c4bf754
plugins-home/docs/system/plan/design/QUALITY.md 3ae52c303bfe625596435437e6753488ebfaf1b1c18ce639114b8b564995a6de
```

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

### RV change 1 closed in proposal · format and adapter owners · G1

Extend cur/D19-placement-record-r3.md:302–307. Only a trusted local journal outside the document can
continue N. Require stable carrier identity across replacement, exclusive authority across aliases and
a conditional switch ordered with provider changes. Otherwise open read-only or fork to a capable destination.

- Acquire ownership. Verify the current committed tuple against trusted state. For first creation reserve a
  fresh N and exclusive destination with expected absence. Fence recovery before the first protected edit.
  Before issuing IDs persist each stream's maximum committed, retained, recovery and previously reserved
  floor plus the new reservation, checked for overflow. Never reuse a lost reservation.
- Stage and independently reopen the complete candidate including members. Persist authenticated Pending
  binding operation, carrier, N, old and new generation plus exact manifest/member root for each head
  (old absent for creation), and reserved ceilings. Allow only one outstanding switch per carrier.
  Compare and publish against that exact old head. Durably confirm the trusted record before retiring Pending.
- Restart under exclusive ownership. Verify journal integrity, continuity from prior trusted tuple and floors,
  then query the authoritative committed winner including generation. Exact new with verified closure
  completes confirmation idempotently, even after a crash before journal cleanup. Definitive old with no
  possible late switch retains old or leaves creation absent. Keep burned ceilings in both cases.
  Unknown winner, rollback, missing pages or contradictory evidence blocks continuation, retry and pruning.
  Keep both generations. Never promote by path, matching bytes or newest timestamp.
- Ordinary save keeps N. Only confirmed current primary clears dirty. Reopen issues a fresh incarnation.
  Save As uses creation for a disjoint fork with rebased history. Confirm its own record before switching
  every attached view together. On uncertain switch freeze writes and reconcile before choosing a view.
  Recovery uses an untitled fork with reconciled floors and separate creation on save. No primary overwrite.

Replace absolute local paths in cur/D46-peer-inputs.md:50–65 per cur/R46-peer-inputs-review.md:59.
Store a same-definition target with definition, kind, scoped ID, birth, typed channel and stop.
Expand under the consumer's actual instance path in the captured Root before graph, clock or cache lookup.
Include expanded occurrence in witnesses. Refuse ambiguous cross-scope edges in reused definitions.
External references keep their exact immutable capture and path. Check rights and source anew.
Reject cycles and missing required edges before use. Never resolve by namespace alone.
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
| PC | plugins-photocraft/crates/engine-core/src/doc_state.rs:445 increments on selection and view through lines 455 and 464. Selection undo increments at plugins-photocraft/crates/engine-core/src/session/history.rs:45. | Split before side effects at plugins-photocraft/crates/engine-core/src/session/execute.rs:334. Final swap at plugins-photocraft/crates/engine-core/src/session/execute.rs:371. Include authored visibility, masks and pixels. Keep channel eyes and selection separate. |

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

### RV change 2 closed in proposal · editor and kit owners · G1 and G2

Apply cur/D44-structured-edits-r2.md:82–89 to each public effect. Compare the actual authorized diff and
all witnesses above, including consumed generations, full publication base, expected heads and destination,
in the same serialization order as the effect. Include policy revocation, invalidation, close and cancellation.
A document lock alone cannot enforce this. A preflight check carries no authority through a pause.
A revoke ordered before adoption defeats it. A later revoke stops future use and leaves the completed
operation intact. Refuse any route whose authority or carrier cannot participate in this ordering.

Stage history, dirty state, stamps, serial, cache entries, notifications and pending jobs with the draft.
Install together at adoption. Dispatch prepared events afterward. Enforce the same ordering for Result joins,
cache delivery, queue output, recovery rotation and external publication against their own expected heads.
No speculative observation survives failure. Reserved ceilings remain burned.

Observed early effects and proposed boundaries
- EC validate before sync at plugins-effectcraft/crates/engine/src/session/edit.rs:63. Before :67 redirect
  warp, camera and roto pending lists into the draft. Revalidate dependent candidates before each read.
- PC validate the child before plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:315.
  After crop or translation validate again before :343 encode and :345 private cache insertion.
  Validate before plugins-photocraft/crates/engine-core/src/session/execute.rs:364 mask refresh.
  Revalidate the normalized parent at :371 for adoption. No child publication on that path alone.

## Transfer and delivery

proposed F3 and F7 additions to cur/D19-placement-record-r4.md:110–155 and :184–202.

### RV change 3 closed in proposal · FC editor and PC delivery owners · G1, F7 and G3

Offer only equal-clock unscaled authored copy after qualification. Start with FC scalar linear keys on
identical source, forward unit speed, equal positive spans and complete support. Use checked differences
and sums with signed 128-bit intermediates and signed 64-bit tick output (type widths). Require native
intermediates to fit too. Include every mask key and reject collisions, overflow or unsupported companions.
Plain copy arithmetic at 24 frames/s on identical source and clock, frame indices expressed as tick multiples:
source in 10, destination in 12, keys 14 and 18 become 12 + (14 − 10) = 16 and 12 + (18 − 10) = 20.
Assume both spans cover all keys and required peer inputs qualify. Preserve values and internal mapping.
Same rate with different footage and required computed tracking refuses the whole batch. No qualified schema.
Future projections require forward mapping once, full exact or bracket support, parent and order equality,
or a verified solve from restart. Matching rate alone never permits transfer.
Select by frozen clipboard, source occurrence and placement. Show label and stack position.
Plan every linked destination, closure, mask, companion, key and required solve before committing any.
On failure or cancellation preserve both sides and history. Burn reservations. Publish no caches.
Name accessible destination, placement, failed lane/port and reason. Say “Nothing changed.”
Offer explicit supported occurrence, narrower selection or new solve only where available. No silent subset.
Refuse unsupported curves, authored roto, timed private State, ambiguous inverse, changed nonlinear or hold map,
unsupported reverse, missing support and cross-editor live transfer. PC stays static. Drop local analysis caches.
A playback-only move keeping its media clock may retain keys. Paired points need matching times and interpolation.

Defer EC stretch and reverse mapping at plugins-effectcraft/crates/engine/src/cmd/effect.rs:1144.
Reject scaled FC commands even on apparent agreement. Native unscaled mapping is destination in plus
source offset at plugins-filmcraft/crates/engine/src/clip_ops/common.rs:202. Lines 198–200 divide first.
Arithmetic in ticks with zero origins and final linked destination scaled
- Offset 7 within span 10, destination span 45. Exact 315 / 10 = 31.5 rounds ties away to 32.
- Binary64 (7 / 10) × 45 = 31.499999999999996 rounds to 31. Neither answer may be published.
Require a stated domain and native parity before reconsidering scaling. No guest conversion hook.

Choose durable exact-byte origin for the requested baked marker. Remove the standalone bake command
where the pair cannot be guaranteed. No extra file permissions for authors.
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

Qualify a single local filesystem profile with durable staged directory contents and atomic no-replace
rename within the same filesystem. Verify the issuer and signature against current host trust and compare
the entire byte digest before the ordered rename. Confirm parent durability and reopen the final pair
before reporting success. A crash before rename leaves no final directory. During durability uncertainty
reconcile by read-back, never blindly retry. Only absence or an intact pair is admissible after restart.
An observed half pair fails carrier qualification. Keep positive export disabled until interruption tests pass.
Result dependencies require G2 and protected sources separately require G3.


## Proposed replay outcomes

counts: 6 partial or missed breaks of 12 attempts, then 8 lineage sequences.
See cur/R19c-d19r2-review.md:159–162, cur/R19d-d19r3-recheck.md:13–82 and cur/R19e-d19r4-recheck.md:18–25.

| Break | Walk and decisive observation |
|---|---|
| EC-1 F2/F3 | Copy to half stretch → declared tracker State refuses. Equal-clock timeless control → map group and child IDs before lookup, retime supported keys, edit original and require independent copy. Native renumber alone at plugins-effectcraft/crates/project/src/props.rs:589 lacks map. False declarations remain undetectable from opaque bytes. |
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

### Additional review replay

Desk predictions against w5/RV-PK-STORE/RV-PK-STORE-m4-break-attempts.md:25–41.
Each row names the observation that distinguishes a weaker implementation.

| Attempt | Sequence | Required outcome |
|---|---|---|
| Head split | Confirm H0, reserve, persist Pending, publish signed H1, crash before trust update, restart twice | Authoritative H1 completes once under N with same seal and fresh incarnation. Next IDs exceed both ceilings. Crash before switch retains H0 and burns reservations. Third head blocks. |
| Reused child | Save local matte in P, instantiate Q with different offset, request P then Q then warm P | Read distinct sentinel values red, blue, red. A fixed P path or cache keyed by definition alone fails. Unresolved outer reference refuses. |
| Revoke | Pause after last preflight under writer lock. Order policy revoke before attempted adoption. Repeat for Change, Result and export | Refuse with no publication. Repeat with cancellation and consumed-input invalidation. Reverse order permits exactly one completed effect (count). |
| PC child | Remove required member before render. Restore it and fail parent after successful private cache insertion. Repeat with failed second refresh | Invalid child causes zero render or cache accesses (count). Valid staged child leaves no public cache, parent, history, job, event or dirty change on failure. |
| Tracker | Isolate L, edit independent B and toggle overlay, apply and undo | All 500 keys once (count), then none. B remains. Include B in sampled composite and require refusal instead. |
| Gap ABA | Capture empty interval, insert and delete interior key, compare endpoints | Vacated range stamp changed. No key lands. Race strict Result with independent publication and require full-base refusal. |
| FC final target | Apply equal-clock control then reset fixture. Plan identity first and divergent scale last. Repeat with invalid last mask | Control yields frame indices 16 and 20. Both negative batches refuse before any lane, cache or history change. |
| Receipt | Alter metadata only and reuse receipt. Swap composite or issuer. Interrupt on each side of rename | Changed bytes lose origin. Same bytes moved with valid receipt retain it. Bad composite fails independent decode. Restart sees absent or complete delivery only. |

Arithmetic for fixture rows, 6 + 8 + 8 = 22. No installed passes claimed.

### Grouped dispositions

In cur/D19-placement-record-r4.md:249–266 order per cur/R19e-d19r4-recheck.md:200.
Counts by original label, 4 retain + 9 amend + 2 open = 15. Retain and amend are proposals only.

| Group | Status | Scope |
|---|---|---|
| Prior breaks | Proposal retain | Preserve all six controls (count), conditional G2 FC-1 |
| Native ownership | Proposal retain | Stub and Root |
| Timed data, row 6 | Proposal amend | Equal-clock only |
| Continuity | Proposal amend | Pending and instance-relative binding |
| Landings, row 30 | Proposal amend | Require coverage before opening each route |
| Staging and cost | Proposal amend | Private child and pending work, measure scans |
| Writer and recovery | Proposal amend | Ordered adoption and untitled recovery |
| Heads and support | Proposal amend | Full-base join, no computed transfer |
| PSD, row 12 | Proposal amend | Verified pair only |
| Legacy, row 23 | Proposal amend | F11 damaged-full refusal, preserve F12 |
| Upgrade | Proposal retain | D08 and D34 still prerequisites |
| Row 17 | Open | B9 correction 7 lacks underlying claim |
| Remaining sample | Proposal retain | Rows 14, 16, 26 and 28 remain open |
| Gate split, row 22 | Proposal amend | G1 refusals, G2 records, G3 protected inputs |
| Installed evidence | Open | No measurements or qualified carriers |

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

RV disposition counts, 3 closed by proposed text, 0 refused. See the numbered sections above.
Review source w5/RV-PK-STORE/RV-PK-STORE-final.md:52–89. Storage vote only. No codec or release vote.
Track L-002 and L-047 for storage, L-051 for continuity, L-052 and L-044 for transfer and delivery,
and L-032 and L-045 for replay. No issue closure assumed.

## Vote sheet

| Decision | Choose | Alternative | Installed editor check still owed |
|---|---|---|---|
| Storage | Native lanes, small stub and one Root | Parallel authored store | Missing pin, raw round trip, old reader refusal |
| Continuity | Journaled exclusive continuation | Fork on every open | Crash around switch, aliases, signed H1 reopen |
| Binding | Consumer-relative local target, fixed external capture | Reject repeated definitions | Distinct nested mattes on warm reads |
| Proof | Keep changed-owner seals historical | Refuse all Result-bearing forks | FC-1 sole page and fresh owner proof |
| Freshness | Scoped Change with serialized adoption and strict Result join | Whole-job veto on any edit | Independent B, revoke barrier and child failure |
| Transfer | Equal-clock authored subset only | Defer all timed copy | Last-target divergence, masks and positive control |
| PSD | Durable verified pair on qualified carrier | Pixel-only UI with no origin promise | Transparent RGB, composite, issuer swap and interrupted restart |
