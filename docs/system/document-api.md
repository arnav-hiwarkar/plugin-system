# The document API

API 4 design · 12 December 2026 · Nothing described here is built yet.

## 1. One document, three ways to work

A session call gets a `Doc` for the document that caused the call. It describes one committed snapshot. A node names
something the editor can address. A property names a typed fact about it. A transaction describes a change. The app
checks the result and records one native undo step.

Start with the smallest surface that expresses the work.

| Level | Use it for | Example |
|---|---|---|
| Common node model | Discovering, inspecting and editing the public tree | Rename selected objects |
| Family | An operation whose meaning several editors share | Ease adjacent keys on a curve |
| App command | A particular editor's operation | EffectCraft's `layer.newNull` |

All three use the same snapshot, gate, typed references, transaction and error vocabulary. A family can add a semantic
operation like ripple trim. Expanding it into a sequence of guessed property writes would lose the editor's rules for
linked clips and transitions.

This command prefixes names in EffectCraft, PhotoCraft and VectorCraft. Each exposes `common.name` on its named objects.
The same package and entry work with layers or paths.

```rust
use craft_plugin as craft;
use craft::prelude::*;

type MarkNames = (common::SelectedNames, common::SetName);

fn mark_review(cx: &mut CommandContext<'_, MarkNames>, (): ()) -> Result<()> {
    let doc = cx.doc();
    let rows = doc.selection()?.nodes().project(common::NAME).all()?;
    doc.edit("Mark for review", |tx| {
        for node in rows {
            let name = node.get(common::NAME)?;
            if !name.starts_with("Review · ") {
                tx.set(node.id(), common::NAME, format!("Review · {name}"))?;
            }
        }
        Ok(())
    })
}

fn plugin() -> Plugin {
    Plugin::new().command("mark-review", mark_review)
}

craft_plugin::export!(plugin);
```

The examples use the local name `craft` for the `craft-plugin` dependency. The builder checks each entry's kind
and typed operations. `craft-ext build` runs the descriptor export once with no host call served and validates it.
`craft-ext pack` writes it to `plugin.json`.

The entry requires selection reads of identity and name, and selection edits of name. The projection fetches names by
page. `get` then uses local data. Unsupported targets reject the group. An empty or already marked selection makes no
history. Undo restores the old names. The command never chooses a tab, reads a project file or calls the app's undo
command.

A checker can instead return a finding for each missing prefix. The user chooses a fix. A Processor has no `Doc`. Its
plan and input buffers describe all the data it gets.

## 2. The common node model

### Identity and structure

A document has one root and an ordered ownership tree. Each other node has exactly one owner. The schema gives legal
child types, slots and cardinalities. Moving a child changes order or ownership. A layer's transform parent, an
instance's definition and a clip's source are references. They do not change ownership. Traversal follows children only.
Following a reference is a new read.

The app maintains a stable key per logical object in a document lineage. Keep an existing native key when it survives
save, move and undo. Otherwise assign one at object creation and persist it through the app's normal format and history.
Backfill older files deterministically in the versioned reader. Preserve missing plugin records during this step. See
[persistence](persistence.md).

| App boundary | Identity rule |
|---|---|
| EffectCraft | Keep item and layer keys. Give markers and keys their own identities independent of time. |
| FilmCraft and SoundCraft | Keep clip and track keys. Give each repeated effect or insert a placement key independent of slot. |
| MaterialCraft and TextureCraft | Qualify local keys by graph or texture set. Give the set a key before exposing it. |
| WordCraft | Introduce story and paragraph keys. A paragraph's skipped `rev` is a cache counter. Use mapped ranges until keys exist. |
| DesignCraft | Keep story, page and item keys distinct even for a story currently in one frame. |

A virtual row, cell, glyph or sample need not become a stored node. Use a family range or address. Only claim stable
node operations for objects the app can track. A layout-only page carries a layout generation and expires on reflow. An
app without persisted identity can offer snapshot ranges and session identities with explicit lifetime. It cannot bind a
requirement for durable references.

`NodeId` is a comparison key the host issues to this entry for this open document. It is an opaque handle. It stays
equal through rename, reorder and property edits within its live lease. It cannot be fabricated from a native integer,
printed as a path, serialized into a placement or used to acquire authority. Deletion retires it. Undo can restore the
same stored object with a fresh live handle. Reopen, grant retirement, replacement and branch switches require
rebinding. Duplicate, paste and import allocate fresh keys and rewrite internal edges with a complete old-to-new map. A
saved reference uses the app's typed link codec. The app resolves it afresh or reports it missing.

A `Node` couples identity with the pinned read view. An id remains usable only during its invocation or filtered
subscription. While that lease survives, the same id on a later `Doc` yields a new `Node` after a fresh check. A
relevant revision or scope change retires the lease even when the stored key survives. A handle table binds nonce,
class, principal, scope, document instance, object generation and lifetime. Revision-bound views also carry their source
revision. The SDK never supplies the host's stable key or exposes a nonce constructor.

### Public Rust surface

These are rustdoc-style signatures. Private fields are omitted. `'c` is the current call. `Result<T>` carries
`craft::Error`. `NodeId`, `Revision`, `Prop<T>` and typed id wrappers are `Copy`. `NodeAnchor` and `TextAnchor` are also
copyable opaque evidence handles. A `Doc` is a cheap borrowed view. Views and transactions cannot escape the call. The
`craft-plugin` prelude includes common types.

```rust
pub struct NodeId(Handle<NodeIdentity>);
pub struct Revision(Handle<SnapshotIdentity>);
pub struct Doc<'c>(&'c ReadView);
pub struct Node<'c>(NodeView<'c>);
pub struct Prop<T>(PropertyKey, PhantomData<fn() -> T>);

impl<'c> Doc<'c> {
    pub fn revision(&self) -> Revision;
    pub fn schema(&self) -> &Schema;
    pub fn limits(&self) -> &Limits;
    pub fn root(&self) -> Result<Option<Node<'c>>>;
    pub fn active(&self) -> Result<Option<Node<'c>>>;
    pub fn own(&self) -> Result<Option<Node<'c>>>;
    pub fn node(&self, id: NodeId) -> Result<Node<'c>>;
    pub fn selection(&self) -> Result<Selection<'c>>;
    pub fn query(&self) -> Query<'c>;
    pub fn catalogue(&self, kinds: &[CatalogueKind]) -> Result<Page<CatalogueItem>>;
    pub fn data(&self, owner: Option<NodeId>, key: DataKey) -> Result<ReadState<Bytes>>;
    pub fn clock(&self, id: ClockId) -> Result<Clock>;
    pub fn convert(&self, t: Time, to: ClockId, round: Round) -> Result<Time>;
    pub fn transform(&self, from: Space, to: Space, at: Option<Time>) -> Result<Map>;
    pub fn batch(&self) -> Reads<'c>;
    pub fn watch(&self, filter: Watch) -> Result<Subscription>;
    pub fn begin(&self, label: &str) -> Result<Tx<'c>>;
    pub fn edit(&self, label: impl Into<Text>, build: impl FnOnce(&mut Tx<'c>) -> Result<()>) -> Result<()>;
}

impl<'c> Node<'c> {
    pub fn id(&self) -> NodeId;
    pub fn ty(&self) -> TypeId;
    pub fn revision(&self) -> Revision;
    pub fn parent(&self) -> Result<Option<Node<'c>>>;
    pub fn children(&self) -> Query<'c>;
    pub fn references(&self, edge: PropertyKey) -> Result<Page<NodeId>>;
    pub fn get<T: Field>(&self, prop: Prop<T>) -> Result<T>;
    pub fn at<T: Field>(&self, prop: Prop<T>, time: Time) -> Result<T>;
    pub fn source<T: Field>(&self, prop: Prop<T>) -> Result<Source<T>>;
    pub fn value(&self, path: &PropPath, at: Option<Time>) -> Result<Value>;
    pub fn anchor(&self, fields: &[PropertyKey]) -> Result<NodeAnchor>;
}

impl<T: Field> Prop<T> {
    pub fn key(self) -> PropertyKey;
    pub fn spec<'s>(self, schema: &'s Schema, ty: TypeId) -> Result<&'s PropSpec>;
}

pub enum Source<T> { Static(T), Animated(CurveId<T>), Computed(Computation) }
pub enum Value {
    Null, Bool(bool), Int(i64), UInt(u64), Number(f64), Text(String), Enum(Symbol),
    Color(Color), Point(Point), Transform(Map), Time(Time), Span(Span), Node(NodeId),
    List(Vec<Value>), Struct(BTreeMap<Symbol, Value>), Buffer(BufferRef),
}
pub enum Seg { Name(Symbol), Index(u32) }
pub struct PropPath(pub Vec<Seg>);
```

`active` returns the active editing container. `own` identifies the calling placement, if any. `root`, `parent` and
`active` return `None` when outside the projection. A reference property can be nullable only where the schema allows
it. A filtered read cannot distinguish a withheld target from an absent one. Filtering a list also hides original
indices and counts.

`Field` is sealed over wire types. The schema supplies the unit and bounds of a number. A generated `Prop<Angle>`
rejects a length at compile time. A dynamic inspector can use a checked `PropPath`. Segments are explicit, so a field
named `0` differs from index zero. A list index expires with the snapshot. Structural edits invalidate pending indexed
writes to that list. Use node ids for moves.

`get` evaluates at the captured clock position. `at` requests a specific sample. Static values are constant. A timed
value without a position returns `TimeRequired`. `source` distinguishes authored values, curves and computed outputs
such as bounds or a formula result. It returns only the allowed descriptor of a computation. Its inputs need their own
checks. A computed field is read-only. To modify it, change the source through an advertised operation. Setting a keyed
property requires a key operation or an explicit curve replacement. Never erase a curve by setting the base value.

### Schema and offer

```rust
pub struct Schema {
    pub app: AppId,
    pub version: Version,
    pub kinds: Vec<KindSpec>,
    pub clocks: Vec<ClockSpec>,
    pub spaces: Vec<SpaceSpec>,
    pub families: Vec<FamilySpec>,
    pub reserved_data: Vec<Namespace>,
}
pub struct KindSpec {
    pub name: TypeId,
    pub identity: Lifetime,
    pub props: Vec<PropSpec>,
    pub children: Vec<ChildSpec>,
    pub ops: BTreeSet<OpId>,
}
pub struct PropSpec {
    pub name: PropertyKey,
    pub ty: PropType,
    pub mode: Modes,
    pub unit: Unit,
    pub space: Option<SpaceRole>,
    pub clock: Option<ClockRole>,
    pub bounds: Bounds,
    pub access: Access,
    pub personal: BTreeSet<PersonalField>,
}
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
pub enum PersonalField { Location, Faces, Contacts, Rights }
impl Schema {
    pub fn kind(&self, name: TypeId) -> Option<&KindSpec>;
    pub fn prop<T: Field>(&self, ty: TypeId, key: PropertyKey) -> Result<Prop<T>>;
    pub fn lookup(&self, ty: TypeId, path: &PropPath) -> Result<&PropSpec>;
    pub fn covers(&self, needs: &Requirements) -> Result<Binding>;
}
```

The static offer contains a canonical JSON `document` member. This is one minimal node schema for a root-only app.
Optional arrays default empty. The registry defines each operation separately.

```json
{
  "app": "example",
  "version": {"major": 1, "minor": 0},
  "kinds": [{
    "name": "example.project",
    "identity": "durable",
    "props": [{
      "name": "common.name", "ty": "text", "mode": ["static"],
      "unit": "plain", "bounds": {"max_bytes": 255}, "access": ["read", "set"]
    }],
    "children": [],
    "ops": ["node.get@1", "tx.set@1"]
  }],
  "clocks": [], "spaces": [], "families": [], "reserved_data": []
}
```

`PropType` mirrors `Value` with explicit nullability, enum members, reference target type sets, list bounds, required
struct fields, dimensionality and buffer layout. `ChildSpec` names a slot, accepted type set, minimum, maximum and order
rule. `Access` lists read, filter, sort, set, key and propose operations separately. It describes implementation
support. Permission is checked per request. Dynamic restrictions such as locks can only narrow it. `personal` identifies
every personal field class carried by the field. Schema metadata describes supported fields. The gate still checks the
declaration and grant before any field value or observation can reach the entry.

Derive `DocumentNode` on a small app projection struct over its Rust model. Annotate each exported field with a stable
wire key, getter, unit and supported operations. Bind setters to typed draft methods. Private fields have no projection.
The derive checks signatures and emits `KindSpec`, read/write dispatch and fixtures from the same declarations. A
computed getter has no setter. Use generated parameter metadata for effect properties. No reflection over arbitrary
saved JSON.

An app's `xtask export-contract` initializes its actual registry per target, joins the document schema, slots and family
descriptors and writes `offers/<app>.json`. Sort sets by id. Preserve declared order in ordered arrays. Reject duplicate
keys, unresolved edge types, impossible child bounds and operations without handlers. CI regenerates and diffs the
artifact. The kit consumes reviewed inventories and generates constants, validators, bindings, docs and compatibility
tests. A minor adds optional fields with explicit defaults. Changed units, topology guarantees, authority, identity or
required fields need a new major. A document format version has a separate lifetime.

### Units, spaces and time

```rust
pub struct Rate { pub num: NonZeroU64, pub den: NonZeroU64 }
pub struct Time { pub clock: ClockId, pub count: i64 }
pub struct Span { pub start: Time, pub end: Time }
pub enum Round { Exact, Floor, Ceil, NearestEven }
pub enum ClockBase { Ticks(Rate), Frames(Rate), Samples(NonZeroU32), Beats(TempoMap) }
pub struct Clock { pub id: ClockId, pub base: ClockBase, pub origin: OriginTime }
```

Clock rates are reduced counts per second. Counts can be negative. Spans share a clock and are half-open. Use checked
wide integer arithmetic and round once at the destination. For example, frame 30 at 30000/1001 maps to sample 48,048 at
48 kHz with equal origins. Drop-frame changes labels only. Beats need a versioned tempo map and ticks per beat. A still
image has no clock. A clock conversion requires a unique mapping. Use a clip's time map for freezes, cuts and reverse.

Spaces carry an owner, generation, dimension, unit, axes and origin. A `Point` includes its space. Canvas pixels start
at the upper left edge with y down and centers at half integers. Page points are 1/72 inch. Lengths use declared
rational scales to metres. Unitless drawings require an explicit calibration. Distinguish ratio from percent, degrees
from radians, linear gain from decibels and colour planes from numeric data. Colour includes primaries, transfer, alpha
mode and reference white. A `Map` names both spaces and uses column vectors. Compose rightmost first. Reject a singular
inverse, missing camera/depth, mixed generation or unspecified pixel aspect. A view transform includes zoom, pan and
device scale. No screen coordinates enter a saved edit.

### Changes to the archived kit

Keep `plugin-sdk/src/doc_core.rs` as the base. Move the wire types out of `wire.rs` and `doc_core` into
`craft-plugin-wire`. Extend `Schema::covers` to check topology, clocks, limits, lifetime, operation versions and tested
behavior. Replace `NodeRef(u64)`, the single `TimeBase` and raw `DocValue::Bytes` with handles, clocks and buffers.
Preserve `DocRead`, `DocOp` and `DocEdit` as generated requests. Replace positional `DocInfo` matching with typed
responses. Keep the `DocRead::Data` namespace check in `plugin-host/src/doc_check.rs`. A `DataKey` is relative to the
entry, bounded and quota charged. Document data follows undo and copy policy. Private settings stay outside the
document. Static catalogue records list bound command, effect, transition and preset descriptors only. They cannot
enumerate project content or mint callable operations.

## 3. Read a snapshot

```rust
pub struct Selection<'c>(SelectionView<'c>);
pub struct Query<'c>(ReadPlan<'c>);
pub struct Page<T> { pub items: Vec<T>, pub next: Option<Cursor<T>>, pub cost: Cost }
pub struct Cost { pub calls: u32, pub rows: u64, pub control: u64, pub bulk: u64 }
pub enum ReadState<T> { Ready(T), Empty, Missing, Pending }
pub enum Part {
    Object(NodeId), Property(NodeId, PropertyKey), Key(KeyId),
    Text(TextRange), Cells(CellRange), Time(NodeId, Span), Region(NodeId, Region),
}
impl<'c> Selection<'c> {
    pub fn epoch(&self) -> SelectionEpoch;
    pub fn primary(&self) -> Option<Part>;
    pub fn direction(&self) -> Option<SelectionDirection>;
    pub fn parts(&self) -> Result<Page<Part>>;
    pub fn nodes(&self) -> Query<'c>;
    pub fn single(&self) -> Result<Node<'c>>;
}
impl<'c> Query<'c> {
    pub fn under(self, root: NodeId) -> Self;
    pub fn of_type(self, ty: TypeId) -> Self;
    pub fn name_contains(self, literal: &str) -> Self;
    pub fn has<T: Field>(self, prop: Prop<T>) -> Self;
    pub fn equal<T: Field>(self, prop: Prop<T>, value: T) -> Self;
    pub fn intersects(self, rect: Rect) -> Self;
    pub fn project<T: Field>(self, prop: Prop<T>) -> Self;
    pub fn order<T: OrderedField>(self, prop: Prop<T>, direction: Direction) -> Self;
    pub fn limit(self, rows: u32) -> Self;
    pub fn page(self, rows: u32) -> Result<Page<Node<'c>>>;
    pub fn all(self) -> Result<Vec<Node<'c>>>;
}
impl<T> Page<T> {
    pub fn more(&mut self) -> Result<Option<Page<T>>>;
    pub fn collect_all(self) -> Result<Vec<T>>;
}
```

`selection` includes direction, primary part and a host ordering. `nodes` returns distinct whole object targets in that
order. It refuses a mixed or partial selection instead of widening a caret, pixel mask or selected key to its owner.
`single` requires exactly one whole object. Family selectors handle parts. No selected object means an empty query,
never the active object.

`doc.query` starts at all permitted nodes in document preorder. `under` intersects with strict descendants. `children`
uses immediate children only. Predicates intersect. `has` checks property support. `name_contains` matches a literal
UTF-8 substring on named objects only. A value predicate on heterogeneous types requires `has` or a compatible type
restriction. Reject unsupported projections, filters and orderings. Equality uses typed canonical values and exact UTF-8
text. Sort by the requested keys in order, nulls last, ties by projected document order. Spatial queries require
matching spaces and the advertised bounds projection. No arbitrary functions.

A write-only target arrives through the invocation. A `document.edit` grant alone never exposes old values, lookup
results or the surrounding selection. A write receipt contains status and permitted opaque references only.

The adapter pins immutable data or a versioned reader. A read returns exactly that revision or `StaleSnapshot`. Editing
elsewhere never advances a cursor in place. Tokens for scoped views change only when the visible projection changes.
Internal publication still checks real dependencies. Record selection, source, schema, layout, time-map, evaluation and
grant generations when relevant. A stale job reading a frozen authorized snapshot may finish analysis, but cannot
publish stale work.

| Coverage | What the gate projects |
|---|---|
| Selection | Exact selected objects, fields and clipped ranges captured by the host. Descendants only when named in the approved selection policy. |
| Visible | Intersect granted coverage with a captured view's visible items, ranges and regions after clipping. Exclude overset, hidden and offscreen content. |
| Chosen objects | Intersect granted coverage with a host-confirmed set of identities and subranges. New siblings and substitutions stay outside. |
| Whole document | Public fields of the bound document. Hidden layers, notes and attachments still require named field coverage. |

The enable sheet grants selection or whole document under `document.read`. Visible and chosen are additional
restrictions on those grants. A visible-only selection is their intersection. A picker cannot widen the grant. A changed
selection or viewport invalidates dependent reads and cursors. Reads use the intersection before traversal, counting,
predicates, sorting, error reporting and paging. A computed value needs approved dependencies or an explicit host-safe
projected result. A selected group cannot reveal hidden members through a count, bounding union or a composite image.

Location, faces, contacts and rights data each require a named class in the entry's `document.read` scope and a separate
consent line. The gate checks each requested field and all dependencies against the live grant before querying,
filtering, sorting or emitting an invalidation. Common and family views use the same classification. Whole document
access and `media.read` alone cannot supply those fields. See [permission scopes](permissions.md#documentread).

Reads whose data may be absent or delayed use `ReadState`. `Ready` carries the requested data. `Empty` means the
authorized source exists and the requested view contains no data. `Missing` means the expected source or data is
absent. `Pending` means the host knows the source but its data is still being acquired or prepared. Use these states
only after admission. A withheld identity follows the opaque handle rules. It cannot be probed with a status code.
`Pending` never waits for I/O or silently supplies an empty value. Watch the relevant change and read a new snapshot.

A page defaults to 128 rows and accepts 1–512. It ends earlier at the response byte limit. The typed cursor binds
principal, snapshot, projection, query digest, order and continuation. `more` consumes it once. A scan with no matches
can yield an empty page with a continuation if it advanced through admitted rows. A row too large for one page needs a
bulk field or `TooLarge`. `all` and `collect_all` drain up to 4,096 rows and the aggregate budget or fail without
truncation. `limit` explicitly bounds the desired result before paging. Never infer completion from page length.

A projected page costs one host call, a scan or index lookup in the app, plus returned control bytes. Repeated `get` on
a projected property costs zero calls. An unprojected property costs one read unless batched. The host debits work for
tested rows, sort storage and computed dependencies even on cache hits where applicable. Guest cost counters describe
its own returned projection. Keep private work counters in host diagnostics. Record crossings, decode, evaluation,
copied bytes, resident bytes and guest time separately. Timing is diagnostic, never an authorization test.

`BufferRef` describes a lazy resource and its allowed layout. Request tiles, sample intervals, UTF-8 windows or geometry
chunks. `Buffer<T>::view(&self) -> Result<&[T]>` borrows a checked call-local slice. Page metadata never triggers a
decode. The host reserves decoded size before materialization. Release slices before reusing an arena. Jobs receive
separately scoped inputs. No mapped slice, borrowed page or lazy cursor can keep a document alive after cancellation.
The kit invalidates the backing resource on retirement even when a guest retains the selector.

## 4. Watch committed changes

```rust
pub enum Topic {
    Selection, Document, Structure, Property, Time, ActiveDocument, Tool,
    Text, Layout, Recalculated, Media, App(TopicId),
}
pub struct Watch {
    pub topics: Vec<Topic>,
    pub nodes: Vec<NodeId>,
    pub types: Vec<TypeId>,
    pub fields: Vec<PropertyKey>,
}
pub struct ChangeSet {
    pub subscription: SubscriptionId,
    pub from: Revision,
    pub to: Revision,
    pub topics: Vec<Topic>,
    pub changes: Vec<Change>,
    pub reset: bool,
    pub origin: OriginClass,
}
pub enum Change {
    Added(NodeId), Removed(NodeId), Moved(NodeId), Dirty(NodeId, Vec<PropertyKey>),
    Selection(SelectionEpoch), Invalidated(Topic),
}
```

Install the subscription and capture its initial projection in one ordered operation. Queue changes since that
projection or send a reset. Empty filter lists mean no extra restriction. Union members within a filter and intersect
the filters. Deny inaccessible filter fields. Deliver `ChangeSet` on a new session call. `ui.watch` uses the same
source. Dropping a subscription, closing a document or retiring the entry stops delivery. Unattended `hook.event`
subscriptions require `background` and the corresponding read scope.

Publish one document delta after native commit, including undo, redo and accepted remote changes. Preview, failed draft
and canceled gesture produce none. Selection, tool and transport changes are separate committed view events. They can
have equal document revisions. An event carries invalidations only. A read in response captures the latest admitted
view. Never reuse a revision as the sole selection or time cache key.

Filter before queueing and again at delivery. A selection-only subscriber can observe a new selection epoch and changes
to still-selected permitted fields. On departure send a selection reset without the former object's fate. Remove handles
before delivering it. No old values, foreign counts, names of collaborators, unselected ids or sequence gaps from
private edits. A removed id is a tombstone for comparison only within an authorized subscription.

Coalesce pending deltas per subscription by taking the first base, last result and union of dirty fields. Collapse add
then remove to nothing if unseen. A move invalidates both allowed containers. Use one reset on ambiguity, a
discontinuity or overflow at 256 pending changes. Keep the latest selection and time. Suppress empty notifications. A
reset requires re-querying the projection.

The host records root invocation, ordered entry ids and causal depth across jobs and event edits. A guest sees only its
permitted origin class. A reaction gets a fresh invocation and transaction. Suppress delivery back to an entry already
in that chain. Stop after four entry hops, counting nested commands. An event cannot spend another entry's grants.
Propagate the originating authority as an additional ceiling. Coalesced origins retain the union of exclusions and
greatest depth. If it cannot fit, permit refresh only. Timers cannot reset inherited work. Rate-limit independent roots
per entry. Log a bounded loop diagnostic. A new physical user action starts a new root.

## 5. Edit once

```rust
pub struct Tx<'c>(DraftBuilder<'c>);
pub struct Made<T>(DraftSlot<T>);
pub enum Target { Existing(NodeId), Created(Made<NodeId>) }
pub enum Place { First, Last, Before(Target), After(Target) }

impl<'c> Tx<'c> {
    pub fn create(&mut self, parent: impl Into<Target>, slot: SlotId,
                  place: Place, init: NewNode) -> Result<Made<NodeId>>;
    pub fn duplicate(&mut self, node: impl Into<Target>, mode: CopyMode) -> Result<Made<NodeId>>;
    pub fn move_to(&mut self, node: impl Into<Target>, parent: impl Into<Target>,
                   slot: SlotId, place: Place) -> Result<()>;
    pub fn delete(&mut self, node: impl Into<Target>) -> Result<()>;
    pub fn set<T: Field>(&mut self, node: impl Into<Target>, prop: Prop<T>, value: T) -> Result<()>;
    pub fn link(&mut self, node: impl Into<Target>, prop: Prop<NodeId>, to: Target) -> Result<()>;
    pub fn set_value(&mut self, node: Target, path: PropPath, value: Value) -> Result<()>;
    pub fn select(&mut self, targets: &[Target]) -> Result<()>;
    pub fn set_data(&mut self, owner: Option<Target>, key: DataKey, value: Option<Bytes>) -> Result<()>;
    pub fn require(&mut self, evidence: Evidence) -> Result<()>;
    pub fn validate(&mut self) -> Result<Validation>;
    pub fn preview(self) -> Result<Preview>;
    pub fn commit(self) -> Result<()>;
    pub fn abort(self);
}
```

`begin` binds the label, captured scope and base revision. `edit` wraps begin, build and commit. A UI binding's
`transaction` forwards its localized label and closure to `edit`. Any staging error poisons the transaction even if
caught. Dropping an open `Tx` aborts. One invocation has one outer edit. Helpers borrow `&mut Tx`. Nested app edits join
it. Refuse a second root, transaction escape, recursive guest dispatch or a request to mutate history. An explicitly
bound nested Command uses a fresh caller-bound instance with intersected declarations and the originating grants.

```text
Idle → Open → Staged → Validated → Sealed → Published
         │       ↑        │          │
         │       └─ new step         │
         │                └─ preview → Displayed → Discarded
         └──────── any failure before publication → Discarded
```

1. Staging records typed instructions locally. Only node-producing instructions return a `Made`.
   Its private slot binds a transaction and earlier result with an expected type. The verifier
   rejects forward, foreign, deleted, non-producing and wrong-kind references. `Made<NodeId>`
   converts to `Target`. Typed family results convert through their checked node projection.
2. Validate known effects, then resolve dependent instructions in order against a private draft.
   Recheck each operation, including family lowering and nested commands. A newly made node is
   confined to its admitted subtree. Reads on `Doc` still see the original snapshot.
3. The app runs native constraints, locks, cycle checks, reference repair, range checks, reflow,
   invalidation planning and history preparation. Validate the actual diff, including indirect
   changes. Reject unauthorized cascades. Derived cache invalidation has no authority to edit.
   `validate` explicitly asks for this pass. A new instruction invalidates the result.
4. Validate each typed result, its owner and cardinality before leaving the rollback boundary.
   Reserve response, history, event and journal storage. The archived `runtime/doc.rs` checked
   `DocMade` after `host.edit`. A malformed result must still be able to discard everything.
5. `commit` seals the batch for the successful outer call reply. It runs validation if needed.
   A trap, error, cancellation or budget overrun after sealing still discards the draft.
   The SDK's `Ok(())` means submitted. The app reports the terminal receipt to the invoker.
6. Under the app's write boundary, recheck permission generation, source identities, dependencies,
   revision, scope and cancellation. Swap document, selection and history together. Publish one
   change set after success. Revoke and publish share that ordering point. A lost reply retrieves
   the matching receipt by invocation and batch digest. Never execute an unknown outcome twice.

One content change creates one step labelled with host attribution, for example “Mark for review · Layer Tools”. The
host sanitizes the supplied label and records the actual entry and principal. An empty diff creates none. A
selection-only update uses editor view history where supported. Keep redo intact on failure. Restore pending formatting,
transport requests, clipboard intents, dirty flags and preview caches. Preserve monotonic safety epochs. File output,
service calls, clipboard publication and device actions are separate authorized operations with separate receipts.

When an invocation both edits a document and produces files, stage the files through the broker, with the approved
destinations and limits. A staging failure stops the invocation before commit. Discard the stages if the document
transaction fails. After the document commits, recheck authority and publish each file through the broker. Return
the document outcome and a receipt per file, including files whose publication did not start. A publication failure
leaves the document commit in history. Undo changes the document only. A retry reconciles the receipts before any
new publication. There is no shared atomic commit.

A session entry can stage typed placement data from `cx.placement()` on a placement of the same package. The entry
must declare `document.edit` covering that placement and operation. It can receive a write-only placement handle.
The transaction checks the target, declared data type and version, and the 16 MiB ceiling. The committed value becomes
a declared Processor input and needs no Processor permission. See [the record](persistence.md#2-the-placement-record).

```rust
let placement = cx.placement::<DenoiseProfile>()?;
let doc = cx.doc();
doc.edit("Save denoise profile", |tx| placement.set_data(tx, profile))?;
```

A job hands off its snapshot and dependency set, including negative query results and ordering. Default to exact
revision. An app may admit a disjoint change only when its versioned dependency tracker proves identical inputs, target
identities, ordering, constraints and authorization. Rebuild on the newer draft and compare the intended diff. Otherwise
return `Conflict`. Reveal no private changed ids. The user can run again. Never replay an arbitrary guest callback
automatically.

`preview` consumes the draft and returns a host-owned rendering token. Render in an isolated branch with separate cache
keys. Never touch history, autosave, collaboration, export or watch topics. For a slider or `tool.pointer`, the host
captures one gesture, base and merge key. Each update builds a replacement preview from that base. Sequence numbers
discard late replies. Release submits the final absolute delta once. Escape, lost capture, changed base, closed view,
revoke or trap retires all previews. Do not hold a native undo group or write lock across events.

## 6. Propose a fix

```rust
pub struct Finding<A, F> {
    pub rule: RuleId,
    pub severity: Severity,
    pub message: Text,
    pub anchor: A,
    pub related: Vec<A>,
    pub fixes: Vec<Fix<F>>,
}
pub struct Fix<F> { pub label: Text, pub edits: Vec<F> }
pub enum TextFix { Replace(TextAnchor, String), Style(TextAnchor, StylePatch) }
pub enum NodeFix {
    Rename(NodeAnchor, String), Translate(NodeAnchor, Delta),
    Align(NodeAnchor, NodeAnchor, Edge), Set(NodeAnchor, PropertyKey, Value),
    RepairTagTree(TagTreeRepair),
    Family(ProposableFamilyStep), App(ProposableAppStep),
}
pub type TextFinding = Finding<TextAnchor, TextFix>;
pub type DocFinding = Finding<NodeAnchor, NodeFix>;
pub type TextResults = Vec<TextFinding>;
pub type DocResults = Vec<DocFinding>;
```

`text.checker` returns `TextResults` and `doc.checker` returns `DocResults`. The driver attaches entry, digest, rule
version, language, source revision, projection digest and a host finding id. The anchor identifies the exact evidence
and permitted target. Related anchors identify supporting evidence, never extra rights. Require `document.propose` for
submission and `document.read` for additional projections. A fix describes a staged transaction and may contain
structural edits. The app builds the draft from the returned data. The entry receives no live transaction and cannot
commit the fix. `document.propose` suffices for the declared fix. It confers no `document.edit` access.

Accept up to 128 findings per page, eight alternatives each and 32 edits per alternative within the byte budget.
Validate every anchor against the admitted input. Reject overlapping writes, unadvertised fix types, active content,
command strings, resource handles and executable fields. The accepted evidence anchors are opaque references to the
admitted projection. `Set` accepts only explicitly proposable scalar properties. A `TagTreeRepair` names allowed
reparenting, ordering or tag changes and carries evidence anchors for all affected nodes. The app validates the complete
structural diff, including indirect changes and native constraints. Show the source, affected objects, tracked-change
behavior and alternatives in accessible host UI. Dismiss one occurrence separately from ignoring a rule. Remove stale
decorations on invalidation. Family and app steps are closed, typed proposal operations from the offer. Resolve their
full effects in the app's private draft. A step cannot publish a file, run another entry or cause a side effect outside
that draft.

The user accepts one exact diff. Check the active provider, proposal scope, current evidence, protection, role, tracking
and user authority again. Rebuild the diff. A changed target or effect requires a fresh review. Apply as one attributed
user transaction and consume the acceptance once. An expired anchor yields `StaleAnchor` and a refresh. No fuzzy search
for matching words or names. A reviewed “apply all” validates the union and commits once or applies nothing.

Use `StaleRevision` for expired source evidence even if a position maps. Use `StaleAnchor` when the target itself cannot
be mapped.

## 7. Families

Each family is a Cargo feature of `craft-plugin`. `doc.motion()?` yields `motion::Read<'c>`. `tx.motion()?` yields
`motion::Edit<'_, 'c>` borrowing that transaction. The other accessors use their family name. The signatures below are
methods on these two types in each module. Typed ids wrap checked `NodeId` values. Narrowing an incompatible node
returns `WrongType`. Paged reads use §3. Mutators use §5. Short examples assume typed inputs and a surrounding `Result`
function.

Each family requires its named types, the common model and at least one declared read or edit. Every operation is
independently declared and tested. A binding requires the family plus every required operation and semantic guarantee.
This lets a text observer work in an editor without tracked changes. No family creates a separate authority path. A
semantic edit encodes one typed `DocOp`. Its expanded effects, work and history cost still count against the common
limits.

Host names below are proposed targets based on [app seams](research/app-seams.md). “Study” marks a host without local
source verification. A source mapping establishes a place to connect, never a passing family offer. The twelve families
cover the observed shared semantics. Notebooks and mail drafts use common nodes plus assets or text. Their product
actions stay app commands until two hosts share the same behavior.

### 7.1 Motion

EffectCraft maps compositions and layers. FilmCraft maps clip parameter curves through `effect_time_at`. FigCraft maps
`AnimProperty` on millisecond tracks. AniCraft maps exposures and symbol time separately. Only hosts with actual
compositions offer composition creation.

`comp` has size, pixel aspect, duration, clock and work area. `layer` has type, span, source, transform parent,
position, rotation and opacity. `effect`, `mask`, `marker`, `expression` and shape children have stable ids. Curves name
an owner, property, dimension and local clock.

```rust
impl Read<'_> {
    pub fn selected_keys(&self) -> Result<Page<KeyTarget>>;
    pub fn keys<T: Field>(&self, curve: CurveId<T>, span: Span) -> Result<Page<Key<T>>>;
    pub fn evaluate<T: Field>(&self, curve: CurveId<T>, at: Time) -> Result<T>;
    pub fn layers(&self, comp: CompId) -> Result<Page<LayerId>>;
}
impl Edit<'_, '_> {
    pub fn layer(&mut self, comp: CompId, init: LayerInit) -> Result<Made<LayerId>>;
    pub fn parent(&mut self, child: LayerTarget, parent: Option<LayerTarget>) -> Result<()>;
    pub fn put<T: Field>(&mut self, curve: CurveId<T>, keys: &[Key<T>], mode: KeyMode) -> Result<()>;
    pub fn ease(&mut self, key: KeyId, side: Side, ease: Ease) -> Result<()>;
    pub fn remove(&mut self, keys: &[KeyId]) -> Result<()>;
    pub fn marker(&mut self, owner: NodeId, marker: Marker) -> Result<Made<MarkerId>>;
    pub fn expression(&mut self, target: PropertyRef, expr: ExpressionPlan) -> Result<()>;
}

let mut motion = tx.motion()?;
let root = motion.layer(comp, LayerInit::null("Rig Root"))?;
let aim = motion.layer(comp, LayerInit::null("Rig Aim"))?;
motion.parent(aim.into(), Some(root.into()))?;
```

Port `doc_core/motion.rs` and its lowering. Retire `doc.rs` and `doc/remote.rs` as separate surfaces. Replace `Key.more`
with typed interpolation, incoming/outgoing temporal ease, spatial tangents and playback flags. A `KeyTarget` includes
curve, key id, local time, adjacency and supported interpolation. An ease patch preserves all unmentioned fields. Reject
duplicate times after clock conversion. `Insert`, `Upsert` and `ReplaceSpan(Span)` have distinct effects. Expressions
use validated dependency plans and bound `expr.function` calls. Reject cycles, undeclared samples and excessive
recursion. Text source and shape geometry use text and vector.

### 7.2 Timeline

FilmCraft supplies sequences, tracks, clips and transitions. EffectCraft maps layer spans without linked ripple.
AniCraft supplies frame exposures where a span is meaningful. SoundCraft can expose track and region timing. FilmCraft
is the first target for linked ripple operations. A clip has timeline span, source, source interval, time map, link
group, effects and handles for transitions. Tracks have order, lock and sync flags.

```rust
impl Read<'_> {
    pub fn tracks(&self, sequence: SequenceId) -> Result<Page<TrackId>>;
    pub fn clips(&self, track: TrackId, span: Span) -> Result<Page<Clip>>;
    pub fn map(&self, clip: ClipId) -> Result<TimeMap>;
    pub fn source_at(&self, clip: ClipId, at: Time) -> Result<ReadState<SourceSample>>;
}
impl Edit<'_, '_> {
    pub fn insert(&mut self, track: TrackId, clip: ClipInit) -> Result<Made<ClipId>>;
    pub fn split(&mut self, clip: ClipId, at: Time) -> Result<Made<ClipId>>;
    pub fn trim(&mut self, clip: ClipId, edge: TrimEdge, to: Time, ripple: Ripple) -> Result<()>;
    pub fn retime(&mut self, clip: ClipId, map: TimeMap) -> Result<()>;
    pub fn transition(&mut self, cut: Cut, spec: Transition) -> Result<Made<TransitionId>>;
}

tx.timeline()?.trim(clip, TrimEdge::Out, playhead, Ripple::Linked)?;
```

A time map partitions the destination into adjacent half-open segments. Each carries a source clock, start and rational
slope or bounded host curve. Zero freezes. Negative reverses. At a cut use the following segment. An inverse can return
multiple intervals. Never pick one silently. `split` retains the left id and returns the right. Out-trim shifts later
synchronized material by new end minus old end. In-trim changes source entry and closes or opens the gap at the cut.
Resolve linked streams, nested sequences, handles, markers, collisions and sync locks on the draft. Refuse the whole
trim if the shift would cross scope or violate timeline rules.

FilmCraft keeps clips editable while their media is pending. A trim or move can use committed spans, time maps and
source metadata. An edit that needs unavailable evidence, such as an unverified source handle for a transition,
waits for a new invocation with ready data or returns `Pending` without changing the document. The source sample
read reports its actual state. A pending decode cannot masquerade as an empty clip.

### 7.3 Image

PhotoCraft maps layers, smart content and filters. EffectCraft and FilmCraft map masks and effect inputs. FigCraft maps
image fills. TextureCraft maps texture sets, channel layers and sparse tiles. LightCraft offers a developed image and
recipe masks where supported. `image`, `layer`, `mask`, `channel` and `filter` carry extent, space, profile, precision,
blend, visibility, opacity, channel role and mask transform. Smart content has an independent identity.

```rust
impl Read<'_> {
    pub fn layers(&self, image: ImageId) -> Result<Page<ImageLayer>>;
    pub fn masks(&self, layer: ImageLayerId) -> Result<Page<Mask>>;
    pub fn pixels(&self, layer: ImageLayerId, request: TileRequest) -> Result<ReadState<Buffer<Pixels>>>;
}
impl Edit<'_, '_> {
    pub fn insert(&mut self, image: ImageId, init: ImageLayerInit) -> Result<Made<ImageLayerId>>;
    pub fn mask(&mut self, layer: ImageLayerId, mask: MaskInit) -> Result<Made<MaskId>>;
    pub fn filter(&mut self, layer: ImageLayerId, effect: PlacementInit) -> Result<Made<FilterId>>;
    pub fn paint(&mut self, layer: ImageLayerId, patch: PixelPatch) -> Result<()>;
}

tx.image()?.mask(layer, MaskInit::from_selection(selection))?;
```

A patch names exact dirty tiles, channel, encoding and allowed selection. Stage copy-on-write tiles, check scratch
results and reserve undo storage before swapping. Keep halo reads separate from writes. Preserve straight versus
premultiplied alpha, HDR and non-colour channels. Refuse unsupported conversions. A source asset read and a nested
content edit have distinct scopes.

### 7.4 Vector

VectorCraft maps paths, groups and appearance stacks. FigCraft maps shapes and frame children. EffectCraft can expose
shape paths. StencilCraft is a study target for planar contours. `path` owns ordered contours, winding rule, local
transform, fills and strokes. Each contour has closure, stable segment identities where offered and a checked geometry
buffer.

```rust
impl Read<'_> {
    pub fn contours(&self, path: PathId) -> Result<Page<Contour>>;
    pub fn segments(&self, contour: ContourId, window: Window) -> Result<Buffer<Segment>>;
    pub fn bounds(&self, path: PathId, mode: BoundsMode) -> Result<Rect>;
}
impl Edit<'_, '_> {
    pub fn path(&mut self, parent: NodeId, init: PathInit) -> Result<Made<PathId>>;
    pub fn replace(&mut self, path: PathId, geometry: Geometry) -> Result<()>;
    pub fn combine(&mut self, paths: &[PathId], op: Boolean, tolerance: Length) -> Result<Made<PathId>>;
    pub fn stroke(&mut self, path: PathId, stroke: Stroke) -> Result<()>;
}

let result = tx.vector()?.combine(&[a, b], Boolean::Union, tolerance)?;
```

Preserve moves, lines, quadratic and cubic curves, arcs and closure. Approximation needs a declared tolerance in the
working space. `combine` creates a sibling and preserves inputs. The host checks fill rules, common owner,
self-intersections, mirrored winding and empty results.

### 7.5 Text

WordCraft supplies `StoryRef`, `Pos`, paragraphs, proof runs, review and fields. DesignCraft supplies stories across
linked frames, layout and overset ranges. FigCraft and EffectCraft map styled layer text. FilmCraft can project caption
text. Study targets are NoteCraft pages, MailCraft drafts and Craft Anything text buffers.

`story` owns paragraphs, runs, inline objects, fields, comments and tracked changes. Story roles include body, header,
note, cell and caption. Runs carry style id, direct overrides, language, direction, protection and review state. A frame
references a story interval. A `TextRange` has a story, two directed positions, a projection and a revision.

```rust
impl Read<'_> {
    pub fn selection(&self) -> Result<Page<TextRange>>;
    pub fn stories(&self) -> Result<Page<Story>>;
    pub fn windows(&self, range: TextRange, context: ContextSize) -> Result<Page<TextWindow>>;
    pub fn runs(&self, range: TextRange) -> Result<Page<Run>>;
    pub fn anchor(&self, range: TextRange, bias: BiasPair) -> Result<TextAnchor>;
    pub fn resolve(&self, anchor: TextAnchor) -> Result<TextRange>;
    pub fn comments(&self, range: TextRange) -> Result<Page<Comment>>;
    pub fn changes(&self, range: TextRange) -> Result<Page<TrackedChange>>;
    pub fn fields(&self, range: TextRange) -> Result<Page<FieldInfo>>;
}
impl Edit<'_, '_> {
    pub fn replace(&mut self, anchor: TextAnchor, insert: Fragment) -> Result<()>;
    pub fn style(&mut self, anchor: TextAnchor, patch: StylePatch) -> Result<()>;
    pub fn comment(&mut self, anchor: TextAnchor, body: String) -> Result<Made<CommentId>>;
    pub fn resolve_comment(&mut self, id: CommentId) -> Result<()>;
    pub fn review(&mut self, change: ChangeId, choice: ReviewChoice) -> Result<()>;
    pub fn field(&mut self, at: TextAnchor, spec: FieldInit) -> Result<Made<FieldId>>;
}

let anchor = doc.text()?.anchor(range, BiasPair::Inward)?;
tx.text()?.replace(anchor, Fragment::plain("their"))?;
```

Wire positions use UTF-8 byte boundaries within a named projected block. The host supplies a boundary map to legal
carets and keeps the mapping to native positions private, including nested tables. Preserve original normalization.
Reject partial code points, split graphemes, illegal caret stops and unrepresented breaks. A paragraph break is a typed
boundary. Fields and embedded objects are atomic. An omitted run creates a hard barrier. Never join words across a
protected or skipped run.

`TextWindow` has a core, permitted left and right context, run table and boundary map. Each match belongs to the core
containing its first marked grapheme. At document end the final core owns an insertion there. Adjacent windows share
authorized context, never private bytes. Map WordCraft `proof_runs` privately and omit excluded text, native sentinels
and offsets. Map DesignCraft `ComposedStory` ranges once per story even when a word spans frames. A clipped viewport
grants no context past its boundary.

An anchor keeps biased endpoints in the host's edit map plus source, context, style, language and protection evidence.
With inward bias an insertion at the start precedes the range and one at the end follows it. Map through unrelated edits
and unambiguous splits or joins. A deletion of an endpoint, edit inside evidence, ambiguous mapping, new barrier or
exhausted change log expires it. A caret takes one explicit bias. Revalidate all dependencies after mapping. Mapping a
location alone never approves a fix. Collaboration uses the app's position transform.

Replacement inherits native insertion formatting. A rich fragment names validated styles and references. Patch only
specified fields. The app enforces tracking, reviewer identity and roles. Review actions require explicit rights and
live change ids. Field updates go through typed sources, never executable text or flattened display runs. Recompose
affected stories and verify references before publication. A plugin cannot see IME preedit. Defer checks for composing
ranges until native commit, invalidate on cancellation and reject intersecting edits as `Busy`. End the typing group
before acceptance. Never consume a pending IME undo join.

### 7.6 Table

WordCraft supplies cell ranges for document tables. FigCraft can bind typed chart data. GridCraft is the study target
for sheets, formulas and spill. DeckCraft is a study target for data-backed charts. `table` or `sheet` owns row and
column keys, names, styles and merged regions. Cells are sparse addressed values. A rectangular `CellRange` includes the
owner, structure revision and half-open zero-based bounds. A cell has input, format, calculated value, error and
optional spill owner.

```rust
impl Read<'_> {
    pub fn selection(&self) -> Result<Page<CellRange>>;
    pub fn cells(&self, range: CellRange, fields: CellFields) -> Result<Page<CellBlock>>;
    pub fn dependencies(&self, cell: Cell) -> Result<Page<CellRange>>;
    pub fn spill(&self, cell: Cell) -> Result<Option<CellRange>>;
}
impl Edit<'_, '_> {
    pub fn write(&mut self, range: CellRange, values: Matrix<Input>) -> Result<()>;
    pub fn fill(&mut self, range: CellRange, input: Input) -> Result<()>;
    pub fn format(&mut self, range: CellRange, patch: CellFormat) -> Result<()>;
    pub fn insert_rows(&mut self, before: RowId, count: NonZeroU32) -> Result<()>;
    pub fn recalculate(&mut self, range: CellRange) -> Result<()>;
}

tx.table()?.fill(range, Input::Text("Pending".into()))?;
```

Distinguish blank, empty string, boolean, finite number, date with date system, error and rich value. Text beginning
with `=` remains text. Formula input is a bound syntax tree with typed references. Fill translates relative references
from the top left and preserves absolute ones. Validate matrix shape, locks, merged coverage, bounds and dependency
cycles. Reject direct writes to spill children. A new array claims its rectangle atomically or produces a spill error at
its owner without overwriting occupied cells. Retire the prior spill as a unit.

The host records dependencies, recalculates dirty cells in dependency order and publishes results against the matching
generation. Manual mode marks dirty until explicit recalculation. A `table.function` is pure over supplied values. No
`Doc`, clock read, network or host calls. The host supplies any declared volatile input as data and keys the cache
accordingly. External data arrives through a separate `data.connector`. Never confuse a missing function with a named
formula fallback. Preserve its binding and surface the unavailable result. Reject late arrays after a formula, source
revision, subscription or grant change.

### 7.7 Audio

SoundCraft supplies tracks, buses, clip sources, automation and insert slots. EffectCraft can expose timed mix windows.
FilmCraft can project audio clips. LoopCraft is a study target for pattern notes. `track`, `bus`, `region`, `source`,
`insert`, `lane` and `note` describe routing, sample rate, channel layout, sample span, fades, beat position, pitch,
velocity, note identity and automation target.

```rust
impl Read<'_> {
    pub fn regions(&self, track: TrackId, span: Span) -> Result<Page<AudioRegion>>;
    pub fn notes(&self, target: NoteTarget, span: Span) -> Result<ReadState<Page<Note>>>;
    pub fn points(&self, lane: LaneId, span: Span) -> Result<Page<AutomationPoint>>;
    pub fn samples(&self, region: RegionId, span: Span) -> Result<ReadState<Buffer<PlanarF32>>>;
}
impl Edit<'_, '_> {
    pub fn region(&mut self, track: TrackId, src: AssetId, span: Span) -> Result<Made<RegionId>>;
    pub fn notes(&mut self, target: NoteTarget, patch: NotePatch) -> Result<()>;
    pub fn automate(&mut self, lane: LaneId, span: Span, points: &[AutomationPoint]) -> Result<()>;
    pub fn route(&mut self, from: TrackId, to: BusId, gain: Gain) -> Result<()>;
}

tx.audio()?.automate(lane, selected_span, &points)?;
```

`NoteTarget` is a checked MIDI region or pattern. The single `notes` view uses stable note ids and half-open spans
in the target's clock. Use the same `NotePatch` for inserts, removals and updates in both targets. Check note
identity, timing, pitch, velocity and all affected spans in the draft. Report `Empty` for an authorized note view
with no notes. Hosts offer the target forms they support.

A region has separate source offset and project clock. Validate tempo, channel map, note ends, ordered points, target
placement and feedback rules. Replace only the requested lane interval. Render automation as sample offsets. Prepare the
new playback graph away from the callback. Swap at a safe block boundary. Undo restores musical content independently of
transport.

### 7.8 Graph

MaterialCraft maps package graphs, ordered ports and nested instances. Craft Anything is a study target for bounded data
graphs. `graph`, `node`, `port` and `edge` name definition, version, parameters, direction, value type, multiplicity,
bypass and endpoints.

```rust
impl Read<'_> {
    pub fn nodes(&self, graph: GraphId) -> Result<Page<GraphNode>>;
    pub fn ports(&self, node: GraphNodeId) -> Result<Page<Port>>;
    pub fn edges(&self, port: PortId) -> Result<Page<EdgeInfo>>;
}
impl Edit<'_, '_> {
    pub fn add(&mut self, graph: GraphId, definition: DefinitionId) -> Result<Made<GraphNodeId>>;
    pub fn connect(&mut self, out: OutputPort, input: InputPort) -> Result<Made<EdgeId>>;
    pub fn disconnect(&mut self, edge: EdgeId) -> Result<()>;
}

tx.graph()?.connect(colour_output, surface_input)?;
```

Resolve ports by stable definition keys, including on staged nodes. Validate dimensions, roles, fan-in, nested ownership
and cycles before scheduling. Invalidate only downstream cooks. The editable document graph and a Processor's compute
plan have distinct lifetimes.

### 7.9 Scene

EffectCraft supplies camera and light controls. MaterialCraft supplies a preview scene and mesh imports. TextureCraft
supplies mesh, UV and projection data. SolidCraft assemblies are a study target. `scene`, `instance`, `mesh`, `camera`,
`light` and `material` describe local transform, parent, handedness, projection, lens, intensity, topology, attributes
and bindings.

```rust
impl Read<'_> {
    pub fn instances(&self, scene: SceneId) -> Result<Page<Instance>>;
    pub fn mesh(&self, id: MeshId, chunk: MeshWindow) -> Result<Buffer<MeshData>>;
    pub fn camera(&self, id: CameraId, at: Option<Time>) -> Result<Camera>;
}
impl Edit<'_, '_> {
    pub fn transform(&mut self, id: InstanceId, local: Map) -> Result<()>;
    pub fn bind(&mut self, id: InstanceId, slot: MaterialSlot, material: MaterialId) -> Result<()>;
    pub fn lens(&mut self, camera: CameraId, focal: Length) -> Result<()>;
}

tx.scene()?.lens(camera, Length::mm(50.0)?)?;
```

Check finite bases, indices, normals, winding, UV sets, material slots and projection limits. An instance transform does
not modify shared geometry. View-only preview scenes expose no document edits. Tessellation cannot substitute for an
exact solid.

### 7.10 Page

DesignCraft maps spreads and placed frames. WordCraft supplies derived pagination. FigCraft keeps design frames in the
common model. DeckCraft and PdfCraft are study targets. `spread`, `page`, `frame`, `master` and `guide` carry page
boxes, bleed, rotation, z order, transform, master override and linked story or asset.

```rust
impl Read<'_> {
    pub fn pages(&self) -> Result<Page<PageInfo>>;
    pub fn frames(&self, page: PageId) -> Result<Page<Frame>>;
    pub fn visible_text(&self, frame: FrameId) -> Result<Page<TextRange>>;
}
impl Edit<'_, '_> {
    pub fn place(&mut self, page: PageId, init: FrameInit) -> Result<Made<FrameId>>;
    pub fn thread(&mut self, from: FrameId, to: FrameId) -> Result<()>;
    pub fn align(&mut self, frames: &[FrameId], edge: Edge) -> Result<()>;
}

tx.page()?.thread(first, next)?;
```

Threading rejects loops, recomposes dependent stories and reports new overset. Preserve rotation and page origin when
mapping bounds. Layout-only pages have no writable frame order. A design frame constrained by automatic layout needs a
native constraint edit or a clear refusal.

### 7.11 CAD

CADCraft and SolidCraft are study targets. No local drawing registry was inspected. A `drawing` owns spaces, layers,
blocks, entities, constraints and dimensions. An entity carries a type, owner, units, coordinate frame, geometry,
properties and typed links. A subentity reference includes a kernel-issued persistent name and topology revision.

```rust
impl Read<'_> {
    pub fn entities(&self, space: SpaceId, area: Box3) -> Result<Page<Entity>>;
    pub fn geometry(&self, entity: EntityId, detail: Detail) -> Result<Buffer<Geometry>>;
    pub fn constraints(&self, entity: EntityId) -> Result<Page<Constraint>>;
}
impl Edit<'_, '_> {
    pub fn insert(&mut self, space: SpaceId, init: EntityInit) -> Result<Made<EntityId>>;
    pub fn transform(&mut self, entity: EntityId, map: Map) -> Result<()>;
    pub fn constrain(&mut self, spec: ConstraintInit) -> Result<Made<ConstraintId>>;
}

tx.cad()?.constrain(ConstraintInit::coincident(end_a, start_b))?;
```

Host prompts capture picks. `geometry.snap` supplies candidates. The app resolves units and user coordinates, checks
locks and references, solves the affected component and regenerates dimensions. Reject ambiguity, failed convergence or
changes outside scope. Preserve unavailable custom entities as opaque records with fallback graphics. Expose only edits
the app can preserve losslessly.

### 7.12 Catalog

LightCraft is the first host. A library owns items, versions, collections, keywords and ratings. An item has a stable
id and references its original and versions. A version names the authored recipe and source revision. Collections
have stable ids and reference items. Rating is a bounded typed value. Keywords use stable ids independent of labels.
Use `image` for developed pixels and `media.read` for access to extra representations.

```rust
impl Read<'_> {
    pub fn items(&self, library: LibraryId, filter: ItemFilter) -> Result<Page<LibraryItem>>;
    pub fn versions(&self, item: LibraryItemId) -> Result<ReadState<Page<ItemVersion>>>;
    pub fn collections(&self, library: LibraryId) -> Result<Page<Collection>>;
    pub fn keywords(&self, item: LibraryItemId) -> Result<ReadState<Page<Keyword>>>;
    pub fn rating(&self, item: LibraryItemId) -> Result<ReadState<Rating>>;
}
impl Edit<'_, '_> {
    pub fn add_version(&mut self, item: LibraryItemId, init: VersionInit) -> Result<Made<VersionId>>;
    pub fn membership(&mut self, collection: CollectionId, patch: MembershipPatch) -> Result<()>;
    pub fn set_keywords(&mut self, item: LibraryItemId, patch: KeywordPatch) -> Result<()>;
    pub fn set_rating(&mut self, item: LibraryItemId, rating: Option<Rating>) -> Result<()>;
}

tx.catalog()?.set_rating(item, Some(rating))?;
```

Filter and page items within the captured library projection. A collection cannot widen that scope. Read metadata
only from declared fields, with distinct consent for location, faces, contacts and rights data. A missing original
can leave the library item and its metadata ready. An unrated item has an empty rating. Apply recipe revisions,
membership, keywords and ratings through the native catalog journal with one undo step. Validate scope, revisions,
membership rules and referenced ids before writing. A file move or write stays a separate broker action.

## 8. App commands

Extend the app's existing registry. Keep the native handler private. Follow the kit's operation proposal in
`plugins-craft-extensions/docs/ARCHITECTURE.md` §§6–7 with API 4 binary messages and the [permissions](permissions.md)
principal. A document operation has one of three kinds. External publication belongs to the broker.

```rust
pub enum OpKind { Query, Edit, Job }
pub enum Mark { Normal, Management, Core, Internal }
pub enum Interaction { None, Optional, Required }
pub struct Descriptor<A, R> {
    pub id: OpId,
    pub version: Version,
    pub args: TypeSchema<A>,
    pub result: TypeSchema<R>,
    pub kind: OpKind,
    pub exposure: CallerSet,
    pub mark: Mark,
    pub requires: fn(&Resolved<A>, &Context) -> Result<Effects>,
    pub interaction: Interaction,
    pub policy: Fingerprint,
    pub phases: PhaseSet,
    pub limits: Limits,
}
pub enum Principal {
    User(Gui), Cli(LocalUser), Automation(ClientId, Scope), Plugin(gate::Principal),
}
pub struct Invocation {
    principal: Principal,
    origin: OriginChain,
    captured: CapturedScope,
    deadline: Deadline,
    cancel: Cancellation,
    transaction: Option<DraftId>,
}
impl Dispatch {
    pub fn execute<O: Operation>(&mut self, inv: &Invocation, op: O, args: O::Args)
        -> Result<O::Outcome>;
}
```

`gate::Principal` binds app, profile, installation, package digest, entry, instance, variant and grant generation. The
binding resolves the exact release. Only the host constructs an invocation. The local CLI authenticates as its user.
Attached CLI, MCP and control clients use Automation with client scope. A macro replay gets the replayer's principal.
Keep provenance through replies, journal, undo, jobs and events. Exclude plugin and automation actions from habit
learning.

Queries run on immutable projections. Edits stage against the outer draft. Jobs consume bounded inputs and return a
ticket, then submit independently checked results. A command with several behaviors declares a discriminated operation
per branch. A query cannot turn into an edit. `None` needs no prompt. `Optional` needs a defined noninteractive branch.
`Required` needs a current eligible user interaction. Collect input before opening the draft, then revalidate.

A `command` entry may ask typed questions while running, outside `edit`. The host captures a point, node, distance
or choice in its own UI. Choice and node questions are core. Point and distance questions require `prompts@1` in the
command's extension type. The SDK may park the command's session call while the app continues. The host holds no
document write lock or native undo group across the question. Cancellation or an invalidated base discards pending
work. App command bindings with a required prompt still collect their input before opening a draft.

```rust
let Answer::Given(point) = cx.ask(PickPoint { prompt: point_prompt, base: None })? else {
    return Ok(());
};
let Answer::Given(node) = cx.ask(PickNode { prompt: node_prompt, filter })? else {
    return Ok(());
};
let Answer::Given(offset) = cx.ask(Distance { prompt: distance_prompt, from: Some(point.position()) })? else {
    return Ok(());
};
let Answer::Given(mode) = cx.ask(Choice { prompt: choice_prompt, options: &modes })? else {
    return Ok(());
};
```

The answer is user input. It adds no permission. The host checks every answer for its question type, units, range
and captured scope. A node result is a freshly issued handle within the entry's grants. Record the question identity,
schema and typed answer for macro and test replay. Record stable references, never live handles. A snapped point
records its coordinate frame, snap kind and source references. Replay resolves the referenced nodes against the
current authorized snapshot and validates the answer again. A vanished snap target fails `StaleAnswer`. A missing
headless answer fails `AnswerMissing`. Recorded answers carry no authority to accept a permission or publish a file.
Count questions against the invocation's call and wait budgets. Check authority and snapshot freshness on resume.

1. Resolve the exact id, version, alias and caller exposure. Only Normal is eligible for guests.
   Management covers installation, approval and recovery. Core covers open/save, history, shell,
   script execution, raw export and preferences. Internal covers private messages.
2. Decode strict typed args. Resolve defaults against the captured context. Expanding a selector
   that needs document data requires an admitted read first. Compute `requires` on resolved args,
   including nested commands, indirect targets, file roles and returned fields. Check the complete
   set through the gate. A named target never bypasses authorization.
3. Check availability, interaction and editor policy. Execute with the authorized input only.
   Validate replies and staged effects under §5. Remove caller-less public dispatch. A menu,
   script, batch or palette alias cannot supply a stronger principal.

For example, `layer.newNull` comes from EffectCraft `crates/engine/src/cmd/layer.rs` and `layer/create.rs::new_simple`.
The public binding resolves a composition explicitly, captures insertion position and span, and includes native
selection changes in the effect set. An extra key in the old JSON argument bag is an error. The generator emits these
guest bindings.

```rust
pub struct NewNull { pub comp: CompId, pub name: String }
pub struct NewNullResult { pub layer: Made<LayerId> }
pub fn new_null(tx: &mut Tx<'_>, args: NewNull) -> Result<NewNullResult>;
```

Generate `craft::app::effectcraft::layer::*` from `offers/effectcraft.json`. The operation record joins the registry id
`layer.newNull`, app namespace, version, closed args/result schemas, mark, caller set, interaction, effect ceiling and
policy fingerprint. The host keeps the resolver. Use serde and schemars on app DTOs with explicit handle annotations.
Map into wire schema types during export. A wrapper records its exact import for `craft-ext pack`. No runtime string
escape. At bind, a missing required import reports “Not hosted here · EffectCraft layer.newNull@1 missing” for that
entry. An optional import yields `None`. A retired registry generation invalidates work.

### Classification at suite scale

The [source scan](research/app-seams.md) counted 6,526 distinct literal ids summed across apps. The counts can include
fixtures and miss generated commands. They measure review volume only.

| App | Ids | First classification input |
|---|---:|---|
| EffectCraft | 706 | `command_specs`, journal policy, concrete target resolvers |
| FilmCraft | 289 | Named targets and guarded command groups |
| PhotoCraft | 708 | Installed registry after initialization |
| VectorCraft | 1,120 | `ParamSchema` where present, history and file checks |
| FigCraft | 789 | Indexed lookup, preview guards and live access |
| AniCraft | 435 | `mutates`, snapshot and playback split |
| LightCraft | 433 | Explicit targets, journal and residual file effects |
| MaterialCraft | 137 | Parameter validation, graph selection and cook jobs |
| TextureCraft | 251 | `check_enabled`, set/layer targets and file writers |
| SoundCraft | 398 | View, journal and undoable flags separately |
| DesignCraft | 577 | Handler result, outer history and post-success work |
| WordCraft | 683 | `Registry`, `mutates`, selection and guarded run |

No comparable count exists here for the ten study hosts. The
[archived EffectCraft census](research/effectcraft-audit.md) has 494 rows including wildcards. It assigns 333 writes, 35
reads, 91 refusals and 35 rows combining document and file rights. Reuse its coverage test, retire its wildcard
permissions.

Initialize every target registry in CI. Diff actual ids against commands, aliases, menus, automation and exported
inventory. Default new ids to unavailable pending classification. Generate candidates from typed registry constructors.
A read-only receiver with a known bounded result suggests Query. Draft-only handlers suggest Edit. Scheduled work
suggests Job. Propose Normal for reviewed automation operations with complete effect resolvers. Require explicit
overrides for mixed branches, indirect targets, scripts, file forms, history and management. Resolve each candidate to
an exact id. Fail export on unknowns, uncovered variants, collisions, stale overrides or changed fingerprints. Require
allowed and denied fixtures for each resolver class plus each exception. Ship reviewed slices while explicitly
classifying private handlers.

## 9. Selection, focus and invocation

```rust
pub struct Context<'c> {
    pub doc: Option<Doc<'c>>,
    pub source: SourceSurface,
    pub focus: FocusRole,
    pub target: Option<Part>,
    pub selection: Option<Selection<'c>>,
    pub position: Option<Point>,
    pub time: Option<Time>,
    pub modifiers: Modifiers,
}
```

A command captures the originating view, selection epoch, active container, clicked target and clock together. A
right-click outside selection leaves selection untouched. A target outside scope is withheld. No raw window handle,
keystroke stream, unrelated focused text or clipboard. Text editors, IME and modal dialogs get first refusal on
shortcuts.

A panel event adds the mount, widget id, event sequence and displayed revision. Validate a click against that view's
target before issuing a new `Doc`. A tool event adds capture id, pointer samples, pressure, snap, transform generation
and phase. Reproject safe camera changes. Cancel on lost target. An event with no document has no implicit fallback tab.
A synthetic invocation carries explicit inputs and no physical gesture.

## 10. Assets and media

```rust
impl Doc<'_> {
    pub fn assets(&self, folder: Option<NodeId>) -> Result<Page<AssetInfo>>;
    pub fn frame(&self, item: AssetId, at: Time, tile: TileRequest) -> Result<ReadState<Buffer<Pixels>>>;
    pub fn audio_block(&self, item: AssetId, span: Span, map: Channels) -> Result<ReadState<Buffer<PlanarF32>>>;
}
impl Files<'_> {
    pub fn read(&self, file: FileInput, offset: u64, bytes: u32) -> Result<Buffer<u8>>;
}
impl Tx<'_> {
    pub fn add_asset(&mut self, folder: NodeId, input: FileInput, mode: ImportMode)
        -> Result<Made<AssetId>>;
    pub fn relink(&mut self, asset: AssetId, input: FileInput, expected: Digest) -> Result<()>;
}
```

List admitted project items by folder. Return name, media type, status, dimensions, clocks, duration and representations
only for approved fields. A missing source remains addressable. The project link is inert. `media.read` gates each extra
frame, pixel tile or sample interval and every materialized dependency. `files` gates original bytes through a captured
picker input. A path in a document, including one accepted lexically by craft-libs `docpath`, grants nothing.

A request states source or evaluated output, clock, quality, region, scale, channel and layout. Return actual time, grid
origin, stride, precision and colour metadata. Reject an out-of-range interval unless a specific edge policy was
negotiated. No silent proxy substitution. Cache by content digest, dependency generations, time, region, representation
and evaluation settings. Check scope before cache access and again before release. Charge decode dependencies, halo,
resampling and resident memory. Default session chunks to 4 MiB, at most 64 MiB per span and always within the caller's
smaller budget. Use a job for large sequences.

Import stages a validated managed copy or a host-managed link where offered. Recheck picker lifetime, bytes, expected
old digest, roles and all affected uses at commit. Report incompatible duration or layout before changing a reference.
Update proxies, waveforms and tracking caches. Undo restores the old reference. Retain managed bytes while history needs
them.

## 11. A second document and another app

`CommandContext::document(&self, choice: DocumentChoice) -> Result<Doc<'_>>` accepts a separately approved open document
chosen through the host. Reapply document policy and read scope. No enumeration of other tabs. A command has one write
destination. Pin both revisions and recheck both at commit. Acquire publication guards in host document order or refuse
when consistency cannot be proved. Cross-document copy exports a typed fragment, remaps local references and reports
losses.

`transfer.offer` and `transfer.receive` exchange one immutable value. Bind sender, recipient, schema version, byte
count, digest, expiry and loss report. Both apps confirm the same payload and named entries with the user. Consume once.
Revoke, mismatched digests or a closed recipient discard it. A separate destination transaction or explicit user import
applies the data.

| Payload | Portable content |
|---|---|
| Text | UTF-8, paragraphs, runs, style table and explicit omissions using the shared Flow subset |
| Table | Typed values, row keys, column metadata, units, date system and error cells |
| Vector | Paths, winding, units, transforms, tolerance and embedded inert paint data |
| Media | Bounded pixels or samples, profile, channel layout and exact time base |
| Timeline | Clip spans, supported time maps and local references to included media |

No live handle, native id, path, token, executable formula, callback, code, grant or remote command crosses apps. A
missing dependency requires an explicit flattened representation or refusal. Clipboard initially supports `text/plain`
UTF-8 up to 1 MiB per fresh Copy or Paste gesture under directional `clipboard` authority. Reject rich formats. Use
transfer for structure.

## 12. Headless operation

Every document operation accepts an explicit document, revision, target and clock without a window. Supply a synthetic
selection and view extent when needed. Never infer visible coverage without an authorized projection. A preview returns
an inspectable diff or rendering token. A pointer trace can exercise gestures without conferring user authority.
Prompt-dependent app commands return `InteractionRequired` unless a permitted noninteractive branch exists. A typed
question from a running command can consume a valid recorded answer. The replay runner uses the same question and grant
checks as the UI.

Generate CLI `ops list`, `op <id>`, argument help, MCP tool schemas and reference docs from the same initialized
inventory. Preserve CLI aliases. The app authenticates control traffic with craft-libs `control` and `control-protocol`.
The guest never holds that connection. Pass the same request through the same dispatcher for every client. Apply
caller-specific exposure. Headless checker output carries diagnostics and proposed diffs. It cannot accept its own
fixes.

A batch binds the entry and input digests, captures a revision per document, runs bounded units and reports each
receipt. One transaction per destination. A later failure leaves earlier commits visible. Stop on error by default. An
explicit continue policy skips failed units. A retry reconciles receipts before executing. Saving output is a separate
host action.

## 13. Shared documents and web builds

On a shared document capture the native version frontier, role and lock set. Use the app's merge and undo model.
FigCraft validates instance structure, layout and live access on a private group before emitting its normal diff.
Replicate validated native changes, placement records and fallbacks. Never require another participant to execute the
plugin. Keep previews, grants, cursors, pending input and checker UI local. Preserve origin across peers to suppress
echoes. Reject concurrent writes to the same field unless the native merge proves intent preserved. A local undo targets
the originating group and preserves unrelated peer edits. If the host cannot guarantee that behavior, omit shared
editing from its offer.

On web builds the session runs in a dedicated worker. Send bounded projections and buffers through the engine bridge. A
synchronous author read can park the worker, never the UI thread. Offer only operations supported by the qualified
transport, available fonts, memory and codecs. Use browser picker tokens. Recheck tab and request generation on every
reply. Worker termination drops drafts and captures. A reconnect starts with a fresh snapshot and reconciles any sealed
receipt. No native helper, inherited desktop file grant or automatic clipboard access.

## 14. Wire and negotiation

Use the [spine's ABI](00-spine.md) and one `craft.host_call` import. Logical operation ids are stable names with a major
version. The registry generates the binary discriminants. Never hash an arbitrary guest string to dispatch a command. An
app command uses its immutable bound index in the negotiated operation table. The host checks the table generation on
every request.

| Operation ids at major 1 | Request → reply |
|---|---|
| `doc.selection`, `doc.query`, `node.get`, `doc.next` | Snapshot and typed projection or cursor → scoped page or fields |
| `doc.watch`, `events.subscribe` | Bound filter → subscription and base |
| `doc.batch` | Ordered read requests with unique local tags → tagged typed results |
| `tx.validate`, `tx.preview`, `tx.submit` | Base, evidence, label, ordered ops → validation, preview or sealed submission |
| `tx.create`, `tx.set`, `tx.link`, `tx.move`, `tx.delete`, `tx.duplicate`, `tx.select`, `tx.set_data` | Typed draft steps → declared result slots |
| `placement.set_data` | Typed placement blob and target → draft step |
| `motion.layers.create`, `motion.ease`, `timeline.trim`, `text.selection`, `table.fill`, `audio.notes`, `catalog.items` | Family arguments → typed read or draft step |
| `app.effectcraft.layer.newNull`, `findings.submit` | Bound command or findings → declared result |
| `media.frames`, `media.samples`, `media.pixels` | Item, clock, region, layout → read state with a buffer descriptor when ready |

The generated codec encodes schema fields in declared order, bounded sequences with checked lengths, tagged variants and
explicit option presence. Use fixed-width little-endian numeric payloads, validated UTF-8, 128-bit handle selectors and
typed span references. Keep transport headers in the engine. JSON for tools uses canonical field names, decimal strings
for 64-bit integers and opaque session selectors. Reject unknown fields, duplicate tags, trailing data, nonfinite
control values and invalid buffer extents before dispatch.

```rust
impl<'c> Reads<'c> {
    pub fn get<T: Field>(&mut self, node: NodeId, prop: Prop<T>) -> Result<Ticket<T>>;
    pub fn run(self) -> Result<Answers<'c>>;
}
impl Answers<'_> {
    pub fn take<T: Field>(&mut self, ticket: Ticket<T>) -> Result<T>;
}

let mut batch = doc.batch();
let left = batch.get(a, common::NAME)?;
let right = batch.get(b, common::NAME)?;
let mut answers = batch.run()?;
let names = (answers.take(left)?, answers.take(right)?);
```

One round trip for both reads. Tickets carry the batch identity and result type. Reject duplicate, missing or mistyped
answers as a unit. Batch up to 64 reads. Precheck the union and charge every operation. Stage edits locally and submit
once. For large drafts send ordered bounded chunks under one token with total size, step count and digest. Missing or
reordered chunks abort. No chunk publishes. Use [permission limits](permissions.md) §13, including 256 KiB control,
depth 32, 64 spans per message, 1,000 steps and 8 MiB per draft. Smaller shape and target caps win.

Verify the ABI before binding. Per entry and slot, check kind version, required extensions, required operations,
permission family availability, compute paths and limits in that order. Check operation and family versions, fields,
formats and semantic guarantees within the operation check. Named, versioned kind extensions are declared as
`type Ext = (Req<A>, Opt<B>)`. Access a required extension with `cx.require::<A>()` and test an optional extension
through `cx.optional::<B>()` before use. Its operations go through the same gate. Encode only the chosen version.
Recheck dynamic availability per call. See [offers and binding](kinds.md#15-offers-entries-and-binding).

| Code | Author action |
|---|---|
| `MissingOperation`, `UnsupportedVersion`, `Unsupported` | Inspect the binding report or use an explicitly negotiated branch |
| `Denied`, `InteractionRequired` | Stop and surface the host explanation |
| `AnswerMissing`, `StaleAnswer` | Supply a permitted recorded answer or ask again in an eligible invocation |
| `StaleHandle`, `StaleSnapshot`, `StaleRevision`, `StaleAnchor`, `Conflict` | Reacquire permitted input and recompute |
| `WrongType`, `InvalidArgument`, `TimeRequired`, `OutOfRange` | Correct the request at the returned step and field |
| `Busy`, `Locked`, `Constraint` | Show the editor's reason and leave state alone |
| `TooLarge`, `BudgetExceeded`, `Cancelled`, `Trap` | Drop pending work and report the failed unit |
| `InvalidReply`, `OutcomeUnknown` | Quarantine invalid results or reconcile the recorded outcome before retry |

Errors carry operation, optional zero-based step, safe field path and retry disposition. Never return private native
ids, paths, values or different errors for guessed and expired handles.

## 15. The adapter boundary

The adapter chapter owns final traits. These sketches show the obligations.

```rust
trait DocumentPort {
    fn read(&self, req: Authorized<ProjectionRead>) -> Result<Projection>;
    fn begin(&mut self, req: Authorized<BeginDraft>) -> Result<Draft>;
    fn stage(&mut self, draft: &mut Draft, op: Authorized<StageEdit>) -> Result<()>;
    fn validate(&self, draft: &Draft) -> Result<Candidate>;
    fn publish(&mut self, draft: Draft, proof: Authorized<CommitDraft>) -> Result<Receipt>;
}
```

The kit owns handles, paging, grant checks, request and reply validation, staging order, undo group lifetime, gesture
reduction and event filtering. An app supplies snapshot access, stable key mappings, native projection readers, semantic
draft methods, dependency capture, diff and receipt preparation, atomic native history insertion and cancellation by
dropping the draft. `Authorized` is sealed and single use. The candidate binds the exact draft digest to publication.

Estimate 150–250 handwritten lines for identity and projection wiring, 200–350 for draft and history, 80–150 for events,
80–150 for registry integration and 100–250 per existing family. Two families total 710–1,400 lines of document wiring
within the spine's second-app target. Count generated code and necessary engine or format repairs separately. FilmCraft
can adapt `edit_group`. DesignCraft needs isolation for ordinary handler errors. TextureCraft must recover from history
insertion failure. No generic undo wrapper can repair leaked native side effects.

## 16. Worked examples

These blocks form one SDK module. Enable the motion, timeline, table and EffectCraft binding features on `craft-plugin`.
Each registered callback has its own declaration. The selection commands request reads and the corresponding typed
edits. The checker requests bounds and proposals only. The table function needs no grants.

### A. Rename with a pattern

Use `Item 001 · original` in selection order. Fail before staging if any selected item lacks a name. The app checks
uniqueness and length. A transaction never silently skips a target.

```rust
use craft_plugin as craft;
use craft::prelude::*;
use craft::{motion, table, timeline};
use craft::app::effectcraft::layer;

type Names = (common::SelectedNames, common::SetName);

fn rename(cx: &mut CommandContext<'_, Names>, (): ()) -> Result<()> {
    let doc = cx.doc();
    let items = doc.selection()?.nodes().project(common::NAME).all()?;
    doc.edit("Number items", |tx| {
        for (index, node) in items.iter().enumerate() {
            let old = node.get(common::NAME)?;
            let name = format!("Item {:03} · {old}", index + 1);
            tx.set(node.id(), common::NAME, name)?;
        }
        Ok(())
    })
}
```

### B. Ease adjacent selected keys

`selected_keys` orders by curve then time. `next` is present only for an admitted adjacent key. Change the facing sides
of consecutive selections. Keep intervening keys untouched.

```rust
type Easing = (motion::SelectedKeys, motion::EditEase);

fn ease(cx: &mut CommandContext<'_, Easing>, (): ()) -> Result<()> {
    let doc = cx.doc();
    let keys = doc.motion()?.selected_keys()?.collect_all()?;
    doc.edit("Ease selected segments", |tx| {
        let mut edit = tx.motion()?;
        for pair in keys.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            if a.curve == b.curve && a.next == Some(b.id) {
                edit.ease(a.id, motion::Side::Out, motion::Ease::smooth())?;
                edit.ease(b.id, motion::Side::In, motion::Ease::smooth())?;
            }
        }
        Ok(())
    })
}
```

### C. Find overlapping objects and offer alignment

Check up to 16 selected rectangles in one space. Offer to align the second object's left edge to the first object's
right edge. Touching edges have zero intersection area.

```rust
type OverlapOps = (common::SelectedBounds, common::ProposeTranslation);

struct Overlaps;

impl DocChecker for Overlaps {
    type Ops = OverlapOps;
    type Ext = ();

    fn check(&mut self, cx: &DocCheckContext<'_, Self::Ops>) -> Result<DocResults> {
        overlaps(cx)
    }
}

fn overlaps(cx: &DocCheckContext<'_, OverlapOps>) -> Result<DocResults> {
    let rows = cx.doc().selection()?.nodes().project(common::BOUNDS).limit(17).all()?;
    if rows.len() > 16 {
        return Err(Error::message("Select at most 16 objects"));
    }
    let anchors = rows.iter()
        .map(|node| node.anchor(&[common::BOUNDS.key()]))
        .collect::<Result<Vec<_>>>()?;
    let mut results = Vec::new();
    for (i, first) in rows.iter().enumerate() {
        let a = first.get(common::BOUNDS)?;
        for (j, second) in rows.iter().enumerate().skip(i + 1) {
            let b = second.get(common::BOUNDS)?;
            if a.intersection_area(&b)? > 0.0 {
                let (left, right) = (anchors[i], anchors[j]);
                let delta = b.space().delta(a.right() - b.left(), 0.0)?;
                results.push(DocFinding {
                    rule: RuleId::new("overlap")?,
                    severity: Severity::Warning,
                    message: Text::data("Objects overlap"),
                    anchor: right,
                    related: vec![left],
                    fixes: vec![Fix {
                        label: Text::data("Align beside first object"),
                        edits: vec![NodeFix::Translate(right, delta)],
                    }],
                });
            }
        }
    }
    Ok(results)
}
```

### D. A table function and a separate fill command

Square a scalar with checked numeric output. The command fills one selected range with zeros. The function cannot reach
the command's edit permission.

```rust
fn square(x: table::Number) -> table::CalcResult<table::Number> {
    table::Number::new(x.get() * x.get())
}

type Filling = (table::ReadSelection, table::Fill);

fn fill(cx: &mut CommandContext<'_, Filling>, (): ()) -> Result<()> {
    let doc = cx.doc();
    let ranges = doc.table()?.selection()?.collect_all()?;
    let [range] = ranges.as_slice() else {
        return Err(Error::message("Select one range"));
    };
    doc.edit("Fill with zeros", |tx| {
        tx.table()?.fill(*range, table::Input::Number(table::Number::ZERO))
    })
}
```

### E. Ripple trim from a timeline handle

The `tool.pointer` binding requests an out-edge target, latest samples and edit scope over the linked shift.
`snapped_time` uses the captured sequence clock. The host owns release and rollback.

```rust
struct RippleTrim;

impl Tool for RippleTrim {
    fn gesture(&mut self, g: &Gesture<'_>, tx: &mut GestureTx<'_>) -> Result<()> {
        if g.phase == Phase::Cancel {
            return Ok(());
        }
        let clip = g.target.clip_out_edge()?;
        let at = g.snapped_time()?;
        tx.label(Text::data("Ripple trim"));
        tx.restate();
        tx.timeline()?.trim(clip, timeline::TrimEdge::Out, at, timeline::Ripple::Linked)
    }
}
```

### F. Call EffectCraft by its generated binding

```rust
type NullOps = (motion::ReadActiveComposition, layer::NewNullOp);

fn origin(cx: &mut CommandContext<'_, NullOps>, (): ()) -> Result<()> {
    let doc = cx.doc();
    let active = doc.active()?.ok_or_else(|| Error::message("Open a composition"))?;
    let comp = motion::CompId::try_from(active)?;
    doc.edit("Add origin", |tx| {
        layer::new_null(tx, layer::NewNull { comp, name: "Origin".into() })?;
        Ok(())
    })
}

fn plugin() -> Plugin {
    Plugin::new()
        .command("number", rename)
        .command("ease", ease)
        .doc_checker("overlap", Overlaps)
        .function("square", square)
        .command("fill", fill)
        .tool("ripple", RippleTrim).target(timeline::CLIP_OUT_EDGE)
        .command("origin", origin)
}

craft_plugin::export!(plugin);
```

## 17. Conformance by level

Run the generated tests against a fake host and each real adapter claiming the operation. Drive the same installed
package through desktop, headless and each offered worker or helper. Record before and after projections, history depth,
dirty state, events, peer diff and receipts.

| Level | Required behavioral proof |
|---|---|
| Common identity | Move and rename, duplicate then delete, undo and reopen. Preserve intended links. Refuse a retired handle and a same-number object from a second document. |
| Common reads | Compare paged and unpaged order under ties. Vary private siblings without changing visible answers. Reject a swapped cursor, wrong response tag and stale viewport. |
| Common watches | Swap equal-count selections, overflow the queue, provoke A → B → A and revoke before delivery. Require one scoped reset and bounded reactions. |
| Common edits | Fail creation two in the rig, then inject a malformed receipt, trap after seal, cancel, budget failure and failed history insertion. Compare every baseline. Success gives one event and one undo. |
| Common preview | Drop intermediate slider updates, change targets, cancel a drag and save during preview. Only the released final delta can survive. |
| Motion and timeline | Compare adjacent and disjoint easing, reverse and frozen sources, fractional frames and a locked linked ripple. Check native key tangents and exact cut samples. |
| Image and vector | Compare partial and full tiles, alpha modes and mirrored curved holes. Reject scratch failure, a bad halo and an unsupported tolerance. |
| Text | Split “the the” across windows and frames. Expect one finding. Vary a decomposed accent, emoji, skipped run, IME, hidden change and protected field. Accept once under tracking and undo separately. |
| Table | Test blank versus empty, blocked spill, manual recalculation, shifted references and a late array after formula replacement. |
| Audio and graph | Exercise tempo changes, block boundaries, moved inserts, nested graphs and a new cycle. Verify offline output and no edit-thread work on the callback. |
| Audio notes and catalog | Apply the same note patch to a MIDI region and pattern, then undo. Test a missing original, empty rating, denied location field and stale collection edit. |
| Scene, page and CAD | Change shared mesh instances, repaginate threaded frames, rotate a crop and invalidate a constrained face. Require exact units and no stale picks. |
| Pending reads | Exercise ready, empty, missing and pending inputs in FilmCraft. A metadata-only trim can succeed. Refuse one that needs an unverified source interval. |
| Questions and fixes | Replay a pick with a stale or out-of-scope node. Reject an unreviewed structural fix. Apply an accepted tag-tree fix in one undo step. |
| Separate publication | Abort a document edit with staged files, then commit with a failure on the second file. Check each file receipt and the document undo step. |
| Placement data | Refuse a wrong-package, stale, oversized or ungranted write. Confirm that a successful commit becomes the Processor input and survives missing-plugin save. |
| App commands | Replay every allowed and denied fixture through guest, GUI, CLI and MCP. Vary named targets, defaults, nested aliases and policy version. Missing imports fail before a draft. |
| Cross-cutting | Race revoke against commit, replay a lost receipt, close the second document, replace media with equal-size bytes and undo beside a remote edit. Require a single ordered outcome. |
