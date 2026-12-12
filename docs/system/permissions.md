# Permissions, consent and enforcement

API 4 specification. Nothing specified in this chapter is built yet.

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
| Send or receive a transfer | One reviewed typed value, between the named apps. |
| Replace a panel | The exact replaceable panel the user chooses. |
| Revoke access | Close that access and stop work that used it. Other entries retain their decisions. |

The durable grant key is `(package digest, entry id, app id, profile id)`. The grant belongs to the
local installation. Its scope records the execution variant where relevant. Every invocation uses
the exact digest, entry, app, profile and current decision generation. An install with a matching
name, another entry in the same digest, another app and another profile each start from their own
decisions. The decision includes the maximum approved scope. The host offer, kind, phase, current
document and resource lifetime narrow what can happen now. A grant for one family conveys only
that family's operations.

The families are `document.read`, `document.propose`, `document.edit`, `media.read`, `files`,
`clipboard`, `network`, `local-service`, `devices`, `transfer`, `background`, `ui.replace`
and `native`. **None** is an empty permission list. Scope details live beneath these rows in the
window. A kind can offer narrower features, such as a provider that reads text and returns findings.

With no permissions, an entry can compute on the input the host hands it, draw its own UI,
read its verified package resources and keep quota-limited private settings. It receives the
parameters and the input events its slot defines. A Processor has no host calls. It receives
bounded inputs during dispatch, including any eligible settings expressed as evaluated
parameters. A zero-permission entry has no ambient access to the document, unrelated inputs,
screen, files, clipboard, devices or services. The switch itself enables it without a consent sheet.

- **Glow.** A `raster.effect@1` reads the layer tiles and halo in its bound input and returns pixels.
  The host can run its blur and composite plan in EffectCraft or FilmCraft from the same package.
  The Permissions page says “Uses only the input and controls you give it.”
- **Grammar checker.** A `text.checker@1` declares selection-scope `document.read` for selected text
  and `document.propose` for findings and suggested fixes. Enable approves both in WordCraft.
  The app shows each fix against the exact source revision and commits only a fix the user accepts.
  The same package needs its own decision in DesignCraft. It works offline.
- **Batch exporter.** A Job declares `document.read` for export metadata, `media.read` for the
  selected clips, and `files` for a write batch. The user picks the destination and reviews the batch.
  The app shows every committed file if the job is stopped halfway. A sibling glow can use none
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
| None | Bound input, own UI and private settings | “Uses only the input and controls you give it.” | Low | Never |
| `document.read` | Selection or whole open document, allowed field set | “Read the selection in the open document.” or “Read the open document.” Show each named personal field class on its own consent line. | Medium / High | On enable |
| `document.propose` | Open document, kinds of findings and fixes | “Suggest changes for you to review.” | Low | On enable |
| `document.edit` | Open document, selection or whole document, allowed edit types | “Change the selection in the open document.” or “Change the open document.” | High | On enable |
| `media.read` | Selected or explicitly bound media, channels and range | “Read [pixels / frames / samples] from [scope].” | High | On enable |
| `files` | Read a picked file, save to a picked destination, or list/read/create in a picked folder | “Read the files you choose.”, “Save to the destinations you choose.”, or “Allow [actions] in [folder] until you close this document.” | Medium for picked reads, High for writes and folders | Picker for the action or folder |
| `clipboard` | Read and/or write named formats | “Read [format] when you paste.” or “Write [format] when you copy.” | High for read, Medium for write | On enable |
| `network` | Named HTTPS hosts, reviewed operations and data | “Send [data category] to [host] for [operation].” | High | On enable, with the host list |
| `local-service` | Named service, exact loopback port, operation and data | “Send [data category] to [service] on this computer, port [number].” | High | On enable |
| `devices` | Named class, direction and event types | “Receive [events] from a [class] you connect.” or “Send [events] to a [class] you connect.” | High | On enable |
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
change global app preferences.

Only session entries of the placement's package may write its placement data, in a transaction with `document.edit`
covering that placement and edit operation. The gate checks the typed schema, version and payload limit. The host
supplies the committed value to the Processor as a declared input. The Processor needs no permission for that input
and has no placement read or write call. See [placement records](persistence.md#2-the-placement-record).

### `media.read`

`media.pixels`, `media.frames`, `media.samples` and extra input requirements in a validated
plan need this grant. The scope identifies user-selected or explicitly bound media in the open
document, permitted channels, time and region bounds. The approved sheet names the media
coverage, such as “the clips you select” or “the layers you assign to this effect.”
The host checks each dependency before it materializes pixels or samples. The call's own
declared input, including its kind-defined halo and time window, stays within the bound input
contract. An expanded request for unrelated items or beyond that window goes through the gate.
Media authority does not reveal a filename, obtain an asset's original file bytes or grant reads
of unrelated metadata. Metadata queries use `document.read`.

### `files`

`files.pick_input`, `files.pick_output` and `files.pick_folder` initiate host UI with an eligible
gesture. `files.read`, `files.list`, `files.stage` and `files.publish` then need an appropriate
live picker grant and typed handle. A picked input authorizes reads of its captured bytes.
A picked destination allows the reviewed publication. A folder grant states list, read or
create, the file filter, recursion and expiry. Read and write scopes stay independent.
There is no arbitrary path, directory deletion, shell open or implicit access to adjacent files.

### `clipboard`

`clipboard.paste` and `clipboard.copy` need the approved direction and content type plus the
host's fresh Paste or Copy gesture for that entry. The host offers each as a named UI action.
The gesture authorizes one operation. Enable alone cannot cause polling, reading past entries,
foreign rich-format expansion or clipboard writes on a timer. The broker projects and bounds
the payload and handles OS access itself. Start with plain text up to 1 MiB per action.

### `network`

`service.request` names a reviewed operation for a declared HTTPS host. The broker constructs
and sends the request. The grant states the allowed operation, data category and account if
used. Host UI reviews the actual outgoing value as specified in §9. No raw network, wildcard
host, implicit secondary endpoint or local peer is in this scope. Currently unavailable.

### `local-service`

`local_service.request` reaches a reviewed local endpoint through a separate broker.
The grant pins the protocol, numeric loopback address, port, operation and peer identity policy.
The approved operation determines the request and response. No arbitrary URLs, port ranges,
local process launch or general IPC are in this scope. Currently unavailable.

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
version at handoff. Cap each transfer at 64 MiB of decoded data. Consumption is once.
No live handle, path, secret, executable dependency,
callback or use of a remote app's commands travels with it. Destination edits need a separate
authorized transaction or the user's explicit import action.

### `background`

`events.subscribe`, `timers.set` and the hook driver admit only the named triggers and rates
approved for this entry. Document triggers stop at close. Document projections still require
`document.read`, and any event data outside that projection stays private. Timer invocations
get no fresh gesture. A job started by the user has its own budget and expiry. An unattended
trigger cannot schedule a privileged action on someone else's behalf or open a consent prompt.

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
registry, gate and private output staging as Wasm. One helper serves a plugin in one document
under one entry authority at a time. Switching authority retires the old helper before starting
the next. Other entries can run as Wasm if the user selected it. An unqualified platform shows
“Native unavailable on this system.” A qualified Wasm variant is a separate UI choice.
See [native execution](native.md).

## 3. Manifest and the SDK

Keep `plugin.json`, its API version and `apps` ranges from `plugin-sdk/src/manifest.rs`. API 4 declares requirements
per entry. Authors register entries with the existing `Plugin` builder and `craft_plugin::export!(plugin)`. The builder
type-checks each registration against its kind trait. `#[derive(Params)]` supplies the parameter schema.

On the author's machine, `craft-ext build` runs the built module's descriptor export once in the engine with no host
call served. The build runs `craft-ext check` and validates the descriptor, including the operation set, permission
rows, extensions, parameter defaults and entry ids. `craft-ext pack` writes the validated descriptor into
`plugin.json`. Hosts, installers and `craft-ext inspect` read the packed manifest without executing package code.
There is no runtime description phase. The runtime gate enforces the manifest even when the module sends requests
that contradict its descriptor.

`craft-plugin-wire` owns the operation schema and family IDs. Each operation descriptor declares
its version, phases, argument and reply types, possible effects and scope schema. The generated
SDK exposes typed access to it. Per-app command metadata comes from the app's published offer
and carries the same fields plus an exact command id. Its version and policy fingerprint bind the
command's argument semantics. Examples below omit unrelated package and kind fields.

```json
{
  "api": 4,
  "entries": [
    {
      "id": "com.example.linecheck/grammar",
      "kind": "text.checker@1",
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
localized text, capped at 240 Unicode scalar values. SDK defaults describe the known operation.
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

The SDK derives the family and action from the entry's typed operation set. A kind's declared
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
    Network(ServiceScope),
    LocalService(LocalServiceScope),
    Devices(DeviceScope),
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
2. **Granted.** Find a live decision for every effect. Match the principal, installation,
   execution variant and generation. Picker, transfer, gesture and replacement actions use the
   forms of approval listed in §2. A request to open a picker checks entitlement to ask only.
3. **In scope.** Intersect manifest, offer, document policy, grant and handle scope. Check each
   target, field, channel, direction, time, region and operation bound. The scope of a batch is
   the set of its individual effects. An empty scope contains no targets.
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

A command can ask for a point, a node, a distance or a choice through host UI. Each answer is invocation input and
uses no separate permission family. Point and distance questions require the `prompts@1` kind extension. When an
answer carries a document handle, the host checks the entry's declared operation, live grants and document scope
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

A wire handle is a 128-bit random nonce. The host generates nonces with a system CSPRNG,
checks uniqueness and never recycles one in a live table. The channel selects a table.
The wire type says which handle kind the operation expects. Deserializing bytes makes a
selector, with zero authority until the gate matches it to a live row. A row carries
principal, resource identity, revision, action set, scope, dependency generations and expiry.
Cap each table at 4,096 live rows and 65,536 issues over its lifetime. Track issued nonces
within that reservation. At exhaustion refuse new rows and retire the table at the next
safe invocation boundary. Renewal cannot extend a grant or reset the enclosing budget.

| Handle | Host identity and scope | Lifetime |
|---|---|---|
| `Handle<Node>` | Document instance, stable node id, revision and permitted fields/actions | Invocation or filtered document subscription. Retire on close, deletion, relevant revision or selection change. |
| `Handle<Asset>` | Managed asset identity, content digest and allowed representation | Bound document revision or invocation. Retire on replacement or authority change. |
| `Handle<FileInput>` | One broker-owned immutable snapshot, fixed extent | Consuming invocation or an explicitly reviewed bound asset installation into the document. |
| `Handle<Folder>` | Held root object, filter, direction, batch limits and recursion | Current document session only. Forget closes admission immediately. |
| `Handle<Destination>` | Approved parent and output slot, reviewed publication mode | One publication by the admitted invocation, including a checked job handoff. |
| `Handle<Buffer>` | Host allocation id, layout, non-overlapping range, access and generation | Call, or a host-owned compute dependency transferred to an admitted call. |
| `Handle<ActionToken>` | Gesture, picker answer, transfer or parked call with a matching sequence | Single use. Ends with cancellation, expiry or context change. |
| `Handle<AccountToken>` | Broker account selection for this operation and entry | Until the call ends or account access is revoked. The secret stays in the broker. |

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
spine's exact package and entry pin. The format stores no handle, token, privilege or OS grant.
Host relink hints are inert. Opening a project preserves data and displays fallbacks. It does
not start a guest, walk paths, resume jobs or recreate handles.

When a placement is later used by the host, verify its exact entry and current approval,
resolve identities inside the admitted document scope, check the immutable asset digest and
issue fresh handles for that call. A project-owned embedded asset may be supplied as a
kind-defined input after the host has validated it as document data. A saved external binding
whose local authorization is absent shows Relink. That action runs the picker. Stable identity
lets a reference round-trip. Current policy and the host-bound input contract determine access.

## 6. Files and private data

The broker owns every OS object. No guest operation takes a path, relative pathname, URI,
directory entry name or OS descriptor. Picker requests take file kinds, multiplicity and
read/write mode. A result can include a bounded base display label. Later operations address
typed handles. Names proposed by a batch are display suggestions. The trusted sheet and
OS picker determine actual target names. Package assets use manifest resource ids.

### Inputs and folders

1. The trusted picker records the principal, intended direction, choice, expiry and action.
   Headless jobs can use a live decision admitted by a trusted host action in their current
   work flow. They cannot open an unattended picker or turn a command-line string into a grant.
2. A bounded broker worker obtains the chosen object. Validate local regular-file type, opened
   identity, size and provider semantics before reading. Refuse FIFOs, devices, named pipes,
   unsupported shares, aliased or special streams. On a folder grant, process entries relative
   to the held root and refuse links, reparse points, mount escapes, multiply linked objects and
   replacement races. Grant list, read and create independently. Enumeration yields only bounded
   matching handles. Never reopen a string from a manifest, archive or document.
   Keep app-owned policy, credential and executable install stores outside the broker's offer.
3. Copy into a bounded private snapshot while hashing precisely the captured bytes. Verify identity
   and detect changes during capture. A strong source-revision contract requires a snapshot-capable
   source. Other imports are captured bytes with that digest. A refresh captures again.
4. Return a read handle or create a validated managed asset. The render lane receives immutable
   pixel or byte inputs from the host, keyed by exact content identity. The broker cannot run from
   a render or audio callback. A hung worker loses the call and stays charged until reclaimed.

Initial picked inputs have a 512 MiB cap per file and 1 GiB per action. The kind sets stricter
decode and representation caps where needed. A folder grant begins with depth zero, at most
1,000 matching entries per enumeration and a named extension and media type filter. An offered
recursive scope has a fixed maximum depth of eight, the same total enumeration cap and explicit
UI text. Each read remains bounded and independently checked. Folder create operates on
reviewed outputs and defaults to create-new. The platform offer excludes any provider that
cannot prove confined acquisition and publication under rename races. A picker grant to the
app, OS portal permission or security bookmark alone is insufficient for an entry.

### Output

The host stages write-only output, capped by the invocation and user-approved batch. Start
with at most 100 files, 2 GiB per file and 10 GiB per batch. Stream through the job's smaller
working budget. A batch may choose less. Stage privately in the backend that will publish it.
Verify actual type, size and destination identity before final authorization. Create-new must
use an atomic non-replacing publication. Overwrite requires a trusted preview of the exact
target and a backend that enforces replacement of that target at commit. Offer create-new
when that guarantee is absent. Do not publish to symlinks or swapped parents.

A destination permits one publication. The final gate consumes it with its receipt under §8.
The unit is one file. When a command also edits the document, it stages files through the broker and publishes them
only after its document transaction commits. A failed transaction discards the stages. The document commit and each
file publication have separate outcomes. Report each file as published, refused or failed, not attempted, or unknown.
File failure leaves the committed document edit undoable. Document undo conveys no file authority.
Stop discards any unpublished stage. Codec and importer jobs that only return private buffers
need no destination. The consuming host action checks the picker grant before publication or
a separate app edit before import.

### Package resources, settings and cache

Read package resources from the verified immutable content by resource id and index digest.
Only declared resource members appear to the entry. These reads use bounded decoders for the
resource kind. The local store's package itself is read-only.

Private settings and cache use logical keys and quotas with no separate permission.
Keep typed preferences owned by the host and expose them through `settings.get` and
`settings.set` in the registered phases. Scope persistent settings by the full grant key,
installation and variant. Keys are capped at 128 bytes. Each entry gets 8 MiB, 1,024 settings
keys and 1 MiB per value. The installation cap is 32 MiB per app profile. Reserve before
writing and publish replacement values atomically. A failed write preserves the previous value.
A pure Processor receives typed settings as parameters and cannot use the settings API.

A host-owned evictable cache is separate, capped at 64 MiB per entry and 256 MiB per
installation in the app profile. Put the input identity and authority generation in each
content-derived cache key. Store derived private bytes only in partitions with the same or
narrower lifetime and authority as their inputs. Enforce that rule by labeling the invocation
with all private inputs it receives and restricting which partitions it can write. Treat every
byte it submits as derived from that input set. A session with document or clipboard content
cannot persist arbitrary bytes in general settings. The user can update named preferences
through trusted controls with the host's validated control values. Revocation invalidates
affected partitions before clearing them. Entries get no shared cache or filesystem.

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

The host can offer an ungranted optional scope at first use from a clear user action. Use
the same sentence, exact scope and “Allow” and “Don't allow” buttons. For an action involving
several rows, show all missing standing optional approvals together. Refusal leaves the
affordance unavailable and records the choice. A later prompt requires an explicit retry
from the user or a change in Permissions. Standing approval never supplies a file handle,
clipboard gesture, transfer acceptance, device choice or network send. Those decisions happen
in trusted UI at use. Files use the picker itself, with a heading that identifies the entry
and intended action. No duplicate generic file prompt.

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
withdraws all active access. Stored standing choices can be reviewed on re-enable. Clear
private data deletes settings and cache independently. Uninstall retires work before deleting
the installation's decisions, broker credentials and private data.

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
one-second store polling. Each call records the principal's generation and relevant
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
   subscriptions, UI trees, accessibility data, derived caches and queued results.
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
erased by revocation. A file already published stays visible. An in-flight remote request
can report possible delivery. The activity entry records which stage the host observed.

Cancel a render or Job if a required grant is withdrawn. Drop any derived tile still in
flight. Replace preview with the kind's visible fallback or bypass and show the reason.
Invalidate dependent cache entries before another draw can use them. Audio uses an atomic
generation check at handoff to its ready ring or device callback. Retire queued older blocks.
Use latency-matched bypass or silence without allocation or waiting on a lock. Already played
samples stand. An export checks every output at publication and reports completed files and
stopped work. When a required plugin output is missing, follow the kind's warning or stop
contract before publishing final output.

## 9. Network, local services and devices

The owner's rule is “Plugins have no network access until the owner decides otherwise.”
Core offers at adapter levels L0–L3 exclude `network`, `local-service` and `devices`. The gate returns
`Unavailable` before any handshake, lookup, OS access or account work. This includes
loopback and local IPC. Required future operations make the entry unavailable. Optional
ones leave the rest usable. The same policy applies in development, on the web and in
native helpers. Each family becomes available only in its post-core phase, when approved
by the owner where required and qualified on that host. [Rules, item 16](../../RULES.md#code)

The host owns all transport. An entry cannot use sockets, fetch, arbitrary local channels,
browser navigation or a generic HTTP request. A host-owned package installation action
cannot be invoked as a connector or used to retrieve arbitrary bytes for a guest.

### Network broker

A connector descriptor is trusted host data. Its version pins an exact ASCII hostname,
HTTPS port 443, HTTP method, fixed route, request and response schemas, body category,
account audience and any relevant size ceilings. The manifest can reference only named
connector versions and operations. No wildcard host, dynamic URL, raw header or arbitrary
route. Changes to the descriptor, host, account, projection or operation require a new
choice for the affected scope. The initial offer uses HTTPS connectors with typed reads
and explicit single-action writes. Every request, including a lookup, needs a reviewed
one-use action after the standing grant. There is no unattended send.

For example, the trusted review shows “Send 84 selected words to proof.example for
suggestions.” It names the account, destination and input category and shows the exact
projection. The host builds the payload from an authorized snapshot. The connector entry
gets no mutable shared state, arbitrary request bytes, hidden fields or unrelated sources.
Encode only registered fields with size and value validation. A free-form search term must
come from a reviewed user input or appear verbatim in the review. For any guest-derived
payload, explicitly say “Plugin-generated data may include data this entry has read.”
Show the actual outgoing fields. Only call the payload “selected words” when the host
itself selects and serializes those words. Timing, sizes and method choices can disclose
information even when bodies are typed.

1. Check the declared operation and effective grant. Validate the user's exact outbound
   review and data authority. If offline or administratively disabled, fail before lookup.
2. Use a broker client isolated from the browser and app session. It has no inherited
   proxies, cookies, ambient client credentials or integrated login. Resolve and vet all
   candidate addresses. Require public peers, including after normalization, and reject
   mixed results, special-use ranges, local and ambiguous routes. Bind the actual connection to
   a vetted address and check the peer and TLS identity for the declared hostname.
3. Recheck grant, route, account and cancellation at the send handoff. Disable redirects,
   alternate services, cross-origin connection reuse, tunnels and response-triggered fetches.
   Connect only to the reviewed origin. No automatic retry. An injected token goes only
   to its fixed TLS audience.
4. Bound streaming and decompression. Validate the reply and project it onto descriptor
   fields. Drop active markup and unsafe references. Before delivery recheck authorization.
   Report Sent, Refused, Finished or Possible delivery, with a receipt in the activity log.

Default limits are 2 in flight and 10 per minute per entry, 20 per minute per installation and
20 per minute per account. Count failures before transport. Cap the request at 256 KiB,
the decoded reply at 2 MiB and the exchange at 15 seconds. Lower per-operation limits
apply. Bound encoded input and decoded size separately. Reserve budget and audit receipt
space before sending. Show the active recipient and bytes sent. Offline means immediate
refusal, with no probe, queue, silent fallback, delayed retry or account switching. After an
uncertain write, show the receipt and require reconciliation before a new attempt.

### Accounts and the web

The host owns sign-in and token refresh. For an approved OAuth connector, use the external
browser, authorization code and PKCE S256. Bind state, redirect, issuer and account to the
host's one pending request. Any local callback endpoint belongs to the host sign-in flow
alone. Store refresh credentials in the OS keychain broker under app, profile, installation,
digest, entry, service and account. Use Keychain, user-scoped DPAPI-protected storage or
Secret Service on qualified desktops. Missing or locked storage leaves the account disconnected.
Tokens, signing material, headers and token-bearing errors never enter guest memory or logs.
The host presents account selection and uses opaque scoped handles in the call protocol.
Disconnect cancels work and removes credentials locally. Any provider revocation is a
separate host action with its own outcome. New digests can keep an equal permission grant
on update. They need an explicit account rebind through the broker.

Web builds run guest Wasm in a trusted worker with the same gate and bounded messages.
The engine gets `craft.host_call` only. The worker boot code exposes no browser extension
functions, fetch, DOM, local storage, authentication, arbitrary bridge or ambient browser
credential path. Picker snapshots and reviewed downloads are offered only with the same
authority and publication guarantees. Browser-native network, loopback, broker devices and
native helper execution stay unavailable. A future first-party relay would need its own
visible recipient, equivalently qualified broker and an owner decision. Browser CORS alone
cannot enforce the desktop destination policy.

### Local services and devices

A local-service descriptor pins protocol, numeric loopback address, exact port, methods,
routes, allowed fields and a paired or OS-authenticated peer. Loopback does not authenticate
the peer. Refuse an unpaired service. Show the service, port, operation and actual reviewed
data. Recheck peer identity before each exchange and enforce the same default limits as
the network broker. No arbitrary port, discovery, filesystem bridge or cloud credential
forwarding. A local service may sync the data elsewhere. Show that warning on review.
If the backend cannot prove peer and endpoint identity, the entry can use a picker or a
typed transfer the user initiates.

Offer devices initially for MIDI and control surfaces, with versioned event schemas for
each class. The host performs OS permission checks before connect. The user chooses the device,
direction and scope before a finite session. Show its active status and a Stop button.
Use typed event queues under the host's device driver. Bound rate to 1,000 events per second
and queue length to 256 per direction. On overflow drop the affected session and report it.
Disconnect, revoke, suspend or device identity change retires the handle and queued outputs.
No device files, raw driver messages, arbitrary system control or direct access to a device
callback. Existing bound input from a host recording or live tool gesture keeps the kind's
input contract.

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
copy. Caches, derived data and credentials stay separate. The catalogue and distribution
are irrelevant to a local decision.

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
an occupied target session before dispatch. Cap chain depth at four and charge the caller's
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
unpublished bytes as delivered. Keep 30 days or 1,000 records per entry, whichever is less.
Keep this log apart from diagnostic text and settings. It is clearable by the user.
Pre-reserve a receipt for sensitive publication. If reservation fails, refuse the
publication and show the reason. Expose dropped-event counts. No logging on the audio thread.

## 13. Resource limits

A budget is a ceiling chosen by the host and shown under Limits. It carries no data access.
Charge guest memory, CPU work, host calls, decoded output, storage, queues and staging before
use. Use `plugin-host`'s `Limits`, the Wasmtime limiter and epoch supervision as the base.
API 4 uses one budget across setup, nested requests, guest cleanup and result validation.

| Shape | Working cap per instance | Guest work / elapsed cap per call | Delivered output / host calls |
|---|---:|---|---|
| Processor | 128 MiB | Preview 100 ms / 250 ms. Offline unit 5 s / 15 s. Live audio uses the prepared block deadline. | 64 MiB per span / 0 |
| Command | 128 MiB | 1 s / 5 s | 8 MiB draft / 128 |
| Provider | 128 MiB | 1 s / 5 s | 8 MiB / 64 |
| View | 64 MiB | 100 ms / 500 ms | 2 MiB / 64 |
| Tool | 64 MiB | 100 ms / 500 ms | 2 MiB / 64 |
| Job | 256 MiB | 30 s / 60 s per unit | 64 MiB per chunk / 256 per unit |
| Hook | 32 MiB | 50 ms / 250 ms | 256 KiB / 16 |
| Element | Apply the Processor and View caps to the respective parts | Charge both to the placement | Apply each part's caps |
| Asset | No guest memory | No calls | Bound by validated decode and package budgets |

These are initial qualification defaults. `craft-plugin-wire` supplies control framing caps
of 256 KiB, nesting depth 32 and a checked span count of 64 per message. A document draft
has at most 1,000 steps and 8 MiB. An offline render or Job admits finite units under one
job budget. Default to two jobs per installation, 10 minutes elapsed, 10 GiB cumulative
output and 4,096 total host calls. Parked user action expires after five minutes and does
not refill active work. Allocate from the smaller of 1 GiB or one eighth of available
desktop RAM for outstanding work, with a smaller measured host profile on constrained
devices. Charge idle instances, copies, native helper overhead and GPU work too.
The platform's native process ceilings apply independently. Count refused calls.
Charge settings, cache and large file staging to their caps in §6.

For CPU control, use engine work metering or qualified per-worker accounting and an
independent elapsed deadline. Work charges cover guest instructions plus bounded host
dispatch cost. CPU values are ceilings for accounting on the selected host or conservative
instruction budgets calibrated for that host. Epoch or worker interruption enforces elapsed
limits, with deterministic work budgets for replay. Limit asynchronous work outside the guest.
Audio preallocates its admitted working set and has zero host calls. Count misses outside
the callback. Keep reservations until resources are actually reclaimed. Faults discard
unpublished output. Three consecutive budget overruns in one session pause the entry.

The Permissions page shows the consumed limit, failed operation and recovery action.
Show per-entry memory, recent elapsed work, active jobs and settings/cache usage. Offer
Default and Larger offline for offered Jobs and offline Processors. Larger offline doubles
the entry's work and elapsed limits, with the 256 MiB instance cap and unchanged aggregate
caps. It requires an explicit choice by the user. No enlargement can extend device deadlines
or skip platform ceilings. Users can clear data and lower resource limits. Limit changes
retire affected work before admission under the new profile.

## 14. Negative relations required in CI

Run these through public entry points on Linux, macOS, Windows and every supported browser.
Use the actual packaged helper for qualified native offers. Run future broker contracts
against fake transports and assert zero calls on disabled offers. For each negative case,
demonstrate a matched approved control. Observe the sink outside the guest. Drive races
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
21. Replace source with same size and timestamp → refresh identifies changed bytes by digest.
22. Swap reviewed destination or issue a second publication on one token → no unauthorized replacement.
23. Revoke during a read, job, picker reply or worker callback → no late result on retired authority.
24. Inject invalid adapter receipt or out-of-scope diff → no document, selection, peer, queue or undo mutation.
25. Revoke on either side of commit, cache insertion or export → only a prior full outcome survives.
26. Change selection while panel and drag callbacks are pending → old pixels, accessibility and capture are retired.
27. Use clipboard or device without matching gesture, scope or OS grant → no data movement or stream start.
28. Trigger after close or ask for a prompt from background work → no resumed access or modal.
29. Race storage reservations or use another entry's key → no partial writes, data leak or quota overrun.
30. Transfer a handle, call a more privileged entry or emit a deferred privileged trigger → no authority gain.
31. Request a service on core, offline or web → zero lookup, socket, relay or deferred send calls.
32. Change destination, use a redirect, ambiguous address or private peer → no contact with a forbidden peer.
33. Change reviewed payload, exceed limits or replay account state → no excess data or secret exposure.
34. Change local port, route or paired identity → no out-of-contract exchange.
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
50. Try to write placement data from another package, outside a transaction or without scoped edit → no saved change.
51. Return a commit or confirmation request from a pre-action check → no draft, prompt or entry-initiated host action.
52. Bind, replace or render a public slot with presenter notes or device capture → no private input or public output.
53. Forge a call missing from a packed entry descriptor → no adapter or broker action, even with a matching grant.

Run the same entry digest through EffectCraft and FilmCraft for installation, preview, export,
disable and reopen. Prove selection and proposal in WordCraft and DesignCraft. For every
exposed app command, generate argument branch, origin and missing-effect tests from the
registry. Generate scope subsets and state interleavings. Record app build, engine, package
digest and host policy. A CI pass for the fake host is distinct from proof for a shipped app.

## Open

- Which platform file backends pass target-specific overwrite and snapshot qualification first?
- Which real-time configurations and representative jobs meet their proposed default budgets?
- Which connector contracts will the owner approve for the first post-core offer?

## Spine change requests

None open. Spine §§3, 4 and 12 already cover proposal replies (D30 for staged fixes), native helper authority and
the permission count. D1 and D31 cover descriptor extraction and extension binding in §3 of this chapter.
