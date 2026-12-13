# Permissions, consent and enforcement

API 4 specification. Nothing specified in this chapter is built yet.

Revision 2 · 12 December 2026 · Applies the [decisions](decisions.md) through D164 where they govern access.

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

Within a local installation the durable grant key is `(package digest, entry id, app id, profile id)`.
Require both the key and the installation identity on every lookup. Its scope records the execution variant where relevant. Every invocation uses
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
shows declared own-placement access, tool state changes and people-data use in plain words (§§2, 7).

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
| None | Bound input, own UI, private settings and scoped store | “Uses only the input and controls you give it.” For additional operations use the specific lines below. | Low | Never |
| `document.read` | Selection or whole open document, allowed field set | “Read the selection in the open document.” or “Read the open document.” Show each named personal field class on its own consent line. | Medium / High | On enable |
| `document.propose` | Open document, kinds of findings and fixes | “Suggest changes for you to review.” | Low | On enable |
| `document.edit` | Open document, selection or whole document, allowed edit types and named sensitive fields | “Change the selection in the open document.” or “Change the open document.” Show each named sensitive write class on its own consent line. | High | On enable |
| `media.read` | Selected or explicitly bound media, channels, region and range | “Read [pixels / frames / samples] from [scope].” For statistics show “Measure [statistics] on [scope].” | High | On enable |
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

**Access table for [SDK §7](sdk.md#7-document-access).** Each row applies to every listed operation.
The gate checks the exact declaration as well as the family. A row with no family still needs its named input,
binding or action. A call that combines rows must pass each applicable check.

| SDK operation | Gate |
|---|---|
| `cx.doc()`, `cx.app::<A>()`, family accessors on `Doc` and `Tx`, `cx.files()`, `cx.clipboard()`, `cx.media()` | No family to obtain the interface. The offer selects the available operations. |
| `revision`, `root`, `active`, `own`, `node`, `save_link`, `resolve_link`, `common::Names`, `catalogue`, `assets`, `convert`, `transform` | `document.read` for the requested projection. `own` does not follow from placement access. `assets` lists document items, never disk files. Catalogue entries grant no right to invoke a command. |
| `selection`, `nodes`, `single`, `len`, `primary`, `common::SelectedNames`, `common::SelectedBounds`, `motion::SelectedKeys` | `document.read` on the selection and declared fields. |
| Node `id`, `ty`, `parent`, `children`, `get`, `at`, `source`, `anchor` | `document.read` on the projected fields and reachable targets. An id or anchor supplies no further access. |
| `query`, `under`, `of_type`, `name_contains`, `has`, `equal`, `intersects`, `order`, `limit`, `project::<T>()`, `page`, `batch` | `document.read` at execution for each predicate, sort key, projected field and nested read. |
| Page `iter`, `len`, `more`, `pin`, `collect_all` | Inherit the producing operation. Walking delivered values is local. Every fetch or pin checks the original scope and lease (§5). |
| `edit`, `require`, `Made`, `made.property`, `DraftRef` | Bound to the pending transaction and authorized steps. Check `require` against its captured revision. A displayed view action binds that transaction base and is consumed once under its independent host invalidation generation at commit. These handles add no independent read or edit right. |
| `create`, `duplicate`, `duplicate_tree`, `move_to`, `translate`, `delete`, `set`, `set_many`, `link`, `select`, `adjust_selection` | `document.edit` on all affected targets and fields. Check copy mode, destinations, reference changes and returned ids. `common::SetName`, `common::SetVisible`, `common::SetSelection` and `common::Translate` each cover only their own edit. |
| `set_param`, `apply_preset`, `set_placement_data`, `placement_blob`, `bind_streams` | `common::OwnData` on the bound placement. Check each resource separately, including `files` for external stream inputs. |
| `cx.watch`, `changed`, `cx.changes()` for `Selection`, `Document`, `Time`, `Tool`, `Node`, `Prop`, `Recalculated` | `document.read` for the topic and filtered projection. Restrict calculation stamps to the admitted workbook generation. Unattended triggers also need `background`. |
| `Topic::App(topic)` | Require the declared app operation, its source read grants and offered field projection. Apply the same unattended and delivery checks. No catch-all app events. |
| `cx.start_job::<J>(id, &args)` | Command or View only. Check the declared Job, its parameters, the entire effective caller scope and any broker handoff (§5). A host button can start a separate user action. |
| `Instance`, `Shared`, `Record(id)`, `Job(handle)`, `cx.job(handle)`, `Store(scope)` | No new family. Only the bound placement's invalidations, this instance's local state, an admitted session record, this package's admitted Job or the visible store partition (§6). |
| `cx.app_state`, `Topic::AppState` and `cx.set_app_state` | `common::AppState` for read and watch. `common::SetAppState` for change. Neither adds a family. |
| Generated app commands, including `layer::new_null` | Exact operation and resolved effects (§4). `layer::NewNullOp` needs `document.edit`. Wrapping it in `Opt` changes availability only. FigCraft `image.place` requires scoped document read and edit plus `files` for each input. It returns no pixel access. |
| `Propose<Op>`, `cx.fix` | `document.propose` for that fix. The user decides, the host applies. |
| Widget record and public choice | No additional grant for the bound widget's own input and the acting editor's record. Require current edit rights and binding. For a public choice bind the host-rendered option, placement, question and exact action. Reject a mismatched result, playback vote, stale gesture or request for a different author. |
| `motion`, `timeline`, `image`, `vector`, `text`, `table`, `audio`, `graph`, `scene`, `page`, `cad`, `catalog` | `document.read` for reads and `document.edit` for edits. Check additional effects below. Family membership grants nothing. |
| `cad::Manufacturing`, `cad::SetManufacturing` | Require `document.read` or `document.edit` respectively on the scoped targets and associations. Recheck configuration, path and generation. An unoffered write stays unavailable with edit consent. |
| `cad::ImportBody` | Construction inside an `io.importer` draft only, against the host-selected target. No replacement of existing bodies, linked file reads or direct commit. Recheck the exact reviewed result before adoption. |
| Proposed raster scene and geometry inputs | Require scoped `document.read` for scene facts and external paths. Bound contours supplied as part of the declared input add no family. Extra layer pixels need `media.read`. Withhold the [missing projections](needs/checks/effectcraft-workflows.md#bindings-that-still-need-evidence) even with those grants. |
| Pre-effect pixels, baked maps and brush hits | Only declared, host-resolved placement inputs. No extra family. Exclude adjacent artwork, unassigned surfaces, other material sets and any session read. A session render still requires `media.read`. |
| Motion `keys`, `selected_keys`, `expression`, `authored`, `evaluated`, `sample` | `document.read` on keys, properties and exposed dependencies. `selected_keys` stays within the selection. Colour sampling also needs `media.read`. |
| `expr.function`, controls using `g.passthrough()` | No family for computing over supplied values or passing through an input. Neither can query the document. |
| `keys_set`, `keys_shift`, `keys_scale`, `keys_remove`, `set_expression`, `clear_expression`, `enable_expression`, `apply_fragment`, `relink` | `document.edit` on each resolved target. Check every binding and remap. `relink` also needs `files` for the picked input. |
| Text `selection`, `windows`, `runs`, `comments`, `changes`, `fields`, `anchor`, `resolve` | `document.read` on the range, including any requested context and computed labels. |
| `link_range` | `document.edit`. The link conveys no access. File refresh needs a live `files` grant (§6). The host alone refreshes sibling links. |
| `text::ReadLinks`, `text::RefreshLinks` | Scope link inspection and comparison to `document.read`, including retained bases. Require a separately admitted file source and allowed fields for `pick_source`. Recheck file authority, `document.edit`, derived layout and host confirmation before adoption. |
| `table::ReadRows`, `table::MoveRows` | Scope document-table reads and edits to the admitted table, row structure, cell stories and affected formatting. A row key cannot open an ungranted story. |
| `vector::SelectedParts`, `vector::ReadStroke`, `vector::SetStroke` | Read explicit selection and appearance under `document.read`. Write only the checked row under `document.edit`. Changing the pick set needs `common::SetSelection`. |
| Table `fork` and its block reads | Job only, `document.read` on every range. |
| `rows_write`, `move_rows`, `create_sheet`, `rename_sheet`, `reorder_sheet` | `document.edit` on affected cells, rows, formatting and sheet structure. |
| `workspace@1`, Craft Anything `patch::stage` | Require each member's read scope. Source selection, project edit and check approval cannot authorize publication. Require `files::Save` with a fresh, exact reviewed target or create-new root for every output. No overwrite through a source or mirror handle. |
| NoteCraft daily pages, study cards, outline and ink | Require scoped reads, independent edit rights for creation, persistent identity, grading and replacement, and `media.read` for a recording seek. Closed sections, other learners and omitted attachments stay out of indexes, watches and counts. |
| MailCraft `drafts::preview`, `drafts::create` | Require a sealed permitted pull and scoped template and contacts read. Creation also needs local draft edit including contacts and native review. Neither allows mailbox sync, transport headers, hidden recipients or Send. |
| PdfCraft `ocr::align` | Require current document read and edit on the page, `media.read` on the same raster, copy permission and a permitted change class. A recognition result conveys no edit authority. |
| Native page plans | Require authorized output for every occurrence. A print grant cannot release a clear file. Recheck restrictions and protection before delivery. No native PDF bytes in a plan reply. |
| Page `print_facts`, `common::Structure`, `marks`, `measure_scale`, `signing_state` | `document.read` on those fields. Reparent, reorder, role and alt-text changes need `document.edit`. Only the user can apply redactions or sign through host UI. |
| `cx.host_flow(Flow::Sign)` | No family for a user-started Command to request host UI and report flow state. No key access or silent signing. |
| Image plane and content reads | Paged descriptors need scoped `document.read`. Reading the source, selection or mask samples additionally needs that plane's `media.read`. A saved alpha bound as an extra mask requires its own `media.read` on the receiving entry. Whole-use enumeration requires full reference visibility. No hidden samples through crop, statistics, cache or export. |
| Private image, conversion and child | An approved second source has its own read scope. Require read and exact edit operations on the private destination, plus source media for rendering, cloning pixels or converting. A child needs explicit content and parent edit scope for all affected uses. Show data loss and new-document adoption in host review. Profile enumeration exposes only compatible labels and opaque ids. A sealed image inherits input restrictions. Publication requires separate file authority. |
| Image `new_adjustment`, `set_mask`, `remove_mask`, `clear_selection`, `new_layer`, `write_region`, `write_mask`, `replace_selection`, `new_channel`, `replace_contents` | `document.edit` for the exact target and action plus a valid source. A write grants no pixel readback. |
| CAD geometry and entity reads, catalog item reads, `items_patch` | `document.read` for geometry, generation-checked entities or items. `document.edit` for each patch, including sensitive scopes. |
| `pick_open`, `pick_save`, `pick_folder` | `files::Open`, `files::Save`, `files::Folder` respectively. Only a Command, View or Tool with a user gesture can ask. The picker grants `files` for its chosen action. |
| `FileRef::name`, `len`, `stamp`, `read`, `snapshot`, `FolderRef::list` | `files` within the handle's scope. The display name belongs to the picked object. File metadata, bytes and snapshot need `files::Open` on an input. Listing needs `files::Folder`. A save pick is a `Destination` with only `name()` (X42). |
| `cx.location`, `Location::name`, `Location::folder` | `files::Location` and the saved `files` grant in a user-started run. The name is a label. Listing and reading children still need their own operations. |
| `pick_output_folder`, `stage_folder`, child creation and finish | `files::Save` on a separate output root. Pick only by a present user's gesture in a Command, View or Tool. A saved root also needs `files::Location`. A write root grants no listing or child reads. |
| Mirror prior, create, replace, remove and publish | `files::Mirror`, `files::Location` and `files::Save` on a live saved output grant with reviewed actions. A prior key confers no read or delete rights elsewhere. |
| `create(destination)`, writer `write`, `publish` | `files::Save` and the live `files` destination approval. See §6 for exporter stages. |
| `read_text`, `write_text` | `clipboard::Read` or `clipboard::Write` with the corresponding `clipboard` grant and gesture. |
| `cx.tap(spec)` | `taps@1` and `media.read` for the exact viewer or bus with `media::Frames` or `media::Samples`. Check at subscription and every delivery. Exclude private drafts, chrome and overlays. |
| `frames`, `frame`, `samples` | `common::OwnFrames` for bound picture or audio input. Otherwise `media.read` with `media::Frames` for pictures or `media::Samples` for sound. |
| `cx.pixels`, `cx.stats`, `Layers` | `media.read` with `media::Pixels`, `media::Stats` or `Layers` respectively. Statistics return only the approved reductions. |
| `Op::Infer`, `cx.services().infer`, `transform`, result reads and retained edges | Local compute on admitted inputs only. Require an offered phase, declared dependency and valid owner at submission and delivery. Inherit the full input restrictions. No new family or right to publish. |
| `cx.render`, `g.source`, `cx.recognise`, raster `size`, `layout`, `read` | Inherit the caller's live source rights and revision. No new family. No screen, preview or unbound graph input. |
| `cx.raster_writer`, `write_tile`, `finish` | No family for private tiles made by the caller. Check complete, finite, non-overlapping coverage. Publishing requires the destination operation. |
| `tx.enqueue`, `doc.motion()?.queue()`, `doc.motion()?.runs()`, `run.files()` | `motion::Enqueue` needs `document.edit` and `files::Location` with a saved `files` destination grant. Queue snapshots, history and file status pages need the corresponding `document.read` projection. Recheck each page. |
| `Topic::Render`, `events::Render`, `cx.render_events()` | Only visible notices for a submitting entry or its declared reader (§6). No queue read or worker control. A background hook needs `background`. |
| `Streams`, `MuxPlan`, `sound.sound(g, source, window)` | Bound exporter input, validated output plan or declared `sound@1` input only. No extra family within the binding. Publication still needs its destination. |
| Settings, store, `cx.entitlement()`, `ui.preview(..)` | No family. Check owner and scope (§§6, 10). [Preview](ui.md#39-preview) is display only. Check the Processor and its bound inputs separately. |
| `out.read_back(name, range)`, `cx.receipts(filter)` | No new family. Only this exporter's own written stage ranges or this entry's visible publication receipts (§6). |
| `.derives(Derived::People)` | Required declaration for people data derived from pixels (§6). Adds no read or release authority. |
| `transfer::Send`, `transfer::Receive`, `every(..)`, background event, `.replaces(panel)`, native variant | `transfer` for each direction, `background` for timers and background events, `ui.replace` for the chosen panel, `native` for the exact variant. |
| `net::Fetch`, `local::Connect`, `devices::Midi` | `network`, `local-service`, `devices` respectively. All refused in the core (§9). |

### None

`settings.get`, `package.resource`, `ui.update` and progress for the current call
are allowed only in their registered phases. The gate checks owner, kind, lifetime and budget even
when an operation has an empty permission effect set. Parameters, view events and result buffers
belong to their slots. An arbitrary host service call, extra input, read behind an opaque handle or
edit to a document requires an operation defined for it. Shader dispatch and host kernels inherit
only their validated plan's inputs and outputs. An Asset has no invocation.

For `common::AppState` show “Reads [current colours / active brush]”. For `common::SetAppState` show
“Changes [current colours / active brush] when you use its tool or view”. Limit both to the declared
`AppState::{Foreground, Background, Brush}` topics. A change needs a turn caused by user input in that tool
or view. Neither marker covers brush files, preferences, document content or the active tool itself.

A page receives only its host binding through `cx.bound()`. A Command opens it as its last act (D102).
`Bind::Draft` requires the page's own authorization intersected with the originating Command's ceiling
and current grants. A page inherits no private input. Revalidate both principals at handoff and OK.
A panel's `stage` and `commit_pending` use its normal edit checks on the exact displayed draft.
`has_pending`, `cancel_pending` and `Topic::Pending` refer only to that mount.
`Bind::Placement` gives the page no edit authority by itself. Recheck on OK. Cancel drops the draft.

### Own placement access

An entry declares `common::OwnData` or `common::OwnFrames` in `type Access` to use that access in a session. Both
are checked operations with an empty consent family set. The gate resolves the target from the active call and
host-issued handles. For either marker, the placement must be in the admitted document and its package and
installation must match the call's principal. Require the exact package digest and the current
placement generation at every release and commit. Upgrading and then undoing cannot restore
a pending writer. A [reviewed conversion](persistence.md#one-upgrade-plan) admits only its
selected private inputs to the target under a separate host decision. Neither marker admits
cross-digest reads. Bind recovery to the committed target write and lineage. On verified Resume issue
fresh live bindings without reviving any prior generation.

- `common::OwnData` covers the bound placement's own parameters, published controls, typed data and named blobs.
  Check schema, version, target and revision through every page and at commit. A preset may replace only that
  entry's own values, state and stages. A stream binding accepts only admitted content or sound pack inputs.
  Neither operation can add an unrelated input. Session reads of private placement data and blobs stay within
  the supplied target and declared data. The marker excludes placement creation, layer edits and bags.
  Node and document bags need scoped `document.read` or `document.edit` within the entry's namespace
  ([persistence §10](persistence.md#10-plugin-owned-data-on-nodes-and-documents)).
- `common::OwnFrames` covers picture frames and audio sample frames of the host-bound input (X-068).
  Check the port, identity, rendition, channels, range and revision at each delivery. An analysis Job can read
  the whole bound clip in source order. For [audio clips](sdk.md#bound-audio-clip) project only the local
  timing and ranges needed for that mapping. Exclude hidden handles, intervening gaps and unrelated tempo
  points. Recheck on resume. A selector cannot add a binding. An extra layer, an unbound mix,
  statistics, original file bytes and metadata are outside this marker.

Show the applicable lines without grant toggles. For `common::OwnFrames` show “Analyses [picture / sound / picture
and sound] in the layers or clips you apply it to”. For `common::OwnData` show “Uses and updates its own controls
and data where you apply it”. Name preset replacement and sample bindings when declared.

Other document edits need `document.edit`. Reading other document media needs `media.read`. Private raster
operations on already admitted sources retain their original scope. The host resolves every item of a list or
nested command against the same operation and scope. An entry with only these markers can compute from its bound frames
and commit its own declared placement data and parameters. The gate gives it no read or write route to unrelated nodes
or media, another package's placements, files, the clipboard, an external service or any other privileged sink. Private data and
any derived result still pass the storage and output checks in §§6 and 12. A shared mailbox gives no access to a sibling's instance.

### `document.read`

In a motion projection the host can expose declared public effect parameters, including typed keys
and admitted links on another package's effect. Check scope on both ends. Editing those host fields
requires the corresponding `document.edit` operation. Neither grant opens another entry's placement
record, sealed bytes, store, private graph or inactive installation inventory. A broker-approved
relative source label under a matching folder grant cannot be used as a path argument.

`doc.selection`, `doc.query`, `node.get`, family reads and document topics of `cx.watch` need this grant.
Read markers named `Selected…` use selection scope. Other document read markers require whole-document scope.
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

Watching document topics is an operation scope under this family. It yields invalidations within the same
projection, without values or wider counts. A subsequent read has its own check. Watching with
no UI needs `background` as well. Traversal, search, sorting, counts, schema-backed property
access and errors all use the same projection.

GridCraft gates `table::Trials` separately from ordinary `table::Fork` reads. Cover all
possible inputs and outputs, including named and conditional dependencies, within the
admitted projection. Withhold the entire model on a hidden edge. No access follows from
the ability to see a cached answer. `table::AdoptTrial` additionally requires
`document.edit` for the exact variable set and its native effects plus a fresh decision
on the [selected result](document-api.md#private-formula-trials).

### `document.propose`

For `text.checker` and `text.completion` require `document.read` for the supplied text
and `document.propose` for the declared findings or replacements. Recheck both on lazy
resolution. A visible paragraph, watch event or remapped anchor grants neither.
See the [request lifetime](adapter.md#510-per-keystroke-providers).

`findings.submit` and the finding-bearing Provider reply can attach a bounded diagnostic and a typed fix to a
target authorized for that call. A fix describes a staged transaction and may include declared structural edits,
such as a tag-tree repair. A bound input anchor supplies only the target and range the kind gave the call. Reading
further needs `document.read`. The app stages and checks the affected targets and revisions, then presents the
exact diff in trusted UI. The user reviews it. The app revalidates and applies an accepted fix as one user
transaction. The entry has no commit route.
Proposals cannot apply themselves, synthesize acceptance, trigger an external action or attach
deferred executable code. A snap suggestion follows the same host acceptance rule through its
tool's actual user gesture.

A proposed [rewrite](document-api.md#preserving-mixed-formatting) can preserve the
source formatting without exposing undeclared style fields. It cannot read a deletion,
resolve an existing change or approve a decision. A tracked occurrence read needs
`text::ReadChanges` with explicit coverage of sensitive fields. Existing change
decisions additionally require `text::Review` under `document.edit`, native reviewer
rights and a fresh trusted action over the complete displayed group.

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

For [letters](apps/wordcraft.md#one-letter-per-record), authorize recipient fields
including contacts independently of template reads. Check sensitive writes in the new
document too. A chosen file, a connector's grant or a slot name conveys none of these
rights to a second entry. Recheck both source and destination before adoption. Print,
publication and delivery remain separate host actions.

Private placement data uses the owner check above. For an analysis Job, compare the host's source stamp at commit with
the stamp at start. A change elsewhere in the document does not invalidate the result. The target must still pass the
owner and lifetime checks. The host supplies a committed value as a declared Processor input through `cx.data::<T>()`,
or a blob range through `g.blob(name, range)`. The Processor cannot call the host to edit placement data.
See [placement records](persistence.md#2-the-placement-record).

A Command or Job can stage `tx.enqueue(RenderRequest)` under `motion::Enqueue`. Check `document.edit` on the
composition and `files::Location` for a saved destination with write scope. The sheet says “Queue renders of
[scope] to [location]”. Validate range, render preset, output preset or exporter, settings and name. Commit pins the resulting
composition revision. Failure leaves no row. Recheck at start and publication. Start needs user confirmation
unless this exact render is part of a reviewed `batch@1` run. Queue access supplies no frames or samples.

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

After the picker, each file operation needs a typed handle and a live picker grant or saved location with
the right scope. A picked input authorizes range reads of the broker-held file (§6).
A picked destination allows the reviewed publication. A folder grant states the allowed actions, file filter,
recursion and expiry. Read, create and mirror scopes stay independent. Only the reviewed mirror action can delete
files, within the ledger rule in §6. There is no arbitrary path, directory deletion, shell open or implicit access
to adjacent files.

### `clipboard`

`cx.clipboard().read_text()` and `cx.clipboard().write_text(&text)` need the approved direction and format
plus the host's fresh Paste or Copy gesture for that entry. The host offers each as a named UI action.
The gesture authorizes one operation. Enable alone cannot cause polling, reading past entries,
foreign rich-format expansion or clipboard writes on a timer. The broker projects and bounds
the payload and handles OS access itself. The core offers plain UTF-8 text within `clipboard.text` (1 MiB per gesture).
Other formats need a separate host offer and format scope. “Show in folder” is the host's button on a file receipt (§6).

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
version at handoff. [limits.md](limits.md#10-files) defines `transfer.value` (64 MiB). The recipient consumes it once.
For larger hand-offs the host exports and imports a file under separate reviewed actions. Refreshable links use their
own host data source and scope. A transfer cannot refresh a link. No live handle, path, secret, executable dependency,
callback or use of a remote app's commands travels with it. Destination edits need a separate
authorized transaction or the user's explicit import action.

Under [D136](document-api.md#static-vector-transfer) scope the receiving gesture to one pending
envelope and fresh host offer ID. [Record consumption](persistence.md#11-copy-drag-and-transfer)
durably before release and record adoption with the destination edit. A digest cannot identify a review.
Validate source read and both endpoints before release, then check destination edit,
identity, expiry and live approval again before adoption. Cancellation after release cannot undo
consumption. Retain a host status receipt without the payload. Never infer clipboard, linked-source
access, source deletion or permission to retry from that receipt.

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
A [Test Movie step](apps/anicraft.md#test-movie) can affect only the calling player's bound occurrence.
Supply an opaque target and the minimum step fields as event inputs. Deny every import, including
settings, session records, questions, Jobs, document reads and edits. Require an active user-started
player, an enabled exact binding and the event subscription. A hidden or closed player cannot become
an unattended trigger. The reply grants no gesture, file access or permission to publish.

### `ui.replace`

`ui.bind_replacement` is a host action in the Plugins window. The permission attaches the
entry's view tree to one replaceable panel in the offer. The built-in is one click away.
Bind the choice to the exact workspace, slot, installation, digest, variant and entry. Updates cannot
carry it over. Require separate approval of the provider's read scopes. Replacement conveys only the
proposed view's normal input and drawing coverage.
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
registry, gate and private output staging as Wasm. A helper process has one authority context for life.
Reap it before reusing the capacity for a new process. Every call still uses its originating entry's
declaration and grants. Other entries can run as Wasm if the user selected it. An unqualified platform shows
“Native unavailable on this system.” A qualified Wasm variant is a separate UI choice.
See [native execution](native.md).

## 3. Manifest and the SDK

Keep `plugin.json`, its API version and `apps` ranges from `plugin-sdk/src/manifest.rs`. API 4 declares requirements
per entry. Authors register entries with the existing `Plugin` builder and `craft_plugin::export!(plugin)`. The builder
type-checks each registration against its kind trait. `#[derive(Params)]` supplies the parameter schema.

On the author's machine, `craft-ext build` runs the built module's `craft_descriptor` export once in the engine
with no host call served. A module without the export supplies `[[static_entry]]` rows in `Craft.toml`. The build runs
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
      "id": "grammar", "version": 1, "variants": ["wasm"],
      "kind": "text.checker@1.0",
      "requires": [],
      "uses": [],
      "operations": { "required": ["text.selection@1", "findings.submit@1"], "optional": [] },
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
localized text subject to `consent.reason` (240 Unicode scalar values). SDK defaults describe the known operation.
`Craft.toml` can supply a reason or narrower scope. An affordance can be marked optional only when the typed entry
interface supports its absence. The host's sentence stays primary. Reasons cannot change authority, show buttons,
or introduce links.
An omitted permission list means empty. Duplicate or conflicting rows, unknown families or
scope discriminants, unbounded dynamic ranges and unknown operation schemas fail validation.
An optional operation missing from this host's offer shows Unavailable here. An extension is a named, versioned
addition to a kind. Slots offer extensions. The entry declares them with `type Ext = (Req<A>, Opt<B>)`. An extension
can contribute operations, which in turn contribute permission rows and scopes. An extension offer grants no access.
[Promotion of an app contract](kinds.md#18-adding-a-kind-or-an-extension) confers no authority on a new ID.

The SDK derives the family and action from the entry's `type Access`. The descriptor carries the own-placement
and app-state markers as operations without permission rows. Encode `common::OwnData` as
`common.own_data@1` and `common::OwnFrames` as `common.own_frames@1`. These are scope
requirements checked on the covered inputs and actions, never generic host-call endpoints. It records `.derives(Derived::People)` separately.
A kind's declared inputs, replies and triggers also contribute operations even if there is no guest call.
Generated methods require `E::Access: Has<Op, Index>` for the operation they use. A shared step that calls
a host service requires the same bound on the calling entry. Host-owned handles retain the scope of the
operation that produced them. Check methods on those handles at use even when the guest omits an SDK check.
For example, a selection-read step links a `text.selection@1` operation record, with its
selection and field bounds. A fixed command binding contributes its exact id and maximum effect
set. A named extension can contribute a typed plan input requirement.

`craft-ext check` compares the entry and variant operation records with their ceilings. The descriptor export carries
the result of the typed declarations into the build, and `craft-ext pack` checks the final artifacts against that
validated result. Checking someone else's packed file needs no execution of guest code. The author's own build runs
the descriptor export. Neither check proves Rust reachability.
Conditional and generic steps must fit the declared operations of each entry and variant that uses them.
An optional app command returns `Unavailable` where absent and `Denied` where refused by policy.
If a dynamic argument can broaden an operation, give the author a narrow typed constructor
or require a finite declared ceiling. A dynamic id draws from an explicit list of typed commands.

For SDK builds, passing an operation outside the typed interface fails to compile. Narrowing
a ceiling below a linked requirement produces an error during `check`. Raw ABI modules must
supply an explicit bounded entry operation set. Static inspection checks signatures, imports
and metadata. Arbitrary payloads sent through the one import are checked at runtime.
The SDK harness makes an exercised undeclared request fail `test` and `validate` with the same diagnostic,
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
5. Check each candidate's required compute paths. Native needs a qualified helper. Check the actual
   `native` grant before activation of that variant. A dual entry declares it as optional for portable
   use and mandatory on the native route. A native-only entry requires it. Never infer it from a file.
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

The issuer derives a fresh entry principal for every call. The [engine](engine.md#62-authority-contexts)
separates mutable state by entry and exact effective authority (D117). Keep every narrower audience, input
grant and document generation in the binding. Recheck all of them at each delivery. This prevents a panel
with no text grant seeing a sibling command's private caption through a shared heap.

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

### Denial visible to the caller

Choose the response from facts the caller may know. A trusted local activity record can
distinguish policy checks but must use the field restrictions in §12. Never serialize the
resolver's internal error as a guest reply.

| Condition | Public result |
|---|---|
| Required standing access withheld | No activation or guest entry. Explain the missing decision in the trusted host. |
| Optional operation missing in this slot | `Unavailable`, retaining its operation index. A missing required operation prevents binding. |
| Declared optional action refused, or known operation outside the caller's scope regardless of target | `Denied`. No effect from that action. Independent admitted work can continue. A failed draft step invalidates the draft. |
| Required gesture absent or picker dismissed | SDK `NeedsUser` when interaction is required. A dismissed optional picker returns `Ok(None)`. Neither case grants access. |
| Opaque selector absent, expired, inaccessible or of another kind in an otherwise valid request | Identical `StaleHandle` including fields and length. No name, owner or lookup details. |
| Live admitted read of a changed file | Discard bytes. Return `FileError::Changed` only while the caller may still observe the source. |
| Retirement or cancellation before delivery | No late payload. The host ends the call with `Retired` or `Cancelled` as applicable. Preserve earlier committed outcomes. |
| Outcome cannot be established after handoff | `OutcomeUnknown` for the authorized observer. Reconcile by the host's receipt identity before further action. |

A hidden dependency cannot change a caller-visible success into a more informative failure.
Build a complete allowed projection first or withhold the operation uniformly. Require this
for counts, sort order, page boundaries, revision stamps, review warnings and accessibility.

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
references. Questions under `prompts@1` may carry `prompt.keywords` (8 keyword options per question).
When an answer carries a document handle, the host checks the entry's declared operation, live grants and document scope
before issuing it. A pick cannot widen those grants. Recorded answers used by macros and tests pass the same checks.
They convey no gesture token for a privileged action.

A recorded command or macro has no authority of its own. A user-started replay
authorizes each enabled command separately under that user's current context. A guest
or automation start keeps the original ceiling through every step and condition (§11).
Reject a command whose effect cannot be resolved under that ceiling. Apply the same
rule to saved arguments on a shortcut. No command step can spend a recorded Allow.
Persist only values eligible for that destination. Use inert references for nodes and
snap targets. Evaluate conditions only over projections authorized to the replay origin.
A hidden predicate cannot select a visible step. Never record handles, approval events, private answers without retention
rights or picker decisions. Missing required answers stop replay.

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
Charge live rows against `handles.live` (65,536 handles per session) before issuing them.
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
release their handles when the next page is fetched unless pinned. Pins stay charged and cannot extend the grant.

A `RasterSource` belongs to one caller and revision. Keep its source dependencies through graph execution,
tile reads, recognition and draft use. Check every range and retire the source when a dependency expires.
Only an admitted edit can attach the result to the document.

A copied nonce never makes a second grant. A nonce cannot be cast into a file, node,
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

### Starting a Job

For a delegated start resolve the caller's `starts_jobs` declaration. For a direct start
resolve the verified host action. Both name an exact Job in the same installation and digest. Bind its schema, exact
arguments, target, input versions and output roles before queuing. There are two ways to start it.

- **Delegated.** A Command or View calls `cx.start_job`. Require the Job's own current activation,
  variant and grants. Intersect its requested data and effects with the caller's effective rights,
  including all narrower bindings. Carry the originating action and dependencies for the run.
  The call may return after admission. Finishing a call releases its temporary rights at their
  original expiry. If the run needs them longer, refuse that start. No watch, macro, progress
  event or record update can supply a user gesture.
- **Direct.** A trusted host control starts the named Job on the displayed inputs under its own
  approval. A guest button can request this review. A parameter button naming a Job
  is a direct start only when the host can prove the displayed action and verified input (§7). Without a verified action return `NeedsUser` to
  a request requiring wider rights. Rebuild the request from host bindings, disclose the
  changed scopes and destinations and apply §7. Do not silently convert delegated work into a
  direct start. Private arguments still require an authorized route. Closing the panel alone
  does not end an independent run or entitle the panel to its results.

For a resource parameter such as `FileRef`, the broker resolves the sender's live row. Require
the picker or saved-location run to cover that Job as recipient. Bind the exact object, direction,
range, expiry and run. Issue a fresh Job-local row with those restrictions. Never pass the
sender's handle bytes. Move a one-use destination under §8 in the same decision as admitting
the run. Invalidate the sender's use and all aliases. A failed admission changes neither.
Cancellation after transfer cannot restore the token. Require another review for a new use.

Keep source generations through every derived row, snapshot, staged result and checkpoint.
Check all dependencies on dequeue, use, delivery and commit. A lost dependency closes the
affected work even after the sender returns. A `JobHandle` identifies only the authorized
observation of that run. Check progress, visibility and control separately.

## 6. Files and private data

The broker owns every OS object. No guest operation locates an existing object by path, URI, directory entry name or
OS descriptor. For new output only, accept validated component lists within an approved
stage. Enforce depth, canonical spelling and folded-name uniqueness before creating children.
Read-back selects only this stage's own written members. Replacement requires a broker identity. Picker requests take file kinds, multiplicity and read or write mode. Handles may carry a bounded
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
   `FileRef::read(range)` reads only that range through the handle, within `file.read` (4 MiB per read). Revalidate the
   stamp and admitted file identity before and after reading. If either changes, discard the range and return
   `FileError::Changed`. Require a fresh host acquisition before using a changed source. Picking does not copy or
   hash the whole file.
4. `FileRef::snapshot()` requests a stable private copy within `file.snapshot` (512 MiB). Detect changes during
   capture and hash the captured bytes. A consumer that needs stable contents uses a snapshot or an already
   validated managed asset. The render lane receives immutable input buffers from the host, keyed by exact content
   identity. The broker cannot run in a render or audio callback. A hung worker stays charged until reclaimed.

A folder picked for input is a read-only content root. `FolderRef::list(page)` yields pages of matching child handles
within `folder.page` (1,000 entries per page) and the file kind filter. The default scope covers direct children.
Show recursion in the grant and enforce `folder.depth` (32 levels). Check each page and child. Folder write access needs
a separate explicit scope and defaults to create-new. The app's picker grant, OS portal permission or security
bookmark alone gives no authority to an entry. Exclude providers that cannot prove confined acquisition and
publication under rename races. See [limits.md](limits.md#10-files) for file and folder limits.

### Audio source verification

Binding samples is a distinct user action. Show the supplying command, receiving instrument, placement
and exact regions. Require `common::OwnData` for a session edit and recheck each external `files` scope.
A host picker can bind the selected regions directly. Only decoded frames from those regions become
processor inputs. No folder authority crosses entries. Tie the lease to the supplying authorization,
receiver, placement and source generation through final audio handoff. Reopening restores identities alone.

For a [bank](persistence.md#bank-index-version-1), verify the expected encoded digest before activation.
For a direct binding compute and pin it. An authenticated immutable managed asset can supply this identity.
For a mutable source, a cancellable host verification pass hashes the entire held file and records a private
ordered digest per `file.read` chunk including the last length. Validate the stamp around reads. Later,
verify each complete touched chunk in private memory **before** decoding any bytes from it, including
headers and seek tables. Discard changed or partial data. A matching stamp alone cannot establish content.
Scope the index to the same authority and identity. Charge index and scratch against `memory.pool`.
Refuse a provider that cannot support this or stable managed input.

Keep long verification in a user-started host preparation step with progress and cancellation, outside
the guest transaction. Resume binding only under fresh invocation and revision checks. Never enlarge a
command budget or `file.snapshot` for a library. Invalidate the index, prepared onset copies, dependent
instances, pending reads and queued results on revocation (§8). Order handoff with revocation at the final
sink, including for audio already in a host queue.

### Saved locations

A user can save a picked folder grant as a named `Location` for one package and app profile. The broker keeps
the root identity, approved actions, filters and recursion locally. The Plugins window shows the location and
its scope and lets the user remove it. Removing it closes admission and retires dependent handles and work under
§8. A document may store the name alone. It never stores the location grant, handle or root identity.

At a verified Start bind the selected location's local identity, root and grant generation to the run.
A name in a recipe is a hint for that review. Removing and recreating a name requires a new Start.
During this run `cx.location(name)` resolves only the approved binding under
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

The broker's `Writer` is write-only. It streams staged bytes under `output.file` (no per-file cap) and charges
buffers to the active call. The trusted review names the destination, file count and estimated bytes. Apply
`output.review` (first 100 names and a pattern for the rest). Show every overwrite and deletion target.
Re-review changes outside the approved targets or actions. Keep `disk.reserve` (the smaller of 5 GiB and 5 % of
disk space) free before and throughout staging, including backups. See [limits.md](limits.md#10-files).

For `Output::Bytes` an `io.exporter` may call `out.read_back(name, range)` on its own live stage (D103).
Resolve the name within this exporter's output set in this invocation. Return only bytes it already wrote,
within `file.read` (4 MiB per read). This gives it no new input and needs no `files::Open`. It cannot read a
destination's previous contents, a backup, a chain input or another stage. Publication, discard or revocation
ends read-back.

A filter with `chain@1` can receive only the stage the host binds from another exporter. This conveys no file or
destination authority. The final output still goes through review and publication. Exported web files remain data.
The host runs none of them. Before passing a byte stream to a filter, authorize all
included metadata for that entry. Sanitize in the host first or refuse an unknown carrier.
A policy that drops sensitive metadata can run entirely in the host without exposing it.
Recheck output fields and embedded previews after the last writer. Reject unverifiable
required exclusions. Apply byte ceilings to the final file including metadata.

Bind each mirror record to the originating entry, saved root identity and a stable occurrence
key (collection lineage by id, item, version identity, output role). Keep source revision,
render settings, chain digests, destination identity and final digest as mutable evidence.
Page only this entry's live records. Removal requires a complete pinned source listing and
explicit review. An offline page, missing original, lost scope or filtered scan is no evidence
of deletion. Journal ledger updates with file outcomes. Check the previous object again
under the publication guard. On an unknown outcome reconcile first. A crash after a move
cannot give an unrelated file the right to be replaced.

Each export produces one `Publication`. Stage all files on the destination volume. Verify actual type, size and
destination identity before final authorization. A single file or a new folder lands atomically. Create-new uses
an atomic non-replacing move. Overwrite requires trusted review of the exact target and a backend that can replace
that target under the same identity check at commit. Without that guarantee offer create-new. Never publish to a
link, reparse point or swapped parent.

Qualify the volume and destination mode before offering it (D161). Require a stable
parent binding, verified private stage and a recoverable journal. A prior identity check
followed by an unconditional rename can overwrite a replacement. For overwrite and rollback
require conditional mutation or exclusive control across validation, mutation and recovery,
including outside writers. Recover by publication ID and staged object identity. Equal
contents alone cannot identify the writer. If attribution is uncertain, leave the object
untouched and the destination blocked for reconciliation. Withhold even create-new if
non-replacement or recovery is unavailable. Offer another reviewed destination with fresh approval.

A browser download initiated by the host can supply a separately reviewed personal copy
of data the user may export. It cannot satisfy a guest `files::Save`, mirror, Job checkpoint
or required final delivery. Without verifiable outcomes omit that publication route before
binding. Show that the copy was requested. Never issue a success receipt, clear unsaved work,
update the mirror ledger or repeat the handoff automatically.

Classify each switch under [D169](persistence.md#save-outcomes). A post-replacement flush
error may describe an already visible file. Reconcile first. Do not replay the move, release
an overwrite backup or tell the user the old file is intact without evidence.

An exporter declares `const PUBLISH: Publish`. The default `Publish::AllOrNone` applies to the whole set. For a
set going into an existing folder, keep a recovery record and backups of reviewed overwrites. If any move fails,
remove only unchanged files attributed to this publication and restore the backups under the same guards. Finish recovery after interruption before
allowing another publication that touches those targets. A backend that cannot guarantee rollback and recovery
cannot offer this mode there. For a long batch, `Publish::PerItem` authorizes independent items within one publication.
An item that emits several files uses the all-or-none rule for its own set. Items already published stand when a
later item fails or the user stops the batch.

Seal a guest submission provisionally under [SDK §5.11](sdk.md#file-outcomes). A trap after sealing but before the unit or invocation commits discards the stage.
Consume the destination under §8 at publication. At the handoff durably identify the
winning set and transfer custody of its stages, backups and recovery record to the host
broker before the first move. A crash before that decision cannot authorize a move.
Keep this minimal private record separate from guest data and the clearable activity log.
Acknowledge no success on a failed barrier. Reconcile an uncertain decision before reuse.
Record the actual outcome per reviewed file and report refused, failed,
unattempted or unknown outcomes where appropriate. A published file's receipt records the item and version,
digest, destination and time. The trusted receipt offers “Show in folder” only for a verified delivery.
Report success for a file only after its whole commit set has succeeded. An unresolved
member blocks success and retry for that set. Preserve the exact evidence per member.
An earlier independent completed item remains eligible for its own receipt. The guest gets no directory handle, path or shell action from that button.

When a command also edits a document, stage the files through the broker and publish only after the document
transaction commits (D26). A failed transaction discards the stages. Record the document commit and publication
separately. File failure leaves the committed edit undoable. Undo gives no file authority. Cancel discards stages still awaiting handoff. A codec or importer that returns private buffers needs no destination. The consuming host
action checks the picker grant before publication or a separate app edit before import.

### Who can observe a result

Keep the complete publication journal in the host. Treat a guest receipt as a projection (D153).
Bind each file outcome to the publishing entry and each render notice to the submitting entry,
including exact installation, digest, app, profile, run and audience. A chain filter does not
own the publication. Keep the destination identity private. Expose only the approved display
label. A receipt authorizes no later operation, including replacement or catalogue adoption.

- Apply `cx.receipts(filter)` to this entry's visible file outcomes. Check the source restrictions
  and current entitlement to every projected field, including failed items. Omit a row that
  cannot satisfy the required shape. A consumed destination still permits its approved result
  to reach the named recipient for the stated lifetime. It permits no further file use.
- Bind `events::Render` through `render_sources` to named submitters in the same installed digest at registration.
  Show those routes in consent inspection. Require an independently enabled reader and
  authorize the full payload at dispatch and delivery under the session record rules.
  Without such a route only the submitter can watch its own runs. Queue history uses the
  separate queue read projection. A stamped terminal notice exposes no publisher row.
  Give the queue reader only [authorized file statuses](sdk.md#710-the-render-queue)
  with opaque, nonsequential file keys scoped to the projection. Apply field policy even
  to a removed row. Neither audience inherits the other reader's rights.
- Filter before sorting, paging, counts, coalescing, overflow, resync and wakeup. Scope cursors
  and visible revision sequences to the admitted projection. Hidden changes cannot advance
  them. Recheck before delivery. Apply the same rule to Job progress, store and record
  events. Keep the host's reconciliation keys independent of these filtered views.
- For a resumed batch consult the host journal by run, item and attempt. Skip confirmed
  completions, reconcile unknown outcomes before retry and reauthorize unfinished items.
  An empty guest page proves nothing about prior publication.

### Edit in

`cx.edit_in(file_type, EditMode)` asks for the host's “Edit in” action. The user chooses the editor for the file
type in app settings and starts the action. The host reviews the item and mode, exports the authorized content,
and launches that editor. The plugin names only the file type and mode. It cannot supply an executable, path,
arguments, environment or watcher target. The host watches just the exported file while the document is open.
A filesystem change merely marks a candidate. The user confirms return. Verify the complete
chosen generation, recheck the source and destination, then import once as a new version.
For the two photo hosts offer only rendered copies. Do not launch on an original, follow
additional files, or treat regained focus as completion. The watch ends when the document closes or the
user stops the action. General process launch and directory watches remain unavailable by this route.

### Package resources, settings and store

Read declared package resources by resource id and index digest from the verified immutable package.
Use only the [registered decoder](engine.md#34-verification-and-unpacking) for the resource kind,
including for previews and files named by a plugin. Package members and user-installed `.craftmodel` packs follow
`package.member` (256 MiB per file) and `model.pack` (4 GiB per pack). Only the host can install a model pack.
Reserve model members for the [inference service](compute.md#inference-service). Refuse raw reads and
resource aliases. Verify the active consumer, asset, pack identity and each helper at the gate. Never
resolve an external tensor through a file grant or a network request. Retained tensors cannot cross
entries or enter a cursor. Clear invalidates outstanding derived results and index queries in that scope.

Private settings use logical keys and typed preferences and need no separate permission family. Use
`settings.get` in registered phases. Only trusted preference controls commit the exact user-selected field
and value. The guest cannot write the setting or replay the preference event. Scope settings by the full grant key,
installation and variant. Apply `wire.key` (128 bytes per settings or store key), `settings.value` (1 MiB),
`settings.entry` (8 MiB and 1,024 keys) and `settings.install` (32 MiB). A failed replacement preserves the old
value. A Processor receives eligible settings as parameters and cannot use the settings API.

`cx.store(Scope::{User, Library, Project})` opens the package's store in the current app profile and selected
scope. A library or project must be the host-bound one. A user scope belongs to that profile. Packages get
logical keys, with no paths or access to another package or profile. Use `.cache()` for evictable data and
`.index()` for kept data, marked rebuildable or not. Apply `store.cache` (1 GiB per package, at most 5 % of free
disk), `store.index` (256 MiB per package per library or project) and
[`store.index.user`](limits.md#14-saved-records) (256 MiB per package per app profile).
The Plugins window shows use and quota by scope and part. A prompt for a raise shows the requested size.
Reserve quota before writing. Clear removes the chosen data and retires in-flight writes to it before confirming.
Cache eviction cannot remove the index. After resolving the authorized partition apply the
[index schema and generation checks](persistence.md#plugin-store) before any retained access.

Store data inherits the sensitivity of every private input available during the lifetime of the producing
instance. Keep inherited restrictions on values delivered through another host operation. The host records source scope and decision
generations for derived data and admits writes only to partitions with the same or narrower authority and lifetime.
Check the current entry's authority to those inputs for values, keys, usage, watches and changes to the partition.
Resolve the partition **before** key lookup (D158). Within one installation, profile, native
scope and store part, the host binds a partition by durable source restrictions, audience,
retention policy and decision generations. Use the same partition across entries only for
equivalent bindings. Recheck those dependencies before use. An ephemeral instance ID cannot
serve as a durable key. If access changes during an operation, reject the stale binding.
Never fall through to a broader partition on a miss. Two partitions can use the same logical
key. Reads, replacements, removals, revision checks, lists, watches and usage remain local.
Treat a stored value as input. It carries no instruction to use a grant or perform an action.
If the scope expires or is revoked, retire its derived data before any further delivery.

Charge all partitions to the existing aggregate caps. Expose exact shared headroom only
in the trusted host's [limit report](limits.md#1-rules). A guest can still observe its own
admission success, failures and cache misses under contention. Where policy requires those
observations to be independent, require isolated reservations and eviction or withhold the
operation. Filtering the error text alone cannot guarantee independence.
Durable storage needs durable authority for private input. A broader store scope or different key cannot supply it.
General settings hold typed preferences. Users change them through trusted controls. They cannot carry
arbitrary bytes derived from private document or clipboard input.

An entry that makes face signatures, embeddings or other people data from pixels declares
`.derives(Derived::People)`. The declaration grants no access to pixels or personal fields.
The host labels the operation's outputs as sensitive and allows retention only in the scoped cache or index.
That includes embeddings, their searchable vector columns, distances and returned row identities.
Permit transient scratch for the current operation only, with no retained handle across operations.
Changing a field or key cannot move that data into settings, parameters, placement data, blobs, bags or Job
cursors. Clear removes it with the chosen store data. Release requires both the destination grant and an
explicit host review that names the people data. A pixel read or document edit grant cannot supply that review.
The gate can enforce the label on known inputs and outputs. It cannot infer from arbitrary guest bytes that an
entry computed an undeclared face signature.

### Transient records between entries

A session record is a typed, host-mediated value for a named binding in one package generation (D117).
See [SDK §5.12](sdk.md). The manifest declares the schema, writers, readers, binding and lifetime. Require every writer to be an
authorized reader before binding because submitting an update requires the current revision. No
file path, handle, executable, grant, arbitrary untyped payload or authority-bearing reference fits its schema.
Include the named routes in offer inspection and consent review. Sharing a canvas measurement under the
same audience requires no extra document permission. A record may never enlarge the recipient's access.

1. Derive the scope from the host binding. Only the declared writer can submit a checked value at the
   current revision. Validate shape, bounds and source restrictions before changing state. Charge retained
   bytes to the package and copies to each recipient. A record may contain derived values. Conservatively
   apply the restrictions of every private input available to the writer, including transitive sources.
2. Require every intended reader's authorized scope to cover those restrictions. Deny a broader destination
   before mutating the record. Recheck at every delivery, including existence, revision, length, change notices,
   status, progress, error text and drag payloads. An absent or ineligible reader learns nothing about the value.
   A notification cannot cause the host to execute a privileged action on the writer's behalf.
3. Invalidate records, queued notifications, rendered copies and subscribers when a required scope, audience
   or document expires. No session record survives close, reload, author change or grant withdrawal.
   A denied update leaves no observable revision change. Race a selection change with a queued success and
   verify the stale generation cannot populate the new canvas.
4. Treat store values and Job reports by the same source rules. Explicitly approved document commits such as
   a typed track for the bound placement use the document's own publication policy. A local UI record cannot
   replace a committed placement, a reviewed change, or the per-author widget protocol.

## 7. Consent and review

Craft UI presents each trusted decision on a host-owned surface, including buttons and accessibility actions. Prevent every guest layer from overlapping that decision surface and route its pointer, keyboard, command and assistive input exclusively to the host, across floats and deferred viewports. Disjoint guest paint may remain visible while its input is inert.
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
Render, audio, hook, timer and unattended Job paths cannot open a modal. A request needing a user returns `NeedsUser`.
Plugin buttons may request the host action. Plugin code, synthetic events and document macros
cannot press Allow. Host keyboard and assistive actions use the same token checks.
Follow [UI §10](ui.md#10-consent-sheets-and-trusted-ui) from L0. Preserve provenance before merging
input streams. An accessibility request type, elapsed time or widget result cannot prove who acted.
Withhold approval if the host cannot prove the decision surface stays free of guest overlap across windows and viewports, route input exclusively to it or verify the action.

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

**Browser ownership (D160).** Start with one trusted owning page per local installation
in its storage partition. Use an exclusive host-held Web Lock for the installation across
all cooperating tabs and profiles. Other tabs stay inert and direct management to the owner.
Hold it through outstanding publication and retirement. A worker, broadcast, heartbeat or
timeout cannot transfer ownership. Never steal a lock. Revalidate ownership and durable
generation before dispatch, first exposure and commit. If the owner disappears, acquiring
the lock alone cannot establish a clean predecessor. Fence old work, reconcile the journal
and require §8 recovery before a fresh generation. If exclusion, durable decisions or the
predecessor fence cannot be guaranteed, withhold execution. A distinct partition needs
a distinct installation and fresh decisions. Do not present local removal as device-wide.

```text
Installed (off) → Eligible → Active
Installed (off) → Not hosted here
Any installed state → Blocked (local digest decision)
Active → retirement starts → Off or Suspended (reason)
Active → retirement starts → Active with narrower permissions and fresh context
Suspended → Eligible after recovery or a new grant
```

1. At revoke, close the affected admission and advance its generation under the coordinator.
   Durably write the decision before confirming it. A failed store write leaves execution
   closed and shows “Access stopped. The permission change could not be saved.”
   Recover an unclean authority session before admitting work again. Old allows cannot
   return after a crash during revocation.
2. Invalidate dependent handles, callbacks, parked replies, author state, captures, subscriptions, UI trees, accessibility data, affected store partitions, derived cache partitions and queued results. Retire any instance that could retain bytes from the withdrawn scope. Every derived lookup uses the current authority generation. Order cache insertion and every sink handoff with revocation, even for a hit at the same document revision. Clear projections before displaying new context and signal cancellation without a guest call.
3. Drop drafts, stages without a winning handoff and stale replies. Interrupt Wasm and stop or terminate the
   worker. Kill and reap the affected scope’s exclusive native helper.
   A separate scope keeps its own leases. Blocking work stays charged until disposal.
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
in per-item mode. Finish or reconcile the winning unit and record its outcome. Drop later
units if revocation closes admission. [Broker recovery](persistence.md#6-export-and-final-output)
survives profile changes, uninstall and loss of the Job cursor. Never restore a guest
grant to complete it.

Cancel a render or Job if a required grant is withdrawn. Drop any derived tile still in
flight. Replace preview with the kind's visible fallback or bypass and show the reason.
Invalidate dependent store entries before another draw can use them. Audio checks generations both
when queuing and atomically at final device handoff. Retire queued older blocks.
Use latency-matched bypass or silence without allocation or waiting on a lock. Already played
samples stand. An export checks every output at publication and reports completed files and
stopped work. When a required plugin output is missing, follow the kind's warning or stop
contract before publishing final output.

### Changing profiles and removing installations

Register each live app and profile coordinator against the installation generation before use.
A local profile switch ends the old app session. Close its admission and reverse dependencies,
invalidate tool channels, reviews, input sequences, replies and captures, clear projections and
detach live bindings before showing the next profile. Reap exclusive workers before slot reuse.
Returning to the original profile restores its own durable decisions after validation. Start
a fresh session even for the same document, variant and digest. Do not change other profiles'
decisions. Keep development installations and their source slots separate from ordinary use.

Distinguish removing one digest from uninstalling an entire installation. In the shared registry
mark the affected identity closing and block new registrations. Order closure with §8 for each
registered coordinator, including other processes. Wait for their fences or confirmed exit
before confirming removal. A silent peer leaves removal pending. Preserve that state across
crash recovery. Never rely on the arrival of a file event. Keep package bytes while leased
or referenced elsewhere. Deleting one digest leaves independent pins and decisions intact.
Reinstallation creates a new identity for removed authority. Previous grants cannot reappear.

**Block this build** is a host-only action in the Plugins window (X60). Show the exact
content digest and affected apps and profiles on the trusted decision surface. Record it
in [the local store](engine.md#35-install-layout-and-the-local-store) for this OS user,
across installations, source slots and profiles, including development. In a browser the
decision covers only the owning storage partition. No guest operation can change it.

Order the durable closing decision for the exact digest against registrations, admission,
cache reads and fills, and final handoff across all coordinators sharing the store,
including development. Once closure wins, old approvals cannot authorize new work or
output, even before a peer acknowledges its fence. Retire affected contexts and retained
projections. Confirm only after durable policy and peer fences or confirmed exit. Preserve
winning receipts. On restart reconcile closing decisions before admitting work. Fail closed
on unreadable policy and recover pending closures before accepting work.

Show the entry and its saved pins as Blocked. Enable, Retry, rollback, licence changes,
removal and reinstall cannot clear the decision; a reinstall of a blocked digest is Blocked. This rollout has no
unblock (owner question 6). If one is approved, it clears the block durably across its scope and invalidates prior
authority for that digest: installed entries return to Off, keep their data and need a fresh Enable and consent
where required. Expiry leaves local blocks and approvals intact. Preserve the native slot, placement ID,
bypass, record version and opaque bytes through open and save without invoking the entry
(D25, Q16). Another digest needs its own eligible binding and current authority.

## 9. Network, local services and devices

The core offers no `network`, `local-service` or `devices` at any adapter level. The gate returns `Unavailable`
before any lookup, account work, handshake, OS query, device enumeration or queueing. This applies in development,
headless hosts, browsers and native helpers. `craft-ext check` and the gate refuse an entry listing any of these
operations, even as optional. The owner must open a later phase before a qualified host can offer it.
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

A browser build uses the same gate and bounded worker messages. The trusted worker bridge exposes only `craft.host_call`
to Wasm. No guest access to fetch, DOM, storage or browser credentials. The app offers picker reads, snapshots or reviewed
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
open, local peer exchange and device enumeration. Neither declaration binds in the core.
A direct wire request through each refused route gets `Unavailable` even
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
Bind the comparison to one exact predecessor and decision generation. Recheck it at the
update commit under §8. A simultaneous revoke, disable or policy change invalidates that
comparison. Never union decisions from older versions. Include newly exposed readers,
resource recipients, sensitive derivations and release routes in the ceiling comparison.
If the new digest asks for the same or less and continuity holds, write a grant for the
new exact key with only the intersection of the already approved scope and the new
declaration. Preserve refusals, off state and suspensions. Only a previously active
entry passing all current requirements can continue as active. Never overwrite a decision
already made on the target. Retry clears recoverable failures and repeats binding and
approval checks. It cannot restore withdrawn permissions. Replacement choices, pickers, action tokens, accounts, session
handles and pending work never carry over. Native's exact library and policy are part of
its scope. Broadening, a new entry, ambiguous comparison or lost continuity requires review
before the target can become Active. An optional addition can be declined in that review.

An old pin stays usable under its own policy unless [locally blocked](#changing-profiles-and-removing-installations).
Check both digests at update commit. A blocked predecessor cannot carry activation forward.
Rebind saved placements only in an explicit, undoable operation. A user can
open or roll back to a previously approved digest if it is still eligible. Settings can
copy between proven same-source digests only through an explicit schema-validated preference
copy. Scope saved locations and store data to the verified package installation. On update, recheck the scope and
source authority before issuing a new handle or delivering stored data. Never carry private data or location authority
to an unrelated installation. Broker credentials stay separate. The catalogue and distribution
are irrelevant to a local decision.

### Licence files

Define format 1 in one shared canonical codec used by the signer, inspector and host.
Start the signed bytes with the literal ASCII purpose `craft.licence` (no terminator)
followed by one unsigned format byte, currently 1. Freeze its package-id and feature
length encodings, term tags, date encoding and installation-code presence tag before any
format-1 file is issued. Preserve the exact byte recipe alongside a frozen signed fixture.
Then encode the package id, feature names, term (licence with optional expiry or trial
with required expiry) and optional installation code. Distinguish both terms and every
absent value unambiguously. Reject a different purpose or unknown format even with a
valid signature. Never reuse a retired feature name or change its meaning within a package.
The user adds the file in the Plugins window. Offline, the host verifies the signature with the installed
package's `licence.key`, matches the package id, checks every name against `licence.features` and verifies the
term and any installation binding. A missing, expired, mismatched or invalid file grants no entitlement.
Select one verified file per package installation in the app profile. Recheck it
against each exact loaded package, including old pins. Never union features across files
or digests. Refuse an invalid replacement without dropping the prior selection.
For each term use only the signed, unique names in canonical order. An empty set
grants no named feature. An expiry date includes that UTC day. If the date cannot
be checked, a time-limited term gives `None`. Offline verification makes no claim
to defeat clock rollback. Show the verified state and any import error separately.

For installation binding, the host shows an opaque per-installation code. The user can copy the code to the vendor.
The code is local to the installation. The guest gets neither the code nor machine identifiers.
`cx.entitlement() -> Entitlement::{Licensed { features, until }, Trial { features, until }, None}` reports only the calling
package's current entitlement. Return `Licensed` for a valid licence, `Trial` for a valid trial and `None` otherwise.
Only `SessionCx`, `PlanCx` and `PrepareCx` expose it. A Processor receives it as a read-only input.
Pin a host generation and the verified state when supplying this input. Change the
generation on replacement, removal or expiry, even across a remove and re-add of the
same file. Check it before reuse and handoff, including an export switch. Retire
dependent session state, plans, prepared audio and pending replies. Reprepare off the
audio thread. A final run that does not depend on the entitlement continues across expiry. A dependent run
pins the verified generation, including dependencies inherited through session state and caches; its lease ends
at the signed UTC cutoff, or earlier on a selection change. Recheck at new work, reuse and handoff. At lease end,
retire dependent work still awaiting durable handoff, including held runs, and offer an explicit retry under the
current entitlement. Preserve [winning units](#output) and existing edits.
No installation code, file or live generation goes into a document.
The result grants no host authority or activation. There is no activation service, dongle or network request.
No expiry disables an installed, approved package. A licence term, a catalogue index, a publisher key or a platform
signing certificate that runs out never changes an entry's enabled state or grant, and never makes its saved data,
its preserved slot (Q16) or its winning units unreadable. Licence expiry withdraws only the named features, as above;
behaviour the package offers without a licence keeps working. An out-of-date catalogue stops only catalogue refresh
and catalogue installs (X57).

A licence selection and an installation code belong to one installation. Before uninstall, including of a blocked
build, the Plugins window says that the selection and code will be lost. After a reinstall, a still-valid unbound
licence file can be imported again; a bound file needs reissue for the new code. Removing one digest keeps the
surviving installation's selection, verified against each remaining digest.

At the first licence gate compare pack output with the frozen signed bytes and verify the
fixture in the current host and inspector. Require the exact `Licensed` and disjoint `Trial`
sets. Change only the purpose, format byte or verification key in separate runs. Each file
alone yields `None`. Repeat the two prefix changes with valid test signatures. Reject failed
or cancelled replacements without losing the original selection. Two trials ending on the
same date must return their own disjoint names. A verifier returning `None` for every file
fails the valid cases. A grammar change uses a new format and proves the prior format still
verifies.

## 11. Plugin-to-plugin commands

An entry can call another entry's explicitly exposed, versioned Command through the gate.
The nested call shares no mutable memory, storage or direct guest IPC with its caller. An exposed command names
typed input and output schemas, the exact target entry and version and its maximum effect
contract. The caller also declares the exact command and its effect ceiling. A change to
the target's semantic contract needs a new declaration. Name the target with the host's
bound descriptor. Accept no foreign handle as an argument or result.

The gate keeps the root principal and a host-owned list of every selected implementation,
activation generation, versioned exposure and effective scope through final delivery and commit
(D152). At each hop intersect the previous ceiling with this edge, the target's permitted
declaration, current restrictions, offer and projected inputs. A refusal at any hop holds.
The root supplies the grants. A target can further restrict execution but cannot lend a grant.
Check native execution separately for each implementation. Audit the whole path.

Use fresh caller-bound instances. Accept only bounded reads and staged edits in the root
transaction. Deny access to settings, external publication, Job starts and gestures on this
route. Return validated typed values under the inherited restrictions. Never send a foreign
handle back. Reject occupied actors, cycles and paths beyond `command.depth` (4 nested calls).
Charge one cumulative caller budget. Recheck even a returned intermediate binding when
committing the outer draft. If it has retired, discard the draft. Preserve origin on derived
events and suppress privileged follow-up triggers.

This rule also applies to generated command expansion. A guest-to-guest route without a
versioned public binding remains unavailable. For [nested raster plans](compute.md#nested-effects)
use the same cumulative restriction along each child path with `nest.depth`. A child receives
only declared image ports. For sibling outputs preserve dependencies from every contributing
path through joins, cache hits and display. A built-in adds no authority.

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
A record, fallback, thumbnail or session value produced with private show inputs stays private even
if attached to a public slide. Generate public renditions from public inputs. Drop queued private
images and expose a blank public surface during [projection changes](apps/deckcraft.md#show-identity-and-reuse).

No guest telemetry. No automatic upload of plugin activity, diagnostic output, document
content, package identifiers or guest memory. An explicit diagnostic export uses a trusted
preview. Drop guest strings from policy receipts. Record checked operational fields locally
per entry, including time, operation, direction, scoped object or byte counts,
outcome and an opaque correlation id. Use trusted session labels and reviewed recipient
names. Redact paths, user text, tokens, URLs with parameters, raw handles and account secrets.

Record denials, data delivery, mutation commits, send handoffs, completion and unknown
outcomes. Aggregate repeated media accesses by scope and job without counting denied or
unpublished bytes as delivered. Apply `activity.age` (30 days) and `activity.records` (1,000 records per entry).
Keep this log apart from diagnostic text and settings. It is clearable by the user.
Pre-reserve a receipt for sensitive publication. If reservation fails, refuse the
publication and show the reason. Expose dropped-event counts. No logging on the audio thread.

### Diagnostics and replay

Separate three destinations. A user-facing report is attributed guest content, subject to
the same authority and audience as a view. A host journal or crash report contains only
approved structured fields, bounded host codes and counters. A replay capture includes input
and therefore requires separate admission. A trap, developer switch or subscription is never
that admission.

Use the exact app profile, session and entry authority for live diagnostics. Redact **before**
queueing, formatting JSON, logging, indexing, copying a report or streaming to a tool. Keep
guest strings, panic locations, widget values, arguments, cursor bytes, thumbnails and
document or file hashes out of ordinary diagnostics. Host symbol offsets and code digests
can identify a build. A guest-visible count covers only authorized rows. Suppress retired
subscriptions, including their queued bytes. A profile change cannot redirect an old report.

For full replay, raw developer logs or debugger attachment use an explicitly selected,
isolated synthetic fixture session. Enforce this at source admission. The test host supplies
the fixture and simulated replies, with no production documents, real grants, trusted input
or live broker resources. A filename or guest assertion cannot classify data as synthetic.
Bind the complete capture to host-held fixture provenance before accepting it in the
[local replay tool](tooling.md#7-debugging). Require the same isolation at replay.
Private migration phases never produce a capture. A trusted, user-reviewed offset
report permits offline symbol lookup only. It supplies no trace or debugger authority.
Use fixture-local identifiers throughout. Refuse mixed or unknown inputs before recording,
including a later Job unit. No partial trace is a valid replay. Real-document failures
get the redacted host report only. Never promise that arbitrary guest bytes can be scrubbed
into a faithful, shareable reproduction.

## 13. Resource limits

[limits.md](limits.md) owns every budget value, its scope and who can raise it. A budget gives no data authority.
The host reserves budget before starting work and releases it when the resource is reclaimed. Apply the same
account to setup, nested calls, guest cleanup and result validation. Count refused calls and bound host dispatch
work before resolving effects.

### Charging a call

The five call quantities are `call.memory`, `call.work`, `call.elapsed`, `call.output` and `call.host_calls`.
Use the shape rows in [limits.md](limits.md#3-one-call-by-shape). Work is guest CPU time. Account separately for
bounded host dispatch. Elapsed time runs from admission to the validated reply, excluding only [authorized app-pump and user waits](engine.md#94-timeouts-cancellation-a-busy-or-modal-app).
Render, check and Job wall deadlines continue across waits. Still charge reserved resources while parked. Apply `job.parked` (5 minutes per parked action).
A parked action cannot refill its budget. Meter CPU work or use qualified per-worker accounting. Time elapsed and
interrupt independently of work metering. Replay uses deterministic work accounting.

- A Processor has no host calls. An Element charges its Processor and View parts to its placement.
  An Asset runs no guest code and uses its validation and decode budgets.
- [Live audio timing](engine.md#116-live-audio-timing) uses `audio.deadline` (the device period of the path).
  Keep authorized late output for an open destination and mark the overload. Only a trap or `audio.stop` (the longer of 2 device periods and 20 ms
  of the call's own thread time) triggers bypass. Substitute dry signal or silence for missing output on a trap,
  stop or missed helper block. Revoke separately retires all affected audio under §8.
- For `streaming@1`, validate the root or installed pack before arm. Check its generation at every delivery.
  Pin and charge preload heads. For live streams the host reads ahead and stages scheduled source intervals and admitted random pages under `stream.fill`
  (1 MiB per block per placement). Never map pool pages into the guest. Revocation retires the slots and
  pending fills, including any resident heads.
- User-started imports and exports run in the Job lane. Import and export probes and thumbnails use the Provider
  lane. A per-keystroke Provider uses its own shape row. A notify hook uses its notify row. Charge each pre-action
  check under `hook.check.each` (250 ms) and all checks for that event under `hook.check.total` (2 s).
- Before decoding check `wire.frame` (256 KiB per control frame), `wire.depth` (32 levels) and `wire.spans`
  (64 spans per message). Apply `span.bytes` (64 MiB per span by default). Apply the [runtime reservation rules](engine.md#102-the-budget-of-a-call)
  against `memory.pool` or `memory.pool.web`. Include idle instances and copies. Charge `helper.memory` (512 MiB by default)
  and `helper.threads` (1 worker by default) per helper. Apply [`helper.count`](native.md#authority-and-placement) through disposal, including documentless work.
- Apply `device.step.alloc` (256 MiB per placement step) and `device.array` (64 MiB per array) by default.
  Charge tiled work to the named units in [limits.md](limits.md#5-device-gpu). Use the broker and store limits in §6
  for disk and durable data, with reservations for outstanding work.
- Charge each page and each independent [batched read](engine.md#93-batching) as a host call. Apply `query.page.rows` (4,096 rows or 1 MiB per projection page)
  or `query.page.handles` (512 nodes per handle page).
  Charge one step per list edit, including `tx.set_many`, `tx.keys_set`, `tx.keys_shift`, `tx.keys_scale`,
  `tx.keys_remove`, `tx.rows_write`, `tx.items_patch`, `tx.move_rows` and `tx.refresh_links`. Validate each item and charge the bytes of
  all inline values under `draft.bytes` (8 MiB per Command, View or Tool draft, 64 MiB per Job unit).
  Apply `draft.steps` (1,000 steps per draft) and `fix.edits` (32 steps per fix alternative).
  Apply All is the host's reviewed union of alternatives. Large raster or blob content goes by reference and is
  charged to document storage rather than inline draft bytes.
- Faults discard unpublished output. Keep a reservation until the resource has actually retired. Pause an entry
  when repeated budget faults reach `call.overruns` (3 consecutive overruns). Audio lateness is not a budget fault.

### Job units, pause and resume

One uninterrupted run enters the guest once. Each unit has its own admission, clocks, receipt and `job.unit`
budget (30 s work, 60 s elapsed and 256 host calls by default). Apply `job.elapsed` (10 minutes of wall time,
waits included) to every unit through checkpoint or final return. A checkpointing Job has no total time or call cap (`job.calls`).
Apply `job.concurrent` (2 running Jobs per installation).

A guest cursor is arbitrary data, even when its type is a number. Accumulate restrictions
from every private input available to the segment, including start arguments, previous units,
the incoming cursor and inherited results. Releasing a lease or resetting counters cannot
remove them from a live heap. Retire the segment on scope loss. Apply the same restrictions
to reports, partial results and progress. Show only authorized fields to observers.

Before accepting `cx.checkpoint(&cursor)` check `job.cursor` (1 MiB) and local retention under
**all** those sources. Require durable permission for this exact recovery use. A document-owned
clip admitted for persistent placement analysis can qualify. A one-time picker alone cannot.
A people-derived result cannot enter a cursor (§6). Reject an ineligible checkpoint with
`Denied` before any unit edit. Check known incompatibilities at start. Use an admitted managed
input, or finish within one unit without a cursor. Do not claim resumable support otherwise.

Order each checkpoint with §8. If cancel or retirement wins, discard the open unit. If
publication wins, commit the edit, local cursor and checkpoint identity together, then release
unit leases. A failed commit advances neither edit nor cursor. Recover a lost acknowledgment
by the durable run and unit identity, without repeating the edit. File outcomes remain separate.
Check retirement, cancellation and pause in that order before admitting another unit. Pause
requests a save. Cancel closes admission now. A committed checkpoint can therefore return
`Cancelled` without permitting more work. Offer Keep or Undo for the committed group.
Never consume a new guest result to extend it. Cancel ends the run.

Offer Resume only for a paused or interrupted run with an eligible local checkpoint.
Revalidate the original installation, entry pin, variant, app profile, source stamps,
effective chain, audience, target, undo group and recovery permissions before delivering
any bytes. Invalidate recovery on revocation, expiry, lost lineage, undo or discard.
A later grant cannot revive invalidated bytes. A changed source requires a fresh run.
Retain independently committed document results under their normal history rules.
Only a user Resume starts a fresh instance. Read `cx.cursor::<T>()` once. Reissue live
handles, including any saved location under §6. Reacquire other files, destinations and
gestures separately. Document reopen starts no Job.

### What the user sees

Limits in the Plugins window shows each active limit, what is charged and the amount in use. On refusal show the
failed operation, requested amount, amount available and applicable action. Show memory, work time, elapsed time,
live Jobs, and use and quota for settings, cache and index. Show declared needs and machine admission separately.
The app applies limits for its slots as specified in [limits.md](limits.md). The user's Larger offline choice
changes only the offered offline Processor and Job unit work and elapsed limits. Past-default raises require a
prompt that states the size. Users can lower adjustable budgets and clear private data. A limit change retires affected work
before admitting it under the new value.

## 14. Negative relations required in CI

Run these through public entry points on Linux, macOS, Windows and every supported browser.
Use the actual packaged helper for qualified native offers. Run later broker controls on a fake host with the
phase open. Run the refusal cases with the core gate under §9. For each negative case, demonstrate a matched
approved control. Observe the sink outside the guest. Drive races
with barriers, injected clocks and faults. A platform without an offer must refuse it before
side effects. Such a refusal does not qualify that feature.

Generate a separate negative relation for **each operation** in the §2 access table. For each declared marker,
omit it with all grants present. For each required grant, withhold it with every marker present. Expect no data,
handle, notification, edit, publication or other effect from the denied operation. For operations with no family,
substitute a foreign input, binding or phase. For local accessors verify that they expose only delivered values
and cannot mint a live handle. Run each named variant in the cases below separately.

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
25. Revoke on either side of commit, cache insertion or export. At a fixed document revision, pause once before a fill and once after a warm hit before handoff. Only an already ordered complete outcome survives. No retired fill becomes visible and no warm result crosses a retired handoff.
26. Change selection while panel and drag callbacks are pending → old pixels, accessibility and capture are retired.
27. Use clipboard or device without matching gesture, scope or OS grant → no data movement or stream start.
28. Trigger after close or ask for a prompt from background work → no resumed access or modal.
29. Race storage reservations or use another entry's settings key → no partial writes, data leak or quota overrun.
30. Transfer a handle, call a more privileged entry or emit a deferred privileged trigger → no authority gain.
31. Request any later network, local-service or device operation in the core, including upload or stream open,
    with valid declarations and a synthetic matching grant → `Unavailable` before any lookup, account work,
    transport, OS IPC, device enumeration or queueing. Required and optional declarations both fail binding (§9).
32. Change destination, use a redirect, ambiguous address or private peer → no contact with a forbidden peer.
33. Change reviewed payload, exceed limits or replay account state → no excess data or secret exposure.
34. Change local port or route, or present an unauthenticated or different OS peer → no local exchange.
35. Replace helper, fail mandatory startup restriction or revoke at launch → no unconfined guest startup.
36. Attempt native access to outside files, secrets, descriptors or sibling state → no private bytes or mutation.
37. Attempt native network, loopback, OS IPC, device or raw GPU access → no connection or device effect.
38. Attempt native process creation, host memory access or resource overrun → no side effect outside its budget.
39. Resize a span, keep a writer or reuse stale sync → no host fault or guest-mutable published output.
40. Crash or hang a helper or terminate the app → no published partial result and eventual confirmed exit.
41. Finish after the device period without a trap or stop → keep authorized output in an open slot, mark overload, never bypass for lateness.
    Reject malformed and pre-seek blocks. A trap, stop or missed helper block supplies dry signal or silence.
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
54. Call `frame`, `frames` or `samples` with only `common::OwnFrames` on a foreign placement, unbound port,
    wrong channel or out-of-range interval → no delivery. Matched picture and audio sample frames pass.
    Request original file bytes or metadata through the same marker → neither is returned.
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
66. Fail a move after a reviewed overwrite. Restore unchanged attributable objects under the guard.
    Substitute an outside writer's byte-identical file before recovery → preserve it, block disputed
    targets and withhold success. Fail a barrier after a proven switch → show uncertain durability.
    In `Publish::PerItem`, keep earlier items and apply these checks to the whole affected item.
    Interrupt between image and sidecar, revoke and uninstall. On restart require the broker
    to account for both members, no guest resumption, no next item and no cleanup of disputed evidence.
67. Replay a resumed Job's handle, cursor-encoded grant, stale destination review or interpreter state → no access or
    repeated completed commit. Explicit Resume uses a fresh instance and rechecks any saved location before use.
68. Advance a leased document page and try an unpinned old handle, or forge a node handle from a projection value →
    no resource access.
69. Put an out-of-scope row last in `set_many`, `keys_set`, `keys_shift`, `keys_scale`, `keys_remove`, `rows_write`,
    `move_rows` or `items_patch`, or exceed the draft budget with one list → no prefix, history or watch event.
70. Exceed declared instance memory, a native worker reservation or the device limit during admission → refuse before
    allocating. Only the trusted host may show free capacity. Verify the projected refusal under D158.
    An offline time raise cannot enlarge memory, compound across retries or override a narrower slot cap.
71. Request a format absent from the clipboard offer or invoke “Show in folder” through a guest request →
    no clipboard data or shell action.
72. Pass a consumed transfer value as a refresh source or substitute a file hand-off without review → no second
    delivery or new file grant.
73. Change the source stamp during an own-placement analysis Job → no stale result commits. An unrelated edit
    preserves the matched-stamp control.
74. Try `tx.enqueue` without `motion::Enqueue`, `document.edit`, `files::Location` or the saved write grant,
    or fail a later draft step → no queue row. Check both marker omissions at compile time and in raw requests.
    Substitute an output preset for a render preset or change the selected revision before commit → no row.
    Start without confirmation or a covering batch → no file work.
75. Offer a chained exporter a different stage or use the input stage as a destination grant → no extra input
    or publication.
76. Spend the shared pre-action check budget or pass an interactive import through the Provider lane →
    no extra check work or admission under the wrong shape.
77. Request `assets` in an excluded folder or ask `single` about a hidden selection member → no item or count leak.
78. Probe an excluded field or target with `under`, `name_contains`, `has`, `equal`, `intersects`, `order`,
    `limit`, `project::<T>()` or `page` → no value, ordering or cardinality signal.
79. Replay `more`, `pin` a foreign id or change scope during `collect_all` → no new lease or partial result.
    On projection pages `iter` and `len` expose only delivered rows and `pin` cannot create a node handle.
80. Use `duplicate` or `duplicate_tree` in each of `Deep`, `Linked` and `Local` with a forbidden target or
    remap → no copy, redirect or leaked `IdMap`. Reuse a `DraftRef` in another transaction → no edit.
81. Address a sibling installation through `set_param`, `apply_preset`, `set_placement_data` or `placement_blob`
    → no change. Hide an external input in a Merge or Replace preset → no binding or file read.
82. Revoke between blob `write_page` and `finish` → prior reference intact. Use a foreign placement or range
    with `data`, `data_state`, `blob`, `len`, `read` or `g.blob` → no value, status, size, bytes or buffer.
83. Use `bind_streams` with a file outside the authorized root or pack → no slot or preload.
    Revoke after arm and try `start`, `seek`, `read`, `request` or `stop` on a retired slot or stream →
    no old samples, new fills or control of a replacement stream.
84. Watch `Topic::AppState` or call `cx.app_state` with only `common::SetAppState` → no invalidation or value.
85. Call `cx.set_app_state` with only `common::AppState`, on a different topic or from a timer →
    no colour, brush or preference change.
86. Watch `Job(handle)` or call `cx.job(handle)` for another package → no progress, status or existence signal.
87. Watch `Store(scope)` or drain `cx.changes()` after losing source access → no data, key or change signal.
88. Request `motion.keys` with only `motion::SelectedKeys` → no unselected keys.
89. Read a hidden binding through `expression`, `authored`, `evaluated` or `sample` → no source, value or
    diagnostic disclosure. Sample colour without media authority → no reduction.
90. Use an out-of-scope target in `set_expression`, `clear_expression`, `enable_expression` or `apply_fragment`
    → no changed property. A disabled plan cannot hide a forbidden binding.
91. Call `relink` with a save-only handle or a changed source digest → no source substitution.
92. Cross an excluded range with text `selection`, `windows`, `runs`, `comments`, `changes`, `fields`, `anchor`
    or `resolve` → no adjacent content, labels, anchor or count from that range.
93. Use `link_range` on protected text → no placeholder. Copy a valid link into a new session → no file refresh
    before a user action and no guest access to the sibling document.
94. Call `table.fork` outside a Job or include an unauthorized range → no snapshot. Change a forked source before
    `rows_write` → no block committed. Move protected formatting with `move_rows` → no row moved.
95. Use `create_sheet`, `rename_sheet` or `reorder_sheet` with only a cell write grant → no structural change.
96. Probe hidden pages through `print_facts`, `common::Structure`, `marks`, `measure_scale` or `signing_state`
    → no facts, marks, scale or signature metadata.
97. Reparent, reorder, change a role or change alt text with only a structure read → no change.
    Read marks or request `cx.host_flow(Flow::Sign)` without user approval → no redaction, signature or key.
98. Use a valid raster with an unauthorized target in `new_layer`, `write_region`, `write_mask`,
    `replace_selection`, `new_channel` or `replace_contents` → no image or selection change.
99. Reuse a CAD entity id after its generation changed or page catalog items outside the grant →
    no geometry, replacement identity or item disclosure.
100. Read metadata or bytes through a save pick → does not compile, because `Destination` has only `name()`; replay
     a `Destination` after its action, session or a revocation → `StaleHandle`, no bytes written (X42).
     A picked display name never resolves a sibling file.
101. Request `pick_folder` without a gesture, `list` with only `files::Location` or a child read with only
     `files::Folder` → no picker, listing or file bytes respectively.
102. Use `cx.location` or `Location::folder` without `files::Location` or before a user start → no root.
     Replay a saved name after removal → no new handle.
103. Call `read_text` with a Copy gesture or `write_text` with a Paste gesture → no clipboard access.
104. Call `cx.pixels` with only `media::Stats` or `common::OwnFrames`, or vary isolation or trim to expose a
     hidden dependency → no raster, bounds or tile.
105. Call `cx.stats` with only `media::Pixels` or `common::OwnFrames`, or include an unapproved region in a
     contrast pair → no statistic, count or pixel disclosure.
106. Substitute a stale or foreign raster in `cx.render`, `g.source`, `cx.recognise` or `read` → no graph output,
     words or tile. A preview cannot become a source. Local `size` and `layout` reveal no other raster.
107. Overdraw the allocation with `cx.raster_writer`, overlap a `write_tile` or `finish` with gaps or non-finite
     values → no usable source or document change.
108. Read `doc.motion()?.queue()` with only enqueue access → no snapshot. Request another package's renders through
     `Topic::Render`, `events::Render` or `cx.render_events()` → no event or receipt.
109. Substitute a track or time outside the bound `Streams`, `MuxPlan` or `sound.sound` window →
     no extra samples, frames or published packets.
110. Try `out.read_back` on unwritten bytes, another exporter, a previous destination, a backup, a chain input
     or a closed stage → no bytes. Reading a written range of the same live stage needs no input grant.
111. Cross package, profile or source scope on either store part with `get`, `set`, `remove`, `keys`, `write`,
     `read`, `usage` or `rebuildable` → no data, counts or mutation. Raising a library quota leaves User unchanged.
112. Supply `.derives(Derived::People)` alone → no pixel access. Use a declared people result as a parameter,
     bag value or cursor → no retained copy. Clear while writing → no retained result.
113. Change each signed licence field independently, including trial status or absence of an installation code,
     or expire a cached plan's entitlement → no licensed feature from the altered file or stale plan.
     Swap trials with equal dates and disjoint names. Repeat after a warm hit and between
     preparation and delivery. Re-adding the first trial cannot authorize a pending reply.
114. Make a call after opening a bound page, widen its draft, or revoke before OK → no extra action or commit.
115. Fault or cancel before checkpoint publication → neither cursor nor edit advances. Pause at a successful
     checkpoint or cancel immediately after its commit → one saved unit, no further service. Only pause can resume.
116. Ask an `expr.function` or a controls entry using `g.passthrough()` for an extra property or input →
     no document query or additional media.
117. Filter `cx.receipts` by a foreign package or sibling entry → no receipt, count, page change or destination label.
118. Submit a fix with a hidden edit in a list or the host's Apply All selection → no out-of-scope edit.
119. Present a sibling's grant through shared state or a pending page → no new call or publication right.
     Retire every dependent instance on revocation before retained data can reach a different scope.
120. In a generated command expansion let the first and last commands read both pages.
     Limit the middle step to A → no read of B. Revoke that step before outer commit → no edit.
121. Race Job admission against use of the same one-use destination by a sender alias →
     at most one writer. Failed admission preserves the sender's unused right. Cancel never restores a move.
122. Add a private failed export between two visible receipts → identical guest pages, revision,
     accessibility labels and wakeups. Keep distinct outcomes in the host journal.
123. Read a one-time input, drop its lease and checkpoint a counter → no save or edit.
     Separately checkpoint a durable input and withdraw its authority during the next unit →
     no second commit or recovery even when the second unit reads only public data.
124. Lose the acknowledgment of a committed checkpoint and cancel → recover exactly one edit,
     no Resume. Repeat with a crash alone → offer Resume only after validating the original pin and inputs.
125. Update a disabled entry or add a render reader to an enabled one → no automatic activation
     of the disabled entry or new reader. A prepared native variant has no running helper.
126. Return to the same profile name with an old queued reply and a reused slot number →
     no reply, accessible content or diagnostic crosses generations.
127. Change only a private caption in a trap or an expired handle's former label → identical
     host diagnostic fields or guest denial respectively. Try adding a real source during a fixture
     capture → reject before access, no replay from a partial trace.
128. Replay a recorded action after its pick expires or change its declared Job target →
     no inherited decision or resource. A fresh verified choice binds only the displayed recipient.
129. Write the same key under two disjoint source bindings with space available. Replace and
     remove it in one → no value, usage, watch or revision change in the other. Bind a second
     authorized reader to the first partition as the positive control.
130. Vary private occupancy while the same reservation fails both times → same guest error and
     tool projection. The authorized host can explain the different free amounts. Test crossing
     the admission threshold separately under the required contention policy.

Use the [paired host cases](research/authority-review.md#paired-host-cases) to test the same
rules across local edits, public display, document release and native delivery.

Run the same entry digest through EffectCraft and FilmCraft for installation, preview, export,
disable and reopen. Prove selection and proposal in WordCraft and DesignCraft. For every
exposed app command, generate argument branch, origin and missing-effect tests from the
registry. Generate scope subsets and state interleavings. Record app build, engine, package
digest and host policy. A CI pass for the fake host is distinct from proof for a shipped app.

## Open

- Which platform file backends pass target-specific overwrite and snapshot qualification first?
- Which real-time configurations and representative jobs meet their proposed default budgets?
- Which connector contracts will the owner approve for the first post-core offer?
