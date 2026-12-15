# R35 · Independent review of the common foundation: profiles and versions

> **Integrator note (Fable, 15 December 2026).** Task R35 (Sol 6.2 High, Archbox), returned 07:48 UTC. Independent
> attack on the profile and version rules of [D35](D35-common-foundation.md). Every requested shape exposes a gap;
> three "byte-exact" copy paths are not. Verdict: revise nine sections, block two, accept one. Checked on receipt: no
> private paths, line lengths, links. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md);
> dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R35 · independent review; reading and arithmetic only. Verified pins:
EffectCraft 212e73e0a0af, FilmCraft 9a5b06ca4b9f, PhotoCraft f488dbacd4bb, SoundCraft 5497ed5a0b3b,
WordCraft 26fd9123a6e3, VectorCraft c1f389a794fb. Committed design documents at plugins-home 572b6c3.
Draft SHA-256 a2fc4506aec817f82335e664479fb8e9a76610b1aa4946ca2a8b63787c3bfa24.
Quantities are marked arithmetic or estimate. Dates, digests, versions, typed formats, section numbers,
fixture IDs and line locators are identifiers. Source observations describe current paths. Consequences for
the proposed carrier and binding are paper traces. Draft citations use its basename.

## Verdict by draft section

| D35 section | Verdict | Required change or smallest deciding test |
|---|---|---|
| Opening | Revise | Keep medium-neutral framing. Carry the exact binding separately from resolved input data. |
| §1 Layers | Revise | Classify by invariant, semantics, translation and native ownership. Qualify local contracts. |
| §2 Matrix | Revise | Split mixed cells into accountable work. Count adapters beneath profile and native rows. |
| §3 Negotiation | Revise | Validate the registry floor, solve jointly and verify the saved binding on reopen. |
| §4.1 Grain | Revise | Name space and clock, separate static and animated variants, prove conversions. |
| §4.2 Tilt EQ | Revise | Distinguish pull replay from causal stream, bind rate and routing, check latency per sink. |
| §5 Combined failures | Revise | Add opaque copy, offer churn and a protected tracked edit with stale anchors. |
| §6 WordCraft | Blocked | Edit the anchored paragraph in a carrier-unaware foreign writer, then reopen and inspect. |
| §7 Amendments | Revise | Keep the outer frame and typed extent dispatch. Stamp the exact binding in derived data. |
| §8 Conformance | Revise | Reject an adapter that clamps at the document edge while shipping Transparent. |
| §9 What cannot be common | Accept | Keep native and format limits. Hold unqualified real-time delivery. |
| Exit test | Blocked | Replay a pinned frame through a host update, offer loss and an old-reader save. |

## Layer membership

- **Core excludes a shared invariant.** Every host with pending work needs cancellation and expiry at
  handoff. A wall-clock deadline appears to fail “names no clock.” Give the core an expiry token with
  monotonic host-side expiry and one terminal disposition. The native owner sets the playback or edit
  deadline. The core closes publication promptly. Resource retirement can follow. Media-clock rules and
  per-unit deadline costs belong to the typed contracts and engines. D35-common-foundation.md:33,
  D35-common-foundation.md:465, plugins-home/docs/system/plan/design/FOUNDATIONS.md:14,
  plugins-home/docs/system/plan/design/D04-contract.md:31,
  plugins-home/docs/system/plan/design/D04-contract.md:46.
- **Core admits hidden medium semantics.** A mandatory interval with ordered start and end for every
  address can use opaque tokens, omit all forbidden nouns and leave framing unchanged when a host joins.
  It still assumes a contiguous ordered extent. A mesh face set or a disjoint text-range set cannot in
  general be one such interval. D35's common KeyRange inherits that assumption. Carry a bounded typed
  extent and dispatch to its schema validator. Timeline intervals and tile coverage belong to profiles.
  Generic reservation and terminal settlement stay common. D35-common-foundation.md:43,
  D35-common-foundation.md:459, plugins-home/docs/system/plan/design/D22-derived-data.md:197.
- **Profile excludes a local contract.** A WordCraft review operation on its own move-pair identities,
  under WordCraft protection and its native accept/reject semantics, can be required by a local plugin
  that branches on no host name. Only WordCraft can authoritatively offer that exact operation on its live
  document. Another host could qualify a shared subset with independent semantics. Give an app-qualified
  contract a version, suite and durable local placement, with no portable claim. Promote a shared
  contract after independent cross-host qualification. Raw story/path/byte positions are adapter inputs.
  Anchor bias, range units and tracked-deletion visibility are text-contract semantics.
  D35-common-foundation.md:34, D35-common-foundation.md:79, wordcraft/crates/doc/src/position.rs:60,
  wordcraft/crates/doc/src/review.rs:35, wordcraft/crates/engine/src/session/run.rs:148,
  plugins-home/docs/system/decisions.md:198.
- **Adapter duty needs policy.** Undo is A even for WordCraft. Whether edits land atomically, join typing
  undo, or are refused under protection changes authored results. Common code requires one validated
  transaction and one undo step (arithmetic, one accepted group). Native code decides eligibility,
  tracking and grouping. The adapter maps the batch and offers only routes that honor it. In colour
  management, the adapter projects exact native mode and space. The profile defines transfer, alpha and
  numerical domain. An assumption about untagged input is host policy surfaced before binding.
  D35-common-foundation.md:35, D35-common-foundation.md:118,
  wordcraft/crates/engine/src/session/run.rs:132, plugins-home/docs/system/plan/design/D04-contract.md:49.
- **Native test mistakes code location for ownership.** A read-only projection of private colour settings
  or text positions into a declared port may need to live beside a private API. “Cannot be made from
  outside the engine” calls this native despite pure adapter behavior. Allocating a stable occurrence for
  a plugin-only saved filter changes native identity even with the package absent.
  Classify by whether a native invariant or primitive changes. Core validates the identity/owner join.
  Native owns allocation, order and dependency closure. The adapter supplies the join.
  D35-common-foundation.md:36, D35-common-foundation.md:117,
  plugins-effectcraft/crates/project/src/settings.rs:201, plugins-photocraft/crates/doc/src/lib.rs:624,
  plugins-home/docs/system/plan/design/D19-placement-record.md:117.

## Shapes exercised

Tuples are (medium, key, signal) using D35 names with the draft major elided. A dash means absent and a
question mark marks an ambiguous projection. The rightmost column lists facts a ProfileRef cannot bind.
D35-common-foundation.md:38, D35-common-foundation.md:56, D35-common-foundation.md:188.

| Input | Closest D35 tuple | Missing or ambiguous |
|---|---|---|
| Indexed U8 image | (raster, still, doc-colour) | Indices or expanded pixels, palette identity, duplicate entries. |
| Premultiplied linear float RGBA | (raster, still, scene-rgba) | Named space, transfer, white, alpha/HDR limits. |
| Planar 44.1 kHz audio with sidechain (estimate, fixture) | (audio, stream, pcm) per port | Rate, bus, epoch. |
| Variable-frame-rate clip | (raster, timeline, scene-rgba) | Presentation intervals, sample IDs and gap/tie rules. |
| Drawing held six frames (arithmetic, six exposures) | (raster, timeline, scene-rgba) | Drawing ID vs clocks. |
| Path with per-anchor attributes | (path, still, —) | Stable anchor IDs and attribute schema. |
| Tracked text range | (text, flow, —) | Story, anchor bias, revision, live vs markup, edit authority. |
| Table | (table, still?, —) | Row/column/cell IDs and types, nested stories vs cell order. |
| 3D mesh | (mesh, still, —) | Topology, coordinate units and vertex/face/corner attributes. |
| Deep image with named channel sets | (raster?, still, —) | Ragged samples, depth order, named sets and flattening. |

Palette identity includes transparency. Audio rate appears in key and signal while the main and sidechain
must share rate, epoch and alignment. Variable-rate sources require a mapping to output time. A held drawing
has one source (arithmetic) and distinct exposure keys. Its effect clock may continue during the hold.
PhotoCraft stores indexed editing pixels expanded. FilmCraft separates held source time from effect time.
WordCraft nests table cell positions. VectorCraft explicitly renumbers selected anchors.
plugins-photocraft/crates/color/src/lib.rs:94, plugins-filmcraft/crates/project/src/track.rs:193,
wordcraft/crates/doc/src/position.rs:12, plugins-vectorcraft/crates/doc/src/selection.rs:213.

Keep the axes as documentation and reuse component types inside versioned port contracts. Validate whole
compatible tuples and typed parameters, with one authoritative field per fact (sample rate once), and
explicit cross-port relations. Still means no independent evaluation axis. Internal addresses may have
arbitrary topology. Canonical definitions give allowable layouts and operations. Bound parameters select
the actual contract. The first release can qualify its raster combinations without making the axis
product the ABI.

## Negotiation trace

Twelve case groups (arithmetic), with paired variants kept together. Apply D35's numbered rules literally,
including its final schedule, limits, permissions and compute line. Distinguish schema knowledge, qualified
availability in the concrete document and slot, and current authority. D35-common-foundation.md:181,
D35-common-foundation.md:202, D35-common-foundation.md:228,
plugins-home/docs/system/plan/design/FOUNDATIONS.md:62.

- **Older host / newer package, minor and major.** At equal major, an unmet core minor refuses (Core),
  and an unmet wire floor refuses the package. Both are right. A higher core major also refuses correctly.
  If floors pass and only the release minor is newer, attempt the match. The table's “unknown optional
  ignored” contradicts the computed floor. A reader lacking any referenced schema refuses the package,
  including an unchosen alternative or optional operation. A known schema absent from a valid offer can
  be skipped or reported off. Split WireFloor from offer reasons.
- **Newer host / older package.** The minimum rule binds a new placement if older meanings remain
  qualified. Right. On reopen, recomputing first preference can choose a new minor or preferred shape
  while the saved choice remains available. Wrong. Verify the saved realization directly. A compatible
  implementation can serve it if qualified for its exact semantics.
- **Offered profile below requested minor.** The port step refuses below the minimum. Right. The text
  also needs to require matching profile ID. A same-version text offer cannot satisfy raster. Treat an
  absent axis as absent, with a wildcard only when a contract explicitly defines one.
- **Package needs two profiles, host has one (arithmetic, one missing).** A required port contract on
  either input fails the entry. Right. Needs is an extension list, so a required profile used only by
  a portless operation has no explicit check. Put it in that operation's typed requirement and AND all
  requirements of each entry. Keep unrelated entries eligible after package validation.
- **A uses feature changes pixels.** The on/off step binds either way. Adjacent prose both bans this
  and permits it with a saved bit. Wrong on first placement and reopen. Restrict uses to result-neutral
  affordances, check their declared versions and treat availability as runtime metadata. Require a named
  result-affecting variant selected before save. Grain's static parameters are a different authored
  behavior. A faster preview qualifies as convenience at the same declared result.
- **U8 to float and back.** The draft can accept RGB conversion labelled RoundTripExact. It lacks
  input/output direction rules and an evaluation point for DocPredicate. Wrong in general. The sample
  1/255 cannot be represented exactly in finite binary because its reduced denominator is odd and
  greater than one (arithmetic). A defined nearest-grid decode/encode can recover each original code.
  A guest can emit between-grid values or HDR, and premultiplication can lose hidden RGB. Bind exact
  directed transforms on verified domains, including output guarantees. Metadata can establish format.
  A value-dependent condition needs a checked invariant. Quantizing write is an explicit result variant.
- **Two incompatible preferred ports (arithmetic, two linked ports).** Input prefers wide gamut and
  output prefers sRGB. The kernel requires the same space. The host offers each independently but can
  implement only the equal-space pairs. The port step binds the mixed pair. A later budget check can
  also fail a first choice despite a feasible alternative. Wrong. Intersect whole legal assignments,
  including stages, edges, schedule, conversion predicates and aggregate limits. Rank feasible choices
  by manifest preference and a canonical port/tie order. Bound candidate count and refuse an empty set.
- **Offer changes between save and reopen.** A removed GPU may leave the same semantics on a qualified CPU,
  or no usable compute route. A new colour mode can keep the same profile ID and invalidate parameters
  or the converter domain. Draft equality can reject the former or accept the latter incorrectly.
  Revalidate the exact saved assignment against current facts and route. A qualified equivalent backend
  runs with fresh evidence. A failed guard leaves the frame inert and keeps the reason outside its payload.
- **Two hosts save the same document in turn (arithmetic, two writers).** D35 intends inert preservation
  on the weaker offer. Right if the host can carry all bytes and dependencies and preserve owner links.
  It supplies no gate for a carrier-unaware writer. A host that supports the saved binding should run
  it even with different preferences. Keep identical pin, binding, payload and dependencies on either
  host's unrelated safe edit. A host below the native carrier floor can inspect read-only if qualified.
  Block mutation through editable open, save-as and recovery.
- **Rollback to an older package.** Matching its manifest can succeed. The open rule should demand the
  saved digest before matching. Substitution is wrong, and rollback handling is otherwise undefined.
  Keep the exact saved package digest and entry. If unavailable, go inert. Restore the prior pin through
  undo or an explicit reviewed replacement. Reassess authority for the restored digest.
- **Revoked grant.** Later permissions and the stream generation check recognize loss. Static match
  cannot authorize continuation. Keep the binding intact. Check runtime eligibility against the exact
  digest and local grant generation. Fence cache reuse and publication on every sink, including block
  handoff, with defined revocation/publication ordering. Dry output can come from an authorized native
  route. Discard guest-generated tail after revocation.
- **Unknown profile in a saved frame.** Carrier understood means inert and byte-exact on a proven-safe
  unrelated save. Right. Unknown carrier or ownership grammar leaves writable open unclear. Gate
  before decode, migration, writer selection or recovery cleanup. Retain opaque attachments and their
  safe closure. A known contract with a missing offer reports unavailable. An unknown schema reports
  unsupported. Neither state triggers substitution or analysis to recreate supposedly missing data.

Apply package validation, new-placement joint selection or saved-assignment verification, then current
runtime eligibility. Structural matching runs without guest calls. Check slot stage and edge even when
the tuple matches. The Plugins window can show offer refusals for a validated package.
D35-common-foundation.md:221, D35-common-foundation.md:388,
plugins-home/docs/system/plan/design/D19-placement-record.md:239,
plugins-home/docs/system/plan/design/D19-placement-record.md:251,
plugins-home/docs/system/plan/design/D19-placement-record.md:362,
plugins-home/docs/system/plan/design/D04-contract.md:35.

## Byte-exact editing paths

- **EffectCraft, Paste Effects.** Paste retimes copied groups, then reassigns their group and descendant
  UIDs before insertion. If a future opaque frame contains a self or child reference, a raw copy retains
  the source identity. Rewriting it requires knowledge the reader lacks. Refuse transfer unless a
  remappable envelope or a self-contained identity space makes it provable. Gate both foreground and
  background compact autosave before an unsupported carrier reaches the typed Project writer.
  plugins-effectcraft/crates/engine/src/cmd/effect.rs:1143,
  plugins-effectcraft/crates/engine/src/cmd/effect.rs:1157,
  plugins-effectcraft/crates/project/src/props.rs:589,
  plugins-effectcraft/crates/project/src/item.rs:385,
  plugins-effectcraft/crates/engine/src/settings/session_settings.rs:380.
- **FilmCraft, Restore as Copy.** The selected cut becomes a typed ProjectItem, gets fresh native IDs,
  and is serialized into the live folder. An otherwise ignorable effect field could be lost in the typed
  hop. An opaque reference to the original cut could survive bytes and target the wrong owner. The folder
  overlay also replaces edited arrays without top-level numeric IDs on every element. EffectInstance has
  no occurrence ID. Gate cut recovery and checkpoint cleanup, then require a complete identity and
  dependency remap or refuse the copy.
  plugins-filmcraft/crates/format/src/project_folder/recovery.rs:205,
  plugins-filmcraft/crates/format/src/project_folder/recovery.rs:317,
  plugins-filmcraft/crates/format/src/project_folder/overlay.rs:18,
  plugins-filmcraft/crates/format/src/project_folder/overlay.rs:49,
  plugins-filmcraft/crates/project/src/effect.rs:130,
  plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:104.
- **PhotoCraft, Duplicate Layer or Copy Smart Filter.** Duplicate Layer clones the layer and makes
  fresh layer IDs, while cloning the typed filter stack and retaining the shared contents identity.
  Copy Smart Filter clones the chosen filter, inserts it on another owner and refreshes the destination.
  A verbatim opaque frame can alias the old occurrence or retain old mask/owner links. Typed reconstruction
  can drop unknown bytes. Refuse unsafe transfer, or prove fresh occurrence ownership in the envelope
  and preserve the self-contained payload. Include attachments in ZIP, directory and recovery collection.
  plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:116,
  plugins-photocraft/crates/engine-core/src/cmd/ops.rs:223,
  plugins-photocraft/crates/doc/src/lib.rs:624, plugins-photocraft/crates/doc/src/lib.rs:893,
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:338,
  plugins-photocraft/crates/format/src/convert.rs:187,
  plugins-photocraft/crates/format/src/store.rs:1256.

For each editor, pair an unrelated rename/save/recovery with its hazardous copy action. Verify raw
payload bytes, attachment inventory, owner/link identity, zero guest calls (arithmetic) and the source
on refusal. Exercise a carrier-aware host missing the payload schema and a build below the native floor.
Compare the opaque payload separately from legitimate native envelope changes. Typed read-back of known
fields cannot establish retention. D35-common-foundation.md:241,
plugins-home/docs/system/plan/design/D19-placement-record.md:251,
plugins-home/docs/system/plan/design/D19-placement-record.md:329.

## Core and profile version independence

Hold the core, package digest, authored parameters and source fixed. A raster read outside the source
is zero with Transparent but returns a nonzero border sample with Clamp (arithmetic). Suppose the profile's
next minor adds Clamp as a selectable edge. That append can preserve the earlier Transparent contract.
A host silently selecting Clamp as the effective default changes the saved result. Redefining an existing
edge requires a new major. PortReq and PortOffer carry edges, while the saved tuple carries no effective
stage or edge. An exact offered minor in the saved Shape would expose a changed version if equality
includes it, but fails to identify the selected edge and may disable a host that still serves Transparent.

Save exact profile IDs and revisions, canonical typed parameters, selected stage, edge and schedule,
versioned directed conversion IDs and validity domains. Record versions and parameters of result-affecting
features, including a chosen base variant. A canonical digest can cover those fields and the slot
contract. An alternate implementation needs qualification for the saved semantics. Keep the verified
package pin beside the binding. Mutable source and map revisions, and the actual backend, belong in
evaluation identities and receipts. Include the binding digest in the D22 validity stamp so the same
source under a different contract cannot keep a derived record falsely fresh. The package cannot recover
the selected host realization.

D179 qualifies namespaced contracts locally and shared contracts across hosts, limits major zero to
development, includes optional schemas in the registry floor, and preserves old pins on save. Independent
profile versions fit when the floor covers all referenced schemas and save never rewrites a pin or binding.
Test archived packages in both directions and a known, unavailable optional operation separately.
D35-common-foundation.md:188, D35-common-foundation.md:228, plugins-home/docs/system/decisions.md:198,
plugins-home/docs/system/plan/design/D19-placement-record.md:369,
plugins-home/docs/system/plan/design/D22-derived-data.md:242.

## FilmCraft adapter budget

Arithmetic from FilmCraft's matrix column gives 15 areas = 4 profile + 3 adapter + 6 native + 2 shared.
Profile covers kinds, results, colour and memory. Adapter covers undo, UI/tools and jobs. Native covers
reads, time, placement/identity, save/recovery, consumers/writers and receipts. Shared covers permissions
and runtime placement. The labels name the dominant work. The adapter still bridges native seams and
shared APIs. Count raster projection once across its repeated cells. The kinds cell also lists audio.
D35-common-foundation.md:85, D35-common-foundation.md:110.

Raster-first estimate in handwritten adapter lines: projection 800 (400 + 250 + 150, arithmetic using
draft estimates), slot and offer projection 300, undo/commit bridge 250, UI 350, jobs 300, sink and
receipt bridges 350. Sum 2,350 (arithmetic on estimates), leaving 150 against the 2,500 target (arithmetic
on estimates). Audio adds about 800 on the draft allowances (estimate), for 3,150 before extra bus and
latency glue (arithmetic on estimates). The cap is plausible for narrow raster coverage with shared
and native hooks. The full column has no credible margin.

Native work includes clip/source clocks and decode identity, stable occurrence and carrier allocation,
save/recovery closure, export route and cache invalidation, and the durable writer handoff. Charge
offer projection, snapshot conversion and sink registration to the adapter irrespective of file location.
Report generated bindings, shared code, native changes, removed code and tests separately. For scale,
compare a single placement with concurrent placements across documents, interactive playback competing
with export, cancellation under memory pressure and cold reopen after upgrade. Assert admission,
fairness, bounded memory and recovery. Measure misses, copies, peak bytes and latency distributions
against matched native routes. plugins-home/docs/system/plan/design/FOUNDATIONS.md:21,
plugins-home/docs/system/plan/design/FOUNDATIONS.md:62, plugins-filmcraft/crates/render/src/vfx.rs:121,
plugins-filmcraft/crates/engine/src/commands.rs:5820.

## First plugin and worked examples

The requested inventory names seven concepts (arithmetic): profile, axis, shape, needs, uses, degrade
note and bound shape. Grain directly exposes five (arithmetic): profile, axes through their product,
shape, uses and note. Needs is implicit in the required port. Bound shape is host-generated. The author
reading the whole contract must still distinguish all seven (arithmetic). A template can supply entry
ID, ports, fixture scaffolding and empty declarations, and derive layout and manifest. Show its stage,
edge, colour, alpha and clock defaults in the generated contract. It can supply a fixed typed contract
with explicit meanings. Animated/static outputs and conversion policy require visible authored choices.
Binding and neutral availability diagnostics are host outputs.

Smallest author-facing sketch: effect Grain on StaticLinearPremulRgb<NamedSpace>(source, amount),
plus the function body. The type derives the port and required contract. A template names a concrete
space. Add a timed variant when implementing it. A neutral uses declaration gets a note if the author
adds that affordance. Qualify Grain's static and animated variants independently. Tilt EQ needs jointly
bound rate, bus identity, epoch and latency, including deterministic pull replay if offered. Verify
identical contract inputs across preview and final. D35-common-foundation.md:278,
D35-common-foundation.md:315, plugins-home/docs/system/plan/design/QUALITY.md:59.

WordCraft's custom XML precedent demonstrates a storage path. Kept markup depends on an unchanged
paragraph fingerprint and cannot prove preservation through edit. The deciding test puts opaque bytes
in the custom part, edits the paragraph in a carrier-unaware foreign writer, saves and reopens. Require
exact bytes and either the correct durable anchor or a reported detached placement. If the part can
vanish, withhold writable foreign-format support on that route. Also test a protected tracked replacement,
a concurrent sibling insertion and forced-tracking undo. Distinguish unsupported schema, stale range
and protected edit. D35-common-foundation.md:417, wordcraft/crates/doc/src/kept.rs:1,
wordcraft/crates/docx/src/model_bridge.rs:466, wordcraft/crates/engine/src/session/run.rs:148.

## Conformance escape

A raster adapter can correctly fetch across internal tile seams and hard-code Clamp at the document
edge for every advertised edge rule. D35's crop, scale, alpha and internal halo checks can all pass.
The crop and scale tests require an independent boundary oracle to catch this. The core registration
and failure cases do not test edge values. D35-common-foundation.md:481, D35-common-foundation.md:492.

Add an asymmetric image whose first in-bounds texel has a nonzero channel. Ask a kernel for the sample
just outside the document with Transparent and Clamp, and assert zero versus the exact border texel
(arithmetic). Run the same absolute request with a different tile partition and through every advertised
sink. An unsupported rule must fail binding. Qualify actual supported tuples and conversion domains.

## Three changes required before freezing

- Qualify typed whole port contracts with independent semantics and explicit cross-port relations.
- Separate registry readability, exact saved binding and current authority. Solve anew only on placement
  creation or explicit reviewed revision. Carry binding identity into derived-data validation.
- Gate opaque preservation in the native carrier on every writer and copy path. Require a negative
  boundary test on each advertised route and a cross-host saved-byte round trip before crediting it.
