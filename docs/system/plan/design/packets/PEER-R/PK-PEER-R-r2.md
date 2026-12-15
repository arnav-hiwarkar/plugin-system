# PK-PEER-R-r2 · D46 r3 · Peer input revision delta

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-PEER-R-r2, file written 09:04 UTC, sha256 of
> the original `18c781afe102786d…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 09:05 done PK-PEER-R-r2 · w5/PK-PEER-R-r2/PK-PEER-R-r2-final.md · 18c781afe102786d · D46
> r3 delta (built on w5 writer copy, diff kept): 3 changes closed on paper: lost optional peer → None; native edit
> lands and breaks newest binding; shared work survives cancel while a reader remains; FC UHD = 1 peer render over 256
> tiles. Replay 4 same, 4 refused; 21 conditional peer rows. Residual: keeps 5 s export wait vs D06 immediate refusal.
> **Delivered, not accepted.** Votes are in the V records; findings in the [register](../../LIMITS.md).

15 December 2026 · PK-PEER-R-r2 · Sol 6.2 Medium · Mac · design.
Editor pins: EffectCraft 212e73e0a0af, FilmCraft 9a5b06ca4b9f, PhotoCraft f488dbacd4bb.
Input SHA-256 digests follow. Source reading and arithmetic only; nothing built or run.

- `pk/PACKETS.md`
  0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445
- `cur/D46-peer-inputs-r2.md`
  93332928c9664e0edb27a6d2c8007e0209bffe2b4f307ee64de0a0dced85ba57
- `cur/R46-peer-inputs-review.md`
  39e198231594da6d3241fa4a5a0bd55f6512475db59527167da38843e2638971
- `cur/PK-PEER-R-final.md`
  637caaa42e4928601af72e279892db0f970af5b622dd0ec93a09d4867816c914
- `cur/D04-contract.md`
  4e20d1182b48835386bc16ef4aae3b77c49068a4f1c518776bfe1027337f28b9
- `cur/D04-contract-r3.md`
  52645a8eb2d5255a937c9950c1e696e673d4b5cbd55df43f3abf5b1dee02d553
- `cur/D22-derived-data.md`
  06c1f13d6e61f4903842ea3944fbbbac5285550f2e8e3a9c5f416436f79a302a
- `cur/GAP1-capability-packages.md`
  c3912eeaabfefd331ddc4876e5089dcb8a8154a46f1a93c644c5befc2a87e00e
- `cur/cases.tsv`
  2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23
- `w5/D46r2/D46-peer-inputs-r2.md`
  79caf5c14390712add3fe83fc3583bd83e6da15c8e5fab0a6693f4add38b5bca
- `w5/PK-PEER-R/PK-PEER-R-final.md`
  637caaa42e4928601af72e279892db0f970af5b622dd0ec93a09d4867816c914
- `w5/PK-PEER-R/PK-PEER-R-m1-citations.md`
  f31153d194ba26dfa3d2b6865be7123679695e1f2561fc632045d79aafdc2106
- `w5/PK-PEER-R/PK-PEER-R-m2-numbers.md`
  147e4e0d17c5c58ab3a81281b46cad4dab2721bc0d16d562f3d07fbaa875de0f
- `w5/PK-PEER-R/PK-PEER-R-m3-replay.md`
  92bd1b2b57a9f42b75ef2f4a72e14b49e8c05593e671107b4c565430b56d53a8
- `w5/PK-PEER-R/PK-PEER-R-m4-breaks.md`
  8878f45936504376a8935fc6f769552520f6724668d203747b9b8fc1207747e6
- `w5/PK-PEER-R/PK-PEER-R-m5-simplicity.md`
  f12cdd51436508f5b3d4c180e2e9bca7ff1cc1bfb9b99feb3f7f8cca954c478d
- `w5/XAE/XAE.tsv`
  4aa570a4723f70d5fb96ae6de0ddc57e8ea63fa8d2411837d0cb8260b2dc35f9
- `w5/XPR/XPR.tsv`
  76aa80ae6a807cdf00732b805cad165f28f7842b961f28bc13fe3fb8ee529c5a
- `w5/XPS/XPS.tsv`
  0100f8b7f0e6e48133033746ff641dc1fe47970f16507678301ae678e92f9e13
- `cur/D06-effectcraft-r3.md`
  76855fdef7616c846e41e4afc321a3e70229b92ddd96a35461c0b83288f35dad
- `cur/PK-REG7c-m3-peers-output-models.md`
  764631a3b3514e93f67e65a36e69cb36193cace2b92c82777e6009495549d409

## Basis and disposition

Use `w5/D46r2/D46-peer-inputs-r2.md` as the base. The input diff records two FilmCraft citation fixes,
three short wording edits, and additions for row reach, prior review, amendments and fixtures. The independent
review used `cur/D46-peer-inputs-r2.md`; its final matches the w5 review byte for byte.

| PK-PEER-R required change | Status on paper | Apply in the w5 base |
|---|---|---|
| 1 · One optional-input path and native cycle handling | Closed | Replace Author and user lines 23–25, Requiredness and overrides at 34–37, delete/nest wording at 48–51 and topology rules at 65–70 with “One optional-input path” below. Use the launch sampling rule at 142–156. |
| 2 · Shared demand and normalized region | Closed | Replace Bounded work limits/charging at 88–104 and the native EC parity claim at 121 with “Canonical work and independent settlement.” Append the work rows and replay F-B4/F-B6. |
| 3 · Paper trail | Closed | Keep w5 nest/render anchors, correct PR072 at 196–197 and EC guard wording at 121, and apply the explicit hop, coverage and amendment text below. Update the copied R46 dispositions and falsifier wording to use the r3 rules. |

The picked matte has one added author concept, 6 user-visible concepts and no grant family (counts).
The ledger credits 21 conditional peer rows, 5 conditional shared-analysis rows and zero demonstrated
plugin capabilities (counts). Design closure is ready for the two leads to vote. V8 requires choosing a
shared export policy before coordinating D06 and D46/D22. The source evidence describes the pinned renderers;
the adapter behavior and fixtures below are proposals.

## Closed 1 · One optional-input path

**Author and user; defaults; binding; amendment text.** Clear removes the binding. A lost optional binding
passes `None` to the guest in preview and export and retains the binding with “Matte missing · Pick again.”
In both cases the guest decides the fallback. A required lost peer refuses with the named port and cause.
A cycle-broken binding uses the same unresolved path, with “Cycle · Pick again.” Denied authority,
unsupported stages, over-budget work and unavailable coverage on an otherwise live binding keep their named
refusals. Delete and uncaptured copy or nest keep repair information. Undo restores the exact saved binding
and identity in the restored edit. A namesake cannot silently take over.

Reject a new pick whose expanded stage graph has a self-edge or a return path. Keep the previous pick and
show the port, candidate and path. When an otherwise valid native edit creates a cycle, land the edit and
mark the newest live plugin binding on that cycle broken in the same native transaction. Use the
binding's creation or latest repick order from the native edit. Copies are new bindings; moving a placement
does not repick it. Persist the binding order with its saved state. Resolve ties by stable placement and port
order. If cycles remain, break the newest binding among the
remaining cyclic edges and recheck to acyclicity before publishing. Native edges are never candidates for
this repair. Save and reopen keep the broken marker. Undo restores the incoming bindings with the edit.
The host still checks the expanded graph at resolve and before publication.

The ordinary matte stays at 9 nonblank sketch lines, 1 peer declaration line, 1 added attribute word and
1 added author concept (counts). Only `stage` and `fit` can override its peer preset at launch (2 words,
count). Using the review's counting rule, the review baseline has 7 user-visible concepts (count):
pick/Clear, broken peer, rejected pick with path, Computing, Exact refusal, Waiting for tracking and Tracker
unavailable. With Exact deferred, the delta has 6 (count). A post-edit cycle uses the existing broken
binding. There is no ambient access or new permission; the picker supplies the scoped picture lease.

## Launch sampling

Presentation hold selects the sample whose witnessed half-open support contains the mapped instant.
Keep VFR support, reverse and hold boundary side, declared still support, gaps, interpolation for spatial fit,
and mapped stage animation. Defer `sample = Exact` from the first peer release; qualified host endpoints
keep their existing per-side handle and support contracts. With zero origins, 30 fps against 24 fps maps
indices 0 through 4 to 0, 4/5, 8/5, 12/5, 16/5 peer frames and selects 0, 0, 1, 2, 3 (fixture arithmetic).
At reader frame 3, 2× maps 3/30 s to 1/5 s, or 24/5 frames; hold selects frame 4 at 4/24 s (arithmetic).

## Closed 2 · Canonical work and independent settlement

Normalize each mapped producer region with its actual support to the admitted route granularity before
reservation and deduplication. The key names the producer occurrence and stop, folded dependency identities,
actual time and consumed support, canonical producer region/scale/grid, quality, and backend. Tile crop,
reader fit and projection remain per-reader costs and use their own validation. Two requests share only if
this producer work key agrees and each reader can acquire a valid lease. Granularity never grants an
undeclared enlargement. Full-frame cost must be explicitly offered and admitted against the root reservation.
One admitted frame plan retains its eligible frame result for all dependent tiles, even when they run serially.
Reserve that lifetime at frame admission and release the result when the plan retires. If it cannot fit,
refuse the frame plan before dispatch.

A shared demand holds one backing reservation throughout execution and charges work once. Each joining ticket
must be able to carry the demand under its own admission bounds and pays its own validation, projection and
lease costs. A ticket's cancel or revocation closes its lease and publication independently. Under the
existing scheduler's synchronized admission/settlement, transfer the existing work charge to the oldest live
joiner if its admitting ticket leaves. Keep the same execution, reservation and accumulated work. Publish only
to independently rechecked live tickets. If the last lease leaves, cancel the demand, close publication, and
hold the backing reservation until work retires. A later request cannot join that cancelled demand or reuse
any result it yields. This instantiates the existing D04 §1 rule that one execution may serve several tickets.

The SDK cap is 8 image-peer hops along a dependency path (count), including image-peer edges reached through
native nesting. Record reads and projections spend the reservation and participate in graph/validity checks;
they spend no image hops. Keep the native nesting limits independently. EC serves up to 9 hops in the
simple chain: root depth 0, guard tests depth > 8 before nested increments it. Depth 9 yields `None` on the
next read. FC renders through nested depth 8; depth 9 gives an empty canvas (arithmetic). Source:
`plugins-effectcraft/crates/render/src/fx_host.rs:60,72,75`,
`plugins-effectcraft/crates/render/src/pipeline.rs:193,332`,
`plugins-filmcraft/crates/render/src/lib.rs:64,250`.

Keep the launch caps of 3 direct image peers per node and 24 distinct additional image demands per root
tile/instant (counts), after producer-key deduplication. 24 is an independent admission limit. A depth-8 graph
branching by 3 can have 9,840 additional nodes (arithmetic), even with small buffers and no deduplication.
A byte-only reservation cannot replace the cap. A demonstrated cumulative work reservation that bounds fan-out
can replace it in a later vote. In the 30-reader chain, 29 image edges precede admission, E1–E9 fit, and
E10–E30 give 21 over-limit roots (arithmetic). The first offending incremental edge is E10 → E9.
Refuse the candidate binding or incompatible render plan with port, budget and path before dispatch.

| Work row | Inputs and predicted work | Required observation |
|---|---|---|
| Cold hidden tile on a region-capable route | UHD 3840 × 2160 at quarter scale, tile 240 × 135, one sample per halo side, RGBA f32 at 16 B/px: one 242 × 137 stage buffer, 33,154 pixel visits for one simple pointwise pass and 530,464 B for that buffer (arithmetic). One cold producer evaluation for that canonical demand (fixture count). | Compare hidden and visible cold requests with identical pixels, work and admitted ROI. Record decode/convert passes, scratch and resident parent buffers, allocations, transfers and elapsed time separately. No source-only elapsed time estimate. |
| Whole-frame FC route | UHD divided by 240 × 135 gives 16 × 16 = 256 reader tiles. One identical canonical stage/frame demand, one 132,710,400 B RGBA f32 buffer, versus 256 producer renders and 33,973,862,400 B cumulative single-buffer volume under tile keys (arithmetic). | Expect one shared producer render for identical demands within the admitted frame plan. Count crop/projection separately. Those byte totals describe traffic implied by stage buffers, not peak residency or measured copies. |
| PhotoCraft oversized isolated peer | 32,768 × 32,769 = 1,073,774,592 px, above 2^30 = 1,073,741,824 px; at 16 B/px the requested buffer is 17,180,393,472 B (arithmetic). | Refuse at admission before calling native `render_layer`; report the port and pixel limit. An empty native buffer cannot mean unbound or valid transparent matte. Source: `plugins-photocraft/crates/compose/src/render.rs:35,450–455`. |

## Closed 3 · Sources and coverage

- FilmCraft nest starts at `plugins-filmcraft/crates/engine/src/commands.rs:5076`; :5119 is inside nest.
  Cut qualification uses `plugins-filmcraft/crates/edit/src/transitions.rs:60` and its covering render uses
  `plugins-filmcraft/crates/render/src/lib.rs:263`. The former render citation at
  `plugins-filmcraft/crates/render/src/transitions.rs:44` is a flicker helper. Carry both w5 corrections.
- EC's guard returns `None` rather than issuing a named refusal. See the explicit SDK hop rule above.
- PR072's XPR :172 needs string is `peers gesture reference grade`. Its next unmet token is `gesture`.
  Native interaction must permit sampling/dragging with a separate reference and change only the active shot.

Recounted both 100-row blocks per crosswalk (counts), checked case blocks against the 300 unique case IDs as a
set (count), kept `gap` and `routed-native-change` and applied GAP1's primary assignment. Use separate block
keys when IDs repeat. R = ranked, C = case, B = both. Native-route figures are conditional first-blocker
classifications from the writer ledger, verified for membership, with no result promotion.

| Board | EC / FC / PC | Conditional named native change | First blocker survives | Total |
|---|---:|---:|---:|---:|
| Peer | 17 / 9 / 6 | 21 | 11 | 32 |
| Combined | 0 / 17 / 2 | 6 | 13 | 19 |
| Analysis | 8 / 17 / 0 | 5 | 20 | 25 |
| Total | 25 / 43 / 8 | 32 | 44 | 76 |

Peer's 21 conditional rows are 10 staged reader/mapping rows, 5 EC U5 endpoint rows, and 6 FC cut-slot
rows (counts). Peer stage and fit alone earn no cut, backdrop, stereo/depth, gesture, or Smart Contents credit.
Analysis has 5 conditional sharing/adoption rows (T-AE-002 R, AE048 R, T-AE-100 R, PR013 B). The 20 other
rows need producer or workflow work. Keep the split visible:

| Analysis gaps | Count | Surviving prerequisite |
|---|---:|---|
| T-AE-023 R, AE035 R, AE006 C, AE007 C, AE011 C | 5 | Colour occlusion, skin, planar corners, moving patch and deforming grid |
| PR011 B, PR015 B | 4 | Beat extraction and linked cuts/markers; audio segmentation and native angle/cut edits |
| PR042 B, PR044 B, PR045 B, PR056 B, PR060 C, PR032 C, T-PR-007 R | 11 | Skin, shutter correction, panorama, facial occlusion, still framing, tracked selection and gyro stabilization |

Demonstrated plugin capability here is 0 rows (count).

## Exact amendment text for lead integration

**D04 r2 §1, append to Declare/Resolve/Admit/Publish rules.** An ordinary input marked `peer` accepts a
user-picked slot lease. Save sibling ID and stage relative to the owning definition. Resolve per instance and
remap the captured closure atomically with the native edit. The preset is Content, shared request instant,
reader-grid centre fit, presentation hold and clear spatial edges, with signal and support declared by the
input offer. Clear and broken optional bindings supply `None`; broken ones retain repair information and the
port badge. Missing required or denied bindings refuse with cause. Reject cyclic picks. For cycles introduced
by otherwise valid native edits, break newest implicated plugin bindings in the same transaction until the
expanded graph is acyclic. Native cut endpoints are supplied at slot admission with independent handles.
Seal canonical producer demand, actual consumed support and live authority. Each consumer settles independently.

**D04 r3 candidate §§3.2–3.3, amend alongside §1.** Apply the §1 paragraph above; the explicit shared peer
preset supplies stage and grid in §3.2. Preserve precise deny and unsupported-stage refusals, real covered
empty images, linked cut endpoints and cross-editor refusal or visible bake. Apply the same actual-support
rules below to record demand; a head is the coherence boundary, with consumed dependencies the validity basis.

**D22 §§4.5–4.8, replace affected lookup, pending, authority and export clauses.** Resolve every actual
consumed sample and parent, including cubic neighbours and held or propagated samples, at a coherent head
with its pending support. Any consumed pending sample reports Computing. Other consumed support must qualify
against current input stamps, producer pin and live authority. A cancelled producer drops its draft. Old
affected samples remain stale until proven valid or retracked; unchanged, independently valid support may
still be read. Publish the complete validated record head by expected-head and input comparison. Own records
use the owning entry. Cross-placement live reads, including within a package, require a host-registered
published schema and existing R scoped to record, channel, support, reader and purpose. Revocation also
closes warmed reads. A missing pinned producer leaves the saved record readable as history; live supply and
adoption refuse. Authored adopted keys, per-key hand edits and deletion tombstones survive.

Export can wait on an admitted producer needed by consumed support, up to one proposed 5 s budget per preflight
(estimate). On validated producer commit, recapture a coherent head for the export's pinned authored inputs
and rebuild support before writer admission. Refuse with placement, record and first ineligible support on
timeout, cancel, stale input, conflict or missing producer. No mixed heads or stale delivery; independent valid
support proceeds without waiting. This replaces D22's stale-accept option for live readers. Its §5 alternative
remains a comparison. In §6.1, refer to the D04 insertion above and key by actual consumed dependencies; a
head revision alone is only a dependency when the consumer observes it or consumes the whole span.

**D13br3 §2 Peer images and records cell, carry forward.** The trusted picture picker supplies the slot lease.
Persist the relative binding and resolve under that scope per request. A cross-placement published record
uses existing R scoped to the record, channel, support, purpose and reader, with live authorization. Native
endpoints, declared schemas, own-slot inputs and Edit retain their existing authority.

**Export disagreement for the leads.** R46 and PK-PEER-R keep the bounded wait, so this delta retains it.
D06 r3 lines 175–177 specify immediate refusal. For matching cross-editor policy, vote V8 and align both
chapters before freeze. B5 takes the stale refusal path under either choice, because no admitted job remains.

| Register | Disposition and owner | Release |
|---|---|---|
| D46-01 / L-006, L-051 | Binding and cycle rules clarified on paper. Editor adapters own native edit, redo and repair fixtures. | Peer profile |
| D46-02 / L-006, L-008, L-009 | Separate endpoints and handles retained. EC U5 and FC cut owners owe asymmetric render proof. | Transition profile |
| D46-03 / L-004, L-027 | D22 support amendments drafted; D22 and editor owners owe publication and projection fixtures. | Record profile |
| D46-04 / L-004, L-006, L-014 | Canonical demand and lease settlement drafted; host runtime and adapter owners owe cancellation, authority and cost proof. | Peer profile |
| D46-05 / L-050 | Ledger reconciled as first-blocker reach only. Leads own case-level delivery evidence. | Evidence gate |

## Replay of the eight break attempts

| Attempt | Replay on r3 | Ending | Smallest installed check and wrong implementation it rejects |
|---|---|---|---|
| B1 / F-B1, lost optional depth peer | Pick B; delete B; resolve, then preview and export with the guest's uniform blur fallback. Clear in a control run. | **Same:** identical uniform blur in both runs; lost binding keeps badge and repair link. | Compare output to the uniform blur control and verify both routes. Detect whole-effect host bypass or a fabricated clear matte. |
| B2, self pick through FC track | A lives on V2. Pick isolated V2. Expand A.Content → V2 → A before replacing the existing binding. | **Refused:** candidate, port and cycle path reported; prior pick intact. | Use a previously valid V3 pick then self-pick V2. Native track lookup at `plugins-filmcraft/crates/render/src/vfx/color.rs:268` alone would recurse toward the depth guard. |
| B3 / F-B3, cycle created by drag | Bind A on V2 to V3 first. Bind C to V2 later. Drag C to V3. Expand C → V2 → A → V3 → C, break the newer C binding, land the drag. | **Same native edit:** C is on V3, C's binding is broken “Cycle · Pick again,” A stays picked. Undo restores C and the usable binding. | Try both bind orders, then reopen and undo. Detect unconditional edit refusal, a live cycle or breaking the moved clip's binding regardless of age. |
| B4 / F-B4, shared demand and cancellation | R1 admits cold D. R2 joins the same canonical D. Cancel R1 mid-work. Move charge to R2, keep the reservation, recheck R2 at completion. Separately cancel both before retirement. | **Same live result:** R2 gets D once; R1 gets no result; work count 1. If both cancel, the demand publishes nowhere. | Use an instrumented scheduler latch, no timing assumptions. Check stable execution ID, transfer, resource retirement and publication. Detect duplicated work, hung joiner, premature release or abandoned-result cache insertion. |
| B5, cancelled retrack before export | Retrack 40–60 after a relevant input edit; at 38.5 use cubic support {37,38,39,40}. Pending sample 40 makes the whole read Computing. Cancel, then export. | **Refused:** 40 remains stale. Name placement, record and first bad support. | Compare a held query whose sample also intersects the edit, then a genuinely unaffected query. Detect range checks on the query time alone or old-chunk acceptance on cancel. |
| B6 / F-B6, FC UHD tile fan-out | Map each 240 × 135 tile to the same full-frame isolated V2 demand at one UHD instant, admitted scale/quality and signal. Admit 1 canonical producer work key for 256 tile requests. | **Same pixels, bounded work:** one peer render per admitted frame plan; crop/fit per tile. | Check serial and concurrent tile requests, and a second instant with a different colour. Detect per-tile full-frame rerenders, premature frame eviction or merging distinct instants. |
| B7 / F-B7, oversized PC demand | Request 32,768 × 32,769 from an isolated single-buffer stage. The normalized region is 32,768 px over the route cap before calling the renderer (arithmetic). | **Refused:** named pixel budget with zero isolated-render calls (expected count). | Pair with a small covered transparent matte. Detect treating the native empty sentinel as a valid matte or as `None`. |
| B8, EC depth difference at E10 | Bind E1–E9 including one record read per reader. Try E10 → E9. Native EC has 9 available hops; the SDK counts 9 image edges and admits 8. | **Refused:** limit, path and port named. E9 is still admissible with its record read. | Contrast identical coloured layers under the native route and proposed SDK fixture. Detect records charged as image hops or native threshold confused with SDK semantics. |

Replay tally (count): 4 same outcomes with correct native edit or live result (B1, B3, B4, B6), 4 refusals
(B2, B5, B7, B8), 0 wrong or undefined outcomes on paper. B4 also exercises the all-cancelled branch.
These are predicted outcomes. No editor ran.

## Carry-over falsifiers from R46

| Fixture | Inputs | Expected and rejected shortcut |
|---|---|---|
| Cold hidden at preview scale | Cold quarter-scale UHD tile in front of an isolated donor, repeat hidden versus visible, with a one-sample halo. | Same 242 × 137 region-capable support, matching pixels and admitted work, regardless of visibility. Reject full-resolution promotion and hidden-input omission. |
| Deep chain | 30 readers with the same tracker and previous-stage image chain. | E10 is first to fail; 21 over-limit roots (counts); report E10 → E9. Reject silent native empty or a partial graph. |
| Cubic edge and hold | B5. Additionally commit a valid fresh head before export preflight expires. | Only the coherent newly checked result can export. Reject substituting a previous chunk from an affected range. |
| Uninstalled producer | Warm a live record read, uninstall pin, reopen, attempt lookup and adoption; reinstall exact pin and restore grant. | History and adopted keys remain visible, live read refuses until requalified. Reject warm-cache use past revocation or missing producer. |
| Same-comp duplicate | Duplicate A alone, then A and donor B together. Change only B′. | A′ alone follows B; matched copies follow B′. Reject remapping uncaptured same-definition targets or leaving captured consumers on B. |

## Vote sheet

| Vote | Decision | Chosen | Alternative | Only an installed-editor run settles |
|---|---|---|---|---|
| V1 | Lost optional peer | Guest receives `None`; host shows repair badge | Host bypass | Preview/export fallback and badge on normal routes |
| V2 | Cycle from native edit | Land edit; break newest bindings until acyclic | Refuse edit | Drag, save/reopen and undo across actual native scopes |
| V3 | `sample = Exact` | Defer; launch with hold | Ship exact sampling witnesses and refusal | Whether witnessed cross-cadence cases require exactness |
| V4 | Shared demand cancel | Keep live leases, transfer charge; last cancel closes demand | Cancel with admitting ticket | F-B4 work count, authority and reclamation under scrubbing |
| V5 | Work key | Normalize to admitted producer granularity | Key by raw reader tile | F-B6 producer calls and frame lifetime at UHD |
| V6 | Hops | 8 image hops, record support separately charged (count) | 9 for EC parity, or include record edges | Policy is a vote; installed proof establishes actual enforcement |
| V7 | Demand cap | Keep 24 launch limit (count) pending a sufficient work reservation | Rely solely on the reservation | Fan-out reservation and peak work/bytes under load |
| V8 | Computing at export | Retain proposed 5 s preflight budget with recheck (estimate) | Immediate named refusal per D06 r3 | Retrack completion, cancellation and clean writer exit across hosts |
| V9 | Oversized PC peer | Refuse before isolated render | Forward native empty buffer | F-B7 diagnostics and zero native calls |
| V10 | r2 base | Later w5 writer copy with verified membership | Reviewed cur copy with fixes reapplied | Paper decision |

The kit and editor owners owe the normal entry-point fixtures above. No installed scheduler timings, budgets,
memory figures or plugin capability claims were verified. The leads own amendment integration and the export choice.
