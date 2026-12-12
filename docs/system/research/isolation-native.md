# Permissions, isolation and native plugins

Design input for the shared Craft kit · 12 December 2026

**Ship local data and Wasm first. Keep networking off, including loopback.**
**Qualify native execution separately for each platform. Never load a package library in the editor.**

These are proposed decisions. No new containment, latency, usability or application proof is claimed.
All rules, labels, limits, examples and tests below are recommendations unless explicitly described as observations.
Unverified means the design depends on evidence still owed. Unsupported paths must stay closed.
Local citations use paths relative to plugins-home at 8000d82.
K/ means plugins-craft-extensions at archive/pre-redesign-20261212, commit 68bd8c3.
Linked source names resolve to public documentation or research.
The earlier proposals supply design constraints. STATUS.md:3–8 records which controls still need proof.

## 1. Threat model

Assume the package author controls every packaged byte, even with a valid signature.
Assume the author can write the wire protocol directly and choose hostile inputs and response order.
Assume an ordinary author may ship a compromised dependency, a loop, a bad pointer or a stale callback.
Assume projects, presets, drag payloads, filenames, cached data and future service responses are hostile.
Assume two entries may cooperate. Assume the user may grant one right and refuse every other one.
Model a native library as controlling its entire helper from the first loader callback.
Treat a guest's explanation, completion flag, error text and reported resource use as untrusted.

| Protect | Required outcome | Enforcing boundary |
|---|---|---|
| Files and private folders | Only the selected bytes enter. Only the chosen output is replaced. | Host picker, snapshot and publication broker |
| Document and history | Only allowed projections leave. A failed edit changes nothing. | Projector, private draft, checked transaction |
| Credentials and accounts | No token, cookie jar, environment, keychain handle or raw credential prompt reaches code. | Host-only account broker |
| Other plugins and apps | No shared mutable state, stolen grants or ambient IPC. | Separate instances, object tables and OS containment |
| User decisions | The approved bytes, entry, app, execution class and scope match the run. | Trusted sheet, immutable install and generation checks |
| App stability | Bounded work and private outputs. A broken guest cannot block the device callback or save queue. | Scheduler, limits, supervisor and bypass |
| Privacy | Local by default. An authorized external transfer has an attributable recipient and receipt. | Controlled output sinks and local activity history |

Trust the shipped editor, its approved adapter, kit, trusted UI, policy store, engine, OS and drivers.
Keep the trusted computing base small. A native helper belongs outside it after library loading.
A malicious app or adapter already running as the editor can lie or read its own documents.
Types prevent accidental bypass through the supported integration. They cannot sandbox the editor against itself.
A malicious same-user process that can replace the editor, administrator, compromised kernel or physical attacker is outside scope.
Still refuse a changed installed member, stale policy, missing helper or mismatched approval.
Do not promise resistance to every CPU timing channel, runtime defect, driver crash or machine-wide resource failure.
Do not promise to recognize a misleading artistic result or untruthful author description.
A plugin allowed to read and publish can encode input in an otherwise valid output.
A local file can be in a synced folder. A recipient can forward an export. An edit can enter collaboration history.
Treat those as real disclosure risks. Show the destination. Respect document policy. Do not promise data loss prevention.
Revocation prevents new access and publication. It cannot recall played audio, committed edits or accepted remote requests.
Design basis follows docs/redesign/contracts.md:108–118 and docs/redesign/isolation.md:50–82.

## 2. What to retain and replace

| Evidence from the earlier work | Decision |
|---|---|
| The five rights were document read/write, files read/write and a combined clipboard right. K/crates/plugin-sdk/src/manifest.rs:85–126 | Break API compatibility. Keep independent actions and explicit resource limits. Remove the unsandboxed mode. |
| The access table took a maximum, joined both file directions and ignored arguments. K/crates/plugin-adapter/src/access.rs:31–40,80–109 | Take the union of every required action. Check each against all policy layers. No prefix grants. |
| Document write satisfied read. Picking checked origin. Picked paths and raster files could be free. K/crates/plugin-host/src/runtime/gate.rs:34–70,130–151 | Keep phase restrictions. Separate reading, editing and file binding. A declared dependency cannot authorize a file. |
| A file reference read a path to hash it. K/crates/plugin-host/src/files.rs:6–10 | Hash exactly the broker's bounded snapshot. No renderer path resolver. |
| A document edit could plant a file parameter. A FIFO could stall rendering. docs/architecture.md:21–36 | Remove paths from executable parameters, including defaults, preset application and restore. |
| EffectCraft added command checks beyond the kit. docs/redesign/history.md:28–31 | Preserve the useful checks in typed effect resolution. Run the same suite through every adapter. |
| Development startup copied requested permissions. K/crates/plugin-host/src/lifecycle.rs:376–394,844–854,897–905 | One resolver and grant path, including reload and automation. |
| Helper override depended on a feature. macOS launch used sandbox-exec. K/crates/plugin-host/src/runtime/helper.rs:197–236 | Bind the shipped helper. No release override, custom profile dependency or switch to remove confinement. |
| Helper startup, callbacks, partial outputs and resizing were recorded risks. docs/BUGS.md:23–32 | One call budget, disposable outputs, fixed extents and a supervisor outside the helper. |
| Untyped app commands, clipboard and file access were useful. docs/reference/studies/capabilities.md:78–108 | Recover the workflows with typed commands, directed clipboard actions and selected files. |
| The earlier design separated entry authority, consent and revocation. docs/redesign/isolation.md:22–31,279–322 | Keep those. Replace class-based authorization with concrete effects. Group UI surfaces, GPU plans and memory under host offers. |
| The earlier design proposed large budgets and a self-probe. docs/redesign/isolation.md:416–465 | Start smaller. Use external observations and positive controls. A probe is necessary evidence, never a proof of absence. |

## 3. What a permission means

One package may offer many entries. A feature in the Plugins window maps to a stable entry ID.
One **entry in one app** is the smallest durable approval. One invocation gets a narrower set of objects.
A per-package grant would let a background effect spend the exporter's rights.
A grant per function or tile would bury meaningful decisions. Keep either extreme out of the UI.
Group identical rows once on the sheet and expand them to show the affected features.
Store only separate decisions for the selected features. Never materialize their union as a runtime grant.
The full key follows docs/redesign/SDK.md:93–102,122–135.

```text
Binding = profile × app × installation × content digest × entry × execution class
Decision = Binding × right × scope × duration × policy revision
Lease = Binding × generation × invocation × resource × allowed actions × expiry
```

Classes distinguish data, portable Wasm and a specific contained native target and policy.
An engine revision belongs in eligibility and replay checks. A class change requires a new decision.
The host assigns installation identity. Package ID, publisher name and version are display claims.
Store required and optional action ceilings per entry beside its versioned operations.
The author declares a maximum. Users can choose less. The application may offer less still.
A missing required operation means incompatible. A denied required grant leaves that feature off.
An absent optional right removes its affordance or returns a typed refusal. Never widen another feature.
A right requiring a picker allows the feature to offer that action. Access starts only after the choice.
An operation not offered on this platform stays unavailable even if another host approved it.
See docs/redesign/pair/author-api.md:49 and docs/redesign/SDK.md:87–100.

### The permission sheet vocabulary

These are 13 families. Each action below is independently testable. The IDs illustrate generated schema names.
Selection, visible range, chosen objects and whole document are scopes of document rights.
Never imply inclusion across actions. Selecting an object does not authorize its linked media or hidden history.
Low means bounded local changes or proposals. Medium means limited access to private content or persistent state.
High means broad reads, direct edits, sensitive inputs, publication or sustained access.
Critical means native execution or transfer to another service. Risk changes presentation, never authorization.
“Enable” means the user's explicit install-and-enable action or later enablement in that app.
“First use” means the first host gesture needing the scope. “Action” consumes a fresh choice each time.
Rows marked later are reserved design space. Version one must refuse them until the corresponding offer ships.

| Family and action | Maximum scope | Example host sentence | Risk | Decision |
|---|---|---|---|---|
| Document · read | Selected range and named fields | Read the text you select in this document. | Medium | First use |
| Document · read | Visible committed paragraphs while this panel is open | Read the paragraphs you can see as you scroll. | High | First use |
| Document · read | Chosen document, explicit fields or tracks and time range | Read all text in this document, including notes. | High | First use |
| Document · observe | Filtered change kinds and approved range | Notice when selected text changes. | Medium | Enable |
| Changes · propose | Host-reviewed replacements in an approved range | Suggest changes for you to review. | Low | Enable |
| Changes · edit | Target and exact operation set | Change keyframes on the layers you choose. | High | First use |
| Changes · selection | Change the host selection within a bound view | Select matching layers in this view. | Low | Enable |
| Assets · list | Approved collection and metadata fields | See the names of clips in this bin. | Medium | First use |
| Assets · read | Chosen managed assets, layers, channels or frames | Read pixels from the other layers you choose. | High | First use |
| Assets · add | Validated new asset in one project | Add the imported image to this project. | Medium | Action |
| File · input | One picked file or explicit multi-selection | Read the files you choose. | Medium | Action |
| File · output | One chosen destination or reviewed batch | Save a copy where you choose. | High | Action |
| Folder · list/read, later | One chosen local root, filter, recursion and session | List and read PNG images in this folder until you close the project. | High | First use |
| Folder · create, later | One chosen root, file type and batch maximum | Create up to 20 new images here without replacing files. | High | Action |
| Clipboard · paste | One explicit paste, approved format | Read the text you paste now. | High | Action |
| Clipboard · copy | One explicit copy, approved format | Replace the clipboard with these results. | Medium | Action |
| Storage · private | This feature, app and approved retention scope | Keep this feature’s settings on this device. | Medium | Enable |
| Background · run | Named trigger, chosen project, finite job or visible subscription | Keep checking this document while it is open. | High | First use |
| Device · capture, later | Named source, stream type and duration | Use this microphone until you stop recording. | High | Action |
| Device · transmit, later | Chosen device and reviewed typed output | Send these notes to the selected instrument. | High | Action |
| Transfer · receive | Selected typed snapshot from a named source app | Read the table you chose in GridCraft. | High | Action |
| Transfer · send | One reviewed value and named recipient | Share the selected swatches with DesignCraft. | High | Action |
| Network · request, later | Exact HTTPS origin, route, method, account and payload category | Send selected text to proof.example for suggestions. | Critical | First use and each send unless scoped session chosen |
| Local service · request, later | Named protocol, pinned endpoint, operation and account | Send this search to the citation service on this computer. | Critical | First use and each send unless scoped session chosen |
| Native · execute | Exact entry, target, library and qualified helper | Run native code in a separate, restricted process on this computer. | Critical | Enable |

For folder access, list and read are separate bits. Show a combined sentence only if both were requested.
No directory delete, recursive overwrite, ambient clipboard access, raw device or general process launch.
Document scopes name any hidden content explicitly. Exclude credentials, unrelated mailboxes, revision history and hidden layers by default.
Mail bodies and attachments are distinct projections. Personal profiles can prohibit combining reads with output.
A proposed edit conveys no read privilege. A trusted acceptance action validates the target and renders an exact diff.
A direct edit conveys no general query. Expose a write-only opaque target and a minimal success receipt.
An event may reveal membership or a count. Filter it as strictly as content. Watching is separate from reading.
Background means scheduling only. Every read or action still needs its own live authority.
Device access would need both OS consent to the app and Craft consent to this entry. Neither substitutes for the other.
A transfer authorizes data handoff only. No right means “open any document in another running app.”
Design basis follows docs/redesign/contracts.md:110–118,136–143 and docs/redesign/isolation.md:576–606.

### Zero permission must mean something useful

Give a pure transform only the bound input, parameters, declared halo, seed, time value and verified package resources.
Allow writes only to its private result. A generator may have no input. A preset supplies checked values only.
No service turns, persistent cache API, arbitrary logging, device access, cross-instance memory or publication.
A validated host operation graph may accelerate that result. GPU availability is a host offer.
A panel slot, capability to draw a control and a larger working set are also host offers.
None implies a right to the underlying screen, input events outside the slot, document data or OS handles.
A pure effect and a data preset need **no permission prompt**. Show “Uses only the input you give it.”
The user's Install and enable or Apply click selects that entry and exact digest. Record an empty grant.
Passive discovery, opening a project, download and inspection never count as that click.
A preset referencing another asset requires a new binding or stays unresolved. Never follow a path.
A request for a neighboring unbound layer, a save or persistent settings removes zero-permission status.
See docs/redesign/SDK.md:17–27,44–48,93–100 and docs/redesign/pair/panels.md:17–27.

## 4. Consent, review and withdrawal

### Evidence for the interaction

[Deno][deno] scopes file and network access but shares privilege across code on the same thread.
Adopt narrow resources. Do not let modules or features inherit the most privileged caller's state.
[Chrome extensions][chrome] separate optional permissions and optional hosts from required permissions.
[Android guidance][android] ties the request to the action and recommends graceful denial.
In [Cao et al.][cao], unexpected Android requests were more than twice as likely to be refused.
In a [survey of 772 participants][ios-study], iOS-style explanations increased approval.
Increased approval does not demonstrate better understanding. Keep author copy secondary.
[Apple's privacy presentation][apple-ux] describes selective pickers and centralized macOS extension controls.
[The desktop file portal][portal] illustrates user-mediated file selection outside the requester.
These are precedents. Transfer to Craft and actual prompt comprehension remain unverified.

### Install and first use

Inspect without executing. Show name, origin, signer status, short digest with full copy option and app.
Show “Works here”, “Needs a choice” and “Unavailable here” with per-entry reasons.
List required effects, optional effects off, storage and execution class. Show inert entries separately.
Let the user install disabled, enable only selected entries or cancel. Never preselect native.
Show a single grouped sheet if standing rights are required. Defer concrete targets to their first use.
Example first use in WordCraft, with a separate host-owned heading and buttons.

> **Let Line Check read visible paragraphs in this document?**
>
> It can read more text as you scroll. It can suggest edits. You decide which edits to apply.
>
> **Allow until close** · **Use selection once** · **Don’t allow**

Show the narrower alternative only when the entry supports it. State what stops working after refusal.
Use the system picker as the per-action decision. Avoid a second generic file permission dialog.
A Copy or Paste action must identify the destination or source and content type in trusted chrome.
For high-risk combinations state the actual path of data, including a synced document when known.
Example warning follows the effective union within a single entry.

> **This feature can read your entire document and write files you choose.**
>
> Those files can contain document text. Other people may see them if the folder is shared.

Keep trusted chrome outside guest clipping, overlays, shortcuts, accessibility actions and replacement slots.
Never allow guest text, synthetic events, stale row IDs or document macros to press Allow.
Give keyboard and assistive input the same host action checks. Test focus, dismissal and restoration.
A one-use host token binds the control, viewport generation, action, displayed choices, binding and policy revision.
Consume it once after rechecking the sheet. Expire on dismissal, target change, lost focus or mutation.
Deny requests from rendering, audio, hooks and unattended jobs without prompting. Return NeedsUserAction where appropriate.
Remember refusals for that scope. Only a user retry or a change in Permissions may reopen the choice.
Do not loop over missing grants. Present the full unmet set for the selected action once.
See docs/redesign/isolation.md:324–348 and docs/redesign/pair/panels.md:50–59,98–100.

### Plugins → feature → Permissions

Show enabled class and digest, declared maximum, allowed now, denied, expiry and unavailable rights.
Group by feature and by destination. Show active jobs, in-use devices and any future recipient live.
Offer Stop now, narrow scope, forget a folder, disconnect an account, clear data and disable.
Show the previous decision and last actual use separately. Never count a declaration as access.
Record a host event on authorization failure, data delivery, commit, send start, completion and uncertainty.
Include local time, binding, operation, scope category, byte or object count, result and opaque correlation ID.
Display “Read 4 visible paragraphs” or “Saved 2 of 3 outputs”. Aggregate repeated render work locally.
Never record text, full paths, thumbnails, guest messages, tokens, raw handles or URL parameters.
Show destination origins from reviewed policy. Use session labels for documents. Permit clearing history.
Proposed retention is the smaller of 30 days and 1,000 records per installation per app.
Reserve the audit slot before sensitive publication. If recording fails, refuse new sensitive transfers.
Use bounded counters for denials and dropped events. Disclose gaps. No logging on the device callback.
History reports broker observations. It cannot detect what code inferred or a server retained.

### Revocation is ordered with publication

Use one coordinator per app profile with a single writer for decisions, shared by GUI and headless processes.
A process unable to contact the authoritative writer must stop accepting new work. No stale polling window.
Serialize only final admission and publication decisions. Never hold a document lock over UI or guest work.
On revoke, close admission, advance the binding generation and durably record the new state.
If persistence fails, deny locally, stop active workers and report that durable revocation failed.
Require policy recovery before reopening. Use an unclean-session marker so an old allow cannot silently return.
Invalidate dependent tickets, projections, captures, timers, gestures, handles, subscriptions, caches and draft outputs.
Clear affected panel pixels and accessibility nodes immediately. Drop stores. Kill affected helpers and reap.
Show “Access stopped · closing worker” until cleanup completes. Keep resources charged during retirement.
A selection change that narrows access retires the earlier instance even if the durable rule follows selection.
An edit committed before revocation remains undoable. An already handed-off output can have unknown status.
For irreversible work serialize the final handoff with revoke and record a receipt or an explicit unknown result.
A worker that cannot be stopped fails platform qualification. Disable new native starts and surface recovery.
See docs/redesign/SDK.md:135, docs/redesign/contracts.md:117–118 and docs/redesign/pair/panels.md:53–72.

## 5. One gate for every path

### From declarations to a checked operation

Use one generated operation catalog for SDK types, static checks, labels, host decoding and conformance cases.
Each versioned operation defines an argument schema, output schema, allowed phases and a total effect resolver.
Effects name a right, action, resource selector, field mask, direction and bounds. A scope can only narrow.
Keep unknown operations unavailable. Reject unknown critical formats during installation.
Use a finite typed plan. No string-based command interpreter, guest callback to the editor or ambient session object.
Prefer this pipeline over a second authorization implementation in each app.

```text
untrusted bytes → bounded decode → resolve against host binding → complete effect set
allow iff every effect is covered by every applicable layer
layers = declaration ∩ host offer ∩ document policy ∩ decision ∩ phase ∩ live resource leases
allow → checked operation → private work → validate actual effects and receipt → publish or discard
```

Intersect scope predicates. Never compare a ranked permission value. Never let an empty list mean “any”.
Check operation membership first. A pure call has explicit allowed input slots even with no discretionary rights.
Resolve defaults, presets, aliases, nested batches, destinations, output fields and side effects.
Bound recursion, fan-out and cumulative bytes. Refuse cycles and any unclassifiable operation.
Resolve names using only the already authorized projection. Do not enumerate a private collection to decide access.
If later steps depend on data, authorize each read before it happens and resolve the next step against a private draft.
Reserve all writes for one final checked commit. Never run an unknown subcommand to discover what it does.
Example “apply texture” requires a valid input lease, permission to add the asset and a scoped parameter edit.
If it also samples existing pixels, add that read. Missing any member means no publication.
Show the user the resolved resource categories before approval. Recompute after any change.

### Adapter surface

Keep constructors for Binding, CheckedRead, DraftPermit, PublicationPermit and Gesture private to the kit.
Generate distinct read, proposal and edit entry points. Do not expose a general run-command callback.
The adapter receives a short-lived typed projector or draft request plus only its allowed resource references.
The editor owns trusted projection and mutation code. Return bounded domain values or staged edits through narrow traits.
Keep filesystem, clipboard, keychain, device and future transport implementations exclusively in broker modules.
The runner may submit a request. It cannot obtain a publication permit or implement the sealed gate.
Reject adapter replies containing unrequested fields, wider identities, unexpected references or changes outside the write set.
Check the actual draft diff, derived state, history metadata and result shape before leaving the rollback boundary.
A single accepted edit yields one undo record. Failure restores selection, document and history with no external side effects.
A file save and a clipboard write each need a separate publication. Neither belongs inside document rollback.
Host work triggered by an edit must not launch scripts, resolve external links, send mail or trigger another plugin with elevated access.
Mark edited links and formulas inert until the host can authorize their secondary effects. Otherwise withhold that edit.
Register only supported typed adapters. Check dependency direction, compile-fail tests for private constructors and exhaustive operation coverage.
Exercise the real editor with sentinel resources and an instrumented sink. Rust privacy alone cannot verify adapter semantics.
See docs/redesign/contracts.md:13–17,106–118 and docs/redesign/history.md:28–31.

### Object tables and time

A wire handle is a random 128-bit nonce from the host CSPRNG. Check collisions. Never reuse within a live table.
Treat it as a selector into a host table local to this authenticated channel or store.
A row binds kind, owner, invocation, generation, object identity, revision, permitted operations, range and expiry.
Possession alone is insufficient. No caller-provided identity, pointer, OS descriptor or process ID establishes ownership.
Require a live row and all rights on every use. Consume one-shot destinations and gesture tickets atomically.
Issue a fresh attenuated row for a job. Never serialize the table or expose a duplicate-handle operation.
Use uniform errors for guessed, expired and foreign IDs. Do not leak object existence through counts or diagnostics.
Validate before each read, before delivery or resume, and at the final externally visible handoff.
Lock the relevant generation and revision checks together with that last action. A prior check is insufficient.
Track all contributing inputs on derived work. One stale source invalidates the entire proposal.
Retire pending work on scope loss. A fresh generation cannot reuse an old result by content hash alone.
See docs/redesign/SDK.md:102–112,124–135.

### Files, from choice to reopen

[WASI filesystem capabilities][wt-sec] and [preopened directories][wasi] illustrate granting selected objects.
Craft can expose less. Give the plugin bytes or a logical output slot. Keep the OS object in the host.
Treat a portal URI, security-scoped bookmark or native picker path as input to the broker only.
A [Flatpak portal][portal] grant to the editor is not an entry grant.
Only a trusted picker action or a live authorized managed-asset lease can start an import.
Reject arbitrary URI schemes, remote shares, unsafe providers, device paths, named pipes and traversal.
Require a backend that can identify a local regular object safely. Unknown provider semantics mean unsupported.
Use a dedicated bounded I/O worker. Never let parameter decoding, cache lookup or rendering perform path I/O.
On Linux open beneath a held root using [openat2][openat] with BENEATH, NO_SYMLINKS and NO_XDEV where confined.
Use nonblocking, no-follow acquisition and check the opened object's type, size, identity and link policy.
An [O_PATH][open] inspection alone does not authorize reopening an arbitrary name.
On macOS use host [sandbox access][mac-files] and component-relative no-follow opens with final identity checks.
On Windows require handle-relative resolution, reject [reparse points][reparse], alternate streams and [device names][win-names].
Prove the complete walk under rename races per OS. The macOS and Windows recipes are unverified.
Do not infer origin from containment under a folder name. A hard link can refer to a file also named elsewhere.
For folder grants refuse multiply linked files, mount changes and roots that cannot meet the constrained lookup contract.
Use broker-enumerated IDs for further folder operations. Never concatenate a guest-provided relative path.
A stalled read expires the call. Reclaim the worker separately. Do not treat nonblocking opens as a universal I/O deadline.
Copy once into a bounded immutable blob while hashing. Detect changed identity, size or revision and reject inconsistent capture.
A digest identifies the captured bytes. A coherent source revision requires a real snapshot or stable source protocol.
For sources without that guarantee describe the result as an import of captured bytes. Refuse revision-sensitive reads.
Return a typed AssetRef only after the import succeeds. Store a logical identity, digest and inert relink hint.
Bind the exact content to a render input before dispatch. Key dependent caches by that digest and authorized projection.
Same mtime and size do not establish content identity. Refresh creates a new snapshot and invalidates affected work.
On reopen, resolve an authorized managed snapshot or show Relink. Never follow a saved hint automatically.
No user file path in a parameter, preset, script, URI, saved record or cache can manufacture a handle.
For export, create a private write-only stage under a checked parent. Validate size, format and destination separately.
Default to create-new. Use a [no-replace primitive][rename] or refuse that mode on an incapable filesystem.
Permit replacement only with reviewed target semantics the backend can enforce at commit. Otherwise ask for a new name.
Serialize the final publication with cancellation. Report committed, refused or unknown for each destination.
No silent overwrite after a target swap. No claim of batch atomicity across independent destinations.
See docs/redesign/isolation.md:316–322 and docs/redesign/contracts.md:108,115.

## 6. Wasm, resource budgets and the web

### One portable interface

Use Wasmtime on desktop. Use the selected interpreter in a dedicated browser worker for the web proposal.
Keep the craft.turn/1 interface in docs/redesign/SDK.md:104–120.
Validate all modules statically. Reject imports, start functions, threads, shared memory and unexpected exports.
Accept one bounded memory32 and the negotiated feature set. Disable relaxed SIMD for portable replay.
No WASI linker, filesystem preopens, inherited environment, stdio, network functions, JS glue from packages or dynamic loaders.
Hash the actual module buffer and compile that buffer. Refuse packaged machine-code caches.
[Wasmtime deserialization][wt-module] requires trusted input. Start without a persistent machine-code cache.
Share a compiled immutable module where appropriate. Give each active entry instance its own Store and mutable memory.
Never reuse one across documents, profiles, scopes or generations. Reset stateless transforms to fresh state.
The host calls craft_abi, craft_reserve, craft_dispatch and craft_release under one budget.
Check widened offsets, lengths, alignment, overlap and current memory after each call. Reject impossible counts.
Drop every memory borrow before reentry. Copy out once. Validate the private copy before interpreting it.
A release failure invalidates the entire unpublished result. Traps destroy the instance.
A guest returns Request, Complete or Fail. There is no imported synchronous host-call trampoline.
Match Resume to exactly one parked invocation, generation and sequence ticket.
A picker releases compute slots and all document locks. Retain bounded continuation state under a finite lease.
A render or audio run cannot yield a request. Acquire all graph inputs during bounded planning.
A render plan may request another bounded round, subject to the same dependency and work limits.
Use only host-approved kernels at first. A shader language and GPU compiler require independent qualification.
See docs/redesign/isolation.md:350–400 and docs/redesign/SDK.md:112–118.

### Initial limits to measure

These are starting test profiles, **unverified for product use**. They deliberately expose an admission failure.
A large image should stream through tiles. Measure actual application workloads before fixing the profile.
One call includes queueing, helper startup, setup, every pass, validation, service work and cleanup.
User wait has its own finite lease. It cannot reset the remaining compute or I/O allowance.
Charge before growing, allocating, decompressing, copying or launching. Release only on actual reclamation.

| Resource | Proposed initial maximum | Where to enforce it |
|---|---|---|
| Install | 512 MiB transport, 1 GiB expanded, 4,096 files, 64 KiB manifest, 64 MiB module | Streaming parser, before allocation. Earlier figures from docs/redesign/isolation.md:167–180 |
| Linear memory | 256 MiB per instance, one memory | Static maximum and Store limiter |
| Tables and stack | 2 tables, 16,384 total elements, 512 KiB Wasm stack | Validator, limiter and engine config with separate host stack headroom |
| Outstanding working data | Smaller of 1 GiB and one eighth of available desktop memory | Shared reservations for linear memory, copies, stages, worker arenas and GPU estimates |
| Control | 256 KiB per message, nesting 32, 1,024 turns, one outstanding ticket per invocation | Framing and bounded decoder before allocation |
| Bulk | 64 MiB per span, 256 MiB cumulative per preview, 1 GiB per offline unit | Aggregate input and output meter including padding |
| Edits | 1,000 operations and 8 MiB per atomic draft | Plan and actual diff, reject whole batch |
| Time | 250 ms preview, 2 s interactive compute, 60 s offline unit, 5 min parked form | Independent supervisor, epoch checks and I/O cancellation |
| Concurrency | 2 active jobs per installation, 1 parked form per entry, bounded global worker count | Fair admission, backpressure and visible refusal |
| Native | 512 MiB committed memory, one process, one executing guest thread in the first Linux profile | OS limits and shared admission, see below |

The 64 MiB span can hold a 3,840 × 2,160 × 8 byte plane of 66,355,200 bytes. Tile larger formats.
Use explicit stream jobs for large exports. Bound outstanding bytes, cumulative output and total job duration too.
Limit compiler workers, module count, generated code, validation complexity and queued bytes separately.
Run compilation outside the UI. Use a resource-limited process for work that cannot be interrupted safely.
A [Store limiter][limiter] covers selected guest resources. It cannot cap all host allocations or CPU.
Use a monotonic supervisor clock and independent engine epoch tick. Begin with 5 ms ticks for interactive tests.
Set an epoch deadline before every guest entry, including cleanup. Derive it from the remaining absolute deadline.
[Epoch interruption][wt-config] bounds running guest work approximately. It is neither CPU accounting nor a hard real-time clock.
Use [fuel][wt-config] for deterministic operation budgets where justified. Meter host work separately.
Bound service calls even when they are refused. Drop late results and keep blocked work charged.
Stop new jobs under pressure. Do not spawn unlimited replacement threads for timed-out I/O.
Use smaller measured profiles for constrained systems. Report resource refusal without silently altering final output.
On repeated faults pause the entry for the session. Offer diagnostics and a user-initiated fresh run.

### Web and residual channels

Run only trusted worker bootstrap code. Parse guest bytes in [wasmi with fuel][wasmi] and no imports.
[Workers][workers] can have browser APIs. Their mere existence does not enforce the no-network rule.
Do not expose fetch, JavaScript evaluation, DOM, origin storage, credentials or arbitrary postMessage forwarding.
Keep the gate, gestures, broker and authoritative state in the trusted host. Validate all worker messages.
Transfer bounded copies or exclusive buffers. No shared memory requirement. Cap aggregate worker count.
On revoke or runaway, [terminate the worker][terminate], invalidate its channel and ignore queued stale messages.
Only offer picker snapshots and reviewed downloads where browser semantics fit. No native class, raw folders or loopback.
If a web host cannot preserve storage, isolation or publication semantics, omit those operations.
Cross-tab grant coordination, quota pressure, worker cancellation and editor-specific browser builds remain unverified.
Partition caches by binding, input projection and generation. Zero padding and recycled buffers.
Suppress hidden resource counts, raw errors, paths, high-resolution clocks and cross-entry progress signals.
Avoid using guest strings as terminal output. [Wasmtime security guidance][wt-sec] covers terminal and speculative risks.
Keep engine mitigations enabled. Do not claim constant time, cache separation at the CPU level or immunity to contention.
A plugin that needs access to secrets must use a broker. Never place credentials in its memory.
See docs/redesign/isolation.md:527–532 and STATUS.md:5–8.

## 7. Native execution

### Decision and lifecycle

Allow it for an algorithm with measured unmet performance needs or a dependency that cannot target Wasm.
Try a validated host plan first for common operations. The current measurements are limited to specific probes.
See STATUS.md:5–8 and docs/redesign/history.md:38–42. No general speedup follows from language choice.
Never require native for ordinary UI, file access, connectivity or a permission that Wasm lacks.
Offer it only after exact-byte verification, a target match, explicit native approval and platform qualification.
If the helper is unavailable, offer an independently eligible Wasm variant. Never silently change a saved execution variant.
A native-only entry remains visible and unavailable. Other entries in the same package can still work.

Use **one separate helper process per active native entry instance**.
The process owns one binding, one document scope, one instance ID and one generation.
Do not share across a package, across two instances of the same effect or across users.
Keep a prepared instance warm for a measured workload. Serialize guest entry. Bound process count before launch.
If a project exceeds admission, park inactive work or offer offline rendering. Never pool unrelated authorities.
A shared process would let one compromised entry read its peers and spoof their IPC.
A process per block would put startup on the deadline. A process per active instance amortizes it.
[Bitwig's hosting choices][bitwig] illustrate the memory versus crash-isolation trade.
[Apple's AUv3 guidance][au] uses out-of-process hosting by default and names Logic Pro as a host example.
Neither precedent proves Craft permissions or latency. Do not assume every Logic configuration runs out of process.

```text
eligible → reserved → trusted bootstrap → confined → verified library loaded → ready
ready → executing → ready
any live state → stopping → reaped → disabled | retryable | quarantined
```

The supervisor owns the process reference, channel, budget, cancellation and output staging before launch.
Verify the host-shipped helper against a build allowlist. Use a fixed install location and locked image.
No environment override, general shell, developer search path, guest-selected executable or inherited credentials.
Bootstrap with an explicit handle list, sanitized environment, private working directory and no user profile search.
Apply every mandatory OS restriction **before** loading the plugin, including [library constructors][dlopen].
Treat every later message as hostile. A self-reported “ready” only signals protocol progress.
Perform platform qualification separately with host-observed fixtures. Recheck setup results on every launch.
Bind qualification to OS build, architecture, policy, helper digest, distribution channel and relevant runtime environment.
Invalidate on a change. A probe run on a different machine or an unsandboxed developer binary is insufficient.
Require a positive control for each forbidden operation and an outside observer of the tested effect.
If launch races revoke, atomically refuse registration or capture the child in the retiring set.
On malformed IPC, crash, cancellation or deadline, invalidate the channel and kill through the owned process reference.
Reap the process. Drop every writable output and late message. Never rely on guest cleanup.
Keep last good instance state in host-owned validated checkpoints. Offer restart at a fresh generation after a crash.
Do not automatically replay file publication, account actions, edits or uncertain requests.
Allow one fresh retry of an idempotent preview. A second failure pauses this entry until user intervention.
Bypass a failed effect visibly. Use silence for a failed instrument. Preserve saved state and exact missing pins.
Block degraded final output until the user chooses an explicit alternative.
See docs/redesign/contracts.md:125–134 and docs/BUGS.md:23–32.

### No installable in-process exception

Do not ship a “trusted native” package tier, including enterprise allowlists or owner signatures.
An in-process library can touch editor memory, documents, tokens, OS resources and every other entry.
It can bypass the gate, revoke logic, audit, crash isolation and any permission claim made by the window.
Owner code needing direct access ships as reviewed application code through the normal release path.
An enterprise custom build must label such code “Built into this app · full app access”.
Keep it outside plugin discovery, approval and hot reload. Removing it requires a new app build.
A signer may be a useful provenance signal. It cannot turn process access into a limited capability.

### One SDK, two backends

Keep the same entry descriptors, capability ceilings, operation IDs, test vectors and result validation.
Generate Wasm exports or a native Rust cdylib shim from the same annotated author functions.
Build native variants explicitly. Keep feature-specific code behind the same semantic tests as portable code.
The private helper ABI is independently versioned. Never export a Rust trait object, Vec, reference or allocator.
Use [C ABI conventions][ffi] with fixed-width integers, a size-tagged descriptor and explicit ownership.
Proposed exports for a first native spike follow. Only helper-local addresses appear here.

```text
craft_native_abi_v1() → u32
craft_native_create_v1(config_ptr, config_len:u32, out_instance_ptr) → status:u32
craft_native_turn_v1(instance:u64, call_descriptor_ptr, result_descriptor_ptr) → status:u32
craft_native_destroy_v1(instance:u64) → status:u32
```

The helper owns configuration, request spans and output capacity for the duration of a call.
The plugin owns instance state and frees it internally. The handle is meaningful only in that helper.
Use repr(C) layouts with fixed offsets verified per target. Require exact version, lengths, alignment and reserved zeros.
Do not unwind across FFI. Abort the helper on fatal faults. Destruction is best effort on clean shutdown.
No direct host function pointer. Return a typed request as for Wasm. The helper serializes it over IPC.
A native library can ignore this ABI. All security checks run again on the host side of the channel.
Use the same schedule restrictions for transforms, commands, panels, observers, importers, tasks and audio.
The package layout follows docs/redesign/SDK.md:46–50,87–89,116–120.

```text
manifest.json
wasm/filter.wasm
native/x86_64-unknown-linux-gnu/filter.so
native/aarch64-apple-darwin/filter.dylib
native/x86_64-pc-windows-msvc/filter.dll
assets/curve.bin
```

Index each variant by exact triple, ABI, CPU features, minimum OS/runtime, entry IDs and member digest.
Check file type and target statically. Refuse surplus code, ambiguous variants and unreviewed dynamic dependencies.
Link third-party dependencies into the library where practical. Allow only a qualified system dependency set.
Never search the package directory for undeclared sibling libraries. Verify the full load closure.
Match the current process architecture and policy. Unsupported triples remain inert on other machines.
Check emulation and translation separately. Never infer native support from a filename.
Pin semantic variants when results may differ. A fallback must satisfy the saved contract or require explicit conversion.

### Control channel and bulk transport

Follow the [Chromium broker and target split][chromium]. IPC alone does not restrict a process.
Use [Firefox RLBox's validation principle][rlbox]. A value emerging from a sandbox remains untrusted.
Start with length-bounded copies. Add shared spans only for measured bulk traffic.
Use a private Unix socket pair on Linux, a single authenticated XPC connection on macOS and private pipes on Windows.
Create Windows endpoints in the supervisor and pass only child ends. Avoid globally discoverable names.
Bind identity to the channel created for this launch. A peer PID or guest-supplied package field is insufficient.
Use a fixed-width little-endian envelope with version, kind, call ID, generation, sequence, payload length and span count.
Reject unknown versions, duplicate completions, truncated frames, ancillary truncation and unsolicited rights.
Use bounded JSON control and fixed binary hot descriptors as in docs/redesign/SDK.md:118.
A span indexes a host allocation with offset, length, access, format, plane, stride and generation.
Check width × height × channels, strides, last row, padding, alignment, aliasing and total size with checked arithmetic.
A valid result cannot change the allocation or import an arbitrary OS object into the host.
Forbid helper-to-host descriptor transfer. Close any unexpected descriptors before reporting failure.
Never trust a completion flag to mean a malicious helper has stopped writing.

| OS | CPU transport candidate | Future GPU transport candidate |
|---|---|---|
| Linux | [memfd][memfd] passed by [SCM_RIGHTS][unix], fixed extent and verified [seals][seals] | [dma-buf][dma] FD with agreed planes, modifier and explicit completion |
| macOS | [XPC shared memory][xpcmem] created by the broker for one instance | [IOSurface Mach right][surface] and compatible [Metal texture][metal] with [shared event][sync] synchronization |
| Windows | Unnamed [file mapping][mapping] and reduced rights via [DuplicateHandle][duplicate] | [DXGI NT shared handle][dxgi] with a compatible device and bounded synchronization |

On Linux populate input, remove writable shared mappings, seal against shrinking, growth, writes and further seal changes.
Verify seals before transfer. A future-write seal alone leaves earlier writable mappings effective.
For output fix extent first. Retain the ability to add a write seal after the worker unmaps.
Require that seal and verify it before consuming a zero-copy result. Discard if the worker retains a writer.
Never trust an output mapping to be reusable as writable after that transition. Allocate a fresh one.
For reusable rings take a private snapshot per block. Write seals are irreversible.
On Windows duplicate only the minimal access into the target. Never grant a process duplication handle back.
On macOS prove the receiver's effective mapping rights. If read-only cannot be enforced, send a disposable input copy.
Never map a guest-resizable extent into a host address space. Keep immutable metadata in private host memory.
No safe Rust slice over concurrently guest-writable bytes. [Rust rules][rust-ub] require more than bounds checks.
Use a qualified OS copy primitive or independently audited fixed-size access layer into private storage.
Only interpret that private snapshot. Arbitrary or torn input must be acceptable to the validator as hostile bytes.
Until that access layer is proved, keep copy IPC. A one-way bulk transfer may be zero-copy while publication still copies.
Sanitize sample values and reject malformed metadata. Clear padding before any exposure to another principal.

Do not give native v1 a device handle, arbitrary shader, queue, command buffer, driver ioctl or shared editor surface.
Use host-executed plans for GPU acceleration. Charge dispatches, intermediate surfaces and outstanding work.
For a future GPU pilot allocate a private exportable texture per job. Expose no unrelated suballocations.
Verify device, dimensions, format, usage, plane layout, lifetime, ownership and fence generation on both sides.
Bound waits away from UI and audio. Discard on timeout, lost device, revoke or stale synchronization.
Copy into a host-owned result after producer access is conclusively retired or use a verified immutable handoff.
A fence establishes ordering under its contract. It does not revoke the producer's right to submit more writes.
Test an omitted signal, stale fence, late write and device loss. Any unsafe reuse closes the GPU offer.
Shared-texture interoperability, sandbox device reachability and driver fault containment are unverified on all targets.

## 8. Native containment by operating system

These are Rust implementation plans using documented OS primitives. None is a qualified Craft sandbox.
The archived helper only selected Linux and macOS native execution. K/crates/plugin-helper/src/lib.rs:3–25.
It applied the sandbox before Guest::load. Retain that order. K/crates/plugin-helper/src/native.rs:126–146.
The rest of this section sets conservative acceptance criteria, including cases where the platform may never qualify.

### Linux first

The archive required Landlock v3, allowed broad library roots, warned on namespace failure and filtered listed calls.
See K/crates/plugin-helper/src/sandbox/linux.rs:9–48,118–122.
Use a Rust bootstrap with a narrow libc layer, Landlock bindings and a reviewed per-architecture BPF allowlist.
Start single-threaded from a long-lived spawner. Own a [pidfd][pidfd] for signalling and reaping.
Place the trusted bootstrap in a dedicated delegated [cgroup v2][cgroups] before releasing its start barrier.
Set memory.max, memory.swap.max, pids.max and cpu.max. Do not give the target delegation rights.
Require effective controllers for this first profile. Without delegation mark native unavailable, including restricted packaging environments.
Set [rlimits][rlimits] for address space, file descriptors, file size and zero core size as secondary limits.
Keep virtual address limits distinct from committed memory. Measure loader and mapping headroom.
Create private [user][userns], [mount][mountns] and [network][netns] namespaces before any guest code.
Map only the needed identity. Deny supplemental group changes. Bring up no network interfaces.
Make mounts private. Build a minimal read-only filesystem with the exact verified library and qualified loader dependencies.
Use a private immutable image or read-only bind of a sealed verified object in that tree. Verify loaded bytes.
[Switch roots][pivot] and detach the old tree. No home, host temporary folder, device nodes, sysfs or host procfs.
Never rely on a path to a descriptor under a broadly exposed procfs. The minimal loader setup needs a real spike.
Drop namespace capabilities and privileged handles. [Close unrelated descriptors][close] including standard streams.
Set [no_new_privs][nnp]. Set [parent-death SIGKILL][pdeath] after credential changes and check the parent again.
The creating thread's lifetime matters. Do not permit a guest to reset the parent-death policy.
Apply [Landlock][land] with required filesystem rights handled and read access limited to the minimal runtime.
Require ABI 6 or a separately reviewed newer ABI for this first profile. Include TCP restrictions and IPC scoping.
Do not depend on Landlock to remove [previously opened rights][landman] or cover all metadata and socket operations.
No writable plugin directory. Persistent data flows only through the same quota broker as Wasm.
Install [seccomp-BPF][seccomp] before loading. Check architecture and syscall ABI. Default to process termination.
Allow only measured loader reads in the confined root, bounded IPC descriptors, memory, synchronization and exit operations.
Filter scalar arguments where meaningful. Path contents and pointer structures require other boundaries.
No new sockets, process or thread creation, exec, tracing, cross-process memory, namespace changes or broad device control.
Do not admit alternate asynchronous I/O interfaces, privilege changes, scheduling controls or generic process signalling.
Use one guest thread initially. The host schedules parallel instances. A later thread profile needs independent qualification.
Deliver fixed shared arenas before confinement or constrain subsequent descriptor receipt to the private channel.
Keep arbitrary outbound descriptor sending unavailable. No raw GPU node. Check failure of device access.
Kill through [the pidfd][pidkill] on revoke. Verify exit and an empty cgroup before releasing reservations.
The app cannot promise an immediate exit from every kernel wait. A stuck target remains visibly retiring.
Prove an ordinary Rust cdylib loads and runs under the final filter, including startup callbacks and error paths.
Prove a constructor cannot touch a fixture outside the root, reach a listener, spawn a child or modify its supervisor.
Validate blocked namespaces and missing controllers produce Unavailable. No best-effort confinement profile.

### macOS

The archive launched sandbox-exec and also polled for parent exit inside the helper.
See K/crates/plugin-host/src/runtime/helper.rs:226–236 and K/crates/plugin-helper/src/native.rs:83–123.
[Apple engineering guidance][sbpl] describes deprecated sandbox interfaces and unsupported third-party profile language.
Reject sandbox_init and sandbox-exec profiles as a production dependency.
Evaluate a signed embedded [XPC service][xpc] with its own [App Sandbox][app-sandbox] entitlements.
Use Rust bindings to the XPC and Security frameworks. Verify peer code identity and bind one connection to one instance.
Do not inherit the app's entitlements. Omit network, app groups, user-selected files, device and keychain sharing.
Do not pass a document URL, security-scoped bookmark or extension token to the service.
A service identity may have its own persistent container and OS access. Treat both as possible channels between instances.
[Service lifecycle][xpc-archive] is managed by the system. Never assume each connection yields a fresh process.
Require an independently disposable process and storage boundary per binding. Serial connections alone do not clear a container.
Test forced app exit, hung service, residual files, keychain reachability, service reuse, sibling connections and OS brokers.
If the service cannot meet those properties, leave package-native execution unavailable.
Keep Hardened Runtime and normal library validation on the editor.
[Library validation][library] normally limits loadable code to Apple or the same signing team under that policy.
First test a same-team signed probe. Treat third-party library loading as a separate signing decision.
If disabling validation becomes necessary, review the exception for the isolated helper only. Never inherit it in the editor.
Require the verified target, signature policy and [notarization checks][notary] for the distributed configuration.
Do not strip quarantine or instruct users to weaken Gatekeeper. Notarization does not grant document access.
App Sandbox alone has no demonstrated Craft guarantee of zero GPU access, hard resource bounds or hostile-worker reaping.
Require external observations of network, device, file, IPC and memory outcomes under the shipped signature.
Test both development and distributed builds. A development success cannot qualify the distributed app.
**Recommendation remains Wasm-only on macOS until these gaps close.** No signing work is implied.

### Windows

Use Rust Windows bindings and a host-owned launcher. Prefer a fresh [less privileged AppContainer][lpac] for each instance.
[Regular AppContainer][appcontainer] grants a different baseline. Do not silently substitute it for a failed LPAC launch.
Create a unique temporary profile and SID. Grant read/execute only to the verified helper and minimal library tree.
Grant no network, broad filesystem, registry, COM, device or enterprise credentials capabilities.
Use [SECURITY_CAPABILITIES and the ALL_APPLICATION_PACKAGES opt-out][lpac-launch] at process creation.
Use STARTUPINFOEX with an explicit [handle list, job list and mitigation attributes][attrs]. Start suspended.
Verify the token, expected SID, capability set, job membership and applied policies before resuming.
A [restricted token][tokens] can remove privileges and narrow SIDs. It alone does not establish the LPAC contract.
Use one non-inheritable [job][jobs] with [kill-on-close and active process limit one][job-basic]. Forbid breakaway.
Hold the sole controlling handle outside the target. Bound [process and job memory][job-memory] and [CPU rate][job-cpu].
Job process limits do not prove a thread or disk quota. Require an externally bounded resource profile.
Test writes to profile storage and registry. No shared writable location across helpers or future instances.
Apply child-process restrictions, DEP, ASLR, compatible control-flow protections and Win32k lockdown for compute.
Test [dynamic-code prohibition][dynamic] with the real Rust library. Do not require a JIT.
[Microsoft-only binary policy][binary] is not a custom allowlist for Craft DLLs. Do not claim an arbitrary plugin exception.
Use a verified private image tree, restrictive ACLs, constrained DLL search and locked bytes through load.
Refuse unexpected dependencies, writable search paths, wrong target images and unexpected inherited handles.
No GPU surface in the initial protocol. Test effective access to graphics, device APIs, desktop and shared resources.
Check network outcomes including [loopback exemptions][win-loop]. Test with both allowed and denied control listeners.
On revoke terminate the job, observe process exit and close mappings. Delete the disposable profile only after cleanup.
Test abrupt broker death and startup failure. No surviving child, accessible credentials or retained writable store.
LPAC launch compatibility, residual OS brokers, disk bounds and effective device isolation remain unverified.
A platform that can isolate crashes but cannot uphold zero network and resource isolation stays unavailable.

## 9. Real-time audio

Use a prepared out-of-process producer. The host device callback never waits for a guest or a process wakeup.
Validate the graph, sample rate, channel layout, block size, maximum event count and latency before playback.
Preallocate and pre-touch fixed rings. Prepare helper code, DSP state, buffers and bypass before attaching.
No allocation, lock acquisition, IPC round trip, picker, service turn, logging or file I/O on the device callback.
Use a dedicated scheduled worker. Evaluate [audio workgroups][audio] where available without granting arbitrary priority controls.
One producer and one consumer per direction. Keep authoritative indices and allocation sizes on the host.
Publish slot sequence and generation with release/acquire ordering. Treat guest counters as suggestions only.
Bound indices locally. Verify sequence, count and generation before accepting a private bounded snapshot.
Reject nonfinite samples. Apply the host's safety policy. A stale block must never appear after a seek or revoke.
A host-owned ready ring feeds the device callback. Use bounded copy transport until shared access is proved.
On a miss emit latency-matched bypass for an effect or silence for an instrument. Crossfade on recovery.
Count misses outside the callback. On persistent misses detach, reap and offer a larger block or offline processing.
Flush queued audio on discontinuity. Already played audio is irreversible. Never replay a missed block late.

Target one block of lookahead for a live effect. Additional buffering costs an integer number of blocks.
At 48,000 samples/s, 64 frames add 1.33 ms, 128 add 2.67 ms and 256 add 5.33 ms per buffered boundary.
These are arithmetic lower bounds from frames divided by sample rate. Actual latency is unmeasured.
Two 128-frame buffered boundaries add 5.33 ms before device, conversion and algorithmic delay.
Report the actual graph delay in samples. Align dry and parallel paths. Do not offer zero-latency live monitoring.
One-block operation requires dispatch, guest work, snapshot and scheduling jitter to fit inside one block.
Measure missed deadlines, p99.9 and maximum worker time, end-to-end loopback delay and recovery discontinuities.
Use actual interfaces under idle and loaded CPU, multiple instances, 44.1/48/96 kHz and 64/128/256-frame blocks.
Record OS, CPU, device, driver, build, graph, duration, ring depth and miss count. Repeat after suspend and seek.
An unqualified configuration offers offline processing only. Publish no near-native or latency guarantee from this model.
See docs/redesign/SDK.md:112–120 and docs/redesign/contracts.md:130–132.

## 10. Network and local services

### Ship decision

**No guest network in v1.** The owner rule is RULES.md:46. This includes loopback and local IPC services.
Leave both families out of the executable v1 offer. Unknown mandatory requests fail closed.
A supported optional future operation may remain unavailable. It must not cause a network probe or sign-in.
An editor-owned package download, if offered, has its own user gesture and no guest-controlled URL or callback.
No plugin telemetry, remote resources, linked image fetches, URL-open command, mail send or implicit service discovery.
Require local proofing, local models, reviewed file import or a typed handoff until the owner changes that rule.
See docs/redesign/SDK.md:133 and docs/redesign/isolation.md:224–240.

### Future opt-in design, contingent on owner approval

Start with one reviewed connector contract per service operation. Keep sockets out of both execution classes.
The host owns routes, schemas, methods, authentication, account selection and response parsing.
A manifest references the service contract, exact origin, operation and maximum payload category.
A third-party host requires an explicit reviewed descriptor. No wildcard domains, arbitrary path templates or URL strings.
Generate the permission sentence and runtime validation from the same descriptor version.
Changing origin, route, audience, account, payload scope or accepted operation invalidates the decision.
Display canonical hostname, account, action, data category, approximate size and session duration before sending.
Example “Send these 84 selected words to proof.example once”. Offer Cancel and local-only behavior.
Allow a session grant only for a named document, bounded operation and visible stop control.
Keep manual, per-action consent for personal mail, writes and potentially billable requests.
No send triggered by an unsupervised hook, document open, render, clipboard change or background observer.
An editor-hosted live session may send successive approved visible changes only with explicit continuous disclosure.

Use host-selected field projection when promising “selected text only”.
The host serializes the selected snapshot itself, excluding hidden text, IDs, filenames and unrelated context.
Bind a separate connector entry to this request. Never reuse a store that saw a wider selection or another account.
An isolated connector gets only that projection and typed replies. No persistent arbitrary state or other reads.
If the plugin controls arbitrary request bytes, it may encode anything it has seen.
Label that broader permission honestly or withhold it. A JSON schema alone cannot constrain information flow.
Treat queries, headers, path segments, lengths, timing and account selection as potential output channels.
Do not let an entry with broad reads make a sequence of allegedly data-free lookups without disclosure.

### Desktop transport

Use one dedicated broker client without ambient cookies, client certificates, integrated authentication or inherited proxies.
Fix HTTPS, port, method and route. Normalize the exact ASCII host once. Refuse userinfo, fragments and ambiguous encodings.
Validate all DNS results and the peer used for the actual connection. Pin the vetted address for this connection.
Fail closed on mixed answers, rebinding, local names, mapped private addresses or any unreviewed address family.
Check [IPv4][ipv4] and [IPv6][ipv6] special-use ranges. Exclude internal routes, local interfaces and metadata endpoints.
Apply the same policy to IPv6 transition mechanisms and configured translation networks. Refuse unresolved routing ambiguity.
Verify TLS name and chain for the original host. Disable redirects, alternate services and cross-origin connection reuse.
No CONNECT, raw headers, tunnels, WebSockets, automatic retries or arbitrary response-driven secondary requests.
Use reviewed enterprise egress only when it enforces the same destination contract. Otherwise report unavailable.
The [OWASP destination validation guidance][ssrf] supports allowlists and refusing redirect-based changes.
Host allowlisting constrains the immediate recipient. It cannot guarantee what that recipient forwards or stores.
Start with two in flight, ten per minute, 256 KiB outbound, 2 MiB decoded response and 15 s per exchange.
Apply aggregate installation and per-account limits, including failures, streaming chunks and decompression.
These trial limits fit small text requests. Large media and model streaming need separately reviewed profiles.
Validate typed responses as untrusted data. Never render active markup, follow links or treat returned instructions as approval.
Show active recipient and bytes sent. Recheck the grant immediately before each handoff and delivery.
Offline means no DNS lookup, automatic queue, delayed retry or silent switch of account or endpoint.
On cancellation after send report possible remote receipt. Require reconciliation for an uncertain write.
Use idempotency keys only when the service contract supports them. Never retry a billable operation blindly.

### Local service

A [citation application][zotero] documents a local API at localhost port 23119. This motivates a distinct grant.
Permit only a host-defined protocol, exact numeric loopback address, fixed port, method and route.
No local network ranges, port scanning, multicast discovery, arbitrary Unix sockets or named-pipe paths.
Prefer authenticated pairing or an OS-authenticated endpoint with verified peer identity.
Loopback alone cannot establish which process answered. Never send cloud credentials to that endpoint.
For an unauthenticated connector offer only a deliberately selected low-risk read with visible query disclosure.
Do not promise the named application is verified. If identity matters, require pairing or use a file handoff.
Treat local responses as hostile. Tell the user the local service may itself sync or contact other systems.
Prohibit operations that drive arbitrary browser navigation, process launches or unrestricted file reads through the service.
A service grant never conveys general web access, and a web grant never includes a local port.

### Accounts, secrets and web

Use [native-app OAuth guidance][oauth-native] and [current OAuth security practice][oauth-bcp].
The host opens the external browser for an approved provider with authorization code and PKCE S256.
Bind state, issuer, client, exact redirect, account and pending operation. Reject mismatches and replay.
Use a short-lived private callback listener only for that flow where applicable. Never expose it to a plugin.
Keep narrow scopes and audience. No packaged client secret. Do not accept guest-supplied token endpoints.
Store refresh credentials in [Keychain][keychain], user-scoped [DPAPI][dpapi] protected storage or [Secret Service][secret].
A locked or missing vault means prompt through the host or remain disconnected. Never fall back to plaintext.
Partition by local profile, app, installation, entry, approved digest, service and account.
The broker injects credentials only into fixed requests. Do not expose headers, raw responses or token-bearing errors.
Prohibit arbitrary echo endpoints. Project replies onto reviewed fields. Never log secrets or send them to analytics.
Disconnect retires local handles, deletes stored credentials and attempts provider revocation if authorized and online.
Report local removal and provider revocation separately. A previously issued remote token may still exist.
On the web [Fetch and CORS][fetch] do not provide a Craft grant or desktop peer-address controls.
Keep arbitrary network and loopback unavailable. A later first-party relay would be an additional disclosed recipient.
Require explicit consent, equivalent egress rules, account separation and privacy review before offering such a relay.

## 11. Identity, storage and interaction

### Local trust without a marketplace

Use the one content digest specified in docs/redesign/SDK.md:87–89. Do not invent another package identity.
Use SHA-256 over the domain separator, record count and sorted regular-member records, including the manifest.
Each record covers the length-prefixed canonical path, file size and SHA-256 of the member bytes.
The independent transport digest names the ZIP bytes. A repack can change transport identity without changing content.
Apply strict framing, collision, symlink, path, expansion and duplicate-key checks before storing anything executable.
Reject unknown executable members and mismatched target indexes. Stage privately. Publish immutable content atomically.
Load from the same verified bytes or an immutable lease. A digest checked before a later path reopen is insufficient.
Use a separate random installation ID. Two unrelated installations with the same claimed author ID never share rights.
See docs/redesign/isolation.md:134–205 and docs/redesign/contracts.md:116–118.

Allow unsigned local Wasm. Label “Unsigned · author unknown”. Show the local source and full digest.
Optionally accept a detached [Ed25519][ed] signature over a versioned domain and the raw content digest.
Keep it outside the hashed member set. A detached file is optional. The package remains independently installable.
If a signature is supplied but invalid, reject the signed import. Never silently downgrade it to unsigned.
A valid unknown key means “Signed by an unrecognized key”. It does not verify a real-world identity.
Let a user compare a fingerprint out of band and pin that key locally for updates to an installation.
A missing or changed pinned key blocks continuity. Require explicit re-establishment or a separate installation.
Display signer continuity independently from permissions, OS signatures and target qualification.
A new digest starts disabled, even if the signer matches and rights shrink. Show added, removed and broadened rights.
Keep releases side by side. Retain immutable leases for current work. Recheck revocations before publication.
Never migrate saved instances automatically. Offer a preview, explicit rebind and undoable conversion.
An approved rollback still requires current policy, an exact pin and user selection. No implicit “latest”.
Development mode uses a visible isolated profile, immutable builds, the same budgets and the same consent path.
No hot-reload inheritance, helper overrides or test approvals in production. Fixture grants exist only in disposable hosts.
See docs/redesign/SDK.md:100,139–143 and docs/redesign/contracts.md:130–134.

### Storage and privacy

Start with 16 MiB and 1,024 keys per entry under a 64 MiB installation cap per app profile.
Bound each value to 1 MiB. Charge keys, values, pending writes and transactional replacements before allocation.
Serialize quota reservation across writers. Release failed reservations. A failed update preserves the last complete value.
Offer an independently bounded evictable cache only for qualified workflows. No guest-accessible shared cache.
Key persistent data by the full binding and approved retention scope. No implicit cross-app or cross-class sharing.
Keep preferences typed and host-owned where possible. A pure transform cannot inspect arbitrary private settings.
A content-reading invocation cannot store arbitrary bytes under a broader persistent scope.
Partition retained derived data by input authority and generation. Erase or render it inaccessible on withdrawal.
Prefer fresh sessions over attempting to classify arbitrary stored text as harmless preferences.
A new digest may import selected declared preferences only through a reviewed, schema-validated copy.
Document metadata travels with the document. Label it accordingly. Exclude grants, credentials and host-reserved fields.
Distinguish Disable, Clear private data and Uninstall. Disable revokes active access. Clear deletes stored entry data.
Uninstall removes grants, credentials and private data for the selected installation after jobs retire.
Keep immutable shared package content only while another installation or active lease needs it.
Preserve inert document records. Disclose that backups, synced files and prior exports may retain content.
No guest telemetry. No automatic upload of logs, project names, payloads, crash memory or plugin identifiers.
Offer a user-previewed, redacted diagnostic export. Keep audit history host-only and independently clearable.
Design basis follows docs/redesign/contracts.md:116–118,125–134.

### No delegated authority

No direct guest-to-guest calls, shared mutable storage, addressable service registry or executable dependencies in v1.
Bundle code dependencies at author build time. They share the entry's ceiling and content identity.
Allow immutable data dependencies only through validated schemas and exact hashes. Missing data never causes a fetch.
A host graph may feed a typed, validated output into another independently approved transform.
The graph owns routing and limits. Neither guest selects the next principal or passes a ticket.
Cross-app transfer requires an explicit recipient, bounded portable data and a fresh destination-side import.
Strip pointers, URLs with authority, hidden fields, paths, credentials, executable content, callbacks and live object IDs.
Validate destination semantics and remap identifiers. Acknowledge only the reviewed outcome.
Do not let a low-rights tool trigger a high-rights exporter, macro, automation hook or network request.
Tag plugin-originated events. Suppress recursive privileged actions and enforce graph depth and total work.
A new user gesture can start a distinct reviewed action. A plugin-generated event never counts as that gesture.
This blocks delegation through the kit. It cannot stop collusion through an output the user intentionally shares.
See docs/redesign/contracts.md:136–143 and docs/redesign/SDK.md:87,102.

## 12. Forty negative relations for CI

Run the same numbered set on Linux, macOS, Windows and every supported browser through real adapters.
Use only private synthetic resources, test listeners, fake accounts and the team's own fixtures.
For each denial, prove a matched allowed control actually succeeds. Observe sink state outside the guest.
Drive budgets and races with injected clocks, epochs, barriers and fault injection. Never infer denial from a sleep.
For an absent feature, assert Unavailable before launch or side effect. Record its containment tests as unproved.
An advertised native target must pass the real OS cases with the packaged helper. A forced-off build does not qualify.
Run future connector cases with a fake transport and a separate v1 check for zero transport calls.
See RULES.md:46–48, docs/redesign/isolation.md:610–714 and docs/redesign/pair/queue.md:18–20,33–44.

01. Traversal, alias collision, symlink, duplicate key or inflated archive → reject the entire stage and leave the prior install intact.
02. Member changes between inspection and activation → digest mismatch and no entry code executed.
03. Same claimed package ID with a new installation, digest or signer substitution → no prior grant or private data inherited.
04. Allow from a stale sheet, synthetic panel event or replayed gesture → no decision or picker action recorded as approved.
05. Sibling entry, different app, profile or execution class presents a valid grant → no access outside the original binding.
06. Development reload, headless call or unreadable approval store → no automatic grants and no unattended prompt.
07. Empty-grant transform requests a service, extra layer or undeclared time range → refusal before any additional input delivery.
08. Import, start section, shared memory or wrong export signature in a Wasm member → reject before instantiation.
09. Forged, foreign, expired or recycled handle presented to the correct operation → uniform refusal and no existence disclosure.
10. Duplicate, out-of-order or post-cancel Resume ticket → no second delivery and no surviving continuation.
11. Guest loop across passes or cleanup exhausts the shared deadline → trap, discard output and free the execution slot.
12. Memory, table, stack or aggregate reservation exceeds its cap → bounded failure without invalidating an unrelated entry.
13. Overflowed span, alias, excessive reply, deep control record or turn flood → reject before unsafe copy or unbounded allocation.
14. Write-only entry asks for old values, hidden counts or undo content → no read or diagnostic disclosure.
15. Nested preset, default argument or batch adds an unauthorized effect → entire draft refused and no external action.
16. Observer presses Accept, watches outside its filter or uses a stale finding → no edit, unrelated event or history record.
17. Parameter edit, saved project or preset contains a file path instead of an asset lease → zero filesystem opens from render.
18. Picker returns a FIFO, device, remote share or special stream → no admitted snapshot and no blocked renderer.
19. Folder lookup crosses a link, reparse point, mount or swapped parent → no bytes outside the approved root.
20. Changed file retains size and timestamp → refresh cannot reuse the old digest for changed bytes.
21. Input handle used for output, or destination replaced after review → no unauthorized overwrite.
22. Revocation races a stalled read, picker reply or worker callback → no late delivery and no new work on that generation.
23. Adapter supplies malformed receipt or mutates outside a checked target → rollback with document, selection and history intact.
24. Revoke races commit or cache insertion → only a prior complete commit survives and no retired cache result becomes visible.
25. Selection changes with pending panel pixels, accessibility nodes or drag capture → no old content, capture or action remains.
26. Clipboard or device action lacks a fresh matching gesture or OS permission → zero reads, writes or stream starts.
27. Background trigger after project close, or job attempts a new prompt → no resumed access or modal interruption.
28. Concurrent storage writes exceed quota or target another entry → no partial overwrite and no cross-entry read.
29. Handoff carries a live handle or triggers a privileged sibling → receiver gets no authority and no implicit operation executes.
30. Service request in v1, offline mode or an unapproved browser → zero DNS, socket, relay or deferred send attempts.
31. Future request changes origin, redirects, resolves privately or rebinds → no connection to the prohibited peer.
32. Future request changes approved projection, exceeds transfer limits or replays account state → no excess data or credential exposure.
33. Local service changes port, identity or route, or receives a cloud token request → no unauthorized exchange.
34. Helper replaced, mandatory confinement fails or launch races revoke → no unconfined constructor, live revoked child or published result.
35. Native constructor attempts fixture file, credential, sibling storage or inherited handle access → no unauthorized bytes or mutation.
36. Native guest attempts external network, loopback, OS IPC, device or raw GPU access → no unauthorized connection or device effect.
37. Guest attempts child creation, host process access or resource exhaustion → no child, parent mutation or uncontrolled resource growth.
38. Helper resizes a span, retains a writer, sends a descriptor or reuses a stale fence → no host fault or mutable published result.
39. Helper crashes, hangs or outlives an abruptly terminated broker → private output discarded and process exit externally confirmed.
40. Audio worker misses a deadline, submits invalid samples or returns a pre-seek block → bounded bypass or silence without waiting.

Do not infer complete isolation from forty passing examples. Add generated scope subsets, malformed inputs and interleavings.
Keep a positive end-to-end record for install, approval, effect, undo, revoke and reopen in both video hosts.
Repeat the selection and proposal cases in both text hosts. Record platform, package, helper and policy digests.
No CI relation, app proof, native spike or latency experiment above was executed for this design.

## Public sources

Source links appear at the claims they support. Some Apple API pages were available only as indexed descriptions.
The platform recipes combine documented primitives. Integration assumptions require the operating-system tests above.

[android]: https://developer.android.com/training/permissions/requesting
[app-sandbox]: https://developer.apple.com/documentation/security/app-sandbox
[appcontainer]: https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation
[apple-ux]: https://developer.apple.com/videos/play/wwdc2024/10123/
[attrs]: https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute
[au]: https://developer.apple.com/documentation/avfaudio/creating-custom-audio-effects
[audio]: https://developer.apple.com/documentation/audiotoolbox/understanding-audio-workgroups?changes=_9
[binary]: https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-process_mitigation_binary_signature_policy
[bitwig]: https://www.bitwig.com/userguide/latest/vst_plug-in_handling_and_options/
[cao]: https://www.usenix.org/conference/usenixsecurity21/presentation/cao-weicheng
[cgroups]: https://docs.kernel.org/admin-guide/cgroup-v2.html
[chrome]: https://developer.chrome.com/docs/extensions/develop/concepts/declare-permissions
[chromium]: https://chromium.googlesource.com/chromium/src/%2B/222c6d912428fb3be83c2982899bf7989e176a02/docs/design/sandbox.md
[close]: https://man7.org/linux/man-pages/man2/close_range.2.html
[deno]: https://docs.deno.com/runtime/fundamentals/security/
[dlopen]: https://man7.org/linux/man-pages/man3/dlopen.3.html
[dma]: https://docs.kernel.org/driver-api/dma-buf.html
[dpapi]: https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata
[duplicate]: https://learn.microsoft.com/en-us/windows/win32/api/handleapi/nf-handleapi-duplicatehandle
[dxgi]: https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_2/nf-dxgi1_2-idxgiresource1-createsharedhandle
[dynamic]: https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-process_mitigation_dynamic_code_policy
[ed]: https://www.rfc-editor.org/rfc/rfc8032.html
[fetch]: https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API/Using_Fetch
[ffi]: https://doc.rust-lang.org/nomicon/ffi.html
[ios-study]: https://people.eecs.berkeley.edu/~daw/papers/perm-chi14.pdf
[ipv4]: https://www.iana.org/assignments/iana-ipv4-special-registry/iana-ipv4-special-registry.xhtml
[ipv6]: https://www.iana.org/assignments/iana-ipv6-special-registry/iana-ipv6-special-registry.xhtml
[job-basic]: https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_limit_information
[job-cpu]: https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_cpu_rate_control_information
[job-memory]: https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_extended_limit_information
[jobs]: https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects
[keychain]: https://developer.apple.com/documentation/security/keychain-services
[land]: https://docs.kernel.org/userspace-api/landlock.html
[landman]: https://man7.org/linux/man-pages/man7/landlock.7.html
[library]: https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.cs.disable-library-validation
[limiter]: https://docs.wasmtime.dev/api/wasmtime/trait.ResourceLimiter.html
[lpac]: https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-for-legacy-applications-
[lpac-launch]: https://learn.microsoft.com/en-us/windows/win32/secauthz/implementing-an-appcontainer
[mac-files]: https://developer.apple.com/documentation/security/accessing-files-from-the-macos-app-sandbox
[mapping]: https://learn.microsoft.com/en-us/windows/win32/memory/sharing-files-and-memory
[memfd]: https://man7.org/linux/man-pages/man2/memfd_create.2.html
[metal]: https://developer.apple.com/documentation/metal/mtldevice/maketexture%28descriptor%3Aiosurface%3Aplane%3A%29?changes=_9
[mountns]: https://man7.org/linux/man-pages/man7/mount_namespaces.7.html
[netns]: https://man7.org/linux/man-pages/man7/network_namespaces.7.html
[nnp]: https://man7.org/linux/man-pages/man2/PR_SET_NO_NEW_PRIVS.2const.html
[notary]: https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution
[oauth-bcp]: https://www.rfc-editor.org/rfc/rfc9700.html
[oauth-native]: https://www.rfc-editor.org/rfc/rfc8252.html
[open]: https://man7.org/linux/man-pages/man2/open.2.html
[openat]: https://man7.org/linux/man-pages/man2/openat2.2.html
[pdeath]: https://man7.org/linux/man-pages/man2/PR_SET_PDEATHSIG.2const.html
[pidfd]: https://man7.org/linux/man-pages/man2/pidfd_open.2.html
[pidkill]: https://man7.org/linux/man-pages/man2/pidfd_send_signal.2.html
[pivot]: https://man7.org/linux/man-pages/man2/pivot_root.2.html
[portal]: https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.FileChooser.html
[rename]: https://man7.org/linux/man-pages/man2/rename.2.html
[reparse]: https://learn.microsoft.com/en-us/windows/win32/fileio/reparse-points
[rlbox]: https://hacks.mozilla.org/2021/12/webassembly-and-back-again-fine-grained-sandboxing-in-firefox-95/
[rlimits]: https://man7.org/linux/man-pages/man2/getrlimit.2.html
[rust-ub]: https://doc.rust-lang.org/reference/behavior-considered-undefined.html
[sbpl]: https://developer.apple.com/forums/thread/777509
[seals]: https://man7.org/linux/man-pages/man2/F_ADD_SEALS.2const.html
[seccomp]: https://docs.kernel.org/userspace-api/seccomp_filter.html
[secret]: https://specifications.freedesktop.org/secret-service-spec/latest/
[ssrf]: https://cheatsheetseries.owasp.org/cheatsheets/Server_Side_Request_Forgery_Prevention_Cheat_Sheet.html
[surface]: https://developer.apple.com/documentation/iosurface/iosurfacecreatemachport%28_%3A%29?language=objc
[sync]: https://developer.apple.com/documentation/metal/mtlsharedevent
[terminate]: https://developer.mozilla.org/en-US/docs/Web/API/Worker/terminate
[tokens]: https://learn.microsoft.com/en-us/windows/win32/secauthz/restricted-tokens
[unix]: https://man7.org/linux/man-pages/man7/unix.7.html
[userns]: https://man7.org/linux/man-pages/man7/user_namespaces.7.html
[wasi]: https://docs.wasmtime.dev/api/wasmtime_wasi/struct.WasiCtxBuilder.html
[wasmi]: https://docs.rs/wasmi/latest/wasmi/struct.Config.html
[win-loop]: https://learn.microsoft.com/en-us/windows/security/operating-system-security/network-security/windows-firewall/troubleshooting-uwp-firewall
[win-names]: https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file
[workers]: https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Using_web_workers
[wt-config]: https://docs.wasmtime.dev/api/wasmtime/struct.Config.html
[wt-module]: https://docs.wasmtime.dev/api/wasmtime/struct.Module.html
[wt-sec]: https://docs.wasmtime.dev/security.html
[xpc]: https://developer.apple.com/documentation/xpc
[xpc-archive]: https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPSystemStartup/Chapters/CreatingXPCServices.html
[xpcmem]: https://developer.apple.com/documentation/xpc/xpc_shmem_create%28_%3A_%3A%29
[zotero]: https://www.zotero.org/support/dev/web_api/v3/local_api
