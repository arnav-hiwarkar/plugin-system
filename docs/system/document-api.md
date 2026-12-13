# The document API

API 4 design · Nothing described here is built yet.

**Revision 2 · 12 December 2026.** Applies [D14, D15, D21, D26, D30, D43, D51–D53, D56–D65, D67, D70–D82,
D88–D93 and D97–D106](decisions.md). [Limits](limits.md) owns all budgets. The
[motion census check](needs/checks/ae-ops.md) traces the session operations and their exclusions.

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
use craft_plugin::prelude::*;

struct MarkReview;

impl Entry for MarkReview {
    type Params = ();
    type Access = (common::SelectedNames, common::SetName);
    type Ext = ();
}

impl Command for MarkReview {
    fn run(&self, cx: &mut CommandCx<'_, Self>, _: &()) -> Result<()> {
        let doc = cx.doc();
        let nodes = doc.selection()?.nodes().page()?.collect_all()?;
        let mut changes = Vec::new();
        for node in nodes {
            let name = node.get(common::NAME)?;
            if !name.starts_with("Review · ") {
                changes.push((node.id(), format!("Review · {name}")));
            }
        }
        doc.edit(t!("review.undo"), |tx| tx.set_many(common::NAME, &changes))
    }
}

fn plugin() -> Plugin {
    Plugin::new().command("mark-review", MarkReview)
}

craft_plugin::export!(plugin);
```

The [SDK](sdk.md) supplies the prelude and checks the entry's declared access. `craft-ext build` runs the descriptor
export once with no host call served. `craft-ext pack` writes the result to `plugin.json`. The selected-name read
includes names on the handle page. The list edit changes the selection's names together. An unsupported target
rejects the group. An empty list makes no history. A report that only needs names can use `project::<String>()`
with the name field selected, without acquiring edit targets.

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
saved reference uses the app's typed link codec. `doc.save_link(id)` emits an inert, serializable `SavedNode`
for an admitted durable target. `doc.resolve_link(&link)` acquires a fresh checked node or reports it missing.
The reference is bound to the document lineage, kind and object generation. It carries no read or write grant.

A `Node` couples identity with the pinned read view. An id remains usable only during its invocation or filtered
subscription. While that lease survives, the same id on a later `Doc` yields a new `Node` after a fresh check. A
relevant revision or scope change retires the lease even when the stored key survives. A handle table binds nonce,
class, principal, scope, document instance, object generation and lifetime. Revision-bound views also carry their source
revision. The SDK never supplies the host's stable key or exposes a nonce constructor.

### Public Rust surface

These are rustdoc-style signatures. Private fields are omitted. `'c` is the current call. `Result<T>` carries
`craft::Error`. `E` is the calling entry. Gated methods omit their inferred `E::Access` bounds here.
`NodeId`, `Revision`, `Prop<T>` and typed id wrappers are `Copy`. `NodeAnchor` and `TextAnchor` are also
copyable opaque evidence handles. A `Doc` is a cheap borrowed view. Views and transactions cannot escape the call. The
`craft-plugin` prelude includes common types.

```rust
pub struct NodeId(Handle<NodeIdentity>);
pub struct Revision(Handle<SnapshotIdentity>);
pub struct Doc<'c, E: Entry>(&'c ReadView, PhantomData<E>);
pub struct Node<'c>(NodeView<'c>);
pub struct Prop<T>(PropertyKey, PhantomData<fn() -> T>);

impl<'c, E: Entry> Doc<'c, E> {
    pub fn revision(&self) -> Revision;
    pub fn schema(&self) -> &Schema;
    pub fn limits(&self) -> &Limits;
    pub fn root(&self) -> Result<Option<Node<'c>>>;
    pub fn active(&self) -> Result<Option<Node<'c>>>;
    pub fn own(&self) -> Result<Option<Node<'c>>>;
    pub fn node(&self, id: NodeId) -> Result<Node<'c>>;
    pub fn save_link(&self, id: NodeId) -> Result<SavedNode>;
    pub fn resolve_link(&self, link: &SavedNode) -> Result<Option<Node<'c>>>;
    pub fn selection(&self) -> Result<Selection<'c>>;
    pub fn selection_in(&self, domain: SelectionDomain) -> Result<Selection<'c>>;
    pub fn query(&self) -> Query<'c>;
    pub fn catalogue(&self, kinds: &[CatalogueKind]) -> Result<Page<CatalogueItem>>;
    pub fn data(&self, owner: Option<NodeId>, key: DataKey) -> Result<ReadState<Bytes>>;
    pub fn clock(&self, id: ClockId) -> Result<Clock>;
    pub fn convert(&self, t: Time, to: ClockId, round: Round) -> Result<Time>;
    pub fn transform(&self, from: Space, to: Space, at: Option<Time>) -> Result<Map>;
    pub fn batch(&self) -> Reads<'c>;
    pub fn edit(&self, label: impl Into<Text>, build: impl FnOnce(&mut Tx<'c, E>) -> Result<()>) -> Result<()>;
}

impl<'c> Node<'c> {
    pub fn id(&self) -> NodeId;
    pub fn ty(&self) -> TypeId;
    pub fn revision(&self) -> Revision;
    pub fn parent(&self) -> Result<Option<Node<'c>>>;
    pub fn children(&self) -> Query<'c>;
    pub fn child_slot(&self, slot: SlotId, ty: TypeId) -> Result<ChildAdmission>;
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
    Colour(Colour), Point(Point), Transform(Map), Time(Time), Span(Span), Node(NodeId),
    List(Vec<Value>), Struct(BTreeMap<Symbol, Value>), Buffer(BufferRef), Opaque(OpaqueValue),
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
    pub expression: Option<(Symbol, Version)>,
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
      "unit": "plain", "bounds": {}, "access": ["read", "set"]
    }],
    "children": [],
    "ops": ["node.get@1", "tx.set@1"]
  }],
  "clocks": [], "spaces": [], "families": [], "reserved_data": []
}
```

`PropType` mirrors `Value` with explicit nullability, enum members, reference target type sets, list bounds, required
struct fields, dimensionality, buffer layout and opaque codec id and version. Generated field types encode these
same shapes. `ChildSpec` names a slot, accepted type set, minimum, maximum and order
rule. `Access` lists read, filter, sort, set, key and propose operations separately. It describes implementation
support. Permission is checked per request. Dynamic restrictions such as locks can only narrow it. `personal` identifies
every personal field class carried by the field. Schema metadata describes supported fields. The gate still checks the
declaration and grant before any field value or observation can reach the entry.

`ChildAdmission` is `Allowed`, `Unsupported` or `Blocked`. `child_slot` checks the parent's kind, slot, child kind,
offered create operation, cardinality and native constraints at the captured snapshot. It requires read access to the
admitted slot and returns no withheld count or reason. `Allowed` is advisory. `tx.create` checks the resulting draft,
including required fields and locks. It can initialise required fields with subsequent edits to the `Made` target.
Fixed children are made with their owner or a schema-declared field change. Use `tx.child` for later steps.
A missing or ambiguous fixed child fails the draft.
An expression offer names its grammar and version per field. `None` means the field cannot take an expression.

Derive `DocumentNode` on a small app projection struct over its Rust model. Annotate each exported field with a stable
wire key, getter, unit and supported operations. Bind setters to typed draft methods. Private fields have no projection.
The derive checks signatures and emits `KindSpec`, read/write dispatch and fixtures from the same declarations. A
computed getter has no setter. Use generated parameter metadata for effect properties. No reflection over arbitrary
saved JSON.

The adapter initializes its actual registry per target and joins the document schema, slots and family
descriptors. [Offer generation](tooling.md#offers) writes `offers/<app>.<target>.json`. Sort sets by id. Preserve declared order in ordered arrays. Reject duplicate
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
document. Static catalogue classes are command, effect, transition, preset and swatch
(`CatalogueKind::Swatch`). Descriptors cannot enumerate project content or mint callable operations.

## 3. Read a snapshot

```rust
pub struct Selection<'c>(SelectionView<'c>);
pub struct Query<'c>(ReadPlan<'c>);
pub struct Page<T> { pub items: Vec<T>, pub next: Option<Cursor<T>>, pub cost: Cost }
pub struct Cost { pub calls: u32, pub rows: u64, pub control: u64, pub bulk: u64 }
pub enum ReadState<T> { Ready(T), Empty, Missing, Pending }
pub enum SelectionPart {
    Object(NodeId), Property(NodeId, PropertyKey), Key(KeyId),
    Text(TextRange), Cells(CellRange), Time(NodeId, Span), Region(NodeId, Region),
}
impl<'c> Selection<'c> {
    pub fn epoch(&self) -> SelectionEpoch;
    pub fn primary(&self) -> Option<SelectionPart>;
    pub fn direction(&self) -> Option<SelectionDirection>;
    pub fn parts(&self) -> Result<Page<SelectionPart>>;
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
    pub fn project<T: Projection>(self) -> Result<Page<T>>;
    pub fn order<T: OrderedField>(self, prop: Prop<T>, direction: Direction) -> Self;
    pub fn limit(self, rows: u32) -> Self;
    pub fn page(self) -> Result<Page<Node<'c>>>;
}
impl<T> Page<T> {
    pub fn more(&mut self) -> Result<Option<Page<T>>>;
    pub fn pin(&self, id: NodeId) -> Result<()>;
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

Location, faces, contacts and rights data require a named class in `document.read` and a separate
consent line. The gate checks each requested field and all dependencies against the live grant before querying,
filtering, sorting or emitting an invalidation. Common and family views use the same classification. Whole document
access and `media.read` alone cannot supply those fields. See [permission scopes](permissions.md#documentread).

Writing location, people or faces requires the corresponding sensitive scope on `document.edit`, including list
writes and indirect effects. Declare people data derived from pixels. Keep signatures and embeddings only in the
scoped store, clear them with it and permit release only through a reviewed action.

Reads whose data may be absent or delayed use `ReadState`. `Ready` carries the requested data. `Empty` means the
authorized source exists and the requested view contains no data. `Missing` means the expected source or data is
absent. `Pending` means the host knows the source but its data is still being acquired or prepared. Use these states
only after admission. A withheld identity follows the opaque handle rules. It cannot be probed with a status code.
`Pending` never waits for I/O or silently supplies an empty value. Watch the relevant change and read a new snapshot.

Every paged read costs one host call per page, including family, frame and key pages. Building the query and
iterating delivered rows are local. `more` consumes a continuation once. It binds principal, snapshot, projection,
query digest, order and position. An empty page may have a continuation. A row too large for the chosen projection
requires a smaller field set, a bulk field or `TooLarge`. `limit` applies before paging.

| Method | Result | Lifetime and limit |
|---|---|---|
| `query.project::<T>()` | `Page<T>` of plain values described by the schema of `T` | `query.page.rows` (4,096 rows or 1 MiB, whichever comes first). No node handles, nested handles or stable native ids. |
| `query.page()` | `Page<Node<'_>>` with the fields selected by the read operation | `query.page.handles` (512 nodes). One lease per page. |
| `page.collect_all()` | Drain the remaining pages including this page, or fail without truncation | `query.collect_all` (4,096 rows) and the aggregate call budget. Automatically pin retained handles before advancing or fail the whole collection. |

`Projection` restricts the returned fields and their types to approved plain data. A scalar projection requires one
unambiguous selected field. An admitted correlation value can identify a row in a report. It confers no lookup
authority. Use the handle path for edits. Fetching the next page releases the previous lease except handles
retained with `page.pin(id)` or `page.pin_key(row)` before advancing. Dropping the page releases unpinned handles. A pin lasts at most for
the call. A staged step retains its own checked targets until validation. Count live references against
`handles.live` (65,536 handles per session). An expired handle gives `StaleHandle` even when its slot has been reused.

`get` on a field delivered with a handle is local. An extra field needs an admitted read. Charge scan, sort and
dependency work even when few rows match. Report the caller's projected bytes and calls. Keep private counters
inside the host. Record crossings, decode, evaluation, copies, residency and guest time separately.

`BufferRef` describes a lazy resource and its allowed layout. Request tiles, sample intervals, UTF-8 windows or geometry
chunks. `Buffer<T>::view(&self) -> Result<&[T]>` borrows a checked call-local slice. Page metadata never triggers a
decode. The host reserves decoded size before materialization. Release slices before reusing an arena. Jobs receive
separately scoped inputs. No mapped slice, borrowed page or lazy cursor can keep a document alive after cancellation.
The kit invalidates the backing resource on retirement even when a guest retains the selector.

## 4. Watch committed changes

Use only [SDK topics](sdk.md#74-watching). Structural, property, text, layout and media
changes can invalidate an admitted `Document`, `Node` or `Prop` projection. A focus switch
never redirects a subscription to another document. Retire a lost binding before dispatch.

```rust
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
    Selection(SelectionEpoch), Invalidated(Topic), Recalculated(CalcStamp),
}
```

Route `Pending`, `Record`, `Job` and `Store` through their mount, named record, observed run
or authorized partition respectively. Check the audience before queuing and again on delivery.
They invalidate readers independently of document revisions and create no document delta.

`cx.watch(topic).changed()` reports an invalidation once. `cx.changes()` gives the delta. App state topics include
`AppState::{Foreground, Background, Brush}`. For sheets, coalesce to the last settled
`Recalculated` stamp within the admitted projection. Return none from `calculation()` after reset,
or if there is no such change. A pending array cannot settle a generation. In manual mode a
committed value edit does not imply calculation. The host derives the following filtered subscription internally.

Install the subscription and capture its initial projection in one ordered operation. Queue changes since that
projection or send a reset. Empty filter lists mean no extra restriction. Union members within a filter and intersect
the filters. Deny inaccessible filter fields. Deliver `ChangeSet` on a new session call. Dropping a subscription,
closing a document or retiring the entry stops delivery. Unattended `hook.event`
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
discontinuity or `watch.pending` (256 pending changes). Keep the latest selection and time.
Suppress empty notifications. A reset requires re-querying the projection.

The host records root invocation, ordered entry ids and causal depth across jobs and event edits. A guest sees only its
permitted origin class. A reaction gets a fresh invocation and transaction. Suppress delivery back to an entry already
in that chain. Stop at `watch.hops` (4 entry hops), including nested commands.
An event cannot spend another entry's grants.
Propagate the originating authority as an additional ceiling. Coalesced origins retain the union of exclusions and
greatest depth. If it cannot fit, permit refresh only. Timers cannot reset inherited work. Rate-limit independent roots
per entry. Log a bounded loop diagnostic. A new physical user action starts a new root.

## 5. Edit once

```rust
pub struct Tx<'c, E: Entry>(DraftBuilder<'c>, PhantomData<E>);
pub struct Made<T>(DraftSlot<T>);
pub enum Target { Existing(NodeId), Created(Made<NodeId>) }
pub struct Place { pub parent: Target, pub slot: SlotId, pub position: Position }
pub enum Position { First, Last, Before(Target), After(Target) }

impl<'c, E: Entry> Tx<'c, E> {
    pub fn create(&mut self, ty: TypeId, place: Place) -> Result<Made<NodeId>>;
    pub fn child(&mut self, parent: Target, slot: SlotId, ty: TypeId) -> Result<Made<NodeId>>;
    pub fn duplicate(&mut self, id: NodeId, place: Place, mode: CopyMode) -> Result<Made<NodeId>>;
    pub fn move_to(&mut self, id: NodeId, place: Place) -> Result<()>;
    pub fn translate(&mut self, id: NodeId, delta: Vec2) -> Result<()>;
    pub fn set_many<T: Field>(&mut self, prop: Prop<T>, values: &[(NodeId, T)]) -> Result<()>;
    pub fn delete(&mut self, node: impl Into<Target>) -> Result<()>;
    pub fn set<T: Field>(&mut self, node: impl Into<Target>, prop: Prop<T>, value: T) -> Result<()>;
    pub fn link<T: NodeField>(&mut self, node: impl Into<Target>, prop: Prop<T>, to: Target) -> Result<()>;
    pub fn select(&mut self, domain: SelectionDomain, targets: &[SelectionTarget]) -> Result<()>;
    pub fn adjust_selection(&mut self, domain: SelectionDomain, edit: SelectionEdit, targets: &[SelectionTarget]) -> Result<()>;
    pub fn set_data(&mut self, owner: Option<Target>, key: DataKey, value: Option<Bytes>) -> Result<()>;
    pub fn require(&mut self, revision: Revision) -> Result<()>;
}
```

`cx.doc().edit(label, build)` binds the label, captured scope and base revision. A displayed view action supplies the exact base from the settled host context. Consume the action only at commit under the independent invalidation check in UI §1.3. A returned error or a failed stage
discards all steps, even when the entry catches the staging error. The host owns validation and commit. Helpers
borrow the same transaction. Refuse a second root in one command or Job unit, recursive guest dispatch, transaction
escape and direct history edits. An explicitly
bound nested Command uses a fresh caller-bound instance with [every intermediate ceiling](permissions.md#11-plugin-to-plugin-commands) and the originating grants.

`NodeField` is sealed to direct node references and optional direct node references. `tx.link` resolves its
`Target` in the draft and checks the field's reference kinds. Use `tx.set` with `None` to clear an optional link.

```text
Idle → Open → Staged → Validated → Sealed → Published
         │       ↑        │          │
         │       └─ new step         │
         │                └─ preview → Displayed → Discarded
         └──────── any failure before publication → Discarded
```

1. Staging records typed instructions locally. Creating a node returns a `Made`.
   Its private slot binds a transaction and earlier result with an expected type. `tx.child` records a
   checked locator step for a fixed child present at that step. The verifier
   rejects forward, foreign, deleted, non-producing and wrong-kind references. `Made<NodeId>`
   converts to `Target`. Typed family results convert through their checked node projection.
   Draft refs survive sibling edits. Resolve an existing child by its captured id and a new child by its `Made`
   slot, never by position. Moving an object preserves its identity. Deleting it invalidates later uses.
2. Validate known effects, then resolve dependent instructions in order against a private draft.
   Recheck each operation, including family lowering and nested commands. A newly made node is
   confined to its admitted subtree. Reads on `Doc` still see the original snapshot.
3. The app runs native constraints, locks, cycle checks, reference repair, range checks, reflow,
   invalidation planning and history preparation. Validate the actual diff, including indirect
   changes. Reject unauthorized cascades. Derived cache invalidation has no authority to edit.
   A new instruction invalidates the result.
4. Validate each typed result, its owner and cardinality before leaving the rollback boundary.
   Reserve response, history, event and journal storage. The archived `runtime/doc.rs` checked
   `DocMade` after `host.edit`. A malformed result must still be able to discard everything.
5. On a successful closure return, validate and seal the batch for the outer reply.
   A trap, error, cancellation or budget overrun after sealing still discards the draft.
   The SDK's `Ok(())` means submitted. The app reports the terminal receipt to the invoker.
6. Under the app's write boundary, recheck permission generation, source identities, dependencies,
   revision, scope and cancellation. Swap document, selection and history together. Publish one
   change set after success. Revoke and publish share that ordering point. A lost reply retrieves
   the matching receipt by invocation and batch digest. Never execute an unknown outcome twice.

#### Lists, history and Jobs

`tx.set_many`, `tx.keys_set`, `tx.keys_shift`, `tx.keys_scale`, `tx.keys_remove`, `tx.rows_write`, `tx.items_patch`,
`tx.move_rows` and `tx.refresh_links` each encode one step per list. Charge every encoded argument
and inline value by bytes, including
nested elements. Validate all rows and expanded effects, reserve work and undo space and report the failing index.
No prefix commits. A list cannot bypass locks, membership checks or the gate for its underlying operation.

Per draft, `draft.steps` (1,000 steps) and `draft.bytes` (8 MiB for Command, View or Tool, 64 MiB per Job unit)
both apply. Smaller `call.output` budgets still bind the reply (2 MiB for View or Tool). A raster or blob contributes
only its descriptor to the draft. The host admits its content separately. Failure restores the original document,
selection, dirty flags, preview state and redo branch. Empty changes add no history. A selection-only change follows
native view history. Attribute each nonempty command to the actual entry under a host-checked label.

Each running Job has its own instance. Its units share one entry into the guest while the run continues.
`cx.checkpoint(&cursor)` commits the unit's validated transaction and cursor together, releases its leased handles
and starts a unit with fresh budgets and clocks (D106). A failed unit advances neither. The cursor carries
plain data within `job.cursor` (1 MiB). Finish with
`Done` or `DoneWith(report)` to submit the last unit without a checkpoint.
`Partial(result)` identifies only prior committed work. Close the same undo group. All
committed units of one run form one native undo step per destination. Track the run's changes without holding a
write lock between units. Preserve intervening unrelated edits. Refuse an overlapping unit that cannot be grouped
safely. Undo of unfinished work first stops the run and invalidates its cursor.

Enforce `job.unit` (30 s work, 60 s elapsed, 256 host calls by default) on each admission. A checkpointing Job
has no cumulative time or call cap. `job.elapsed` (10 minutes) measures each unit's wall time, including waits and the final unit. Show progress and allow pause or cancel at each unit. A checkpoint can save the unit and then return
`Paused` or `Cancelled`. On cancel discard any open unit and offer to keep the last checkpoint or undo the group.
Only a paused or interrupted run with an [eligible checkpoint](permissions.md#job-units-pause-and-resume) can resume by user action with a new instance, fresh grants, snapshot and handles. Read `cx.cursor::<T>()` once at
the start of the run. It returns `Result<Option<T>>`. Decode failure stops the segment. Reopening a document never resumes it.

For ordinary work check the base revision or prove the same dependencies, including negative results, order,
constraints, targets and authority, before adopting a result. Revalidate the intended diff against the new base.
Return `Conflict` when that proof fails. Never replay an arbitrary guest callback. Placement analysis uses the
source stamp below so unrelated edits do not discard useful work.

#### Placement data and source validity

`common::OwnData` in `type Access` allows session entries to write their own placement parameters, typed data and
named blobs without `document.edit`. Check package digest, installation, bound target generation,
operation and data version at every use and commit. This gives no right to create a placement, edit another package's private data or modify a layer.
Other document edits need `document.edit`. Show own-data and own-frame use as plain lines at consent.

```rust
let placement = cx.target().ok_or_else(|| Error::user(t!("profile.no-target")))?;
cx.doc().edit(t!("profile.save"), |tx| {
    tx.set_placement_data(&placement, &profile)?;
    let mut writer = tx.placement_blob(&placement, name)?;
    for page in pages {
        writer.write_page(page)?;
    }
    writer.finish()?;
    Ok(())
})
```

`placement.value` (16 MiB) limits the typed value. Inline writes must also fit the draft. `placement.records`
(16,384 records) applies per document or per catalogue item across its versions. The `BlobWriter` stages
`blob.page` (1 MiB) pages with a possibly shorter last page, up to `blob.bytes` (4 GiB) per blob. Reserve storage
before accepting pages. [Group page writes](persistence.md#named-placement-blobs) within one
draft and check remaining calls independently of storage.
`data.document` (1 GiB per package per document by default) applies separately to each catalogue item. Count each
shared page once within that account. A raise needs a prompt stating the size. Show usage and Clear to the user.
`finish` seals the digest. Only commit switches the named reference. Drop unfinished writes and discard unreferenced
staging on failure. Retain bytes while history or another version refers to them. Painted masks use native nodes.

`cx.data::<T>()` supplies the declared value. `cx.blob(name)` returns a `Blob` with `len` and checked `read(range)`.
`g.blob(name, range)` binds the range as a buffer input. Processor reads use supplied inputs and make no host
calls. Include data version, content digests, ranges and state in cache keys. See [persistence](persistence.md).

The host stamps each analysed input with rendition fingerprint, source range and time map. Key samples by source
time. `cx.data_state()` reports `DataState::{Fresh, Stale(StaleReason), Missing}` to the plan. Badge stale work
and keep it distinguishable from fresh data. Missing coverage at a newly exposed time stays missing.

| Change | Effect |
|---|---|
| Split | Copy the placement and share the blob. Each side resolves its own source times. |
| Trim, slip, move | Retain covered samples at their original source times. |
| Retime | Retain source-keyed analysis when declared. Otherwise mark it stale. |
| Relink, changed upstream rendering | Mark stale and give the cause. Clear or absent data yields `Missing`. |

A Job committing analysis compares the target's host stamp at commit with the stamp captured at start. Require
equality and live write authority. A changed stamp rejects the result even if old samples could still be reused.
A mixed transaction must also validate its other steps.

#### Publication and preview

Stage files on the destination volume before committing any associated edit. Discard stages on draft failure.
After commit, recheck authority and publish as one `Publication`. Require a
[qualified destination](permissions.md#output). For `Publish::AllOrNone` (default), guard
each switch and recovery against external replacement. Only restore known unchanged targets.
If attribution is uncertain, preserve the object and block retries pending reconciliation.
`Publish::PerItem` permits separate outcomes for whole items. Sealing the stage returns a
provisional key. Project [broker outcomes](sdk.md#file-outcomes) later, including skipped
or restored files. Reconcile before retry. Publication failure leaves the document in history. Undo changes only the document.

`cx.open_page(page, Bind::Draft(draft.id()))` shares the pending edit with the canvas. `Bind::Placement(id)` binds a
placement. A Command opens its bound page as its last act (D102). The host holds the draft until OK or Cancel.
Intersect the command and page authorities at handoff, every restatement and commit. Keep preview caches separate.
A panel preview ends at acceptance, cancellation, scope loss, document switch or any committed edit.
Restate ordinary gestures from base. For ordered strokes append each new admitted sample once to
the host prefix (D126). Drop late replies. OK or release submits the final
change once. Escape, lost capture, closure, revoke or trap discards it. Preview has no history, autosave, peer,
export or watch effects. Never hold a native lock across events.

## 6. Propose a fix

`text.checker` and `doc.checker` return `Vec<TextFinding>` and `Vec<DocFinding>`. Each finding carries a rule,
severity, message, primary evidence anchor, related evidence and labelled alternative fixes. The driver records
entry, digest, rule version, language, source revision, projection digest and finding id. Related evidence grants
no extra rights.

`cx.fix(label, |tx| ..)` builds a local `Tx<'_, Proposing<E>>` in `ProviderCx`. The sealed
marker filters the ordinary transaction methods to declared proposals. Use `Propose<Op>` in `type Access`
and `document.propose` for that operation. Additional projections need `document.read`. A proposed edit can
restructure a tag tree or move native children. The checker cannot commit it. The host checks all anchors, locks,
tracked changes, role, protected content, indirect changes and actual diff. Refuse executable fields, command
strings, external effects, undeclared operations and writes outside the admitted evidence.

`fix.findings` (128 findings per page), `fix.alternatives` (8 alternatives per finding) and `fix.edits`
(32 steps per alternative) apply within the Provider's byte budget. Each list counts once with its bytes charged
in full. Show the source, affected objects and alternatives
in accessible host UI. Dismissing one occurrence differs from ignoring a rule.

Apply All builds a host transaction from the reviewed union of chosen alternatives, at most one per finding.
Check each alternative separately, then validate the complete union including overlaps and expanded effects.
The union is not itself one alternative. Reject incompatible edits together. Recheck admission, evidence and the
exact displayed result at acceptance. A changed diff needs new review. Consume acceptance once, apply once and undo
once. Return `StaleRevision` for changed evidence and `StaleAnchor` for an unmappable target. Never search for a
similar string. Remove stale decorations and request fresh findings.

## 7. Families

Each family is a Cargo feature of `craft-plugin`. `doc.motion()?` yields `motion::Read<'c>`. `tx.motion()?` yields
`motion::Edit<'_, 'c>` borrowing that transaction. Other accessors use their family name. Methods shown directly
on `Tx` use the same family access checks. Typed ids wrap checked `NodeId` values. Narrowing an incompatible node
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

EffectCraft supplies compositions, nested instances and layers. FilmCraft maps clip parameter curves through
`effect_time_at`. FigCraft supplies millisecond tracks. AniCraft distinguishes exposure and symbol time. Each host
offers operations per property. `anim@1` on a slot means its parameters can take keys or automation. A host can offer
key editing without offering compositions or expressions.

#### Motion schema

Use `Schema::prop::<T>(kind, key)` to get any typed field below. The tables give stable wire names. A local
field name takes the prefix of its owner kind, so `span` on `motion.layer` means `motion.layer.span`.
All listed fields are readable. Fields marked read-only have no setter. Other fields are static and writable
unless marked keyable. A keyable field supports a static source, a curve and, when declared in its `PropSpec`,
an expression. Each keyable field has a declared local clock, dimensions, space, bounds and valid interpolation.
The offer gives finite ranges, enum variants, default values and which layer or renderer supports each field.
An entry can bind the exact types and capabilities it needs.

| Kind | Child slots in order | Fields beyond common fields |
|---|---|---|
| `motion.project` | `items`: folders, media and compositions. `fragments` for saved animation (§8) | `working_colour: ColourSpace`, `sample_format: SampleFormat` (integer or float with bits per channel), `linear_blend: bool`, `grammar: GrammarVersion` (offered expression profiles only) |
| `motion.folder` | `items`: folders, media and compositions, in project order | — |
| `motion.media` | `guides` | Media fields in §10 |
| `motion.comp` | `layers` (top to bottom), `markers`, `guides`, `template` (fixed) | `size: PixelSize` (width and height in pixels), `aspect: Rate` (pixel width/height), `rate: Rate` (frames/s), `duration: Time` (length in composition ticks), `clock: ClockId` (read-only), `display_origin: Time` (composition ticks), `drop_labels: bool`, `work: Span` (composition ticks), `renderer: Symbol`, `resolution: PixelSize` (positive integer decimation on each axis), `background: Colour`, `blur: bool`, `shutter: Angle`, `shutter_phase: Angle`, `blur_samples: u32`, `blur_sample_ceiling: u32`, `frame_blend: bool`, `keep_nested_rate: bool`, `keep_nested_resolution: bool` |
| `motion.layer` | Fixed `transform`; `markers`, `guides`, `masks`, `effects`, `styles`, then type-specific slots below | `role: LayerRole` (read-only: media, nested, control, solid, adjustment, shape, text, camera, light), `source: Option<NodeId>` (media or composition), `parent: Option<NodeId>` (layer, read-only; use `parent` edit), `matte: Option<MatteLink>` (provider layer and alpha/luma plus invert), `start: Time`, `span: Span`, `source_offset: Time` (source clock), `playback: SignedRate`, `remap: bool`, `depth: LayerDepth` (plane or space), `orientation: OrientationPolicy` (none, along path, toward camera), `visible: bool`, `solo: bool`, `locked: bool`, `hide_in_stack: bool`, `guide: bool`, `adjustment: bool`, `blur: bool`, `blend_frames: FrameBlend` (off, mix, optical), `quality: Quality` (draft or full), `continuous: bool`, `blend: BlendMode`, `preserve_alpha: bool`, plus sound fields below |
| `motion.transform` | Fixed `axes` when split | `split_position: bool`; keyable `anchor: Point` (owner-local pixels), `position: Point` (parent-space pixels), `scale: Scale` (signed ratio per axis), `turn: Angle` (plane rotation), `orientation: Orientation` (space orientation), `rotation: Angles3` (space axis rotations), `opacity: Ratio` |
| `motion.axes` | Fixed `axis_x`, `axis_y` and in space mode `axis_z` | — |
| `motion.axis` | — | `ordinal: Axis` (read-only: x, y, z), `distance: Length` (keyable, px in the parent's space) |
| `motion.marker` | — | `time: Time` (owner clock), `duration: Time` (ticks in that clock), `cue: String`, `cue_fields: Map<Symbol, String>`, `protected: bool` (composition only) |
| `motion.guide` | — | `axis: Axis` (x or y), `offset: Length` (owner-local px from the origin) |

`PixelSize` is a pair of positive integers. `Ratio` is a finite factor and opacity is in [0, 1].
`Angle` is in degrees. `Orientation` is a unit quaternion. `Angles3` applies x, y then z in that order to
column vectors. The host gives `Point`, `Scale` and `Angles3` component types in the offer. In plane mode
anchor, position and scale have two components. In space mode they have three. `SampleFormat`, colour and
grammar ids come from the offer. A grammar change checks every enabled plan and reports incompatible targets
before commit. It cannot switch to a general script interpreter.

Projects, folders, compositions, media and layers have writable `common.name: String`,
`common.note: String` and `common.label: Option<Colour>`. Markers use the same name, note and label fields.
Renameable groups use `common.name`. `common.enabled: bool` is writable on effect, mask and style instances
and any group whose type declares an on/off switch. `common.active: bool` is read-only and reflects its
activation after parent switches at the captured time. Read groups with `Node::children`, `Node::parent` and
`Node::ty`, and their leaf properties with `KindSpec::props` and `PropSpec::name`. Field order is schema
order. A field target is the owning node id and property key, plus a component where declared. Group kinds,
property keys and instance identities are independent of title, language and order. For sibling position or
depth, enumerate the parent's admitted children or count parent links in that snapshot. Fixed groups and
extensible groups both appear in this traversal. A group that accepts a child reports it through `child_slot`.
Use `tx.create`, `tx.duplicate`, `tx.move_to` and `tx.delete` with the slot and named neighboring ids.

`doc.root()` gives the project. `doc.active()` gives the active editing item. Read project selection separately
under §9. Walk project items by querying descendants of the root and filtering on the three item kinds. Use
`Node::parent` for its folder and `Node::id` and the saved link codec in §2 for identity. Within a live lease,
reacquire a pre-existing child with `doc.node(id)` after a sibling edit. Keep a checked target for staging or
pin a paged handle before advancing. If the revision or lease has retired, resolve its typed saved link under
fresh authority. It either finds the same object or reports it missing.

`doc.motion()?.layers(comp)` and the `layers` child slot enumerate the same stack, top to bottom, independent
of visibility and with filtered rows omitted. `Position::First` inserts at the top. Read `role` and `source` by id.
Create a composition with `tx.create` under an `items` slot and set size, aspect, rate and duration in that draft.
For a new composition or placeholder use `tx.motion()?.duration(made, frames, rate)?` with the
created node, positive whole frame count and reduced frame rate. Validate the same rate on the item
and derive exact duration ticks with checked arithmetic before sealing its clock. Reject any remainder,
overflow or second duration writer. Existing items use their own clock.
Use `tx.motion()?.layer(comp, LayerInit { name, position, span, content })` for layer creation.
`LayerContent` has `Media(asset)`, `Nested(comp)`, `Control`, `Solid { size, colour }`,
`Adjustment`, `Shape`, `Text { layout, source }`, `Camera { centre }` and `Light { centre, kind }`.
An absent span uses the composition span. A solid takes size in px and a tagged colour. Text, camera and light
take the role values below. A control layer has transforms and no pixels. `LayerInit::null`
uses that role with default span and stack position. This lowers to the same child creation as `tx.create`.
The typed initializer prevents creation with missing role data. Duplicate a single composition or layer with
`tx.duplicate` and the local-copy mode of `CopyMode`. Supply the destination composition and stack position for
a layer copy. Copy owned children with fresh identities. Keep admitted source references in this mode.

All `motion.layer` start and span endpoints are in composition ticks. `span` is half-open. Trim by setting
that field, separately from start and source offset. A start change shifts the placement of the source map
while keeping the trim endpoints. A source offset change slips the source. `SignedRate` is a nonzero rational
of source seconds per composition second. Its sign selects direction. A remap curve can hold, reverse or cut
as described by the time map in §7.2. Without it, source time is offset plus (composition time minus start)
times playback. Use `motion.can_remap(layer)?` on a live layer for eligibility. Recheck role, time-bearing
source, lock and offer in the draft even for new layers. A shared type schema cannot decide this. Setting `remap` to true materializes that child of kind `motion.source_time` with keyable
`value: Time` in source ticks, keyed on composition time. The host seeds the map at both span boundaries on first
enable. Use `tx.child` after `tx.set` as described below. On re-enable, retain the
authored map. While disabled the curve does not affect evaluation.

Use `doc.clock` and `doc.convert` for time and frame coordinates. Frame zero for display is the display
origin. Add or subtract that origin in the composition clock before converting against the composition's
frame rate. Drop-frame affects labels only. When changing frame rate, preserve exact times unless the edit
requests explicit rounding. Reject remainder, collision or overflow before publishing.

Stage a changed matte as one provider and mode pair, or clear it explicitly. Find consumers by reading
`matte` on pages of admitted layer handles and comparing provider ids, independent of stack order.
Reject a provider deletion while any live binding remains
in the resulting draft. The same rule applies to parents. Use the parent edit below for set and clear with
either pose compensation or local values retained. A source replacement with expression repair is §8.

An evaluated read identifies the composition instance path as well as the layer. Start with
`InstancePath::root(comp)` and append each nested layer id with `path.through(layer)`, outermost first.
At read time the host checks each admitted source link and requires the last composition to own the target.
Use `doc.motion()?.space(layer, instance, role)` with `SpaceRole::{LayerLocal, Composition, World}`. Evaluate
`doc.transform(from, to, Some(time))` at composition time. `Map::point` includes translation.
`Map::direction` applies the linear part, and refuses perspective; project two supplied points for a screen
direction. World space is before the camera. Composition space in a 3D view includes the active camera and
projection. A conversion back from composition to a 3D point needs explicit depth or a declared target plane.
Parent compensation preserves the world pose at the captured time or rejects a singular or unrepresentable
transform. `bounds(layer, instance, at, include_paint)` yields a `Rect` in local pixels. Without paint use
glyph or path geometry. With paint include strokes and declared shape extents. Never substitute pixel bounds.

The layer's `shape`, `text`, `optics` and `light` slots exist only for the appropriate role. Set `depth` to
space to expose three-axis transform fields. Split position by setting `motion.transform.split_position: bool`.
The combined and axis curves share the same logical field and component ids. Split and join preserve exact
samples and ease where the representations agree. Reject a split or join that would change the authored motion,
including unsupported spatial ease or divergent expressions. Each axis child reports its role; a split field's
combined value becomes read-only. Disabling space mode retains inactive channels for re-enable and rejects
edits to them in the interim.

For schema-declared switches that make fixed children available, use the existing target and the known child
slot. `tx.set` still returns `Result<()>`. `tx.child(parent, slot, ty)` returns a `Made<NodeId>`
locator for a fixed child after the preceding steps, including when the parent already existed.
If there are several ordered children, the locator is ambiguous. For split axes use the exact component slot
(`axis_x`, `axis_y`, `axis_z`) within the `axes` group. Reads on `Doc` still see the captured snapshot.

#### Keys and time

```rust
pub struct Key<T> {
    pub id: Option<KeyId>,
    pub time: Time,
    pub value: T,
    pub ease_in: Vec<Ease>,
    pub ease_out: Vec<Ease>,
    pub interpolation: Interpolation,
    pub roving: bool,
    pub label: Option<KeyLabel>,
    pub muted: bool,
}
pub struct Ease { pub speed: f64, pub influence: f64 }
pub struct Interpolation {
    pub incoming: Mode, pub outgoing: Mode, pub continuous: bool, pub auto: bool,
    pub spatial: Option<SpatialTangents>,
}
pub enum Mode { Hold, Linear, Cubic }
pub enum KeyMode { Insert, Upsert, ReplaceSpan(Span) }
pub struct SpatialTangents {
    pub incoming: Delta, pub outgoing: Delta, pub continuous: bool, pub auto: bool,
}
impl Read<'_> {
    pub fn layers(&self, comp: CompId) -> Result<Page<LayerId>>;
    pub fn active_camera(&self, comp: CompId, instance: InstancePath, at: Time) -> Result<Option<LayerId>>;
    pub fn audible(&self, layer: LayerId, instance: InstancePath, at: Time) -> Result<bool>;
    pub fn selected_keys(&self) -> Result<Page<KeyTarget>>;
    pub fn save_key(&self, id: KeyId) -> Result<SavedKey>;
    pub fn resolve_key(&self, key: &SavedKey) -> Result<Option<KeyTarget>>;
    pub fn selected_properties(&self) -> Result<Page<PropertyRef<Value>>>;
    pub fn keys<T: Field>(&self, curve: CurveId<T>, span: Span) -> Result<Page<Key<T>>>;
    pub fn evaluate<T: Field>(&self, curve: CurveId<T>, at: Time) -> Result<T>;
    pub fn markers(&self, owner: NodeId, span: Span) -> Result<Page<Marker>>;
    pub fn bounds(&self, layer: LayerId, instance: InstancePath, at: Time, include_paint: bool) -> Result<Rect>;
    pub fn space(&self, layer: LayerId, instance: InstancePath, role: SpaceRole) -> Result<Space>;
}
impl<E: Entry> Tx<'_, E> {
    pub fn keys_set<T: Field>(&mut self, target: PropertyRef<T>, keys: &[Key<T>], mode: KeyMode) -> Result<Vec<Made<KeyId>>>;
    pub fn keys_shift(&mut self, keys: &[KeyId], delta: Time) -> Result<()>;
    pub fn keys_scale(&mut self, keys: &[KeyId], pivot: Time, factor: Rate) -> Result<()>;
    pub fn keys_remove(&mut self, keys: &[KeyId]) -> Result<()>;
}
```

Reads always return a populated id. Only insertion or matching by time can omit it. The id follows the logical key
through retiming, reordering, undo and save under §2. Keys enumerate in increasing local time within the half-open
span. To find the closest, compare admitted time differences in the curve clock, choosing the earlier key on a tie.
The rows just before and after it are its admitted neighbours. A `KeyTarget` includes id, curve, local time,
supported modes and permitted previous and next ids. Return selected keys in §9 property order, then time. A hidden
neighbour breaks adjacency. Compute links on the complete native curve before projection, including
muted keys. Never bridge an omitted key. `KeyLabel` carries the stable palette entry and displayed colour
where indexed, or a direct colour. Preserve the entry even when two swatches look identical. Muting
removes a key from evaluation only. Reject unsupported metadata instead of discarding it.

**Identity (D127).** Page both key reads by `query.page.handles` (512 rows) and wire bytes. The host
interns equal live handles across overlapping leases. `page.pin_key(row)?` on either key page retains the
row's id, curve, owner, readable value references and admitted neighbour ids to call end under
`handles.live`. Record pins locally and submit the checked retention set with the next page request
or lease retirement. Charge no per-row crossing. Fail before releasing the page if the requested pins cannot fit. `collect_all` on a
handle page must pin all results or fail. Never return expired handles. A checkpoint ends these leases.
For a mixed row use `row.property::<T>()?` and `row.curve::<T>()?` after testing its field descriptor.
Use `motion.keys(curve, span)` for the full record. Wrong types fail before staging.

`SavedKey` is inert data scoped like `SavedNode` plus owner generation, field and component,
curve generation and logical key generation. A new lease requires the current read scope. Never match
by ordinal, time, value or label. Reopen and undo can restore a link. Copy, import, delete followed by
insert, and a new history branch cannot reuse an identity. A permitted missing key resolves to `None`.
Apply §3 to withheld targets. Resolve again under the edit's revision and selection epoch.
`evaluate` samples the authored curve before the expression. Page reads of keys and markers follow §3.

`interpolation` records incoming and outgoing hold, linear or cubic modes, temporal continuity and auto flags, plus
spatial tangents in the property's space, spatial continuity and auto flags where supported. Ease is per independent
component, or one speed along a spatial path. Hold has no speed. Component speed is signed property units per second.
Spatial speed is distance per second with direction in the tangents. Influence is a fraction of the adjacent segment's
duration. Publish the native admissible interval and precision in the offer. For duration `d` seconds and component
change `v`, a normalised slope `m` gives speed `m × v / d`. Outgoing influence is the first control's normalised x.
Incoming influence is one minus the last control's normalised x. Reverse by swapping sides and reflecting time.
Recompute signed speeds for the new direction. Use explicit speeds for flat segments. Reject invalid handles,
zero duration, incompatible dimensions and unsupported roving. Only interior spatial keys may rove.

| Edit | Effect on the draft |
|---|---|
| `Insert` | Require new keys at free times. Allocate identities. |
| `Upsert` | Resolve a supplied id on that curve first. Otherwise match by time or insert. Replace supplied records in full. For a value-only change resubmit the other fields unchanged. |
| `ReplaceSpan(span)` | Replace only that half-open interval. Retain explicitly matched ids. Reject keys or matches outside it. |
| `keys_shift`, `keys_scale` | Translate by a signed count or dilate about a pivot by a positive rational. Preserve ids, values and flags. Scale speeds inversely with duration when scaling a whole segment. |
| `keys_remove` | Remove precisely the listed ids. A missing or repeated id rejects the list. |

Resolve sources before moving any key. Convert to each local clock once, with exact rounding unless a conversion
was explicitly requested. Check the final set for collisions, including unmoved keys. Recompute auto and roving
neighbours in the private draft. Reject changes beyond scope. Each ease patch changes just the specified side.
Use a list of full keys for distinct offsets or interpolation changes. A key list is one step under §5.
`keys_set` returns draft targets in input order including matches. Resolve them only inside the same
draft. For later use save a link from the committed selection or an admitted read. Use
`tx.motion()?.ease_many(&patches)` for a list of `(KeyId, Side, Ease)`, even for one side. Reject duplicate sides. These uniform patches require a single independent ease channel,
manual cubic mode and a valid adjacent segment. Use full records for per-component or mode changes.
Validate the final neighbourhood again after automatic changes. Never silently linearize, snap or merge.

A marker read returns its node id, owner, schema fields and optional protected span derived from time and duration.
Create in `markers`, update by id or delete through the common child operations. Zero duration denotes a point.
Include points in the span and intervals intersecting it. Sort by time, then by slot order for ties. Moving a marker
keeps its id, duration and cue data. Ties are allowed. Protection applies over the marker's full half-open span.
Move markers independently of keys or layer timing. Use `tx.set_many` on start or span to stagger layers.

#### Contents, controllers and pins

```rust
impl Edit<'_, '_> {
    pub fn layer(&mut self, comp: CompId, init: LayerInit) -> Result<Made<LayerId>>;
    pub fn parent(&mut self, child: LayerTarget, parent: Option<LayerTarget>, compensate: bool) -> Result<()>;
    pub fn ease_many(&mut self, patches: &[(KeyId, Side, Ease)]) -> Result<()>;
    pub fn marker(&mut self, owner: Target, marker: MarkerInit) -> Result<Made<MarkerId>>;
    pub fn expose(&mut self, property: PropertyRef<Value>, slot: TemplateSlot) -> Result<()>;
}
```

`LayerTarget` is an existing `LayerId` or a `Made<LayerId>` from an earlier step. For `parent`, choose
`compensate = false` to preserve the authored local values on set or clear. Check cycles in both modes.

`contents` is the slot on a shape layer and on each nested `motion.shape_group`. It uses the following kinds
in evaluation order. A group also has the fixed `transform` child. Shape points and lengths are local pixels.
The fields below are keyable except scope, enums or fields marked static. The offer states which discrete
values support hold keys. Strokes, fills, gradients and operators expose `scope: InputScope` as a static field.

| Kind | Fields |
|---|---|
| `motion.shape_group` | Fixed `transform` with the plane transform fields, including opacity |
| `motion.path` | `geometry: ContourValue` |
| `motion.rectangle`, `motion.ellipse`, `motion.star` | `centre: Point`, `size: Size2` (width and height, px) on rectangle and ellipse, `rounding: Length` on rectangle, `points: u32`, `inner_radius: Length`, `outer_radius: Length`, `inner_rounding: Ratio`, `outer_rounding: Ratio`, `turn: Angle` on star |
| `motion.fill` | `colour: Colour`, `opacity: Ratio`, `rule: FillRule` (nonzero or even-odd) |
| `motion.stroke` | `colour: Colour`, `opacity: Ratio`, `width: Length`, `cap: Cap` (flat, round, square), `join: Join` (miter, round, bevel), `miter: Ratio`, `dashes: Vec<Length>` (on/off pairs), `dash_phase: Length`, `taper: Taper` (start/end length in px and width ratio) |
| `motion.gradient_fill`, `motion.gradient_stroke` | The corresponding paint fields with `gradient: Gradient` in place of colour. A gradient has kind (linear or radial), start and end `Point`, and ordered stops of position ratio and tagged colour. |
| `motion.trim` | `from: Ratio`, `to: Ratio` (normalized arc length), `phase: Angle` (a turn wraps one path length), `grouping: TrimGrouping` (each path or all as one) |
| `motion.repeat` | `copies: u32` (count), `offset: f64` (copies), fixed `transform` (per-copy plane transform) |
| `motion.merge` | `rule: Boolean` (union, intersection, difference, exclusive-or), with the earlier input as the minuend for difference |

`InputScope` is either `Preceding` or `Explicit(Vec<NodeId>)`. Preceding takes eligible earlier siblings in
that group. Merge consumes geometry. Repeat takes prior geometry and paint. Trim uses either each path's arc
length or the concatenated input lengths in evaluation order. Explicit names the eligible inputs in evaluation
order. Refuse any move that changes the ordered inputs of an affected operator unless the same draft sets a
valid explicit scope or explicitly reaffirms preceding scope. To preserve its inputs, capture their ids
before moving and write that exact list. Reject cross-group, forward or missing inputs. When splitting a layer,
copy enclosing transforms and dependent paint and operators in order. Resolve links before removing originals.

Construct a value in a session with `motion.contour(space, closed, &anchors)?`. Each f64 anchor
carries a kind, point and incoming and outgoing relative offsets. Check the admitted local space,
finite coordinates, legal ends and segment count (`vector.segments`, `span.bytes`) before copying.
Issue a call-scoped immutable value with a fresh topology revision. Charge its bytes once to the draft
when adopted. Read back `value.anchors()`, `value.closed()`, `value.space()` and `value.topology()`.
Use `tx.set` or a full `Key<ContourValue>` in `keys_set`. Do not pass Processor output spans to a session.

`ContourValue` uses the f64 cubic contour layout of §7.4. Expose its immutable buffer, space and topology
revision. A contour has an ordered list of anchors, each with its kind and two handles as offsets from that
anchor, and an explicit closed flag. The first vertex is the first anchor. Key `motion.path.geometry` or
`motion.mask.geometry` with this same value. Morph by ordered contour and anchor correspondence. Require hold
across incompatible counts, closure, shape kinds or discrete values. Rotate the anchor list to change the first
vertex. Remap segment references and feather samples in the same draft. Refuse ambiguous correspondence.

| Layer slots and kind | Fields |
|---|---|
| `masks` · `motion.mask` | Keyable `geometry: ContourValue`, `feather: Size2` (horizontal and vertical px), `opacity: Ratio`, `expansion: Length` (signed px) and `edge_feather: Vec<FeatherPoint>`. Static `mode: MaskMode` (off, add, subtract, intersect, lighten, darken, difference), `invert: bool`, `locked: bool`, `auto_curve: bool`, `falloff: FeatherFalloff` (linear or smooth). |
| `tracks` · `motion.track` with ordered `points` · `motion.track_point` | `position: Point` and `confidence: Ratio` are tracked curves in source-image px and unit ratio. `position` is keyable, `confidence` is read-only. |
| `deformation` · `motion.pin_group` with ordered `pins` · `motion.pin` | Group `mesh: MeshRevision` read-only. Pin `rest: Point`, `attachment: MeshAttachment` (mesh element and local weights), `weight: Ratio`, keyable `position: Point` and offered `turn: Angle`. Positions are layer-local pixels. |
| `styles` · host-offered style kinds including `motion.shadow` | Keyable `colour: Colour`, `opacity: Ratio`, `offset: Delta` and `radius: Length` for shadow. Style activation uses `common.enabled`. |
| `effects` · registered effect kinds | Each `TypeId` names one effect type. Publish ordered parameter groups and a `PropSpec` per declared parameter. Effect fields include `masks: Vec<NodeId>` (masks on this layer, in evaluation order) and `common.enabled`. |

`FeatherPoint` names a closed contour, segment ordinal, cubic parameter in [0,1], signed radius in px,
tension in [0,1] and the topology revision. Match animated edge samples to the same geometry key time
and revision or refuse the write. List points by segment, then fraction. Reject stale, open or out-of-range targets.
Automatic curves recalculate relative handles. Explicit handle edits require manual mode in the resulting draft.
Mask tracking yields mask keys. Point tracking yields source-space point curves. A pin needs an admitted
attachment on the native deformation mesh. A track point may drive a pin after a space conversion. It is
never itself a pin. Reject ambiguous attachment after remeshing. The host owns the deformation.

`doc.catalogue(&[CatalogueKind::Effect])` excludes disabled or incompatible installations. It yields offered effect types, stable type ids, category ids and display
titles. Check availability with `child_slot` before creating the chosen type. A controls entry is a
`raster.effect` with grouped parameters whose `plan` returns `g.passthrough()`. The host retains its
parameters and removes the pixel pass. Count planning and evaluation under D165.
A reference-valued parameter declares target kinds, including layer or mask, and nullability in
its `PropSpec`. Read with `Node::get` and resolve with `doc.node`.
Use `tx.link` for a draft reference and `tx.set` to store or clear a nullable existing reference.

The effect schema distinguishes a typed parameter from an opaque one. An opaque field uses a read-only
`OpaqueValue` descriptor containing the codec id, version and an inert sealed value reference. Compatible
instances can adopt that exact value with a native host action only. API 4 offers no codec adoption
edit. A descriptor is never valid input to `tx.set`. Unknown codecs preserve the saved bytes on round trip and give
entries no decoder or setter. An editable menu advertises a `menu_items: Vec<MenuItem>` field with ordered
stable option keys and editable labels. The value is an option key. Reject removal of a still-used key unless the
draft supplies replacement values for all its uses.

| Role child kind | Fields |
|---|---|
| `motion.text` in `text` | `layout: TextLayout` (point or a box of width and height in local px, horizontal or vertical), `source: text::Fragment` (static or hold keys), `text_path: Option<TextPath>` (mask id, direction, start/end offsets in px, alignment), `character_depth: bool` (space mode required), ordered `animators` |
| `motion.text_animator` | Ordered `selectors`. Keyable `position: Delta` (2D or 3D px per character), `scale: Scale`, `opacity: Ratio`, `fill: Colour` |
| `motion.text_range`, `motion.text_variation`, `motion.text_expression` | Range has keyable `from: Ratio`, `to: Ratio`, `shift: Ratio` and `amount: Ratio`. Variation has keyable `amount: Ratio`, static `seed: u64`. Expression has keyable and expression-backed `amount: Ratio`. |
| `motion.optics` in `optics` | Keyable `aim: Point` (world px), `zoom: Length` (projection px), `aperture: Length` (optical mm), `focus: Length` (world px), `depth_of_field: bool` |
| `motion.light` in `light` | `kind: LightKind` (ambient, parallel, point or spot), keyable `intensity: Ratio`, `colour: Colour`, `cone: Angle`, `cone_softness: Ratio`, `falloff_start: Length`, `falloff_distance: Length` (world px), `shadow: bool`, `shadow_strength: Ratio`, `shadow_softness: Length` (world px) |
| `motion.material` in fixed `material` on supported space layers | `casts_shadow: bool`, `receives_shadow: bool`, `receives_light: bool`, keyable `diffuse: Ratio`, `specular: Ratio`, `roughness: Ratio` |
| `motion.extrusion` in fixed `geometry` on supported space shape or text layers | `bevel: BevelKind` (none, flat, round), keyable `bevel_depth: Length`, `depth: Length` and `hole_bevel_depth: Length` (local px) |

Use the styled fragment contract in §7.5 for text and character ranges. A text key holds the entire fragment,
including an explicit empty cue. Replacing the whole source requires its own write. Range styling
has the narrower patch surface below.
A camera initializer takes a world centre in px. A light initializer takes a world centre and offered light kind.
`active_camera(comp, instance, at)` returns the permitted `Option<LayerId>` at composition time. It is
`None` for the default view if no explicit camera contributes.

On `motion.layer`, read `has_sound: bool` and set `sound: bool`. Key `level: Vec<Gain>` in linear amplitude
ratio by the source's channel order. `audible(layer, instance, at)` checks source presence, mute, solo and the
layer span at composition time, before gain. `cx.media().samples` reads waveform data under §10. Use the same
sample clock and channel order when reducing peaks or creating amplitude keys.

#### Expressions

```rust
pub enum PropertyRef<T> {
    Existing(NodeId, Prop<T>),
    Created(DraftRef<T>),
}
pub struct DraftRef<T>(DraftSlot<NodeId>, Prop<T>);
impl<T> Made<T> {
    pub fn property<V: Field>(&self, key: Prop<V>) -> Result<DraftRef<V>>;
}
pub struct ExpressionPlan {
    pub source: String,
    pub bindings: Vec<Binding>,
    pub enabled: bool,
}
pub enum Binding {
    Input { name: Symbol, property: PropertyRef<Value>, instance: InstancePath, clock: ClockId, samples: Vec<Time>, sample: CurveSample },
    Selector { index: Symbol, count: Symbol, incoming: Symbol },
    ColourSample { name: Symbol, layer: Target, instance: InstancePath, offset: Time, region: Rect, alpha: AlphaMode },
    SpaceMap { name: Symbol, from: SpaceInput, to: SpaceInput, offset: Time },
    Function { name: Symbol, package: PackageId, entry: EntryId, version: Version },
}
pub enum CurveSample { Value { authored: bool }, Velocity, NearestKey }
pub struct Diagnostic {
    pub code: Symbol, pub message: Text, pub range: Option<Range<usize>>,
    pub binding: Option<Symbol>, pub time: Option<Time>, pub revision: Revision,
}
pub enum ExpressionStatus { NeverEvaluated, Ready, Unavailable, Failed }
pub struct Authored<T> {
    pub base: Source<T>, pub plan: Option<ExpressionPlan>, pub grammar: (Symbol, Version),
    pub status: ExpressionStatus, pub diagnostics: Vec<Diagnostic>,
    pub last_time: Option<Time>, pub revision: Revision, pub bake: Option<BakeId>,
}
pub struct Evaluation<T> {
    pub time: Time, pub value: ReadState<T>, pub baked: bool, pub diagnostics: Vec<Diagnostic>,
}
impl Read<'_> {
    pub fn expression<T: Field>(&self, property: PropertyRef<T>, instance: InstancePath) -> Result<Expression<T>>;
}
impl<T: Field> Expression<T> {
    pub fn authored(&self) -> Result<Authored<T>>;
    pub fn evaluated(&self, time: Time) -> Result<Evaluation<T>>;
    pub fn sample(&self, times: &[Time]) -> Result<Vec<Evaluation<T>>>;
}
impl Edit<'_, '_> {
    pub fn set_expression<T: Field>(&mut self, target: PropertyRef<T>, plan: ExpressionPlan) -> Result<()>;
    pub fn clear_expression<T: Field>(&mut self, target: PropertyRef<T>) -> Result<()>;
    pub fn enable_expression<T: Field>(&mut self, target: PropertyRef<T>, enabled: bool) -> Result<()>;
}
```

`PropertyRef<T>` pairs a typed property key with an admitted owner or a `DraftRef`. The latter selects a property
on a `Made` result from an earlier step, including a new controller, group or pin. Use `made.property(key)?`,
then `PropertyRef::Created`. An erased `PropertyRef<Value>` retains the actual type tag and resolves only through
a schema-checked conversion. Validate both ends after resolving the draft slots. Allow draft references as
targets and as inputs. Reject them in snapshot reads. The host persists typed links, including instance path, never
handles, ordinals or a string search for a layer name.

The expression reader pins an occurrence, including the root even for a top-level field. Supply
times in its root clock. Resolve each hop's source map and overrides at that time. For each input
start from the same root, map to the declared clock on its path, apply the signed offset there and
map forward to the field clock. Reject ambiguous inverse, wrong root or stale hop. A local binding
rooted at the plan's own composition inherits the current occurrence prefix. An explicit outer path
must match the current root. Do not guess a sibling or the first occurrence. Remap every copied hop
and field together according to `CopyOptions`. Include paths and override revisions in caches.
`expr.authored()?.bake` returns a newly admitted id of the saved bake record, including after reopen.
For a multi-field bake every participating field points to one record. Validate them all on restore.

`selected_properties` follows the captured property list order. Inspecting a saved plan does not rebind missing
targets. Keep their names and types with unresolved link diagnostics. Withhold an out-of-scope binding and
refuse to round-trip an incomplete plan. The authored base must be static or animated.

Check `PropSpec::expression` for eligibility before creating a plan. Read the project grammar and each saved
plan's grammar version separately. A plan with inactive text, a failed evaluation and a current sample have
distinct states. Saved links resolve again through stable keys after rename or reorder. Copy remapping below
decides which copied links use new keys.

`source` is UTF-8 in the host expression grammar whose id and version the slot publishes and the host saves.
Only a text expression selector's amount accepts `Binding::Selector`. Supply a zero-based index,
count of units in logical order for the offered segmentation and the preceding selector's ratio at
this unit (one at the head). Publish segmentation and combination mode in the schema. For the
multiply profile fold amounts left to right starting at one, passing the running product as incoming.
No calls for empty text. An ordinary scalar read cannot choose a unit and must refuse this evaluation.

Each unique binding supplies a named argument or pure `expr.function` with a checked signature. Each sample is a
signed offset from evaluation time in the named clock. Zero requests the current value. Resolve through the
declared time map. Reject unknown names, type or unit mismatches, out-of-scope dependencies, dynamic lookups,
undeclared times, cycles and work beyond the host budget. An authored input reads the underlying static value or
curve. It can therefore read the target's own pose keys. An evaluated self-edge is a cycle. The host gathers the
inputs. A function receives values only and cannot query the document. Validate even a disabled plan.

The grammar profile publishes named operations for inspecting the admitted samples and path values. An input
binding can request value, velocity (value units/s on the authored segment, unavailable at a discontinuity), or
nearest key (its time and typed value, earlier key wins a tie). Each request uses the declared offsets and the
same authority as a corresponding session read. A colour-sample binding names the layer, instance, time
offset, half-open local-pixel rectangle and alpha mode. The host supplies a tagged average colour and alpha
from that region under `media.read`. Charge the render and reduction. It cannot sample the consuming output.
Each `SpaceInput` names a layer, instance and space role. A `SpaceMap` binding supplies the admitted map at
the declared composition offset. Use `map_point(map, point)` and `map_direction(map, delta)` in the grammar.
They follow the same affine and projection rules as the session calls.
The profile's `path_parts(path)` returns ordered anchors and relative handles. Its `path_sample(path, contour,
fraction)` gives a point and unit tangent by normalized arc length. Its `path_build(space, contours)` checks
closure and coordinates and returns a `ContourValue`. A zero-length contour has no tangent. Keep value
type and topology explicit. A missing snapshot capability fails binding.

| Read or edit | Contract |
|---|---|
| `expr.authored()` | Return the static base or curve, optional saved plan, grammar id and version, last sample time, revision, status (never evaluated, ready, unavailable or failed) and diagnostics without executing it. Source ranges are half-open UTF-8 byte offsets. Use `keys` or `evaluate` for underlying samples. |
| `expr.evaluated(time)` | Evaluate at the pinned revision, or return the underlying sample when absent or disabled. Report the requested time, value state, fallback flag and diagnostics. |
| `expr.sample(times)` | One host call for the batch, same semantics and revision as individual evaluations. Preserve order and repeated times. Keep failures beside their samples. Reject an inadmissible request as a whole. Split oversized requests by bytes. |
| Set, clear, enable | Replace the plan, remove just the plan, or change only its enabled bit. Preserve the base and keys. Enabling an absent plan fails. Invalidate downstream evaluations and publish diagnostics with the new revision. |

If a bound function's package is missing, keep the plan and return the last baked value with `baked` set and a
missing-function diagnostic. Without a bake return `Missing` with that diagnostic. Never substitute zero, relink by
name or run a disabled package. Opening shows saved results. Re-evaluation waits for an admitted demand. A bake
command checks every sample for diagnostics and fallback, then writes keys and disables the expression together.
Keep the original keys and enabled state in a private fragment beside the property. In a Job, pin the original
input for the whole sampling run. Do not let output from an earlier unit become input to a later one.
Use the bake and restore bindings in §8 for the stored provenance and a checked restore.

For example, the following part of a rig command targets a new layer before it has a live id. The host checks the
typed `turn` key on the new layer's transform. `bindings` supplies the declared controller inputs to `source`.

```rust
let bone = tx.motion()?.layer(comp, LayerInit::null("Bone"))?;
let transform = tx.child(bone.into(), transform_slot, transform_kind)?;
let target = PropertyRef::Created(transform.property(turn)?);
let mut motion = tx.motion()?;
motion.set_expression(target, ExpressionPlan { source, bindings, enabled: true })?;
```

#### Fragments and copies

```rust
impl<E: Entry> Tx<'_, E> {
    pub fn apply_fragment(&mut self, fragment: FragmentRef, remap: FragmentRemap) -> Result<()>;
    pub fn duplicate_tree(&mut self, roots: &[NodeId], mode: CopyMode) -> Result<IdMap>;
    pub fn relink(&mut self, asset: AssetId, input: &FileRef, expected: Digest) -> Result<()>;
}
```

`tx.apply_fragment(fragment, remap)` takes a stored, versioned animation fragment and a typed map from its local
layer, control, property, media and external input slots to existing or earlier draft targets. Capture the ordered
effects, shape groups, keys, markers, expressions, exposed controls and protected spans as data in an `asset.template`
or document fragment. For each destination layer specify insertion order, destination span, offset or fit and key
collision mode. Fit scales only unprotected intervals and adjusts ease speeds. Reject a span shorter than the fixed
parts. Resolve all slots, clocks, units, asset digests and dependency edges before applying. Keep native edits and
links editable on reopen. A missing mandatory mapping or incompatible property rejects the whole fragment. §8 defines
how an entry captures a reusable fragment from explicit selected properties and an owner span.

`tx.duplicate_tree(roots, CopyMode)` returns an `IdMap` from source identities to typed draft results. All
modes include owned children. `CopyMode::Local` keeps outside source links. `CopyMode::Linked` keeps the app's
linked-item relation where available. `CopyMode::Deep(CopyOptions)` takes booleans `nested` and `footage`,
optional `depth` counted in traversed reference edges, `outside` (keep or reject) and `expressions`
(rewrite or keep). Allocate destinations once per distinct source, then rebuild in dependency order.
Place the top-level copies after their originals in the owning slot. Keep selected roots in their source order.
Rewrite parents, mattes, controls and pin attachments through the same map. `CopyMode` also selects whether a
copied plan follows the map or retains its original admitted input bindings. Reject cycles,
ambiguous name-only references and blocked destinations. Never redirect the originals. `tx.relink` (§10) replaces
a source across its checked uses without copying the tree.

A composition owns one `motion.template` in its fixed `template` slot. It has `common.name` and
`instructions: String`. Ordered `controls` contain `motion.template_group` (with the same child slot) and
`motion.template_control`. Each published control has a stable id, `common.name`, read-only
`origin: ControlOrigin` (field reference or replaceable media layer), typed `default` plus its bounds,
and `font_choices: Vec<FontId>` where the control accepts fonts. `expose` publishes a value field with
`TemplateSlot` carrying name, destination group and position. The stage check validates its type and range.
For a read before insertion, use `doc.motion()?.can_expose(comp, origin)`. Check existence, scope, type,
changeability and composition ownership. Media publishing additionally requires a replaceable source.
Use `app.effectcraft.template.publish-media` in §8 for those sources.

Create a linked override for each (nested layer, control) pair when either side is created, including
publication after instancing. Preserve identity on reorder. A read-only `linked: bool` distinguishes
inheritance from an authored local source. A linked read resolves the master's effective value on the
instance clock. The first write detaches only that pair with the supplied source. First key or plan
edits copy the complete inherited source before patching, remapping identities or refusing if ambiguous.
Use the override and master origin owner's `Node::revision()` as instance and master preconditions in §8.
Check the control schema and all dependent paths again at commit. Restore drops the detached source.
Promotion copies its complete typed source to the master, including keys and expression links in master
space, then relinks the sender. Other linked uses follow, other detached uses stay unchanged. Reject
unrepresentable time or binding conversion, locked dependencies and incomplete review.

Each nested layer owns ordered `overrides` of kind `motion.override`. Each has `origin: ControlOrigin` and
`control: NodeId` (read-only links to master property or source layer and its published control), plus
`value`, typed from that control's schema. The media case is an optional admitted media or composition link.
`doc.motion()?.can_override(override_id, value)` checks type, dimensions, layout and source graph cycles at
the snapshot. Set `value` on the override alone. Clear or promote it through §8. Promotion changes the
master and revalidates all dependent instances. Preview and review its expanded diff before changing any.

#### Render queue

`doc.motion()?.queue()` pages immutable rows under document read scope. A row binds queue id, submitting revision,
composition snapshot, span, settings revision, enabled bit, ordered outputs, status, elapsed running time and
progress. A new read observes a new queue snapshot. It cannot acquire a destination grant.
Persist row and output identity through settings edits, undo and reopen. Reissue live handles on reopen.
The authorized run projection provides comparable stamps across calls. A stamp cannot act as a file handle.

Use the [SDK render types](sdk.md#710-the-render-queue) for enqueue, run notices and
queue file results. Only the publisher can read [file receipts](sdk.md#file-outcomes).
A queue read or event subscription cannot widen that projection.

| Queue projection | Fields and order |
|---|---|
| Row | `QueueId`, `QueueVersion`, composition id, pinned revision, half-open composition-clock range, render preset id, render settings, frame skip count, enabled, status, elapsed `Duration`, progress ratio and optional `RenderStamp`. Order by insertion. |
| Output | Stable `OutputId` under its row, preset id or bound exporter and typed settings, destination label, safe relative name where permitted, post action, status and optional scoped file outcomes. Order by list position. |
| `RenderStamp` | Row id, run id, frozen queue version and composition revision, optional opaque batch row token supplied by the entry. Emit it on every run event and queue result. Match files by stamp, output id and opaque file id. |

Status is waiting, missing destination, running, paused, stopped, failed or complete. Missing destination means
the broker cannot resolve a required target. Elapsed time is cumulative running time, excluding pauses.
Frame skip is the number of frames omitted between emitted frames, starting at the first frame in range.
A render preset governs frame production. An output preset governs encoding or file layout. The registry
publishes their separate ids, revisions and settings schemas, including units, defaults and editable fields.

Use §8 queue commands to stage changes to rows without an active run by id and expected queue version.
Read snapshots stay immutable (D72). The command creates a new row version and never changes a running snapshot.
Wait for a paused run to finish or stop before editing that row. Preserve every prior run and its scoped file outcomes.
Use one typed settings patch and one ordered output patch. Match existing outputs by id and issue new ids
for inserts. Check render and output presets separately. Reject unsupported fields, stale versions, invalid
skip counts or unapproved post actions. A completed run stays immutable. Append reconciliation evidence separately and project it on a fresh read. A copy makes fresh row and output ids,
keeps the pinned composition and requires independent destination bindings.

`tx.enqueue(RenderRequest)` stages a queue intent against the resulting composition. Validate its range,
render preset and first output (output preset or bound exporter with checked settings), relative name
and location grant. Check both preset classes and revisions before pinning their settings and the
resulting composition at commit. If either revision changed, return `Conflict`. Create exactly one
initial output and use `queue.patch` for subsequent changes where offered.
A failed draft creates no row. A successful enqueue leaves a waiting row. Start with `queue.start`. The host
confirms or uses the exact reviewed `batch@1` run. Recheck grants before start and publication.
A later composition or preset edit cannot change the frozen run. Undo of a document
edit cannot recall published files. Deliver notices in run order. Keep the stamped terminal summary
even for a stopped or failed run with zero files. A retry allocates a fresh run id.
`doc.motion()?.runs()?` pages frozen run records with separately paged file outcomes under queue
read even after row removal. Filter [events separately](permissions.md#who-can-observe-a-result)
to this submitter and declared readers. Compare stamps across reopen without granting access to
destinations. Reconcile by stamp after reconnect. Pause and resume keep that stamp.
Stop cancels unfinished work. Preserve confirmed deliveries in the run history.
Neither action lets the entry control a worker directly.

An exporter may take `Streams` with picture and sound in presentation order, or return `MuxPlan` with encoded
packets for the host container writer. Preserve stream ids, clocks and timestamps from import. `sound@1` supplies
a pixel plan with `sound.sound(g, source, window)`. Queue access grants no stream reads or worker control.

#### Motion coverage

The first six rows cover T-15. The fourteen T-16 rows include Joysticks and Flow from those six and the twelve
remaining rows. See [the needs research](needs/GAPS.md). These are design checks.

| Case | Route and boundary |
|---|---|
| Duik | Create controllers and bones, bind new targets, solve with a pure function and sample to bake. |
| Joysticks 'n Sliders | Bind existing properties to one controller and their own authored poses. Store extremes for unbind. |
| Ray Dynamic Color | A typed colour input drives each property after the panel closes. |
| Expressionist | Load source and diagnostics in selection order, invert each enabled flag, replace or clear. No script execution. |
| Limb controllers | Bind keyed endpoints and pin positions to draft controls. |
| Flow | Convert normalised handles per segment or install an expression. |
| RubberHose | Drive grouped stroke paths and pins, bake path keys and restore the stored live rig. |
| Limber | Bind a tapered shape and native deformation pins to the same endpoints. |
| Explode Shape Layers | Split or merge ordered groups with their transforms, gradients and trim scope. Refuse inseparable operators. |
| Bodymovin | Export supported shape, text and key records, sample unsupported expressions or report loss. No upload. |
| Subtitles | Write held styled text and blank keys, or cue layers and markers. Read them back by span. |
| EaseCopy | Copy sides with velocity conversion and preserve unrelated fields. |
| Rift | Offset marker times, keys, starts and layer endpoints independently. Reject final collisions. |
| Motion | Apply local linked rigs and stagger or align layers. Downloading tools is outside the core. |
| TypeMonkey | Sequence native word layers from marker pages with list writes. |
| Animation Composer | Fit a stored multi-effect fragment across existing layers with separate remaps. |
| AEJuice | Browse installed assets, remap and fit local packs. Online acquisition stays unavailable. |
| Template authoring | Export a selected fragment with grouped editable slots and protected spans. A consumer needs compatible offers. |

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
    pub fn extract(&mut self, sequence: SequenceId, targets: &[TrackId], spans: &[Span]) -> Result<()>;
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

**FilmCraft extraction (D132).** `timeline.extract` is a single list edit on one sequence, available
as a reviewed §6 fix or staged edit. Supply distinct target tracks and positive, frame-aligned spans
in the original sequence clock. Reject an empty list, mismatched clock or out-of-range member by
index. Normalize touching and overlapping intervals after snapping. Never transform later arguments
through the earlier edits. Remove intersections on targets and their affected linked members, then
close each gap once, including on synced caption lanes. Sync-only tracks can shift following material
but cannot lose content implicitly. If an item there straddles a cut or intersects removed time, require
explicit inclusion or refuse. Follow links to closure, reject inconsistent deltas, locked or unauthorized
effects, protected spans and collisions. Leave independent tracks and absolute markers untouched.
Apply from right to left and validate the resulting adjacencies and all transition support before review.
Show the expanded diff including split identities, moved cues and removed transitions. A transition
removal needs specific acceptance. A stale diff or over-budget result publishes nothing. Use §5's
commit result to resolve new ids. A property list write cannot substitute for this operation.

`timeline.retime` replaces the map over an unchanged destination span. Require a supported solution
for every affected stream or refuse. Duration or pitch changes use a separately offered host edit.
A raster `time_map` changes only requested pictures ([compute §2](compute.md#time-dependencies)).
A source projection keeps occurrence, stream, exact request and contributing timestamps distinct.
Never infer source identity from rounded display ticks, a transcript gap or the first inverse match.

**AniCraft exposures.** Offer the [typed app operations](apps/anicraft.md#exposure-edits) through §8
for holds and graphic playback. Their owner is a scene or symbol timeline, their coordinates are whole
local frames. They have no media handles or A/V ripple capability. Negotiate property expressions
separately from sampled easing. A rendered pose supplies no editable property or implicit definition grant.

FilmCraft keeps clips editable while their media is pending. A trim or move can use committed spans, time maps and
source metadata. An edit that needs unavailable evidence, such as an unverified source handle for a transition,
waits for a new invocation with ready data or returns `Pending` without changing the document. The source sample
read reports its actual state. A pending decode cannot masquerade as an empty clip.

For layer spans expose start, in, out and source offset independently. Slip changes source offset while preserving
the timeline interval. Precompose by remapping children and preserving local times. Markers use §7.1.
Templates can protect intro and outro spans from stretching. Transition progress at time `t` is
`(t − start) / duration` on a positive half-open interval. It starts at zero and never reaches one inside the span.
Check the end point separately. A missing side is valid only for a declared empty side. Never freeze a frame to
fill a gap. Interlaced sources return woven rows with field order and field times intact.

### 7.3 Image

PhotoCraft supplies layers, smart content and filters. Other hosts offer subsets for image fills, masks, texture
channels or developed versions. Keep smart content, layer, mask and channel ids distinct across reorders. Metadata
includes extent, origin, precision, mode, profile, blend, visibility, opacity, channel role and mask transform.
Pixel access is a separate operation (§10).

```rust
impl Read<'_> {
    pub fn layers(&self, image: ImageId) -> Result<Page<ImageLayer>>;
    pub fn masks(&self, layer: ImageLayerId) -> Result<Page<Mask>>;
    pub fn channels(&self, image: ImageId) -> Result<Page<Channel>>;
    pub fn selection(&self, image: ImageId) -> Result<ReadState<SelectionCoverage>>;
}
impl Edit<'_, '_> {
    pub fn new_layer(&mut self, spec: LayerSpec) -> Result<Made<ImageLayerId>>;
    pub fn write_region(&mut self, target: PixelTarget, region: Rect, staged: &RasterSource) -> Result<()>;
    pub fn new_adjustment(&mut self, spec: AdjustmentSpec) -> Result<Made<ImageLayerId>>;
    pub fn insert_smart_filter(&mut self, layer: ImageLayerId, placement: PlacementInit) -> Result<Made<FilterId>>;
    pub fn replace_selection(&mut self, coverage: &RasterSource, mode: SelectionMode) -> Result<()>;
    pub fn write_mask(&mut self, target: MaskTarget, coverage: &RasterSource) -> Result<()>;
    pub fn new_channel(&mut self, spec: ChannelSpec) -> Result<Made<ChannelId>>;
    pub fn replace_contents(&mut self, target: ContentTarget, source: &RasterSource) -> Result<()>;
}
```

| Target | Inputs and invariants |
|---|---|
| Pixel layer | `LayerSpec` includes place, name, blend, opacity and a `RasterSource` reference. `write_region` replaces the exact rectangle on a captured `PixelTarget`. Never write a read halo. |
| Selection | Return epoch, bounds, feather state and admitted coverage. `Empty` means no active selection. An active zero plane is distinct. For old strength a and incoming b, replace with b, add with max(a,b), subtract with max(0,a−b), intersect with min(a,b). Require an active plane for combinations. `clear_selection(image, epoch)` restores absence. Recheck the epoch even for no selection. |
| Mask | Identify layer or filter and existing mask or empty slot. Attach or replace a native coverage plane under mask scope, keeping density, link, feather and transform. Vector masks need a distinct path edit offer. |
| Channel | `ChannelSpec` identifies image, name, alpha or spot role, display colour, opacity, spot ink and solidity where applicable, and a plane by `RasterSource` reference. |
| Adjustment | Specify owner, insertion point and typed curves, hue/saturation, gradient map, colour lookup or levels with channel ranges. A smart filter needs smart content or explicit conversion in its placement request. |
| Replace Contents | Check every shared use, source generation and size conversion. Preserve outer transforms, masks and filters. Require a local copy to affect only one use of shared content. |

#### Image targets and planes

Generate the read and edit names in [SDK §7.7](sdk.md#77-family-calls) from these records. A place
has an image root or group and either the top edge or a sibling immediately below the new row.
Require the same parent. Accept a live id or an earlier `Made<ImageLayerId>` in this draft for
each layer reference. The empty root needs no fictitious active layer. Validate in draft order.
`group(layers)` returns a made group around contiguous siblings in stack order. Reject a split
clip chain. A mask target selects the layer or its whole filter stack, with an expected empty
slot or the exact existing mask id and revision. On creation use enabled, linked, density one,
zero feather and identity mapping. `set_mask(target, settings)` edits those four controls on
a pixel mask, with density in [0,1] and finite nonnegative feather in image pixels.
`remove_mask(target)` discards just that plane. Never apply it implicitly.

`doc.image()?.plane(key)?` returns a revision-bound render target under the image read operation.
Keys address stored layer or stack mask before settings, saved alpha by id interpreted as selection
strength, current selection with epoch, or a pixel layer before masks and effects. Return
`ReadState` even for a missing slot. Only `cx.pixels` or `cx.stats` may extract data, under
the matching media operation. Admit the exact plane separately. A composite read cannot reveal
hidden samples. For stored coverage use the native grid without trim, scale or display conversion.
Return its origin and map to image space. A channel read normalizes polarity once. Invert once
on storage when required. `PixelTarget` distinguishes layer, mask, saved channel and selection
by their actual ids or epoch. Require exact layout, region extent and native grid. Full masks,
alpha and selection use `Layout::Coverage32f` on the destination grid. Reject grey, RGBA,
out-of-range or nonfinite coverage. Cropped writes leave all other samples untouched.

For a selection-limited look, seal the captured selection plane and make an alpha channel.
`PlacementInit::bind_mask(name, channel)` accepts its earlier `Made<ChannelId>` or an existing
alpha id in the same image. Resolve the declared `Coverage::Mask` port on the exact effect
entry. Validate the grid and the entry's separate `media.read` grant before binding. Reject
a spot channel, duplicate port or dependency cycle. On `insert_smart_filter`, persist the
resolved channel reference and key by its identity and revision. Recheck access on demand.
A broken reference stays unresolved. Never substitute the current selection or multiply
the effect's own mask into the stack a second time.

`AdjustmentSpec` has place, name and one typed payload. Curves carry a composite or component
channel and normalized (input, output) pairs with strictly increasing inputs including zero and
one. Use piecewise linear interpolation. Levels carry channel, ordered input and output endpoints
and positive midpoint gamma. Hue/saturation carries a master shift in degrees and signed saturation
and lightness in [−1,1]. Gradient maps use ordered normalized stops and tagged colours. Lookup
takes an admitted LUT digest and strength in [0,1]. Refuse a missing channel, resource, unrepresentable
native curve or mismatched space. Round-trip the typed values. No extra adjustment writes by wildcard.

`contents(layer)` returns a `SmartContentId`, generation, intrinsic grid, placement transform
and storage. For `Linked` return the captured opaque source stamp and a state of `Current`,
`Stale`, `Missing` or `Unknown`. A cached rendition cannot establish freshness. Return
`Unknown` when the host cannot verify the source. `Embedded` has no external link.
`uses(content)` pages occurrences with full reference scope. `ContentTarget` binds
the layer, content, generation and either `DetachHere` or `AllUses` with the complete captured
use set. Check every affected parent, lock and dependency before adoption. Replacement consumes
a source already fitted to the intrinsic grid. Reject a linked or layered source for this flat
operation unless the user reviewed the loss and chose an embedded copy. Preserve the outer frame.
For embedded native sources see [private image work](#private-image-work).

Other typed edits are `set_layer_props(layer, props)`, `group(layers)` preserving order,
`resize(document, size, resample)` under geometry scope and `set_frame(frame, layer_visibility)`. Stage copy-on-write
tiles. Layer patches accept optional name, visibility, offered blend mode, overall and fill
opacity in [0,1] and independent movement, pixel and transparency locks. Reject unlocking
as a side effect of another edit. A frame edit names a captured frame id, revision and unique
layer-id/visibility pairs. Resize takes positive integer pixel dimensions and a declared sampler
(nearest or linear on premultiplied colour). Map pixel centres, transform layer origins, paths
and masks together and refuse unsupported planes. Check dimensions, locks, alpha, non-colour planes, scratch and undo space before adoption. Reject unsupported
conversions. A selection edit gives no mask access. A new-document destination follows §11.

Processors can declare `Coverage::{Selection, Mask}`, `input::Source::PreEffect` for the layer before its stack, or an
`IdMatte` parameter. Key caches by selection epoch, mask revision, transforms and pick identity where used.
Under `raw@1`, `mosaic16` carries sensor pattern, levels and matrices at an offered point. A raw decoder is an
`io.codec`. Original file bytes require a separate file grant.

### 7.4 Vector

VectorCraft maps paths, groups and appearance stacks. FigCraft maps shapes and frame children. EffectCraft can expose
shape paths. StencilCraft is a study target for planar contours. `path` owns ordered contours, winding rule, local
transform, fills and strokes. Each contour has closure, stable segment identities where offered and a checked geometry
buffer.

```rust
impl Read<'_> {
    pub fn selected_parts(&self) -> Result<Page<SelectedPart>>;
    pub fn stroke(&self, path: PathId, row: StrokeRowId) -> Result<Stroke>;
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
```

For example, `let result = tx.vector()?.combine(&[a, b], Boolean::Union, tolerance)?;`
returns the new sibling in the current draft.

Preserve moves, lines, quadratic and cubic curves, arcs and closure. Approximation needs a declared tolerance in the
working space. `combine` creates a sibling and preserves inputs. The host checks fill rules, common owner,
self-intersections, mirrored winding and empty results.

Use the f64 path layout for ordered cubic contours with in and out handles, anchor kind, closure, fill rule,
document space and topology revision. Keep exact non-cubic inputs in `curves64` (§7.11) until explicit conversion.
Charge `vector.segments` (1,000,000 output segments by default, declarable to 16,000,000) once per instanced source.
`Hit { part }` distinguishes `Part::{Anchor, HandleIn, HandleOut, Segment(t)}`. Recheck topology at acceptance.

**Optional part and width operations (D137).** In the captured selection epoch return explicit
whole paths, anchors or segments in path order. A part includes path generation, topology revision,
contour, kind and ordinal. Reject incomplete projections for unique-pick operations. Never turn a
segment into two anchor picks. `SelectionDomain::VectorParts` uses `SelectionTarget::VectorPart`
for the same addresses. Change parent and part selection atomically under §9. Preserve independent
tool hit results for handles. A host without this domain cannot claim direct selection from hits.

A profiled `Stroke` carries its path, geometry and appearance revisions, row key, positive base
width in document units and ordered normalized arc-length stations. Each has finite nonnegative
left and right factors multiplying half the base width. Represent a discontinuity by separate
incoming and outgoing pairs at one station. Offer the interpolation model explicitly and reject
unrepresentable values. `PathInit` may carry the equivalent initial stroke without prior identities.
Stage geometry and adjusted profile against the same base. Check the final pair together.
See the [VectorCraft binding](apps/vectorcraft.md#direct-selection-and-width).

**Appearance inputs (D111, D124).** The path input follows stack order. The optional raster point
always precedes the bound element's entire effects stack. Resolve the admitted fill, stroke, image crop,
local clips and transform in isolation over transparent black. Exclude neighbouring art, hidden source
pixels, backdrop, overlays and proof plates. If isolation is impossible, refuse the point. Rasterize at
the declared scale on the document grid. Round the transformed bounds outward, with pixel centres at
`(origin + index + 0.5) / scale` per axis. Clip to the authorized footprint before filtering.
A placed image can supply its outline and these pixels without granting access to its file.

Bind source revision, content and linked-image stamps, time, bounds, clip, transform, scale, colour
conversion and layout to the path revision and placement key. Check before reuse, Expand and final output.
Keep input and output within [call and span limits](limits.md). No recursive render, implicit rescale
or session read. A session that needs evaluated artwork uses [SDK §7.9](sdk.md#79-pixels-in-session-code)
under `media.read`. A host-only preview grants neither route.

A generated grid exposes native children by stable slot and child id. Use common edits on those children. Preserve
overrides by slot on regeneration or report a conflict for a removed edited slot. Share admitted paint, role and
token links through typed document references across entries. `cx.fonts()` resolves matches, metrics and glyph
outlines. `asset.font` registers fonts for this session. Plugins lay out maths from these facts.

`FamilyPlan::Placement(vector::Placement)` carries stock and part revisions, sheet units, tolerance, ordered part
copies with sheet ids and transforms, and explicit unplaced quantities. Retain both identities on a shared edge.
Validate quantities, margins, grain, rotations, hole nesting, mirroring and exact contour clearance. Preview and
commit the same transforms. A changed part, sheet or allowance invalidates the plan. See §7.10.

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
    pub fn layout(&self, owner: NodeId, at: Time) -> Result<TextLayoutRead>;
    pub fn windows(&self, range: TextRange, context: ContextSize) -> Result<Page<TextWindow>>;
    pub fn runs(&self, range: TextRange) -> Result<Page<Run>>;
    pub fn anchor(&self, range: TextRange, bias: BiasPair) -> Result<TextAnchor>;
    pub fn resolve(&self, anchor: TextAnchor) -> Result<TextRange>;
    pub fn comments(&self, range: TextRange) -> Result<Page<Comment>>;
    pub fn changes(&self, range: TextRange) -> Result<Page<TrackedChange>>;
    pub fn tracking(&self, range: TextRange) -> Result<TrackingPolicy>;
    pub fn fields(&self, range: TextRange) -> Result<Page<FieldInfo>>;
}
impl Edit<'_, '_> {
    pub fn replace(&mut self, anchor: TextAnchor, insert: Fragment) -> Result<()>;
    pub fn rewrite(&mut self, anchor: TextAnchor, pieces: &[RewritePiece]) -> Result<()>;
    pub fn style(&mut self, anchor: TextAnchor, patch: StylePatch) -> Result<()>;
    pub fn comment(&mut self, anchor: TextAnchor, body: String) -> Result<Made<CommentId>>;
    pub fn resolve_comment(&mut self, id: CommentId) -> Result<()>;
    pub fn review(&mut self, changes: &[ChangeId], choice: ReviewChoice) -> Result<()>;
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
grants no context past its boundary. Carry two positive boundary flags in the checked
window and its evidence. Set each only for a real paragraph endpoint visible under the
projection. At a cut, hidden gap or unknown endpoint clear that flag without distinguishing
the cause. A line or frame break supplies neither flag. Do not inspect a neighboring character
for a guest. When a grant excludes paragraph structure, clear both flags. Include boundary
roles in the projection digest and recheck them on acceptance.

An anchor keeps biased endpoints in the host's edit map plus source, context, style, language and protection evidence.
Mapping is optional. The first WordCraft offer requires the exact revision. Where an edit map is
offered, inward bias leaves an insertion at the start before the range and one at the end after
it. Map only through unrelated edits and unambiguous splits or joins allowed by that host.
A deletion of an endpoint, edit inside evidence, ambiguous mapping, new barrier or
exhausted change log expires it. A caret takes one explicit bias. Revalidate all dependencies after mapping. Mapping a
location alone never approves a fix. Collaboration uses the app's position transform.

Plain replacement inherits native insertion formatting. A rich fragment names validated styles and references. Patch only
specified fields. The app enforces tracking, reviewer identity and roles. Review actions require explicit rights and
live change ids. Field updates go through typed sources, never executable text or flattened display runs. Recompose
affected stories and verify references before publication. A plugin cannot see IME preedit. Defer checks for composing
ranges until native commit, invalidate on cancellation and reject intersecting edits as `Busy`. End the typing group
before acceptance. Never consume a pending IME undo join.

`text::Fragment` contains UTF-8 text, ordered paragraphs and styled runs by half-open byte range at legal
caret boundaries. Runs hold the requested `FontId`, size in typographic points, tracking and pair kerning in
em, tagged fill and stroke colours, and stroke width in points. Paragraph fields include start, centre, end
or justified alignment and explicit leading in points or automatic leading. Preserve runs and paragraphs in
`Node::get`, `tx.set` and hold keys on `motion.text.source`. The host resolves the displayed fonts; a read
retains the requested id even if the displayed face differs. For range edits use the range's snapshot anchor
and `tx.text()?.style(anchor, patch)`. The [SDK patch](sdk.md#77-family-calls) applies only to face,
size, fill and tracking, for both edits and proposals. Preserve every omitted field on each run,
including pair kerning and stroke. Return mixed attributes as separate runs. Paragraph alignment
and leading have no range setters. A named native style or a whole fragment cannot substitute
for those fields in a patch.

`doc.text()?.layout(owner, at)` gives `TextLayoutRead` with layout revision, committed box and overflow flag,
overset range when admitted, and `lines: Page<ComposedLine>` in reading order. A line has a half-open text range
and baseline endpoints in owner-local coordinates. Motion uses local px. Read at composition time and check
the layout revision before using a result to make edits. `cx.fonts()` pages installed faces and resolves a
saved `FontId` as exact, missing or substituted with the actual face id. Use `installed()` to browse and
`resolve_id(id)` for a specific face. The descriptor includes family and style names and an id per face.
Equal names do not imply equal faces. Local resolution cannot download a font.

#### Preserving mixed formatting

For a spelling correction, **keep the unchanged runs**. An SDK
[rewrite](sdk.md#77-family-calls) partitions one nonempty anchored range into ordered
nonempty source slices. Every slice is anchored in the same admitted paragraph and
projection. Require complete, exactly-once coverage, without overlaps or gaps.
Validate the host's legal caret map on both the source and the resulting text, including
joins with unchanged neighbors. Preserve original UTF-8 bytes without normalization.

| Piece | Host action |
|---|---|
| `Keep(slice)` | Retain exact text, native runs, character styles, overrides, language and direction. Even a grapheme spanning runs can be kept whole. |
| `Replace(slice, value)` | Require nonempty inline text and a single native formatting source throughout the slice. Use that source for every new grapheme. A visually identical mixture of direct and inherited formatting is still mixed. |
| `Delete(slice)` | Remove only the named slice. Give no adjacent run the formatting of the removed text. |

An insertion within one style can replace a whole grapheme with that grapheme plus
the addition. Use an explicit caret with native affinity for a standalone insertion.
No invented correspondence by longest match or proportional offsets. For mixed styles
supply smaller pieces or request a separate rich edit with explicit styling. Reject
barriers including embedded objects, fields, paragraph breaks, changed link boundaries,
unsupported foreign markup and intersecting pending revisions. A local edit wholly
within a linked occurrence retains membership and the old accepted source value.
A plain fix cannot silently flatten several styles. Require a rewrite for nonempty
mixed-style substitution. A deletion needs no inferred style.

Validate the full list and resulting native spans before changing any. A rewrite counts
as one list edit with every byte charged. For a batch, map all slices against the same
base. Apply from the end of each story backwards on a detached candidate, checking the
final joins, style changes, reference graph and layout again. Conflicting edits at the
same insertion boundary fail together. Drop no protected match from a reviewed batch.

#### Deciding tracked changes

`changes(range)` returns admitted occurrences with opaque revision-bound `ChangeId`,
kind, projected extent, admitted group membership and only separately admitted author or deleted
content. A change spanning several runs has one identity. The host retains the full
relationship graph privately. A partial projection cannot reveal the other endpoint
of a move. `tracking(range)` reports the current effective recording policy, lock and
whether the current principal may decide changes here. It cannot change the policy.

A command can stage **one** list of change IDs and one choice, Accept or Reject, for
trusted review. Refuse duplicate, stale or contradictory targets. Require the list to
cover every member of coupled changes, including both ends of a move, and authority
over their full effects. No expansion by selection, visibility filter, user name or
shared revision index. Recheck role, tracking lock, document and review generations,
structure, references and exact diff. Only the reviewed host action can commit the
isolated draft after the command returns. Discard it on refusal or revocation.
Do not toggle tracking. Keep existing attribution and unrelated
changes. Retire all old IDs on decision, undo, redo or reopen.

A suggestion can add new tracked insertions and deletions under the native author.
It cannot resolve an existing change. Dismissing it records no revision decision.

#### Placeholders, computed labels and fields

A placeholder is an editable `TextRange` tracked by the host through its biased endpoints and stable range key.
Maintain it through ordinary edits inside it. This does not preserve an old evidence anchor. Removal, an ambiguous
split or a crossed protection boundary requires resolution. Expose linked ranges and internal destinations with
runs. `TextWindow` also gives computed list labels and folios with the owning paragraph or page and layout revision.
They occupy no editable bytes. Change their numbering or page source through a native edit.
A filtered destination lookup cannot distinguish an absent reference target from
a withheld one. Only the host can certify [whole-document coverage](apps/wordcraft.md)
for a negative finding.

```rust
pub enum DataLink {
    File { location: Option<String>, item: SourceKey, range: SourceRange, digest: Digest },
    Sibling { document: SourceKey, range: SourceRange, revision: SourceVersion },
}
impl<E: Entry> Tx<'_, E> {
    pub fn link_range(&mut self, range: TextRange, link: DataLink) -> Result<()>;
}
```

`SourceKey` is a host-issued saved reference with no path or authority. `SourceRange` names a source interval,
table region or field. Store the expected schema, last value and source version. Charts and linked frames use
the same descriptor. On Refresh, the user selects or confirms the file. Only a saved `Location` resolved by
`cx.location(name)` permits unattended reads after the user starts the run. The host alone refreshes sibling links
under both documents' policies. Never retain a transfer token. A connector pulls data only. Reject schema drift
or cycles. Keep the last value visibly stale on a missing source. Review conflicts with local edits before
replacing content. Apply accepted updates through native history.

#### Keyed range refresh

Under D138, a field `SourceRange` contains typed row and column keys from one sealed host
snapshot. Reject absent, duplicate or type-changing keys across the complete pull, including
page seams. Never re-resolve a row by its ordinal, display text or field label. The host issues
a fresh `LinkId` per occurrence. Preserve story, directed boundary association, link, schema,
last accepted value and style evidence as [native data](persistence.md#saved-data-links).
Editing text expires an old proposal but keeps unambiguous range membership. Never search for
a replacement occurrence after deletion.

For a file update use the [SDK refresh calls](sdk.md#77-family-calls) on a single source
snapshot. Compare exact typed values against the last accepted source value, independently
per occurrence. Use this ordered rule even for an empty string.

| Condition | Proposed content | Base after acceptance |
|---|---|---|
| Source unchanged | Keep local changes | Same value |
| Local unchanged | Apply incoming value | Incoming |
| Same edit on both sides | Keep one copy | Incoming |
| Different edits on both sides | Require an explicit choice of local or incoming for that occurrence | Incoming, retaining a chosen local difference |

Carry a style override only across unique grapheme correspondence. A missing key, ambiguous
style map, protection conflict, changed field type, broken anchor or invalid resource leaves the
previous occurrence intact and marked unresolved. A refused batch advances no bases. Recompose
on a detached draft and present the text, style, wrap, page and overset diff. Recheck source
version, grants, destination generation, occurrence, font and layout dependencies before one
commit. Commit content, source version, accepted bases and link state together. Undo all of
them together. Do not run the connector on undo, reopen or sibling refresh.

A [WordCraft recipient slot](apps/wordcraft.md#one-letter-per-record) identifies a
typed column in an approved schema. Only a selected record supplies its row. Never
reuse a row-specific `DataLink` as a template slot, or refresh generated letters
when a source changes. File snapshots and sibling links retain their separate grants.

Foreign citation and equation fields stay inert and atomic. A deliberate conversion reads the admitted payload,
maps supported citation keys or equation structure to a native field and previews omissions. Replace the entire
field on acceptance. Preserve the original for round trip or refuse lossy conversion without review. Undo restores
the original. Unlinking to formatted text is a separate choice.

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
    pub fn active_cell(&self) -> Result<Option<Cell>>;
    pub fn range(&self, sheet: SheetId, rows: core::ops::Range<u32>, columns: core::ops::Range<u32>) -> Result<CellRange>;
    pub fn dependencies(&self, cell: Cell, direction: EdgeDirection) -> Result<Page<CellRange>>;
    pub fn spill(&self, cell: Cell) -> Result<Option<CellRange>>;
}
impl Edit<'_, '_> {
    pub fn fill(&mut self, range: CellRange, input: Input, direction: Direction) -> Result<()>;
    pub fn format(&mut self, range: CellRange, patch: CellFormat) -> Result<()>;
    pub fn insert_rows(&mut self, before: RowId, count: NonZeroU32) -> Result<()>;
    pub fn recalculate(&mut self, range: CellRange) -> Result<()>;
    pub fn create_sheet(&mut self, book: WorkbookId, name: String, place: Place) -> Result<Made<SheetId>>;
    pub fn rename_sheet(&mut self, sheet: SheetId, name: String) -> Result<()>;
    pub fn reorder_sheet(&mut self, sheet: SheetId, place: Place) -> Result<()>;
}
impl<E: Entry> Tx<'_, E> {
    pub fn rows_write(&mut self, rows: &[RowWrite]) -> Result<()>;
    pub fn move_rows(&mut self, rows: &[RowId], before: RowId) -> Result<()>;
}
```

**Document tables (D138).** Negotiate the `document-rows@1` operation subset separately from
sheet operations. `table.rows(table_id)` pages persistent row keys, ordered cell story references,
metrics, section and structure revision for the granted table. A row key includes its table
and generation. Use the existing `tx.move_rows` list on one captured table and one stationary
target. Remove all distinct moving keys, locate the retained destination, then insert the list
immediately before it in caller order. Reject a moving destination, stale permutation, locked
cell, header or footer crossing or a vertical merge. Move whole cell stories, formatting, row
metrics and horizontal spans. Preserve link identity. Validate derived references and reflow
before one undoable adoption. No change means no history. Edit plain cell content through
permitted story ranges. Do not infer workbook, bulk formula write or fork support.

**Sheets.**

Capture active cell, disjoint selection parts, merge and spill origins. A block distinguishes formula descriptor,
cached value, display, format, validation and pending or stale status. Filter precedents and dependents before
traversal. A displayed value gives no access to formulas, notes, neighbouring text or hidden sheets.

| Edit | Behaviour |
|---|---|
| `rows_write` | Each `RowWrite` targets a sheet or earlier draft sheet, row, first column and ordered typed literal or formula inputs. Check expected values, dimensions and non-overlap. Clear only explicitly named property classes. |
| Structure | Insert or delete rows and columns, remapping references. `move_rows` moves whole rows in given order before a stationary row in the same sheet. Move styles, heights, notes and validation with values. Reject duplicates, split merges and partial spills. |
| Sheets | Create, rename or reorder within the workbook. Preserve key-based references. Reject protected moves, illegal names and collisions under native name comparison. |
| Tables | Create from headers, bounds and style. Sort by typed keys or filter by typed predicates within an admitted table. Keep row associations. Define workbook or sheet names, set validation, format or attach comments on checked ranges. |
| Objects | Move an existing chart anchor and replace checked series with typed range references. Neither operation creates a chart or edits individual marks. Invalidate affected calculations, pivots and charts. |

`table.fork` is a Job-only snapshot of declared ranges. Pin workbook, structure and calculation generations, inputs,
formulas, formats, merges, spills and dependencies. Copy only permitted fields. Page blocks for private computation.
A fork alone cannot evaluate formulas. Write a guest-computed rectangle through `tx.rows_write`
as one block in one unit. Recheck source and destination generations and expected inputs. A stale source, protected
cell, incomplete block, cancellation or oversized result rejects the whole write. Release the fork on completion
or cancellation. Reacquire on resume.

Distinguish blank, empty string, boolean, finite number, date with date system, error and rich value. Text beginning
with `=` remains text. Formula input is a bound syntax tree with typed references. Only Fill translates relative
references from the leading edge. Keep absolute references. Validate shape, locks, merges, bounds and dependency
cycles. Reject direct writes to spill children. A new array claims its rectangle atomically or produces a spill error at
its owner without overwriting occupied cells. Retire the prior spill as a unit.

The host records dependencies, recalculates dirty cells in dependency order and publishes results against the matching
generation. Manual mode marks dirty until explicit recalculation. A `table.function` is pure over supplied values. No
`Doc`, clock read, network or host calls. The host supplies any declared volatile input as data and keys the cache
accordingly. External data arrives through a separate `data.connector`. Never confuse a missing function with a named
formula fallback. Preserve its binding and surface the unavailable result. Reject late arrays after a formula, source
revision, subscription or grant change.

#### Private formula trials

GridCraft can offer the [Job calls](sdk.md#77-family-calls) below independently of ordinary
fork reads. A trial is a read against a hypothetical set of **constant** inputs. Changing a
variable can expose another cell through a branch, an error or the objective itself.

1. Bind one open workbook instance, captured scope, sheet and structure versions, calculation
   generation and settings, name resolutions, engine version and source revision. Resolve
   ordered distinct variables to admitted finite numeric literal cells on one sheet. Reject
   aliases, merges, array members and calculated inputs. Bind one formula objective and
   ordered pairs of constraint cells or constants. Freeze absolute addresses at this revision.
2. Require a closed, acyclic graph of deterministic native scalar operations. Validate all
   potential precedents, including both arms of a conditional, static names and complete
   ranges against the declared fork and field grants. Refuse dynamic addresses, spills,
   iterative or volatile nodes, unbound, external, pending and plugin calls. No delegated
   calculation can reach a file, connector or another entry. Refuse incomplete authority
   before evaluating a candidate. Give no outside address, count, value or branch hint.
3. Start every vector from the same immutable base, with fresh private calculator state.
   Recompute the admitted graph in dependency order even in manual mode. Never reuse a
   manual cache as a settled input. Each row replaces **all** variables in declared order.
   Reject malformed dimensions, nonfinite input or duplicate row keys before evaluation.
   Return one keyed result per row in request order. Preserve typed errors, blanks, text
   and booleans. Only finite numeric outputs qualify for selection. No coercion to zero.
   The author compares the two sides of each constraint and ranks candidates. The host
   makes no claim that the selection is feasible or optimal.
4. Admit the expanded graph, scratch copies and reply before starting. Use one projection
   page each for input and output per batch, including tags and keys. Charge one host call
   to the [Job unit](limits.md#7-jobs). Bound native work by the remaining elapsed deadline
   and admitted memory separately from guest CPU. Check cancellation between
   rows and during graph walks. Refuse an indivisible evaluation that cannot be bounded.
   Failure or cancellation returns no selectable prefix. No trial touches live cells,
   dirty sets, calculation policy, events, caches, model names, reports or undo.
5. A checkpoint can keep the optimizer cursor, seed, input stamp and best vector. Release
   leases, reacquire the identical source and evaluate that vector again after Resume.
   To adopt, bind one successful result to its exact vector and model. Re-evaluate it
   privately and compare all typed outputs. At the final Job return, seal the variable
   diff and calculated evidence for host review and release the guest leases. No user
   interaction takes place inside an edit closure. Cancellation, expiry or refusal
   discards the draft. Recheck the displayed decision, source stamp, expected literals,
   locks, authority and expanded native effects at commit. Consume once. Change just the
   disjoint variable cells as one list in one otherwise empty draft. Preserve their
   formatting and intervening cells. Invalidate once under the live mode. Manual results
   stay visibly dirty. Undo restores the prior workbook. On conflict discard the choice.

For example, vary A1 and C1 while B1 holds a comment and a formula. Reading the
objective gives no authority to vary either input. Writing A1:C1 from a snapshot could
erase B1. A selected trial carries the two original addresses and has no destination argument.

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

`AudioRegion.media` is a reference to the admitted source. Read samples only through
[the media operation](#10-assets-and-media) with `media::Samples`. The region and document
read grant convey no sample access. Use a separate bound input for `common::OwnFrames`.
A region has separate source offset and project clock. Validate tempo, channel map, note ends, ordered points, target
placement and feedback rules. Replace only the requested lane interval. Render automation as sample offsets. Prepare the
new playback graph away from the callback. Swap at a safe block boundary. Undo restores musical content independently of
transport. [Single-clip analysis](sdk.md#bound-audio-clip) projects only the placement's own ranges.
`region` requires an existing asset and track. A grouped export cannot supply the [editable stem
operation](needs/checks/audio-contract.md#missing-operations).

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
and cycles before scheduling. For material output ports expose stable order, enabled and connected
flags, socket, ordered usage keys, units, range, colour space or data role, normal basis, dimensions,
precision and output revision. Resolve through the same definition snapshot as the cook. A raster target
names one node occurrence and output key. A metadata read gives no pixel access. Follow declared dependencies
per output through nested instances. Revoke affected results when a dependency or mapping changes. The editable document graph and a Processor's compute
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
    pub fn lights(&self, scene: SceneId, at: Option<Time>) -> Result<Page<Light>>;
    pub fn materials(&self, scene: SceneId) -> Result<Page<Material>>;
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
exact solid. A scene export snapshot pins occurrence transforms, mesh tolerance, cameras, light kind, pose, colour,
intensity and cone, material channels, slot bindings and texture digests. A digest grants no file access.

A mesh edit invalidates picks and dependent maps on changed geometry, UVs, transforms or basis even
when indices survive. A detached modifier result is a candidate. Replacing an in-use mesh requires a
host operation that accounts for every material set, seam and painted projection. Withhold adoption
when a required correspondence is ambiguous. Keep unmodified geometry and paint available for undo.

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

#### Print, structure and release

Each page returned by `doc.page()?.pages()` binds its id, content and layout revision, crop and rotation.
Keep native copy, edit, assembly, certification and field restrictions. A missing fact makes a check inconclusive.

| Read | Returned projection and permitted change |
|---|---|
| `page.print_facts()` | Page through objects with source anchors, placed bounds, process and spot inks, separations, overprint, transparency, effective resolution in pixels per inch, inherited media/crop/trim/bleed/art boxes, font identities, embedding status, colour spaces and output-intent digest. Propose supported box or paint repairs against those anchors. |
| `common::Structure` | Page the structure tree in reading order with stable id, parent, role, language, alt text, artifact state and page-content references. Offer typed reparent, reorder, role, association, artifact and alt-text changes. Reject cycles, orphan content, duplicate ownership and invalid table roles. Use §6 for proposals. |
| `page.marks()` | Page native redaction marks with id, target quads or region, reason code, overlay text, state and revision. Create, revise or remove marks through checked native edits. A mark hides no underlying content from extraction. |
| `page.measure_scale()` | Return the calibrated ratio of page length to real length, units, origin and revision. Without calibration return `Empty`. Keep crop and rotation separate from scale. |
| `page.signing_state()` | Return public verification status, covered revision, certification restrictions and subsequent change class, or `Empty` when unsigned. A pending verification stays pending. |

Contrast is a host statistic (§10). For OCR use `cx.recognise(raster)` where a host model is offered. Map each
returned `Word` with its box and confidence to page quads. Stage an aligned text layer against the same page hash.
Review uncertain spans and reject stale mappings.

Applying redactions requires a separate host action. Review exact marks, affected categories and source revision.
Produce a new full rewrite. Reopen the staged bytes and verify text, images, annotations, attachments, tags,
metadata, forms, earlier revisions and alternate data. Report removed categories, unresolved regions and verification
outcome. Block release on incomplete coverage. Never use incremental save or an overlay as sanitisation. Signing
likewise requires a host action (§8). A checker cannot perform either action.

#### Export plans

`FamilyPlan::Imposition(page::Imposition)` specifies ordered sheets, dimensions, units, side, duplex binding,
copies, output profile and marks. Each side has ordered placements of a pinned page and box or an explicit blank.
Each placement supplies clip, rotation, affine transform, bleed and reading order. Check source revisions, page
coverage, repetitions, stock, finite transforms and printable bounds against resolved page display lists. Preserve
spot inks. Use one display list with `Target::{Screen, Print, Plot}` for its intended output.

A sheet is one physical leaf. A side is one output face. Assign a unique occurrence to
each element of the approved input sequence before padding, even when the same source page
appears twice. Check coverage against that sequence per copy. An empty source page consumes
an occurrence. A padding slot consumes none. Side subsets select faces **after** pairing.
Count emitted sides separately from sheets and copies. Hash the selection and ordered plan,
including unprinted sides, explicit blanks, plate and protection policy, and the resolved
appearance of every selected occurrence. Limit the plan to one exporter reply. Refuse
oversize plans before allocating expanded copies or drawing the preview.

For saddle stitch pad at the end to a multiple of four. For zero-based sheet `i` and padded
length `m`, the one-based front slots are `(m − 2i, 1 + 2i)` and the back slots
`(2 + 2i, m − 1 − 2i)`. Right binding exchanges left and right on both faces.
The host checks the approved binding convention. Apply rotation, fit, fold alignment,
creep and duplex orientation once in the resolved source-to-face map. Neither viewer nor
writer repeats layout from preferences. An unresolvable box, singular transform, unsupported
protection or missing printable appearance prevents delivery. See the [paired fixture](needs/checks/publishing-contract.md#booklet-and-scan).

The same plan protocol covers `FamilyPlan::Toolpath(cad::Toolpath)` (§7.11) and
`FamilyPlan::Placement(vector::Placement)` (§7.4). The host validates the typed result, previews it, then commits
the reviewed plan only if inputs, grants and digest still match. No plan starts physical output. An exporter under
`chain@1` may filter a preceding exporter's staged output. Bind each stage's input format, settings, metadata policy
and delivery target. Revalidate the final artifact before §5 publication. Web files are inert output data.

### 7.11 CAD

CADCraft supplies spaces, layers, blocks, curves and annotations. SolidCraft supplies sketches, named features,
bodies, occurrences and mates. Each advertises its operations separately. StencilCraft can use exact planar
contours and §7.4 placement without hosting solid features. One drawing entity belongs to one space. Layers,
styles and block definitions are links. Scope every query by drawing or design, revision, configuration, occurrence
or insertion path, frame, units and tolerance. Shared definitions require explicit edit scope over affected uses.

| Read on `doc.cad()?` | Result |
|---|---|
| `entities(space, filter)` | Page by extent, type, layer and visibility in one space. Include owner, generation, bounds and typed properties. Page assembly selections by occurrence. |
| `geometry(entity, detail)`, `resolve(pick)` | Exact curves or trimmed faces with domains, orientation, persistent names and topology generation. Resolve named vertices, edges and faces in the specified occurrence. |
| `intersections(a, b)`, `closest(entity, point)`, `offset(curve, distance, gap)` | Return parameters and points or oriented offset pieces with provenance and gap policy. Report degeneracy, no solution or ambiguity explicitly. |
| `project(entity, plane)`, `section(body, plane)`, `loops(face)`, `measure(entity)` | Projected curves, planar sections, oriented boundaries with holes, length and enclosed area. Require a declared plane and closed region for area. |
| `constraints(entity)`, `parameters(owner)`, `features(part)` | Page witnesses, dimensions, expressions, typed quantities, dependencies, residuals, order, suppression, named inputs and outputs and rebuild diagnostics. |
| `sketch(id)`, `occurrences(assembly)`, `flat_pattern(body)`, `setup(id)` | Read plane and construction flags, configured transforms and mates, profiles with bend correspondence, or revisioned stock and fixture frames. |
| `manufacturing(scope)` | Page typed datum and tolerance records for a named root, occurrence or drawing insertion. Include target resolution and record revision. SolidCraft and CADCraft. |
| `tessellate(face, tolerance)` | Derive a mesh with chord and angular tolerance. Cache independently of exact geometry. |

`curves64` is the shared exact geometry buffer. Use f64 coordinates, domains and parameters. Carry frame, units,
orientation and source interval per piece. A line stores endpoints, a circular arc its centre, oriented basis,
radius and signed sweep, a conic its rational representation and a rational spline its degree, knots, control
points and weights. Preserve bulges as exact arcs. Keep loops, seams, open ends and nesting. A trimmed spline
face supplies surface degrees, knot vectors, weighted control net, parameter domains and oriented trim loops in
parameter space linked to model edges. Reject nonfinite data, invalid weights, inconsistent knots and invalid
trims. A triangle, cubic approximation or screen coordinate cannot stand in for an exact pick.

Under `entity@1`, an entity id carries a generation. Store the persistent owner, generation, subentity name and
parameter for each snap or join endpoint, plus configuration, insertion path and frame. An intersection keeps both
sources. Resolve unchanged generations directly. On a change follow the kernel's topology correspondence, map
the parameter into the successor domain and recheck incidence, frame and tolerance. Only a unique valid successor
gets a refreshed generation. Missing, ambiguous, suppressed and unmapped results are dangling with a reason.
Never choose by proximity or ordinal. Recheck a `geometry.snap` candidate at acceptance. Discard stale candidates.
A recorded pick that no longer resolves fails `StaleAnswer`. A persistent dangling join remains visible for repair.
Block insertion remaps named grips, snap points and links through the instance transform and unit conversion.

| Edits on `tx.cad()?` | Validation |
|---|---|
| `insert`, `transform`, `erase`, `explode`, `trim`, `move_to_layer` | Validate owner space, units, determinant, locks, exact intervals and links. Preserve block attributes. Reflect winding under reflection. |
| `dimension`, `constrain`, `set_parameters` | Resolve witnesses, types and limits. Reject expression cycles, overconstraint and failed convergence. Regenerate dependent dimensions. |
| `profile`, `extrude`, `sweep`, `boolean`, `suppress` | Validate sketch plane, closure, tool and target bodies, extent and configuration. Stage native features with named provisional outputs. |
| `set_manufacturing(scope, changes)` | SolidCraft only. Check the resulting set in one draft, including indirect references. |
| `import_body(target, boundary)` | SolidCraft import draft only. Produce a native body after kernel validation. |
| `insert_occurrence`, `mate`, `project_view`, `annotate` | Resolve placed frames and mates, then associative drawing views, dimensions and linked annotations. Check all indirect effects. |

**Manufacturing (D113, D125).** Attach a record to a named face, edge or feature using the
same scoped reference and resolution rules as a saved join. Key it by root, explicit path (empty for the root), configuration
and stable record ID. A datum names the reference geometry and its oriented frame. A tolerance frame
names the controlled target, characteristic, zone shape, typed finite bounds, units, modifiers and
ordered datum references with their modifiers. The offered schema lists supported combinations.
Distinguish a signed dimensional interval from a nonnegative zone width. Preserve authored units.
Do not infer manufacturing limits from model tolerance, drawing text or a display mesh.

Reject duplicate keys, invalid frames, incompatible units, unsupported modifiers, missing or cyclic
references and out-of-scope edits before rebuilding. Validate referenced records even when only the
datum changed. An unresolved record already in a file stays visible with its original association.
Mark dependent results stale and refuse fresh analysis or exact output that needs it. A drawing can
report an unresolved external target without acquiring the linked model. CADCraft cannot change these
records through a property, annotation edit or import. StencilCraft has no manufacturing projection.

**Boundary import.** Decode into a single `cad::Boundary` for one native body. Use the existing
[layout 50](engine.md#81-layouts) for model curves and trimmed spline faces. Its UV loops alone
do not specify adjacency. Alongside it send the following bounded import data.

| Table | Identity and checks |
|---|---|
| Vertices and edges | Unique local keys, finite model points, two endpoint keys per edge, spatial curve index and oriented parameter interval. Check endpoints in the destination frame. |
| Faces and edge uses | Source face key and face index. Pair each ordered UV trim with an edge key, interval and sense. Match the surface image of the entire trim to the spatial edge within model tolerance. Preserve distinct uses at a periodic seam. |
| Shells | Oriented face uses, closed outer shell and any inward cavity shells. Each edge has two opposite uses. Check connected vertex neighbourhoods, loop containment, intersections and positive enclosed volume in the kernel. |

Validate all counts, indices and checked byte products before allocation. Charge the geometry and
tables together against `draft.bytes` for one Job unit (64 MiB), each span against `span.bytes`
and scratch against the admitted pool. No partial body across checkpoints. Convert from declared
units exactly once and reverse orientation as needed under reflection. The host sets the destination
tolerance. Reject an open shell, inconsistent trims, unsupported singularities, failed validation
or cancellation without adopting anything. Return bounded diagnostics by source face key with the
offending edge and reason where known. Only the host assigns native names and generations. Accept
the reviewed result in one undo step after checking source stamps. Save native topology independent
of the importer. No automatic sewing, feature history, licensed decoder or permission to open siblings.

Use the single [SDK feature trait](sdk.md) for `cad.feature`. A Processor plans named host operations. The kernel
executes them. Rebuild the affected component in feature order on scratch, compare diagnostics and resolve split,
merged or lost output names before adoption. Reject new failures or invalid dependent references. Swap geometry,
indexes, links and dimensions together. Preserve unavailable custom entities with their fallback graphics.

`cad::Toolpath` pins the approved setup revision, stock, fixtures, geometry, frame, units, tolerance and target
profile. It contains ordered operation records with tool references, exact path segments, typed rates, source
references and simulation diagnostics. Require host preview and review. An `io.exporter` acting as the post takes
the reviewed plan and writes staged machine text. Refuse unknown operations, stale setup and incompatible units.
The device broker is closed. Plotting, execution and device queues stay outside the plugin.

### 7.12 Catalog

LightCraft is the first host. A library owns items, versions, collections and keywords. Use the same nine family
operations for each host. Handles bind the library generation. References to originals, proxies and versions
carry no path or authority. Use §10 for developed pixels.

```rust
pub struct ItemFilter {
    pub collection: Option<CollectionId>,
    pub keywords: Vec<KeywordId>,
    pub rating: Option<RangeInclusive<Rating>>,
    pub captured: Option<Range<Timestamp>>,
    pub availability: Option<Availability>,
    pub fields: Vec<PropertyKey>,
}
pub enum Availability { Original, ProxyOnly, Missing }
pub struct VersionInit {
    pub name: String,
    pub base: VersionId,
    pub expected: Revision,
    pub changes: Vec<RecipeChange>,
}
pub enum RecipeChange {
    Set(PropertyKey, Value), Clear(PropertyKey), Adjust(PropertyKey, f64),
    Preset { digest: Digest, amount: f64, mode: PresetMode },
}
pub struct MembershipPatch {
    pub expected: Revision,
    pub add: Vec<LibraryItemId>,
    pub remove: Vec<LibraryItemId>,
    pub before: Option<LibraryItemId>,
}
pub struct KeywordPatch {
    pub expected: Revision,
    pub add: Vec<KeywordId>,
    pub remove: Vec<KeywordId>,
}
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
```

`tx.items_patch` takes a slice of `ItemPatch` values. A property patch targets one item or one of its versions.
Use the offered field schema to validate expected and replacement values before comparing them. The optional
replacement distinguishes clearing from setting.

```rust
impl<E: Entry> Tx<'_, E> {
    pub fn items_patch(&mut self, items: &[ItemPatch]) -> Result<()>;
}
pub enum ItemPatch {
    Version(LibraryItemId, VersionInit),
    Members(CollectionId, MembershipPatch),
    Keywords(LibraryItemId, KeywordPatch),
    Rating(LibraryItemId, Revision, Option<Rating>),
    Property { target: NodeId, revision: Revision, key: PropertyKey, expected: Option<Value>, value: Option<Value> },
}
```

`items` intersects all supplied predicates. Require every named keyword. Capture time is a half-open interval of
instants with known offset. Unknown capture time does not match a time filter. Empty predicates mean all admitted
items. Filter and project only authorised fields. Page in library order. An offline original can leave metadata
ready. `versions` returns current first, then saved versions in native order, each with id, name, source revision,
current flag, process version and recipe. A display ordinal never identifies a version.

For a repeatable scan include opaque saved item and version links, field revisions and library
generation as plain projection values. Links identify rows only in that library. Reacquire
a live id via `doc.resolve_link` before editing. Never zip another handle page to projected
values by offset. Require a stable order with a persistent tie-breaker. A changed predicate,
visibility, permission or generation invalidates the cursor. Restart or report an incomplete
scan. Never infer removals from it. Use typed `ItemPatch` records only after checking the
expected values and revisions. Recheck all at the commit boundary.

`collections` returns id, parent, name, order, revision and manual or smart kind. Page members through `items`
with the collection filter. Reject manual edits to smart membership. Remove then insert in list order before
a surviving member, or append. `keywords` returns assigned ids with admitted hierarchy, labels, synonyms and
export flags. Keyword patches use ids. For both patches reject stale revisions, duplicates, overlapping sets,
unknown members and foreign ids. Adding an existing association or removing an absent one is a no-op.
`Rating` is an integer in the offered star range. `None` clears it and reads as `Empty`.

#### Published schemas

Generate both schemas in the offer using §2 property descriptors. Publish stable field keys, type, unit, default,
range, nullability, access, sensitivity, process version and interpolation rule. Omit unsupported fields at binding.
An absent field, a cleared field and an unavailable value remain distinct.

| Projection | Fields and types |
|---|---|
| Identity and capture | Display name, format and kind as text or enums, byte size and pixel dimensions as unsigned integers, capture timestamp with optional offset, camera and lens text, exposure seconds, focal length in millimetres, aperture ratio and ISO number. |
| Metadata | Title, caption, creator and rights text, flag and label enums, optional rating, keyword links. Separate location coordinates in degrees, person ids, face regions and contacts by sensitive scope. |
| Recipe | Process version, ordered stages, enabled flags, exposure in stops, temperature in kelvin, tint, contrast and saturation as declared scalars, labelled tone-curve points, normalised crop, rotation in degrees, mask links and typed local adjustments. Profiles, LUTs and other packaged resources resolve by digest. |

`add_version` copies the indicated same-item base at the expected revision and applies changes in order. Omitted
fields remain unchanged. Clear restores the process default. Adjust adds in the declared unit. Reject invalid types,
nonfinite results, unsupported interpolation, missing resources and out-of-range values. Preserve untouched stages.
A preset carries parameters and optional state and stages. `PresetMode::Merge` changes named fields only.
`PresetMode::Replace` starts from defaults for the affected recipe. Use `preset.amount` (a factor from 0 to 2).
Zero preserves the base, one applies the target and two extrapolates by the same difference again. Interpolate
numeric fields in the advertised space. Switch discrete fields at one. Reject an unsupported blend before editing.

Check `tx.items_patch` in list order against the captured revisions. Lower each to one of the four mutations
above or a separately admitted property write. It adds no family authority. Check every row before native journal
commit. Keep album creation, smart rules, stacking, derivative enrolment and local develop commands under
`app.lightcraft.*`. File moves and sidecar writes require separate broker actions.

The vocabulary profile of `asset.dictionary` declares stable term keys, parent keys, labels, synonyms and export
flags. Validate unique keys and acyclic parentage. Merge by stable parent path and term key. Union synonyms,
preserve local ids and never expand export rights silently. Show conflicting labels, path collisions and moves for
resolution before a single native import. Leave unrelated terms intact.

## 8. App commands

Extend the app's existing registry. Keep the native handler private. Follow the kit's operation proposal in
`plugins-craft-extensions/docs/ARCHITECTURE.md` §§6–7 with API 4 binary messages and the [permissions](permissions.md)
principal. A document operation declares its phase. External publication belongs to the broker.

```rust
pub enum OpKind { Query, Edit, Job, Action }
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
    pub requires: fn(&Resolved<A>, &CapturedScope) -> Result<Effects>,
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
ticket, then submit independently checked results. Actions change host view state or request an explicitly
admitted host flow outside a document draft. They return a typed outcome or Job ticket. A command with several
behaviors declares a discriminated operation
per branch. A query cannot turn into an edit. `None` needs no prompt. `Optional` needs a defined noninteractive branch.
`Required` needs a current eligible user interaction. Collect input before opening the draft, then revalidate.

`cx.host_flow(Flow::Sign)` lets a user-invoked command start the native signing flow outside any draft. The host
pins the exact bytes, checks certification and field locks, asks the user for identity and mode, signs, verifies
and publishes. Only the public state in §7.10 is readable. No keys, credentials, trust changes or silent signing.
Without a user return `NeedsUser`. `cx.edit_in(file_type, EditMode)` likewise requests a host action. The host
chooses a configured editor, exports and watches that file while the document is open and imports a new version.
Plugins supply neither executable nor arguments. Network, local-service and device brokers remain refused.

A `command` may ask typed questions outside `edit`. Choice, node, text and number are core. Point, distance
and angle require `prompts@1`. Each extended question may include `prompt.keywords` (8 keyword options).
Record spatial answers with frame and snap references. The host parks the command without a document lock or
undo group. Cancel or an invalidated base discards pending work.

```rust
let Answer::Given(node) = cx.ask(AskNode::new(prompt, filter))? else {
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
   Management covers installation, approval and recovery. Core covers raw open/save, history, shell,
   script execution, raw export and arbitrary preferences. Internal covers private messages.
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
pub fn new_null<E: Entry>(tx: &mut Tx<'_, E>, args: NewNull) -> Result<NewNullResult>;
```

Generate `craft::app::effectcraft::layer::*` from the target's `offers/effectcraft.<target>.json`.
The operation record joins the registry id `layer.newNull`, app namespace, version, closed args/result schemas,
mark, caller set, interaction, effect ceiling and
policy fingerprint. The host keeps the resolver. Use serde and schemars on app DTOs with explicit handle annotations.
Map into wire schema types during export. A wrapper records its exact import for `craft-ext pack`. No runtime string
escape. At bind, a missing required import reports “Not hosted here · EffectCraft layer.newNull@1 missing” for that
entry. An optional import yields `None`. A retired registry generation invalidates work.

#### Design host operations

Use the [FigCraft list](apps/figcraft.md#checked-design-operations) and [generated names](sdk.md#75-app-commands)
for D135 and D139. Resolve each picked image and exact fill occurrence before admitting the list.
The query stamp covers native list order, owners and dependent schema generations, including
references behind overrides and both arms of a player branch. Resolve an ordinal only after comparing
that stamp. A selection hit grants no new scope. Recheck every write in a candidate including derived
geometry before adoption. Replicate the resulting native edit once. Preserve flow and action keys
through undo and map internal destinations on duplicate. A partial copy with an unresolved destination
must refuse live behavior or show the lost edge for explicit static conversion. Preview consumes a
fresh host action and the committed projection only. It cannot be an Edit, checker fix or background job.

#### Motion host operations

The following are proposed EffectCraft offers. Each name takes the prefix `app.effectcraft.` and major version
`@1`. Use `cx.app::<effectcraft::App>()` and its generated binding. An Edit takes `tx`. Other bindings take
the session context. A document Query uses its captured `Doc`. A Job returns a typed `JobTicket<T>`.
In a later call, `ticket.status(cx)` returns pending, ready with the declared result, cancelled or failed.
Only the submitting package and entry can inspect a ticket, under live grants. A handle grants no scope.
Resolve ids through
the bound operation table. `doc.catalogue(&[CatalogueKind::Command])` lists admitted command ids, versions,
titles and argument schemas. A menu title can identify a candidate to show the user. Only a declared,
negotiated binding can invoke it. Display order and localized titles confer no authority.

| Id and phase | Arguments and result |
|---|---|
| `layer.replaceSource` · Edit | Layer id, admitted item id and repair policy (keep existing links or remap uniquely matched compatible fields). Return updated layer id and unresolved bindings. Preserve unaffected uses, reject cycles or failed mandatory repair. |
| `layer.precompose` · Edit | Composition, explicit layer ids, new name and placement of attributes (move into child or leave on the outer layer where legal). Return the new composition and outer layer as draft results and moved-id map. Preserve stack order, exact times and external references, or report conflicts before commit. |
| `viewer.open` · Action | Composition id. Open or focus that viewer. Return its admitted view id or refusal. |
| `viewer.seek` · Action | Captured view id, composition id and time in that clock. Return accepted time, respecting the viewer's legal range. A stale capture fails. Read current time in §9. |
| `shape.vertices` · Query | Shape or mask id and topology revision. Return selected contour and vertex ordinals in contour order. |
| `shape.select-vertices` · Action | Same path plus selection epoch, replace/add/remove and contour/vertex ordinals. Return new epoch. Reject stale topology or focus. |
| `shape.convert-vector` · Edit | Imported vector layer and target position. Return new shape layer and original-to-new contour map where defined, with any conversion losses for review. |
| `style.insert` · Edit | Layer, offered style kind and position. Return new style id in the draft. Delete the style node through §5. |
| `mask.track` · Job | Mask id, half-open composition span and direction (forward or backward). Return a ticket. On success, report the target, committed revision and covered span. Results are the `geometry` keys. Discard stale source or topology. |
| `audio.to-keys` · Job | Explicit layer or composition mix, composition work span, output field and channel reduction (channel or mix; peak or RMS). Sample at frame intervals. Return a ticket and the committed key field, revision and span. Gain values are linear. |
| `animation.capture` · Query | Ordered property targets, source span and exposed slots. Return a checked inert `FragmentRef` plus unresolved dependencies. Use `animation.store` to keep it in this project. |
| `animation.store` · Edit | Capture result and name. Validate the source revision and copy under the project's ordered `fragments` slot as a `motion.fragment` with `common.name`. Charge captured data to the draft. Return a draft node. Reject hidden dependencies. |
| `animation.open` · Query | Admitted fragment node id from the slot or a resolved `SavedNode`. Return a fresh `FragmentRef` and required remap slots for `tx.apply_fragment`. No file or cross-project authority survives. |
| `animation.bake` · Job | Property targets and explicit composition sample times. Return a ticket and bake record id on success. The record tracks the prior plan, keys and newly written ids. Publish only when all samples are valid and none are fallbacks. |
| `animation.restore` · Edit | Bake record id. Restore the original keys and enabled bit and remove only the bake's new keys. Reject any conflicting edit to the record's evidence. Return affected properties. |
| `template.publish-media` · Edit | Composition, media layer and template slot. Return the made control id. Use the same eligibility check as `expose`. |
| `template.restore`, `template.promote` · Edit | Override id and expected instance and master revisions. Reset only that override or stage a master change for review in a bound page. Only OK commits the promotion. Return the affected control and changed instance ids. Grouping, instructions and fonts use the template nodes. |
| `template.export` · Job | Composition id, pinned revision and brokered output. Return a ticket and a publication receipt for the inert template, with any reported incompatible dependencies. |
| `text.replace-face` · Edit | Source and replacement `FontId`, explicit project target and inclusion of keyed fragments. Return changed targets and unavailable matches. Preserve other run attributes. |
| `project.import-items` · Edit | Destination folder and brokered project file. Choose the root items to import or all items. Return draft item ids and remap. Reuse no original saved identity. Read inert saved data on import as in D24. |
| `project.clean-media` · Edit | Project and unused-removal or equivalent-source consolidation mode. Return removed ids and any redirected uses. Compare source digest, interpretation and proxy bindings. Count uses from nested layers and expressions. |
| `project.deliver-copy` · Job | Project revision, chosen roots, include media and include proxies flags, and approved output. Return ticket and receipts for reduced project and any chosen assets. With both flags off, publish only the reduced project. Report unresolved external dependencies before review. |
| `project.save-copy` · Job | Project revision and picked output. Return ticket and saved copy receipt. Preserve the source project and its current save target. |
| `project.open`, `project.close` · Action | Picked project input or explicit open document and proposed dirty-state policy (ask, save, discard or cancel). Host confirms destructive or publishing consequences. Return opened, closed, cancelled or a checked failure. Save uses host-approved output and opening runs no code. |
| `settings.read` · Query | Offered preference key. Return typed current value, bounds and scope. Offer renderer and preview defaults only. |
| `settings.change` · Action | Offered preference key and typed value. Show the change in host UI and return the accepted value or cancellation. It cannot edit grants, process settings or installation state. |
| `media.replace-sequence` · Edit | Asset id, expected digest and brokered sequence input with explicit order (§10). Lower to relink. Return the same asset id and interpretation diagnostics. |
| `media.read-swatches` · Query | Admitted file and offered swatch codec. Page ordered names and tagged `Colour` values with their source models. Report unsupported models without silently converting. |
| `queue.presets` · Query | Render or output class. Page the matching §7.1 preset ids, titles, versions and schemas. Issue the corresponding [class-specific references](sdk.md#710-the-render-queue). |
| `queue.patch` · Edit | Row id and version, optional range, skip, enabled and render preset, typed render patch and ordered output edits (add, move, patch, remove). A patch can select an output preset, edit writable settings or set a brokered destination and relative name. Post action is none or import to an explicit project folder. Return new version and output ids. |
| `queue.copy`, `queue.remove` · Edit | Explicit row id and version. Refuse running or paused rows. Copy takes fresh brokered destinations. Return new row and output draft ids, or the removed row id. A removed row leaves prior runs available under the same read checks. |
| `queue.save-preset` · Action | Render or output class, name and validated settings snapshot. Confirm the new preset in host UI. Return its preset id. Save no ticket, file grant or source. |
| `queue.start`, `queue.pause`, `queue.resume`, `queue.stop` · Action | Start takes enabled row ids and versions. The host confirms unless the exact reviewed batch covers them. The other actions take a live render stamp. Return affected stamps and observe transitions and publication through §7.1. |
| `queue.encoders` · Query | Page offered encoding targets by stable `EncoderId`, display title and supported media formats. Include install availability and whether the target allows an approved start. |
| `queue.send-to-encoder` · Action | Row ids and versions, offered `EncoderId`, separately approved destinations and start policy (queue only or request start). Return a ticket for each accepted hand-off, its render stamp and state. Unsupported start policy fails before hand-off. |

A project copy never deletes live items. Re-import requires host confirmation of the matching delivery
and a separately admitted project edit. The host offers an encoding target only for an installed
`io.exporter` or an app-owned, reviewed encoder integration. For an external encoder, the host alone
hands off frozen media through approved stages. The review names the encoder, outputs and start policy.
The host maps acceptance, failure and completion back to the ticket and stamp. Refuse targets that cannot
report these outcomes. The entry supplies an offered id, never a process name, arguments, socket, native
file path or working directory.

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
pub struct Context<'c, E: Entry> {
    pub doc: Option<Doc<'c, E>>,
    pub source: SourceSurface,
    pub view: Option<ViewId>,
    pub focus: FocusRole,
    pub target: Option<SelectionPart>,
    pub selection: Option<Selection<'c>>,
    pub position: Option<Point>,
    pub time: Option<Time>,
    pub modifiers: Modifiers,
}
pub enum SelectionDomain { Project, LayerStack(CompId), Properties(CompId), Keys(CompId), VectorParts }
pub enum SelectionEdit { Add, Remove }
pub enum SelectionTarget { Object(Target), Property(PropertyRef<Value>), Key(KeyId), DraftKey(Made<KeyId>), VectorPart(SelectedPart) }
```

A command captures the originating view id, selection epoch, active container, clicked target and clock together.
`cx.invocation()` returns this capture, including the current `time` in the displayed composition clock. A
right-click outside selection leaves selection untouched. A target outside scope is withheld. No raw window handle,
keystroke stream, unrelated focused text or clipboard. Text editors, IME and modal dialogs get first refusal on
shortcuts.

`doc.selection_in(domain)` returns the named captured selection. Project items are in project preorder.
Layers are in stack order. Properties are in layer order, then group preorder, then schema field order.
Keys are in that property order and increasing local time. Filter without changing the relative order. This
order is independent of click order. A primary part is recorded separately. A mixed view selection uses the
captured part order. Preserve its independently captured project, layer, field and key parts.

`tx.select(domain, targets)` replaces the selection in that domain (SDK §7.3). Use
`tx.adjust_selection(domain, edit, targets)` to add or remove explicit targets. The empty
replacement clears it. It uses the captured selection epoch, rechecks each target and refuses a replace that
would clear withheld parts. A vector path and its parts share a selection, with whole-path and
part views updated together. Other independent domains stay unchanged. Accept draft objects and draft properties for
replace or add once resolved. A change in focus never substitutes a new target. Select a new key by
`SelectionTarget::DraftKey` from `keys_set`. Resolve it after the final curve solve or reject the draft. Use §7.4 for direct vector selection and §8 for EffectCraft shape vertices.

A panel event adds the mount, widget id, event sequence and displayed revision. Validate a click against that view's
target before issuing a new `Doc`. A tool event adds capture id, pointer samples, pressure, snap, transform generation
and phase. Reproject safe camera changes. Cancel on lost target. An event with no document has no implicit fallback tab.
A synthetic invocation carries explicit inputs and no physical gesture.

A user button stores an exposed command id, version and validated arguments in the host profile between
sessions. `cx.buttons()?` pages only this entry's bindings with a stable profile-local button key,
command id, schema version, saved inert arguments and availability. Redact withheld targets and disable
activation on incomplete arguments. The query cannot enumerate other entries or create a gesture. Store checked symbolic selectors or saved links for
targets. Recheck the current binding, grants and target on activation. Disable the button on schema drift.
A panel's `cx.seek(time)` requests the same admitted viewer seek as `app.effectcraft.viewer.seek` (§8).
It neither edits the document nor implies sample access.

Use the [UI chapter](ui.md) for panel and dialog surfaces. Register a docked `ui.panel@1` with its view entry.
Build controls in `View::ui`. A bound choice or edit returns the committed value. Use
`ui.button(label).clicked()` to read activation. A custom curve view uses
`ui.canvas` with paths and hit regions. Handle `CanvasEvent` drag records in canvas-local logical points
with captured modifiers. A focused canvas can declare `CanvasEvent::Key` interest and handle its owned keys
with modifiers. Use `ui.shortcut(command)` for a command bound in the host keymap. The host owns focus and
routes only the eligible control or command its action.
Open a `ui.page@1` in the dialog slot via `cx.open_page(page, bind)`. The host settles [OK and Cancel](ui.md#81-pages-bound-to-a-placement-or-a-commands-draft)
without another guest turn. Closing or Escape discards the draft. Apply §5 even if the page never runs again.

## 10. Assets and media

`doc.assets(folder)` pages admitted project items, including offline sources. Return display name, media kind,
dimensions, clocks, stream identities and timestamps, duration, interpretation, availability, source digest and
representations only as authorised. Page a picked library through `FolderRef::list(page)` under `folder.page`
(1,000 entries per page). Still imports and exports preserve admitted metadata, profile, orientation and typed
auxiliary items such as depth and alpha with their grid and main-image association. Report unsupported items.

Use the following fields on `motion.media`. Read source presence and metadata without decoding media.

| Field | Type and rule |
|---|---|
| `availability`, `source_name`, `relative_source` | Read-only `MediaAvailability` (ready, pending or missing), display `String`, and optional broker-approved relative location and path. Relative paths need a grant to the matching folder. The display name gives no file authority. |
| `size`, `aspect`, `native_rate`, `duration`, `source_clock`, `streams` | `PixelSize` (px), `Rate` (pixel width/height), optional `Rate` (frames/s), `Time` (source ticks, length), `ClockId` and ordered read-only stream descriptors with id, kind, clock and channel layout. These are read-only for imported sources. |
| `placeholder` | `bool` set at creation by common create on `motion.media` in an `items` slot. Set size, aspect, native rate and duration in the same draft. A placeholder acquires a source clock at commit. |
| `proxy`, `use_proxy` | Optional admitted `motion.media` reference and `bool`. Import a file or sequence before assigning its id as a proxy. Set or clear both within one draft. Reject incompatible or cyclic proxies and use without a usable proxy. |
| `alpha`, `invert_alpha`, `matte_colour` | `AlphaInterpretation` (ignore, straight, premultiplied), `bool` and `Colour` in the source colour space. Matte colour applies to premultiplied sources. |
| `conformed_rate` | Optional `Rate` (frames/s), separate from the read-only native rate. `None` uses the native rate. |
| `fields`, `pulldown`, `loops` | `FieldOrder` (progressive, first or second field first), offered cadence/phase `Pulldown` or none, positive `u32` repeats. Refuse unsupported source formats. |

To find compositions using a source, page admitted layer source links and get each layer's owner composition.
Deduplicate owner ids and preserve composition project order. Traverse the same typed links for indirect uses.
Deletion rejects any surviving required reference to an item or its owned descendants unless the same draft
removes or repairs that use. The app rechecks hidden uses without exposing their identities.

| Need | Operation and gate |
|---|---|
| Own input frames | Declare `common::OwnFrames` in `type Access`. `cx.media().frame(&input, time, size)` and ordered `cx.media().samples(&input, span)` need no `media.read` for inputs bound to the calling package's placement in the same installation. Check exact package digest, live target generation, binding and requested source interval on every delivery. An analysis Job can page the entire bound clip in order. |
| Other media | `media.read` gates other frames and samples, evaluated renders, statistics and their dependencies. A bound Processor receives only declared inputs. |
| Original file | `FileRef::read(range)` under `files`. Check identity, size and modification stamp. Return `FileError::Changed` on mismatch. `FileRef::snapshot()` explicitly requests a stable copy. Neither document nor media access grants original bytes. |
| Display only | `ui.preview(..)` takes `Preview { source, overrides, region, scale }` for a placement, active child on its bound page, entry, stack, item or plan. Host display gives no pixels to the entry and needs no media permission. |

`media.frames` has two request forms. A point names a time and size. A scan names a half-open
range of frame indices on the bound placement clock. Resolve both through the pinned map and
check every source interval. A ready scan page is a nonempty contiguous prefix from the requested
start, bounded by the remaining count, `span.bytes` and the offer. Never skip a pending or missing
frame. Report its state when it is first. Return the ready frames as a bounded vector.
Continue at the next index with the same media gate. No document query cursor is involved. Return `TooLarge` if even the first frame exceeds the
byte limit. An empty request returns `Empty`. One point and one scan share the same access checks.

`cx.media().samples(&media, span)` returns `ReadState` with the ordered planar `f32` sample buffer, actual
half-open sample span, channel ids and sample clock. Use source time for media and layer or composition time
for an offered evaluated mix target. Split a read by `span.bytes` (64 MiB by default) and call budget.
A plugin computes waveform peaks per interval from those samples. The host can audition a sound item or scrub
a movie in `ui.preview` with `PreviewSource::Item`. The host widget offers play, pause and seek in the item's
source clock. It uses an admitted item id and gives no samples to the view. For library browsing, query admitted
item projections or list a granted folder.

#### Evaluated pixels and statistics

`cx.pixels(target, RenderSpec { region, scale, isolate, trim })` requests the evaluated result of a node, group,
frame or catalogue item version at the captured revision and time. A region is a half-open rectangle in target
space. Intersect with admitted bounds. At positive scale round the outer grid edges outwards. Isolation evaluates
the selected subtree over transparent black with its own masks and effects. Otherwise include the admitted backdrop
and compositing dependencies. In isolation exclude siblings, including external adjustments.
Refuse a clipped member that requires an external base. Choose a containing group or explicitly
request the composite instead. A hidden target needs separate admission. Deny a request that would disclose hidden inputs. Trim optionally crops transparent
borders after evaluation. Preserve the resulting origin. An empty crop yields `Empty`.

Return `ReadState` with a `RasterSource` or requested chunks on success. Include actual time, grid, stride, layout,
colour space and alpha. No silent proxy or edge substitution. Cache by content and dependency generations, time,
representation and complete render specification. Use the exact authority generation in the media cache key. Recheck on lookup, fill and handoff. Charge decode,
halo, resampling and residency. A pending decode never becomes black pixels.

`cx.stats(target, StatSpec)` pages host reductions over pinned targets, versions and regions. Specify render
settings, channel, colour space, alpha handling and the reduction. Return region identity, sample count and mean,
extrema, histogram with explicit bin edges, or foreground/background contrast with the sampled pair. Return
`Empty` for no contributing samples. No pixels cross for a reduction. Never combine different revisions.

#### Producing and adopting pixels

A `RasterSource` is an immutable, host-owned tiled image bound to the caller, destination and revision. Obtain one
from `cx.render(graph)`, a successful pixel request or `cx.raster_writer(size, layout)`. The writer checks tile
coordinates, stride, layout and complete non-overlapping coverage before sealing. Reject nonfinite values, short,
repeated or missing tiles. Use `Layout::Rgba32f` by default or negotiated `Cmyka32f`, `Lab32f`, `Gray32f`
or `Spot(n)` with named inks. For scalar masks use `Coverage32f` under §7.3.
Offer explicit conversion or refuse an incompatible layout.

Reserve storage from checked dimensions and plane widths, plus scratch and undo space. Apply `disk.reserve`
(leave the smaller of 5 GiB or 5 % free). Admit graph work against
its compute budget. Writer and read chunks obey `span.bytes` (64 MiB by default) and the smaller call budget.
Charge retained tiles to managed document storage and only descriptors to draft bytes. A refusal states bytes
needed and available. Abort, stale revision, revoke or incomplete output releases scratch. Commit retains native
tiles while the image or history needs them.

`tx.add_asset(folder, input, mode)` returns a made media id for a managed copy or supported host link.
`MediaInput` is a brokered `FileRef` or an ordered sequence of brokered `FileRef` values, plus import
options. Options include the offered decoder, numbering order (ascending numeric, sorted name or as given),
frame rate and missing-frame policy (refuse or transparent placeholder). Reject duplicate indices and
ambiguity. Stable sorting uses supplied list order for ties. In the sequence case, validate every source grant.
`tx.relink(asset, input, expected)` takes the old digest from the admitted asset record. Recheck the old identity,
replacement stamp, interpretation, stream mapping, duration, layout and all affected uses. Refuse a stale digest
or incompatible replacement before changing any reference. Keep interpretation and proxy settings. Report an
incompatible alpha interpretation before commit and require explicit reinterpretation. Invalidate proxy
renditions, waveforms and analysis (§5).
Undo restores the original link. Retain managed bytes while history needs them.

For general entries use the [file broker](permissions.md#6-files-and-private-data). `cx.files().pick_open(filter)`,
`pick_save(filter, name)` and `pick_folder()` return scoped file or folder refs, or `None` on cancel.
Read with `FileRef::read(range)`. List and filter a granted folder with `FolderRef::list(page)`. The grant
controls recursion under `folder.depth` (32 levels). A save pick supplies a move-only `Destination` with only `name()`. `pick_output_folder()` separately selects a create-new destination root. Use
`cx.files().create(destination)` for its staged writer; it consumes the `Destination`. For an approved output location,
`cx.files().stage_folder(root, relative)` stages a new relative directory. Its `create(relative)` returns
a staged writer for a child file. Call `finish()` on every child before `stage.publish()` seals the set. For already published files use the [SDK mirror operations](sdk.md#78-files-clipboard-media). Copy by streaming a permitted
input to a permitted output. Review and publish through §5, under `file.read`, `output.review` and
`disk.reserve`. No absolute path argument, open
outside a grant, or raw directory mutation reaches the app.

## 11. A second document and another app

`CommandCx` can request a separately approved open document
chosen through the host. Reapply document policy and read scope. No enumeration of other tabs. A command has one write
destination. Pin both revisions and recheck both at commit. Acquire publication guards in host document order or refuse
when consistency cannot be proved. Cross-document copy exports a typed fragment, remaps local references and reports
losses.

A command or Job may select a new-document destination. Validate type, dimensions, units and colour mode first.
Build the initial native content privately. Publish only on success, with one undo group and no implicit disk save.

#### Workspace inputs

`workspace@1` is an offered input scope for a bounded set of sources. It does not expand
the single write destination. Freeze the authorized members and field masks at admission.
Page plain summaries, then resolve a permitted source within the same snapshot. Bind each
response, finding and anchor to its member and revision. The host determines whether the
authorized results cover the question. Give no count or skip reason for out-of-scope items.
Invalidate aggregates on changes to membership or any dependency, including absent optional
configuration that appears before commit. Restrict providers to their projections. A book
can own a native edit across its members only through an explicitly offered document operation.
Separate file outputs use the broker. See the [project checks](apps/craft-anything.md#check-coverage-and-reuse).

#### Private image work

A PhotoCraft command or Job chooses **one** destination. Open a blank image, fork an approved
snapshot, decode a picked native image privately or edit an embedded native source. Use the [SDK calls](sdk.md#77-family-calls).
The host gives the entry a private document with fresh local identities, a source-to-copy map
for admitted rows, no tabs, focus changes, hooks, recent files or autosave. Capture source
incarnation and revision, selection epoch, content generations and effective grants. A whole
layered clone needs whole-document scope and preserves unknown records and shared references
internally. A merged clone needs authorized final rendering and contains only the rendered
canvas with transparency. Require an explicit loss review for discarded data. No cross-document
handle reuse. For import, `init(spec)` creates that same blank destination in the supplied draft, only when no root exists. A blank image declares positive pixel dimensions, resolution with unit, mode,
depth and compatible profile or explicit untagged state.

Use ordinary image edits against the private revision. For a child, admit only a supported
embedded native image with a checked `ContentTarget`. Refuse linked, cyclic or nested sessions.
On acceptance recheck child revision, parent generation, affected uses, locks, read set and
grants under the parent commit guard. Encode the native child with its records before a single
undoable parent swap. Detach allocates a fresh source id. Updating all refreshes every affected
instance or none. No save by name, focus or child-window close. A detached copy instead ends
by adopting a new document, sealing a derivative for separate publication, or discarding.
Only one end is legal. No checkpoint makes private edits visible. On interruption drop private
work and restart the current item from its pinned source after explicit resume. Do not persist
a private handle in the cursor.

The host preflights an ordered conversion list on the detached copy. A reviewed plan pins input
revision, profile digests, dimensions, affected layers and loss list. Check again on use.

| Step | Meaning and refusal |
|---|---|
| Crop | Half-open integer canvas rectangle contained in the current grid. Specify retain or discard outside pixels. Translate layer, guide and mask origins together. Unsupported content fails before any change. |
| Flatten | Render visible layers once over a specified opaque tagged colour. Explicitly discard hidden layers only after review. Return one background layer. State the fate of saved channels and spots, refusing any unapproved loss. |
| Assign or remove | Change only the profile tag on compatible colour data. Never reinterpret alpha, masks, ink plates or identifier bytes. |
| Convert | On a single rendered layer, specify destination mode and profile, intent and black-point compensation. Require a known source profile. Unassociate colour, transform, then reassociate at the boundary. Reject unrepresentable hidden colour or auxiliary data. |
| Precision | For normalized integer output, require a named HDR mapping or refuse out-of-range values. Quantize once to the stated full range with ties to even. Optional deterministic dither is keyed by seed, absolute pixel and component. Never dither coverage or IDs. |

Reserve copy-on-write tiles, transforms, all live intermediates, undo and output under existing
compute, span and disk limits. Cancel at tile boundaries. A failed step invalidates the private
result. Each subsequent read sees the new private revision only after the complete step.
No conversion silently flattens layers or overwrites the original.

`transfer.offer` and `transfer.receive` exchange one immutable value. Bind a fresh host offer ID,
sender, recipient, schema version, byte
count, digest, expiry and loss report. Both apps confirm the same payload and named entries with the user. Consume once.
Revoke, mismatched digests or a closed recipient discard it. A separate destination transaction or explicit user import
applies the data. `transfer.value` (64 MiB) bounds the value. Larger hand-offs use files moved by the host.
Refresh uses a separate `DataLink` (§7.5). Each payload below needs its own bilateral offer
and author operation. Apply the [receipt rules](persistence.md#11-copy-drag-and-transfer) to
every release. Consumption survives lost replies and undo. Persist the adoption decision
with the destination change. A repeated ID can yield only status.

| Payload | Portable content |
|---|---|
| Text | UTF-8, paragraphs, runs, style table and explicit omissions using the shared Flow subset |
| Table | Typed values, row keys, column metadata, units, date system and error cells |
| Vector | Paths, winding, units, transforms, tolerance and embedded inert paint data |
| Media | Bounded pixels or samples, profile, channel layout and exact time base |
| Timeline | Clip spans, supported time maps and local references to included media |

No live handle, native id, path, token, executable formula, callback, code, grant or remote command crosses apps. A
missing dependency requires an explicit flattened representation or refusal. Clipboard supports
`text/plain` UTF-8 within `clipboard.text` (1 MiB) per fresh Copy or Paste gesture under directional
`clipboard` authority. Other formats require
an explicit offer. Show in Folder is a host button on a receipt. No guest reveal command exists.

### Static vector transfer

D136 narrows one Vector payload to `vector-paths@1`. Negotiate the profile, version, direction,
entry and build target at both ends. An L3 foreground command sends ordered **whole independent**
paths from a captured projection. The destination is a separately invoked foreground command.
The [SDK operations](sdk.md#78-files-clipboard-media) exchange a sealed value, never an open
document or an instruction to drive another app.

1. Freeze geometry, visible paint, units, transforms, ordering, source dependencies and generation
   under read authority. Encode path order, contour order, explicit closure, fill rule, anchor kind,
   finite f64 cubic points and absolute controls in document space, Y down, with a positive rational
   points-per-unit scale. Fold source transforms exactly once. Include one inline solid with tagged
   sRGB and opacity or no fill, no stroke. Include reviewed target origin, scale and geometric tolerance.
   Preserve even-odd versus nonzero winding and the relative orientation of holes under reflection.
2. Reject a partial selection, branch, mixed region fills, compound dependency, live appearance,
   unresolved asset, clipping ancestor or colour conversion the profile cannot represent. No silent
   flattening. A separately reviewed static conversion can be sent as a new offer. The receiving host
   previews its exact interpretation and losses. Charge the encoded value to `transfer.value`, geometry
   to `vector.segments` and both materializations to their memory pools before release.
3. Both hosts confirm the same immutable envelope including destination document, parent generation,
   insertion position, transform and profile, digest, byte count, expiry and grant generations.
   Recheck source stamp and both approvals at release. The receiver records consumption before
   exposing the value. Replaying the same request returns its status only. Loss of the acknowledgement
   means unknown until the receipt resolves. No automatic resend.
4. Convert through the agreed map once. Verify invertibility, finite results, contour topology,
   paint, transformed bounds and tolerance after native reconstruction. Allocate new identities in
   one destination draft, recheck target and approval before commit and return one undo group.
   The sealed content stays in host staging. Only the reference enters the draft. Charge decoded
   native storage and undo separately. On cancellation or failed adoption discard staging and keep
   the consumption receipt. Editing the source after release never refreshes the result. Source
   deletion, if wanted, is a separate user action.

Ordinary same-app fragments use [persistence §11](persistence.md#11-copy-drag-and-transfer).
Keep unsupported components, live widgets and tables out of this profile. In particular it
does not enable a service-backed handoff, a mapped 3D mock-up, motion hierarchy or editable
publishing story.

## 12. Headless operation

Every document operation accepts an explicit document, revision, target and clock without a window. Supply a synthetic
selection and view extent when needed. Never infer visible coverage without an authorized projection. A preview returns
an inspectable diff or rendering token. A pointer trace can exercise gestures without conferring user authority.
Prompt-dependent app commands return `NeedsUser` unless a permitted noninteractive branch exists. A typed
question from a running command can consume a valid recorded answer. The replay runner uses the same question and grant
checks as the UI.

Generate CLI `ops list`, `op <id>`, argument help, MCP tool schemas and reference docs from the same initialized
inventory. Preserve CLI aliases. The app authenticates control traffic with craft-libs `control` and `control-protocol`.
The guest never holds that connection. Pass the same request through the same dispatcher for every client. Apply
caller-specific exposure. Headless checker output carries diagnostics and proposed diffs. It cannot accept its own
fixes.

`batch@1` covers importers, exporters, commands and Jobs. Bind entry, input digests, approved targets, settings
and destinations. Reconcile receipts on retry. Stop on error unless a reviewed policy permits continuing. Apply §5
history and publication rules to each destination. User-started import and export run in the Job lane. Probes and
thumbnails run in the Provider lane. A render uses `tx.enqueue` and the same row id, pinned composition, events
and receipts as §7.1. Without reviewed batch coverage an unattended start returns `NeedsUser`.

## 13. Shared documents and web builds

On a shared document capture the native version frontier, role and lock set. Use the app's merge and undo model.
FigCraft validates instance structure, layout and live access on a private group before emitting its normal diff.
Replicate validated native changes, placement records and fallbacks. Never require another participant to execute the
plugin. Keep previews, grants, cursors, pending input and checker UI local. Preserve origin across peers to suppress
echoes. Reject concurrent writes to the same field unless the native merge proves intent preserved. A local undo targets
the entire originating group by accepted write IDs. [Revalidate the merged result and inverse](persistence.md#undo-and-shared-history),
including dependent lanes and assets. Preserve unrelated peer edits. If the host cannot guarantee that behavior, omit shared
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

### One operation per effect

Compare target and lifetime, authority, phase and direction, input and result schemas,
atomicity, failure and saved behavior. Two names lower to one registry row only when
all of these agree after explicit argument normalization. Generate SDK methods,
access checks, host dispatch and offer diagnostics from that row. Keep each entry's
required and optional positions fixed after descriptor generation (D173).

| Author action | Canonical route | Failure to test |
|---|---|---|
| Set a discovered property | Resolve the admitted schema key with `Schema::prop::<T>` and use `tx.set`. No separate untyped write. | Wrong type, opaque field or missing write scope fails before mutation. |
| Replace or adjust a selection | `tx.select` and `tx.adjust_selection` encode Replace, Add or Remove on `tx.select` under `common::SetSelection`. | A host lacking delta support must reject Add. Replacing a stale selection would lose another user's picks. |
| Change one or several manual ease sides | `ease_many` encodes one `motion.ease` list. | Two writes to the same side fail the list. |
| Watch a committed projection | `cx.watch` uses `events.subscribe` with the authorized topic filter in §4. | A hidden row produces no invalidation. |
| Read or patch notes | Both author methods are called `notes`. Read uses `audio.notes`. Edit uses `audio.patch_notes`. | A read-only declaration cannot change a shared pattern. |
| Read one picture or scan frames | `frame` and `frames` select point or range on `media.frames`. | Advance only by the returned count on a short page. A gap cannot become a duplicated frame. |
| Scan samples from a region or bound clip | `media.samples` returns `ReadState<AudioSamples>`. Preserve the input class, clock and authorized interval. | Substituting a region for a placement input fails the own-input check. |
| Stage the same edit for review or commit | Share the step schema. Check proposal, restricted import or direct edit authority at the enclosing boundary and on each step. | A provider reply cannot be replayed as a submission. |

Keep a list edit distinct if its admission, ordering or step charge differs from repeated
scalar calls. Validate every member. A wrapper adds no operation or permission row of its
own. Preserve every underlying scope check when several wrappers need the same operation.
For example, a generic layer constructor and an app's native null command can share a
draft helper. The latter still has its own defaults, command exposure and authorization.

The following are representative operation IDs. Write `name@major` in operation lists.
Kind and extension versions in manifests and offers also carry the minor.

| Operation ids at major 1 | Request → reply |
|---|---|
| `doc.selection`, `doc.query`, `node.get`, `doc.next` | Snapshot and typed projection or cursor → scoped page or fields |
| `events.subscribe` | Bound filter → subscription and base |
| `tx.validate`, `tx.preview`, `tx.submit` | Base, evidence, label, ordered ops → validation, preview or sealed submission |
| `tx.create`, `tx.child`, `tx.set`, `tx.link`, `tx.move`, `tx.delete`, `tx.duplicate`, `tx.select`, `tx.set_data` | Typed draft steps → declared result slots |
| `tx.set_placement_data`, `tx.placement_blob` | Checked value or sealed blob reference and placement → draft step |
| `tx.set_many`, `tx.keys_set`, `tx.keys_shift`, `tx.keys_scale`, `tx.keys_remove`, `tx.rows_write`, `tx.move_rows`, `tx.items_patch` | Typed list → one draft step |
| `tx.enqueue` | Render request → staged queue intent and typed draft row id |
| `motion.layers.create`, `motion.ease`, `timeline.trim`, `text.selection`, `table.fill`, `audio.notes`, `audio.patch_notes`, `catalog.items` | Family arguments → typed read or draft step |
| `app.effectcraft.layer.newNull` | Bound app operation → declared draft result |
| `findings.submit` | Provider reply requirement → reviewed findings. No callable import |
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

This costs two reads and one round trip. `doc.batch()` builds the engine's
[read envelope](engine.md#93-batching) over the declared operations. Each ticket binds its
batch, ordinal and result type locally. Validate the complete ordered answer before exposing
a value. Consume each ticket once. Reject foreign, duplicate or mistyped tickets. Respect
`query.batch` and the remaining call count. Every page still costs one read. Stage edits locally.
For large drafts send ordered chunks under one token with total size, step count and digest. Missing or reordered
chunks abort. No chunk publishes. Respect `wire.frame` (256 KiB per control frame), `wire.depth` (32 levels) and
`wire.spans` (64 spans per message). Pass larger projection or list bodies in spans.
Apply §5 draft and shape limits independently.

Verify the ABI before binding. Per entry and slot, check kind version, required extensions, required operations,
permission family availability, compute paths and limits in that order. Check operation and family versions, fields,
formats and semantic guarantees within the operation check. Named, versioned kind extensions are declared as
`type Ext = (Req<A>, Opt<B>)`. Access a required extension with `cx.require::<A>()` and test an optional extension
through `cx.optional::<B>()` before use. Its operations go through the same gate. Encode only the chosen version.
Recheck dynamic availability per call. See [offers and binding](kinds.md#15-offers-entries-and-binding).

| Code | Author action |
|---|---|
| `MissingOperation`, `Unsupported` | Inspect the binding report or use an explicitly negotiated branch |
| `Denied`, `NeedsUser` | Stop and surface the host explanation |
| `AnswerMissing`, `StaleAnswer` | Supply a permitted recorded answer or ask again in an eligible invocation |
| `StaleHandle`, `StaleSnapshot`, `StaleRevision`, `StaleAnchor`, `Conflict` | Reacquire permitted input and recompute |
| `WrongType`, `InvalidArgument`, `TimeRequired`, `OutOfRange` | Correct the request at the returned step and field |
| `Busy`, `Locked`, `Constraint`, `Unavailable`, `NotReady` | Show the editor's reason and leave state alone |
| `TooLarge`, `OverBudget`, `Cancelled`, `Failed` | Drop pending work and report the failed unit |
| `OutcomeUnknown` | Quarantine invalid results or reconcile the recorded outcome before retry |

Errors carry operation, optional zero-based step, safe field path and retry disposition. Never return private native
ids, paths, values or different errors for guessed and expired handles.

## 15. The adapter boundary

Use the [adapter's DocumentPort](adapter.md#26-documentport-the-document-model). The gate authorises `read`,
`begin`, each `stage` and `publish`. Validate the entire candidate inside the rollback boundary before publishing.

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

These excerpts use the [SDK contexts](sdk.md). Each operation must be present in the entry's `type Access`.
The [complete examples](sdk-examples.md) cover registration.

### A. Rename with a pattern

Inside `Command::run`, request `common::SelectedNames` and `common::SetName`. Pin the admitted handles while
collecting. Stop if a name is unavailable. One list numbers the whole selection in order.

```rust
let doc = cx.doc();
let nodes = doc.selection()?.nodes().page()?.collect_all()?;
let mut names = Vec::new();
for (index, node) in nodes.iter().enumerate() {
    let old = node.get(common::NAME)?;
    names.push((node.id(), format!("Item {:03} · {old}", index + 1)));
}
doc.edit(t!("number.undo"), |tx| tx.set_many(common::NAME, &names))
```

### B. Ease adjacent selected keys

Inside a command with `motion::SelectedKeys` and `motion::EditEase`, patch only the facing sides. The adjacency
check excludes keys separated by an unselected or hidden key.

```rust
let doc = cx.doc();
let mut page = doc.motion()?.selected_keys()?;
let mut keys = Vec::new();
loop {
    for row in page.iter() {
        page.pin_key(row)?;
        keys.push(row.clone());
    }
    match page.more()? {
        Some(next) => page = next,
        None => break,
    }
}
let mut patches = Vec::new();
for pair in keys.windows(2) {
    let (a, b) = (&pair[0], &pair[1]);
    if a.curve == b.curve && a.next == Some(b.id) && b.previous == Some(a.id) {
        patches.push((a.id, motion::Side::Out, motion::Ease::smooth()));
        patches.push((b.id, motion::Side::In, motion::Ease::smooth()));
    }
}
if !patches.is_empty() {
    doc.edit(t!("ease.undo"), |tx| tx.motion()?.ease_many(&patches))?;
}
```

Here `Ease::smooth()` means speed zero and influence one third. Require an offer that can represent it.
This example targets independent manual cubic sides. Reject an incompatible side, insufficient authority
or an oversized action as a unit. See [the key walkthrough](needs/checks/motion-contract.md#editing-keys).

### C. Find overlapping objects and offer alignment

Inside `DocChecker::check`, use `common::SelectedBounds` and `Propose<common::Translate>`. For a pair in one
space, touching edges have zero intersection area. The user sees the second object's proposed displacement.

```rust
let a = first.get(common::BOUNDS)?;
let b = second.get(common::BOUNDS)?;
if a.overlaps(&b) {
    let id = second.id();
    let shift = Vec2::new(a.x1 - b.x0, 0.0);
    let fix = cx.fix(t!("overlap.fix"), |tx| tx.translate(id, shift))?;
    let anchor = second.anchor(&[common::BOUNDS.key()])?;
    findings.push(DocFinding::warning("overlap", t!("overlap.message"), anchor).related(first.id()).fix(fix));
}
```

### D. A table function and a separate fill command

Register `square` through `Plugin::function`. It receives values only.

```rust
fn square(x: f64) -> Result<f64> {
    let value = x * x;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Error::invalid(t!("square.overflow")))
    }
}
```

A separate command has `table::ReadSelection` and `table::Fill`. Its access cannot flow into the function.

```rust
let doc = cx.doc();
let ranges = doc.table()?.selection()?.collect_all()?;
let [range] = ranges.as_slice() else {
    return Err(Error::user(t!("fill.one-range")));
};
doc.edit(t!("fill.undo"), |tx| {
    tx.table()?.fill(*range, table::Input::Number(table::Number::ZERO), table::Direction::Down)
})
```

### E. Ripple trim from a timeline handle

Inside `Tool::gesture`, `ToolCx` supplies the current viewport. `GestureTx` restates the edit from the base on
each update. Only release commits. The declared edit scope must cover the linked shift.

```rust
if g.phase == Phase::Cancel {
    return Ok(());
}
let clip = g.target.clip_out_edge()?;
let at = g.snapped_time()?;
tx.timeline()?.trim(clip, timeline::TrimEdge::Out, at, timeline::Ripple::Linked)
```

### F. Call EffectCraft by its generated binding

Declare `motion::ReadActiveComposition` and `layer::NewNullOp`. The native resolver checks the resulting layer
and any selection change before publication.

```rust
let doc = cx.doc();
let active = doc.active()?.ok_or_else(|| Error::user(t!("origin.open-comp")))?;
let comp = motion::CompId::try_from(active)?;
doc.edit(t!("origin.undo"), |tx| {
    layer::new_null(tx, layer::NewNull { comp, name: "Origin".into() })?;
    Ok(())
})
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
| Bulk access | Scan past the live handle budget by projection and by released pages. Verify one call per page, expired handles, explicit pins, final-row failures and byte charges for lists. |
| Jobs | Cancel mid-unit and keep committed work. Separately pause at a checkpoint, reopen and resume explicitly. Undo the run once without undoing intervening user edits. |
| Placement data | Use own data and bound frames with only their markers. Refuse another installation, a mismatched digest, an obsolete binding after undo and unbound frames. Share a blob on split. Race unrelated edits, retime and relink against commit. Reopen with the package missing. |
| Expressions | Drive a new pin from a new controller. Reject a forward reference and evaluated cycle. Compare sampled values and errors with single reads. Remove the function with and without a bake. |
| Motion copies | Copy a shared composition once. Rename controls, fit protected spans, reopen and verify all bindings. Preserve originals. Reverse an ease on unequal intervals. Reject colliding shifted keys. |
| Motion schema and selection | Walk fixed and extensible groups in order. Add an effect and edit the original by id. Enable remap and key its fixed child in the draft. Change focus and keep the captured selection. Reject a hidden or stale edit target. |
| Motion paths and text | Reorder a shape operator with its prior scope, rotate a feathered contour and edit mixed text styles. Reject a broken dependency, mismatched topology and unintended font substitution. |
| Queue | Fail after enqueue before commit. Expect no row. Change the document after acceptance and check pinned output, ordered notices and separately scoped file outcomes. |
| Raster and statistics | Compare isolated and composited crops with reference reductions. Change selection epoch, omit one tile and revoke before adoption. |
| Page and CAD | Reject an ambiguous split snap, changed stock, stale imposition and an unverified redaction. Refuse silent signing. |
| Data and fixes | Edit a linked range locally before refresh. Reorder formatted rows, invalidate a fork and apply a reviewed union containing conflicting list writes. Require no partial adoption. |
| App commands | Replay every allowed and denied fixture through guest, GUI, CLI and MCP. Vary named targets, defaults, nested aliases and policy version. Missing imports fail before a draft. |
| Cross-cutting | Race revoke against commit, replay a lost receipt, close the second document, replace media with equal-size bytes and undo beside a remote edit. Require a single ordered outcome. |
