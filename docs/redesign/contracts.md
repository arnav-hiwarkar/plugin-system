# Portable plugin contracts and failure tests

**Design proposal.** The practical unit of portability is a contribution with a tested set of operations. A package can offer several. The shared kit owns the contracts, generated bindings, policy and validation. The host app owns the meaning of an edit, history, media scheduling and persistence. This document specifies semantics. Type and operation names below illustrate the contract independently of the final wire encoding.

## What the code changes about the plan

Paths below are relative to each repository at the indicated revision. The kit at `68bd8c3` and EffectCraft at `fd39adc29` are archived prototypes. Other revisions are Storytold main snapshots.

| Evidence | Consequence for a new implementation |
|---|---|
| Kit `crates/plugin-sdk/src/manifest.rs:200–252,260–271` checks a global API and app version ranges. `crates/plugin-sdk/src/doc_core.rs:55–68` checks kinds, properties and operations. Its coverage check omits child topology, clocks and behavioral guarantees. | An app name or a matching property does not establish that a plugin can insert a child, undo it or replay it. Require operation contracts with executable examples. |
| Kit `crates/plugin-sdk/src/doc_core.rs:16,187–206,428–431` has a public integer node ID, one time base and a result reference for *every* step. Archived EffectCraft `crates/engine/src/docs.rs:24–30` packs a marker owner and position into a number. | Move a marker and a positional reference can name a different marker. A delete cannot produce an object. A clip, its source and its soundtrack can each use a different clock. |
| Kit `crates/plugin-host/src/runtime/doc.rs:16–27,66–70` does ask for command permissions, then checks the result vector *after* the adapter returns. Archived EffectCraft `crates/engine/src/docs/edit.rs:776–789` finishes the atomic closure before returning. | A malformed adapter reply could turn a committed edit into an apparent failure. Validate and reserve the receipt before leaving the rollback boundary. |
| Kit `crates/plugin-adapter/src/access.rs:31–40,102–109` takes a maximum over capabilities and maps file reads and writes to the same class. `crates/plugin-host/src/runtime/gate.rs:139–149` treats document write as including read. `crates/plugin-host/src/lifecycle.rs:378–388` grants the development manifest's requests. | Preserve independent rights and evaluate resolved arguments. A development build gets the same checks. |
| Kit `crates/plugin-adapter/src/saved.rs:52–54,89–100` compares digests only if both appear and prefers installed metadata on save. | A save under another installed version can silently relabel old state. Pin each instance and require an explicit conversion. |
| EffectCraft `c365cc90a`, `crates/engine/src/session/edit.rs:43–101,129–142` tracks derived work and skips empty undo steps. Some saved changes have no undo. `crates/engine/src/cmd/batch.rs:55–119` even supports non-atomic batches. | A generic invocation of the app's batch command cannot establish the plugin's guarantees. Use a narrower adapter and preserve the editor's monotonic IME epoch through rollback. |
| FigCraft `3edf3755`, `crates/engine/src/extensions/plugins.rs:164–215` checks inner preview commands, data keys and inline versus path forms. `crates/engine/src/extensions/widgets.rs:1–18` covers editable fields, timers, menus and panels. `crates/engine/src/session/undo.rs:349–411,460–494` groups edits and restores deferred side effects. | Inspecting only the outer action loses protections. Replacing a widget with a drawing loses actual editing, callback and collaboration behavior. |
| WordCraft `286aa144`, `crates/doc/src/position.rs:3–64`, `crates/doc/src/cluster.rs:1–8,64–74`, `crates/engine/src/session/history.rs:7–54,76–102` combine story-relative nested paths, host caret rules, typing coalescence and pending IME joins. | A global string offset is insufficient. Apps must expose legal edit boundaries and explicitly separate suggestion acceptance from typing. |
| TextureCraft `9db7c11b`, `crates/core/src/project.rs:82–138` has material indices, per-channel formats, per-tile dimensions and bake sources. FilmCraft `05825bc0`, `crates/time/src/lib.rs:1–18` uses exact ticks. SoundCraft `6d26c33`, `crates/time/src/lib.rs:1–4` uses sample indices. | Generic RGBA buffers and seconds erase information. Preserve named domains, transforms, precision and provenance across boundaries. |
| AniCraft `3466648`, `crates/actions/src/lib.rs:634–658` stores a plugin script as one form of frame action. `crates/plugins/src/runtime.rs:52–57,294–334` distinguishes platform limits and samples eases. | Persisting a replayable function requires a deterministic execution contract or a baked result. A saved reference alone is insufficient. |

## 1. Resolve the smallest usable contribution

A capability describes **what a host implements**. A grant describes **what this plugin may do here**. Neither implies the other. Keep five version axes independent.

| Axis | Negotiation and failure |
|---|---|
| Package format | Decode a bounded static manifest before executing anything. Reject unknown critical fields, duplicate keys, ambiguous entry points and unsupported format majors. |
| Host ABI | Select an entry whose import/export contract and execution class are supported. An unavailable native option never grants permission to run it. |
| Family operation | Require the same major and at least the requested minor per operation. A new required field, changed units, weaker guarantees or wider effects requires a new major. Additive optional fields have defined defaults. |
| Saved state | Match the instance's own schema and content digest, independent of SDK release. Unknown state survives losslessly. |
| Execution semantics | Version rounding, color transforms, replay math, dependency accounting and deterministic interpreter rules when they affect results. Store the chosen semantic variant with the instance. |

A contribution declares required operations, optional extensions, its execution class, requested authority and human reasons. Generate the manifest entries, typed author wrappers, adapter registration, compatibility report and test vectors from one versioned contract description. A contract names its input and result types, allowed phases, effects on resources, required invariants and test fixture. A host claims an operation only when it supplies the implementation and passes the fixture. Keep the existing app's command catalogue as a source for identifying candidate bindings. No plugin-facing string dispatcher can reach arbitrary app commands.

**Resolution algorithm**

1. For each contribution, consider only entries the package actually contains. Check ABI, platform, phase, required operation versions and constraints such as accepted plane formats and available history. Reject incompatible entries before requesting consent. An app allowlist may narrow this set.
2. Prefer a compatible Wasm entry. A native variant requires an explicit choice, separate consent, a working helper sandbox and the same declared semantics. If a package supplies variants with different outputs, expose those as distinct semantic choices. Never promote a failed Wasm call to native.
3. Bind each required operation to one compatible version and intersect optional operations with those available. Save the resolved operation set, execution class and constraints in a session binding. Missing optional features are visible as unavailable handles. A required failure disables that contribution with the exact missing operation and keeps other contributions available.
4. Compute the minimum rights for that binding. Grant decisions are per app and per immutable package digest. An optional operation that needs extra rights stays inactive until explicitly granted. Isolate contributions with different rights in separate execution contexts, including mutable globals, scratch memory and private storage. Sharing state between them needs an explicit reviewed data flow.
5. At invocation check dynamic constraints again for the current document, target and resource format. A disabled action explains the unmet condition. Never hide an incompatible saved instance or silently substitute a similar operation.

For example, a color package can expose a spatial effect requiring `image.tile@1`, a separate temporal effect requiring `time.neighbors@1`, and a preset editor requiring `ui.form@1`. A still-image host runs the spatial effect and preset editor. A video host may run all three. Lack of a neighboring frame at a clip edge uses the temporal operation's specified edge policy. Lack of the temporal operation is a compatibility failure. Report the missing operation separately from the clip-edge policy.

## 2. Keep authors on typed operations

Proposed SDK notation for a portable, single-edit command. The SDK hides wire buffers, identifiers, negotiation and queueing.

```rust
fn add_copy(cx: &mut Command<'_>) -> Result<Proposal> {
    let selected = cx.selection::<Shape>()?.single()?;
    let offset = cx.vector()?.offset_in_document_units(8, 0)?;
    cx.propose("Offset copy", |edit| {
        let copy = edit.duplicate(selected)?;
        edit.translate(copy, offset)?;
        edit.select([copy])
    })
}
```

The callback returns a proposal. It cannot keep a transaction open across a dialog or commit twice. A panel's later event gets a fresh context. An author needing a dialog first returns a form with bounded local state, then creates the proposal on confirmation. The host supplies the original target token or reports its expiry. A long job returns a proposal with the revision it actually analyzed.

| Reference | Creation and lifetime | Permitted operations |
|---|---|---|
| `Handle<'snapshot, K>` | Issued from a projection of a particular document session and snapshot. The host resolves an opaque token against its own table. | Read or name a target of kind K in that scope. Revalidate on every request. A handle carries no implicit right to traverse out of scope. |
| `Local<'edit, K>` | Returned only by builders that create a result of kind K, including duplicate. Carries a local slot owned by that proposal. | Refer to the earlier result in later steps. Reject forward, deleted, wrong-kind and foreign slots. Set, select and delete return no slot. |
| `Anchor<K>` | Optional longer-lived host bookmark with document identity, object generation and a declared transform policy. | Resolve under fresh grants. If the host cannot prove identity after reordering, undo or concurrent changes, return stale. |
| `Lease<'call, T>` | Bounded read view or staged write buffer with ownership, format, generation and expiration. | Read or write exactly the authorized region according to its mode. No external pointer, OS path or persistence. |
| `SavedInstance` | A document record with a persistent instance ID and separately pinned implementation. | Reopen, duplicate with a new instance ID, inspect, migrate, bake or resolve under current consent. Never usable as a live handle. |

Guest lifetimes catch author mistakes. Host checks remain mandatory for arbitrary bytes. Bind every token to the authenticated runtime instance, contribution, grant epoch, document incarnation, object generation, target kind, permitted operation and scope. Do not recycle a token after generation exhaustion. A document reopened from the same path has a new incarnation. An index-only object can have a token valid until its containing collection changes. If a proposal changes that collection, the adapter must track stable identities in the staged copy or reject subsequent ambiguous references. Never persist the index as identity.

### Families need semantic operations

Share projection, revision, paging, selection, metadata, typed properties, transactions and subscriptions. Use domain operations when an edit has invariants spanning multiple properties. An app may implement an additional namespaced operation with the same policy and rollback rules. Promote it to a shared family only when identical behavior is demonstrated on a second host.

| Operation shape | What the adapter must preserve |
|---|---|
| `text.slice(story, range, projection) → TextSlice`, `text.replace(anchor, expected, content, stylePolicy, reviewMode)` | A bounded unnormalized UTF-8 view, legal edit stops in byte offsets, opaque boundaries for fields, inline objects and protected runs, locale and optional style runs. Keep the host's positions private. Bind replacements to the original content, range and structural context. No edits inside composition or across stories by accident. |
| `vector.duplicate(target)`, `vector.translate(target, SpaceDelta)`, `widget.replaceSelf(state, subtree, intents)` | Scope structural edits to allowed parents, references and transforms. Preserve symbol definitions separately from instances. Widget callbacks replace only their own state and subtree. Host validates field options, focus, timers and menu intents. |
| `timeline.trim(clip, interval, ripplePolicy)`, `motion.setKeys(property, times, interpolation)` | Signed integer position plus clock ID. Each clock declares rational units per second and an origin. Conversion between source, composition, sequence and sample clocks uses a host map with checked arithmetic, explicit rounding and half-open intervals. Reverse, freeze frames and variable speed can yield several answers or none. Require a declared direction or return ambiguity. |
| `image.plan(outputRegion) → Dependencies`, `image.run(inputs, output)` | Plane semantics, alpha convention, color encoding, channel type, coordinate system, stride, halo, temporal bounds and quality. A height map is data. It must never pass through a display color conversion. |
| `graph.connect(output, input)`, `paint.applyStroke(set, tiles, channels, samples)` | Port compatibility, cycles, resource budgets, stable tile coordinates, pressure and bake dependencies. Topology changes are transactions. A worker computes immutable tile results before an atomic patch. |
| `audio.prepare(layout, maxBlock, rate)`, `audio.process(block, events, scratch)` | Prebound graph and memory, sample-indexed events, latency, transport, tail and bypass. No control-plane calls, allocation, waiting or edit transactions in the callback. An app that cannot meet the deadline contract offers offline processing only. |

A generic property setter is allowed for independently writable fields. Replacing an aggregate validates every affected leaf, including omitted values and immutable members. Keys must be writable *and* animatable. Reject cycles, non-finite nested coordinates, mismatched units, unknown discriminants and oversized expansions before publishing any change. A typed app-specific command may only lower to audited operations whose effects are fully represented.

## 3. One edit has one publication point

The SDK's sole editing result is a bounded proposal for one document. A request has a host-minted invocation ID, operation-set binding, snapshot, preconditions, label and ordered steps. A successful response contains the resulting revision, changed flag, typed outputs by slot and any staged warning. Errors carry a stable code, failing operation index, recoverability and a sanitized message.

| Stage | Enforced by the kit | Enforced by the app |
|---|---|---|
| Read | Bound fields, page sizes, total traffic and lifetimes. A cursor binds the original projection, scope and revision. | Supply immutable reads. Resolve selection at invocation. Report a stale cursor instead of mixing revisions. |
| Propose | Validate wire shape, operation support, effects, origin, local slot ordering, handle ownership and quotas. | Check locks, protected ranges, hierarchy and domain constraints against staged state as each step resolves. |
| Stage | Use a single serialized document mutation boundary. No guest execution or external side effects inside it. | Apply to a draft or rollback-capable group. Buffer derived jobs, selection, history, events, timers and peer deltas. |
| Verify | Validate reply discriminants, cardinality, object kinds, scopes and serialized size. Reserve the receipt. Recheck cancellation, revisions and grant epochs under the same ordering as publication. | Finalize derived invariants and produce the exact bounded outputs before committing. On error discard the draft and restore prior transient queues. Keep monotonic token epochs advanced. |
| Publish | Record the invocation outcome and release a single grouped event. A successful semantic no-op leaves history untouched. | Publish the new state and one user undo entry for a content change. A collaborative host emits one attributed local change set, then releases buffered events. |
| Recover | A retry with the same invocation ID and identical payload returns the retained receipt. A different payload is refused. | Undo or redo replays host changes without invoking the guest. Never rewind peers' unrelated edits. |

The acceptance test for the boundary is an invalid receipt injected after the last operation succeeds. No history step, event, deferred job, timer or collaborative edit may escape. Compare the full observable result, including redo and selection. A transient safety epoch may advance. For instance, a stale IME token must stay stale after rollback.

A session deduplication table needs bounded retention. Retired sequence numbers never become fresh invocations. If an acknowledgement is lost after publication and no receipt remains, report `OutcomeUnknown` and require reconciliation. After an app crash, use durable operation IDs only where the app journals them atomically with the change. Do not promise exactly-once delivery across restarts. A guest trap after publication cannot reverse an already accepted edit.

**Concurrent work.** Start with strict document revision equality. A host may later advertise a narrower operation with host-verified read sets or transformable anchors. The host collects all dependencies, including absence tests, ordering and selection where relevant. If a job saw the whole document, it cannot later claim only one sentence mattered. A preview uses disposable state and commits a single final proposal. No plugin may hold an edit lock while computing, prompting or waiting on another app.

**Separate outputs.** File writes, clipboard changes, process launches and external side effects never participate in a document transaction. A host export job writes to private staging, validates the output and publishes through a separately authorized sink. Cancellation before publication discards staged bytes. After publication, return an explicit outcome. For multi-file exports advertise the actual publication unit. If only per-file atomicity is available, list committed and uncommitted files independently.

## 4. Scope rights to the real operation

For every resolved call, require its complete set of resource actions to be covered by the contribution's declaration, current app grants, document policy, caller restrictions, invocation phase and live leases. Each layer can only narrow scope. This also applies to menus, automation, development mode, helpers and background tasks. A host command invoking another command must resolve and authorize its full effects before use. If effects cannot be determined, withhold that operation.

* Treat read, propose, direct write, observe, file selection, output publication and clipboard directions independently. A user-confirmed replacement can use proposal authority without granting direct edits. An observer gets scoped invalidations. Reading the affected content requires separate permission. Filter counts, names, errors, UI previews, logs and child enumeration to the same scope.
* A file parameter accepts an imported asset reference. The host picks a file, validates and snapshots its bytes under a bounded policy, then supplies a scoped resource ID and content digest. A saved document may contain a locator for relinking under fresh consent. It can never mint a file grant. No plugin network access. The app's own download UI, if present, is separate from guest imports.
* A plugin namespace is a host-owned key tuple. An unverified package cannot acquire another installation's private data by copying its ID. Bind local storage to a locally trusted installation lineage and app. A new digest requires explicit authorization of continuity. Keep private preferences separate from document metadata, which can leave the machine with the file. Protect host-reserved fields through *every* write path.
* Authority changes and commit checks are ordered by the same host coordinator. Revocation advances an epoch, stops admitting calls, cancels pending work, destroys affected guest state, invalidates cursors, leases, subscriptions and deferred UI or timer callbacks, and discards unpublished results. An already submitted GPU job may finish into private storage. It cannot publish under a retired epoch. A previously emitted audio block or copied byte cannot be recalled. Give the manager a visible draining state until the affected workers release resources.
* Never let an export, shared cache or guest storage expose previously authorized private inputs to a new session without fresh checks. Cache identity and current authorization are separate checks. The host must tell users that permitting a plugin to read confidential content and publish outputs allows that content to flow into those outputs.

## 5. Preserve documents independently of installed packages

A document keeps one logical record per use. Repeated immutable descriptors and payloads can be interned.

```text
Instance = { instanceId, packageId, contributionId, packageDigest, packageVersion,
             semanticVariant, stateSchema, opaqueState, stableParameterIds,
             animationTracks, assetRefs, optionalBakedResult }
```

An input document is untrusted data. Loading it never executes embedded code, downloads a package or grants authority. First validate envelope sizes and structure. Resolve only an installed, enabled and appropriately approved match. Keep missing, disabled, denied, incompatible, unsupported-state and digest-mismatch outcomes distinct. Preserve the original payload and unrecognized fields through save, undo, duplication and export to the app's own format. If a destination cannot preserve an active extension, offer an explicit bake or loss report.

An effect may show a labeled bypass in interactive preview. A missing generator needs a visible placeholder or a valid baked representation. A missing instrument must not route arbitrary input as output. A missing script is inert. Retain rendered widget layers. A final export that would silently change content must block or require explicit degraded-output confirmation. A stale bake carries the revision and dependency fingerprint that invalidated it.

Opening, saving and installing an update never rewrite the pin. A migration uses a separately approved target digest and a bounded, pure conversion over a copy of the old state. Validate the new schema, parameter aliases, animation channels, stable object references and any output difference. Publish an explicit, undoable replacement. Declining, cancellation, failure or loss of the target package leaves the original record usable. If two instances pin different versions, resolve separately or mark one unavailable. Never choose whichever is newest on the machine.

## 6. Transfer data between apps without transferring authority

A single bundle running independently in several apps is the default cross-app experience. Active document access across processes is a different feature. Start with a user-mediated, data-only handoff and use the same bytes for file import and in-memory transfer.

1. The source host projects an authorized selection into a versioned portable type. Examples include styled text fragments, color tokens, time-coded markers and material maps. Declare units, coordinate profile, color and timing semantics, limits, optional provenance and content digests.
2. Emit a self-contained bounded package of values and referenced immutable blobs. Remove paths, process IDs, callbacks, live handles, credentials, private settings and executable content. Embedded references are local to this package. Require explicit user selection of the recipient or destination.
3. The destination independently validates every resource, maps IDs to fresh local ones, negotiates the data schema and previews any lossy conversions. It grants no access back to the sender. A recipient can import without the originating plugin where a common decoder exists.
4. Apply one target transaction. Failure changes neither document. Success changes the destination only. Undo is local to the destination. An optional acknowledgement conveys acceptance or rejection without disclosing document content. There is no distributed undo or automatic deletion at the source.

Stress cases include a sequence marker between destination frames, an unavailable font in a styled fragment, and an unknown UDIM channel. Offer precise rounding or mapping with a preview, preserve the original if possible, and reject an unsupported required field. The recipient never silently guesses units.

## 7. Determinism has three different proof standards

| Class | Required guarantee | Evidence |
|---|---|---|
| Edits, widgets and suggestions | Peers, undo and recovery apply the host's validated delta or saved snapshot. They do not execute the originating plugin. | A second client without the plugin displays a changed widget, including edited field content. Replaying the change schedules no duplicate timer. |
| Pure replay such as a frame action or expression | Bake when possible. Otherwise pin a restricted execution profile including interpreter, metering schedule, allowed instructions, numeric rules, seed, bounded inputs and step order. Use fresh state. No clocks, mutable external inputs, host-dependent iteration order, native execution or GPU. | Independent desktop and web runs yield the same canonical output or deterministic budget refusal. A watchdog abort is an operational failure, never an alternate valid result. An unavailable replay profile requires a bake or explicit migration. |
| Media computation | Declare precision and quality. Exact outputs use a canonical path. Approximate GPU or platform-specific paths have a stated error metric, tolerance and separate cache identity. | Compare tiled and full-frame outputs, reversed scheduling, CPU and GPU, seeks and parallel export. Check boundaries, alpha, HDR, temporal context and cancellation alongside frame digests. |

A render plan describes its transitive read set before cache lookup. Include the pinned implementation and semantic contract, effective parameter and key values, time maps, input content versions, masks, auxiliary channels, spatial region and padding, color and scale transforms, seed, quality, backend precision and temporal history where relevant. The host supplies immutable snapshots and records actual reads. For dynamic dependencies, plan a conservative superset or validate a previous dependency trace including every branching input before reuse. Refuse undeclared dependencies. Stateful evaluation needs explicit checkpoint identity, seek/reset and history rules. Without those, disable reuse and parallel reordering. A plugin-provided cache key alone cannot authorize a hit.

## 8. Tests that decide whether an adapter can advertise an operation

Run generated law tests against the real adapter with a packaged probe, then demonstrate each advertised interaction in the actual app. Record exact app revision, kit revision, package digest, resolved contract versions, backend, grants and artifacts. Unsupported operations must be absent from discovery. A skipped required fixture cannot certify support.

| Fixture | Expected observation |
|---|---|
| Same bundle on three hosts, one missing history and one lacking all compatible entries | Spatial effect still works where supported. Only the affected contributions are unavailable. No request for unusable authority. |
| Generate valid handle programs then reorder, delete, undo, reopen, duplicate or switch tabs before submission | Every operation reaches exactly its original target or fails closed. A stale marker never becomes the next marker. |
| Introduce a late invalid step, nested read-only field, impossible parent, malformed receipt or excessive reply | No durable mutation, leaked event, dangling job, history corruption or released peer update. |
| Interrupt immediately before and after publication, retry the same invocation and then vary its payload | Exactly one accepted local change, a stable acknowledgement or explicit unknown outcome, and refusal of mismatched reuse. |
| Two FigCraft clients edit separate nodes during a widget callback | Strict mode refuses stale proposals. A fresh successful callback produces one local undo step. Undo preserves the other user's work. |
| Analyze a nested WordCraft cell with combining marks, then type, start IME or move the table before acceptance | Only a still-valid, legal host range can be replaced. Typing and replacement remain separate undo steps. |
| Permission subsets for inline import, picker input, write-only export, nested preview, reserved data and a development load | Every required right is independently enforced. Equal rights produce equal decisions across all entry paths. |
| Revoke during a queued proposal, panel event, timer, GPU dispatch, native job and staged export | No late result is published. Re-enabling does not resurrect old handles, private guest memory or pending jobs. |
| Two saved instances with equal versions but distinct digests, one missing. Save, duplicate, reopen, migrate one, then undo | Each retains its original identity and state except the explicitly migrated instance. Undo restores that pin. |
| Transfer one text fragment and one timed marker with rejected or lossy mappings | No sender mutation, no authority transfer and no silent conversion. Successful import is one target undo step. |
| Change an asset without changing size or timestamp, alter a mask, seek backwards and vary tile order | Dependent cache entries change exactly when required. Fresh output and cached output meet the same contract. |
| Run a replayable expression at its step limit on desktop and web | Both produce the same result or deterministic refusal. A runtime cancellation leaves the previous accepted result intact. |

The highest-value first slice is an offset-copy command with typed creation slots, an intentionally invalid final step and a lost-acknowledgement retry. Pair it with a saved image effect used by two hosts and an offline text suggestion in WordCraft. These three probes independently exercise transactions, multi-app rendering and deferred edits. Together they expose assumptions that an EffectCraft-only proof would miss.
