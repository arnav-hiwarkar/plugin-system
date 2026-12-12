# Permissions, consent and enforcement

API 4 specification. Nothing specified in this chapter is built yet.

Revision 2 · 12 December 2026 · Applies D1, D15, D26, D31, D40, D45, D47, D48, D51, D56–D65, D67–D69, D72,
D75–D80, D82, D85, D86, D88, D92, D97 and D99 where they govern permissions and admission.

This chapter follows sections 3, 4, 6 and 8 of the [spine](00-spine.md).
The inputs are the [isolation study](research/isolation-native.md), the [kit audit](research/kit-audit.md)
and the [EffectCraft adapter audit](research/effectcraft-audit.md). Archived behavior refers to
`archive/pre-redesign-20261212` in the corresponding repository.

## 1. The model in one page

A package is installed off. An **entry** is one thing the package contributes. A **binding**
matches that entry to a slot in an app. The user turns on each entry in the Plugins window.
An entry asks for permissions by family, with a scope that says what it can touch and how.
A **grant** records the user's choice. The **gate** applies that choice to the actual operation.
An entry sees only data that the kind supplies as input or the gate admits for that operation.

| User decision | What the grant covers |
|---|---|
| Turn on an entry | Approved standing permissions in this app and profile, within the displayed scopes. |
| Pick a file or folder | The selected objects, direction and duration shown in that picker. |
| Save a location | A picked folder and the approved actions for this package and app profile. |
| Send or receive a transfer | One reviewed typed value, between the named apps. |
| Replace a panel | The exact replaceable panel the user chooses. |
| Revoke access | Close that access and stop work that used it. Other entries retain their decisions. |

The durable grant key is `(package digest, entry id, app id, profile id)`. The grant belongs to the
local installation. Its scope records the execution variant where relevant. Every invocation uses
the exact digest, entry, app, profile and current decision generation. An install with a matching
name, another entry in the same digest, another app and another profile each start from their own
decisions. The decision includes the maximum approved scope. The host offer, kind, phase, current
document and resource lifetime narrow what can happen now. A grant for one family conveys only
that family's operations. The later-phase broker grants in §9 have their own package scope.

The families are `document.read`, `document.propose`, `document.edit`, `media.read`, `files`,
`clipboard`, `network`, `local-service`, `devices`, `transfer`, `background`, `ui.replace`
and `native`. **None** is an empty permission list. Scope details live beneath these rows in the
window. A kind can offer narrower features, such as a provider that reads text and returns findings.

With no consent families, an entry can compute on the input the host hands it, draw its own UI,
read its verified package resources and use its private settings and scoped store. It receives the
parameters and the input events its slot defines. A Processor has no host calls. It receives
bounded inputs during dispatch, including any eligible settings expressed as evaluated
parameters. An entry has no ambient access to the document, unrelated inputs, screen, files,
clipboard, devices or services. The switch itself enables an entry with no consent families. The Plugins window
shows any declared own-placement access in plain words (§2).

- **Glow.** A `raster.effect@1` reads the layer tiles and halo in its bound input and returns pixels.
  The host can run its blur and composite plan in EffectCraft or FilmCraft from the same package.
  The Permissions page says “Uses only the input and controls you give it.”
- **Grammar checker.** A `text.checker@1` declares selection-scope `document.read` for selected text
  and `document.propose` for findings and suggested fixes. Enable approves both in WordCraft.
  The app shows each fix against the exact source revision and commits only a fix the user accepts.
  The same package needs its own decision in DesignCraft. It works offline.
- **Batch exporter.** A Job declares `document.read` for export metadata, `media.read` for the
  selected clips, and `files` for a write batch. The user picks the destination and reviews the batch.
  The app shows receipts for items already published in `Publish::PerItem` mode. A sibling glow can use none
  of these grants. A job the user starts can finish with its panel closed under that invocation's
  lifetime. `background` is for scheduling new calls without UI.

Treat the package, project, wire messages, remote replies and native helper as untrusted.
The shipped app, adapter, kit, engine, trusted UI, brokers and platform enforce this contract.
The API prevents accidental bypass through the adapter integration. A compromised app already
has the app's own authority. Signed packages and allowed output both carry third-party risk.

## 2. Permission reference

The table gives the English UI text. Bracketed values come from the host's validated scope.
Select one sentence per allowed action and scope. List each distinct destination, panel or
device class. The window localizes host sentences from the operation registry. Risk sets the
warning treatment. The gate uses the operation and scope.

| Family | Scope | Sentence shown to the user | Risk | When asked |
|---|---|---|---|---|
| None | Bound input, own UI, private settings and scoped store | “Uses only the input and controls you give it.” For declared own-placement access, use the lines below. | Low | Never |
| `document.read` | Selection or whole open document, allowed field set | “Read the selection in the open document.” or “Read the open document.” Show each named personal field class on its own consent line. | Medium / High | On enable |
| `document.propose` | Open document, kinds of findings and fixes | “Suggest changes for you to review.” | Low | On enable |
| `document.edit` | Open document, selection or whole document, allowed edit types and named sensitive fields | “Change the selection in the open document.” or “Change the open document.” Show each named sensitive write class on its own consent line. | High | On enable |
| `media.read` | Selected or explicitly bound media, channels and range | “Read [pixels / frames / samples] from [scope].” | High | On enable |
| `files` | Read a picked file, publish to a picked destination or use a picked folder within its listed actions | “Read the files you choose.”, “Save to the destinations you choose.”, or “Allow [actions] in [folder] until you close this document.” A saved location shows which package and app profile may use it again. | Medium for picked reads, High for writes and folders | Picker for the action or folder. Separate user choice to save a location. |
| `clipboard` | Read and/or write named formats | “Read [format] when you paste.” or “Write [format] when you copy.” | High for read, Medium for write | On enable |
| `network` | Named HTTPS hosts, operations, data and grant class | “Send [data category] to [host] for [operation].” A stream names its separate scope and duration. | High | Later phase, per package and named hosts (§9) |
| `local-service` | OS-authenticated local peer, endpoint, operation and data | “Send [data category] to [service] on this computer, port [number].” | High | Later phase only (§9) |
| `devices` | Named class, direction and event types | “Receive [events] from a [class] you connect.” or “Send [events] to a [class] you connect.” | High | Later phase only (§9) |
| `transfer` | One value, type, direction and exact source and recipient apps | “Send [value type] to [app] now.” or “Receive [value type] from [app] now.” | High | Each transfer |
| `background` | Named events or timers and their lifetimes | “Run on [events or interval] while this document is open, even with the plugin panel closed.” | High | On enable |
| `ui.replace` | One panel in this app that offers replacement | “Use [entry] in place of the built-in [panel] panel.” | Medium | When the user chooses it |
| `native` | Verified executable variant and qualified helper policy | “Run this entry's native code in a restricted helper process.” | High with a separate warning | On enable |

Where supported, show the app's terms for the fields and operations in a second line. Example
“Includes comments.” Scope labels describe only the fields the adapter
offers and the manifest declares. Scope narrowing in Permissions uses the same words.
An invited optional permission can show the same grant row at first use (§7).

### None

`settings.get`, `settings.set`, `package.resource`, `ui.update` and progress for the current call
are allowed only in their registered phases. The gate checks owner, kind, lifetime and budget even
when an operation has an empty permission effect set. Parameters, view events and result buffers
belong to their slots. An arbitrary host service call, extra input, read behind an opaque handle or
edit to a document requires an operation defined for it. Shader dispatch and host kernels inherit
only their validated plan's inputs and outputs. An Asset has no invocation.

### Own placement access

An entry declares `common::OwnData` or `common::OwnFrames` in `type Access` to use that access in a session. Both
are checked operations with an empty consent family set. The gate resolves the target from the active call and
host-issued handles. For either marker, the placement must be in the admitted document and its package and
installation must match the call's principal. A matching package name or a copied handle cannot establish identity.

- `common::OwnData` admits only a transaction edit of that placement's parameters or its declared placement data.
  This includes `tx.set_placement_data` and `tx.placement_blob(placement, name)`. The gate checks the schema, version,
  edit target and revision. It admits no structural edit, other fields or document readback.
- `common::OwnFrames` admits only a frame read for an input bound to the call's own placement, as identified
  by the host. The gate resolves the binding and checks the input identity, rendition, range and revision before it
  supplies a frame. An analysis Job can page through the bound clip in source order. A guest-supplied selector
  cannot add a binding. This route supplies frames, with no original file bytes, metadata or standalone samples.

The consent line for `common::OwnFrames` is “Analyses the layers you apply it to”. For `common::OwnData`, show
“Updates its own controls and analysis data where you apply it”. Show the applicable lines without grant toggles.

These admissions cover only own-placement writes and own-input frames. Every other document edit needs `document.edit`
and every other session pixel, frame or sample read needs `media.read`. The host resolves every item of a list or
nested command against the same operation and scope. An entry with only these markers can compute from its bound frames
and commit its own declared placement data and parameters. The gate gives it no read or write route to unrelated nodes
or media, another package's placements, files, the clipboard, a service or any other privileged sink. Private data and
any derived result still pass the storage and output checks in §§6 and 12. Sharing an instance within a package grants
no call or publication authority from a sibling entry.

### `document.read`

`doc.selection`, `doc.query`, `node.get`, family reads and `doc.watch` need this grant.
Selection scope is a host projection of current selected nodes or ranges in the bound document.
Reading a selected group does not expand it to descendants unless the app's selection contract
includes them and the sheet names that coverage. Whole document covers the public schema fields
listed for the open document. Hidden content, notes and attachments require explicit field
coverage. Credentials, raw file locations, other open documents and undo history are outside
the public schema. Links and linked media are inert references.

Location, faces, contacts and rights data are personal field classes. An entry must name each class it reads in
its `document.read` declaration. Each named class gets its own consent line and must be covered by a live grant.
The gate checks these classes within the approved selection or document scope. It applies the same rule to derived
values, metadata, commands and family reads. Field aliases and broad field selectors cannot include an unnamed
class. Filtering, sorting, counts, watches and errors cannot reveal fields the projection withholds.

Watching is an operation scope under this family. It yields invalidations within the same
projection, without values or wider counts. A subsequent read has its own check. Watching with
no UI needs `background` as well. Traversal, search, sorting, counts, schema-backed property
access and errors all use the same projection.

### `document.propose`

`findings.submit` and the finding-bearing Provider reply can attach a bounded diagnostic and a typed fix to a
target authorized for that call. A fix describes a staged transaction and may include declared structural edits,
such as a tag-tree repair. A bound input anchor supplies only the target and range the kind gave the call. Reading
further needs `document.read`. The app stages and checks the affected targets and revisions, then presents the
exact diff in trusted UI. The user reviews it. The app revalidates and applies an accepted fix as one user
transaction. The entry has no commit route.
Proposals cannot apply themselves, synthesize acceptance, trigger an external action or attach
deferred executable code. A snap suggestion follows the same host acceptance rule through its
tool's actual user gesture.

### `document.edit`

`tx.submit` and edit-class family or app operations stage changes in the app's transaction.
Scopes name the document, target coverage and edit types, including selection changes where
offered. An entry may receive a write-only target through a host action. The receipt gives
success and opaque references within the write set. Old values, larger queries and readback
need `document.read`. Adding a managed asset to one document is a typed edit. Reading the
source file or decoding its samples needs a file or media input authorized for that use.
The grant cannot save over the project file, run code through a command, contact a service or
change global app preferences. Writes to location, people or faces require the corresponding named sensitive scope on
`document.edit`. The check covers direct writes, list edits and effects expanded from commands, even when the entry does
not read the field. A base edit grant does not cover these writes.

Private placement data uses the owner check above. For an analysis Job, compare the host's source stamp at commit with
the stamp at start. A change elsewhere in the document does not invalidate the result. The target must still pass the
owner and lifetime checks. The host supplies a committed value as a declared Processor input through `cx.data::<T>()`,
or a blob range through `plan.blob(name, range)`. The Processor cannot call the host to edit placement data.
See [placement records](persistence.md#2-the-placement-record).

`tx.enqueue(RenderRequest)` edits the host's render queue. Check the declared operation, document edit scope,
composition, range and granted destination. Starting the work needs user confirmation unless the action is part of
an already reviewed `batch@1` run.

### `media.read`

Reads beyond the call's kind-defined inputs and the `common::OwnFrames` route need this grant. This includes extra
plan inputs and reads of evaluated media through `cx.pixels(target, RenderSpec { region, scale, isolate, trim })`
or `cx.stats(target, StatSpec)`. A host-rendered preview shown in a plugin page supplies no pixels to the entry
and needs no `media.read`. The scope identifies user-selected or explicitly bound media in the open document,
permitted channels, time and region bounds. The approved sheet names the media
coverage, such as “the clips you select” or “the layers you assign to this effect.”
The host checks each dependency before it materializes pixels or samples. The call's own
declared input, including its kind-defined halo and time window, stays within the bound input
contract. An expanded request for unrelated items or beyond that window goes through the gate.
Media authority does not reveal a filename, obtain an asset's original file bytes or grant reads
of unrelated metadata. Metadata queries use `document.read`.

### `files`

`files.pick_input`, `files.pick_output` and `files.pick_folder` initiate host UI with an eligible
gesture. `files.read`, `files.list`, `files.stage` and `files.publish` then need an appropriate
live picker grant or saved location with the right scope, and a typed handle. A picked input authorizes range reads of
the broker-held file (§6).
A picked destination allows the reviewed publication. A folder grant states the allowed actions, file filter,
recursion and expiry. Read, create and mirror scopes stay independent. Only the reviewed mirror action can delete
files, within the ledger rule in §6. There is no arbitrary path, directory deletion, shell open or implicit access
to adjacent files.

### `clipboard`

`clipboard.paste` and `clipboard.copy` need the approved direction and content type plus the
host's fresh Paste or Copy gesture for that entry. The host offers each as a named UI action.
The gesture authorizes one operation. Enable alone cannot cause polling, reading past entries,
foreign rich-format expansion or clipboard writes on a timer. The broker projects and bounds
the payload and handles OS access itself. The core offers plain UTF-8 text within `clipboard.text`. Other formats need
a separate host offer and format scope. “Show in folder” is the host's button on a file receipt (§6).

### `network`

The broker owns transport for named HTTPS hosts and operations. A package grant covers only its approved hosts,
operations, data classes and account. Long-lived streams have a separate grant. The core gate refuses both (§9).

### `local-service`

The local broker binds a named operation to an exact endpoint and an OS-authenticated loopback peer.
The core gate refuses all local-service operations (§9).

### `devices`

`device.connect`, `device.receive`, `device.send` and `device.disconnect` work through the host.
The user chooses an instance of a declared class through trusted UI for a visible session.
A later instance or reconnect needs a new choice. Validate the event type and direction on
use. A grant for MIDI input conveys no output or other device class. OS consent also applies.
No raw device handle or driver access crosses to the entry. Currently unavailable.

### `transfer`

`transfer.offer` and `transfer.receive` are broker operations. The source can offer only a
typed value it can already access. The user reviews the value and named recipient. The target
app validates and shows the exact incoming value and receiving entry before release. A single
host-owned sheet can surface both sides when each app authenticates its part of the decision.
For a send to succeed, both sides must still accept the same value digest, type and schema
version at handoff. [limits.md](limits.md#10-files) defines `transfer.value`. The recipient consumes the value once.
For larger hand-offs the host exports and imports a file under separate reviewed actions. Refreshable links use their
own host data source and scope. A transfer cannot refresh a link. No live handle, path, secret, executable dependency,
callback or use of a remote app's commands travels with it. Destination edits need a separate
authorized transaction or the user's explicit import action.

### `background`

`events.subscribe`, `timers.set` and the hook driver admit only the named triggers and rates
approved for this entry. Document triggers stop at close. Document projections still require
`document.read`, and any event data outside that projection stays private. Timer invocations
get no fresh gesture. A Job started by the user has the lifetime and budgets in §13. An unattended
trigger cannot schedule a privileged action on someone else's behalf or open a consent prompt.
An Opened event waits for the first admitted demand of the session. Opening the document runs no entry.

A hook event may return a bounded, typed list of actions from its event contract. The host applies the list in order
after checking each action against the entry's declaration, grants and origin. A check consumed before an irreversible
host action, such as send or publish, gives the entry no transaction and no confirmation route.

### `ui.replace`

`ui.bind_replacement` is a host action in the Plugins window. The permission attaches the
entry's view tree to one replaceable panel in the offer. The built-in is one click away.
Replacement conveys only the proposed view's normal input and drawing coverage.
It cannot borrow the built-in's data access or render over the consent sheet, save prompts
or the Plugins window. Adding to a slot or using a named extension point needs only the
binding that the app offers. Revoke brings the built-in back.

### `native`

Native is checked at helper launch, registration, dispatch and publication. It unlocks no
new guest host calls. Consent names the exact native target and library digest through the
verified variant. The warning reads “Native code has more ways to harm this app or device
if its isolation fails. Enable native code only if you trust this author.”
The host uses the shipped helper, applies mandatory platform confinement before loading
any package code and separately verifies the scoped channel. The helper has no ambient
file, network, device, credential or sibling entry access. It uses the same operation
registry, gate and private output staging as Wasm. A helper serves one authority context at a time. The host retires
and reaps it before moving its work to another authority context. Every call still uses its originating entry's
declaration and grants. Other entries can run as Wasm if the user selected it. An unqualified platform shows
“Native unavailable on this system.” A qualified Wasm variant is a separate UI choice.
See [native execution](native.md).

## 3. Manifest and the SDK

Keep `plugin.json`, its API version and `apps` ranges from `plugin-sdk/src/manifest.rs`. API 4 declares requirements
per entry. Authors register entries with the existing `Plugin` builder and `craft_plugin::export!(plugin)`. The builder
type-checks each registration against its kind trait. `#[derive(Params)]` supplies the parameter schema.

On the author's machine, `craft-ext build` runs the built module's `craft_descriptor` export once in the engine
with no host call served. A module without the export supplies `[[entry]]` rows in `Craft.toml`. The build runs
`craft-ext check` and validates the descriptor, including the operation set, permission rows, extensions, parameter
defaults and entry ids. `craft-ext pack` writes the validated descriptor into `plugin.json`. Hosts, installers and
`craft-ext inspect` read the packed manifest without executing package code.
There is no runtime description phase. The runtime gate enforces the manifest even when the module sends requests
that contradict its descriptor.

`craft-plugin-wire` owns the operation schema and family IDs. Each operation descriptor declares
its version, phases, argument and reply types, possible effects and scope schema. The generated
SDK exposes typed access to it. Per-app command metadata comes from the app's published offer
and carries the same fields plus an exact command id. Its version and policy fingerprint bind the
command's argument semantics. This manifest excerpt omits unrelated package and kind fields.

```json
{
  "api": 4,
  "entries": [
    {
      "id": "com.example.linecheck/grammar",
      "kind": "text.checker@1.0",
      "requires": [],
      "uses": [],
      "operations": ["text.selection@1", "findings.submit@1"],
      "permissions": {
        "required": [
          {
            "family": "document.read",
            "scope": { "coverage": "selection", "fields": ["text.body"] },
            "reason": "Check the words you select."
          },
          {
            "family": "document.propose",
            "scope": { "fixes": ["text.replace_range"] },
            "reason": "Show replacement suggestions."
          }
        ],
        "optional": []
      }
    }
  ]
}
```

Every row has one generated scope variant selected by its family. The human reason is plain
localized text subject to `consent.reason`. SDK defaults describe the known operation.
`Craft.toml` can supply a reason or narrower scope. An affordance can be marked optional only when the typed entry
interface supports its absence. The host's sentence stays primary. Reasons cannot change authority, show buttons,
or introduce links.
An omitted permission list means empty. Duplicate or conflicting rows, unknown families or
scope discriminants, unbounded dynamic ranges and unknown mandatory operations fail validation.
An optional operation missing from this host's offer shows Unavailable here. An extension is a named, versioned
addition to a kind. Slots offer extensions. The entry declares them with `type Ext = (Req<A>, Opt<B>)`. An extension
can contribute operations, which in turn contribute permission rows and scopes. An extension offer grants no access.
A contract specific to one app starts as `app.<app>.<name>@1` and moves to the shared registry when a second app needs
it. See [kind extensions](kinds.md#14-core-and-extensions-in-author-code).

The SDK derives the family and action from the entry's `type Access`. The descriptor also carries
`common::OwnData` and `common::OwnFrames` as operations, without adding permission rows for them. A kind's declared
inputs, replies and triggers also contribute operations even if there is no guest call.
Bind effectful calls through entry-scoped typed APIs. Their generated methods take witnesses
for the operations they use. Entry registration infers the operation set from the interfaces
of the composed steps. Each step type provides generated operation metadata. Composition
combines those descriptors and passes each step a context restricted to its own interface.
Library code that needs a host service takes the same typed interface.
For example, a selection-read step links a `text.selection@1` operation record, with its
selection and field bounds. A fixed command binding contributes its exact id and maximum effect
set. A named extension can contribute a typed plan input requirement.

`craft-ext check` compares the entry and variant operation records with their ceilings. The descriptor export carries
the result of the typed declarations into the build, and `craft-ext pack` checks the final artifacts against that
validated result. Checking someone else's packed file needs no execution of guest code. The author's own build runs
the descriptor export. Neither check proves Rust reachability.
Shared code has the operations of each entry that declares it as a step. Conditional and
generic steps contribute the union of their possible operations **for that entry and variant**.
An optional API takes an explicit optional witness and returns `Unavailable` or `Denied`.
If a dynamic argument can broaden an operation, give the author a narrow typed constructor
or require a finite declared ceiling. A dynamic id draws from an explicit list of typed commands.

For SDK builds, passing an operation outside the typed interface fails to compile. Narrowing
a ceiling below a linked requirement produces an error during `check`. Raw ABI modules must
supply an explicit bounded entry operation set. Static inspection checks signatures, imports
and metadata. Arbitrary payloads sent through the one import are checked at runtime.
The SDK harness makes an exercised undeclared request fail `check` with the same diagnostic,
including for short-circuited scopes and commands. An unexercised forged call still fails at
the runtime gate. Never run untrusted fixtures with production grants.

```text
E041 entry com.example.linecheck/grammar
     text.whole@1 requires document.read (whole document, text.body)
     declared maximum is selection (text.body)
     use text.selection@1 or declare whole document and review the enable sheet
```

Required standing rows have to be approved to become Active. A required picker or transfer
row means the host must offer that broker. The user supplies the actual grant at the action.
An entry may stay Active when a picked object is missing. The action is unavailable until
the user selects a replacement. Optional rows never gate activation. The host publishes
only supported invocation phases and scopes for that entry in its binding.

Binding checks each slot in this order. See [offers and binding](kinds.md#15-offers-entries-and-binding).

1. Match kind id and major version. The slot minor must cover the entry minor.
2. Match every required extension by name and major version, with a sufficient minor version.
3. Check every required operation against the app's document and command offer for session kinds.
4. Check that each required permission family is available in this app and build.
5. Check each required compute path. Native needs a qualified helper and the `native` grant.
6. Check declared minimum limits against the slot limits.

## 4. One gate

Port `plugin-host/src/runtime/gate.rs` into `craft-plugin-host`. Keep the exhaustive dispatch
check. Retain schema checks from `runtime/doc.rs` and `doc_check.rs`. Give the engine bounded
framing and invocation identity. The engine knows no permission family. Move consent writes and
activation into the host's `Lifecycle` and the local `ext-store`. Keep the adapter's conformance
driver and `UndoGroup` contract. Replace broad query and mutation callbacks with typed operations.

Only the host constructs a `Principal`. It derives the principal from the scheduled instance
or authenticated helper channel. A guest cannot supply or change it, even in a nested request.
The core grant types below cover per-entry decisions. The later brokers use the grants and leases in §9.

```rust
pub struct Principal {
    package: PackageDigest,
    entry: EntryId,
    app: AppId,
    profile: ProfileId,
    installation: InstallationId,
    instance: InstanceId,
    variant: ExecutionVariant,
    generation: Generation,
}

pub struct Grant {
    key: GrantKey,
    installation: InstallationId,
    scope: Scope,
    lifetime: GrantLifetime,
    decision: DecisionId,
}

pub enum Scope {
    DocumentRead(DocumentReadScope),
    DocumentPropose(ProposalScope),
    DocumentEdit(EditScope),
    MediaRead(MediaScope),
    Files(FileScope),
    Clipboard(ClipboardScope),
    Transfer(TransferScope),
    Background(TriggerScope),
    UiReplace(PanelScope),
    Native(NativeScope),
}

pub struct Handle<K> {
    nonce: [u8; 16],
    kind: core::marker::PhantomData<K>,
}

pub struct Authorized<T> {
    operation: T,
    proof: Admission,
}

impl Gate {
    pub fn check<O: Operation>(
        &self,
        call: &ActiveCall,
        request: O::Request,
    ) -> Result<Authorized<O>, Denial> {
        self.check_resolved::<O>(call, request)
    }
}

pub trait DocumentPort {
    fn read(&self, read: Authorized<ProjectionRead>) -> Result<Projection, ReadError>;
    fn begin(&mut self, begin: Authorized<BeginDraft>) -> Result<Draft, Conflict>;
    fn stage(&mut self, draft: &mut Draft, edit: Authorized<StageEdit>) -> Result<(), EditError>;
    fn publish(&mut self, draft: Draft, commit: Authorized<CommitDraft>) -> Result<Receipt, Conflict>;
}
```

`ActiveCall`, `Admission`, `Operation` and the resolved marker types are sealed by the kit.
`Operation` has an associated wire request and a host-only resolved value. `GrantKey` is the
four-part key in §1. `GrantLifetime` is Standing, DocumentSession, Invocation or SingleUse.
`Scope` is a tagged union of typed action, resource and bound values. `none` produces no grant.
`Authorized<T>` has private fields, no deserializer, no clone and no conversion from a wire handle.
The adapter can consume the proof to obtain the immutable resolved arguments and a short-lived
resource lease via the kit. There is no `Authorized<Value>` escape hatch. A proof for a read
cannot construct the proof for a draft or commit.

Session entries share one session instance per installed package and app profile. Each running Job has its own instance
in that authority context. Progress events and scoped store operations let it communicate with panels. The host still
derives a fresh entry principal for each call from the scheduler or authenticated helper channel.

The app adapter keeps the raw app document methods inside the app-owned implementation of
`DocumentPort`. The kit only receives typed ports, a static offer and opaque bindings. It passes
authorized projections, approved draft edits and checked publication tokens. The plugin-facing
adapter path has no raw session reference, root getter, arbitrary command executor or filesystem
bridge. Rust privacy, sealed resolved types, a dependency check and compile-fail tests enforce
that boundary. Real adapter conformance tests catch a projection or draft that implements
the authority incorrectly. The app's own editors continue to use its internal APIs.

### Check order

Before checking effects, bound the frame and the amount of resolver work, decode the schema,
authenticate the call and look up its exact operation in the offer and its entry descriptor.
A stale invocation or disabled family stops here. Normalize defaults and selectors using
trusted binding metadata, existing handle descriptors and authorized projections. Lookup here
cannot fetch private resource content or expose name, count or existence. Resolve a provisional
effect set against the immutable call context. Unknown operations or incomplete resolution fail.

1. **Declared.** The exact operation, argument form and every normalized required effect fit the
   entry and variant declaration. A dependency on a file value is an input description by itself.
2. **Granted.** Find a live decision for every effect that requires consent. Match the principal, installation,
   execution variant and generation. Picker, transfer, gesture and replacement actions use the forms of approval
   in §2. A request to open a picker checks entitlement to ask only. Own-placement markers need no consent decision.
3. **In scope.** Intersect manifest, offer, document policy and handle scope with the live grant where required.
   For an own-placement operation, the host derives the ownership and input binding bounds in §2. Check each target,
   field, channel, direction, time, region and operation bound. Validate the individual effects of a batch under
   their own scopes. An empty scope contains no targets.
4. **In phase.** Check kind, invocation origin, phase and user gesture. A delayed or unattended
   origin cannot borrow UI authority. Processor guest phases have no host calls. Validate
   declarative plan inputs through the same gate before dispatch.
5. **Resource identity.** Revalidate owner, resource kind, nonce, epoch, object identity,
   revision, lifetime and concrete item being used. A proposal also checks all source revisions.
   A document or selection switch invalidates any proof tethered to the old context.
6. **Budget.** Reserve the final amount against the call and aggregate budgets. Charge a bounded
   dispatch cost even for refused requests. Create an admission proof only once all checks pass.

Record failed checks with redacted fields. Guest-facing errors for foreign or fabricated opaque
objects are the same as stale objects. Normalize failures across all six checks as needed to
avoid existence probes. A proof covers one operation at one revision. At dispatch, delivery and
publication, recheck live authorities and the dependencies already encoded in the proof under
the relevant ordering in §8. A new target or branch requires a fresh check, not a new proof
around an old result. The first unsupported effect refuses the whole operation.

### Commands and batches

The app's registry assigns every command one explicit origin class. Use the census discipline
from `plugin-adapter/src/access.rs` and EffectCraft's `crates/plugin/src/gate/census.tsv`.
Generate offer, SDK binding and census tests from the registry. No prefix grants.

| Class | Meaning and guest rule |
|---|---|
| Normal | Typed document and app operations. Offer only entries with a total effect resolver and a bounded typed implementation. |
| Management | Install, approve, disable, replace, recovery, log inspection and other plugin control. Trusted Plugins UI and authorized host administration only. |
| Core | App shell, project open/save, raw export, scripts, arbitrary URL open, app preferences and process operations. Guest route refuses them. Dedicated typed broker and document operations cover the allowed effects. |
| Internal | Editor-only messages and implementation commands. Omit from the offer and refuse on all guest routes. |

The generated Normal descriptor supplies `resolve(ResolvedArgs, Context) -> Result<Effects, Denial>`.
A resolver is pure and total over allowed arguments. Declare every field read, write, secondary
operation, destination, emitted value and scheduling effect. The executor gets the checked
arguments only. Metadata for an operation such as Find with a Replace payload has separate
query and edit branches, with independent read and edit effects. App-specific fields are
typed. Refuse legacy behavior with out-of-contract effects. For example, a font setter can use
a validated font id in a document edit. Updating app font defaults belongs to host settings.
In EffectCraft, an apply-preset binding resolves a built-in preset to a scoped document edit.
An imported preset also requires an authorized snapshot read. The result of either operation
is a typed edit plan. An external preset name can neither start a file read nor widen an edit.

1. Resolve aliases and defaults at the pinned registry version. Validate the outer request and
   recursively expand nested operations, presets and named steps into a bounded plan.
2. Collect the complete known effects for all steps. Refuse any unclassified branch, forbidden
   class, cycle, path argument or authority wider than the entry declaration. Precheck
   known effects before starting the batch.
3. Admit each projection read before it occurs. When a step depends on a read or earlier staged
   edit, resolve it against that authorized projection or draft. Check the actual resulting
   effect set again. Reachable dynamic variants must fit the prechecked ceiling.
4. Stage writes in one private draft under the app's invariants. Validate the actual diff and
   bounded receipt against admitted operations before taking the final commit proof. An
   invalid read result, batch item, stale anchor or widened diff discards the draft.
5. Recheck freshness and commit once as one native undo step. No clipboard, file, service or
   device publication takes place in a document transaction. Each such publication is a
   separate authorized action. Derive entry and budget from the outer invocation for all steps.

A batch can use a node it creates earlier on the draft, limited to the approved creation
subtree and edit kinds. It cannot use the temporary id to refer to a live node outside
that draft. A later failure can discard all writes. Reads already delivered to the guest
appear in the activity log. Separate external actions retain their own receipts.

A command can ask for a choice, node, text or number through host UI. Each answer is invocation input and uses no
separate permission family. Point, distance and angle require `prompts@1` and record the coordinate frame and snap
references. Questions under `prompts@1` may carry keyword options within `prompt.keywords` in [limits.md](limits.md).
When an answer carries a document handle, the host checks the entry's declared operation, live grants and document scope
before issuing it. A pick cannot widen those grants. Recorded answers used by macros and tests pass the same checks.
They convey no gesture token for a privileged action.

### API 3 defects removed

- **Union across effects.** `lifecycle.rs::needs` folds all effect profiles, and
  `Manifest.permissions` supplies one package set. Bind and check profiles, plan input
  declarations and grants separately for each entry and variant. The allocator pools only
  instances with the same authority or a verified reset. Shared module code is immutable.
- **Development gets every requested right.** `Lifecycle::load_for_session` reaches the
  Development branch of `starting` and copies the manifest set. Replace both branches with
  the same inspect, bind and activate path. A source watcher can stage bytes only.
- **Ignored command arguments.** `AccessTable::access` takes `_params`. Remove that
  check and `Class::max`. Resolve typed arguments, including defaults and nested effects,
  before any execution. Retain the census test for unclassified commands.
- **File reads classed as writes.** The same `Class::WriteFiles` covers API 3
  `files.read` and `files.write`. A read needs a read handle and scope. Staging and
  publication need the specific write authority. Neither operation satisfies the other.
- **File parameter read hole.** `plugin-host/src/files.rs::file_ref` reads its path.
  API 3 `runtime/gate.rs` treats raster file reads as free once declared. Remove
  executable paths from parameters, `RasterHost::file` and render dependencies.
  A File parameter holds a host-validated reference to a captured asset. The broker
  hashes only admitted bytes. Rendering consumes authorized immutable input buffers.

## 5. Handles

A wire handle is an opaque random nonce. The host generates nonces with a system CSPRNG,
checks uniqueness and never recycles one in a live table. The channel selects a table.
The wire type says which handle kind the operation expects. Deserializing bytes makes a
selector, with zero authority until the gate matches it to a live row. A row carries
principal, resource identity, revision, action set, scope, dependency generations and expiry.
Charge live rows against `handles.live` in [limits.md](limits.md#8-document-reads-and-edits) before issuing them.
Use a fresh table epoch on retirement. Renewal cannot extend a grant or reset the enclosing budget.

| Handle | Host identity and scope | Lifetime |
|---|---|---|
| `Handle<Node>` | Document instance, stable node id, revision and permitted fields/actions | Invocation or filtered document subscription. Retire on close, deletion, relevant revision or selection change. |
| `Handle<Asset>` | Managed asset identity, content digest and allowed representation | Bound document revision or invocation. Retire on replacement or authority change. |
| `Handle<FileInput>` | Broker-held file and source stamp, or an explicitly requested immutable snapshot | Live action or session. A reviewed managed asset can outlive the grant as document data. |
| `Handle<Folder>` | Held root object, filter, direction and recursion | Live session. A saved location can issue a fresh handle after a user start in a later session. Remove closes admission immediately. |
| `Handle<Destination>` | Approved parent and output slot, reviewed publication mode | One publication by the admitted invocation, including a checked job handoff. |
| `Handle<Buffer>` | Host allocation id, layout, non-overlapping range, access and generation | Call, or a host-owned compute dependency transferred to an admitted call. |
| `Handle<ActionToken>` | Gesture, picker answer, transfer or parked call with a matching sequence | Single use. Ends with cancellation, expiry or context change. |
| `Handle<AccountToken>` | Broker account selection for this operation and entry | Until the call ends or account access is revoked. The secret stays in the broker. |

Projection pages from `query.project::<T>()` return `Page<T>` of plain values. Leased pages from `query.page()`
release their handles when the next page is fetched unless pinned. Pinned handles remain charged to `handles.live`.

The host issues narrower handles to admitted jobs using typed handoff operations.
The copied nonce never makes a second grant. A nonce cannot be cast into a file, node,
buffer or different kind. Two handles for the same resource can have different actions.
The buffer owner checks offset, stride, layout and extent before access. A guest-writable result
is staged privately. Retire the writer or validate a bounded private copy before publishing it.

Return `StaleHandle` for missing, guessed, wrong-owner, expired and retired selectors. The user
may see “Selection changed” or “Choose the file again” when trusted UI knows why. No guest
response distinguishes stale and inaccessible identities. A resumed call rechecks policy and
sequence. Never resume another call with a replayed token.

Retain `plugin-adapter/src/saved.rs::SavedRefs` as the inert saved-reference model. Save stable
node and asset identities, digest and expected type as data inside the placement, alongside the
spine's exact package and entry pin. The format stores no handle, token, privilege or OS grant. A recipe may remember
the name of a saved location. Host relink hints and location names are inert. Opening a project preserves data and
displays fallbacks. It does not start a guest, walk paths, resume Jobs or recreate handles.

When a placement is later used by the host, verify its exact entry and current approval,
resolve identities inside the admitted document scope, check the immutable asset digest and
issue fresh handles for that call. A project-owned embedded asset may be supplied as a
kind-defined input after the host has validated it as document data. A saved external binding
whose local authorization is absent shows Relink. That action runs the picker. Stable identity
lets a reference round-trip. Current policy and the host-bound input contract determine access.

## 6. Files and private data

The broker owns every OS object. No guest operation takes a path, relative pathname, URI, directory entry name or
OS descriptor. Picker requests take file kinds, multiplicity and read or write mode. Handles may carry a bounded
base display label. Names proposed by a batch are display suggestions. The trusted sheet and OS picker determine
actual target names. Package assets use manifest resource ids.

### Inputs and folders

1. The trusted picker records the principal, intended direction, selection, expiry and action. A headless Job may
   use a live decision admitted by a trusted host action in its current workflow. It cannot turn a command-line
   string into a grant or open an unattended picker.
2. A bounded broker worker obtains the chosen object. Check the opened identity, local regular-file type, size and
   provider semantics. Refuse FIFOs, devices, named pipes, unsupported shares, aliased or special streams. Resolve
   folder children relative to the held root. Refuse links, reparse points, mount escapes, multiply linked objects and
   replacement races. Grant listing, reading and creation independently. Keep app policy, credentials and executable
   install stores out of the offer. Never reopen a pathname string from a guest, manifest, archive or document.
3. Keep the opened object in the broker. Stamp the handle with file identity, size and modification time.
   `FileRef::read(range)` reads only the requested range through that handle, within `file.read`. Revalidate the
   stamp and admitted file identity before and after reading. If either changes, discard the range and return
   `FileError::Changed`. Require a fresh host acquisition before using a changed source. Picking does not copy or
   hash the whole file.
4. `FileRef::snapshot()` explicitly requests a stable private copy within `file.snapshot`. Detect changes during
   capture and hash the captured bytes. A consumer that needs stable contents uses a snapshot or an already
   validated managed asset. The render lane receives immutable input buffers from the host, keyed by exact content
   identity. The broker cannot run in a render or audio callback. A hung worker stays charged until reclaimed.

A folder picked for input is a read-only content root. `FolderRef::list(page)` yields pages of matching child handles
under `folder.page` and the file kind filter. The default scope covers direct children. Recursion must be shown in
the grant and stays within `folder.depth`. Checks apply to every page and acquired child. Folder write access needs
a separate explicit scope and defaults to create-new. The app's picker grant, OS portal permission or security
bookmark alone gives no authority to an entry. Exclude providers that cannot prove confined acquisition and
publication under rename races. See [limits.md](limits.md#10-files) for file and folder limits.

### Saved locations

A user can save a picked folder grant as a named `Location` for one package and app profile. The broker keeps
the root identity, approved actions, filters and recursion locally. The Plugins window shows the location and
its scope and lets the user remove it. Removing it closes admission and retires dependent handles and work under
§8. A document may store the name alone. It never stores the location grant, handle or root identity.

After the user starts the recipe or watch in the current session, `cx.location(name)` can resolve the name under
the active entry's declared file operations, the current package and app profile, and the saved scope. It supplies
a fresh session handle after verifying the held root's identity. An input recipe or watch can use that handle only
while its authorization is live. Opening or reopening a document, loading a preset or receiving a folder event
cannot start the recipe or watch. A file data link may refresh on the user's Refresh under a live file grant.
An unattended refresh needs a saved location and a recipe or watch already started by the user in this session.

The broker records successfully published files in a host-owned ledger, scoped to the package, app profile and
root. Each entry records the target identity and published version. A mirror can replace or delete only an object
it can match to that package's ledger and current saved scope. A name match, moved root or changed target is
insufficient. The review names the mirror's actions. Revalidate each object before committing. Writes outside a
mirror follow the exact overwrite approval below. Folder removal and access to unrelated files stay outside the
mirror scope.

### Output

The host gives the entry a staged, write-only writer. It streams output under `output.file` and charges its buffers
to the active call. The trusted review names the destination and states the file count and estimated bytes under
`output.review`. It shows the exact targets of overwrites or deletions. Re-review any change outside the approved
targets or actions. The writer has no per-file size cap. Check free disk using `disk.reserve` before accepting the
stage and throughout the write. Account for staging and backup space. See [limits.md](limits.md#10-files).

A filter with `chain@1` can receive only the stage the host binds from another exporter. This conveys no file or
destination authority. The final output still goes through review and publication. Exported web files remain data.
The host runs none of them.

Each export produces one `Publication`. Stage all files on the destination volume. Verify actual type, size and
destination identity before final authorization. A single file or a new folder lands atomically. Create-new uses
an atomic non-replacing move. Overwrite requires trusted review of the exact target and a backend that can replace
that target under the same identity check at commit. Without that guarantee offer create-new. Never publish to a
link, reparse point or swapped parent.

An exporter declares `const PUBLISH: Publish`. The default `Publish::AllOrNone` applies to the whole set. For a
set going into an existing folder, keep a recovery record and backups of reviewed overwrites. If any move fails,
remove only the files the publication placed and restore the backups. Finish recovery after interruption before
allowing another publication that touches those targets. A backend that cannot guarantee rollback and recovery
cannot offer this mode there. For a long batch, `Publish::PerItem` authorizes independent items within one publication.
An item that emits several files uses the all-or-none rule for its own set. Items already published stand when a
later item fails or the user stops the batch.

Consume the destination under §8 for that publication. Give a `Receipt` per file and report refused, failed,
unattempted or unknown outcomes where appropriate. A published file's receipt records the item and version,
digest, destination and time. The exporting package can read its receipts through the host. The trusted receipt
offers “Show in folder” for its own file. The guest gets no directory handle, path or shell action from that button.

When a command also edits a document, stage the files through the broker and publish only after the document
transaction commits (D26). A failed transaction discards the stages. Record the document commit and publication
separately. File failure leaves the committed edit undoable. Undo gives no file authority. Cancel discards any
unpublished stage. A codec or importer that returns private buffers needs no destination. The consuming host
action checks the picker grant before publication or a separate app edit before import.

### Edit in

`cx.edit_in(file_type, EditMode)` asks for the host's “Edit in” action. The user chooses the editor for the file
type in app settings and starts the action. The host reviews the item and mode, exports the authorized content,
and launches that editor. The plugin names only the file type and mode. It cannot supply an executable, path,
arguments, environment or watcher target. The host watches just the exported file while the document is open.
It verifies the returned file and imports it as a new version. The watch ends when the document closes or the
user stops the action. General process launch and directory watches remain unavailable by this route.

### Package resources, settings and store

Read declared package resources by resource id and index digest from the verified immutable package.
Use a bounded decoder for the resource kind. Package members and user-installed `.craftmodel` packs follow
`package.member` and `model.pack` in [limits.md](limits.md). Only the host can install a model pack.

Private settings use logical keys and typed preferences and need no separate permission family. Use
`settings.get` and `settings.set` in the registered phases. Scope persistent settings by the full grant key,
installation and variant. Charge keys and values under `wire.key`, `settings.value`, `settings.entry` and
`settings.install` in [limits.md](limits.md). Reserve before writing. A failed replacement preserves the old
value. A Processor receives eligible settings as parameters and cannot use the settings API.

`cx.store(Scope::{User, Library, Project})` opens the package's store in the current app profile and selected
scope. A library or project must be the host-bound one. A user scope belongs to that profile. Packages get
logical keys, with no paths or access to another package or profile. Use `.cache()` for evictable data and
`.index()` for kept data, marked rebuildable or not. Charge cache and index under `store.cache` and
`store.index` in [limits.md](limits.md#9-plugin-data). The Plugins window shows use and quota by scope and part.
Apply the same `store.index` default to the User scope. A prompt for a raise shows the requested size.
Reserve quota before writing. Clear removes the chosen data and retires in-flight writes to it before confirming.
Cache eviction cannot remove the index.

Store data inherits the sensitivity of every private input that was available to the invocation. In a shared
session instance that includes inputs still reachable in its state. The host records source scope and decision
generations for derived data and admits writes only to partitions with the same or narrower authority and lifetime.
Reads recheck the current entry's authority to those inputs. If the scope expires or is revoked, retire its
derived data before any further delivery. Durable storage needs durable authority for private input. A broader
store scope or different key cannot supply it. General settings are for typed preferences, with user changes through
trusted controls. They cannot carry arbitrary bytes derived from private document or clipboard input.

An entry declares when it produces data about people from pixels, such as face signatures or embeddings.
The host labels outputs from that operation as sensitive and admits their retention only in its scoped store.
This applies to cache and index. Retained derived data cannot be moved into settings, placement data or other
storage by changing its field or key. Clear removes it with the chosen store data. It may leave the store's
authority boundary only through an explicit host-reviewed action under the required destination grant. The review
states that the output includes data derived about people. A grant to read pixels or edit a document cannot
supply that review.

## 7. Consent and review

Craft UI owns the following screens, including buttons and accessibility actions.
Use the established `Lifecycle` model, manager concepts and stale reply protection in
`plugin-host/src/forward.rs::Bound` and `panel.rs::Retained`. Replace polling for access
decisions with the coordinator in §8. Data shown during inspection comes from verified metadata.

```text
Enable entries in WordCraft                              Profile  Personal
Line Tools 1.2.0     Installed from file     Signed by an unrecognized key
Package  6a51…d023  [Copy digest]

[x] Glow presets                             No permissions
[x] Grammar checker                          WebAssembly
    Required
    Read the selection in the open document.
      Fields  Body text
      Author's reason  Check the words you select.
    Suggest changes for you to review.
    Optional
    [ ] Write plain text when you copy.
[ ] Continuous check                         WebAssembly
    Run on text changes while this document is open, even with the plugin panel closed.

[Cancel]                     [Keep installed and off]  [Enable 2 entries]
```

Every selected entry receives its own record. Group identical family, scope, required status
and timing once when several selected entries ask for it. Expand to identify every affected
entry and its reason. The grouped toggle changes each selected entry's row separately.
The sheet shows a platform refusal with its reason and disables selection if a required
permission or operation is unavailable. The user can refuse required standing access by
leaving that entry off. Review high-risk combinations by entry. Example “This entry can read
the whole document and save to destinations you choose. Those files can contain document
text. People with access to a shared destination can see it.”

Show a separate consent line for each requested personal field class, for example “Read location data in the
selection.” Use the same treatment for faces, contacts and rights data. Grouping identical requests across entries
keeps these lines visible. An approved base read scope grants none of the unnamed or unapproved classes.
Show separate edit lines, for example “Change location data in the selection.” Use equivalent lines for people and
faces. If the entry declares data derived about people, show “Creates data about people from images and keeps it in
this plugin's private store. You can clear it in Plugins.” Use the plain own-placement lines in §2.

The host can offer an ungranted optional scope at first use from a clear user action. Use
the same sentence, exact scope and “Allow” and “Don't allow” buttons. For an action involving
several rows, show all missing standing optional approvals together. Refusal leaves the
affordance unavailable and records the choice. A later prompt requires an explicit retry
from the user or a change in Permissions. Standing approval supplies no file handle, clipboard gesture or transfer
acceptance. Files use the picker or a saved location already approved for use under §6. Name the entry and intended
action in the picker. Later broker approvals follow §9.

Only a trusted event associated with the current rendered action can create a gesture token.
The token binds the principal, current window and action id, exact reviewed arguments, target
and policy generation. One use. Dismissal, focus loss, target or policy change closes it.
Render, audio, hook, timer and unattended job paths return `NeedsUserAction` without a modal.
Plugin buttons may request the host action. Plugin code, synthetic events and document macros
cannot press Allow. Host keyboard and assistive actions use the same token checks.

```text
Plugins  /  Line Tools  /  Grammar checker  /  Permissions
WordCraft · Personal           [On]    WebAssembly       6a51…d023

Access                      Declared maximum        Allowed now       Last used
Document read               Selection · body text   Selection         14:20 today  [Revoke]
Suggestions                 Text replacement        Allowed           14:20 today  [Revoke]
Clipboard                   Copy plain text         Off               Never       [Allow]
Files                       None
Network                     Unavailable in this build

Activity
14:20  Read 4 selected paragraphs
14:20  Submitted 2 suggestions · 1 accepted by you
[View activity]  [Limits and private data]  [Package details]
```

A grant row expands into its exact resource, directions and expiry. Show “Waiting for your
choice” before a picker, counts during work, and the stop button next to jobs, device sessions
or service sends. Present declared maximum, current decision and last actual use separately.
`Revoke` removes that scope. Revoking required standing access suspends the entry. Revoking
optional access turns off the affected affordance after canceling old work. Choosing a narrower
scope has the same retirement effect on work that used the earlier scope. Turning off
withdraws all active access. Stored standing choices can be reviewed on re-enable. The Plugins window has separate
Clear controls for settings and the store's cache and index, and Remove for saved locations. Uninstall retires work
before deleting the installation's decisions, saved locations, broker credentials and private data.

Updates list added, removed and broadened scopes beside the verified new digest. The scope
comparison and same-source rule are in §10. Pins in existing placements stay explicit.
Development mode uses a separate development profile with a visible “Development build”
banner, immutable staged digests, the same picker, budgets and gate, and no production
grant inheritance. Reload verifies and stages new bytes. The same enable and update consent
rules apply. Only a test host can provision synthetic decisions. Headless mode uses the same
coordinator and current grants and cannot enable code through a guest or allow prompt.
Project and preset data never grant permissions.

## 8. Revocation and publication

One authority coordinator per app and profile serializes decision changes and final admission
to externally visible sinks. GUI, automation and headless hosts use the same authoritative
state. Close admission when that state is unreadable or disconnected. Replace API 3's
store polling. Each call records the principal's generation and relevant
scope, context, source, resource and policy generations. Mark affected work retiring. New
work narrowed to a surviving scope gets a fresh admission. Keep unrelated entries running.
Write an unclean marker before admitting execution and clear it only after all pending
decisions are durable and live authority has retired.

```text
Installed (off) → Eligible → Active
Installed (off) → Not hosted here
Active → retirement starts → Off or Suspended (reason)
Active → retirement starts → Active with narrower permissions and fresh context
Suspended → Eligible after recovery or a new grant
```

1. At revoke, close the affected admission and advance its generation under the coordinator.
   Durably write the decision before confirming it. A failed store write leaves execution
   closed and shows “Access stopped. The permission change could not be saved.”
   Recover an unclean authority session before admitting work again. Old allows cannot
   return after a crash during revocation.
2. Invalidate dependent handles, callbacks, parked replies, author state, captures,
   subscriptions, UI trees, accessibility data, affected store partitions and queued results.
   Retire any instance that could retain bytes from the withdrawn scope. Clear projections
   before displaying new context. Signal cancellation without a call into the guest.
3. Drop drafts, staged outputs and stale replies. Interrupt Wasm and stop or terminate the
   worker. Kill and reap an affected native helper. If a shared helper owns that retiring
   context, all its placements retire together. Blocking work stays charged until disposal.
   Show “Access stopped · closing worker” while cleanup runs.
4. Each final check and sink handoff share a serialization point with revocation. If revoke
   wins, no delivery or publication from that proof can happen. If handoff wins, preserve
   its complete receipt and distinguish it from canceled work. A dropped acknowledgement
   can be replayed only from its matching receipt. Otherwise show `OutcomeUnknown`.

Hold no document lock while waiting for guest work, I/O or user choice. Prepare private
results outside the publication section. At the boundary match the proof to its operation,
current revision and relevant generations. Publish on the app-owned transaction or broker.
If a sink cannot expose an ordered handoff with a reliable unit of outcome, it is unavailable.
A committed edit remains undoable. Bytes read earlier or sent to another recipient are not
erased by revocation. A file already published stays visible. The activity entry records which stage the host
observed. For an export, order revocation against the whole all-or-none publication or against each admitted item
in per-item mode. Finish the winning unit and record its outcome. Drop later units if revocation closes admission.

Cancel a render or Job if a required grant is withdrawn. Drop any derived tile still in
flight. Replace preview with the kind's visible fallback or bypass and show the reason.
Invalidate dependent store entries before another draw can use them. Audio uses an atomic
generation check at handoff to its ready ring or device callback. Retire queued older blocks.
Use latency-matched bypass or silence without allocation or waiting on a lock. Already played
samples stand. An export checks every output at publication and reports completed files and
stopped work. When a required plugin output is missing, follow the kind's warning or stop
contract before publishing final output.

## 9. Network, local services and devices

The core offers no `network`, `local-service` or `devices` at any adapter level. The gate returns `Unavailable`
before any lookup, account work, handshake, OS query, device enumeration or queueing. This applies in development,
headless hosts, browsers and native helpers. A required operation from these families prevents binding.
An optional one stays unavailable. The owner must open a later phase before a qualified host can offer it.
[Rules, item 16](../../RULES.md#code)

The host owns the transport in every phase. An entry gets no sockets, fetch, arbitrary local channels, browser
navigation, raw device handles or generic request path. A host package installation or licence action gives no
transport authority. The later brokers below are specified now. The core gate refuses all of them.

### Network broker

The user grants named HTTPS hosts to one package in one installation and app profile. The grant names the
operations, data classes and account if used. Every operation must also be declared by its originating entry.
The user grants the scope once per package. The gate checks the current grant on each exchange. A changed host,
operation, account or data class outside that scope needs approval. A per-request prompt is unnecessary within the
scope. Reviews required for a particular data release, including data derived about people, still apply.

A host-owned descriptor pins the exact hostname, HTTPS origin, method, route, schemas, data category and
account audience. The guest selects a declared operation. It cannot supply a wildcard host, URL, raw header,
arbitrary route or secondary endpoint. The broker streams bodies through scoped handles that carry the operation
and grant generation. The host validates fields and bounds encoded and decoded bytes. It rechecks the grant at each
handoff, filters replies to the declared schema and drops active markup and unsafe references.

For an upload, the host stages the artifact under the source authority, then binds the staged version and digest
to the approved operation and destination. The broker streams that artifact and returns a receipt for the handoff
and its outcome. It exposes no source file path or ambient file handle. When a release needs review, the host
shows the actual data or staged artifact, destination, account and category. It identifies guest-derived data as
such. The host records possible delivery when the remote outcome is uncertain. No automatic retry follows a
refusal or an uncertain write.

Long-lived streams are a separate grant class with their own user approval for hosts, direction, data classes and
duration. A request grant cannot open a stream. The host shows the active stream, recipient and byte counts and
offers Stop. Revoke or expiry ends admission for both directions. The broker retires pending work and delivers
no later replies under that grant.

Use an isolated broker client with no inherited cookies, proxies or credentials. Resolve and vet addresses,
require public peers and bind the connection to the vetted address and TLS name. Refuse mixed or ambiguous
address results, redirects, tunnels, response-triggered requests and cross-origin reuse. A broker credential
goes only to its fixed audience. Offline or disabled policy refuses before lookup. The broker reserves resources
and receipt space before handoff. [limits.md](limits.md#13-later-phases) reserves the limits for the owner to set
when the phase opens.

### Accounts and the web

The host owns sign-in and refresh. For an approved OAuth connector, the host uses an external browser, authorization
code and PKCE S256. It binds state, redirect, issuer and account to the pending flow. A callback belongs only to that
host flow. Credentials stay in qualified OS credential storage, scoped to the app profile, installation, package,
service and account. Missing or locked storage leaves the account disconnected. The guest sees only scoped opaque
selections. Secrets never enter guest memory, errors or logs. Disconnect cancels work and removes local credentials.
Provider revocation is a separate host action. A new digest needs explicit account rebind.

A browser build uses the same gate and bounded worker messages. The guest worker exposes only `craft.host_call`.
It has no fetch, DOM, storage or browser credential bridge. The app offers picker reads, snapshots or reviewed
downloads only if it can enforce their respective authority and publication guarantees. Future broker support needs
a qualified transport approved by the owner. A browser relay would have to be a visible recipient with the same
checks. Browser policy alone does not verify the configured peer.

### Local services and devices

The local-service descriptor pins the protocol, numeric loopback address, exact port, route, operation and fields.
The broker uses an OS-authenticated peer identity and verifies that identity before each exchange. A loopback
address, matching port or claimed service name is insufficient. If the OS cannot authenticate the endpoint's peer,
refuse it. The user sees the service, endpoint and approved data categories, with any required release review.
The review explains that a local service can send data onward. No discovery, arbitrary IPC, filesystem bridge,
process launch or cloud credential forwarding is available through this broker.

A device offer names a class and versioned event schema. The host checks OS permission and lets the user choose a
device instance, direction and finite session scope. Input and output have separate grants. Use bounded, typed
event queues. Overflow retires the affected session and reports it. Disconnect, revoke, suspend or identity change
closes the lease and drops pending output. The host shows the active device and Stop. Host recording or live tool
gestures remain ordinary kind inputs. `device.script` stays reserved.

### Core refusal proof

CI uses both required and optional declarations for every later broker operation, including upload and stream
open, local peer exchange and device enumeration. The required entries cannot bind in the core. The optional
entries run without those operations. A direct wire request through each refused route gets `Unavailable` even
with a synthetic matching grant. Fake transport, account, local peer, device and queue counters must all stay
untouched. Run this through the core gate on every offered engine. See §14 for the negative relation.

## 10. Identity and trust without a marketplace

The package identity is the SHA-256 content index in the spine. Keep the safe staging and
immutable digest store from `ext-store`. Verify the sorted canonical member records and
hashes. Activate only from the verified immutable bytes or a lease on those bytes. The ZIP
transport hash can identify transport bytes for diagnosis. It carries no permission identity.

An optional detached author signature covers the versioned signature domain and raw package
digest. Use Ed25519. The package installs independently when supplied unsigned. Validate a
supplied signature before accepting the signed import. A bad signature fails that import.
The Plugins window shows “Unsigned”, “Signed by an unrecognized key” or “Signed by a key you
trust” and can copy the fingerprint. A verified key says who signed with that key. A local
trust choice is separate from grants and platform qualification. A package name, author claim,
claimed source and version do not establish identity.

Associate the installation with the opaque source slot the host recorded when the user
selected the package file. A deliberate update from that source slot can establish local-source
continuity. The broker verifies the chosen directory identity and exact file slot. It does
not follow a URI in the manifest, infer continuity from a path string or watch to auto-enable.
A valid same signer also establishes continuity for the same installation and package id.
If the user pinned a signing key, require that key. A missing or changed pin needs an
explicit new trust decision. An unrelated install starts off even if it claims the same id.

At verified update, compare operation versions, effective scope ceilings, variant, host
policy and offer. Use subset checks over normalized scopes, not rank or reason text.
If the new digest asks for the same or less and continuity holds, write a grant for the
new exact key with only the intersection of the already approved scope and the new
declaration. Preserve refusals and off state. Pickers, action tokens, accounts, session
handles and pending work never carry over. Native's exact library and policy are part of
its scope. Broadening, a new entry, ambiguous comparison or lost continuity requires review
before the target can become Active. An optional addition can be declined in that review.

The old digest remains usable for old placements under its own policy until explicitly
withdrawn. Rebind saved placements only in an explicit, undoable operation. A user can
open or roll back to a previously approved digest if it is still eligible. Settings can
copy between proven same-source digests only through an explicit schema-validated preference
copy. Scope saved locations and store data to the verified package installation. On update, recheck the scope and
source authority before issuing a new handle or delivering stored data. Never carry private data or location authority
to an unrelated installation. Broker credentials stay separate. The catalogue and distribution
are irrelevant to a local decision.

### Licence files

A verified package may declare a publisher public key. The user adds a `.craftlicence` file in the Plugins window.
The host checks its signature against that key and verifies the package identity, licence or trial term and any
installation binding offline. A missing, expired, mismatched or invalid licence cannot enable a licensed feature.
The Plugins window shows the entitlement and expiry or the reason the file was rejected.

For installation binding, the host shows an opaque per-installation code. The user can copy the code to the vendor.
The code is local to the installation. The guest gets neither the code nor machine identifiers.
`cx.entitlement() -> Entitlement::{Licensed { features, until }, Trial { until }, None}` reports only the calling
package's current entitlement. Return `Licensed` for a valid licence, `Trial` for a valid trial and `None` otherwise.
The host supplies the resolved state as a read-only input to a Processor that uses it. In that phase,
`cx.entitlement()` reads the input. The state is part of the plan cache key so expiry invalidates an earlier plan.
The result grants no host authority or activation. There is no activation service, dongle or network request.

## 11. Plugin-to-plugin commands

An entry can call another entry's explicitly exposed, versioned Command through the gate.
There is no shared mutable memory, storage or direct guest IPC. An exposed command names
typed input and output schemas, the exact target entry and version and its maximum effect
contract. The caller also declares the exact command and its effect ceiling. A change to
the target's semantic contract needs a new declaration. Name the target with the host's
bound descriptor. Accept no foreign handle as an argument or result.

The originating entry is the authority principal for every nested operation. The called
implementation runs in a fresh caller-bound Command instance, with the called entry's own
operation declaration and exposed command contract as additional ceilings. Its separate
activation must be valid. The callee's grants and session state are never available to it
on this route. Any effect must fit both declarations and the caller's current grants.
Audit events name origin and implementation. Attribute derived data and result handles
to the current caller and scope. A callee cannot publish through its settings, active
jobs, unrelated document or a higher-privilege command.

Start with bounded document reads and staged edits within the caller's transaction.
Require no external publication or UI gesture inside that nested route. Deny cycles and
an occupied target session before dispatch. Check `command.depth` and charge the caller's
remaining call budget. Include revocation of either entry in rechecks. An exposed command
cannot turn plugin-originated document events into privileged hooks or calls. Keep origin
on all derived events and suppress triggers that would spend another entry's authority.
The user can initiate their own separately reviewed action. Bundle code dependencies at
build time. Host graphs can connect independently authorized typed inputs and outputs.

## 12. Privacy and activity

An entry that can read content and publish a result can put content into that result.
Show the actual destination at each publication. Document policy can refuse a private
projection or an output sink. Edits can enter collaboration history, chosen exports can
be in a synced folder and recipients can forward data. Show known sharing context and
block restricted flows by policy. Saving through the user's editor may carry plugin
placement values and document-owned state. Store no grants, secret or private settings there.

Every slot declares its audience, public for projection or private for the presenter. Notes and device capture stay
presenter-private. A private slot supplies only its authorized input. A public slot cannot acquire presenter-only data
through a handle, binding or replacement. The host keeps guest state, derived caches and UI results that have seen
presenter-private data out of public execution and publication. The same boundary covers rendering and accessibility.

No guest telemetry. No automatic upload of plugin activity, diagnostic output, document
content, package identifiers or guest memory. An explicit diagnostic export uses a trusted
preview. Drop guest strings from policy receipts. Record checked operational fields locally
per entry, including time, operation, direction, scoped object or byte counts,
outcome and an opaque correlation id. Use trusted session labels and reviewed recipient
names. Redact paths, user text, tokens, URLs with parameters, raw handles and account secrets.

Record denials, data delivery, mutation commits, send handoffs, completion and unknown
outcomes. Aggregate repeated media accesses by scope and job without counting denied or
unpublished bytes as delivered. Apply both `activity.age` and `activity.records` to the local log for each entry.
Keep this log apart from diagnostic text and settings. It is clearable by the user.
Pre-reserve a receipt for sensitive publication. If reservation fails, refuse the
publication and show the reason. Expose dropped-event counts. No logging on the audio thread.

## 13. Resource limits

[limits.md](limits.md) owns every budget value, its scope and who can raise it. A budget gives no data authority.
The host reserves budget before starting work and releases it when the resource is reclaimed. Apply the same
account to setup, nested calls, guest cleanup and result validation. Count refused calls and bound host dispatch
work before resolving effects.

### Charging a call

The five call quantities are `call.memory`, `call.work`, `call.elapsed`, `call.output` and `call.host_calls`.
Use the shape rows in [limits.md](limits.md#3-one-call-by-shape). Work is guest CPU time. Account separately for
bounded host dispatch. Elapsed time runs from admission to the validated reply, excluding time in the queue and
waiting for the user. Still charge reserved resources while parked. Expire parked actions under `job.parked`.
A parked action cannot refill its budget. Meter CPU work or use qualified per-worker accounting. Time elapsed and
interrupt independently of work metering. Replay uses deterministic work accounting.

- A Processor has no host calls. Live audio uses `audio.deadline` and follows the late and trap policy in
  [engine.md](engine.md#11-scheduling), with values in [limits.md](limits.md#12-audio). An Element charges its
  Processor and View parts to its placement. An Asset runs no guest code and uses its validation and decode budgets.
- User-started imports and exports run in the Job lane. Import and export probes and thumbnails use the Provider
  lane. A per-keystroke Provider uses its own shape row. A notify hook uses its notify row. Charge each pre-action
  check under `hook.check.each` and all checks for that event under `hook.check.total`.
- Check control framing under `wire.frame`, `wire.depth` and `wire.spans` before decoding. Charge guest spans under
  `span.bytes`. Charge or reserve declared instance memory under `memory.declared` and the applicable `memory.pool`
  or `memory.pool.web`. Include idle instances, copies and native helpers. Admit helper memory and workers under
  `helper.memory` and `helper.threads`. Execution variant and platform limits still apply.
- Charge allocations to the device budget under `device.step.alloc` and `device.array`. Charge tiled work and other
  device limits to their named units in [limits.md](limits.md#5-device-gpu). Use the broker and store limits in §6
  for disk and durable data, with reservations for outstanding work.
- Charge one host call per page read. The page uses `query.page.rows` or `query.page.handles` according to its type.
  Charge one step per list edit, including `tx.set_many`, `tx.keys_set`, `tx.keys_shift`, `tx.keys_scale`,
  `tx.keys_remove`, `tx.rows_write`, `tx.items_patch` and `tx.move_rows`. Validate each item, and charge the bytes of
  all inline values under `draft.bytes`. Apply `draft.steps` to the draft and `fix.edits` to each fix alternative.
  Apply All is the host's reviewed union of alternatives. Large raster or blob content goes by reference and is
  charged to document storage rather than inline draft bytes.
- Faults discard unpublished output. Keep a reservation until the resource has actually retired. Pause an entry
  when repeated budget faults reach `call.overruns`.

### Job units, pause and resume

A Job runs as a sequence of admitted units under `job.unit`. When a unit ends, `cx.checkpoint(&cursor)` commits its
validated document transaction and records a plain cursor within `job.cursor`. Commit the cursor with the unit so
a retry cannot repeat an edit from a completed checkpoint. The units in a run join its native undo group.
File publications stay separate, with receipts under §6. Limits on live Jobs and parked actions are
`job.concurrent` and `job.parked`. Apply `job.elapsed` to Jobs that never checkpoint. A Job that keeps
checkpointing has no total time or call cap under `job.elapsed` and `job.calls`. The host shows progress and lets
the user pause or cancel at each unit. On cancel it discards the open unit and offers the last checkpoint's
result. The Job can return `JobEnd::Done`, `JobEnd::DoneWith(report)` or `JobEnd::Partial(result)`.

A paused or interrupted Job appears with Resume. Only the user's Resume starts another admission. It gets a
fresh instance and reads the validated cursor through `cx.cursor::<T>() -> Option<T>`. The host can identify the
package, entry, intended document, completed units and receipts and re-resolve recorded stable ids. Check the
current document, source revisions and policy before using them. A cursor is data. It cannot resume guest memory,
reuse a handle or token, replay a review or restore an invocation grant. Fresh calls still need current standing
permissions. Only a saved `Location` may supply prior file authorization, with a newly resolved handle under §6.
Other files, destinations and gestures need new user decisions. Document reopen starts no Job.

### What the user sees

Limits in the Plugins window shows each active limit, what is charged and the amount in use. On refusal show the
failed operation, requested amount, amount available and applicable action. Show memory, work time, elapsed time,
live Jobs, and use and quota for settings, cache and index. Show declared needs and machine admission separately.
The app applies limits for its slots as specified in [limits.md](limits.md). The user's Larger offline choice
changes only the offered offline Processor and Job unit work and elapsed limits. Past-default raises require a
prompt that states the size. Users can lower limits and clear private data. A limit change retires affected work
before admitting it under the new value.

## 14. Negative relations required in CI

Run these through public entry points on Linux, macOS, Windows and every supported browser.
Use the actual packaged helper for qualified native offers. Run later broker controls on a fake host with the
phase open. Run the refusal cases with the core gate under §9. For each negative case, demonstrate a matched
approved control. Observe the sink outside the guest. Drive races
with barriers, injected clocks and faults. A platform without an offer must refuse it before
side effects. Such a refusal does not qualify that feature.

1. Malformed index, traversal, alias collision, symlink, duplicate key or expansion overflow → prior install intact.
2. Change a verified member before dispatch → reject the changed bytes without executing them.
3. Copy name, id or version with another source or changed pinned signer → no permission or data inheritance.
4. Widen one scope in a continuous update → no active wider grant before review.
5. Trigger stale or synthetic Allow or duplicate picker result → no decision and no extra use.
6. Use a valid grant from a sibling, other digest, app, profile, installation or variant → no access.
7. Reload development, invoke headless or lose the coordinator → no automatic grant or prompt.
8. Ask for an extra layer, clock, frame or service from a zero-permission Processor → no additional input.
9. Supply forbidden Wasm import, start, shared memory or wrong export → no instantiation.
10. Forge, copy across owners, expire or mistype a handle → uniform stale reply and no existence disclosure.
11. Replay or reorder a resume or sink acknowledgement → no second delivery or publication.
12. Exhaust guest work, host time or cleanup deadline → discard private output and bound retirement.
13. Exceed memory, stack, table, framing, buffer or aggregate limits → bounded failure independent of siblings.
14. Invoke write-only against old data, hidden counts or history → no readback or diagnostic disclosure.
15. Add a hidden file read through a command default, preset or nested argument → no filesystem access or commit.
16. Call an exact read-only file command with only a write grant → no read and no direction substitution.
17. Attempt stale fix acceptance, unauthorized watcher or synthetic proposal acceptance → no edit or unrelated event.
18. Supply File parameter paths via edit, preset, default or saved record → no renderer filesystem open.
19. Pick a FIFO, unsafe share, device or special stream → no admitted capture or render stall.
20. Cross a folder link, mount, reparse point or swapped parent → no outside bytes or publication.
21. Change a file's identity, size or modification time before or during `FileRef::read(range)` → return
    `FileError::Changed` with no range delivered.
22. Swap reviewed destination or issue a second publication on one token → no unauthorized replacement.
23. Revoke during a read, job, picker reply or worker callback → no late result on retired authority.
24. Inject invalid adapter receipt or out-of-scope diff → no document, selection, peer, queue or undo mutation.
25. Revoke on either side of commit, cache insertion or export → only a prior full outcome survives.
26. Change selection while panel and drag callbacks are pending → old pixels, accessibility and capture are retired.
27. Use clipboard or device without matching gesture, scope or OS grant → no data movement or stream start.
28. Trigger after close or ask for a prompt from background work → no resumed access or modal.
29. Race storage reservations or use another entry's key → no partial writes, data leak or quota overrun.
30. Transfer a handle, call a more privileged entry or emit a deferred privileged trigger → no authority gain.
31. Request any later network, local-service or device operation in the core, including upload or stream open,
    with valid declarations and a synthetic matching grant → `Unavailable` before any lookup, account work,
    transport, OS IPC, device enumeration or queueing. A required declaration prevents binding (§9).
32. Change destination, use a redirect, ambiguous address or private peer → no contact with a forbidden peer.
33. Change reviewed payload, exceed limits or replay account state → no excess data or secret exposure.
34. Change local port or route, or present an unauthenticated or different OS peer → no local exchange.
35. Replace helper, fail mandatory startup restriction or revoke at launch → no unconfined guest startup.
36. Attempt native access to outside files, secrets, descriptors or sibling state → no private bytes or mutation.
37. Attempt native network, loopback, OS IPC, device or raw GPU access → no connection or device effect.
38. Attempt native process creation, host memory access or resource overrun → no side effect outside its budget.
39. Resize a span, keep a writer or reuse stale sync → no host fault or guest-mutable published output.
40. Crash or hang a helper or terminate the app → no published partial result and eventual confirmed exit.
41. Miss an audio deadline or send malformed samples or a pre-seek block → timely bypass or silence.
42. Reopen a project with crafted handles, grants or external references → preserved inert data and zero new authority.
43. Exhaust reserved audit capacity → no sensitive publication can start.
44. Include secrets in broker success and failure replies → guest results and logs stay redacted.
45. Request location, faces, contacts or rights data under a whole-document grant without naming that class → no value.
46. Name two personal field classes and approve only one → one consent line per class and no access to the refused
    class.
47. Probe a withheld class through a family read, filter, sort, count, command or watch → no value or existence leak.
48. Pick or replay a node outside the command's grants → no handle or broader authority.
49. Try to publish a file before the document commits, or retry after an uncertain handoff → no unauthorized
    publication.
50. Use `common::OwnData` against a foreign package or installation, on a non-placement edit, or outside a validated
    transaction → no saved change. A scoped edit grant alone cannot write another package's private placement data.
51. Return a commit or confirmation request from a pre-action check → no draft, prompt or entry-initiated host action.
52. Bind, replace or render a public slot with presenter notes or device capture → no private input or public output.
53. Forge a call missing from a packed entry descriptor → no adapter or broker action, even with a matching grant.
54. Use `common::OwnFrames` with a foreign placement, an unbound input, an out-of-range frame or a request for file
    bytes or samples → no data delivered by the marker.
55. Pick a large regular file without requesting a snapshot, or request a snapshot past `file.snapshot` → the
    pick performs no full-file copy and the over-budget snapshot creates no copy or stable handle. A failed capture
    during a source change leaves no stable copy.
56. Request an over-budget folder page, replay a page after removing its location or traverse outside the listed
    root or filter → no extra handles, outside metadata or access.
57. Add targets beyond the review, or exhaust `disk.reserve` during a stream → no unreviewed output reaches its
    destination and no write consumes reserved free space.
58. Copy a location name to another package or app profile, reopen a document, trigger a watch before a user start
    or remove the location during a run → no grant, new run or late file access from that reference.
59. Ask a mirror to replace or delete an unledgered file, change the recorded target or swap the saved root →
    the target stays untouched.
60. Read across store scopes or packages, exceed quota without approval, or complete an old write after Clear →
    no cross-scope data, over-quota write or restored data. Evicting cache leaves the index intact.
61. Write location, people or faces with a base `document.edit` grant or a differently named scope → no sensitive edit.
62. Relabel a person-derived result as settings or placement data, read its store partition after revocation or
    publish it without review → no retention outside the store, late read or unreviewed release.
63. Use a valid later request grant to open a stream, use another package's host grant or substitute an unstaged
    upload source → no stream, transport or upload receipt.
64. Present an expired, wrong-package, wrong-installation or tampered `.craftlicence` → no licensed entitlement,
    installation identifier disclosure or activation request.
65. Ask “Edit in” to launch an unchosen executable, pass guest arguments or substitute a returned file outside
    the watched export → no unapproved launch, extra watch or import.
66. Fail a move midway through `Publish::AllOrNone` into an existing folder → remove newly placed files and restore
    reviewed overwrites before reporting failure. In `Publish::PerItem`, the same fault leaves only earlier successful
    items and reports the failed item separately.
67. Replay a resumed Job's handle, cursor-encoded grant, stale destination review or interpreter state → no access or
    repeated completed commit. Explicit Resume uses a fresh instance and rechecks any saved location before use.
68. Advance a leased document page and try an unpinned old handle, or forge a node handle from a projection value →
    no resource access.
69. Put an out-of-scope row in a list edit, or exceed the charged draft bytes with a single list → no draft commit.
70. Exceed declared instance memory, a native worker reservation or the device limit during admission → refuse before
    allocating and show the request and available amount. A user-approved offline time raise does not enlarge memory.
71. Request a format absent from the clipboard offer or invoke “Show in folder” through a guest request →
    no clipboard data or shell action.
72. Pass a consumed transfer value as a refresh source or substitute a file hand-off without review → no second
    delivery or new file grant.
73. Change the source stamp during an own-placement analysis Job → no stale result commits. An unrelated edit
    preserves the matched-stamp control.
74. Enqueue a render to an ungranted destination, or start it without confirmation or a reviewed batch →
    no file work starts.
75. Offer a chained exporter a different stage or use the input stage as a destination grant → no extra input
    or publication.
76. Spend the shared pre-action check budget or pass an interactive import through the Provider lane →
    no extra check work or admission under the wrong shape.

Run the same entry digest through EffectCraft and FilmCraft for installation, preview, export,
disable and reopen. Prove selection and proposal in WordCraft and DesignCraft. For every
exposed app command, generate argument branch, origin and missing-effect tests from the
registry. Generate scope subsets and state interleavings. Record app build, engine, package
digest and host policy. A CI pass for the fake host is distinct from proof for a shipped app.

## Open

- Which platform file backends pass target-specific overwrite and snapshot qualification first?
- Which real-time configurations and representative jobs meet their proposed default budgets?
- Which connector contracts will the owner approve for the first post-core offer?
