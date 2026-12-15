# D46 r2 · Peer inputs, delta on revision 1

> **Integrator note (Fable, 15 December 2026).** Task D46 r2 (Sol Medium), file written 08:41 UTC. Revision 2, a delta
> on [D46](D46-peer-inputs.md) after [R46](R46-peer-inputs-review.md): a peer is an ordinary input marked with one
> word; rules for duplicate, copy and delete; proposed limits of 8 hops and 3 direct image peers. Writer's count: no
> row routes without a native change. Not reviewed yet. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D46r2 · EffectCraft 212e73e0a0af · FilmCraft 9a5b06ca4b9f · PhotoCraft f488dbacd4bb ·
craft-libs 51a9d4eea55d. Sol Medium design draft; source reading and arithmetic only; unreviewed.

## Author and user

```rust
#[derive(Inputs)]
struct Matte<'a> {
    #[input] source: Image<'a>,
    #[input(peer)] matte: Option<Image<'a>>,
}
#[effect]
fn apply(i: Matte<'_>, out: &mut Tile) -> Result<()> {
    out.write_pixels(i.source.pixels().zip_alpha(i.matte, |p, a| p * a))
}
```

Sketch of the SDK surface, including the pixel loop as a schematic helper. `Image` is the D42 linear RGB image
with associated alpha. Multiply all associated channels by the matte alpha, or pass source through when unbound.
Count: 9 nonblank sketch lines, 1 peer declaration line, 1 added word and 1 added author concept (a picked input).
Count: 1 user concept (the Matte pick), 2 added concepts across author and user, versus R46's count of 12.
The user picks B under Matte in the effect controls. It updates live and shows B's label. Clear returns to no
matte. A missing peer shows “Matte missing · Pick again” and bypasses this optional effect in preview and export.

| Default | Meaning |
|---|---|
| Stage | Content: masks and effects through the peer's output before its ordinary placement and stack blend. A track target is an explicitly isolated placed track output. |
| Clock | The reader's shared comp/sequence instant, mapped forward through this peer instance; PC uses the document still. |
| Space | Centre fit in the reader's working grid, retaining aspect and pixel aspect, aligning content centres and preserving logical size. Resolve geometry, actual grid, phase and alpha/colour with D42. |
| Sampling | Presentation hold for discrete picture samples, bilinear in associated linear values for spatial fit. Evaluate peer clocks and animated stages at the request anchor. |
| Edge | Clear spatial border with the complete filter weights. A temporal gap or time outside the declared offer is unavailable. |
| Requiredness | `Option<Image>` is optional. `Image` requires coverage. `None` means explicitly unbound. A lost optional peer bypasses the effect at the host and retains its repairable binding. Other admission failures surface with a named cause. |

The three override words (count) are `stage` (e.g. `Source`, `Masked`, or qualified `Placed`),
`fit` (e.g. `Stretch` or `Tile`), and `sample` (e.g. `Exact`). Type spells requiredness as for ordinary inputs.
Version the preset, including the clock, edge, and conversion recipes. Custom named composite or data offers
carry their own qualified signal and geometry. Per R42, the D42/D41 return-profile reconciliation is still owed.

## Binding and native owners

A port saves a sibling native occurrence ID and stage relative to its own comp, sequence or PC document/Smart
Contents definition, plus record and channel when applicable.
Duplicate A alone in that definition and A′ keeps B.
Duplicate both and A′ reads B′ through the capture map.
Copy into another document and remap captured peers to fresh destination IDs, leaving uncaptured peers unresolved.
Nest A without B and complete the nest with an unresolved binding, with the same optional bypass or required
output refusal at the new location.
Delete B and retain a broken binding under an optional bypass or required refusal, and undo restores B's
exact target in the restored edit.
Read a hidden, non-soloed, shy, or locked B in isolation, independent of those switches, and keep its authored
stage, coverage and underlying authority checks.
Stack order is immaterial, and each use of a reused definition resolves its own B, time and geometry.

Publish the staged edit, D19r4 capture map and expanded graph together, checking incoming edges on moves.
Same-scope includes same-definition paste from a live checked capture that still names the identical B.
Imported unresolved references retain repair information but cannot bind to matching names, indices or bare IDs.
Foreign linked nests remain isolated roots. Instance paths belong to resolution and receipt evidence. The
initial offer permits sibling selection and host-bound native endpoints. It withholds user-authored live
cross-scope edges. D19r4 timed transfer checks are independent: required aligned lanes/results with
unsupported maps or missing companions refuse the transfer. An optional peer left across the boundary takes the
unresolved state described above. Closed native captures can be imported as assets with their own authority.

Check the expanded stage DAG, including nested native routes, producer dependencies, transition endpoints
and interval contributor unions, before activation or topology change and again on resolve. Reject a self
pick and a return path across stages, clocks or nesting. Native earlier-prefix input is a separate host
operand. Show the port, candidate and offending path, keep the previous binding on a failed pick. A later
topology edit that would create a cycle refuses atomically. A peer stage with a missing or unapproved effect
refuses that stage. Keep D46's actual-stage invalidation: mask changes affect Masked/Content, motion affects
placed reads that use it, and changed bytes under the same ID still invalidate.

| Editor | Current owner and behavior | Native delta |
|---|---|---|
| EC | Effect property owns the keyable layer value at `plugins-effectcraft/crates/keyframe/src/value.rs:315`. Duplicate relinks parents/native mattes at `plugins-effectcraft/crates/engine/src/cmd/edit.rs:91`; comp copy maps layer values at `plugins-effectcraft/crates/engine/src/cmd/project_items.rs:254`. Delete clears layer values/keys at `plugins-effectcraft/crates/engine/src/cmd/edit.rs:267`. Lookup is per comp at `plugins-effectcraft/crates/render/src/fx_host.rs:70`. | Persist relative ports on the effect placement. Capture/remap through copy, precompose and undo; retain the new port's broken identity through delete. Extend `plugins-effectcraft/crates/engine/src/cmd/layer/timing.rs:541` for the new closure. Add bounded Source/Masked/Content evaluation at the requested peer anchor in the render host, replacing the guest delta path at `plugins-effectcraft/crates/effects/src/plugin.rs:674`. |
| FC | Clip effect stack at `plugins-filmcraft/crates/project/src/track.rs:87`; matte is an ordinal choice at `plugins-filmcraft/crates/project/src/effect.rs:846`. Deleting tracks shifts that lookup at `plugins-filmcraft/crates/engine/src/sequence_tools.rs:968`. Track render bypasses enable filtering through `plugins-filmcraft/crates/render/src/vfx.rs:153`. | Save scoped ClipId/TrackId targets with effect or cut payload; use stable track identity at `plugins-filmcraft/crates/project/src/track.rs:299`. Remap on paste/nest at `plugins-filmcraft/crates/engine/src/commands.rs:5001` and `plugins-filmcraft/crates/engine/src/commands.rs:5076`. Resolve current clip/transition coverage of an isolated track at demand, independent of reorder. Empty track intervals have no coverage unless explicitly offered as clear. |
| PC | Outer SmartFilter at `plugins-photocraft/crates/doc/src/lib.rs:702` captures Displace pixels at `plugins-photocraft/crates/engine-core/src/filters.rs:483`; layer clone carries those pixels at `plugins-photocraft/crates/doc/src/lib.rs:893`. | Add outer filter placement IDs and saved live LayerId peers for the new route. Resolve stages via bounded isolated rendering near `plugins-photocraft/crates/compose/src/render.rs:450`. Rekey layer transfer at `plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:719` and embedded conversion at `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:281`. Existing captures remain snapshots. |

## Bounded work

Build the peer demand by inverse mapping the reader's region and scale, adding only declared spatial
support and the actual resampling taps. Clip to valid peer coverage. Nested and native stages propagate the
bound. Charge decoder block or frame granularity explicitly if the admitted route requires it. A port may
declare a larger bounded region or finer scale, shown in inspect and reserved before any work. If a native
stage needs a full raster, only admit it when that demand was declared and fits its reservation. The reader
never silently promotes the request. A cold hidden peer takes the same route as a visible peer cache miss.

| Limit | Derivation and enforcement |
|---|---|
| 8 peer hops on a dependency path (count) | Launch limit uses the current EC depth threshold and FC nesting threshold as references. EC's actual guard is `depth > MAX_FX_DEPTH` at `plugins-effectcraft/crates/render/src/fx_host.rs:72`, threshold 8 (count) at line 60. FC's threshold is 8 (count) at `plugins-filmcraft/crates/render/src/lib.rs:64` and its guard is at `plugins-filmcraft/crates/render/src/lib.rs:250`. Count edges from the consumer, including peer demand through native nesting, and keep native nesting limits independently. |
| 3 direct image peers per node (count) | 2 endpoints + 1 extra matte (arithmetic). The cap includes host endpoints and upstream nodes' peer ports. |
| 24 distinct additional image demands per requested root tile/instant (count) | 3 × 8 = 24 (arithmetic), an independent launch cap, since branching can exceed a product at this depth. Count distinct stage, canonical support, geometry and quality demands after exact deduplication, including distinct temporal samples upstream. Native internals and record projections also spend the root resource reservation. |
| Shared readers | No cap on the number of placements that can refer to one producer. Each request pays for its projection and admission. The scheduler caps total in-flight bytes and work across roots. |

Validate static hop and direct limits before accepting a bind or structural edit. Admit actual support and
cumulative resource cost against the per-demand cap and host reservation before dispatch; if it cannot be
bounded, refuse. Hit a limit and name the offending port, budget and path in preview and export. Preserve the
last checked binding when editing and refuse incompatible captured plans before rendering. Require a deliberate
repair, such as rendering an intermediate to a native asset. A budget failure never masquerades as absence.

Charge the initiating reader's render ticket for uncached peer work, projected pixels, ancestor work, checks,
transfers and peak live buffers. A shared in-flight demand has one work charge to its admitting ticket, a backing
reservation for its lifetime, and per-reader validation, projection and lease costs. Dedup keys include quality,
region, support and backend. Tracker computation stays charged to its producer Job. No solve runs from a read.

Cold-peer arithmetic inputs: 3840 × 2160 full demand, quarter scale gives 960 × 540, reader tile 240 × 135,
1 sample of halo on each side, 16 bytes per pixel. A matching-grid tile needs 242 × 137 × 16 = 530,464 bytes;
a full-scale image needs 3840 × 2160 × 16 = 132,710,400 bytes. These are single buffer byte counts; neither
includes decode, conversion, peer effect scratch or resident parents. Check all of those in admission.

Chain inputs (counts): 100 layers = 70 ordinary + 30 readers; each reads the same tracker, and readers after
the first read the previous layer's Content. Before admission, 30 − 1 = 29 peer edges on the longest path.
Roots through E9 need at most 8 hops; E10 through E30 number 30 − 9 = 21 over-limit roots (arithmetic).
Reject the candidate graph as a whole. In incremental chain order the first offending link is E10 → E9.
For the rejected graph, R46's comparison arithmetic is 30 guest evaluations with equal peer/composite demands,
up to 30 + 29 = 59 if each peer demand differs once; 30 projections and 0 repeat solves, and 30 + 29 + 30 = 89
logical result/lease/projection entries in that schedule. With flattened upstream lists there are
29 × 30 ÷ 2 = 435 ancestor items. Fold ordered immediate parent keys and independently validate consumed parents
under D40; the chain has 29 immediate picture edges (count). An L1 change or a retrack touching the support of
every reader reaches all 30 readers in this hypothetical graph (count). These are schedule counts, not a
general bound for tile or temporal expansion. Native EC's recursive guard rejects the deeply nested lookup.

## Authority in the existing families

Count: 6 families, Document Read (R), Propose, Edit, Media Read, Files and Clipboard. A picked picture is a
slot input. The host's picker is consent for the indicated target, stage, reach and purpose in the declared
offer. A native endpoint is supplied with cut admission. The host issues the bounded lease, with no guest
directory access or new consent sheet for pick, legal duplicate, or paste. For a whole-track pick, inspect
names the isolated track output and covered interval. A later clip within that scope changes the contributor
receipt and triggers graph and input admission, with no renewed prompt. The choice stays bound to that track.

A foreign placement's published record is the single additional grant case for these reads. Use R scoped
to the selected record, channel, support, purpose and reader entry, even within one package. The host's record
picker presents and captures that scope. Own record inputs follow the owning entry. A host-registered schema
is required for published typed channels. A save or transfer carries the binding, and the destination checks
its own live grant. Revocation closes warm reads and blocks in-flight publication. Consumer peer leases confer
no general Media Read or Edit. A guest-authored change uses existing Propose/approval or scoped Edit; Files
and Clipboard retain their existing gesture rules. Upstream execution still needs its own live admission.

## Time on another cadence

Use a shared anchor and map forward once through the peer's time edges under D13a. Evaluate the named
stage's animation at its mapped anchor. Select the sample whose verified half-open presentation support
contains the mapped media instant, after determining boundary side through holds and reversed segments.
VFR uses witnessed support. A hole stays a hole. Still images have declared still support. `sample = Exact`
requires a witness at the actual mapped sample timestamp for discrete legs, and refuses the named port on
a mismatch, even on an optional port once bound. Show “No exact matte frame here · Use presentation sampling
or pick a matching source.” Continuous stages still evaluate only qualified clocks. Any explicitly offered
consumer-local offset needs a uniquely resolvable shared anchor, with ambiguous inverse refused.

Fixture arithmetic with zero origins and matching spans: reader 30 fps, peer 24 fps. Reader frame indices
0 through 4 map to peer ordinal positions 0, 4/5, 8/5, 12/5, 16/5. Presentation hold selects 0, 0, 1, 2, 3
respectively. Exact succeeds on the aligned starting frame only (1 success and 4 refusals, counts).
At reader frame 3 and peer speed 2×, anchor 3/30 s maps to 1/5 s, or 24/5 peer frames. Hold selects peer
frame 4 at 4/24 s, and Exact refuses. Peer effect keys use the correct mapped stage clock at the request.
Use unequal stage colours and coded frames to catch lookup on the consumer clock.

## Shared results

Keep the document record table, host-owned schemas, typed projected `track.at`, and D46's per-key provenance.
Record identity carries owner, producer/entry pin, channel and schema. Capture a head plus its pending support
state. Resolve actual support first, including cubic brackets, held or propagated samples and their parent
dependencies. Any used sample overlapping the staged dependency expansion reports Computing. Every other
used sample must be independently eligible against current D40 inputs and permissions, including after
cancel. Fold used chunk keys, weights and projections, with the head key used only when observable or when
the whole span is an input. A new unrelated head alone need not invalidate a reader. Publish a coherent
validated manifest atomically against expected head and current inputs. Historical preview may show a badge.

Falsifier inputs (fixture arithmetic): retrack sample indices 40–60 after a mask edit. Query at 38.5 uses
cubic support {37, 38, 39, 40}. Sample 40 is inside the pending set, so the whole read is Computing.
A hold that consumes an affected sample has the same outcome even if its request instant lies elsewhere.
The same changed support remains stale after cancel until independently proven valid or retracked.

Export waits for a captured in-flight retrack needed by a consumed sample, up to a proposed 5 s per export
preflight (time budget, shared across records). The queue shows “Waiting for tracking · Cancel.” On validated
commit against the captured inputs, acquire a new coherent head and rebuild support before writer admission.
On timeout, conflict, cancel, stale support or missing producer, report the placement, record and first bad
support and refuse export. Never publish frames from mixed heads. Unaffected valid support can export
without waiting. Native key adoption verifies the whole used support and preserves hand edits and tombstones.

An uninstalled tracker leaves its record and provenance in the document, marked “Tracker unavailable ·
Reinstall pinned version.” Live lookup, adoption and export refuse because D40's current producer pin and
authorization cannot be qualified. Existing adopted keys remain authored data. Reinstall the exact producer,
restore authority and recheck the consumed closure; a new pin does not bless the old record.

## Combined placement

- Keep the native cut slot and chronological `from`/`to`, independent handles and coverage, and one direction operation.
- Full mixes consume originals once. Ordinary overlays emit only their own contribution.
- Keep cut bundles, trim and angle edits native, revision-checked and atomically adopted with their linked ranges.
- Keep multicam's source-sequence and clip-angle owners; peer ports alone carry neither switches nor audio policy.
- PR072 gap: peer pixels feed the reference; side-by-side sample/drag and active-shot grade still need native UI.

Cut qualification goes through `plugins-filmcraft/crates/edit/src/transitions.rs:60` and
`plugins-filmcraft/crates/render/src/lib.rs:263`. Retain D46's AE003/PR063 cut witnesses and D07r3's
chronological endpoints plus direction. PR072's crosswalk first token places it in Peer, with a panel or
equivalent native surface as its first unmet workflow requirement.

## Row ledger

Read 200 rows per crosswalk (count) in XAE, XPR and XPS. Filter `gap` and `routed-native-change` and apply
GAP1 precedence (EC/FC first token, PC first matching rank). Verified the case block against the 300 unique
IDs (count) in the committed `cases.tsv` at 1ee6f19. Exclude unknown T-AE-003 and T-PR-010. R = ranked,
C = case, B = both blocks (2 rows, count). Each status grades the assigned blocker. Native means a named
native change has a route on paper. Gap means a missing prerequisite or first capability survives.

| Board | Routed | Routed with named native change | Still gaps | Total count |
|---|---:|---:|---:|---:|
| Peer | 0 | 21 | 11 | 32 |
| Combined | 0 | 6 | 13 | 19 |
| Analysis | 0 | 5 | 20 | 25 |
| All | 0 | 32 | 44 | 76 |

| Board | Status and count | IDs | Native change or surviving blocker |
|---|---|---|---|
| Peer | Native 8 | AE029 R, T-AE-009 R, T-AE-015 R, AE031 B, T-AE-090 R, T-AE-094 R, T-AE-102 R | EC U1 bounded staged reader and relative remap. AE031 requires separately qualified flat Data depth input, with EXR acquisition still unverified. |
| Peer | Native 1 | AE004 C | EC staged reader plus U4 held picture and distinct presentation-time masks with explicit covered time-map proof. |
| Peer | Native 1 | PC114 C | PC isolated Smart Object layer stage and linked-content revalidation. A changed link without proof refuses derive before edit. |
| Peer | Native 5 | AE001 B, AE085 B, AE003 C | EC U5 comp-owned endpoint slot with independently placed stacks and qualified common grid. |
| Peer | Native 6 | PR034 B, PR063 B, PR065 B | FC cut slot, isolated stable matte/endpoint targets, retime and qualified per-side handles. |
| Peer | Gap 3 | T-AE-089 R, AE010 C, AE068 C | U6 bounded backdrop/subset ownership is missing. |
| Peer | Gap 3 | PR049 C, PR057 C, PR072 C | Stereo registration with occlusion, depth acquisition/profile, native sampling/grade interaction respectively. |
| Peer | Gap 5 | T-PS-019 R, T-PS-022 R, PC101 B, T-PS-023 R | Editable Smart Contents refresh/replacement, document structure and resumable batch adoption. |
| Combined | Native 6 | PR064 B, PR066 B, PR068 C, PR069 C | FC cut slot with qualified per-side handles, half-open ownership, direction, and pre-writer coverage validation. |
| Combined | Gap 11 | T-PR-011 R, T-PR-012 R, T-PR-001 R, PR020 B, PR021 B, PR022 B, PR023 B | Cut-relative transaction supplies a start. Exact linked bundles across title, overlay, audio and trim plus controller persistence remain unqualified. |
| Combined | Gap 2 | PC105 C, PC122 C | Local asset sequence/view adoption and permissioned pack search/replacement, respectively. |
| Analysis | Native 3 | T-AE-002 R, AE048 R, T-AE-100 R | Publish an existing EC tracked-point lane as an attested channel and project its valid samples. Track command ownership starts at `plugins-effectcraft/crates/engine/src/cmd/track.rs:228`. Rows start from a tracked centre, matte or null; this carries their motion to the reader. |
| Analysis | Native 2 | PR013 B | FC tracked-mask channel/stamp and checked overlay Motion adoption, preserving manual changes. Native tracker and media-clock seam at `plugins-filmcraft/crates/engine/src/masks.rs:613` and `plugins-filmcraft/crates/engine/src/masks.rs:638`. |
| Analysis | Gap 5 | T-AE-023 R, AE035 R, AE006 C, AE007 C, AE011 C | Need qualified colour-occlusion, skin, planar-corner, moving patch, and deforming-grid producers respectively. AE006 has a projection and rebake contract, while the native camera solve provides a precedent for ownership and stamps. |
| Analysis | Gap 4 | PR011 B, PR015 B | Qualified audio beat extraction and linked cuts/marker adoption; multicam/audio segmentation plus native angle/cut edits, respectively. |
| Analysis | Gap 11 | PR042 B, PR044 B, PR045 B, PR056 B, PR060 C, PR032 C, T-PR-007 R | First need producer algorithms for skin, shutter correction, panorama, face occlusion, still framing, tracked selection and gyro stabilization respectively. |

Counts: EC/FC/PC are 17/9/6 for Peer, 0/17/2 for Combined, and 8/17/0 for Analysis.
Peer's conditional ceiling is 8 + 1 + 1 + 5 + 6 = 21 rows (arithmetic), including U5 and the FC cut slot.
A row can still have unqualified algorithms, conversions, writer behavior or final workflow after its blocker
advances. Demonstrated plugin capability here is 0 rows (count).

## R46 dispositions

| R46 section | Disposition | Finding closed or retained |
|---|---|---|
| Native behavior | Accept + add bounds | All three saved forms and copy failures are accounted for in Native owners; add both native depth guards. |
| One saved binding | Revise | Relative IDs, defaults, one pick, fitting, repeat nests and scope repair. Sequences 2b/2c and 4 defined. Sequence 3 optional bypass preserves ordinary export; 7 nests with explicit repair. The DAG keeps 1, 2a and 8 defined; the capture map keeps 5 and 6 defined. |
| AE003 and PR063 | Accept | Keep independently editable AE003 endpoints and PR063's isolated third matte. Confirm matte-only change after a warm render. |
| Combined placement and multicam | Accept | Native ownership, cut support and direction stand. PR072 is a separate interaction gap. |
| Shared analysis | Revise | Sequence 11 gets unavailable producer behavior; 12 gets a bounded wait, fresh check and refusal on failure. |
| Native key update | Accept | Keep projected range, provenance, manual edits and deletion tombstones. |
| `track.at` | Accept | Keep producer-clock sampling and grid projection, including refusal of ambiguous inverse for adoption. |
| Validity and authority | Revise | Sequence 10 checks every consumed sample, including cubic and hold. No new grant family or track-contributor prompt. Foreign records use R. Sequence 9 gets hold, exact refusal and named fit. |
| Cost at UHD | Revise | Cold/hidden peer at reader region and scale; propagate and reserve limits. Bound hop, direct and total distinct demands. Recompute the chain and use folded parent keys. |
| Reach by row | Revise | Cap Peer at the conditional 21 (count), name PR072, list every board by block and make producer deficits explicit. |
| Fixtures | Revise | Include hidden preview, deep chain, cubic bracket, missing producer and same-comp duplicate. |
| Exact amendments | Revise | Replace the affected snippets below. D06 and D07 endpoint, native projection and key work stand subject to these shared rules. |

Count: 5 accepts including the native bounds addendum, 7 revisions, 0 blocks. This is the writer's
disposition of R46. Independent confirmation of the delta remains open.

## Amendment text

**D04 §1, replace the peer declaration/resolution insertion.** An ordinary input marked `peer` accepts an
editor-picked slot lease. Save the sibling ID and stop relative to the owning definition; resolve it per
instance. Use Content at the shared request instant with reader-grid centre fit, presentation hold, clear
spatial edges and staged supply as declared by the input type. A lost optional peer bypasses the effect
with a repair badge; required peers refuse. Remap the captured closure atomically and keep uncaptured
boundary bindings unresolved. Check the expanded DAG, support and bounded reader-charged demand before
leasing. Native endpoints supply their bindings at slot admission. Host receipts seal the actual support.

**D13br3 §2, replace the Peer images and records cell.** The trusted picture picker supplies the slot
lease scope. Save the relative binding and resolve under that scope at each request. Cross-placement
published record reads use R scoped to the selected record/channel/support and reader, with live
authorization independent of saved content. Host-owned endpoints, checked record schemas, own-slot
inputs and Edit retain their existing authority.

**D22 §§4–5, replace lookup and publication rules for affected support.** Determine coverage and
eligibility for every actual consumed sample and parent at one coherent record head. A consumed pending
sample yields Computing. Export waits within the shared preflight limit for admitted work, rebuilds
support on verified commit, and refuses if still ineligible. An uninstalled producer leaves saved
provenance readable as history and blocks live sample supply under that pin. Atomic head publication
and provenance-checked native adoption retain independent transaction and authority checks.

## Falsifiers and open items

Count: 12 proposed fixtures. Run through normal preview and writer paths wherever the route has both.
No fixtures ran for this draft.

| Fixture | Falsifies |
|---|---|
| Repeat a nested definition, with distinct per-instance clock/geometry; attempt direct Source self and indirect cut/record return path | Absolute saved instance path, incomplete cycle check or previous binding overwritten |
| Pick B above and below A, hide, solo elsewhere, mark shy and lock B; demand only the scaled preview tile | Visibility-gated read, full-size hidden peer, ignored ROI or clipped valid halo |
| Duplicate A alone, then both; change only B′; copy both to a colliding destination, and include an unselected donor | Remap to original, collide on bare ID or retain an uncaptured foreign target |
| Nest A alone, delete B, add namesake, save/reopen, undo; test optional and required | Refused nest, silent retarget, missing bypass or required-output refusal, lost undo |
| Assemble the 30-reader chain, grow direct dependencies beyond 3, then branch distinct demands beyond 24 (counts) | Graph admission without limits, double charging equal work or partial graph acceptance |
| Run the 30/24 fixture and mapped retime above with distinct stage colours and frame codes | Implicit exact or nearest selection, wrong clock, changed preview/writer time |
| Retrack through the cubic bracket and a held sample; cancel and read again | Stale read at the span edge, stale acceptance after cancellation |
| Export during Computing, then commit in time, time out, and change inputs mid-wait in separate runs | Mixed record heads, naked fallback, wait without rechecking |
| Uninstall the pinned tracker, reopen, try a warmed read and render; then reinstall exact pin | Cache-hit bypass of producer eligibility or destruction of the saved record |
| Warm a record reader and revoke R during export; add a legal clip to a picked matte track | Publication after revocation or unnecessary re-consent to a contributor change |
| Warm AE003 and PR063, animate only the matte or one endpoint; reverse, reorder, and exhaust one handle | Stale peer, numbered track target, double reversal, or cloned unsupported frames |
| PR013 projected overlay Motion: retime through a hold, hand-edit and delete keys, retrack and undo | Ambiguous inverse accepted or manual edits resurrected/overwritten |

Unverified: SDK syntax and primitives, runtime/writer enforcement, decoder ROI and scale support,
resource and wait limits under real scheduling, D42/R42 signal-return reconciliation, qualified native
and producer adapters, and all row delivery claims. Native behavior is source reading. The workspace also
contained other concurrent design drafts; this delta used the named inputs and committed case set.
