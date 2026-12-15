# D40 r2 · One validity rule

> **Integrator note (Fable, 15 December 2026).** Task D40r2, returned by 08:27 UTC. Revision 2 of
> [D40](D40-validity-rule.md) after [R40](R40-validity-review.md): hashed fields for guest results fall from 16 to 7,
> evidence is built where the result is produced, and mutable files get content roots. Its replay counts (stale
> accepts 2 to 0, valid refuses 4 to 1) are the writer's own. No reviewer is assigned yet. **Delivered, not
> accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D40r2 · plugins-effectcraft 212e73e0a0af · plugins-filmcraft 9a5b06ca4b9f ·
plugins-photocraft f488dbacd4bb · plugins-craft-libs 51a9d4eea55d.
Sol Medium design draft; source reading and arithmetic only; unreviewed.
Dates, pins, task and case labels, schema names and source references are identifiers.
Quantities are marked as counts or as arithmetic on stated counts. Outcomes are design predictions.

## The rule

Authors declare inputs, and the kit frames only those inputs under a closed, deterministic profile.
The adapter independently rebuilds the expected recipe from the requested snapshot and exact package pin.
Native producers seal what they actually emitted with its immutable backing, and the kit compares it to the expectation.
Reuse requires a matching input digest, verified bytes, successful outcome and independently valid ordered ancestry.
At every hand-off, the kit checks current pin, rights, placement revision, demand and backing for that consumer.
An ineligible candidate requires a fresh result under the requested pin or a refusal.
Historical display has its own status, and receipt ancestry carries evidence through separately sealed conversions.

### Fields

D40: 16 hashed fields (count). Revised: 7 for guest results and 16 for native prefixes (counts).
Use the appropriate schema for a native composite, derived chunk or conversion as well.
Each digest uses canonical tagged, length-framed binary with fixed-width scalars, exact scalar bits,
reduced rational clocks, ordered arrays, sorted unique maps and explicit absence or error codes.
Preserve supplied float bits. The reusable engine fixes guest arithmetic NaN results to one canonical NaN per width.
Unknown fields and ambiguous identities fail. Walk ancestry from current expectations, with cycle and work limits.

In the table, **E** is a compatible editor update and **M** a machine move.
An M entry describes digest stability, subject to separate portable provenance and authority requirements below.
The kit compares the rebuilt key at lookup and checks evidence at sealing. Hand-offs recheck the binding to the key.

| Shape and field | Protects against | Computes | Checked at | E | M |
|---|---|---|---|---|---|
| Guest · domain | Wrong ABI, profile, port, coverage or output schema | Kit contract and adapter target | Lookup, seal | Same contract/target | Same |
| Guest · producer | Same ID with different package, entry or assets, including dev packages | Kit package verifier | Lookup, seal, live pin | Same exact pin | Same |
| Guest · implementation | Different engine semantics or numerical execution | Kit profile registry and executor's actual profile | Lookup, seal | Same semantic execution | Portable profile only |
| Guest · messages | Changed declared offer, demand, signal, controls, state, plan, clock or reads | Kit frames adapter's resolved packets | Lookup and actual plan/run framing | Equal bytes | Equal bytes |
| Guest · sources | Wrong original/proxy, stream, indexed row or interpretation | Native source producer, adapter expectation | Acquisition, lookup, seal | Same roots and selectors | Same roots and selectors |
| Guest · resources | Changed LUT, face/fallback, model, or other external bytes | Native loaders and adapter expectation | Acquisition, lookup, seal | Same actual resource identity | Same actual resource identity |
| Guest · parents | Missing, stale, substituted or reordered operands | Kit over ordered checked keys, selected coverage and output identities | Lookup, seal, recursive hand-off checks | Entire selected closure valid | Entire selected closure portable |
| Native · domain | Wrong phase, kind, output port or schema | Kit contract | Lookup, seal | Same contract | Same |
| Native · producer | Wrong native operation or external producer pin | Adapter picks operation, kit resolves external pin | Lookup, seal, live pin if applicable | Same operation/pin | Same |
| Native · implementation | Changed decoder, kernel, colour, shaper or backend behavior | Native producer and kit profile registry | Lookup, seal | Same qualified operation revision | Same portable operation profile |
| Native · offer | Different effective host options or feature decisions | Adapter resolves relevant options | Lookup, seal | Same values | Same values |
| Native · demand | Wrong sample, region, scale, quality, grid or coverage | Adapter requests, producer reports actual target | Lookup, seal | Same target | Same target |
| Native · signal | Wrong layout, depth, alpha, colour or conversion tags | Native input/output owners | Acquisition, lookup, seal | Same signal | Same signal |
| Native · clock | Wrong relevant basis, exact time, rate or shutter | Adapter and native clock resolver | Lookup, seal | Same projection | Same projection |
| Native · controls | Different sampled values, defaults or required authored lanes | Adapter and native evaluators | Lookup, seal | Same values used | Same values used |
| Native · state | Changed seed, immutable state or required initial history | Adapter and native operation | Lookup, seal | Same initial state | Same initial state |
| Native · program | Changed steps, tiling, ordered calls or native graph cut | Adapter and native executor | Lookup, seal | Same program | Same program |
| Native · reads | Wrong ordered support, weights, prefix or edge mapping | Adapter expects, native resolver reports | Acquisition, lookup, seal | Same resolved support | Same resolved support |
| Native · sources | Wrong file bytes, stream, index semantics, row or rendition | Native source producer, adapter expectation | Acquisition, lookup, seal | Same roots and selectors | Same roots and selectors |
| Native · resources | Stale external files or substitutions | Native loaders and adapter expectation | Acquisition, lookup, seal | Same actual identity | Same actual identity |
| Native · parents | Wrong or missing inputs, including masks, chunks and predecessor | Kit over independently checked ordered parents | Lookup, seal, recursive hand-off checks | Entire selected closure valid | Entire selected closure portable |
| Native · composition | Different native visibility, blend, transform, mix or conversion | Native compositor and adapter | Lookup, seal | Same relevant recipe | Same relevant recipe |
| Native · messages | Guest wire input in a native hash domain | Kit inserts canonical absence for native prefixes | Lookup, seal | Yes | Yes |

A guest packet commits to actual framed bytes in wire order, including repeats, declared context, selectors,
resolved values and typed operand references. The reference points to a verified source, resource or parent
entry wherever it is used. Each identity has a single canonical definition, with no parallel copy of the
packet's controls, clocks, demand, etc. Coverage and signal of the *produced* result are checked against the
selected output contract and sealed with the output. An undeclared span, placement ID or localized error
string is never framed. Source-only chunks exclude cut maps unless the computation uses them. The reader
checks the cut projection separately. Runtime stamps and receipts live outside authored params.

Use fresh isolated instances, fixed observable ordering and reservations, a named deterministic numeric
profile, no guest host reads in the reusable path, and discard interrupted work. If the host cannot rebuild
the recipe independently, reuse is unavailable. A supported live-only path can run fresh under its own
authority. Stateful jobs with session reads get no digest reuse. Immutable adopted authored values can serve
as new inputs. D38-simple-base §3.1 supplies the declared-input model.

Live scope is outside the digest. Issue a fresh document incarnation on open and a never-reused evaluation
revision per placement. Edits, replacement and undo/redo advance affected placements and dependent scopes
only. Revalidate closure even when no edit trigger ran. Queued immutable requests retain their own snapshot
and revision, with live rights checked independently. Scope grants per entry binding, including dependencies
and reader. Removal, revoke, re-enable and reinstall advance the affected authority generation.
Allocate durable placement and record owners outside undo, using a document-namespace high-water committed
with durable references. A recovered older history keeps the durable high-water, or uses a fresh namespace
with explicit edge remapping if that state cannot be proven. Never reattach an absent owner by numeric ID.
Preserve adopted lane baselines and compare both record head and input closure on checkpoint.

## Evidence at production

**Shape** · Emitted<T> contains an observed identity T and a sealed reference to the exact immutable output
or backing generation. Successful completion is a constructor precondition. The producer's emission module
alone mints fresh evidence from operation completion and the returned view, row or bytes. The kit verifies
durable seals on load. Cache hits forward the original evidence with its backing. No adapter or guest
constructor, no Expected<T> conversion, and no evidence minted at lookup. Only sealed output identity is
portable. Allocation epochs and callback tokens are local witnesses, outside the portable key.

The kit compares actual source/root, track, presentation row and interval, correlated access-unit identity,
rendition/quality, representation and actual executor profile to the independently resolved expectation as
applicable. It also checks the value belongs to the immutable backing that actually completed, with the
expected ordered parents. Exact selection and bracket selection both require their exact specified support.
Unproven row, unexpected fallback or incomplete producer gives no successful evidence for that demand.

| Pinned site | Proposed emission |
|---|---|
| plugins-filmcraft/crates/codecs/src/gop.rs:992 | Exact-hit Taken forwards the evidence stored with that decoded picture. The PTS lookup key selects a candidate only. Keep the actual row and raw/draft status at insertion. The earlier fallback at plugins-filmcraft/crates/codecs/src/gop.rs:1097 cannot answer an exact demand. |
| plugins-filmcraft/crates/platform/src/videotoolbox.rs:316 | Submit an opaque, unique token correlated to the actual access unit read and decoder session. At plugins-filmcraft/crates/platform/src/videotoolbox.rs:121 join the successful callback's returned image and PTS to that token and indexed row, with an exact clock conversion. Drop missing, ambiguous, late or mismatched correlations. Refcon alone proves submission. |
| plugins-effectcraft/crates/media/src/craft_source.rs:2512 | Drop the zero default. Decode/index correlation must prove a row for that returned picture and preserve actual PTS, draft and backing in CachedFrame. Untimed pictures need an independent exact row witness. At plugins-effectcraft/crates/media/src/craft_source.rs:2059 a substitute cannot produce evidence for the requested row. |

This relies on trusted producers and a complete expected recipe. Type privacy prevents callers from turning
a request into evidence. A producer bug can still lie about what the decoder, driver or loader returned.
A content digest cannot prove correct decoding, numerical reproducibility, an omitted upstream operation
or a later consumer's argument. R34-three-chapter-review §4.3 is the example: a valid receipt can faithfully
describe bypass pixels. The expected recipe requires the pinned filter's successful result. A refresh that
skips it at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:254 has no matching evidence.
D47 owns enforcement at output routes, including adoption and sink failure handling.

## Roots for mutable files

Issue a domain-tagged full SHA-256 content root while ingesting the same bytes into a host-owned immutable
snapshot, or by reading an OS-backed immutable snapshot. All resolution, decode and resource load uses that
backing. Stream large files into an immutable staged object if needed. A held descriptor alone still allows
in-place writes. Compare file identity and metadata before and after ingest to catch ordinary races. If a
stable version is required and the platform cannot provide or coordinate a stable view during concurrent
writes, retry or refuse. An immutable staged root describes the actual captured bytes and makes no claim
about the file beyond that capture. Rebuild expected roots from the requested snapshot independently of
the cache. The source root identifies bytes, with track and interpretation checked separately.

| Editor | Native issuer and existing integration point |
|---|---|
| EffectCraft | Media pool/stream reader issues original or proxy root on the byte source it hands to decode. Feed disk entries from this root instead of relying on their stat shortcut. LUT loaders issue roots on bytes read and parsed. plugins-effectcraft/crates/media/src/pool.rs:1252, plugins-effectcraft/crates/media/src/pool.rs:1282, plugins-effectcraft/crates/render/src/disk_cache/entry_files.rs:98, plugins-effectcraft/crates/effects/src/utility.rs:446. |
| FilmCraft | MediaPool opens, snapshots and roots the same ByteReader used by source decode, including relink and proxy readers. Its short FileRecord identity remains a locator. plugins-filmcraft/crates/engine/src/media_pool.rs:121, plugins-filmcraft/crates/engine/src/media_pool.rs:744, plugins-filmcraft/crates/engine/src/relink.rs:69. |
| PhotoCraft | Smart-source loader issues the root of its immutable returned bytes, whether embedded or linked. Resolve child links through the same loader. Link watcher stamps only schedule validation. plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:17, plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:44, plugins-photocraft/crates/engine-core/src/link_watch.rs:203. |

Selected faces are rooted at the face loaders, including actually used fallback faces.
See plugins-effectcraft/crates/text/src/fonts.rs:264, plugins-filmcraft/crates/text/src/fonts.rs:301 and
plugins-photocraft/crates/text/src/fonts.rs:204. If a session explicitly pins immutable face bytes, they
remain the session input. A new resolution to an updated face changes the key.

Assume decimal GB and a hash input rate of 1,000,000,000 bytes/s (rate from a byte count).
For 4 GB (4,000,000,000 bytes, count), one full pass costs 4 s (arithmetic).
For 100 GB (100,000,000,000 bytes, count), one full pass costs 100 s (arithmetic).
Both exclude any slower input, snapshot copy/write, decode, and output verification. In a pipeline the
slowest stage limits throughput. A separate copy or verify can add another full traversal.

**Interactive.** Check device, inode, size, mtime and ctime on lookup where available and use watcher events
as triggers. Warm a full root on first use, changes, relink and explicit refresh. Hash small resources on
resolution. A stat match may reuse an already-rooted *pinned snapshot* while refreshing a live binding in
the background. For unresolved live paths, a stat or FilmCraft's head/tail hint can serve provisional display
only. Provisional carries no reusable result or deliverable proof. Equal stamps miss rewrites hidden by
coarse or preserved metadata and stale watcher state. Equal sampled ends and length additionally miss
changes entirely between the first and last 1 MiB each (byte counts), regardless of the degree of pixel
change. The short hash can also collide. Neither hint identifies a stable version.

**Final export.** Resolve live paths anew and acquire fully rooted stable snapshots for this export,
regardless of matching metadata, before checking cached results. Reuse already verified app-owned immutable
objects by root without rehashing their original paths. If final policy demands a live path as of final
commit, confirm the same stable version or reacquire and recompare under D47; if unavailable, refuse.
Export from the frozen verified closure, never by reopening a mutable path to feed the decoder.

## Replay

A = accepted, F = refused, U = undefined. “Right” is for a current, reusable result; a provisional or
historical view never counts as A. Before is D40 as reviewed by R40, with the equal-stamp S2 witness.
After is this rule at eligibility. The R40 route escape is shown separately as an enforcement dependency.
Valid-refuse rows assume unchanged semantics and complete, authorized evidence except where specified.

| Review case | Before | After | Right and reason |
|---|---|---|---|
| R38 S1 Same-ID replacement | F | F | Yes. Exact pin and current binding. |
| R38 S2 LUT rewrite preserving stamps | A | F | Yes. Fresh resolved bytes change the root; unresolved display is provisional. |
| R38 S3 Font substitution | F | F | Yes. Actual face and fallback identity changes. |
| R38 S4 Same descriptor, new source bytes | U | F | Yes. New source snapshot differs, or still unresolved. |
| R38 S5 Pooled carried state | F | F | Yes. Fresh isolation or no reuse. |
| R38 S6 Tile order, growth, NaN, cancel influences output | F | F | Yes. Fix observable channels; reject unqualified variation or interruption. |
| R38 S7 Job with undeclared read | F | F | Yes. Outside closed profile. |
| R38 S8 Equal key, ungranted reader | F | F | Yes. Reader's independent entry grant required. |
| R38 R1 Edit in declared window, unchanged eventual observation | F | F | Deliberate valid refusal. The whole declared packet is the proof unit. |
| R38 R2 Trim only changes undeclared span | U | A | Yes. Never frame it. |
| R38 R3 Source-only chunk, equal support after trim | A | A | Yes. Validate the new projection at the reader. |
| R38 R4 Locale only changes error text | A | A | Yes. Only stable codes are framed. |
| R38 R5 Grant change for another entry | A | A | Yes. Binding-scoped authority. |
| R38 R6 PC writes digest beside params | A | A | Yes. Authored projection excludes runtime record. |
| R38 R7 Placement duplicate, otherwise equal | A | A | Yes. New scope authorizes equal reusable input. |
| R40 §2 item 1 PC nested child changed | U | F | Yes. Verified recursive closure changes, or unavailable child proof. |
| R40 §2 item 2 EC proxy rewritten in place | U | F | Yes. Proxy bytes and producing closure required. |
| R40 §2 item 3 FC relink with same path, size and ends | U | F | Yes. Reopen and compare full root. |
| R40 §2 item 4 OS face update after resolution | F | F | Yes. Changed actual face root. |
| R40 §2 item 5 Driver/device change on affected GPU output | U | F | Yes. Actual executor profile differs. |
| R40 §2 item 6 Preview promoted to full | F | F | Yes. Demand and actual coverage differ. |
| R40 §2 item 7 Revoked result via Rasterize or Convert to Layers | A | F at rule, U at route | Yes at eligibility. D47 must make adoption ask and preserve the refusal. |
| R40 §2 item 8 Undo then reuse dead owner ID | F | F | Yes. Scope rejects the stale result; durable owner allocator also blocks record reattachment. |
| R40 §2 item 9 Second plugin's derived input changed | F | F | Yes. Parent key and authority checked independently. |
| R40 §2 item 10 System clock or locale influences output | F | F | Yes. Ambient channels excluded. |
| R40 §3 Second machine, portable and reauthorized | F | A | Yes. Trusted portable proof and equivalent local closure. |
| R40 §3 Move project folder, equal bytes and interpretation | F | A | Yes. Semantic lookup independent of old paths. |
| R40 §3 Compatible editor update, same plugin | F | A | Yes. Same schema, semantics and closure. |
| R40 §3 Unrelated layer, unaffected placement | U | A | Yes. Revision is per affected placement. |
| R40 §3 Return from draft to full | A | A | Yes. Reauthorize the retained matching full result. |

Counts over review rows, with repeated families counted as listed: stale attempts 18, valid cases 12.
Before: 2 demonstrated design-level stale accepts (counts, S2 witness and R40 adoption), 11 stale refusals
and 5 undefined. After at eligibility: 0 stale accepts, 18 stale refusals (counts). At the route, the
adoption attempt is still 1 undefined (count), so no end-to-end zero claim.
Valid refuses: 4 before and 1 after (counts, including the intentional R1 before and after).
Valid unknowns fall from 2 to 0 (counts). This assumes the stated compatibility and portable trust.
It gives no credit for an untrusted transfer or a machine lacking the exact authorized plugin.

## Native owners for the undefined cases

| Case | Native owner and rule |
|---|---|
| PC nested Smart Object | Smart-source compositor owns plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:384. Before reusing a decoded-document composite, resolve the child's authored projection and current recursive links, then check the child’s successful composite and selected surface. Memoize parsed authored structure by carrier bytes and proof only within a frozen resolved snapshot. The outer archive bytes and name alone are hints. The embedded rendition and receipt are excluded from authored projection. Cycles, missing links or unavailable child proof refuse a current hit. |
| EC proxy regenerated in place | Render queue proxy attach and MediaPool own plugins-effectcraft/crates/engine/src/render_queue.rs:945 and plugins-effectcraft/crates/media/src/pool.rs:1282. Attach exact proxy bytes, rendition role and the bake's verified input closure. Reopen and root current bytes on regeneration or fresh live export, even at the same path. Every dependent comp/disk entry checks that parent. A deliberately independent authored bake is its own source. |
| FC same-path relink | Relink command and MediaPool own plugins-filmcraft/crates/engine/src/relink.rs:399 and plugins-filmcraft/crates/engine/src/media_pool.rs:744. Bypass a warm path hit, open and root the new backing, then atomically replace the resolved binding. Descendants check original/proxy and exact selected sample/support. Equal bytes and interpretation can reuse through the new binding; old in-flight scope cannot commit to it. |
| GPU driver/device change | Native executor records actual execution for every output. Key backend/API, device vendor/model/revision, driver build, shader/kernel and compiler/profile revisions plus material precision and feature options. Unknown profile means no reuse. Device epoch remains a local backing witness. Loss of an epoch used by an in-flight raster attempt triggers B6 retirement under PK-VAL live-use ordering. Never re-admit a completed fallback for affected raster work. A change of qualified backend, implementation revision or numeric mode permanently retires the old attempt and invalidates its consuming descendants, even if the original profile returns. Discard partials and late completions. Start the affected request again under a fresh, independently authorized attempt and execute the qualified route from scratch, or refuse. A transparent stand-in supplies no proof. plugins-effectcraft/crates/gpu/src/deferred.rs:224 and plugins-filmcraft/crates/gpu/src/lib.rs:670. |

## Upgrades and a second machine

| Event | Survives and why |
|---|---|
| Editor upgrade | New-format cached/saved results survive if their contract, actual execution profile, native operation revisions, inputs and all parents still match. Native semantic revisions change only when operation semantics change. An opaque but qualified native operation may use its exact build as its operation revision, invalidating only its descendants. Unknown semantics, legacy unsealed entries, and changed profiles miss. |
| Plugin upgrade | An unchanged exact package root survives under a new live scope if authorized. A changed package root invalidates migrated placements and their dependents. Old results can still serve placements pinned to the old build if that build remains installed and authorized. Independently adopted authored material may survive as source subject to ordinary source rights. |
| GPU driver change | CPU-only closures whose semantic profiles are unchanged survive. Results depending on the changed GPU fingerprint miss, including CPU consumers of those GPU results. Old resident allocations cannot satisfy a new device epoch. |
| Second machine | Portable closed CPU results and their qualified CPU parents survive if the destination verifies the trusted issuer's seal over key, recipe/schema, exact producer, success, coverage and bytes, rebuilds the same closure, then creates a new local authorized scope. Use an independently provisioned issuer allowlist and current revocation policy, never trust from the saved file itself. GPU-bound or local-only proof, changed machine-visible inputs or missing exact rights/build cannot qualify. Historical rendition and editable state still open under their own rules. |

Use a path-independent key index for new caches and managed saved members. Paths still resolve current
authorized sources. Filename-dependent decoding or parameters must retain the effective semantic choice.
New entries need a verified seal. The revision does not upgrade old evidence in place.

Assume 500 eligible cached results (count), all with rooted inputs available, 0.20 s render and 0.02 s
lookup, verification and byte-read time per result (assumed). Serial rebuild 500 × 0.20 = 100 s (arithmetic);
reuse 500 × 0.02 = 10 s (arithmetic); avoided 90 s and 500 renders (arithmetic and count).
Subtract any new source-root acquisition cost and network/file copy time when evaluating a transfer.
The estimate covers subsequent compatible updates and excludes GPU requalification and first migration.

## Chapter edits

| File and exact section | Replace or preserve |
|---|---|
| D20-saved-results §§1–2 “Decision and scope” and “Plan classes”, §§4–5 “Soundness, minimality and what capture must enforce” and “Durable shape and verifier” | Qualify only independently reconstructible recipes. Store the versioned digest, ordered closure, trusted seal, successful outcome and actual output bytes/coverage association. Verify emitted roots, re-resolve declared inputs and reauthorize; disable missing-build delivery. The general observation selector/answer table and dynamic plan replay are unnecessary for this base. In §§6 and 8 replace trace-size claims and dynamic experiment as launch gates with issuance costs and equality/portability fixtures. |
| D21-receipts §2 “Data” and “Produce, check and reconcile”, §4 “Cost model and competing design” | Bind independent expectations to D40 keys and immutable Emitted<T> evidence, including actual backend and acquired roots. A reused node retains its original seal and gains a new binding. Keep ordered ancestry, actual custody/view, reader comparison, outcome and reconciliation. Neither matching bytes nor a receipt alone grants reuse. Cost the root issuance separately. |
| D22-derived-data §§4.1–4.2 “Types” and “Identity, owner, lifetime”, §§4.4–4.8 “Staleness” through “Undo, copy, save, reopen, export”, §6.3 | Replace RecordStamp's fingerprint bundle and chunk fingerprints with versioned recipes, key, rooted inputs, verified coverage, parents and emitted bytes. Rebuild on read, derive status, authorize each reader, compare key and expected head on checkpoint, and keep owner/remap/allocation rules, tiers and lane baselines. Source-only chunks survive equal relink/projection changes; whole-span work still depends on its real span. Remove authoritative saved Valid flags and blanket path-based staleness. |
| D33-receipts-and-long-tail §2 “Data”, “Produce, check and reconcile” and steps 2–4; §2 D21 §4 amendments and §4 “Five votes” | Binding.recipe names the independently expected D40 key and required successful producer set, including pins. Validate original emission and ancestry for reuseProof, under the fresh scope. Retain checked custody, retirement and the receipt graph. Replace any implication that a stamp, unchanged slot or matching consumer bytes proves eligibility. Route integration remains with D47. |

For sibling readers, the originating proof covers the selected archive member and immutable bytes, and the
consumer's conversion adds a sealed child. EC and FC must understand the envelope before ingesting a live PC
composite or layer. Preserve refusing-reader rollout before admitting the new carrier. Existing anchors:
plugins-effectcraft/crates/media/src/pcraft.rs:109, plugins-effectcraft/crates/media/src/pcraft.rs:124 and
plugins-filmcraft/crates/media/src/still/pcraft.rs:17. Unqualified members cannot supply a current result.
R22-derived-review “Survival through native entry points” still governs persistence of owner/reader edges.
R27-storage-review §7's explicit lane migration remains separate from validity.

## Falsifiers

| Input | Observable that falsifies the rule |
|---|---|
| Exact request with an older GOP row, duplicate-PTS reorder or mismatched VideoToolbox callback | Requested row has a successful seal on the substitute backing. |
| EC missing PTS without a unique row witness; FC resident picture cannot download | Zero-PTS or transparent fallback seals as the required picture. |
| Same-size LUT rewrite, preserved coarse mtime, and live export | Old LUT evidence qualifies the new snapshot, or provisional hint becomes reusable. |
| In-place EC proxy replacement and same-path FC relink with changed middle bytes and equal ends | Either stale dependent hits after full acquisition, or a byte-identical move with equal interpretation forces rerender. |
| PC embedded child whose linked grandchild changed while closed | Old child pixels qualify as current on first open. |
| PC bypass receipt after missing plugin, then reinstall; revoked cache and attempted adoption | Stale pixels qualify at eligibility. A successful Rasterize/ORA delivery in either warm or purged arm is a D47 falsifier. |
| Unread span trim, unrelated edit and compatible editor upgrade with exact plugin pin | Eligible result misses, or the unrelated edit discards the placement's in-flight scope. |
| CPU proof copied to a trusted second machine, then repeat with modified bytes or an untrusted issuer | First copy misses with equal inputs and grants, or either altered case qualifies. |
| Driver update with GPU and CPU-only closures, followed by same-ID package replacement | Driver-affected closure hits, CPU-only closure misses due solely to driver, or new package satisfies old pin. |
| Undo a placement with adopted lanes and create a replacement, then reopen | Dead owner reattaches, or a stale revision completes against the replacement. |

## R40 disposition and open decision

| R40 finding or required change | Disposition | Where resolved |
|---|---|---|
| The rule | Accepted with change | Emission and independently rebuilt expectation explicit. |
| One equality | Accepted with change | Full roots on stable backing, canonical NaNs, weak live-path hints for provisional display only. |
| Suppliers and tuple | Accepted with change | Guest/native split and actual executor profile. Native whole-build identity only as scoped fallback. |
| What must be reproducible | Accepted | Closed profile. |
| What stays outside the digest | Accepted with change | Declared context, per-placement revision, outside-history owner allocator. |
| PC cache | Accepted with change | Recursive child closure and exact pin required. Checked access and route details go to D47. |
| EC cache | Accepted with change | Rooted proxy and exact pin required. Slot failure enforcement goes to D47. |
| FC cache | Accepted with change | Same-path relink and per-output backend. Fallback route enforcement goes to D47. |
| Sibling readers and records | Accepted | Carrier envelope, ancestry and persistent edges. |
| Same ID, no refresh | Accepted with change | Warm and purged cases require exact pin. The two-step adoption escape remains a D47 route obligation. |
| Cost and hand-off | Accepted with change | Account for issuance and retain receipt graph. |
| Falsifiers | Accepted with change | Include old-row, transparent, equal-stamp, upgrade and adoption cases. Route qualification is pending. |
| Literal replacements | Accepted with change | Exact section edits name emitted evidence and rooted backing. |
| Ownership and release | Accepted | Kit decides, adapters project expectations, native producers attest, D47 qualifies output routes. |
| Required change · checked access | Open | D47 owns closure of the bypasses listed by R40 §4 and SINK1 “Uncovered routes”. |
| Required change · emission and content-root issuer | Accepted with change | Full stable snapshot with weak hints limited to provisional display. |
| Required change · split tuple and scope revision | Accepted | Per-placement revision and declared packet remain central. |
| Owner question · export without original build | Accepted | Recommend blocking initially. Preserve historical viewing and editing. Adopt explicitly while the exact build is present and authorized. A later saved-only exception requires independently approved delivery rights, trustworthy portable proof and separate qualification, and cannot override a revocation. |

Disposition counts: 5 accepted, 12 accepted with change, 0 rejected, 1 open.
The owner decision on a future saved-only exception is still pending. Core emission, media, cache and relink
anchors were checked in source. Some supporting anchors come from the supplied reviews. Runtime fixtures,
route enforcement, portable trust provisioning, snapshot races, callback guarantees across codecs, GPU
reproducibility and timings remain unverified.
