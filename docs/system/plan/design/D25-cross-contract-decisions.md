# D25 · Cross-contract decisions after the first reviews

> **Integrator note (Fable, 15 December 2026).** Astra lead pass A6, written 07:16 UTC. Astra's positions as equal
> lead: D19 r2 and D10 r2 amendment text, ten votes (V1 to V10), a family table for the 23 shallow or missing
> families, objections A6-O1 to A6-O4. Checked on receipt: no private paths, line lengths, links. Fable's votes on the
> same items are owed in D04 r3. Since this was written, [D27](D27-native-lanes.md), [R19b](R19b-recovery-review.md),
> [R22](R22-derived-review.md) and [D34](D34-cross-editor-footage.md) have landed; Astra answers them in task A8 (D19
> revision 2). **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task A6 · lead position, not an independent review. Inputs at plugins-home e837f7e are
D04 r2, LIMITS (35), D16, D17, D19, D10, D20, D21, their design dependencies and targets/pass1.
Clean EC 212e73e0a0af, FC 9a5b06ca4b9f, PC f488dbacd4bb and kit 7c9c70be34e1 confirmed.
Archived kit 68bd8c3e27f5. Private inputs below are SHA-256 pinned. No builds or installed-host evidence.
Retain D17's 7 paper, 7 partial and 4 unavailable workflows. No capability upgrades or scope cuts.

```
PS1 R19 43865980b44716a338b26a51b3bb727f700fbb6ffb5b7a73cfee857adf6e5c91
PQ1 R10 8190f199b7f55c2e3d2ea419ddd65287a212cdd6a117b267ba095097206a530f
FR1 R03 9e1ac9198f0001e3b79b44cdae3d865f80ef36a092c20ac89bf8542ddad072e7
D22     f13b292683d431fdc469a15efc6787e278f35d50464151ee4d1c50161d76e5ae
GR1 D18 8942d18d2536c5f3e59d5f0e8f884018df925f4821a6167f2af36aadd0d15bbc
RH3 R08 dcf0a2ff43fcbac2f1795e1aebb94d70b8024bdb3fcec1b4ffd1e260a250b7bb
PI1 P01 560adad3748e0e193021749d4504da0f6a795f966ed3963f1ada477cea693497
```

## 1. D19 r2 decision

Uphold PS1's durable-write block, including the first surviving recovery copy. Accept §3's digest domain.
The reviewed D19 and D10 blobs are unchanged from 7c1762d. Line ranges below are inclusive at e837f7e.
Apply replacements to original coordinates. Under each edit heading the following block is replacement text.
Leave unlisted text in place. These are proposed amendments pending integration and fresh review.

### PS1 dispositions

- D1 accept. EC rotates by slot and FC prunes by name. No schema test runs in either decision.
  plugins-effectcraft/crates/engine/src/settings/autosave.rs:192 · plugins-filmcraft/crates/format/src/autosave.rs:144
- D2 accept. FC removes stale sessions without its snapshot. PC may sweep a sidecarless unreadable bundle.
  plugins-filmcraft/crates/engine/src/autosave.rs:704 · plugins-photocraft/crates/format/src/autosave.rs:608
- D3 accept. FC writes its open copy. PC serializes saves yet still collects the previous owner's objects.
  plugins-filmcraft/crates/engine/src/commands.rs:5833 · plugins-filmcraft/crates/engine/src/autosave.rs:1351
  plugins-photocraft/crates/format/src/store.rs:1250 · plugins-photocraft/crates/format/src/store.rs:1427
- D4 accept. PC may remap the entire layer tree. Only explicitly visited references follow.
  plugins-photocraft/crates/format/src/convert.rs:690 · plugins-photocraft/crates/format/src/convert.rs:825
  plugins-photocraft/crates/format/src/convert.rs:754
- D5 accept. Recursive duplication refreshes layer IDs. A new filter field would clone verbatim.
  plugins-photocraft/crates/doc/src/lib.rs:893 · plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:428
- D6 accept. PC's global counter cannot serve as document history. Add separate durable counters.
  plugins-photocraft/crates/doc/src/lib.rs:57 · plugins-photocraft/crates/format/src/convert.rs:674
- D7 accept. Native remaps leave some unrecognized IDs alone. Scope every edge before lookup.
  plugins-effectcraft/crates/engine/src/cmd/project_items.rs:269 · plugins-filmcraft/crates/project/src/sequence.rs:300
- D8 accept. Project clone followed by enumerated pruning leaks future root tables by default.
  plugins-filmcraft/crates/engine/src/project_tools.rs:840
- D9 accept as a writer promise defect. Count ceilings can coexist as reader guards. At 272 B/key even
  262,144 keys need 68 MiB before delimiters. Three base64 frames occupy 268,435,464 B. ZIP limits encoded
  bytes and entries, so decoded size alone cannot decide fit. plugins-photocraft/crates/format/src/store.rs:41
- D10 accept. The blob has no flat EC/FC route. Even UHD half RGBA plus half coverage needs 79.10 MiB.
- D11 accept. Changed FC items serialize whole. Twenty such appends cost 1,789,569,760 B for one maximum
  payload alone, before compaction. Moving bytes to frequently rewritten root metadata repeats the problem.
  plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:222
  plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:229
- D12 accept the missing reader gate. Reject automatic offline in both. EC calls renditions, strict at
  842aedc3b7fd. FC asks for a full composite. At 9ed0b22e4e41 that route explicitly allows newer envelopes.
  plugins-effectcraft/crates/media/src/pcraft.rs:35 · plugins-craft-libs/crates/doc/src/pcraft.rs:161 (EC)
  plugins-filmcraft/crates/media/src/still/pcraft.rs:17 · plugins-craft-libs/crates/doc/src/lib.rs:373 (FC)
  plugins-craft-libs/crates/doc/src/pcraft.rs:171 (FC, newer=true) versus :117 (strict document read).
- D13 accept. White masks start at GRAY8. Selection is a Surface. Conversion cannot restore a lost half step.
  plugins-photocraft/crates/doc/src/lib.rs:261 · plugins-photocraft/crates/doc/src/lib.rs:1067
  plugins-photocraft/crates/engine-core/src/cmd/layer_params.rs:80
- D16 accept correction. FC checkpoint rotation is session-private. The shared root scan is the risk.
  plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:64
  plugins-filmcraft/crates/engine/src/autosave.rs:1257

### D19 header lines 3–13

**r2 proposal · 15 December 2026.** A6 response to R19. Snapshot kit 7c9c70be34e1. EC 212e73e0a0af, FC 9a5b06ca4b9f,
PC f488dbacd4bb. Archived kit 68bd8c3e27f5. Shared formats use each app's lock.
H1–H3 are local proposals and fixtures. A4-O1 through O3 stay open. No carrier reserved or qualified.

### §1 citation edits and H1 lines 38–41

In lines 23, 56, 63, 71 and 100 replace line numbers 1149, 130, 63, 138 and 319 respectively with
1158, 145, 70, 145 and 338. Append plugins-effectcraft/crates/project/src/item.rs:398 to line 30.
Replace lines 38–41 with the following.

add `GroupKind::Craft { slot: Slot }`. Use the group UID as frame ID. Save native child Properties
keyed by stable parameter match ID, with their UIDs, values, keys and expressions. Preserve essential
override targets and retired children. Keep label and name. Enabled projects inverse bypass. Reject disagreement.

### §1 H2 lines 79–82
and recovery directory. Session-private cleanup follows publication
(plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:105). Isolate sessions per §4.
Change TrackItem.effects and Transition.effect to use
`EffectUse = Native(EffectInstance) | Craft { slot: Slot, lanes: NativeParams, masks: Vec<Mask> }`.
Read pre-feature objects

### §1 H3 line 105
`FilterUse = Native(SmartFilter) | Craft { slot: Slot, lanes: StaticParams, blend: BlendMode, opacity: UnitF32 }`.

### §2 lines 114–155

Amend persistence D25 for these editors before reservation. Keep one four-field frame on the native owner.
Use one raster.node@1 contract. The native carrier owns every remappable edge, even for an unknown payload.
The kit validates the inner bytes. Id = nonzero u64, V = nonzero u32, Hash = SHA-256, Map ordered, ? nullable.

```text
Slot { constraint: ProfileVersion, refs: Map<RefId, Target>, records: Map<Name, RecordId>,
       authored: Map<Name, Member>, rendition: SavedRenditionV2?, craft_plugin: StoredPlacement }
Target = Node(scope, native_id, contract) | Asset(native_id, digest, role) | External(digest, role, label)
       | Record(RecordId, RecordType, channel?) | Unbound(contract, label)
StoredPlacement { id: Id, bypass: bool, record_version: V, payload: Inline(RecordBytes) | Detached(Member) }
ProfileVersion { id: Name, version: V }
KindVersion { name: KindName, version: V }
EntryPin { package_id: PackageId, entry_id: EntryId, kind: KindVersion,
           package_version: SemVerText, package_digest: Hash }
PlacementV1 { pin: EntryPin, semantic_profile: ProfileVersion, seed: u64, entry_state_version: V,
              opaque_state: StateBytes, display: MissingDisplay, extensions: Map<ExtensionId,RecordBytes> }
MissingDisplay { name, icon }
SourceStampInput { rendition: Hash, source_range: SourceRange, time_map: TimeMap }
Root { marks: HighWater, records: Map<RecordId, DerivedRecord>, members: Map<Hash, MemberSet> }
```

Root extends each Project or DocM. MemberSet indexes §4 members by role at equal digest and length.
Detached payloads use identical canonical bytes. Outer storage choice belongs to the carrier grammar.
Use D20 §5 for SavedRenditionV2 and D22 §4.1 for DerivedRecord and Provenance, amended below.
Pin semantic_profile to a versioned immutable signal contract including encoding and alpha. Preserve
proof selectors under native remap only by verified rebind. Otherwise invalidate eligibility.
Only logical names inside private bytes. No hidden external dependencies, object IDs or reader edges.
Reserve widget author records and measured fallback for their own profiles. Preserve existing unknown bytes.

### §2 line 160 and lines 164–189

On 160 replace “Outer JSON uses base64 payload” with “Outer JSON uses base64 for Inline only”. For 164–189 use

A versioned host constraint fixes port types, stages, clocks and binding by stable port name.
The offer must uniquely supply each port. Store variable target choices in refs, including inactive ones.
Unknown constraints stay inert. A new target grammar takes a new carrier. In from_to@1 FC supplies
chronological From, To, Progress and Direction. The node applies reverse once as (B,A,1−p), also for
temporal and metadata reads. Keep compute.md:186 span rules. In EC's stack offer use StackInput, peer
ref and native progress/direction lanes. Reject ambiguous writers or a paste without equivalent clock,
stage, encoding, layout, edge and semantic profile. No plans, grants or leases persist.

**Author example.** Declare gain and peer, bind within owner scope and edit gain once.
Save, remove package, reopen and restore exact pin. This is the flat EC and FC and static PC example
where that peer stage is offered. Use gain alone for a unary slot. For analysis, declare a typed record,
request its invalid ranges with `cx.record_plan`, stage chunks in a Job and consume via `Need::Record`.
A named authored blob uses `tx.placement_blob`, `write_page`, `finish`. Offer this second example only
on qualified PC ZIP/directory or FC folder storage, then on qualified managed bundles. Flat EC and FC
refuse bulk before edit with the destination and required storage named. Explain this in the SDK guide.

**Identity.** Address by document namespace and frame ID. Persist checked placement, key and record
high-water marks. EC includes group and child UIDs in its native allocation walk. PC adds document-local
marks independent of process layer IDs. Reserve beyond loaded, retained, imported and restored identities
before allocation. Check overflow. Move and continuing split side retain IDs. Copies and the new split side
get fresh IDs. Undo restores the actual identities without rewinding marks. Never infer identity from order.

### §2 lines 197–219

**Host values.** Materialize defaults by stable ID, including hidden parameters. One native lane owns value,
clock, key identities, interpolation and expression for inspector, script and execution. Add stable native
key IDs where absent. Keep exact native times before SDK projection. Require lossless conversion of units,
time, ease, mute, spatial semantics and expression targets for a live transfer. Keep removed lanes inert
and reserve their IDs. Restrict FC to representable Param/Keyframe modes and PC to static values initially.
Withhold unsupported modes until their native evaluator qualifies. Never sample animation down to a scalar.
See plugins-effectcraft/crates/project/src/props.rs:60 and plugins-filmcraft/crates/project/src/keyframe.rs:162.

**Derived data.** Replace placement_data and computed blob stamps with the root table. Slot.records indexes
owned records. References point to readers' inputs. One owner per record, placement, source or document.
Authored blob members carry no computed status. Apply D22 §4 with these changes.

- Declare clock, dependence and shrink policy per type. Hash actual support on that clock plus producer,
  schema, settings, authored inputs, upstream and dependencies. For a source-only KeepSuperset solve retain
  the original analysis domain. Compare its required source samples. A changed consumer time map changes
  lookup and time-dependent provenance only. Include the map in producer identity when the producer observes it.
  A span-sensitive stabilizer invalidates on shrink. Uncovered keys are Missing. Declare directed chain
  segments from the base. A correction resets propagation outward until the next anchor. Reject unbounded reads.
- Saved heads and chunks travel under §4. Rebuildable chunks stay local. Recompute validity from evidence,
  treating unresolved checks as unavailable. A saved Valid flag grants nothing. Edits to inputs enter undo.
  A Job installs a complete checked revision by expected-head and stamp comparison outside authored undo.
  A coupled edit settles atomically with it. Failed or cancelled drafts change neither. Pin queued revisions.
- Private access requires owner binding and producer authority. Cross-package access needs
  a registered checked schema, scoped read consent and a current ticket. Deny by default. Adopt native values
  once with Provenance and update only unchanged paths. Never let stale acknowledgement qualify a live read.
  A reviewed native freeze is a new input. Preserve unknown contracts inert. No recomputation on open.

**Budgets.** Apply persistence.md:486 and limits.md §§9,14 as independent reader ceilings. Also constrain
writes by the following proposed profile. Pre-count with checked arithmetic before reserving or changing data.

- At most 64 MiB decoded canonical payload per owner, depth 32, private state 1 MiB decoded. Encode inline
  only through 1 MiB canonical, otherwise detach. Retain the 512 lane and 512 reference ceilings. Count
  retired lanes too. For native keys apply the smaller of native count, 262,144/track, 1,048,576/placement
  and the exact byte fit of the candidate. These are ceilings. No guaranteed minimum capacity follows.
- At most 16,384 placements and 16,384 derived records per document. Derived index at most 64 MiB decoded.
  Cap additional encoded inline material across the document at 64 MiB including table, lanes, framing,
  base64, references and proofs. Check the whole serialized carrier independently on every required route.
- Derived heads at most 1 MiB each. Charge immutable pages of at most 1 MiB, full except the last. Hash each
  decoded page and the ordered length and digest manifest. Initially cap each blob or record body at 1 GiB logical.
  Charge all distinct managed bytes including retained versions to 1 GiB/package/document, with host objects
  in a separate equally bounded bucket. Require actual container room including headers and directories.
  FC file and reconstructed checkpoint and PC manifest each have 256 MiB ceilings. PC ZIP additionally
  allows at most 2³²−1 bytes and 65,535 entries. Reserve old and new generations, scratch and verified backup.
  Refuse before edit if any required path cannot preserve the candidate. No bulk on flat routes, including renditions.
  Keep tighter draft, object, reader and operation limits. Missing budget evidence withholds the route.

### §3 line 223 and insertion after 248
Replace “The old unpacker” with “The snapshot unpacker at 7c9c70be34e1”. Append after 248.

Include each consumed derived type and its revision in upgrade preflight. Retain old revisions for undo.
Recompute or revalidate under the new producer. Never silently retag an old result or transfer a grant.

### §4 lines 253–268

**Carrier floor.** Raise the format only when new features require it. Include retained history, records,
objects, recovery and pinned snapshots. Once raised, keep the floor for that lineage. No implicit downgrade.
Require the new tag even on independently extracted FC history items. Check header, tags, checkpoint index,
folder layout and object ancestry before migration, typed repair, restore or pruning. Reject false low headers.
Reject unsupported carriers for editing. Preserve pre-kit history inert. Never run legacy code.

**Where new writers write.** Before the first new-format mutation reserve disjoint recovery storage.
Use document and session IDs beneath versioned roots outside every old scan, including custom locations.
Use EC AutoSave-v3/*.ecproj3 and a separate session-v3 sentinel, FC AutoSave-v23/*.fcproj23 and Recovery-v2
beside Recovery, PC's separate updated-editor recovery profile. Include temp files, journals, pointers,
checkpoint generations and all backing objects. Reject aliases or an unproved root. Discover after crash
without relying on the legacy sentinel. Never rotate, discard or collect across versions or active leases.
EC launch rewrites the old sentinel at plugins-effectcraft/crates/engine/src/settings/autosave.rs:242.

No concurrent mixed-version editing. A new lock cannot bind old writers. On incompatible conversion use
Save As to a fresh non-overlapping destination with exclusive creation. Preserve the old document. Disable
automatic write-through to its path. Require expected generation on subsequent saves and recovery. If
exclusive ownership or lineage is uncertain, block replacement and collection and offer a separate copy.

**Footage.** A PC v2 document with live dependencies must omit the old full_composite declaration and
member, even when it has a private proof. Put any current rendition behind versioned access. EC may refuse
the new manifest. FC could consume an unverified full PNG. Test both and all layer/cache paths. A new
footage reader requires qualified D20 evidence and current authority, an explicitly adopted native source
or offline status. Apply the same rule to nested imports. Native editable save stays available.

**Unknowns.** Preserve unknown inner payloads byte for byte and inert. Keep all potentially reachable
objects. A carrier-known remap can proceed only through complete native edges. Otherwise retain the whole
namespace or refuse the operation. Quarantine malformed or duplicate owners read-only. Repair only into
a reviewed copy with fresh IDs and demonstrably unambiguous references. Leave ambiguous targets unresolved.
**Status.** Metadata only on open and recovery. Keep disposable local issues by occurrence, generation
and route. Recompute on reopen. Exclude issues from authored bytes and transfers. Preflight independently.

### §4 lines 280–283
A saved result needs D20 §5 verified observations, trusted capture, complete coverage and a fresh D21
consumption record. Dynamic delivery stays blocked pending D20 §8 and installed writer qualification.
A missing package need not prevent an editable save. A stale preview cannot authorize delivery.

### §5 lines 319–320
Build an empty destination from an allowlist. Include only approved closure members, owned and referenced
records, native provenance edges, dependencies, proofs and exact required pages. No unrelated revisions,
diagnostics, source counters or paths. Derive new marks from the exported set in a new namespace. Preserve
IDs there where valid. Reuse the walk for historical extraction. Restore into a live cut with one fresh map.

### §5 insert before 329

**Remap.** Resolve peers only within EC composition, FC sequence or PC document. Explicit source and
asset edges use their own typed spaces. Allocate the whole copy map before rewriting any edge. Remap
owners, native links, lanes, keys, expressions, record ownership and provenance together. Revalidate
proof bindings or demote to preview. Missing targets become Unbound or block the operation. Visit EC
project duplication and Precompose, FC sequence duplication, split, import, clipboard and restore, and
PC whole-document load via id_map. Thread a destination allocator and map through Layer::duplicate and
reassign_ids, recursively, including New Smart Object via Copy. Preserve intentional contents sharing.
Give independent filter occurrences fresh placement and owned-record IDs even on shared contents.
An in-memory snapshot clone retains IDs. Validate uniqueness before every transaction and serialization.

### §5 replace lines 351–352
to authorized support. Store zero outside it, even with the mask disabled. Convert actual selection
samples via mask_at_depth to document depth, density 1, feather 0. Require unmasked intrinsic pixels on
support. Never recover color by division. Withhold editable-mask credit if only premasked pixels exist.

### §6 lines 389–397

Adopt FR1 §2.6 for lane ownership. Keep host-visible links, retired lanes and optional proof references.
A pin alone cannot restore a peer, and undo history cannot preserve retired lanes after reopen. Native
ownership costs per-host representability checks, key IDs and bilateral transfer converters. It avoids a
second evaluator for ordinary modes. D22's document table is for shared results only. It buys independent
readers and range invalidation at the cost of root joins, consent, garbage collection and stamp checks.
Detached members reduce repeated checkpoint bytes. They add a second read and atomic recovery obligations.
A table for every placement still requires complete copy walks and risks missing historical joins.

### §7 lines 403–426

- H1. Two uses, identical pin and labels, distinct private sentinels, keys and parent overrides. Reorder,
  paste, duplicate composition, precompose, undo, redo, XML and compact save, recover without package.
  Compare owner maps, exact payloads and lane targets. New IDs exceed prior marks. Changing the original
  peer cannot affect the independent copy. Repeat with unknown payload and a same-version digest twin.
- H2. Reorder effects over a transition. Select one cut with a matte and page reachable only via its slot.
  A second unselected cut owns another record, page and path. In subset, rescue and restore verify required
  closure and absence of unrelated bytes, digests and paths. Restore beside a live clip with colliding ID.
  Test a plugin-free head with feature history, false low header, and unsupported flat export refusal.
- H3. Force PC max = probe + 10,000,001 with 120 layers and a coincident old peer ID. Require the right
  peer or Unbound for known and future payloads. Exercise all nine R19 D5 callers, reorder filters, edit
  one, reopen ZIP, directory and recovery without package/model or caches. Test high placement marks.
  Adopt one candidate over transparency. For intrinsic 0.8 and a coverage ramp including 0, half and 1,
  compare stored alpha × converted mask to one output step (one ulp for float). At zero require empty
  pixels even unmasked. Else disabling shows intrinsic alpha. Include 128/255 into 16-bit and exact f32
  half. Reject double multiplication. No other candidate persists. Edit mask without guest execution.
- R19 T1–T3. Keep 20 new autosaves through 20 old ticks per video editor, old launch, discard and exit.
  Recover all by digest. Include FC stale session and PC 25-hour sidecarless crash. Old PC and FC already
  open, force old save and collection after new Save As. Require unchanged new bytes, object set and
  discoverability. Test unknown head refusal, EC sentinel loss and the two PC footage readers.
- T7. Count cold and incremental bytes over 20 FC trims with a 64 MiB future payload. Require zero
  rewrites of its unchanged object after initial staging. Compare flat refusal. Exercise both §2 examples,
  D22 NF-1 through NF-5 and mandatory recovery budget boundaries.
- Before first escape, including clipboard and queued work, freeze roots, mixed-writer and downgrade rules,
  tags, scoped maps and allocators, repair policy, native lane identity, storage union, member and proof
  grammar, reader ceilings, canonical vectors, digest domains, profiles, record dependencies, shrink rules
  and fingerprints. Freeze closure, upgrade and fallback fixtures. Diagnostics remain discardable.

## 2. D10 r2 amendments and PQ1 disposition

Accept R10's arithmetic and revise all five verdict areas. Keep the targets to expose misses. No evidence
supports moving a threshold just above a failed probe. For independent normal batch errors with σ=0.03,
1−Φ((1.10−1.05)/0.03)³ ≈ 13.66% is the old probability of at least one point miss. It is illustrative,
not measured on a Mac. Distinguish withholding from rejection. Strict evidence can still withhold often.

### D10 replace lines 3–8, then lines 12–26

Use “15 December 2026 · A6 r2 proposal after R10. D04 r2. No installed results.” Then for 12–26 use

Apply BM1-benchmarks.md (../work) H/R/S/O/C/D/U/G/W/N/A/T and P1–21 where applicable, including
retirement, correctness, cadence, load, replay and copy vetoes. §2 refines the decision on noisy ratios.
Require warm demand-to-consumption median and p95 ≤1.10× plus actual deadlines for near-native claims.
The 10% is product policy proposed for sensitivity, without perceptual or feasibility evidence.

- Graph. Compare to optimized fused native with identical footprints, rounding and sink. Require a qualified
  fused or equivalently efficient lowering before promising 1.10×. Plan and validation median ≤1 ms over
  the real channel. Time probes separately and include them end to end. Keep C glow ≤1.30× as a separate
  screen. Report unfused and tiled controls. No generic graph pass.
- Shader. Same shader work, device and residency. Checked pass median ≤1.10× and near-native test end to end.
  Zero resident pixel readbacks through consumption. Meter mixed routes separately.
- Custom. C guarded in-cache full-vector SIMD median ≤2× each, goal ≤1.30× each. Separately require ≤2×
  warm median and p95 through the real sink against matched optimized native for the slower custom tier.
  This proposed ceiling prices staging as part of the artist's wait. It grants no H or retirement waiver.
  Test UHD dirty scratch and five inputs. A miss withholds that tier. Score offline independently.
- Session and Job. Same native operations and recovery. U service median ≤1.20×, echo one frame, correction
  two. Same host work per completed Job ≤1.10× native elapsed median. Guest work also faces its own gate.
- Inference. Identical trusted model, weights, precision, device, schedule, crop and candidate count.
  Warm completed-set median ≤1.10× and interactive p95 ≤1.10×. N helper exchange p50/p99 diagnostic only.
  Count weights, cold load, worst tile/token, peaks and cancellation. Keep adopted nondeterministic bytes.
- Fallback. Match constrained native at identical quality, pressure and sink. Apply destination route gates
  plus H for parity. Report absolute times against shipping flags and fastest equivalent native, using
  the faster valid comparator. Keep a no-op negative control.

The [compute contract](../../compute.md) and

### §2 lines 39–53

**H0 first.** In each installed editor on target Mac measure an identity node through the same driver at
UHD, separately at 24/30/60 Hz where offered and through verified export. Record display or sink timestamps,
stage intervals, queue depth, busy CPU/GPU overlap and every drop. Per batch report whole identity p95 and
41.67/33.33/16.67 ms minus that value respectively. Slack is an estimate. Test whole candidate deadlines
directly. Never sum stage percentiles. Today all three remainders are unknown.

Predeclare comparisons, seeds, block lengths, counts and attempts from a separate variance and drift pilot.
Use three independent process-pair batches, balanced AB/BA. Same-build A/A first at matching sample sizes.
Report A/A dispersion and BM1 noise floor. Withhold if unresolved or floor exceeds one third of the margin
(3.33 percentage points at 1.10). Record power source, low-power mode, thermal state, core class and QoS.
Stabilize first, discard eight warm-up pairs. Include sustained ten-minute export. Cold means fresh launch,
no runner or compiled cache, zero warm-ups. Track OS cache state. Keep pressure and cold arms separate.

Per side per batch require ≥32 independent paired units for median alone, ≥400 for p95, ≥2,000 for p99,
≥20,000 for p99.9. Use the largest applicable floor. Count independent matched blocks, retain all events
inside each. Fix equal block duration and workload. Increase spacing or restart between blocks if needed.
Unresolved serial dependence, drift or inadequate precision means hold. No inference from 150 adjacent frames.
Report median of paired time ratios and differences. For tails use nearest-rank quantile on each side of
each batch, then divide. Recompute statistics by resampling paired blocks jointly within each batch.
Use percentile bootstrap intervals, ≥100,000 replicates with recorded seed, two-sided family confidence
95% via Bonferroni across predeclared batch × metric contrasts. Ensure ≥100 replicates per extreme tail.
Check coverage on pilot-like synthetic distributions and size for ≥90% joint pass at 1.05 against 1.10
before qualification. Hold if calibration fails. Do not pool batches or extend after seeing a miss.

For a ceiling, pass only if every upper bound is within it. Reject on any lower bound above it. Otherwise
hold. This replaces point-only rejection for qualification ratios. Preserve BM1 R's distinct regression
rule and retirement win in all batches above noise. Hard deadlines, counts and correctness apply on every
attempt. Include failed and dropped demands, maxima and retries. No replacement trials or noise discounts.

**Evidence debt.** R10 §2 has 420 cells, 37 inapplicable, 149/383 applicable absent (38.9%).
Missing by common, knob, five-frame, PC, resident, fallback, inference and export rows respectively
42/9/12/9/10/23/30/14. Only 21 compile cells repeat Linux measurements. All 28 p99 cells are absent.
Carry each cell with owner, control, unit, target or diagnostic, platform, status and raw evidence link.
Require measurements or reviewed non-applicability for claimed paths. Include final export throughput,
per-edge bytes and scans, process crossings, driver readbacks, peak physical editor/runner/device bytes
without shared double counting, fences, cancellation through last release and drain. Hold incomplete claims.

### D13b lines 72–75

V0–V4 harness results only screen N, A (Wasmtime/Cranelift), B (T1 and T2), C (Pulley). Qualify in
signed installed hosts under §2. Also compare identity, glow and box at W=4 and stress W=8. Require B/N
route gates, every cold first frame ≤300 ms and cancel to last release p99 ≤5 ms for proposed interactive custom.
Prefer B at warm p95 B/A ≤1.05 for both kernels. Above 1.05 through 1.15 consider offline only pending
a separately declared batching or transport improvement. Both transports conclusively above 1.15 on glow
or no approved working runner reopens topology. Hold ambiguous bands. If A unavailable disclose that and
qualify B directly against N. Require independent audit and owner approval for signing changes. Test C on
light work. Include all guest planning, sessions, reset and first touch. Never assume graph or shader immunity.

### §4 lines 103–108 and §5 lines 113–116

For §4 use these rows and note. Keep the existing §3 identity and replay rules unchanged.

| W09 M2–M5 | Wasmtime 51 Cranelift glow 1.212×, wasmi 2.0.6 14.793× | Unfused graph 2.369× misses |
| M2 G6/G7 | Wasmtime PNG 1.393× and 2.142×, reads 1.228× faster batched | Provider experiments only |
| BM1 G1a–c from B2 | Full 2.389×, tiled 1.707×, hand-fused 1.094× | Calls 1.839×, staged 2.544× |

Linux probes only. B2 used 1080p glow versus fused native. Staged exceeds even the proposed 2× target,
without measuring the installed route or in-cache C. Only hand fusion clears 1.10 numerically. W09 M3
24.116% is paired staging/kernel for one 272² input and 256² output tile. M2c dirty first touch at
1,575 µs per 4 MiB makes 128 MiB about 50.4 ms by linear extrapolation only. Affordability is unknown.

For §5 use “R10 requires revision. D13f remains over cap under repeated taps. Obtain H0, signed runner
overhead and A/A dispersion. Independent review of the revised schedules and statistics is still due.”

### Companion corrections for D04 §3–4, D13b §§1,2,7,9 and D14 A/B

Use P=126.5625 MiB UHD 32F. D04 halo 8 gives 272² at W=4 for tiles. Whole staged in-process W=1
is 12P. Direct in-process boundary floor zero. T1 editor→region→linear plus return and snapshot costs
12 plane copies at five inputs, 18P live. Direct-to-region costs seven copies, 13P if five editor
inputs disappear. Four independent region/linear sets plus one shared editor set cost 54P, not 48P total.
T2 7P assumes direct production, one snapshot and unproved private mapping. Add up to 5P dirty per worker,
heap, coexistence through reap and unfused destinations. Keep T2 unqualified. Compare measured W=1,4 peaks.
D14 halo 2 gives 260² half inputs and 11,520 B scratch if widened to float4. Price 408,931,200 B/frame
and actual serial waits at one versus two slots. Do not infer Mac speed from Linux. Apply D25 V8.

## 3. Lead votes and observations that would change them

- V1 withdraw all three. X2 lacks bindings. Restore after one digest survives EC and FC placement through
  both writers. Retention masks failures. Restore after absent/trap/reopen controls across sinks. Speed ratios
  lack signed clocks. Restore only for measured interpreter and runner profiles including planning.
- V2 adopt ≤40/100 per independent adoption source per list. One store filled AE. Collapse mirrors, retain
  uncapped tail. Revisit if independent comparable usage data show the cap displaces over ten stronger rows.
- V3 accept C3-O1. Host T0 claims press, hits and cursor synchronously. T1 echoes drafts. Guest replies can
  lag. Reconsider if triggers alone survive keyboard and rapid drag under a 100 ms sibling stall without waits.
- V4 revise X3. Keep LayerAtlas pending D14 C. Full packing defeats sparse demand. Delete after [A,B,A]
  crop, edge, revoke and repeated-time tests preserve order, charged leases and residency through draw.
- V5 accept D22 third result, two requests. Shared solves survive individual consumers. Reverse if existing
  per-placement data passes NF-1–5 including independent readers, cancellation and selective updates.
- V6 on GR1-O1 through GR1-O5, sustain with amendments below. GR1 retains withdrawal authority.
  - O1 revise. D04 r2 already rejects arity. Require unit certificate, reopened edits and peer/solo CPU/GPU parity.
  - O2 sustain. Container opening misses sample codecs. Require two hosts to reopen unknown samples by exact pin.
  - O3 sustain. General batch permits unrelated operations. Require generated HostOp-only traces in all adapters.
  - O4 split slow from faulty. Bound repeated slow retries. Reverse on starvation in 180 ms vs trap scrub tests.
  - O5 favor explicit reviewed read-only sibling sets. Two picks break import. Reject if undeclared files open.
- V7 FR1 §6 in order. Ranked changes 1 adopt with native links, 2 adopt optional plan, 3 reject as replacement.
  1. Keep bounded probes for adaptive ROI. Make plan optional. Cut probes if reductions alone fit the same budget.
  2. Default stage/edge on ports. Keep five bases for exactness. Fold after bracket, hold and fifth-anchor tests.
  3. Fix binding by versioned offer to avoid ambiguity. Split registrations if one entry fails FC reverse or EC peer.
  4. Add differential fixtures. Shared bypass hides errors. Keep census/checks until bypass and revoke tests pass.
  5. Keep live tuple, drop saved errors. Routes diverge. Restore if reopen needs failure before first run.
  6. Accept native lanes to avoid duplicate values. Reopen if first required key loses ease or identity on round trip.
  7. Test interpreter for light work to avoid crossings. Move it if signed planning exceeds 1 ms or UI misses.
  8. Teach node/session/asset for simplicity. Retain registry and audio. Expand if Provider cannot fit accurately.
  9. Keep six for clarity. Deny reserved families. Add record scope at NF-5 or transfer on a required legal case.
  10. Offer three. Native authority is unqualified. Reopen helper research on a >2× codec without lowering.
- V8 count repeated shared taps under plugins-home/docs/system/limits.md:117. Gather alone 373,248,000,
  search plus gather 1,907,712,000 > 268,435,456. Withdraw L-014 fit. 144,428,400 counts preload and
  transfers. Exclusion requires owner approval of a revised rule and independent local-work bound, then timing.
- V9 accept D20 equality as sufficient under verified deterministic capture only. A changed probe can redirect
  reads. Reconsider on equal trace with unequal reference bytes. Require unchanged/unused-key pass, probe-only
  change refusal, trusted binding and fresh D21 sink evidence. Dynamic final reuse remains blocked.
- V10 uphold R08 §9. Web shares the command route (plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:181).
  Hold removal until web install, equal pixels, limits and worker loss pass or owner explicitly changes scope.

## 4. Recovery portfolio by family

Estimated ranked reach, not a count of sufficient fixes. Join D16 Cases IDs (expand ranges and include the
four C10 transcript IDs) to exact tokens in id/basic/advanced/edge across the three e837f7e pass1 TSVs.
Count each host-product row once per family. Exclude blocked-only matches and C30’s explicit non-example AE100.
Rank the first eight by reach, then direct id matches, then C number. C05 wins the tie at five
against C02 and C11 with 5 direct IDs versus 2 and 4. Rerun with reviewed pass two and verify actual first breaks.
O = Opus 5.5 High, S = Sol 6.2 High, F = Fable 5.2 High. B means D16 brief. ~ partial, — absent.

|Family · reach|Owner/model|Recovery question|Input|Exit test|Brief|
|---|---|---|---|---|---|
|C01 Scripts 14|Automation F|Can artists compose local edits?|AE082 + G3 ops|Loop keys, deny extra edit, undo once|~G3|
|C10 Tracking 12|Analysis S|Which solves survive trim?|NF-1 + PR017|Shift 12, preserve Zoom, ripple cues|B1/D22|
|C16 Type 11|Text O|What identifies a cluster?|AE072 + bidi runs|Edit Indic ligature, follow logical range|—|
|C28 Batch 8|Replay F|Can a cold drop run?|PC118 + two files|Revoke on file two, no second edit|~G3|
|C13 Retime 7|FC clocks S|How integrate speed?|PR046 + VFR ramp|Match reverse, hold and interior oracle|~B3|
|C07 3D 7|Scene S|Can mesh cast and receive?|AE019 + depth|Move occluder, verify both shadows|~B5|
|C17 Captions 6|Mux O|How carry timed cues?|PR025 + 708 cues|Ripple then demux exact times and styles|~B4/B6|
|C05 Colour 5|Colour S|Where does log end?|PR036 + two spaces|Match LUT and glow after view in EC/PC|B2|
|C02 Templates 5|EC/FC F|Who evaluates shared controls?|40 CSV rows|Fix row 17 then update all or flag stale|B6|
|C04 RAW 0|Source O|Who owns development?|PR083 + proxy|One WB edit reaches three uses and invalidates proxy|B3|
|C06 HDR 3|Signal S|Which peak is tagged?|PQ ramp + two encoders|Match decoded peak and metadata|B2/B4|
|C09 Fluid 1|Solver S|Can emitters share a cache?|AE021 + two emitters|One solve, edit invalidates both|~B1|
|C11 Roto 5|Matte O|How far to propagate?|NF-2 + anchors|Change middle, retain outside chunks|B1/D22|
|C12 Paint 2|EC paint O|Who owns clone time?|PC075 + timed stroke|Slip source, compare locked and shifted|—|
|C15 Deep 2|Planes S|How bound sample lists?|PC077 + deep EXR|Exact ID after offset and deep holdout|B5|
|C19 Repair 0|Audio S|How select frequencies?|Two tones + lasso|Repair one, preserve out-of-range samples|—|
|C20 Loudness 0|Mix S|Which mix is checked?|Encoded stereo + gain|Match independent decode within 0.1 LU|B4|
|C25 Queue 3|Consent F|Can headless work inherit consent?|AE096 + queue|Expired grant stops before write|—|
|C29 Print 4|Proof O|What pins output intent?|PC066 + ICC spots|Swap intent, reproof, preserve ink IDs|~B2/B5|
|C30 Access 0|QC S|Which frames flash?|Full-only strobe|Flag decoded frames, cancel leaves no file|B4|
|C31 Stereo 3|Views S|Where does each eye wrap?|PR045 + seam|Blur wraps without eye bleed|—|
|C33 Conform 3|Interchange F|How reattach live use?|PR082 + cut|Round trip exact pin or refuse changed peer|~B6|
|C34 Provenance 0|Writer O|Which models contributed?|D21 + adopted fill|Recover used digests, exclude rejects|~B4|

## 5. Dispatch in order

Use pins above, D04 r2 and the delivered SHA-256 of D25 for all. PI1 input checks before dispatch.
Fresh reviewers, no author or lead review credit. Archbox reads by commit and supplied hashes only.
Mac opens primary pages after a reader check. All exits here are design tests or traces, never execution.
Keep running work. Reuse any matching assignment. Hold duplicate ranking and unpinned reviews.
Fill freed seats alongside existing work within Mac 10–15 and Archbox about 10 including leads.

|ID/site/model|Question → owned file|Additional inputs|Acceptance|Fresh reviewer|
|---|---|---|---|---|
|P2 Arch S|Can old writers touch new roots? → P2.md|R19 T1–3, D25 §1 sources|Trace all old matchers and GC|O storage|
|R2 Arch F|Can NF-1 survive ID remap? → R2.md|D22 §4, NF1–5, R19 T4–6|Replay maps, stamps and denial|S data|
|Q2 Arch O|Can noisy runs falsely pass? → Q2.md|R10 §§2–6, BM1 H/R|Recount 420, check CI coverage and power|S QA|
|W2 Mac O|Can FC use stale PC footage? → W2.md|R19 D12, R08, D20 §8|Trace v2 ±full PNG to sink|F media|
|L2 Arch S|Do native lanes round trip? → L2.md|FR1 §2.6, D06–08|Matrix of key, UID and expression loss|O SDK|
|U2 Mac F|Can keyboard finish a warp? → U2.md|D15 §§2,4,6,8|Walk stall, focus loss and one undo|O UX|
|T2X Arch S|Can generic packing replace X3? → T2X.md|D14 C, D13a|Rebuild sparse demand and fence ledger|F GPU|
|G2X Arch S|Can isolation lie? → G2X.md|D18 §1, D06, D21|Trace solo and matte in both renderers|O export|
|B2X Mac O|Which colour fields freeze? → B2X.md|D16 B2 URLs, D21 Signal|Two spaces, refusal and PQ oracle|S colour|
|J2 Mac F|Can fill use local weights? → J2.md|D13c §§3,4,7 primary terms|Separate weights, code and F-J1|O models|
|C2X Mac S|Does web lose filters? → C2X.md|R08 h, D08 §9, BM1 W|Map install to worker loss and parity gaps|F web|
|A2X Arch O|Can an update cross consent? → A2X.md|D13b §4, D18 G3, D22 NF5|Three-host deny/revoke trace|S runtime|

**New objections.** A6-O1 old FC can ingest a newer composite. Withdraw after W2 and installed v2 tests
exclude stale delivery. A6-O2 D22 hashes a time map NF-1 requires it to ignore. Withdraw after R2 and
trim, retime and relink replay distinguish producer support from consumer mapping. A6-O3 noise can masquerade
as a decision. Withdraw after independent coverage and power checks plus installed H0/A/A calibration.
A6-O4 nearest-anchor NF-2 would redirect frame 61 from 50 to 70. Withdraw when directed correction at
70 preserves frames 0–69 and invalidates exactly 70–99 under independent replay.
