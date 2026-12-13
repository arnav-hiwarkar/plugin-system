# D1 · The first SDK that can prove both pairs

13 December 2026 · Recommendation for independent review, Q3. No delivery gate changes here.

**Decision C · ship one API 4 kit in independently qualified profiles.** Take A's package,
guarded execution, authority, transactions, durable records and sink checks. Take B's
three initial kinds, narrow Rust traits and eager checker. Require both a graph and a
separate custom kernel. Freeze the package envelope, implementation pin and refusal rules
before adding author features. Let an older reader hold an independent newer entry inert.
An entry must never lose an output because a feature was optional when the author built it.

**Scope.** "Layer 1" below means the first SDK release surface. It spans host qualification
levels L0 (data), L1 (picture) and L2 (reviewed text). "Layer 3" means later session UI.
These are separate from the engine's internal crate layers. Local desktop files only.
The SDK can have a candidate before any app can replace its loader. An ordinary qualified
release also owes every replacement proof for that app. No 3-kind exception to that rule.

Evidence tags apply to the paragraphs and tables they introduce. **paper** cites the design.
**source** cites pinned code directly or via the named source trace. **measured** means the
commands and outputs in §10, or explicitly attributed W09 data. **hypothesis** marks proposed
contracts and unrun checks, including all changes to decisions. Paths in the text are relative
to [the system chapters](../../README.md) or the named checkout.

## 1. Why a third option

**paper** · [Goals](../../../goals.md) order correctness, proof in the app, capability, simplicity,
then measured speed. [Rules 1–3 and 21–24](../../../../RULES.md) require one system, parity,
shared code and a real EffectCraft consumer. [Migration steps 3 and 5](../../migration.md)
already say first kinds and fixtures. A's 65 kinds describe the destination. They need no
65-driver landing commit. [W07](W07-challenge.md) correctly challenges the initial surface.

| Discriminating case | What would fail | Decision C · hypothesis |
|---|---|---|
| Associated red 2 at alpha ½, neighbor alpha ¼ | B's seven calls and the SDK tutorial's straight highlights and maximum alpha describe another effect | Use the [paired arithmetic](../../compute.md#4-host-kernel-library) below. Preserve those tutorial operations for the later multiscale port |
| Same digest, one working effect, one unavailable panel | A works if the registry knows the panel. A's package-wide floor rejects both if the panel schema is newer. B omits panel schemas altogether | Read a fixed common envelope. Fully validate each executable entry. Keep higher-floor rows inert and report dependencies |
| Optional outputs, required saved depth | A set intersection alone loses a user's connection | Require the union of entry, placement and current consumer obligations from one implementation |
| Same package version, changed algorithm | B's singular implementation shortcut and a digest-free default both risk substitution. A's example EntryPin omits an explicit implementation | Persist exact digest, implementation, semantic profile and choices. Requalify without reselection |
| Pure checker submits a deletion | A exposes a mutable session and transaction builder. B's scheduling argument removes too much host work | No guest calls or edit right. The host gates projection and proposal, then runs one reviewed native transaction |

**hypothesis** · A smaller alternative was to freeze the whole panel schema in registry 4.0
and withhold the driver. That satisfies today's known panel. Adding one optional operation
from 4.2 to that panel still strands the glow on 4.0. Splitting the archive changes its
identity and fails the one-file case. The bounded entry envelope in §4 handles both ages.
It changes D179 and the C1005 installer rule before freeze. It needs independent review.
If that change is rejected, restrict the portability promise to packages wholly understood
by the oldest advertised reader and prove the exact panel vocabulary there.

## 2. The first surface and its gates

**hypothesis** · One generated registry, frozen codes and golden layout fingerprints. Register
the nine shape tags. Implement three contracts with positive and negative profiles. No
second SDK, import protocol, legacy reader for executable code or host-specific guest build.

| Public kind | Author can express | Kit must supply | Deliberately ineligible case |
|---|---|---|---|
| `raster.effect@1.0` | Single source, fixed extent, scene-linear associated RGBA32F, animated strength, host plan or independently registered tile kernel | Parameter schema, generated inspector, `anim@1.0`, plan validation, CPU channels/arithmetic/convolution, checked tile spans, reference comparison, placement and writer receipts | Schema-known `feedback@1.0` history entry on a stateless slot |
| `asset.preset@1.0` | Code-free checked values targeting a local entry | Immutable library and explicit apply through the same native draft, keys where qualified | Disabled, missing, incompatible or differently pinned target |
| `text.checker@1.0` | Selected paragraph, UTF-8 evidence, eager plain replacement as data | Read and proposal grants, filtering, throttling, checked review and native tracking, undo and reflow | Unselected story, missing proposal permission, ambiguous cut or stale review |

A profile names its required operations, inputs, outputs and limitations. Do not publish
an unrestricted kind whose mandatory core is incomplete. Define that minimum before
promoting @1. Richer modes need separate negotiated operations/extensions or a new major
if essential semantics change. The stub's names and version numbers are fixture values.
Use experimental major zero in development, then isolated stable candidates per D179.

**paper → hypothesis** · [Roadmap](../../roadmap.md) remains the qualification order.

1. Base, E0, D-read and R, then A through both real compositors. Independently build Kit
   with the exact consumer revision. [W08 §0](W08-allocation.md) and [W10](W10-base.md)
   identify clean kit 7c9c70be34e1 and no clean video link. Archived 85982bb is unsuitable.
   Check dependency closure, actual locks, features and all guest workspaces. A local Git
   resolution experiment does not prove either application builds.
2. E1 packages the preset, spatial graph, distinct custom kernel and understood but
   unavailable history entry. Preserve and Trust precede E2 enablement. E3 proves isolation,
   interruption and a headless sample. Include the step 33 runner at first code use.
   Keep the gate, wake-driven cancellation, storage fences and adverse tests from steps
   9–12. This proposes slicing out general Job and file drivers from the dependency of
   E2. Record their tests as outstanding, withhold their offers and keep replacement blocked.
3. E4 proves both compute paths including an actual SIMD kernel. Draft precedes E5 private
   edits. E6–E8 prove real stacks, stamps, blobs, export, denial and recovery. Freeze one
   archive with its content/module/transport hashes and independent planes. F0–F5 repeat
   it on clip and adjustment in FilmCraft, with fresh grants. Repeat both on the same
   release kit and guest if anything changes. A panel or designer trial uses another digest.
4. After E3 allow private text driver experiments with synthetic inputs. The official
   Text gate still follows F5, including the EffectCraft text-layer L2 consumer, writable
   WordCraft fork, local Preserve, Trust, Draft and runner, DesignCraft L1 object proof
   and both editors' L2 history/output checks. The working WordCraft mirror is read-only.
5. Keep the ordinary launch exclusive. A replacement build registers only the kit.
   Compare against separate baseline builds. Release and remove old routes only after
   parity, adverse cases and independent app reviews. Keep the 17 archive fixtures as
   source porting references. Never load API 3 binaries or run two systems together.

## 3. Typed author API

**measured** · [Author types](D1-stub/src/author.rs), [both glow implementations and
DoubledWords](D1-stub/src/examples.rs) and [registration](D1-stub/src/negotiation.rs)
compile together on stable Rust. Signatures below omit bodies and module qualifiers.

```rust
pub trait Params: Default { const LANES: &'static [&'static str]; }

pub trait RasterEffect {
    type Params: Params;
    fn plan(p: &Self::Params, source: Image, g: &Graph) -> Result<Image>;
}
pub trait RasterKernel {
    type Params: Params;
    fn run(p: &Self::Params, tile: Tile<'_>) -> Result<()>;
}
impl<'a> Tile<'a> {
    pub fn into_parts(self) -> (usize, &'a [Pixel], &'a mut [Pixel]);
}
impl Graph {
    pub fn channels(&self, image: Image) -> [Plane; 4];
    pub fn constant(&self, k: f32) -> Result<Plane>;
    pub fn arithmetic(&self, op: Binary, a: Plane, b: Plane) -> Result<Plane>;
    pub fn sum3(&self, a: Plane) -> Result<Plane>;
    pub fn pack(&self, channels: [Plane; 4]) -> Image;
}
pub trait TextChecker {
    type Params: Params;
    fn check(p: &Self::Params, para: Paragraph<'_>) -> Result<Vec<Finding>>;
}
impl<'a> Paragraph<'a> {
    pub fn text(self) -> &'a str;
    pub fn edges(self) -> (Edge, Edge);
    pub fn anchor(self, range: Range<usize>) -> Result<Anchor>;
}
pub struct Finding {
    pub evidence: Anchor, pub rule: &'static str,
    pub message_key: &'static str, pub fix: Replace,
}
pub struct Replace { pub at: Anchor, pub with: String }

let video = [
    Entry::effect::<Glow>("glow"),
    Entry::kernel::<CustomGlow>("direct"),
    Entry::preset("half"),
];
let text = [Entry::checker::<DoubledWords>("doubled-words")];
```

**hypothesis** · Keep one `Plugin` collection in author order and one `export!` shim.
These arrays illustrate its typed rows. Hide raw descriptor construction from authors.
`Entry` is data, with no required author trait. Static methods remove constructor/state
ambiguity. Derive schema and conversion via `#[derive(Params)]` in production.
The mock declares lanes manually and models the keyable `strength` as `Unit`, finite
0 through 1, default 0.5. Register stable IDs, defaults, types, ranges, units, interpolation,
animation flag and locale keys once. Use typed choices and checked unit conversion as needed.
No authority in a parameter, including after preset load. No path-valued File shortcut.

Preserve [SDK R1–R8](../../sdk.md#2-design-rules-of-the-sdk). The three pure traits have
no document context. A trusted descriptor generator derives the read/propose pair from
the checker contract and animation from the declared lane. Optional typed ports and
explicit operation requirements are separate. Adding `Opt<Frames>` to a future input
set cannot declare an extra output, grant or shader. Retain typed `Access` and `Req/Opt`
on richer session/port contracts. New contracts add registration rows and separate traits,
never new mandatory associated types to these traits. Seal extensible SDK records behind
constructors/accessors before release. The mock exposes fields for negative test data.

**paper + measured** · The [coverage fixture](../../../redesign/pair/README.md#coverage-fixture-v1)
uses threshold 1 and radius one delivered sample at every scale, zero outside the source.
For each associated channel sum nine positive excesses in row order, multiply by strength,
divide by nine and add to base. Output alpha is `a + (1-a)*clamp(max(added_rgb),0,1)`.
`sum3` lowers to the unit-tap 3×3 convolve operation. No new glow opcode. The graph
returns a typed output. The guest never touches its pixels. Check bounds, topology, halo,
work, span arithmetic, maximum reply and typed output coverage before allocation/commit.
The mock evaluates a single window for a graph. A real driver plans once per request.
The kernel gets output width, tightly packed input with one-pixel halo and disjoint output.
Validate dimensions and exact written extent. Refuse nonfinite values and emission at
zero alpha. Compare masked results once outside each effect. Keep other alpha semantics
as new profiles. [C2](C2-authoring.md) separates this lowered request from editable recipes.

## 4. Package and version contract

**paper** · Follow [engine §§2–3](../../engine.md) and [tooling §§2–3 and 11](../../tooling.md).
A project has `Craft.toml`, locked Cargo inputs, Rust source, locales and optional preset
sources. `craft-ext pack` runs check/build as needed. Guard descriptor extraction on the
author machine with no host services. Static data entries need no execution. Reopen via
the installation verifier. Compare two clean locked builds, descriptors, content indexes
and ZIP bytes. Supply new/check/build/test/pack/inspect/validate/offers/pin/run and
measurement receipts for the first gates. A dev profile never inherits installation grants.

```text
coverage.craftplugin
  locales/en.toml
  plugin.json
  presets/glow/half.craftpreset
  wasm/coverage.wasm
```

The checker has its own file. Data-only files omit Wasm. Allow declared inert assets.
Use one validated `craft-wasm-1` module if present, one memory, `craft_abi`, `craft_alloc`,
`craft_free`, `craft_call` and optional build-only `craft_descriptor`. Fixed SIMD, no WASI,
shared memory, relaxed SIMD, thread, network or arbitrary imports. A session sibling can
require the sole `craft.host_call` import. Link it to a fatal Forbidden stub in any pure
instance, including initialization. A disabled sibling acquires no rights. A trap latch
discards even a later success. A physically incompatible module fails shared verification.
The panel example assumes the same supported module profile, revision and resource ceilings.

Deterministic regular-file ZIP in path byte order, fixed attributes and DOS epoch. Bound
archive and expansion independently (512 MiB each), members (4,096), member (256 MiB),
module (64 MiB), manifest (1 MiB) and depth (32). Verify headers, ranges, CRC, sizes and
hashes while streaming. Reject traversal, aliases, links, collisions, extra members,
duplicate keys, unknown common fields, nonfinite values and precompiled payloads.
Staging is atomic and private. Use immutable verified bytes under lease at load.

- Manifest has format 1, api 4, wire_min, SDK semver, reverse-DNS ID, exact package
  version, name, description, license, locales, optional help/categories, code member path,
  profile, ABI revision 1, maximum memory and ordered entries. Members index every file
  except plugin.json by canonical path, uncompressed size and SHA-256.
- Each entry has stable local ID, kind@major.minor, entry state version, name/category,
  apps/slots, variants, compute paths, layouts, needs, input and output roles, profiles,
  required/optional extensions, operations and permissions with scopes, params and layout
  hash, state/data schemas, migration sources, fallback, member references, proposed uses.
  Freeze Wasm order first, then native-only and data rows sorted within each. Keep operation
  indices required-first then optional, including unavailable positions.
- A bundled `.craftpreset` uses `craft.preset` v1, name, pin, schema, semantic profile,
  values, state, stages. In the first values profile refuse unsupported state or stages.
  Only the enclosing verified target may use a null digest. Fill it from the verified
  archive before extraction or application. Recheck target independently and apply once.
- Compute identity over **all** regular files including the exact manifest, per engine §3.3.
  Hash the concatenation below. The manifest contains no self hash. ZIP SHA-256 is transport
  evidence only. A digest identifies content and grants nothing.

```text
SHA256("craftplugin/1" || 0x00 || u32le(file_count) ||
       concat_in_path_order(u32le(path_byte_count) || path_utf8 ||
                            u64le(uncompressed_size) || sha256_raw(file_bytes)))
```

**hypothesis · explicit D179 amendment.** Put each kind-specific record inside a bounded
`contract` value. Freeze the strict common entry header including ID, kind, display key,
dispatch position, exact `entry_min`, member references, proposed flags and typed local
edges (mandatory use, optional UI association, inert preset target). Keep `wire_min` as
the maximum of the common floor and every entry floor for full understanding. The common
grammar is fixed by format and API. New common semantics require a new supported envelope.
Compute each entry floor over **all its own schemas**, including optional, transitive
operation and layout definitions. Resolve cross-entry dependencies separately.

An older host validates every common header and every byte/index, but never interprets a
higher-floor contract. It shows an inert row with required reader version. No resource,
operation, activation, permission, migration or target lookup may originate in that row.
Disallow executable extension mechanisms in opaque metadata. Inspectors report coverage
as partial. A newer reader must fully reverify before activation. Unknown declarations
inside an allegedly understood contract, inconsistent floors, invalid common references,
cycles in mandatory execution, hidden/declared experiments on a validated release path
or shared code hazards are package errors. Major zero and declared proposals anywhere
remain developer-only. The publishing verifier must understand every row. An older host
cannot attest to undeclared experiments inside opaque bytes and must never claim it did.
Preserve original bytes. Never install a rewritten subset under the same hash.

## 5. Negotiation is a pure function followed by live admission

**hypothesis** · Generate the same binding code for `craft-ext` and host. Keep SDK semver,
archive version, installer format, ABI/revision, registry, kind/extension versions and
entry schema independent. Rust breaking changes require a new SDK major. Compatible
defaults may raise a contract minor. New mandatory behavior requires a new kind major.
Preserve old readers and frozen operation numbers. O2 support windows remain provisional.

1. Verify §4. Match the API and descriptor revision exactly for code. A registry minor
   can read earlier schemas within its major. Validate optional declarations even on a
   host that never offers them. A reservation does not define a schema.
2. Compute one effective offer revision per app/build/target from qualified slots,
   installed evidence and actual facilities. Filter app range, requested slot, kind name,
   equal major and offered minor ≥ requested minor. Record a reason per refused route.
3. For each candidate in that slot, independently require every required extension with
   compatible version, required operation major, permission availability, path, phase
   layout, resource ceiling and mandatory sink. Pick first compatible color alternative
   in declaration order. No merging Wasm preview with native writer or combining slots.
   Store available options and unavailable operation indices **per candidate**. Check
   required dependency closure, direction, profiles and bounds. Data has no executable.
4. At use require every output promised by the entry, saved connections and current
   consumer. An optional feature is optional only while no such obligation needs it.
   Reject incompatible port, layout, validity, count, extent or producer. Validate actual
   outputs again before delivery. A missing optional operation reports Unavailable.
   It cannot become another operation by shifting an index.
5. For new work prefer the qualified portable candidate. Materialize all semantic choices.
   For a saved use filter by the exact pin before selection. Never use a retry list.
   Recheck current approval, device, generation, dependency and dynamic capacity, then
   seal one result to this call. Bind again on offer changes. Never widen a live lease.

**measured** · [Negotiation tests](D1-stub/tests/proofs.rs) cover these worked cases.

- One file in dispatch order `designer:ui.panel@1.0` requiring registry 4.2 and
  `glow:raster.effect@1.0` requiring 4.0. The 4.0 host lists row 0 as Registry and
  leaves row 1 at index 1. It enables glow and stages the expected (½,0,0,½) sample. A 4.2 reader with only
  the raster slot reports NoSlot for the panel and reopens the same pin. Give glow
  a mandatory edge to the panel on 4.0 and get Dependency. A cycle fails verification.
- A 1.0 slot offers anim, preview and writer, lacks `outputs@1.0`. The author says
  `uses=[outputs@1.0]`. A main-only use binds with Outputs unavailable. A required
  depth plane fails MissingOutput even if the host advertises the extension but lacks
  the port. With a qualified port, plan omission fails BadOutput. Save the optional
  depth choice there and reopen on the reduced host. Exact resolution fails MissingPin.
  A main-only placement still reopens. The stub uses a Boolean depth witness. Real ports
  require the depth plane and its validity channel per [kinds §2.1](../../kinds.md).
- Add a native candidate to a later offer. When preview and writer are split neither
  binds. With both complete, a saved native choice stays native even if Wasm appears
  first. Losing the native route leaves it unavailable. The fixture exercises candidate
  selection only. The first execution layer refuses native activation.

## 6. Host adapter and authority

**measured** · [Host](D1-stub/src/host.rs) and [review](D1-stub/src/review.rs) implement
the following small in-memory seams. Host traits are trusted adapter interfaces. No
adapter method crosses into the guest.

```rust
pub fn negotiate(package: &Package, host: &Offer) -> Result<Vec<Binding>>;
impl Binding { pub fn reopen(&self, pin: &Pin, slot: &str) -> Result<Candidate>; }
pub trait RasterHost {
    fn window(&self) -> Result<Window>;
    fn stage(&mut self, pixel: Pixel) -> Result<()>;
}
impl Attempt {
    pub fn new(required: &Placement) -> Self;
    pub fn render<E: RasterEffect + 'static>(&self, entry: &mut Installed,
        placement: &Placement, host: &impl RasterHost, params: &E::Params) -> Result<Sample>;
    pub fn stage(self, entry: &Installed, placement: &Placement,
        sample: Sample, host: &mut impl RasterHost) -> Result<()>;
}
pub trait TextHost {
    fn selected(&self) -> Result<Paragraph<'_>>;
    fn accept(&mut self, entry: &Installed, review: Review,
        reflow: impl FnOnce(&str) -> Result<()>) -> Result<()>;
}
impl Story {
    pub fn check<C: TextChecker + 'static>(&self, entry: &mut Installed,
        params: &C::Params) -> Result<Vec<Review>>;
}
```

**hypothesis · shipping signatures.** The test double handles one window and one story.
Keep the same boundaries for native stacks and threaded stories. Move context into
sealed borrowed requests. The kit issues the following host-only tokens. A checked
projection contains guest bytes and a host-private inverse map. A `Commit` consumes
one reviewed edit and its generation fence. A `Stage` is private to an output attempt.

```rust
pub trait AppAdapter {
    type Draft;
    fn offer(&self) -> Offer;
    fn resolve_picture(&self, request: PictureRead<'_>) -> Result<BoundPlane>;
    fn selected_text(&self, request: SelectionRead<'_>) -> Result<Projection>;
    fn draft(&self, base: BaseRevision, edit: CheckedEdit) -> Result<Self::Draft>;
    fn settle(&self, draft: &mut Self::Draft) -> Result<NativeDiff>;
    fn commit(&mut self, draft: Self::Draft, permit: Commit) -> Result<WriteId>;
    fn consume(&mut self, output: SettledPlane, stage: &mut Stage) -> Result<Consumed>;
}
```

Generate only the traits for offered capabilities. Split the illustrative interface by
picture, text and common native edits. No default-success implementations. `CheckedEdit`
covers placement create/reorder/key/bypass, preset apply, explicit upgrade and reviewed
replacement. A native adapter translates coordinates, occurrence identity, masks,
tracking, reflow, history, save roots and writer callbacks. Kit code validates the
shared wire, grants, resource accounting, offer, terminal errors and receipt chain.
An app cannot construct `Consumed` from a success flag. Mint it when the writer reads
the immutable producer plane through the stage. Check actual tile and sample coverage.

**source → hypothesis** · Critical adoption points at the clean revisions.

| Checkout and path | Behavior read | Required proof |
|---|---|---|
| EffectCraft c365cc90aa69, `crates/render/src/pipeline.rs:906–916` run_effect_stack and `crates/engine/src/session/edit.rs:52–104` edit_inner | Missing registry specs fall out of filter_map. Cloned project/state can publish via same_content and merge history | Account for every occurrence before filtering. Require failure identity even when the next effect succeeds. Prevent a state-only change or an unrelated gesture from merging away |
| FilmCraft 05825bc05f5a, `crates/project/src/track.rs:234` has_standard_effects, `crates/render/src/plan.rs:260` gpu_chain and `mask.rs:189` apply_effect | Both detection and GPU list require a definition. Mask mixes original and processed pictures | Preserve unknown items before routing. Explicitly decline direct shortcuts that omit a plugin. Mask once, sample below adjustment and leave the upper sentinel alone |
| WordCraft 286aa1442625, `crates/doc/src/para.rs:41–43` rev and `crates/engine/src/cmd/edit.rs:853–912` replace_all/replace_found | Cache revision skips serialization. Replace All scans stories and filters protected matches. Tracking uses selection and paste | Issue an independent commit generation. Delete the exact space and repeat via a constrained native tracked primitive. One occurrence, one undo, no search |
| DesignCraft 3352c3c78dcb, `crates/engine/src/cmd/text.rs:163–208` story.replaceRange and `crates/engine/src/lib.rs:1151` Session::edit | Byte bounds and UTF-8 checked, ranges adjusted, candidate installed at closure success | Complete reflow and dependent changes privately before the single swap. Inject an ordinary failure after mutation. Check document, selection, journal, undo and redo |

See [W05](W05-effectcraft.md), [W06](W06-filmcraft.md), [W11](W11-runtimes.md) and
[W12](W12-text.md). W11 traces a CLI process without desktop registration. Both CLIs
need the same qualified resolver and real negative controls. Existing runtime seams
are evidence for replacement tests, never permission to add another loader.

### Authority and compute

**hypothesis** · Use D115 guarded Wasmtime for ordinary desktop work, including startup,
allocation, call and cleanup. Arm before entry, bound host work independently, take a
single elapsed deadline through queues, and retain all charges through unwind. Validate
ABI and operation phase, exact buffers, checked spans and reply capacity before calling.
Share immutable compiled modules. D116 permits disk reuse only from a host-authenticated
immutable snapshot matched to the exact module and engine configuration. Otherwise
compile locally. Never trust code caches in a file or document.

Separate authority from work. Key mutable state by installation, digest, implementation,
entry, app/profile/session, live document, audience, placement, origin, input/output
scope, projection and grants with generations. A change in admitted region, time or
channel changes authority. A worker's subdivision inside identical scope need not.
Choose disposable instances for one-shot selections and initially for custom calls.
Reuse an allocator with fresh initialized stores only after isolation checks. A warm
mutable pool additionally owes the D117 identity and purity checks. Prepared rules, if
added, are immutable and keyed by entry/digest, validated settings and exact dependency
and policy identity. Never cache selected text as public prepared state.

For display and export key content by full pin, evaluated values, dependencies, stage,
source bytes/revision, grid, sample time, quality, profile, mask, channels and output
choices. Recheck authorization on cache hits. Bind each plane to attempt, occurrence,
grid, time and exact producer sequence. Require one complete consumed set before broker
handoff. Dispatch success alone cannot settle a writer. On loss before D192 handoff
discard stages and leave prior destinations intact. After durable handoff reconcile the
admitted set including sidecars by operation identity, keep only recovery materials,
stop new items and never replay later imports or publish another item on stale authority.

### Scoped proposals and transactions

**hypothesis** · A checker is a projection-only Provider under D30, D145 and D190. Require
both `document.read(selected body text)` and `document.propose(text.ReplaceRange)`.
Never expose `document.edit`, nodes, files, neighboring bytes, a guest transaction or
a callable fix. Read committed visible text only. Exclude composition, hidden, protected
and generated content before counting or copying. Split at omissions without sentinels.
For DesignCraft coalesce admitted frame windows by occurrence. Never equate a frame
break with a paragraph end. Start tracking in top-level stories where supported.

Bind each reply to the original entry, rules, document incarnation, commit, audience,
projection, selection, grant, composition and layout generations. Host owns exact
byte-to-native map and legal cluster stops. Return evidence for both words. `the the`
means evidence 0..7, replacement 3..7 with empty text. `été été` uses 0..11 and 5..11.
One ASCII space, alphanumeric words longer than one scalar and ASCII case folding are
fixture rules. A cut is never positive edge evidence. If either exposed edge lacks
proof, withhold the finding. Never expand a grant to complete a word.

Validate every finding and edit, including relationship to evidence, legal endpoints,
language/style requirements, protection and bounded strings. Enforce 128 findings per
page, at most 8 alternatives and 32 edits per alternative. Fail over-budget replies
without truncation. The first profile uses one eager replacement. Defer lazy resolution
to a separate pure phase using the original live lease. A queued result must pass the
same checks at delivery, resolve, review and acceptance.

Build a detached native draft, validate all derived edits and show the exact diff.
Keep live state, autosave, exports and observers on the base. Authenticate a fresh
single-use action over that diff. Recheck every generation, expected bytes, unchanged
surroundings, protection, tracking policy and dependency before committing under the
coordinator. One native swap settles document, selection, tracking, history and events.
Refuse hidden side effects, merged tracked revisions, ambiguous formatting or unexpected
page growth. A dismissal, cancellation, stale grant or ordinary reflow error discards
everything. Undo and redo restore recorded data and advance safety generations. An
intervening disjoint edit invalidates first-profile acceptance too. Never remap by text.

## 7. Lifecycle, persistence and recovery

**hypothesis** · Use separate binding, durable decision and transient call state. This
avoids multiplying states for a withdrawn slot, several running tiles and an update.

```text
verify → installed off → eligible disabled → enabled → running → enabled
                 ↘ unavailable(reason)         ↓           ↓
                        rebind ← suspended or revoked ← retire
                           enabled or running → disable → off
               update A → retain A and stage B with a new decision
              remove A → close admission → retire leases → removed A
```

| Transition | Durable effects | Volatile effects and refusal |
|---|---|---|
| Install and bind | Verified immutable digest directory, installation ID, version, index generation. Decision off per app/profile/entry | Inspect and resolve without executing code. No autorun at open. Unknown or absent slot keeps reason and inert contribution |
| Enable | Record explicit enabled choice, reviewed scopes, refusals and resource grants against exact identity | Recheck eligibility, dependencies and trusted action. No sheet for scoped input-only glow. Assets register data. Compile lazily. No implicit sibling |
| Begin, finish, cancel | No live token persisted. Keep host-private crash marker while work is admitted | Seal one permit and one attempt. Complete once or discard. Cancel closes publication, interrupts and drains. Retire failed instance. Normal cancellation leaves enabled decision |
| Disable or revoke | Persist off or revoked scope and advance generation before acknowledgement | Fence pending work, reviews, derived cache access and mounts. Required loss suspends. Optional loss retires affected work and rebinds narrower. Reapproval creates fresh authority |
| Fault, restart | Keep quarantine reason/counters and unresolved recovery identity | Never silently retry on another implementation. Crash startup checks markers. Retry requires fresh qualification and existing approval. Restore no instance or pending fix |
| Update | New digest beside old. Revalidate sole predecessor and existing target choices. Default off without verified continuity. Keep denials, off and suspension. Only approved unchanged/narrower intersection may carry | Rebind independently. New/wider rights need review. New-use default changes no open pin or running call |
| Remove | Tombstone then clear installation decisions, private data and leases after registered sessions retire. Keep only required publication recovery | Announce dependencies before removal. Withdraw contributions and stop releases everywhere affected. Reclaim bytes after leases drain. Reinstall starts off |

One coordinator per app/profile joins GUI and headless admission with revocation and final
publication. Fail closed when unreachable. Check input provenance before merging events.
A protected host sheet requires exclusive focus, hit testing, accessibility and rendering
across windows. Suppress guest surfaces that could overlap. Withhold approval without
proof of isolation. Preserve inert dock place keys now [C1](C1-ui-journey.md). A restored
place or approved panel cannot activate a sibling. No guest network, catalogue, launcher,
local service or device dependency. Reopen and run offline from verified local bytes and
current local decisions. No prompt via headless commands or automatic download.

**paper → hypothesis** · Extend [PlacementV1](../../persistence.md#2-the-placement-record)
before freeze. Per document store stable occurrence ID, owner and bypass outside the
framed record. Store package ID, exact version and content SHA-256, entry ID, kind
version, state version and semantic profile. Add a required implementation key
`(variant, member identity, dispatch path, semantic revision)` and selected output
bindings. Member hash can be derived from the verified digest and unique member key.
Never persist transient runtime IDs or a GPU adapter name. Save defaults materialized,
seed, values, whole animation lanes and stable key IDs, retired params, refs, private
bytes, typed data version, blobs and stamps, unknown extensions, fallback and display
metadata. Save no grants, executable, live handles, findings or pending reviews.
The accepted text survives as native content even when the checker is gone.

Copy creates a new occurrence, move preserves it. Guard every old-reader entry point,
backup, folder, autosave, repair and cleanup path before rewriting. Preserve opaque
records and their dependency closure through unrelated edits. Refuse unsafe down-save.
On missing, disabled, corrupt or incompatible resolution show the original identity
and exact reason. Keep a marked source in preview or a valid stamped rendition under
kind policy. Block unresolved final output. Offer explicit local restoration of the
exact file, reapproval, bypass, bake from a verified source or reviewed upgrade. Never
auto-select a newer or same-version replacement.

A placement upgrade requires a single direct source projection by pin and profile,
validated mapping of every lane and reference, explicit private conversion where
declared, reviewed differences and current target authority. Block unqualified converters.
Recheck source occurrence generation and target at acceptance. Commit once. Undo/redo
restore exact records even if a digest disappeared. Neither runs migration nor grants
access. Leases protect active documents and history. The effect of an explicit uninstall
is visible on next resolution. Document save has its own guarded stage, visible/durable
outcomes and recovery distinct from the authoring transaction.

## 8. Errors and refusal tests

**hypothesis** · Keep the engine's numeric namespace (1–63) and generated domain codes
(64 upward). Keep guest rejection, host failure and install/binding status distinct.
A trusted report carries stage, package/entry, placement, route, attempt, host code,
safe message key and recovery action. Never echo raw paragraph text, paths or secrets.

| Failure class | Examples | Result |
|---|---|---|
| Verification | Malformed archive, shared ABI mismatch, bad index, false understood floor | Reject stage without altering installed state |
| Negotiation | KindVersion, ExtensionMissing, MissingLayout, MissingOutput, NoVariant, Dependency | Keep contribution inert with reasons. Never render a partial result |
| Authority | Forbidden, Denied, NeedsUserAction, Retired, StaleHandle | No disclosure or commit. Renew only through trusted host flow |
| Domain and history | InvalidInput, TooLarge, Protected, StaleRevision, NoMigration | Reject whole request. Reproject and review on fresh evidence |
| Runtime | BadMessage, BadBuffer, BadOutput, Trapped, Panicked, OverBudget, Timeout | Drop instance and result, retain charges until disposal, quarantine per policy |
| Scheduling | Busy, NotReady, OutOfMemory, Cancelled | Bound retry only on a fresh eligible request. Cancel propagates through host work |
| Delivery | Lost coverage, DraftFailed, destination changed, interrupted switch | Discard private stage before handoff. Reconcile already handed-off set by journal |

Validate the entire status-selected reply and all spans. Treat a fatal import failure as
terminal even if the guest ignores it. The stub's single Error enum represents cases,
with no production wire numbers. See [D174 and D185](../../decisions.md).

**hypothesis · release refusals still owed** in addition to the measured tests below.

- Substitute code after verification, forge descriptor spans or call the panel import
  under glow. Demand zero release, no stale binding and no authority after restart.
- Seed a marker under a wider grant, change one projection, entry or document and test
  the next fresh instance. Cancel during initialization and a host wait. Prove reclamation.
- Fail the first occurrence and succeed the second. Then succeed both and feed the wrong
  tile, draft, previous frame or earlier plane to a real writer. Compare decoded controls
  in each host. Revoke around handoff and interrupt a sidecar switch. Verify recovery.
- Reopen missing, resave, copy, repair and restore on every root with old-reader controls.
  Change only key identity during upgrade review. Block stale acceptance and retain redo.
- Change only the first word, a disjoint edit, tab or IME state during review. Check zero
  stale marks. Track one deletion, undo, redo and reopen without the checker. Preserve
  style, fields, protected objects and PDF output. Require rollback after failed reflow.

## 9. Growth and losses

**measured** · `later_transition_is_a_registry_and_offer_addition` appends a 4.1
`raster.transition@1.0` schema and cut route using the existing graph path. A 4.0
reader reports Registry. A 4.1 host accepts the new row and returns identical old glow
bindings. No negotiation branch knows the word transition. This proves registration
and binding only. The mock has no binary codec or timeline.

**hypothesis** · Add `trait Transition { type Params: Params; fn plan(p: &Self::Params,
pair: FromTo, g: &Graph) -> Result<Image>; }` and its builder row. Register chronological
ports, two source clocks, exact span, progress and treatment direction. Host supplies
both sides or explicitly negotiated empty edge. Refuse missing media. Use [D131](../../decisions.md)
orientation once. At midpoint with A=3, B=7 and quadratic interpolation expect 4 forward,
6 reversed. Test endpoint outside the half-open span separately. Append registry IDs,
generated SDK, driver and offer tests. Keep engine calls and frozen layer-1 schema bytes.
Promote only after EC overlap and FC cut proofs, golden bytes and old/new reader matrix.

**paper → hypothesis** · [API 3 inventory](../../migration.md#1-starting-state) identifies
17 archived workspaces, 22 effects, 10 panels, seven commands, three tasks and one tool.
These were not in-app qualifications. Keep each behavior as a replacement gate.

| Absent from the initial slice | Return criterion in the migration plan |
|---|---|
| Full plan library, GPU acceleration, guest WGSL, draws and advanced raster, generators, temporal, mask, aux and scene inputs | Steps 18–19, 25–29, hardware and software parity, separate Lumen digest. Unresolved scene/geometry routes stay explicit blockers |
| Panels, overlays, designer controls, pointer tools, hooks, timers, menus and shortcuts | Session actor, action tokens, retained UI, view and event drivers, steps 22–23 and 26–30. Require inert restoration and gesture cancellation |
| Document commands, motion edits, file and media reads, private store and tasks | Typed access, broker, families, transaction and Job drivers, steps 11–12, 20–21 and 31–32. No raw-file or mixed-scope bypass |
| Native helper, complete debugging, dev reload and CLI workflows | Steps 33–35 with independent replay/containment gates. No in-process native fallback |
| Library acquisition, pre-install preview and launcher/catalogue behavior | Step 36 and separate approval for distribution work. Pre-install preview still needs an equivalence test. No date or automatic return of parked services |
| Binary/API 3 compatibility and unsafe shortcuts | Intentionally never return under Rules 1–2. Port useful behavior from source. Preserve inert document data |

Later families share the same operation registry. Add Commands, Views, Tools and Hooks
with session imports, Jobs with checkpointed units, Elements with fallback and transfer,
audio with pinned streams and deadlines, and further Processor, Provider and Asset kinds
with their own drivers. New scheduling primitives require explicit engine review.
Do not promise that adding audio is just another schema. No layer-1 package gains calls.

### Objection verdicts for the ledger

| ID | Recommendation · hypothesis | Evidence and decision boundary |
|---|---|---|
| X1 | Accept a narrow first SDK, reject a reduced replacement | [Migration §10](../../migration.md#10-ordered-migration-steps) already stages first kinds. The measured partial-alpha test defeats the proposed seven-call shortcut. Preserve all replacement gates |
| X2 | Accept pure eager check. Allow experiments after E3. Retain official Text after F5 | [W12](W12-text.md) source shows native review and layout duties. Measured clipped-edge and rollback controls pass in the mock only |
| X3 | Conditional. Coordinates are work within identical admitted scope | [W09 M2](W09-runtime.md) measured first-call frame shares projected at 7.01% on demand and 3.59% pooled. Both dirty-page stresses failed. Pool storage, preserve D117 |
| X4 | Trial pinned fuelled Wasmtime for synthetic replay. Keep D115 for live and replay pending parity | [W09 M1/M4](W09-runtime.md) measured worst median fuel/epoch 1.03568×. Interactive wasmi cost cannot settle replay independence. Require divergence, first differing sequence, exhaustion, NaN and migration tests against an independent evaluator |
| X5 | Scope claims to exact entries, profiles and offers | W07's 16/22 is a paper classification including a conditional reuse and a separate port. Require actual byte equality for the two pairs. A compatible Command could travel too. No whole-shape guarantee |
| X6 | Require a complete final route for each advertised target | D159/D196 and measured split-sink refusal. A GPU-less writer needs a qualified equivalent under the saved profile or explicit refusal. No global CPU twin rule for GPU-only targets |
| X7 | Correct the estimate and measure before revising the target | [Adapter lines 1840–52](../../adapter.md) prose conflicts with its table. L2 with helpers EC 2,240 and FC 2,170, without 2,900 and 2,680. L3 with helpers EC 2,510 and FC 2,440. Count all handwritten integration sites and report shared/generation separately |

## 10. Reproduction and limits

**measured** · archbox, Linux 7.3.6-arch1-2 x86_64, rustc 1.99.1 and Cargo 1.99.1.
[Source](D1-stub/Cargo.toml) copied from `~/.cache/craft-plan/D1`. Run there with
`TMPDIR=$PWD/tmp`, `CARGO_TARGET_DIR=$PWD/target/verified` and `RUST_TEST_THREADS=1` exported.
Each Cargo build was limited to 295 seconds. Selected output from `verified.log` follows.

```text
cargo fmt --all --check
exit 0
timeout 295 cargo test --offline -j 1
    Finished `test` profile [unoptimized + debuginfo] target(s) in 2.31s
running 20 tests
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
timeout 295 cargo check --offline -j 1 --target wasm32-unknown-unknown
    Checking d1-stub v0.1.0 (/home/ash/.cache/craft-plan/D1)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.29s
timeout 295 cargo clippy --offline -j 1 --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.60s
```

**measured · falsification** · Separate scratch copies, unchanged [tests](D1-stub/tests/proofs.rs).
For each name use `CARGO_TARGET_DIR=$PWD/target/$name timeout 295 cargo test --offline -j 1 --manifest-path "$name/Cargo.toml" --test proofs`.
Each `$name/output.txt` recorded exit 101, 19 passed and exactly one failure.

| Copy | Deliberate defect | Failing test |
|---|---|---|
| drop-depth | Skip the depth obligation in candidate selection | optional_extension_cannot_erase_required_depth |
| change-pin | Replace exact pin comparison in Placement::resolve with same_line | update_and_missing_recovery_cannot_switch_implementation_without_review |
| break-stage | Remove the expected-to-consumed placement comparison | writer_rejects_an_earlier_placement_and_a_retired_grant |

A fourth copy ran `timeout 295 cargo check --offline -j 1 --manifest-path undeclared/Cargo.toml --test illegal`.
Exit 101. `Graph::temporal` and `Paragraph::commit` gave E0599. Registering DoubledWords as
a RasterEffect gave E0277. These are negative controls, excluded from the passing crate.

The dependency-free stub models trusted fixture data, fixed grants, one call per entry,
one required sibling edge per row, one depth port, local TypeId dispatch checks and
in-memory generation identities. No TypeId crosses the wire. Its edit lock tests a readable
range protected from writes. No actual privacy filter, grapheme engine, tracking, concurrent
broker, durable store, package parser, SHA implementation, proc macro, SIMD, executable
Wasm guest, app or real writer was built or qualified. The target check type-checks the
library. All app proofs, owner decisions and independent review remain open.
