# R19d · Recheck of the placement record, revision 3

> **Integrator note (Fable, 15 December 2026).** Task R19d, returned by 08:20 UTC. Independent recheck of [D19
> revision 3](D19-placement-record-r3.md). A byte-copied document opened on two machines can issue the same next ids.
> Three things are required before both leads vote on storage. **Delivered, not accepted.** Findings are tracked in
> the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R19d · EffectCraft 212e73e0a0af · FilmCraft 9a5b06ca4b9f · PhotoCraft f488dbacd4bb.
Sol Medium independent review; source reading and arithmetic only. Confirmed all supplied files and app pins.
Quantities are labelled as counts or arithmetic. Dates, pins, revisions, section/fixture IDs and line locators
are labels. No fixtures ran.

## Six R19c breaks replayed (count 6)

**EC-1, stretched Paste Effects — closed for the stated case.**

- Copy snapshots the group and normalizes key times. Paste maps those times to the destination layer clock,
  then gives the group and its children new UIDs. See plugins-effectcraft/crates/engine/src/cmd/effect.rs:1076,
  plugins-effectcraft/crates/engine/src/cmd/effect.rs:1144 and plugins-effectcraft/crates/project/src/props.rs:589.
- A declared tracker sample array fails the timeless contract before landing. For an admissible copy, the
  destination map rewrites self/child Param references before lookup, preserving the pin and timeless payload.
  A source-only edge requires a proven binding or unbinding/refusal (§§2–3). Assert that changing the original
  does not change the copy's internal input. F2 and F3 exercise the edge and clock separately.
- A producer that falsely declares its samples timeless can still misalign. §2 acknowledges that bytes cannot
  prove the declaration. Keep that conformance limitation distinct from enforcement of a declared contract.

**EC-2, duplicate → install Result → undo → duplicate — closed within one admission.**

- The first duplicate takes a UID from the native project counter. Today undo installs the old project and its
  old counter. See plugins-effectcraft/crates/engine/src/cmd/effect.rs:939 and
  plugins-effectcraft/crates/engine/src/session/edit.rs:171.
- With §3, the first duplicate reserves placement p and publication reserves record r. Undo swaps authored
  data, preserves both maxima and rejoins only compatible heads. The second duplicate must reserve above p
  and cannot resolve r under the new owner. If installed after the duplicate, its next record is above r.
- F6 names the sequence, both streams and invalid-reader checks. EC's actual native UID issuance and the
  installed Result owner need the same reservation boundary. Cross-admission cases are covered below.

**EC-3, compact autosave fails → crash → recover — closed.**

- Both autosave branches call the compact serializer that currently returns an empty string on error.
  See plugins-effectcraft/crates/project/src/item.rs:385, plugins-effectcraft/crates/project/src/item.rs:389,
  plugins-effectcraft/crates/engine/src/settings/session_settings.rs:385 and
  plugins-effectcraft/crates/engine/src/settings/session_settings.rs:395.
- §4 now names both serializer branches, requires failure before write or rotation, and binds PendingWrite
  to its slot, captured revision, epoch and closure. A failure leaves the previous verified generation
  selectable. A completion for an obsolete admission cannot publish into the current ring.
- F7 names foreground and background failures. Inject a real serialization error at each boundary and
  compare the previously committed slot, bytes and recovery pointer after reopen.

**FC-1, Restore as Copy of a cut with a source-owned transcript — closed.**

- The existing path loads a typed item, chooses a native next-ID floor and copies selected sidecars.
  See plugins-filmcraft/crates/format/src/project_folder/recovery.rs:15,
  plugins-filmcraft/crates/format/src/project_folder/recovery.rs:205 and
  plugins-filmcraft/crates/format/src/project_folder/recovery.rs:215.
- §3 explicitly joins the historical Root before extraction. Compare historical, live and session marks in
  each protected stream, reserve a new cut's IDs, re-own the transcript under the new source item, rewrite
  readers and verify referenced pages. Publish together under the expected folder revision. A missing sole
  page or lost head comparison fails the operation before publication.
- F4 covers cut rescue and F9 covers colliding marks and the sole retained page. At G1, a cut requiring
  unsupported Result persistence must refuse. At G2, the same case must retain the usable Result.

**FC-2, Paste Attributes onto three clips (count 3) — closed for the stated case.**

- Today the native definition predicate excludes an unknown effect. Eligible native effects clone and
  retime for each target. See plugins-filmcraft/crates/engine/src/clip_ops/edit_menu.rs:287 and
  plugins-filmcraft/crates/engine/src/clip_ops/edit_menu.rs:316.
- §§2–3 require Craft eligibility, a separate reservation and media-time/mask mapping per target, and
  refusal of time-bearing opaque State. For valid input the source and each copy retain distinct occurrence
  IDs. For forbidden State or collapsed key times no target lands. F3 also repeats paste on a single target.
- The feature can pass this replay while its selective picker is wrong. Selective scope is flagged below.

**PC-4, editable PSD hand-off — closed by refusal.**

- The native path maps Smart Filters to PSD descriptors and warns when a filter is skipped. See
  plugins-photocraft/crates/io/src/smart_map/export.rs:364 and
  plugins-photocraft/crates/io/src/smart_map/export.rs:369.
- §6 preflights the included closure, including bypassed placements, and returns an error before the
  encoder/writer for an unsupported PSD. F7 specifies refusal. Test both an absent destination and a
  sentinel existing file. Its bytes must survive refusal. An explicit bake has a separate delivery contract.

All six are closed as design rules with native seams and fixture names. No installed behavior is credited.

## Identity across views, admissions and machines

| Editor | Current allocator and history boundary |
|---|---|
| EC | Serialized Project.next_id at plugins-effectcraft/crates/project/src/lib.rs:64. Issuance at plugins-effectcraft/crates/project/src/item.rs:221, local batch issuance at plugins-effectcraft/crates/engine/src/cmd/effect.rs:939, project swap at plugins-effectcraft/crates/engine/src/session/edit.rs:171. Essential sync also issues native UIDs via plugins-effectcraft/crates/project/src/essential.rs:660 and plugins-effectcraft/crates/project/src/essential.rs:672. |
| FC | Project.next_id at plugins-filmcraft/crates/project/src/lib.rs:106, issuance at plugins-filmcraft/crates/project/src/lib.rs:181, local EditCtx at plugins-filmcraft/crates/engine/src/lib.rs:1513 and history swap at plugins-filmcraft/crates/engine/src/lib.rs:1562. These are native IDs. Existing clip and transition effects at plugins-filmcraft/crates/project/src/track.rs:87 and plugins-filmcraft/crates/project/src/track.rs:270 lack Craft occurrence or Result issuers. |
| PC | Process-wide AtomicU64 serves LayerId, SmartContentsId and DocId at plugins-photocraft/crates/doc/src/lib.rs:57 and plugins-photocraft/crates/doc/src/lib.rs:66, plugins-photocraft/crates/doc/src/lib.rs:76 and plugins-photocraft/crates/doc/src/lib.rs:91. Admission can replace DocId at plugins-photocraft/crates/engine-core/src/session/documents.rs:236. There is no corresponding protected filter or Result issuer in the pinned model. |

- **Two views (count 2).** The admitted mutable document owns a single reservation service and head
  comparison. Window creation attaches a view to the same admission. PC already mints a view for
  `front.doc` at plugins-photocraft/crates/ui-egui/src/menus/view_cmds/arrange.rs:178. Independent process
  opens need exclusive write ownership, read-only admission or an explicit fork before edits. A view ID,
  pathname, DocId or cloned editing session cannot own a separate issuer for the same writable document.
- **Close/reopen.** Preserve known durable lineage, seed each stream from its committed marks and required
  reachable evidence, then mint a fresh live incarnation. Close retires edit and publication tickets. Queues
  can read their captured version only. A pre-close job cannot find a new edit target by DocId or path. PC's
  cross-document finalizer currently searches DocId at
  plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs:554. Test closing and reopening the
  target during a staged transfer.
- **Crash recovery.** Reconcile committed primary, journal and retained recovery generations per stream
  before giving the writer access. Preserve the raised format floor. Burn the high-water values in any
  generation that could survive and be read. Discard stale tickets, retain uncertain outputs for inspection
  and continue an uncertain branch only as a fork. A RAM-only reservation may recur in a fresh incarnation
  if no reader can retain it. An escaped clipboard/job stays pinned to its captured input and must go through
  import or guarded revalidation. Cover recovery admitted directly at
  plugins-photocraft/crates/ui-egui/src/prefs/prefs_ui/startup.rs:183 and
  plugins-photocraft/crates/ui-egui/src/prefs/prefs_ui/startup.rs:190, before the baseline exists.
- **Two machines (count 2).** Take a byte copy of a clean protected document with namespace L and mark H.
  Open both copies independently. If ordinary open preserves L on each, each next reservation may be H + 1
  (arithmetic), producing the same persisted (L, placement, H + 1) for different effects. Repeat for records.
  New live incarnations keep their caches separate. The collision exists across the roots, even though both
  roots pass individual validation. Taking the maximum at merge cannot identify which references belong to
  which branch. A deduplicating map can silently drop an owner before a uniqueness scan sees it.
- **What can land.** §3 already forbids merging independently opened roots by matching namespace. Legal
  paste allocates fresh destination IDs and remaps typed references before resolving any targets. A raw union
  must refuse even if it would contain no duplicate numbers, and a same-number replacement must also refuse
  without provenance. No duplicate was found in a readable revision under those rules: the destination map
  is injective and disjoint from all retained reservations, moves consume the source, and staging catches
  duplicate input before any map coalesces it. The unresolved policy is when ordinary open can establish
  continuity after a path move, copy or rollback. Specify how editable forks are minted and make branch
  merge refuse or import using captured source identity, with the collision case in F6.

## Copy-route search and omissions

Searched production code with `rg` for `duplicate`, `reassign_ids`, `reassign_uids`, `reid_layer`, `layer_copy`,
`clone`, `cloned`, `to_vec`, `effects`, `smart_filters`, `alloc_id`, `next_id`, `paste`, `split`, `nest`,
`subsequence`, `simplify`, `import`, `template`, `saveCopy`, `collectFiles`, `drag`, `copyToDocument`,
`history`, `autosave`, `recover`, `restore_copy`, `add_document`, `script`, `actions` and `batch`.
Followed effect-bearing copies through insertion, encoding or scratch evaluation. Snapshot re-use and
pixel-only transfers were traced for validation or delivery boundaries.

| Editor | Omitted native route or missing boundary |
|---|---|
| EC | New Project Loads Template decodes a full project and directly replaces the session's project as untitled. This differs from the named Essential template import. Gate the full-fork path before replacement. plugins-effectcraft/crates/engine/src/cmd/file.rs:15 and plugins-effectcraft/crates/engine/src/cmd/file.rs:23. |
| EC | Collect Files clones the project, copies/rebases media and writes a pretty project directly. Gate closure, fork identity, proof after rebasing and unsupported carrier refusal before the destination is created. Save a Copy also needs an explicit fork-versus-frozen-snapshot rule. plugins-effectcraft/crates/engine/src/cmd/file_more.rs:480, plugins-effectcraft/crates/engine/src/cmd/file_more.rs:507 and plugins-effectcraft/crates/engine/src/cmd/file_more.rs:117. |
| FC | Simplify Sequence directly clones and reidentifies a sequence, including surviving effect-bearing clips, then adds a new project item. It does not call project-item duplication. plugins-filmcraft/crates/engine/src/sequence_extras.rs:493 and plugins-filmcraft/crates/engine/src/sequence_extras.rs:501. |
| FC | Make Subsequence slices/clones selected clips and qualifying transitions. Insert/overwrite sequence as individual clips uses a separate path that also clones both, shifts them and allocates tracks. Neither *landing* is in §3's extraction/nest list. plugins-filmcraft/crates/engine/src/sequence_tools.rs:582, plugins-filmcraft/crates/engine/src/sequence_tools.rs:626, plugins-filmcraft/crates/engine/src/sequence_tools.rs:683, plugins-filmcraft/crates/engine/src/sequence_tools.rs:723 and plugins-filmcraft/crates/edit/src/through.rs:152. |
| FC | Save as Template encodes the project. New Project from Template decodes it and installs it independently of saved-project import. Require fork admission and closure/refusal at both ends. plugins-filmcraft/crates/engine/src/project_tools.rs:694, plugins-filmcraft/crates/engine/src/project_tools.rs:724 and plugins-filmcraft/crates/engine/src/project_tools.rs:732. |
| PC | Convert to Smart Object clones the effect-bearing layer or selected roots into a new embedded document. It composes before the source roots are removed, then encodes and caches the child. §3 covers unpack and independent contents duplication, leaving this inverse boundary unnamed. Scope move/remap and resolve cross-boundary readers before the child compose, encode and parent publication. plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:253, plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:315, plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:343 and plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:367. |
| PC | Alt-copy/reorder inside the layer tree and duplicate from an artboard's add control use the listed low-level helper. The routes are missing from the fixture inventory. They can carry child Smart Filters and adjust parent/board/clipping relationships before final publish. plugins-photocraft/crates/engine-core/src/cmd/layer_multi_cmds/moves.rs:919 and plugins-photocraft/crates/engine-core/src/cmd/artboard_cmds.rs:889. |
| PC | Batch output from already-open documents admits a full editable scratch clone, then runs the operation and writes an independent output. This admission is distinct from New Document, layer transfer and History copy. Validate before any scratch action/render and distinguish an exported fork from a temporary evaluation snapshot. plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:433 and plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:447. |

PC tab/canvas drag dispatches the already-listed layer transfer, and a same-document frame drop uses the
listed frame path. Recorded actions dispatch the underlying commands. Those are entry-point fixtures,
rather than additional ID issuers. See plugins-photocraft/crates/ui-egui/src/panels/layer_transfer.rs:555,
plugins-photocraft/crates/ui-egui/src/panels/layer_transfer.rs:575 and
plugins-photocraft/crates/engine-core/src/cmd/actions_cmds.rs:938. EC's script entry reaches the project edit
boundary, which must carry the same gate. See plugins-effectcraft/crates/engine/src/cmd/file_more.rs:655
and plugins-effectcraft/crates/engine/src/session/edit.rs:52. Whole-snapshot recovery is a checked admission
with preserved IDs where continuity is known. Restore as Copy is an independent placement route.

## Time-bearing data and a PSD deadline

| Kind | Legal storage and what retimed paste does |
|---|---|
| Point tracker | Authored/adopted position keys fit native animated lanes where the profile admits their kind. They retime under the destination's key map when the binding is proven. Computed tracks go in a typed durable Result with named clock, sample support and proof, or stay local if rebuildable. Paste reprojects verified support only. A new clip or incompatible clock can require recomputation. |
| Roto shape sequence | Human-edited shape keys need an offered native shape lane/profile. §2 defers curves and §1 gives PC only static params, so there is no stated portable authored shape-sequence path. Refuse unless that lane/profile is provided. Computed propagation can use a typed Result with sample support and restart boundaries where offered. Keep authored corrections out of opaque bytes, and refuse unsupported mappings or resample/recompute through the declared profile. |
| Stabilization or other cached per-frame analysis | Evictable data stays local and is recomputed on changed resolved samples and inputs. Durable analysis goes in the Root table with coverage, dependency order, clock and proof. A verified projection may reuse source support, while exact-span analysis must be recomputed when required. Paste never retimes private cache bytes or certifies a new solve. |

A source-midpoint key maps from a span of 10 ticks (count) to a span of 4 ticks (count), at offset 2 ticks
(count) under FC's ratio and rounding. That does not establish sample alignment for a track or a cached
solve. See plugins-filmcraft/crates/engine/src/clip_ops/common.rs:194 and D40 §One equality, with a live guard.
EC's native precedent already separates Warp invalidation, camera tracking and Roto propagation at
plugins-effectcraft/crates/engine/src/session/edit.rs:66.

Refusal is acceptable for protecting the master and any existing PSD. It leaves a user who needs PSD today
without a guaranteed PSD delivery path. Preserve the native original. If a qualified explicit bake is
available, verify the same-revision filtered pixels, produce a separate plugin-free native copy, then export
that copy to PSD. The receiving user gets the baked appearance and whatever native editability remains.
If a flattened PSD is acceptable, checked rendered pixels can also be imported into a clean document and
saved as PSD. With missing or unverifiable output, restore the exact module or agree on another hand-off.
The chapter permits a separate bake but specifies no eligible command or PSD bake fixture. Current Rasterize
can consume the existing smart cache directly and is not evidence of a qualified bake.
See plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1085 and
plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:315.

## Cost and location of the pre-evaluation gate

For 5,000 placements (count), assume one owner visit and one hash-set insertion per placement, no
records and no edges. That is 5,000 visits plus 5,000 attempted inserts (counts), expected linear work.
Assume an 8,192-slot table (count) with 8 key bytes and 1 control byte per slot (counts), ignoring metadata,
alignment and the owner walk. Arithmetic gives 8,192 × (8 + 1) = 73,728 bytes (count, 72 KiB).
Adding 1,000 records (count), each bound to one owner, adds 1,000 record-ID checks and 1,000 owner lookups
(counts), plus their index. Typed refs and lane/member checks cost separately and can dominate.
Assume 60 frames per second and 5,000 placement evaluations per frame (counts) for this illustration.
Rescanning per placement would attempt 60 × 5,000 × 5,000 = 1,500,000,000 inserts per second (arithmetic).
A scan per frame would attempt 300,000 inserts per second (arithmetic). A single frozen revision costs
5,000 inserts (count) once. Each evaluation then checks its revision capability and current use authority.
These are operation/space counts for the assumptions, with no timing result.

Validate at staged admission/edit, before derived readers, and bind the checked immutable revision to
the evaluator, job, worker, cache and publication APIs. Reuse only while that input is the same. EC enters
derived sync at plugins-effectcraft/crates/engine/src/session/edit.rs:61 and builds its renderer at
plugins-effectcraft/crates/engine/src/session/render.rs:15. FC's sequence check at
plugins-filmcraft/crates/engine/src/lib.rs:1521 is only local. Use a project-level check before publication
and require its checked revision on the program, export and nested-render paths, including
plugins-filmcraft/crates/engine/src/lib.rs:1756. PC must settle both sides and validate before the first
refresh now at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:357, and before any
child/scratch compose. F5/F6 should assert zero guest calls (count) on invalid staged inputs.

§3 currently requires the same immutable check before sync, refresh and commit, with mutation invalidating
it. Native sync replaces groups and advances EC's counter; PC refresh writes back layer content. See
plugins-effectcraft/crates/project/src/essential.rs:689 and
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:719. Specify a staged sequence:
reserve and settle identity/edges, validate immutable input, compute derived changes into separate staging,
then check and publish the resulting revision against the expected head. If a refresh must consume
earlier derived output, freeze and validate that dependent revision before its read. Keep the proof
bound to the graph and evaluation inputs it covers. Include both refreshes, failure of the second
(count 2 for the pair) and any cache publication in the test.

## Disposition sample (count 18, even rows in chapter order)

| Row (ordinal count) | Vote | Reflected in body |
|---|---|---|
| 2 | A | Yes. §3 separates both service marks from history; §5 rejoins immutable heads. |
| 4 | A | Yes. §3 names both sides of the EC moved set; F2 names precompose. |
| 6 | A | Partial. Eligibility, per-target reservation and retime are stated. Native selective Paste Attributes keys selection by definition string, and §2 does not define selection of one of repeated same-pin instances. plugins-filmcraft/crates/engine/src/clip_ops/edit_menu.rs:291. |
| 8 | C | Yes. §6 requires refusal for lossy editable interchange and F7 includes OTIO. |
| 10 | A | Yes. §3 names the destination session, pre-admission reservation and empty undo baseline. |
| 12 | C | Partial. PSD refusal is stated. §6 requires verified bake pixels, but no PSD bake comparison or selected owner appears in §9. |
| 14 | O | Yes as open. F9 names pack, retention, sole historical page and old writer; §4 fences mixed writes. |
| 16 | O | Yes as open. §5 delegates encoding to D22; F10 lists transcript and camera fields. |
| 18 | A | Yes as an invariant. §3 requires checked admission before readers; F5/F6 are proposed. |
| 20 | A | Yes. §2 removes the general payload grammars, §5 retains typed adoption only and §6 refuses incomplete presets. |
| 22 | A | Partial. §9 splits the gates and supplies fixtures; §§3–6 leave fork admission, derived staging and the PSD bake route underspecified. |
| 24 | A | Yes. §6 requires evidence for the supplying bytes, and F12 exercises equal-stamp edits and proxy selection. |
| 26 | O | Yes as open. §6 and F11/F12 withhold final use on missing proof and exercise cold and warm paths. |
| 28 | O | Yes as open. F2 names Escape then release, inherited Essential override and editing the original. |
| 30 | A | Partial. Named PC transfers/admissions require detach before refresh, but conversion and batch staging ingress are absent from the named paths. |
| 32 | A | Yes. §5 preserves native stores and identifies indexing/head work an attachment would also require. §9 requires measurement. |
| 34 | A | Yes. §5 requires re-own/unbind, pins compatible history, and retains records on uninstall. |
| 36 | C | Yes. §§5 and 9 assign D40 proof, gate schema checks and stage adoption behind its own G3 evidence. |

Partial or overstated rows (count 4). Also outside the even sample, row 23 claims full-before-reduced
selection is in §6. The prose describes reader differences and forbids reduced delivery, but supplies no
preview selection order. F11 should assert the native control and the fallback when full is damaged.
Row 17 is a grouped assertion. The old correction 7 needs a claim-to-source pointer if it is to be audited.

## Section verdicts

| Section | Verdict | Required edit or missing evidence |
|---|---|---|
| §1 Native owners | Accept | The proposed owner homes work for the stated baseline. |
| §2 Contract and limits | Revise | Specify occurrence-based selective FC paste and name supported authored timed lanes. Refuse unsupported authored curve/shape profiles before placement or copy. |
| §3 Identity and landing | Block | Missing writable continuity/fork policy, a source-backed checked staging API and the omitted landings above. Require the namespace collision, two-view and reopen/job fixtures. |
| §4 Mixed versions, publication and recovery | Revise | Classify every native Save a Copy, template and Collect writer as frozen capture, continuation or editable fork before it can write. Bind recovery admission and pending completions to that decision. |
| §5 Results and history | Revise | Define how the authoritative record table and Result-only head changes join a newly published checked revision, including restored slots, retained pages and grants. Freeze the clock/shape profiles before claiming those transfers. |
| §6 Footage and export | Revise | Keep the persistent manifest floor and permanent legacy omissions. Name a qualified PSD bake route plus acceptance fixture or explicitly leave baked PSD unavailable for the release. State preview selection in the legacy control. |
| §7 Upgrade and chapter impact | Accept | Apply the D08/D34 amendments before the carrier vote is ratified. R34 identified the remaining epoch/floor mismatch in those chapters. |
| §8 Dispositions | Revise | Relabel the partial entries or add the linked rules and fixtures. Name the body scope for correction 7. |
| §9 Gates and fixtures | Block | Missing executable coverage for the fork collision and omitted ingress, validation through derived mutation, and measured check cost on installed surfaces. The proposed gates remain closed. |

## Required changes (count 3) and vote

- Specify writable continuity, admission and forks. Make same-namespace peers import with a fresh
  destination map or refuse merge, and require a per-admission high-water service shared by all views.
  Test two machines (count 2), an older recovery root and a destination closed/reopened during a job.
- Make checked immutable input mandatory at first sync/refresh/render/cache use and at publication.
  Carry it through the omitted native paths above, and specify how mutation produces a new checked
  revision. Instrument zero invalid guest calls (count) and measure validation per changed revision.
- Nail down the transfer and delivery contract. Select FC occurrences explicitly, give supported timed
  lanes and projected Results a declared clock, refuse the rest, and name a PSD bake command with
  pixel/structure checks or mark baked PSD unavailable. Bring dispositions and F2–F12 into agreement.

**Ready for a binding vote by both leads: no.** The table is a viable direction for source-owned durable
Results. Close the continuity and checked-publication rules before freezing the storage contract.
Execution evidence and a binding design decision are separate. All three release gates (count 3) stay closed.
