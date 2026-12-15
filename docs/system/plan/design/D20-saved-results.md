# D20 · Saved results when the guest is gone

> **Integrator note (Fable, 15 December 2026).** Task D20, Sol 6.2 High, last written 06:55 UTC. Recorded as delivered,
> not reviewed. It answers objection A4-O2: a saved result may be reused with the guest gone only when every value the
> guest observed was recorded and the host can check each one again. Its counterexample (a probe picture at frame 910
> flips which neighbour an output at frame 900 uses) is worked on paper and has not run. Its byte costs are
> arithmetic. The three investigations it asks for are in the [queue](QUEUE.md); the delivery question is part of task
> D23. The matching row in the [register](LIMITS.md) is L-031.

15 December 2026 · task D20 · draft, not reviewed. Inputs are plugins-home `7c1762d` (D04, D13a, D19, D03,
QUEUE, persistence and compute), EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft
`f488dbacd4bb` and the public papers cited below. Source reading and paper calculations only.

## 1. Decision and scope

**Inference.** There is no bounded, guest-independent description that recognizes every equivalent edit
for an arbitrary guest. Store a **host-captured observation trace** with a replayable selector for each
effective observation, and one ordered commitment to their exact values and resolved input identities
per output sample or qualified slice. Verify it on the current immutable request. This proves reuse on an
unchanged observation path, including bounded dynamic plans. A changed observation can still lead to the
same graph, resolved render reads and pixels. The trace alone supplies no proof for that case.

Use two distinct equality predicates. **Render equality** is the same ordered effective render reads
(exact stage, support, identity and request) and the same canonical output bytes at the placement handoff.
**Observation equality** includes the selector and canonical answer for everything exposed to the computation,
including controls that happened to be immaterial. With the exact execution contract, observation equality
implies render equality. If “same inputs” means the entire ordered observation transcript, its equality is
also necessary by definition. The difference matters when a used parameter changes and the same branch
and output survive. An edit to a key outside all sampled evaluations passes when those evaluations and
other observations are unchanged.

**Observation.** D04 separates plan, actual resolution, sealed admission and publication
(`docs/system/plan/design/D04-contract.md:23–41`). D13a separates requested basis from exact resolved
support and stage (`docs/system/plan/design/D13a-temporal.md:16–84,100–119`). D19 holds dynamic fallback
pending a verifiable dependency description, keeps native save possible and makes reopen metadata-only
(`docs/system/plan/design/D19-placement-record.md:263–283`). A4-O2 is explicit in D03 and queued as D20
(`docs/system/plan/design/D03-merge.md:127–130`, `docs/system/plan/design/QUEUE.md:189`).

**Observation, public, read 15 December 2026.** Verifying traces in build systems record prior dependency
keys and hashes and rebuild when a dependency changes. Self-adjusting computation uses executable change
propagation to obtain from-scratch consistency. The missing-guest case has no general rebuild step.
[Build Systems à la Carte, §5.2](https://simon.peytonjones.org/assets/pdfs/build-systems-jfp.pdf)
[A Consistent Semantics of Self-Adjusting Computation](https://arxiv.org/abs/1106.0478)

## 2. Plan classes

**Inference.** One placement can combine classes. Classify each input channel through plan, probe, run and
the upstream closure. A fixed pixel footprint can still have a data-dependent upstream stage.

- **Static.** The versioned host entry/slot contract can enumerate fixed reads. Re-resolve stage, time,
  edge, geometry, layout and actual support, and compare exact identities and any controls used in run.
  A supposedly fixed list declared only inside an absent guest needs captured selectors like a dynamic plan.
- **Parameter-dependent.** Capture typed, evaluated values at each observed clock and instant, including
  referenced bindings, evaluations through expressions, presence and defaults. Replay those selectors
  and the prior chosen reads. Equal answers prove the same choices. The host can derive new choices after
  a change only when the choice rule is itself authoritative host data.
- **Data-dependent.** Capture each native metadata field or probe recipe, its source selectors, status and
  answer identity in round order, plus the later chosen reads. Replay actual lookups or reuse a verified
  answer for unchanged dependencies. A changed probe answer needs the guest or a complete host rule.
  Parameter-only rules cannot model arbitrary probe-driven branching.
- **Stateful.** A fixed seed plus the RNG definition and deterministic stream assignment reduce seeded
  randomness to ordinary inputs. Immutable analysis and blobs need the observed validity, stamp, type,
  version and exact bytes or range. Feedback needs a verified predecessor identity and a rooted, replayable
  state prefix. A mutable instance or cache is admissible only if reset or observationally irrelevant, or if
  all relevant state and its lineage are explicit, immutable and independently verifiable. An opaque payload
  exposed in full is one observation of the whole payload. Merely saving a cache tag proves no lineage.

**Observation.** The design already charges temporal contributors, anchors and probes, and stamps analysis
status and ranges (`docs/system/compute.md:266–285,372–384`). D19's SourceStamp carries a rendition, source
range and time map per port (`docs/system/plan/design/D19-placement-record.md:146–152`). Typed analysis
state has explicit Fresh, Stale and Missing semantics (`docs/system/persistence.md:356–379`).

## 3. Candidate descriptions and failures

**Derivation.** Assume 600 s at 30 fps, 18,000 final frame requests, and one five-frame window per request.
The table gives illustrative description sizes excluding common coverage, assets and shared tables.
One SHA-256 digest is 32 B. A single clip digest can be 32 B, with whole-clip granularity.
FA means a false acceptance, FR a false refusal against render equality.

- **(a) Output digest.** 32 B/frame, 0.55 MiB per clip. Checks stored output integrity. A relevant input
  edit leaves that integrity intact (FA). A verifier that refuses all unchanged clips commits FR.
- **(b) Resolved-read digest.** 32 B/frame, 0.55 MiB per clip. Checks identities if a host recipe or
  other source supplies selectors. Old reads can match while a control selects a new peer (FA). With no
  selectors the candidate can refuse an unchanged dynamic request (FR), or guess. Substituting a coarse
  revision can reject an unused edit (FR).
- **(c) Full observation trace.** 384 B/frame, 6.59 MiB per clip in the compact example. Checks the old
  choice path, selected reads, value bytes and execution guards. Sound under §4. A changed observation
  with equal render results causes FR. Omitting an eager input or run observation permits FA.
- **(d) Declarative read function.** Example 256 B once + 32 B/frame, 0.55 MiB per clip. Recomputes
  supported read choices. A pixel-only opacity change can pass (FA). A parameter-only grammar cannot
  express arbitrary probes. Withholding a safe case outside the grammar or comparing whole lanes causes FR.
- **(e) Executable plan only.** Example 64 KiB once + 32 B/frame, 0.61 MiB per clip. Recomputes the
  exact plan if planning dependencies are present. A changed run-only blob can pass (FA). Missing runtime
  or probe support can refuse an otherwise equal request (FR). The plan remains executable guest logic.

The sizes for (d) and (e) include a per-frame comparison root only. Complete versions must still identify
run inputs, execution semantics and output provenance. They can need the same validation as (c).
A host-owned recipe defining both planning and pixel semantics could run the entire specified computation.
A descriptive projection supplied by a guest needs equivalence by construction or a separately verified proof.

**Counterexamples.**

1. **(a).** Save a green result and change the selected peer to red. The saved green blob authenticates as
   green. It says nothing about the new request.
2. **(b).** At output frame 900, read an animated lane `choice` at effect time and use a native scene probe
   over a marker picture at frame 910 as a second control. Its threshold and observed metadata select
   processed peer A at `LocalFrame(-2)` or peer B at `LocalFrame(+2)`. Change only the marker picture at
   910 so the choice flips. Keep the placement, old A at 898, and its bytes, effects and identity unchanged.
   Rehashing the old render reads accepts the wrong picture. A parameter-only variant reads a held choice at
   910 via an explicitly admitted off-time parameter query and changes the key there.
3. **(c).** Change an observed threshold from 0.1 to 0.2 while the probed value is 0.8. The branch,
   ordered resolved render reads and output bytes all stay equal. The trace correctly reports a changed
   observation and conservatively refuses delivery. A lane key that the guest never samples at this request,
   and which changes no observed value through interpolation or expressions, must pass.
4. **(d).** Let the expression correctly enumerate every read of a five-frame filter. Change a pixel-only
   mix amount evaluated in run. The read function returns the same five identities and says nothing
   about the byte change. A rule that also models that mix still needs a proof for other pixel behavior.
5. **(e).** The exact planner always emits a custom kernel with the same named buffers and geometry.
   Run consumes one byte from a bound immutable analysis range as a gain. Change that byte while leaving
   the planner's result and picture supports fixed. Replanning and comparing only read identities for pictures
   accepts stale output. Full observation checking closes this hole, with the executable retained.

**Further edit checks.** A peer's own gain edit changes the `PeerContent` prefix at the sampled time even
if the media ID and raw pixels match. A same-name relink can change media bytes, the presentation index or
metadata even with the file size and mtime preserved. Changing the working transform, ICC, alpha or decode
interpretation can change observed pixels with the source bytes unchanged. A proxy switch matters where the
resolver actually chooses a proxy. A viewer-only switch leaves an original-only final route unchanged.
An upgrade which changes a native kernel's rounding invalidates its execution guard even when the exact
package and all media match. An unrelated upgrade can pass when the relevant semantics remain qualified.

## 4. Soundness, minimality and what capture must enforce

**Derivation.** Fix the occurrence request and initial semantic state. Induct on the deterministic observable
execution. Prior equal answers put the computation in the same logical state. It issues the same next
selector, request or probe, or terminates. The verifier has independently established that the recorded
selector under that preceding context still returns the same typed value or resolved identity and bytes.
Induction therefore reaches the same end, with the same ordered reads, selected graph and output. Apply
the argument recursively to each upstream dependency, using qualified native results or qualified saved
evidence with a fully checked dependency closure. Use stable logical ordering for parallel independent
queries and check that scheduling cannot change observable order or output. Validate the stored bytes and
their association with this capture. Content digests give engineering equality under a cryptographic
assumption. Literal collision-free equality would require canonical byte equality or injective object
identity with independently established mapping.

**Inference.** For a black-box guest, any omitted distinguishable observation can be the one branch
discriminator or byte copied to the output. Omit its selector and the host cannot know where to look after
reopen. Omit equality evidence and it cannot know what was observed then. A shared descriptor or resolver
can supply some selectors implicitly. One ordered commitment suffices for all their answers if failure only
needs a sample-level diagnostic. Per-answer hashes buy localization, early rejection and reuse.
No claim of absolute byte minimality is possible across codecs or domains.

**Derivation.** For a total deterministic planner, let an observed n-bit control be `x`. At capture
`x = 0` it always reads A and outputs A. At other values it may read A or B according to any truth table.
All these planners can have the same capture transcript and pixels. The exact acceptance predicate on edited
values can be any of 2^(2^n−1) sets. Distinguishing all of them in general needs up to 2^n−1 bits of
behavioral information, or an evaluator or oracle with that information. The pin identifies an implementation.
Using it to look up its acceptance predicate amounts to retaining that information elsewhere. A bounded
domain can carry an exhaustive table, but its size scales with the domain. Unbounded state or observations
invalidate any uniform finite record bound. This example needs neither nontermination nor random behavior.

**Proposal.** A qualified profile must define each of the following as deterministic.

- Exact package, entry, slot semantics, immutable state and startup, including the same observable
  environment and a fixed complete seed/stream rule. No wall clock, unseeded randomness, ambient locale,
  persistent worker memory, network or host-call channel outside the recorded contract.
- Host-owned capture of values during declare, resolve, probes and run. Capture implicit and eager inputs as
  well as explicit calls. If a guest gets a whole parameter struct, record that struct's observable values
  or qualify a narrower access API. The host cannot infer which private fields were used. Record errors and
  absence, enumeration order, interpolation support and branch-relevant metadata. Qualification requires
  deterministic success semantics, with timeouts and interruptions handled by admission and publication.
- Pinned or proven bit-equivalent temporal resolver, decoders, color transforms, native kernels, models,
  shader translation and arithmetic profile. Pin rounding, evaluation order, NaN and signed-zero semantics,
  precision, RNG and initialized bytes wherever observable. Choose an exact CPU profile first. A GPU profile
  needs repeatability through its driver, math mode, dispatch, tiling and reduction order. An adapter name
  or an error tolerance is insufficient for byte equality.
- Resolved need identities bind exact presentation contributors, weights, stage/prefix and leased planes,
  including ROI and halo. Record all outcomes visible to the guest. For a pure host probe, equality can be
  determined by its canonical answer after recalculation. Include backing input identity where that backing
  input is independently part of the required read set. Equal statistics alone cannot validate a pixel read.
- Capture uses the bytes the guest and native kernels actually received. Validation compares current
  authorized answers against one pinned snapshot and pins actual external versions through publication.
  Revision numbers and cache keys may accelerate a check once their scope and coverage are proved.

**Observation.** The compute draft bars host calls in plan and run, yet supplies engine-managed inputs and
services (`docs/system/compute.md:30–43,372–384`). Its cache rules already include observable values and route
revisions. The E profile requires equal bytes, while cross-GPU T comparisons allow error
(`docs/system/compute.md:1489–1506,1560–1575`). D19 says a package pin leaves host and device math variable
(`docs/system/plan/design/D19-placement-record.md:226–237`). The existing editor gaps are in §7.

## 5. Durable shape and verifier

**Proposal.** Add a versioned proof reference to D19's SavedRendition via a new critical payload version.
Keep the analysis SourceStamp. The proof has observations of relevant stamp and validity state with enough
resolver information to establish that validity. A SourceStamp's per-port interval and map cannot encode
observed choices, precise disjoint supports or probe rounds. Legacy inputs_digest remains readable as a hint.
For new captures its slot can commit to the proof index. Proof-free legacy fallback cannot qualify a dynamic
request. Use managed immutable objects with the same atomic retention and transfer as rendition assets
(`docs/system/plan/design/D19-placement-record.md:285–304`).

```text
SavedRenditionV2 {
  content, coverage, quality, inputs_digest: Hash, proof: ProofRef?
}
ProofRef { schema: u16, index: ManagedMember, capture: CaptureAttestation }
ProofIndexV1 {
  owner: NativeOccurrence, entry: EntryPin, slot: ProfileVersion,
  semantic: ProfileVersion, rows: OrderedMap<Demand, SampleProof>
}
Demand { clock: ClockId, time: RationalTime?, stage: StageId, ports: PortSet,
         grid: Grid, region: Region, layout: Layout, quality: Quality, route: RouteProfile }
SampleProof { selectors: BoundedVec<Query>, answers: Hash, output: OutputSliceRef }
Query =
    Param(OwnerPath, ParamId, ClockedTime)
  | Binding(OwnerPath, PortId)
  | Meta(InputLocator, MetaField)
  | Probe(RoundId, NativeProbeRecipe)
  | Need(OwnerPath, D13aNeed)
  | State(OwnerPath, StateSelector)
  | Semantics(SemanticComponentId, QualifiedRoute)
InputLocator = BindingPort(OwnerPath, PortId) | PriorNeed(QueryIndex)
StateSelector =
    Seed | OpaqueState | Analysis(Name, SourceQuery) | Blob(Name, ByteRange)
  | Checkpoint(StreamId, ClockedTime) | Context(ContextField)
CaptureAttestation = HostReceipt { issuer: TrustId, statement: Hash, seal: Signature }
OutputSliceRef { port: PortId, asset: Hash, selector: ContentSlice }
NativeOccurrence { namespace: DocId, path: Vec<OwnerId>, placement: PlacementId }
ManagedMember { digest: Hash, length: u64, role: AssetRole, object: NativeObjectKey }
```

`OwnerPath` is a namespace plus a bounded vector of native owner and slot IDs. `StageId` names the
versioned placement output stage. `ContentSlice` selects an exact carrier frame or tile range and its grid.
`SourceQuery` is an analysis source-time selector with exact clock, covered interval and port binding.
Reuse D19 managed object roles, content envelopes and identity types.
`D13aNeed` is the original port/basis/stage/edge/region/plane request, resolved again from the demand and its
scope. `ClockedTime` encodes the exact replay rule on a named clock, with rational value or bounded relative
selector. `ContextField` names offered ambient-free values such as projected time, exposed option or model
presence. `NativeProbeRecipe` is bounded, versioned host operations and literals over admissible inputs.
The validator defines canonical response tags and schemas for every query. A query can refer to earlier
verified answers through typed indices. It carries neither guest instructions nor a branch evaluator.
Need answers include support,
typed identity, before-placement or peer prefix, and exact grid/layout. Semantics answers cover every
component capable of changing the run, including which kernel revisions appeared in the sealed graph.

The per-row SHA-256 root binds domain/version, demand and ordered length-delimited `(selector, answer)`
encodings. Capture binds the owner, entry, coverage, quality, proof index, every asset digest and slice mapping
to a host receipt. A document's self-consistent hashes prove integrity only. For arbitrary supplied documents,
verify provenance under an accepted issuer or refuse. A locally trusted immutable capture is equivalent if
the host can independently establish the same binding. The seal conveys no permission. Share dictionaries
and managed pages. Drop duplicate observation selectors only when the capture contract proves that each
occurrence observes the same immutable answer. Missing or unknown selectors fail closed.

1. **Capture.** Instrument the host boundary and seal the complete trace after checked output, on D04's
   guarded publish path. Capture known final coverage. Attach only pure, successful results. Make records
   and assets durable together. A failed capture leaves editable data recoverable.
2. **Reopen.** Check shapes, limits, references and available provenance using metadata. Preserve missing
   objects and show the last picture with status. Defer paid resolution to an admitted consumer.
3. **Validate.** Check current rendition-use policy and snapshot, entry pin, ownership, route, asset integrity
   and coverage. Resolve all queries in recorded order under current scope, including negative results.
   Reuse memoized verified answers inside the snapshot. Compute and compare the root without guest code.
   Compare the guest-observable result even on a hit. Carry a saved-rendition warning in final receipts.
   Refuse affected final output on mismatch, missing evidence or unresolved dependencies. Use a permitted
   marked preview where applicable. Accept a coverage
   superset only with proven slice equivalence.
4. **Consume.** Carry the result and proof identity through prefixes, cache reuse and writer handoff.
   Recheck live authority, external version and consumer ticket at reuse and publication. A queued export
   uses its own immutable cut, with live authority checked independently.
   Copy or split may share proof objects only if trusted rebind proves unchanged occurrence semantics;
   otherwise preserve rendition as preview evidence or obtain a new capture.

## 6. Costs and limits

**Derivation.** A compact binary example uses 64 B of row overhead (four 8 B indices or references and one
32 B root), five 32 B need selectors, six 16 B control/metadata selectors and two 32 B probe references.
Total: `64 + 5×32 + 6×16 + 2×32 = 384 B/frame`, or `384×18,000 = 6,912,000 B = 6.59 MiB`.
Keeping 13 per-event digests adds `13×32 = 416 B/frame`, for 800 B/frame or 13.73 MiB total.
Selectors here are indexed into shared tables for owner, clock, exact rational, stage, recipes and profile.
The estimates exclude those tables, framing, authenticating the index and output assets. Variable per-frame
recipes, additional tiles and nested work increase these costs. D19's inline JSON/base64 is undesirable
for these rows. Use a versioned managed proof object with bounded canonical decoding.

**Derivation.** Two 64 KiB probe batches stored verbatim would be `2×65,536×18,000 = 2,359,296,000 B`
(2.20 GiB). Hash an answer at capture and replay it without saving the raw answer. Five 3840×2160 RGBA16F
planes per request, recorded as pixel bytes, would be `5×3840×2160×8×18,000` bytes (5.43 TiB), before
deduplication. Five requested frames per row yield 90,000 need occurrences. A contiguous sliding window
with two handles each side can touch only 18,004 distinct inputs when stage, grid and support remain shared.
Interpolated support, varying tiles, nesting and data-dependent branches can remove that saving. Replay
cost is selector traversal plus actual host work, including decode, native rendering and probes on misses.
Large probes and transitive revalidation may dominate storage and verification time.

**Proposal.** Bound counts, depth, decoded record bytes and work across all probe rounds, tiles and transitive
dependencies of the proof. As a first fixture ceiling, use 2,048 selector events and 256 KiB encoded per
output sample, and 256 MiB per placement's managed proof assets, subject to tighter native carrier limits.
These are proof eligibility caps, with no change to normal live limits. At 256 KiB/frame, 18,000 rows alone
would be 4.39 GiB, so the placement cap matters. Strip no observation when a cap is hit. Discard or omit the
proof for the unsupported coverage and leave draft or native bake routes. D13a's 32 local samples, four
anchors, up to 256 transitive needs and depth eight are useful existing bounds. They do not cap every guest
observation (`docs/system/plan/design/D13a-temporal.md:165–173`). Fuel and time bound attempts, and do
not establish a portable observation bound on their own.

## 7. Native check points

**EffectCraft observation, `212e73e0a0af`.** The processed layer key and temporal prefix key select
different stage scopes. History with off-time expressions can be unkeyable. Footage keys incorporate
source time, blend support, proxy and color pipeline. Composition hashes cover reachable project
structure and renderer version. Viewer disk hits precede the renderer, with a file read log whose
native stamp is length and mtime. Off-time peer content can use a different path from source plus masks.
(`crates/render/src/cache.rs:792–838,919–962`, `crates/render/src/disk_cache.rs:2085–2152`,
`crates/ui-egui/src/frames.rs:705–708,2152–2165`, `crates/render/src/reads.rs:1–28`,
`crates/render/src/fx_host.rs:170–195`, `crates/effects/src/plugin.rs:665–682`. The last path collapses
Source and Masks to one off-time branch.)

**EffectCraft proposal.** Reuse the native layer/prefix and composition hashes as lookup hints, and the
file log as a traversal aid. Add exact stage and content receipts. The existing keys do not prove guest
choices, exact decoded bytes, off-time expression dependencies or current package authority. A comp-wide
hash may change for an unused lane key. Validate before CPU/GPU layer or viewer disk reuse, at export
preflight, and before handing rendered planes to the writer, including direct GPU YUV. Save checked assets
beside the placement and parse evidence on reopen before first demand. Hooks at
`crates/export/src/lib.rs:233`, `crates/export/src/encode.rs:386–400`,
`crates/engine/src/cmd/file.rs:42–66,113–127`.

**FilmCraft observation, `9a5b06ca4b9f`.** The preview lookup precedes normal planning. It uses a covering
part of an FNV128 segment hash over sequence settings and native clip/source records, normalizing some
positions and metadata. The writer makes a display-referred SDR ProRes preview with full-resolution sources,
then captions are added live. The media picture key adds an in-session generation and proxy selection.
Neither key binds actual presentation samples or the dynamic support outside the segment. The legacy
off-time effect environment skips earlier temporal effects. (`crates/ui-egui/src/frames.rs:1620–1659`,
`crates/engine/src/previews.rs:530–544,669–672,686–704`, `crates/render/src/preview.rs:134–207,307–341`,
`crates/engine/src/media_pool.rs:459–484`, `crates/project/src/item.rs:260–279`,
`crates/render/src/vfx.rs:122–145`.)

**FilmCraft proposal.** Use segment/frame and picture keys for indexing only. Verify at Program preview
lookup or before supplying a source to the planned stage. Persist final placement evidence separately from
monitor previews. On export preflight use the queued cut, exact handles and original/proxy policy. Verify
before selecting CPU, GPU float or the direct RGBA8 branch and again at the actual handoff. Hold direct RGBA8
for bound placements until the branch is qualified. Save and reopen trace references in flat/folder carriers
with D19's version gates. Hooks at `crates/export/src/run.rs:122`,
`crates/export/src/pipeline.rs:288–342`, `crates/engine/src/commands.rs:5820–5833,5975–5992`.

**PhotoCraft observation, `f488dbacd4bb`.** Composition sees the smart object's cached surface via the
layer accessor. Persistence saves and restores that surface separately from smart filters. Placed stage keys
include source bytes, placement and format. The recursive filter key hashes the preceding stage, command,
params, blend, opacity and the Equalize-specific mask. The stack checks command authority on cache hits
and mixes the outer filter mask afterward. The placed key includes the document profile explicitly for SVG.
(`crates/doc/src/lib.rs:877–883`, `crates/compose/src/content.rs:82,280–289`,
`crates/format/src/convert.rs:184–197,599–612`,
`crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:38–69`,
`crates/engine-core/src/cmd/smart_cmds/rendering.rs:587–626,643–649`.)

**PhotoCraft proposal.** Reuse source-byte and stage-key plumbing, then attach validated proof identity at
materialization and carry it through smart surfaces, composition prefixes and GPU textures. The cache's
native command and JSON inputs do not prove a plugin pin, grant, dynamic probes or every color/layout
dependency. Its prefix is also a different stage from the already masked output. Check before Canvas reuse,
derived edits and flat/layered export, at the scratch/renderer preflight and actual writer. On native save
preserve live placement and objects, and omit or label an unqualified composite preview. Reopen validates
the carrier and flags unverified surfaces before demand. Initial qualification is static-time only.
Hooks at `crates/io/src/lib.rs:1340–1370,1437–1456` and
`crates/format/src/store.rs:314–330,449–467,1140–1154`. D13a withholds temporal PC
(`docs/system/plan/design/D13a-temporal.md:155–159`).

## 8. Discriminating experiment and refusal boundary

**Proposal.** Capture a final five-frame result from the host-instrumented peer/offset fixture in §3.
Give A and B unique pixels in each source picture and a peer effect with an identifiable output.
Create three independent edits of the same captured document. For each, take the exact engine profile
and frozen snapshot. Measure cold and warm verifier time, bytes and host read counts. With the guest
absent check host-only eligibility. Restore exactly the recorded implementation, disable reuse for the
reference, then diff exact ordered selector/support identities and stage output bytes. Verify both
preview status and the actual writer handoff, including first use after reopen.

| Arm | Edit | Expected host-only result and oracle |
|---|---|---|
| Unchanged | Reopen and issue the same demand | Accept. Reference reads and bytes equal. |
| Unrelated | Edit an unused held key, outside interpolation support | Accept, same reference reads and bytes. |
| Relevant, out of frame | Change the probe picture at 910 for output 900 | Refuse, B at 902 replaces A at 898. |

Use EC and FC on qualified temporal routes. PC uses a spatial analogue with an unsampled control and an
off-ROI probe of a separately supported source region, after those selectors qualify. The cheapest
plausible wrong verifier re-resolves and hashes only the previously chosen render pictures. It passes unchanged
and unrelated arms and wrongly accepts the third. An entire-placement or document hash fails the unrelated
arm. Run the threshold edit from §3 as a separate control to expose conservative refusal. Repeat with peer
stack, same-name relink, color, proxy and rounding edits, plus a mismatched output asset or stale cache.

**Refusal boundary.** Keep dynamic delivery blocked until the capture, verifier and writer fixtures qualify.
Each block has a primary cause class.

- **SDK operation.** Opaque or missed observations, unbounded query/state, nondeterministic branches,
  live randomness, clock, opaque helper state or unrooted feedback. Require a qualified deterministic
  closed execution, restore a qualified implementation, or use an explicit Bake or Freeze.
- **Host change.** No exact stage/decoder receipt or native probe replay, unknown critical proof format,
  excluded or unproved route or history, incomplete tile/port coverage, exceeded proof budget, or a used
  kernel whose semantics changed. No final substitution from a monitor or cached composite.
- **Hardware.** Changed or nondeterministic device math without a proved equal-byte route. A tolerance-only
  delivery contract is a different promise and needs an explicit decision.
- **External dependency.** Missing or mutable media, decoder, external model, font or service when authorized
  immutable evidence cannot establish the current observation. Filename and timestamp alone give no proof.
- **Policy.** Current authority disallows the use, revocation takes effect, or trusted capture provenance
  is unavailable for a supplied document. A final rendition can be usable while its exact package is
  absent if current policy permits this saved content and all independent checks pass.
- **Missing information.** A changed observed value with unknown semantic effect, a legacy digest with no
  selectors, missing/corrupt objects, or an executable-only probe or upstream prefix that cannot be verified.
  The exact equivalence of arbitrary changed paths stays unknowable from the saved trace alone.

An explicit native Bake or Freeze records the artist's decision to use the materialized result as a new
native input with defined coverage and identity. It makes no claim about a fresh evaluation of the retired
live placement. If the desired pixels cannot be recovered with known provenance and the artist has no
approved materialization to adopt, the affected final route refuses.
