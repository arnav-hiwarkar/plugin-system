# Documents that use plugins

12 December 2026 · Design specification. Nothing in this chapter has been built yet.

Revision 2 · 13 December 2026 · Includes [Q16](plan/README.md#decision-log) on native slot identity.
Applies D24–D26, D32, D51, D54, D56–D61, D64–D65, D67, D71, D73–D77, D82,
D83, D86–D88, D96–D97 and the persistence fixes in D99. The 12 December pass applied D103, D106, D109 and D110,
author-facing names as [sdk.md](sdk.md) spells them, the fallback rows [kinds.md](kinds.md) asked for, and limits by
the names and values of [limits.md](limits.md) section 14.

This chapter specifies [spine §9](00-spine.md#9-documents-that-use-plugins).
The kind names come from [Appendix A](00-spine.md#appendix-a-kind-names-version-1).
The evidence is the [app inventory](research/app-seams.md), [kit audit](research/kit-audit.md),
[EffectCraft audit](research/effectcraft-audit.md), [prior art](research/prior-art.md) and
[paired format study](../redesign/pair/formats.md). The app inventory is a source trace.
The [reader examples and acceptance matrix](research/persistence-review.md) distinguish
source predictions, isolated library observations and tests still required in each host (D168–172).

## 1. The rules in one page

A placement is one use of an entry, such as one glow in one layer's effect stack.
The host owns the placement, its stable ID, position, parameters, animation and fallback.
The package store owns the immutable package. The local profile owns enablement and grants.
The placement pins the exact package. Its state and fallback travel with the work.

1. **Add.** In EffectCraft, the editor adds Soft Glow to a layer from an enabled
   `raster.effect` entry. The host checks the binding and creates a fresh placement ID.
   It captures the package ID, entry ID, versions and digest, and materializes all defaults.
   The editor animates Radius. The timeline and inspector edit the same track by parameter ID.
2. **Save.** The native effect stack stores the placement in order. The record contains the
   pin, Radius keys, seed, private bytes, saved name and icon, and a fallback rule. If the user
   has saved a rendition, its media is an ordinary document asset with verified coverage.
   Save the last committed state with the app's atomic writer. The store supplies no metadata
   to this write. Autosave takes the same snapshot.
3. **Reopen.** The app shows saved or cached results and runs no guest code, even for an entry that is already on.
   Code can run at the next evaluation, only for an entry already on in this app and profile. A document cannot turn
   an entry on. If the package is absent, the app shows Soft Glow as missing,
   with its keys. The canvas can show the saved rendition or the layer with the effect
   bypassed. Final rendering blocks if the requested output needs the glow and has no valid
   final rendition. Edits elsewhere and another save keep the full placement.
4. **Reopen where only a newer package is installed.** The pin still names the earlier
   digest. The Plugins window offers the exact package and lists the newer candidate.
   Both are local facts. No matching release is selected on the document's behalf.
5. **Use the original or upgrade.** Restoring the exact approved package makes it available
   for the next admitted use. Alternatively, the user chooses Upgrade, reads the difference,
   and accepts a checked conversion. The host stages a declared conversion on a
   copy, then commits the new pin and state in one undo step. Undo restores the old record
   even if its package is absent.

An app can open, inspect, edit unrelated content, save, and recover with an empty plugin store.
A forward reader preserves well-framed unknown records and reports which output uses them.
A first-generation reader that would discard the records must refuse editable open of the
new native format. The format gate applies to autosave, backups, folders, templates and
history revisions as well as the main file.

Preview fallbacks keep work readable. The kind decides which substitutions are acceptable
for a specific output. A failed render, print or copy cannot pass as a successful one.
Bake and Freeze are explicit edits. Each has an undo record and a defined scope.

## 2. The placement record

### Identity and ownership

Each placement lives once as a bounded, versioned `StoredPlacement` value in its native node, ordered slot or dedicated native attachment. The native owner controls identity allocation, copy, move, undo and write policy. An ordinal records current order only.
The app may use a persistent native identity, such as EffectCraft's property group UID, as
the placement ID if it is unique in the document and survives every supported save route.
Allocate durable placement IDs for stacks whose items currently use an ordinal.
IDs are document-local. Copy allocates new IDs. Move keeps them. History restores them.
A placement is distinct from a live engine instance, and a shared source has one placement
even when several nodes refer to its output.

Use structured fields for identity and one validator for package IDs and entry IDs in the
manifest, on disk and in the resolver. The spelling `com.example.paper/soft-light` in the
spine is a display form. The package field holds `com.example.paper` and the entry field
holds `soft-light`. The kind name contains its dot and the record holds its major version as a separate integer.
Property paths also use typed segments in memory. Labels, punctuation and longest-prefix
matches have no part in resolution.

| Version or identity | Meaning |
|---|---|
| Native format version | App file grammar and the old-reader write guard |
| Placement record version | Portable placement grammar |
| Kind version | Version of the callable kind contract |
| Entry state version | Version of the input schema for values, animation, references and private state |
| Placement data version | Independent schema version of the typed data a session writes for the Processor |
| Package version | Full immutable manifest version string, including build metadata |
| Package digest | SHA-256 of the verified package content index |
| Semantic profile | Stable kind profile for any negotiated semantics that affect authored output |

A kind can define a default semantic profile. Materialize its ID and version when adding the
placement, so new app defaults cannot change old work. Device, module cache path and runtime
instance identity are local. A release can keep its entry state version while changing the
algorithm. It still gets a distinct package digest. API version is package metadata and is
checked from the exact package before use.

**Model dependencies (D123).** The package digest pins the consumer's declared graphs, pack digests,
helper descriptors and edges. In `refs` record each selected external model as `SavedRef::External`
keyed by local asset ID with its exact pack digest and model role. Validate against that manifest.
Pin optional selection as well. Never save a path, a tensor handle, approval or the pack bytes.
Include the selected set, transforms and source revision in rendition and Job input fingerprints.
A removed pack or changed selection invalidates dependent work. Keep references and fallback on open
and save. Offer local restoration of the exact dependency. Upgrading a pack needs a matching new
package pin and explicit placement upgrade. On transfer recheck eligibility in the destination.
A completed native layer, caption or other baked edit remains usable independently of its generator.

### Rust shape

The shared format crate owns the bounded codec and fallible ownership check. The native owner holds the four-field frame and native slot data such as an effect mask, clip envelope or field style. The kit interprets known payloads. Preserve the original payload bytes when the value is untouched, including when the kit can interpret it.

```rust
pub struct StoredPlacement {
    id: PlacementId,
    bypass: bool,
    record_version: NonZeroU32,
    payload: RecordBytes,
}

pub struct PlacementV1 {
    pin: EntryPin,
    entry_state_version: NonZeroU32,
    semantic_profile: ProfileVersion,
    seed: u64,
    params: BTreeMap<ParamId, SavedParam>,
    retired_params: BTreeMap<ParamId, SavedParam>,
    refs: BTreeMap<RefId, SavedRef>,
    opaque_state: StateBytes,
    placement_data: Option<SavedPlacementData>,
    placement_blobs: BTreeMap<String, SavedPlacementBlob>,
    author_records: BTreeMap<StoredAuthorKey, AuthorWrite>,
    fallback: Fallback,
    display: MissingDisplay,
    extensions: BTreeMap<ExtensionId, RecordBytes>,
}

pub struct AuthorWrite {
    write: WriteId,
    value: Option<StateBytes>,
}

pub struct EntryPin {
    package_id: PackageId,
    entry_id: EntryId,
    kind: KindVersion,
    package_version: PackageVersion,
    package_digest: Sha256Digest,
}

pub struct KindVersion {
    name: KindName,
    version: NonZeroU32,
}

pub struct SavedParam {
    value: ParamValue,
    animation: Option<Animation>,
}

pub struct Animation {
    clock: ClockId,
    keys: Vec<StoredKey>,
}

pub struct StoredKey {
    id: KeyId,
    time: RationalTime,
    value: ParamValue,
    ease_in: Vec<Ease>,
    ease_out: Vec<Ease>,
    interpolation: Interpolation,
    roving: bool,
    label: Option<KeyLabel>,
    muted: bool,
}

pub enum SavedRef {
    Node { id: StoredNodeKey, contract: NodeContract },
    Asset { id: StoredAssetKey, digest: Sha256Digest, role: AssetRole },
    External { digest: Sha256Digest, role: AssetRole, label: PlainText },
    Unbound { contract: RefContract, label: PlainText },
}

pub struct SavedPlacementData {
    data_type: PlacementDataTypeId,
    version: NonZeroU32,
    asset: StoredAssetKey,
    digest: Sha256Digest,
    source_stamp: Option<SourceStamp>,
    stale_reason: Option<StaleReason>,
}

pub struct SavedPlacementBlob {
    digest: Sha256Digest,
    source_stamp: Option<SourceStamp>,
    stale_reason: Option<StaleReason>,
}

pub enum StaleReason {
    Relinked,
    UpstreamChanged,
    Retimed,
}

pub struct SourceStamp {
    inputs: BTreeMap<PortId, SourceStampInput>,
}

pub struct SourceStampInput {
    rendition: Sha256Digest,
    source_range: SourceRange,
    time_map: TimeMap,
}

pub struct Fallback {
    rendition: Option<SavedRendition>,
    measured: Option<MeasuredFallback>,
}

pub struct MeasuredFallback {
    size: LayoutSize,
    baseline: LayoutLength,
    ascent: LayoutLength,
    descent: LayoutLength,
    accessible_text: PlainText,
}

pub struct SavedRendition {
    content: RenditionContent,
    coverage: RenditionCoverage,
    inputs_digest: Sha256Digest,
    quality: RenditionQuality,
}

pub struct MissingDisplay {
    name: PlainText,
    icon: SavedIcon,
}
```

`params` holds mergeable values and animation by stable parameter id. The host treats `opaque_state` as one whole
replacement. Encode empty bytes when the entry declares no opaque channel. This includes the saved `Audio::State`. It never merges bytes within it.
Validate any combined edit as one group (§13).

`placement_data` identifies a typed, versioned value subject to `placement.value` (16 MiB per placement).
The host keeps the value in a native asset outside the frame and includes it in the placement's dependency closure.
The asset and its type and version survive save when the package is absent or the entry is off or incompatible.
The entry declares the type and its blob names at registration with `.data::<T>()` and `.blob(name)`, and adds
`.source_keyed()` when the data is indexed by source time ([sdk.md §5.14](sdk.md#514-job-and-placement-data)).
The Processor reads the committed input with `cx.data::<T>()` in `PlanCx`, `PrepareCx` and `RunCx`. A session
entry reads it with `placement.data::<T>()`. `cx.data_state()` gives the status in `PlanCx`, `PrepareCx` and every
session context. It returns `DataState::{Fresh, Stale(StaleReason), Missing}`, and `StaleReason` is `Relinked`,
`UpstreamChanged` or `Retimed`.

A session entry with `common::OwnData` in `type Access` can use `tx.set_placement_data` and write named placement
blobs. Inline writes with `tx.set_placement_data` also count toward the draft. The entry can edit parameter values
and published parameters on those placements. The gate checks that the placement belongs to the same
package digest and installation and still has the bound live generation. These writes need no `document.edit` grant. With `common::OwnFrames` the gate allows
reads only from inputs bound to an own placement, without `media.read`: picture frames and audio sample frames, in
order. The consent sheet describes this access in plain language. Other document edits and media reads keep their
usual grants.

`author_records` holds the state of an `element.widget`: one sub-record per author, the entry's `Widget::Record`
value, keyed by the app's stable document-local author key. Replace a value whole. Only an explicitly
declared host type can be interpreted. The map is empty for every other kind. §13 defines ordering.

For `public-choice@1` pin the question and options as host-owned profile data in `extensions`
under that profile ID. Store the question as plain text and the ordered options as unique
`id.name` keys with plain labels. Charge the encoded table to `placement.extension.bytes`.
A live value is the UTF-8 key, a cleared choice is a deletion. Validate the map against this table
even without installed code. An unknown profile remains inert. Keep profile data in the input digest.

`Fallback` always exists. A null rendition selects the kind's built-in fallback in §4. Inline fields and anchored
objects carry measured size, baseline, ascent, descent and accessible text as host-readable data. Native layout
uses those values on open without running the entry.
A newly authored Element must commit with an initial validated rendition. A later edit
can retain that rendition as stale when its input or coverage changes.
`RenditionContent` is one of `raster`, `audio`, `notes`, `geometry`, `values`,
`text`, `display_list`, or `table`. Except for inline plain text, the tag carries stable
document asset IDs with a digest, or a map of output port IDs to those references.
The kind registry enumerates legal tags and required outputs for its contract. Each rendition
has `coverage` with typed selectors for extent, interval, output ports and target profile.
Display-list renditions use the SDK's `Target::{Screen, Print, Plot}` and cover only their stated target.
A static rendition covers the named target and has no time selector. A sampled rendition uses
the host clock and a half-open interval, plus sample rate or exact frame grid.
The kind's surface profile identifies color, alpha, precision or channel layout where relevant.
`quality` is `draft` or `final`. The host assigns it when capturing the rendition.
`inputs_digest` is the fingerprint in §4. The fallback asset is saved even when stale.

`SavedIcon` is `generic` or bounded inline `rgba8` with width, height and bytes.
The host always adds its own status badge. It draws the saved name as plain text.
Registered localized names can change without changing the saved label or the pin.
Document fields never carry a grant, handle, OS path to open, code to discover, or known
metadata that needs a guest parser to decide where a placement lives. Private bytes are data.
The host exposes opaque entry state only to the exact admitted entry or its authorized migration. Placement data
follows its own typed input and migration contracts.

`StoredPlacement.id` is a nonzero u64 allocated by the app, with checked exhaustion.
`StoredNodeKey`, `StoredAssetKey`, `StoredAuthorKey` and `ClockId` are native identities through a host mapping.
The document API's live `NodeId` handle is issued only after the host resolves a stored key.
Entry, parameter, choice, ref and port IDs and blob names use lower ASCII identifiers subject to
`id.name` (1–64 bytes). They start with a letter and continue with letters, digits, underscore, hyphen or dot.
Use the manifest's dotted namespace validator for package IDs, subject to `package.id` (3–128 bytes).
Package version uses the manifest's SemVer grammar and `package.version` (128 bytes).
Keep the whole version text when comparing a pin.
Runtime indexes, slot positions and resolved handles stay outside the record.

### Named placement blobs

A session entry opens `tx.placement_blob(placement, name) -> BlobWriter`, calls `write_page`, and calls
`finish` to stage the reference. The name is one the entry declared with `.blob(name)`. Commit validates the
complete blob and publishes the reference with its pages as one native edit. A new blob of the same name replaces
the old reference at commit. Dropping the draft leaves no reachable content. Blob bytes travel by reference in the
draft. Use a native mask node for painted masks.

`blob.bytes` bounds the saved representation. The writer is local to one draft. It may
buffer adjacent pages in order and flush a contiguous group as one input span, subject
to available memory, `span.bytes` and the declared page sizes. Each broker submission
costs a host call, including open, each flush and finish. This is one streaming write
operation per group, never a read batch. Reserve remaining calls for the draft and any
checkpoint. A failure discards the private stage. No writer crosses a checkpoint.
For example, 4,096 pages require 128 flushes at 32 pages per group. With a single page
per flush the Job cannot finish that write in one unit even if the document quota fits.

Pages are immutable. The host hashes the decoded bytes of each page with SHA-256. A blob's digest hashes its
manifest, a canonical JSON object (§2) with `length` as a decimal byte count and `pages` as its ordered page
digests. Equal page digests share one verified page in the managed store, including across blobs. Every page
except the last has `blob.page` (1 MiB) of bytes. The host checks that page lengths cover the declared length
exactly. A reader uses the byte offset to find the page and validates any page it reads.
A session entry reads through `cx.blob(name) -> Blob`, using `len` and `read(range)`, at most `blob.page` (1 MiB)
a read. A Processor binds a range during `plan` with `g.blob(name, range)`. The host supplies that range as a
buffer input of the step, up to `span.bytes` (64 MiB). For audio, `.blob(name)` requests the named input at preparation. `cx.blob(name)`
reads only its preloaded bytes. An absent blob stays absent. The whole input must fit one ordinary span and the combined reservation before arm.
Never fetch missing pages from a processor. Use the streaming contract for sample banks.

Copy or split within a document creates a placement that refers to the same blob digest. Replacing a blob on
either placement commits a new reference and reuses any equal pages. A copy to a different document imports the
manifest and missing pages into that document's store. The destination can open the copy on its own.

For `data.document` (1 GiB per package per document), sum the decoded lengths of distinct referenced pages for
that package in the saved document. A repeated page counts once in that scope, including across placements and
versions. In a catalogue, count each item separately across all its saved recipe versions. A shared page counts
in each item or package that uses it even when the store keeps one physical copy. Retained undo and recovery
generations pin their pages until pruned. The quota counts the current document's references and saved versions,
while disk admission accounts for those retained generations too. Check quota when committing or restoring a
revision. The user may raise it through a prompt that states the size.

The document lists plugin data by package with sizes and, in a catalogue, by item. **Clear** removes the selected
package's typed values and named blob references in that scope, including from saved recipe versions. It is an
undoable native edit. The host reclaims pages after the last reference in saved content, undo or recovery history
is gone. Pins, parameters and saved renditions stay in the document.

An absent blob manifest or page makes the requested data `Missing`. Preserve unresolved references, badge the
affected placement and apply the kind's §4 fallback if the evaluation requires those bytes. The editor can show
a saved preview with its status. Final output still needs a qualified rendition or another §4 result. A missing
page cannot stand in for a page of zeroes.

### Source stamps for analysis

Analysis keys address source time. An analysis Job may read the whole bound clip in source order through
`common::OwnFrames`. For [audio](sdk.md#bound-audio-clip) stamp the exact union of covered ranges.
Never turn a gap into coverage by storing only the outer endpoints. Stamp beat mapping when used.
For analysis values and blobs the host saves the source stamp from the inputs used to produce the data. It records
the source rendition fingerprint, analyzed source range and time map used to resolve placement time to source time.
With several inputs the stamp covers every analyzed input. Data with no source dependency has an absent stamp.
The rendition fingerprint covers the resolved source binding and its upstream dependencies used by the analysis.
The stamp is host data and also survives copy, save and undo.

| Timeline edit | Stored analysis |
|---|---|
| Split | The new placement copies the value reference and stamp and shares the blob. Each side reads the covered source times for its span. |
| Trim | Keep the data valid and restrict lookups to the resulting span. |
| Slip | Keep the data valid and look up the newly exposed source times. Unanalyzed times have no result. |
| Move | Keep the data valid. The position changes while the source keys stay the same. |
| Retime | Keep the data valid when the entry declared `.source_keyed()`. Resolve times through the current map. Otherwise mark it `Stale(Retimed)`. |
| Relink | Mark it `Stale(Relinked)`. |
| Upstream change | Mark it `Stale(UpstreamChanged)` when an input used for analysis changes. |

An uncovered source time is `Missing` for that request. `Stale` retains the original bytes and reports the cause.
The host badges the placement and preserves stale state on save. The plan reads the state and decides: use the
data, pass the input through, or draw a notice. The host does not choose for it. A rendition captured from stale
or missing data carries that validity in its fingerprint (§4), so it cannot pass as a result of fresh analysis.
The host compares the current input stamp for a Job result with the one captured at the start of that run,
for the same target generation, exact pin and source request. Compare and commit together. An unchanged stamp permits adoption even
after unrelated edits, subject to the normal target, quota and authority checks. A changed stamp refuses that
unit's commit with `Conflict`. The run keeps its last checkpoint and the placement keeps the data committed up to
it.

### Canonical bytes

The frame has four fields, `id`, `bypass`, `record_version` and `payload`. Its layout
is frozen. The tagged native slot says the frame is a Craft placement. The payload for
version 1 is UTF-8 JSON. JSON and XML wrappers encode those bytes in standard padded base64.
This keeps untouched payloads, including future payloads, independent of the outer serializer.

- Objects use field names in snake case, ordered by the UTF-8 bytes of the unescaped key.
  Maps use the same order. Keys sorted by time use an array. For other arrays, the schema
  fixes order or declares sort keys. Reject duplicate object keys at any nesting level before
  constructing a map. Reject duplicate keys at one time, duplicate key IDs within a track and
  duplicate placement IDs within one document.
- Emit no extra whitespace or byte order mark. Quote strings with double quotes. Escape the
  quote and backslash with a backslash, and U+0000 through U+001F as lower-case `\u00xx`.
  Emit other Unicode scalar values directly. Preserve text without Unicode normalization.
  Reject invalid UTF-8, unpaired surrogates and trailing data.
- Every fixed field is present. Use null for an absent optional value and empty maps for
  empty collections. The canonical integer JSON tokens are the u32 version and size fields.
  All u64 and i64 values are shortest decimal strings with no sign on positive values or
  leading zeroes. SHA-256 is 64 lower-case hex digits, with no prefix.
- `ParamValue` has `type` and `value`. The registered type defines the value shape.
  Boolean uses a Boolean. Integer uses an i64 string. Finite scalar uses 16 lower-case hex
  digits of its IEEE binary64 bits. Use positive zero for zero and reject nonfinite input.
  Arrays of components use the same scalar encoder. Units, space, alpha semantics and legal
  domain come from the entry schema and kind's typed value contract. Text carries a string,
  choice carries a stable option ID and a reference carries a `RefId`. Use the reserved
  `none` type with a null `value` for an optional value that was explicitly unset.
  Point, vector and color values are arrays of scalars of the declared dimension. Use
  tagged, independently versioned payloads for structured values such as curves and
  gradients. Preserve their point and stop IDs. The kind schema fixes their field sets.
- `RationalTime` is `[numerator,denominator]` with decimal strings, an i64 numerator
  and positive u64 denominator, reduced to lowest terms. Zero is `["0","1"]`.
  `clock` identifies the native placement clock and its kind, such as clip source seconds
  or beats. Order keys by exact time. Native engine tick conversion must be exact for a live
  write or approved as a visible conversion before commit.
- `StoredKey` is the authored row backing [the SDK's Key](sdk.md) under D127. Store the persistent
  key identity behind the handle, time, value, `ease_in` and `ease_out` arrays, interpolation,
  roving, label and muted bit. The SDK's saved link to a key cannot substitute for that row.
  Use the [motion schema](document-api.md) for the two modes, temporal continuity and auto flags,
  optional spatial tangents and their flags. Each ease stores speed and influence as scalar
  bits. Preserve signed component speeds or the one spatial speed, including on flat segments.
  A hold side has an empty array. Preserve palette identity and colour for indexed labels.
  Muted keys remain in the ordered track. Validate neighbours in the evaluated subsequence.
  Unsupported semantics leave the track inert and byte-preserved. Refuse a lossy live write.
- Inline byte strings use standard padded base64, with zero unused pad bits and no whitespace.
  The outer binary wrapper carries the payload bytes directly. The writer validates
  canonical form for version 1 it constructs. An older reader retains unknown bounded
  payloads as bytes without interpreting or re-encoding them.

| Value | Version 1 JSON fields |
|---|---|
| `ProfileVersion` | `id`, `version`. Kind metadata declares the ID and the nonzero u32 version. |
| `SavedRef::Node` | `type: "node"`, `id`, `contract`. The ID is the adapter's stable native node key serialized as UTF-8 and scoped to this document. |
| `SavedRef::Asset` | `type: "asset"`, `id`, `digest`, `role`. The ID is the adapter's stable native asset key scoped to this document. |
| `SavedRef::External` | `type: "external"`, `digest`, `role`, `label`. The label carries no locator authority. |
| `SavedRef::Unbound` | `type: "unbound"`, `contract`, `label`. Keep the expected node contract or asset role and the last known identity as a display hint. |
| `SavedIcon` | `{"type":"generic"}` or `type: "rgba8"`, `width`, `height`, `bytes`. RGBA8 uses uncompressed straight-alpha sRGB in row order and exactly `width × height × 4` bytes. |
| `SavedRendition` | `content`, `coverage`, `inputs_digest`, `quality`. |
| `SavedPlacementData` | `data_type`, `version`, `asset`, `digest`, `source_stamp`, `stale_reason`. The native asset holds the typed value. A stale reason is null or one of `relinked`, `upstream_changed`, `retimed`, and requires a stamp. |
| `author_records` | Canonical author key to `{write, value}`. `write` is the host's immutable native write key as a canonical string. `value` is base64 or null for deletion. Both keys fit `placement.native_key`. Duplicate keys or a reused write with different content are invalid. |
| `SavedPlacementBlob` | `digest`, `source_stamp`, `stale_reason`. The digest refers to the ordered manifest in the document's managed store. The stale reason uses the same tags and requires a stamp. |
| `SourceStamp` | `inputs` keyed by input port. Each input records `rendition`, `source_range` and `time_map`. The host records exact ranges and maps in the declared clock. |
| `MeasuredFallback` | `size`, `baseline`, `ascent`, `descent`, `accessible_text`. Size, ascent and descent are finite nonnegative lengths and baseline is a finite length in the same layout space. Text uses `placement.fallback.text` (64 KiB of UTF-8). |
| Rendition `content` | `type` plus `text` for inline text, otherwise `type` plus `assets`, a map from port ID to `{id,digest,role}`. A single-output kind uses port ID `main`. |
| Rendition `coverage` | `profile`, `ports`, `extent`, `time`. `profile` names a kind-defined surface profile, `ports` is an array of covered IDs sorted lexically, and the kind supplies the shape of `extent` or requires null. |
| Coverage `time` | Null for static data, otherwise `clock`, `start`, `end`, `step` in the declared clock. All times use reduced rational pairs and `step` is positive. The interval is `[start,end)`. |

The record version fixes this outer grammar. Kind versions fix vocabulary such as
node contracts, asset roles, extent coordinates and buffer layouts. Asset, node and author keys
serialize in their native format's canonical key form with `placement.native_key` (128 bytes each). A parser
must validate the required type tag and checked ID forms before attempting to bind them.
The native slot supplies the current position. The frame supplies the persistent placement ID even
when its payload is unknown.
When the kit cannot read its payload header, use a generic icon and the slot's local
caption, keep the entire payload, and apply Block if any output depends on it.

Evaluate adjacent active keys with the outgoing side of the first and incoming side of the second.
The last active key holds. With no active keys use the base value. Reordering other lanes keeps key IDs.

| Carrier | Frame embedding | Managed blob store |
|---|---|---|
| Flat native JSON or XML | JSON stores the `craft_plugin` frame object. The ID is a decimal string, bypass is Boolean, record version is u32, and payload is base64. XML stores the same frame in the `urn:craft:document:plugin:1` namespace. Match the URI and reject child elements and duplicate attributes. EffectCraft's generic JSON-to-XML transport carries the unchanged JSON frame fields through its existing XML types. | Use the document's atomically managed native media bundle, bound by its manifest to the file revision. A flat-file route without that bundle requires the portable bundle to carry blobs. |
| Native archive, including ZIP with JSON or XML members | The native owner contains the frame or a required link to its archive part. | Keep manifests and pages in the native resource table as archive members indexed by digest. |
| Self-contained binary project | Use a length-delimited frame. The header is u64 placement ID, one bypass byte with value 0 or 1, then u32 record version and u32 payload length, all little endian. The record contains exactly that many payload bytes. | Store manifests and pages in the project's managed asset section. |
| Native folder or catalogue | The project or item revision manifest owns the frames and their asset links. | Store manifests and pages in the folder's managed assets or the catalogue's managed media store. Commit the member and item links with the revision. |
| Portable bundle sidecar | When the source cannot carry records, keep its bytes and put frames, placement data and fallback assets in the bundle. Bind the sidecar to the source digest and each placement to its native owner. | Store manifests and pages as managed bundle members covered by the sidecar manifest. |

A detached archive part is allowed when the native owner holds one required link to it.
Reject missing frame links, duplicate owners, or conflicting inline and detached payloads.
Fallback media uses the native asset table with the host's container limits. A format with nowhere to keep bulk
media can carry the kind's pass-through or simple inline fallback where §4 allows it.

Validate the bundle manifest, source digest and owner mappings before applying sidecar records.
A mismatch is an unresolved attachment. Retain both byte sets for repair. An app-owned document sidecar kept
outside a bundle (PdfCraft, §14) follows the same rule and is paired by verified document lineage and last saved
revision. A missing or invalid blob member
uses the named blob fallback above once the sidecar binding is verified. For a signed PDF the bundle leaves
the signed bytes intact. A plain PDF export uses the output rules in §6.

### Validation and limits

[limits.md](limits.md) sections 9 and 14 define every limit on a saved record. This chapter defines none. A reader
and a writer check a placement against them in this order:

- Check `placement.frame` (64 MiB decoded per placement record) including encoded subfields and excluding blobs.
  Enforce `wire.depth` (32 levels) before descending.
- A document, or one catalogue item across its saved versions, holds at most `placement.records` (16,384 records).
- Opaque state fits `placement.state` (1 MiB). The typed value fits `placement.value` (16 MiB).
- Active and retired parameter IDs together fit `placement.params` (512 IDs). A parameter has one track of at
  most `placement.track.keys` (262,144 keys), and a placement at most `placement.keys` (1,048,576 keys).
- Typed references fit `placement.refs` (512). Extensions fit `placement.extensions` (64 entries) of
  `placement.extension.bytes` (256 KiB) each.
- The saved name fits `placement.display.name` (256 bytes of UTF-8), the icon `placement.display.icon`
  (64 × 64 pixels, RGBA8), a text parameter `placement.param.text` (64 KiB of UTF-8) and fallback text
  `placement.fallback.text` (64 KiB of UTF-8).
- A blob fits `blob.bytes` (4 GiB) in pages of `blob.page` (1 MiB), and a package's blobs fit `data.document`
  (1 GiB per package per document) as counted above.
- Inline values in a draft fit `draft.bytes` (8 MiB for a Command, View or Tool draft, 64 MiB for one Job unit).
  A raster or a blob adds only its reference to the draft. The host admits its content separately.
- Count every author key, including retained deletions, against `placement.author.records` (4,096 keys per
  widget). Apply `placement.author.bytes` (64 KiB decoded) to each value. Charge the encoded map, framing,
  write keys, tombstones and fallback to the same `placement.frame`. Reject excess without dropping a writer.

Stream count and length checks before reserving capacity. Count records and pages when decoding a document or
catalogue item, traversing a nested project and restoring a revision. Validate type, version, asset digest and byte
limit before materializing a typed value. Use the native container's checked reader for asset and archive limits.
Version 1 opaque state and extensions contain
no host-remappable references. Put those in the refs table, and put every external dependency
in the host's dependency walk. The guest uses logical ref IDs. The host remaps across
documents without reading private bytes.

Store unrecognized well-framed records and known records with unknown critical semantics
in an inert variant with the original payload. Unknown extensions are always ignorable,
contain no references and round-trip as bytes. A new critical field requires a higher
record version. An older host that sees an unexpected field in a known payload treats the
record as unsupported, with the raw bytes intact. A malformed frame, invalid known field,
unbounded unknown part, or ambiguous native association refuses editable open or import.
Show a validated native rendition in read-only mode when available. Never normalize damage
into an empty placeholder and then commit it over the original.

### Where the code goes

- Port `plugin-sdk/src/saved.rs` to `craft-plugin-wire` for the typed record and
  per-kind policy. Keep the missing-item behavior. Retire the new-write use of
  `PluginRef::to_saved` and the four-value archived `ItemKind`.
- Use `plugin-adapter/src/saved.rs` for checked projections, derived dependency summaries
  and copy traversal. Keep the round-trip behavior of `Kept`. Replace the archived
  `SavedRefs::record` write path. It chooses installed metadata and collapses several
  placements into one package reference. `differs` also skips a digest comparison if
  either digest is absent. Both behaviors are unsuitable for exact pins.
- Replace EffectCraft's active `plugin_refs.rs::record` and `effect_ref` paths with native
  placement reads. Keep its open notice and reachability work as fixtures. Retire
  `record_files` and open-time `relink_files` for plugin inputs. Relinking is a broker action.
- Use the format-owned opaque frame in §14 as the storage boundary. The kit owns the
  version 1 payload schema. craft-libs owns envelope, limits for carriage, and byte
  preservation. The app joins the two at its adapter.

## 3. Parameters and state evolution

Assign parameter IDs in the SDK declaration and keep a release ledger per entry.
The generated manifest includes the IDs, typed defaults, units, enum IDs, legal domain,
interpolation and retirement history. `craft-ext check` compares against published schemas.
It rejects a duplicate ID, an ambiguous alias, or semantic reuse of a retired ID.
This carries forward the archived `typed.rs` checks and stable Choice tokens.

For `nest@1` keep one [typed recipe](sdk.md#515-extensions-other-times-other-layers-sound-nesting-models-files)
and the host's public lanes in a single atomic revision (D129). Address a child by placement and nonzero
node number, with its pinned target. Address a published lane by placement and a tagged nonzero number
disjoint from static ids. Allocate both monotonically within the placement, including across undo forks.
Use nonzero u32s with checked exhaustion. The host codec for `Compound` includes two u32
high-water marks and a map from published id to SHA-256 of canonical sorted targets (including
pinned child identities), type, units and bounds. Keep this header in the typed asset under
`placement.value`, outside guest-writable fields. Keep the same data for retired lanes. Never
derive new ids from vector lengths. Undo restores authored state while the allocator takes the
maximum over surviving history before any new allocation or save. Never recycle a removed number.
Encode a dynamic `ParamId` as `published.` followed by shortest decimal digits. Reserve the
prefix for entries declaring a compound field. Reject static collisions at build. Renaming or reordering keeps that identity.
Changing a child target or redirecting a lane creates a new identity. Retire the old lane with all its
keys. Reject unresolved live links. Explicit restoration can reactivate only the identical binding.
Count static, active and retired ids together under `placement.params` (512). Check generated lane
metadata and every resulting track against §2 before commit. Draft allocations are tentative until
publication. A stale allocator base loses the race.

Persist the declared authored defaults on creation, even for hidden controls. Button actions
are commands and have no value lane. The current exact package maps saved IDs to runtime
indexes. The app's keyframe bridge supplies the authored clock and interpolation.
The generic inspector reads and edits those same values through native undo.
Native projections are transient where the frame owns the value. Keep a single authored lane
per parameter. Expression and modulation infrastructure in the app refers to stable placement
and parameter IDs. Evaluation samples the base lane and applies the approved expression and
modulation rules in the kind profile. Temporary offsets and smoothing history stay transient.

| Change | Reading the saved pin | Explicit upgrade to the target |
|---|---|---|
| Add parameter | Project original schema and existing lanes | Materialize target default when its ID is new. No animation until authored. |
| Remove parameter | Keep the old track with the original pin | Move the lane into `retired_params`. Report affected links and require an explicit fix or detach. |
| Rename label or reorder control | Read by ID | Keep lane and links. Use new presentation. |
| Rename ID | Keep old ID | Require one declared old-to-new mapping whose endpoints match type and units. Rewrite existing links in the same draft. |
| Retype or change units | Keep old type and authored bytes | Require a new ID and explicit conversion of base, keys, speeds, tangents and link contracts. Block if any value or live link cannot migrate. |
| Change soft slider range or visibility | Keep saved values | Keep saved values. Display overflow and hidden lanes honestly. |
| Narrow hard range or remove enum option | Keep old domain and tokens | Require a lossless mapping or report each destructive conversion and require explicit acceptance. Never silently clamp or choose a new option. |
| Change default | Keep the stored value | Retain existing saved value. Use new default for a new placement, a new parameter or explicit Reset. |
| Unknown or unrecognized field | Preserve lane or raw record. Block evaluation if semantics are critical. | Preserve unknowns and halt the conversion if their meaning is needed. |

### One upgrade plan

The manifest's `entries[].version` is the nonzero `entry_state_version` saved beside the pin.
Bump it for changes to the authored schema, including lane membership, defaults, domains,
units, choice IDs, references and opaque encoding. Labels, layout and soft ranges alone do
not change it. Keep the independent type and version of `.data::<T>()`. A new algorithm with
unchanged schemas still needs an explicit change of digest. Never infer compatibility from
a version number, a parameter layout hash, or possession of a newer package.

1. The user selects a verified target and placements. Match one direct `migrations[]` row
   per source in that target's descriptor. Require the same package and entry IDs, exact source
   digest, kind major, profile, entry version and typed data type/version or absence. Check the
   release metadata and source schema against the row's build-time source descriptor projection.
   Include this projection in the target so the old package need not be installed. Treat saved
   input as untrusted even on a digest match. No row, overlapping rows, unknown required
   semantics or an unsupported destination slot stops conversion. No implicit version chain.
   A cross-owner Replace follows §7. Never submit legacy or foreign bytes to a converter.
2. Establish [owner continuity](permissions.md#10-identity-and-trust-without-a-marketplace)
   independently of the target's claim. Require a verified predecessor association for
   the exact old digest (retained installation history or independently verified original
   package). If that evidence is unavailable, offer restoration or cross-owner Replace.
   Authorize the destination entry and explicitly review which old fields it may see before
   execution. This release is limited to this plan. It grants no general access to the old
   placement. Validate the input against the selected source schema. A verified source projection alone conveys no authority. Keep native IDs, references,
   authority, author records, fallback, retired lanes, blob pages and animation out of the call.
   The host maps structural fields per the table above. Validate surviving links and named blob
   contracts. If private data depends on an unsupported remap, refuse. Invalidate changed
   renditions. Preserve analysis stamps and recheck freshness against actual inputs.
3. For example, change diameter `size` in pixels to `radius` in pixels with scale 0.5.
   Map base 48 to 24, keys 32 and 96 to 16 and 48, signed component speeds +8 and −4
   to +4 and −2. Keep influences, time, modes, mute, labels and IDs. Retarget only
   compatible links. Reject a new live value outside the representable domain unless the
   explicit loss review permits a specific conversion. An absent Merge lane stays absent.
4. A data-only row runs no code. For private conversions use the target's
   [generated migration phases](engine.md#pure-migration) and [SDK contract](sdk.md#45-state-versions-and-migration).
   Run at most one call per changed channel per placement. Stage opaque state and typed data privately.
   Check the combined reservation before exposure. Each conversion, including setup and cleanup, must fit
   `migration.memory` (64 MiB), `migration.fuel` (10 million units) and `migration.elapsed` (1 s).
   Check actual output against the target including `placement.state`, `placement.value`, frame size,
   asset and draft limits.
   Keep unchanged typed bytes by reference. No migration writes a blob or creates a new reference.
5. Show the complete difference, including unavailable comparisons, retired keys and affected
   links. Confirm the exact candidate. Revalidate all placements, write identities, assets,
   target offer, grants and document generation together. Adopt the batch once or discard it
   all, including on a trap, timeout, failed second conversion, cancellation or refusal.
   Do not invoke the converter again at confirmation. The original remains usable under its
   original binding or fallback. A later save has its own outcome.

The migration harness in `craft-plugin-test` runs the packaged target with a clean fake
host for each saved fixture. `craft-ext test` and `craft-ext validate` share it.
Keep [indexed fixtures](tooling.md#6-the-validator) for every declared source digest and profile,
including each private channel and a broken control.
Run equal input twice, after an unrelated case, and under a denied host-call probe.
Compare canonical result bytes, validation outcomes and actual consumer behavior.
Where the manifest declines a past version, assert a typed refusal and unchanged original.
Check value extremes, absent option IDs, retyped curves, old reference tokens and cap edges.
Keep the same harness for presets. It replaces the archived in-place
`Effect::migrate` value-map call and preserves its useful version dispatch.

## 4. Fallbacks by kind

The same row applies when the entry is missing, off, unapproved, incompatible, failed,
or installed at a different digest. §5 sets the reason shown. The table applies to an
enabled placement in the requested output's dependency closure. The user's explicit
placement bypass and Freeze have their own rules below.

- **Proceed** delivers ordinary output. A recorded dependency notice still names any
  unavailable entry relevant to the chosen action or an open document.
- **Warn** requires acknowledgement of that degradation before delivery. The receipt
  identifies the entry, placement, affected scope and substitution.
- **Block** produces no output for the affected request. A held editor preview can show
  the fallback. Resolve the exact package, make a valid Bake or Freeze, or edit the
  document to change its dependencies.
- **Rendition or block** permits a final saved rendition for the exact request with a
  warning. Coverage, profile and current inputs must match §4 and §6.

| Kind | In the editor when unavailable | Final output |
|---|---|---|
| `raster.effect` | Matching saved raster if present, else input, with effect badge | Rendition or block |
| `raster.generator` | Saved raster or transparent placeholder with bounds | Rendition or block |
| `raster.transition` | Saved segment or native hard cut at the authored edit point | Rendition or block |
| `raster.blend` | Saved composition or normal source-over in the working space | Rendition or block |
| `color.transform` | Saved color result or identity in the input space, labeled | Rendition or block for affected pixels or LUT delivery |
| `vector.effect` | Materialized geometry or original paths with appearance badge | Rendition or block |
| `vector.generator` | Materialized geometry or bounds with a marker | Rendition or block |
| `mesh.effect` | Saved mesh or input mesh with badge | Rendition or block |
| `cad.feature` | The last good exact result the host saved, marked stale, with its named topology and downstream references kept. A display mesh is preview only. Block a rebuild that needs the feature, with a named failure. | Rendition or block for affected geometry. Exact CAD export requires matching exact geometry and topology or a valid native Bake. |
| `material.node` | Saved per-port maps or typed missing-port values | Rendition or block for reachable ports |
| `paint.brush` | Committed strokes or pixels remain. Live stroke uses its saved output or a marked gap. | Proceed for committed paint. Rendition or block for live strokes. |
| `motion.modifier` | Saved property samples or unmodified native properties | Rendition or block |
| `expr.function` | Use a matching bake for this occurrence and time or show missing with a diagnostic. The base remains editable. A sampled ease is already native data. | Rendition or block |
| `table.function` | Retained typed values and spill footprint marked stale, else a named function error | Rendition or block for evaluated output. Preserve the formula in native saves. |
| `audio.effect` | Matching frozen audio or silence on affected output buses | Rendition or block |
| `audio.instrument` | Matching frozen audio or silence. Keep notes. | Rendition or block for sound. Proceed for unchanged source notes. |
| `note.effect` | Saved note result or input notes with a notice and clean note reset | Rendition or block for rendered notes or affected audio |
| `text.checker` | Text passes through. Proofing shows checker unavailable. | Proceed with text. Warn if an advisory proof report requested it. |
| `text.completion` | Existing text and accepted edits remain. No new suggestions. | Proceed |
| `doc.checker` | Native preflight stays visible. Plugin checks show unavailable. | Warn for advisory checks. Block when the chosen policy requires a result. |
| `geometry.snap` | Native snapping and existing geometry | Proceed |
| `cite.source` | Saved citation text and document-owned bibliography data | Proceed for static citations. Block requested refresh without a qualified source. |
| `asset.source` | Imported assets stay. Library shows unavailable source. | Proceed for imported assets. Block a requested unresolved fetch. |
| `data.connector` | Committed rows stay at their revision, marked offline. Pending pulls stop. | Warn when using a committed offline snapshot. Block a request for fresh data. |
| `io.importer` | Native imports stay editable. An explicit import reports unavailable. | Proceed with imported native content. Block requested import when required. |
| `io.exporter` | Selected exporter displays unavailable. Keep its settings. | Block selected exporter. User can choose another. |
| `io.codec` | Valid saved media rendition or unavailable source | Rendition or block for a missing decoder. Block the selected missing encoder. |
| `io.preview` | Native thumbnail if available, else placeholder | Proceed. Warn on an explicit preview request with degraded output. |
| `ui.decorations` | Native badges stay. The unavailable provider's decorations are absent and its cached answers are dropped. | Proceed |
| `command` | Accepted edits remain. Unavailable command or recipe step is identified. | Proceed after completed edits. Block a requested recipe that needs the command. |
| `ui.panel` | Preserve layout and show placeholder or the built-in body | Proceed |
| `ui.inspector` | Native fields and generic parameter editor | Proceed |
| `ui.param` | Generic editor or read-only typed value | Proceed |
| `ui.page` | Native page or unavailable entry row | Proceed. A chosen missing exporter keeps its own block. |
| `ui.status` | Host status stays visible | Proceed |
| `ui.overlay` | Native adornments. Discard transient guest overlay. | Proceed |
| `ui.lane` | Native lane or an inert row at the saved location | Proceed for UI. A dependency in the lane uses its own kind policy. |
| `tool.pointer` | Cancel the gesture. Keep prior committed edits. | Proceed |
| `job` | Stop pending work. Keep committed units. A paused run stays listed and its Resume waits for the exact entry. | Proceed for committed data. Block a requested unavailable job. |
| `hook.event` | Recorded edits stay. Report unavailable subscription when configured. | Proceed. Report any configured delivery notification that did not run. |
| `hook.timer` | Stop ticks. Keep committed changes. | Proceed |
| `hook.check` | Show the configured check and its status. No check on open. | Warn for an advisory delivery check. Block if the delivery policy requires a result. |
| `element.object` | Saved display list and bounds, or a locked-content marker. Anchored objects retain size, baseline, ascent, descent and accessible text. | Rendition or block. Require native geometry or Bake for targets that cannot carry the list. |
| `element.field` | Saved styled text or an unresolved field marker. Inline layout uses saved size, baseline, ascent, descent and accessible text. | Warn with saved text for static output. Block required live fields or missing saved text. |
| `element.widget` | Anyone can see the saved host-rendered display list. Interaction needs an admitted entry from an enabled package. | Rendition or block |
| `element.chart` | Saved chart drawing and last-good typed data, with stable series roles and editable mark identities. Label stale data. | Rendition or block for drawing. Editable chart output needs valid typed data and mark mappings or a native Bake. |
| `asset.preset` | Applied values remain. Unavailable preset listed in the library. | Proceed for copied data. A live placement uses its own kind policy. |
| `asset.lut` | Embedded LUT remains. A live unresolved reference previews identity. | Proceed for embedded data. Rendition or block for affected live output. |
| `asset.palette` | Materialized swatches remain. Show missing library source. | Proceed for saved colors. Block a required unresolved symbolic color. |
| `asset.gradient` | Materialized stops remain. Unresolved live paint shows a marker. | Proceed for saved stops. Rendition or block for a live unresolved gradient. |
| `asset.brush` | Paint remains. Brush library shows unavailable entry. | Proceed for committed paint. Live brush results follow `paint.brush`. |
| `asset.pattern` | Embedded pattern remains. A live missing fill shows a marker. | Proceed for embedded pattern. Rendition or block for live fill. |
| `asset.template` | Copied native nodes remain. Missing source template is unavailable. | Proceed for detached content. Evaluate dependencies in live content by their own kinds. |
| `asset.theme` | Built-in app theme or stored document style | Proceed for UI themes and stored styles. Warn if a chosen built-in document theme changes appearance. |
| `asset.workspace` | Native workspace or inert slots in retained layout | Proceed |
| `asset.keymap` | Retain local selections. Use app defaults. | Proceed |
| `asset.shader`, `image` interface | Uses its derived raster kind and that kind's fallback | Derived raster kind's rule |
| `asset.shader`, `canvas` interface | Uses the view's required non-shader drawing | Apply the view's own rule |
| `asset.shader`, `surface` interface | Show a flat material for an unavailable material or paint shader | Committed paint stays. Live dependent output uses the material or paint kind's rule. The flat preview supplies no final rendition. |
| `asset.dictionary` | Built-in proofing and saved native terms or vocabulary | Proceed for saved content. Warn for an explicitly requested check that is unavailable. |
| `asset.bank` | An applied program stays in its placement as parameters and state. The preset browser lists the bank as unavailable and keeps the saved preset ID and name. | Proceed for applied programs. A sound that needs sample content the bank supplied follows the consuming audio kind's rule. |
| `asset.snippet` | Inserted native content remains | Proceed |
| `asset.macro` | Recorded steps remain inert. Identify unavailable steps. | Proceed after prior completed edits. Block requested execution with unresolved steps. |
| `asset.model` | Materialized media remains. An unavailable model or model pack is shown at its consumer. | Proceed for committed results. Block a required evaluation without the model. |
| `asset.mesh` | Geometry copied into the document stays native. A live reference to an unavailable mesh shows its saved bounds with a marker. | Proceed for copied geometry. A live consumer follows its own kind's rule, so a render that needs the mesh is rendition or block. |
| `asset.font` | Font data embedded in the document stays, where the format allows it. Otherwise the host resolver substitutes a font, marks the affected text and keeps the saved font name. Saved element renditions and measured fallbacks are unchanged. | Proceed for embedded fonts, outlined text and saved renditions. Warn for substituted text. Block when the output profile requires the exact font. |
| `asset.locale` | Built-in strings and saved names | Proceed. Authored locale and document text stay as saved. |

The table has a row for each of the 65 kinds in [kinds.md](kinds.md) section 2. `asset.shader` has one row per
interface, so the table has 67 rows. A kind added later needs its row here before a host may offer it
(kinds.md §1.8).

Commands, tools, jobs, hooks and views normally leave native edits, local settings or
workspace pointers. Those records do not create a live content dependency. A chosen output
profile or required check can reference an exact entry. Its inability to run is evaluated
at that operation. Applied asset data becomes native content wherever the app can embed it.
Asset provenance does not become a live pin unless the document needs the entry for a result.

### Renditions and hard cases

A rendition is a saved copy of content, captured by an authorized host action in the app.
It records the dependency fingerprint at capture. Hash the canonical effective placement
inputs, excluding display data, fallback and retired lanes. Include the exact pin, entry state version,
semantic profile, opaque state digest, placement data type, version and digest
and each used blob digest and range. Include their source stamps and validity, plus resolved upstream identities,
media digests, transforms, selected outputs, seed and time mapping. For shared widgets include
the [author map and profile inputs](#shared-widget-recovery) even when the last picture is unchanged.
The request also has a profile, coverage and quality. Test that those match or are a
qualified superset. Compute the current fingerprint from host-owned data. If the host
cannot establish a dependency match without the missing plugin, the rendition is stale
for final delivery. It can preview with a stale label. A verified but smaller proxy has
draft coverage and cannot satisfy a full-resolution request.

- Raster fallback belongs at the placement output, with explicit origin, bounds, format,
  color and alpha. Never replace a stage with a composited preview of its entire group.
  A perceptual or display-space image lacks working-space coverage for further effects.
  A transition's hard cut retains timeline geometry and clip handles. It is a preview
  substitution even when it happens to match one frame.
- In a saved, re-evaluated slot the Processor keeps the requested pixel grid. Bounds may grow by a declared reach.
  A fallback for that request must cover the same grid and required bounds. Resolution changes belong to commands,
  exporters and export-only slots.
- Audio fallback is prepared by the mixer off the callback. Maintain bus layout, timing,
  sidechain alignment and declared delay. Preserve authorized frozen stems with sample
  rate, source range, alignment and tail. For an unavailable entry silence only affected outputs.
  Remove held notes for that path without cutting unrelated voices. Host bypass of an
  audio effect is an intentional dry route, distinct from missing-entry silence. A live call that traps or
  is stopped is a different case, defined in [engine.md](engine.md#116-live-audio-timing) (D109): the host
  substitutes the dry signal for an effect and silence for an instrument, and the placement is bypassed under
  `audio.traps` (1 trap). That bypass is local runtime state. It is not the authored bypass of §5 and is never
  saved. Keep a valid late result for its open slot. A missed helper slot uses the aligned substitute once.
  Neither lateness nor a missed slot changes the authored bypass.
- Material graph nodes retain stable port IDs, wire order and schemas as host data.
  A missing node can use saved channel-typed maps for exact coverage. Uncovered
  ports propagate a missing dependency. A neutral editor swatch for one port cannot
  satisfy a different output or make the graph successful for delivery.
- With `entity@1`, a saved snap or join stores each entity's ID, generation and exact parameter in its domain.
  After a geometry edit the host re-resolves each reference against the current geometry. Use the same generation
  or an explicit topology remap that resolves both the entity and parameter. If either fails, mark the reference
  dangling and keep the saved reference for repair. A display mesh or stale rendition cannot resolve such a reference.
- Fields belong to stable story anchors. Retain styled text, surrounding formatting,
  reading order and line breaking. Reflow using the current document's native layout and the saved measurements.
  A saved string remains readable even if refresh needs a newer provider. The protocol
  distinguishes output of an existing known string from the requested computation of a new one.
- Objects and widgets carry bounds, transform, z-order, hit bounds and accessibility
  text as host data. Save validated paths, images, clips and shaped or embedded text
  data as needed for a complete display list. Retain unknown subparts safely. Offer
  select, move, delete and copy through host-owned bounds. Guest interactions,
  constraint edits and code-backed hit testing require the entry.
- Formula and expression errors travel through the dependency graph. Keep the formula
  text, IDs, typed cached values, spill shape and native base value separate. Exporting a
  displayed value needs valid coverage. Exporting editable formulas to a foreign format
  needs an identified semantic equivalent or an explicit Bake.

## 5. Availability and repair

Resolve on metadata first. The same resolver feeds the native inspector, Plugins window,
preflight and headless diagnostics. Opening reads the document and compares inert metadata
only. The completed open can publish a fallback display, never a guest call triggered
by open, initial layout, restored selection, panel restoration, or recovery. Show saved or currently admissible
cached results. A cache miss uses the kind fallback until the next evaluation.

```text
Read frame → Ready for use | Unavailable(reason) | Bypassed | Frozen
Ready for use → admitted demand → successful output | Failed
Unavailable or Failed → user or store change → resolve metadata again
Ready for use or Unavailable → explicit upgrade, replace, bake, remove or bypass → native transaction
```

The next evaluation can be a render, recalculation or playback. It runs only entries already on and still requires
current resources and grants. An explicit command or view action after open follows its own admission. Opening itself
supplies no demand and grants no authority to enable an entry. The `Opened` event waits for the first admitted
demand of the document session. Save serializes the committed
record. A host-managed check explicitly configured for manual Save follows §6.

| Placement status | Document presentation | Plugins window and actions |
|---|---|---|
| Missing | Saved name and icon, missing badge, fallback and keys | Exact required version and digest, user-initiated Install from file |
| Disabled | Entry off, fallback and keys | Exact installed digest, Enable action |
| Unapproved or revoked | Approval needed, or Relink for one named input | Permission review for the exact entry, or trusted resource picker |
| Different release | Newer or older installed version shown beside saved pin | Install exact package. Upgrade appears for a qualified target. |
| Different build | Same release label with separate abbreviated digests | Install exact package or choose explicit Replace Build |
| Incompatible | Unsupported kind/profile, slot, state or runtime, with reason | Explain missing requirement, offer a compatible host or replacement |
| Failed | Error badge, last valid preview if admissible, otherwise fallback | Show redacted reason, Retry when allowed, or local quarantine recovery |
| Bypassed or Frozen | Authored switch or native frozen media, with placement controls | Show original dependency and whether it can currently be restored |

Check confirmation order in the resolver. Parse and validate the record and slot. Find
the exact locally verified pin. Match the entry, kind and version in the offer. Check
store state, consent, resource admission and known failure. A missing exact digest with
another installed candidate is a version or build mismatch. A version claim inconsistent
with the exact verified manifest is an invalid pin, even if the digest exists locally.
Show missing slots and reasons together at open. Keep a location for each placement.

A profile-wide disable changes availability. The document's bypass is an authored edit.
Bypass uses the kind's host-defined identity or mute behavior and is part of native undo.
Only kinds with defined bypass semantics offer it. Missing content can still be removed,
replaced or baked where §8 permits. The user may select, move or duplicate an unavailable
placement through host controls. Editing its private semantics needs a compatible entry.

Store changes withdraw future calls and invalidate stale tickets. A failed or retired
generation cannot publish a reply or refill eligible caches. Check again when using resources
and at commit. Save preserves the pin, active and retired lanes, state, refs, name, icon,
extensions, placement data, blob references and fallback in every availability state. Explicit placement edits can
change the bypass, position and source binding. The host records source changes that affect analysis validity.
Runtime failures and local permission outcomes stay local.

### Image copies and mask identity

Persist stable layer, channel, mask, filter, frame and shared-source identities in the gated
native format, including the mapping from each instance to its embedded source. Preserve
intrinsic and placed geometry separately. Keep native mask pixels, settings, polarity and
selection absence distinct from zero coverage. A child swap and its reference changes share
one parent undo entry. Retain both generations while history references them. Undo restores
the old sharing graph. Never reuse a generation after undo. On reopen resolve saved links
again. Unavailable external content remains unresolved.

[Private copies](document-api.md#private-image-work) belong to a run only. Do not journal
their handles, temporary tiles or conversion approvals in the original. Crash recovery
discards unadopted drafts and uses the publication journal for any released files. An
earlier published derivative survives undo. A loader unable to preserve these identities
must refuse the newer format before it writes.

## 6. Export and final output

The host adapter routes each output through the same preflight authority, including direct
writers outside the main exporter. Scan the actual render or serialization dependency
closure for selected roots, requested channels and time spans, nested sources, sidechains,
external inputs, material outputs and checks. Unreachable placements do not affect that output.
When reachability is unknown, include the unresolved path. Never consider a missing provider
unreachable merely because existing lookup returned no evaluator.

```rust
pub enum OutputIntent {
    NativeCopy,
    Draft,
    Delivery,
}

pub enum Preflight {
    Proceed(ReadyOutput),
    Warn(PendingOutput),
    Block(OutputReport),
}
```

`ReadyOutput` is host-issued and binds snapshot, scope, destination, digest leases, resource
and authority generations, chosen fallback coverage and quality. It supports one publication
attempt. `PendingOutput` has the same scope and a list of exact accepted substitutions
to confirm. In a CLI job the operator acknowledges named warning codes in the job
submission. An unattended job without that choice refuses a warning. A preflight token
cannot waive a Block. The output report lists stable placement IDs, display names, scoped diagnostics and the
result delivered. Drafts have a visible marker. An app can open the report at an affected placement.

Admission and publication both check the relevant document and authority snapshot.
For rendered delivery require [consumed coverage](adapter.md#what-reached-the-writer)
for this attempt through writer drain. A preflight token or successful dispatch cannot
prove the right frames reached the writer. Mid-job failure is an output failure, even
if the renderer returns pixels with pass-through.
One export is one `Publication`. The host stages its files on the destination volume, verifies completion
and lengths, then publishes the approved set. A dependency block or cancellation before broker handoff leaves no
new files for that set. The writer streams each file under `output.file` (no per-file cap). An exporter may read back its own
staged bytes by range with `out.read_back(name, range)` to check them before publication (D103). The host shows
the user the review under `output.review` (count, estimated bytes, the first 100 names and a pattern for the
rest) and checks `disk.reserve` (5 GiB or 5 % free, whichever is smaller).

The exporter declares `const PUBLISH: Publish`. The default `Publish::AllOrNone` is one commit boundary for
the set. The host moves a single file or a new folder into place atomically. For a set going into an existing
folder, the host journals the moves and keeps a backup of every reviewed overwrite. If a move fails, it removes
only unchanged objects proven to be its own and restores backups under the same identity guard. An interrupted publication recovers from the journal before reusing
the affected destinations. The backend must support guarded replacement, rollback and recovery to offer that
mode in an existing folder. See the [broker publication rules](permissions.md#output).
`Publish::PerItem` commits each item separately and reports each outcome. An item that emits several files uses
the same all-or-none rule within that item.

Before the first move persist the [handoff](permissions.md#output) and the evidence
needed to reconcile each member, including the reviewed prior object or expected absence.
On restart restrict the broker to that set under its original guards. Never rerender,
resume the guest or start the next item. If root access, attribution or durability cannot
be established, preserve evidence and competing files, block affected targets and show
the unresolved set in trusted recovery UI. Only release backups and private stages after
a confirmed outcome. Removing a plugin or clearing its activity cannot release them.

Journal each file by operation, item, version and file identity. Preserve any accepted
substitution report and confirmed delivery digest, destination and time. Keep the full
journal private. Expose the [broker projection](sdk.md#file-outcomes) only after checking
the current outcome under [save recovery](#save-outcomes).
Check [entry visibility](permissions.md#who-can-observe-a-result) separately for every projected result.
The host offers Show in Folder on a receipt. A document edit that stages files commits before file publication.
The document transaction and the publication retain their own outcomes.

A photo derivative starts with a read-only snapshot. Its optional adoption is a **later**
transaction. Persist the host's run and item identity, committed file digest, source versions
and destination identity before offering adoption. Revalidate the actual file and versions.
Claim the return once in the same durable journal batch as the new item and stack membership.
If adoption fails leave the verified file visible as published but unattached. A retry of
adoption cannot re-export it. Undo removes the membership and item, retains the consumed
receipt and leaves the file. A deliberate reimport is a new user action. Recover unknown
file outcomes against the publication journal before changing the catalogue. See the
[mirror rules](permissions.md#output) for replacing or removing a prior delivery.

| Output route | Intent and policy |
|---|---|
| Normal render, export, publish, print, device delivery and batch | Delivery. Apply §4 to reachable live work and selected checks. Every file or device job needs an admitted plan before irreversible output. |
| Direct still, snapshot file, layer art, viewport render or screenshot saved as the user's output | Delivery. A visible preview buffer is insufficient as an admission receipt. |
| Proxies, internal thumbnails, timeline preview and draft buffers | Draft. Continue with labeled fallback. Key by degradation, quality and coverage. Save in the preview partition only. |
| Ordinary source proxy or original media copy | Proceed with verified source identity if it does not evaluate a placement. A generated proxy has Draft intent. |
| Clipboard and drag | Native fragment uses NativeCopy. Requested foreign text or other host-offered formats use Delivery. If the optional foreign form is blocked, publish only the offered native flavor and report the omitted form. |
| Native save, Save a Copy, collect, autosave, checkpoint, branch snapshot and recovery copy | NativeCopy. Keep authored records and referenced assets. No plugin dependency blocks this operation. A corrupt or unrepresentable file still fails the codec gate. |
| Templates, snippets and interchange | NativeCopy when the destination can retain the required records and media. Otherwise Delivery with a representation report. A target that requires live semantics blocks if it cannot carry them. |

Keep `plugin-adapter/src/guarded.rs` as the shared outcome seam. Manual save can report the
result of an already enabled, explicitly configured advisory save check that the user invoked
with the save action. A veto, unavailable check, or error becomes a warning for native save.
Autosave and recovery never call a check. For delivery, a live `hook.check` can warn or veto.
A failed required check blocks even when other render dependencies succeeded.
The app's own dependency and publication checks run independently of plugin hooks.
A global missing-plugin override would bypass the kind policy. Retire archived EffectCraft's
`withoutMissingPlugins` render option at the API 4 output boundary.
A notification after publication gets independent admission and cannot turn a failed sink
into success or revoke emitted content.

### Output seams to wire

The table names the paths found in the local source inventory. A sink handling several intents
classifies them by the user's output request, regardless of the caller.
Each adapter enumerates concrete writers in its conformance driver. Exercise actual sinks,
including a direct writer, with one unresolved placement and one otherwise successful output.

| App | Delivery sinks | Draft or NativeCopy seams |
|---|---|---|
| EffectCraft | Render Queue, sync/async export, frame sequence, movie and audio encoders, CLI/watch/offload, Save Frame, control PNG, AEP, timeline prerenders, Lottie and Blender | Viewer and frame workers, clipboard, JSON/XML save, collect, templates and autosave/recovery |
| FilmCraft | Queue pump, stepped/browser publish, direct and threaded export, audio-only and container variants, stills, direct color or graphic PNGs, AAF/OMF and timeline interchange, captions/transcripts, ALE, selection, LUT and graphic template output | Proxy generation, cached segment and render previews, export settings, folder checkout/checkpoint, templates, native copy and recovery |
| PhotoCraft | Image and video byte writers, Save a Copy in foreign formats, scope and layer export, layer comps, SVG, raw batch, action batch scratch sessions | Reduced/GPU preview, native layer and asset copies, native Save a Copy and recovery. Action and pattern exchanges carry recipes when representable. |
| VectorCraft | Document, selection, Office, Screens, SVG/text and action/dataset batch. Check multi-file and selected plugin output. | Renderer patches and region previews, native fragments, native recovery |
| FigCraft | SVG/PNG clipboard flavors, export RGB/CMYK PDF, prototype output, animation video/SMIL, FIG/Jam/Penpot, asset handoff, code and token writers, explicit plugin file outputs | Canvas preview, native clipboard, native archive/flat forms and branch/recovery copies |
| AniCraft | Still PNG/SVG, sprite sheets, video and SVG/raster sequences, Lottie/HTML/GIF, publisher and external frame exporter | Player/stage preview, native save and DocSaver copies |
| LightCraft | Single, batch, print, slideshow PDF/JPEG/video, rendered DNG and metadata/sidecar paths when exporting edited data, post-export delivery checks | Scratch preview, unchanged originals and raw copies by source identity, template and catalog snapshot/journal recovery |
| MaterialCraft | Map writer, publish and bake collected/streaming output, viewport save_render and encode_render, loose SBS exchange | Cook and viewport preview, native archives and resource/recovery copies |
| TextureCraft | Buffered/streaming/directory textures, mask tiles, mesh/GLB/USD, published flatten/bake and generated textures | Export preview, thumbnails and raw resource copies, native texture-set recovery and async saves |
| SoundCraft | Bounce, render_blocks, offline jobs, stems, clip delivery, AudioSuite and destructive render, score SVG/MusicXML, media interchange | Playback, source-only copies distinguished from processed clips, native session/bundle save and recovery |
| DesignCraft | PDF export and Print, booklet, HTML/PPTX, text/EPUB, PNG/JPEG, batch, IDML/XML and foreign snippets, book output across chapters | Spread preview, native and supported native snippets, snapshot and recovery writer |
| WordCraft | Plain text, Word packages and templates including macro-enabled flavors, flat XML/WordML, encrypted outputs, Markdown/HTML/RTF/ODT/LaTeX, normal and strict PDF, PNG | Page and markup preview, native JSON or package path, native clipboard and recovery |

A writer classified as Delivery can proceed when it only exports unaffected native data.
For example, caption text does not need a glow on another track, and exporting unchanged
source media does not evaluate the current effect stack. Conformance must prove both
the refusal and the valid independent route.

## 7. Pins, updates and replay

An installation can keep several verified digests of one package. Retain the archive kit's
digest directories and leases. Mark an old version as used while an open document, live job
or undo record needs it. Removal is a distinct user operation with a local dependency
notice. An offline project keeps its pin even if the store has evicted the package.
Save and Collect list the exact pins and can write a human-readable dependency report.
A project stores no package executable. Keep the actual `.craftplugin` files beside archival
deliverables as separate artifacts for explicit installation.

| Installed package | Result for this placement |
|---|---|
| [Locally blocked digest](permissions.md#changing-profiles-and-removing-installations), even if absent | Takes precedence over every row below. Show Blocked and preserve the native slot without guest execution. |
| Exact digest and verified metadata, entry enabled and approved | Ready for later admitted use |
| Exact digest plus a newer or older release | Resolve the exact digest. Show update availability separately. |
| Only newer release | Show saved pin as unavailable and offer Upgrade for a declared migration |
| Only older release | Show exact version required. Install that release or use an explicit supported replacement. |
| Same version and different digest | Different build. Exact digest is required until the user approves a replacement. |
| Exact digest with changed app support or revoked approval | Show the incompatible or unapproved reason. Retain the record. |

Grant continuity for a new digest follows spine §3 and the [permissions chapter](permissions.md).
Same or reduced requests from the same approved lineage can carry authorization when the
gate recognizes that lineage. New permissions go through review. Continuing the grant
and changing a document pin are separate actions. Compatibility and version ranges alone
never let the store relabel an older placement.

Upgrade starts from the saved pin in a private draft and selects one target. Validate new
kind compatibility, migration, all affected references and links, and eligibility in the
destination offer. Show changed values, keys, removed settings, required approvals, and
render differences where a qualified comparison is possible. Invalidate a prior rendition
when the fingerprint changes. Confirm and commit one undo entry per explicit operation,
including a batch upgrade chosen by the user. Recheck source revision and target authority
at commit. Undo and redo restore their exact recorded bytes, with no rerun of migration.
Downgrade is an explicit conversion, available only with a declared target migration.
Replace across IDs uses a kind-defined mapping or starts with the target's own state and
reports which old state and links will be detached. Never feed private bytes to another owner.

Exact package bytes pin code and bundled resources. Replay additionally needs pinned inputs,
clock, seed, semantic profile and qualified host operations. Use fresh Wasmtime state and the pinned replay profile, including the fuel policy and fixed recorded copy-on-write setting, for strict replay. GPU and native media paths require
documented tolerance and backend provenance. A digest alone cannot promise bit-exact media
across hardware. Bake a required exact result where the execution profile cannot reproduce it.

Headless and farm workers receive the same native snapshot, immutable assets, output plan
and dependency requirements as the interactive host. Provision verified packages and an
explicit local capability profile before the job. An inspect or dry run reports missing pins,
inputs, checks and destination authority without executing guest code. An assigned render may
run admitted entries. A worker asking for a prompt returns a structured refusal.
Farm receipts record exact package digests, profile, runtime, host builds, input identities,
scope, quality and any accepted saved rendition. No worker chooses another digest or treats
a partial or timed-out computation as valid.

## 8. Bake and Freeze

Bake replaces the live result with ordinary app content in one transaction.
Freeze adds ordinary content and switches the original placement out of evaluation.
Freeze retains the placement and its state for Thaw. The visible final output then
depends on the native frozen media. The inactive original is still listed as a saved
dependency with its status. The host keeps the link between the original and frozen
content in the native model, including order and covered range.

Offer Bake or Freeze when the app has a native representation for all required output
and can produce it with an admitted final render or exact saved rendition.
When only a stale rendition is available, offer **Bake saved version** with the source
revision, covered range and explicit acknowledgement that it captures earlier work.
This creates ordinary content from those identified bytes. Missing coverage still blocks
a full bake, but the user can choose a smaller covered range where the app can split it.
A pass-through preview, silence added on failure and generic placeholder markers are
editor fallbacks. To adopt them the user explicitly bypasses, replaces or removes the
placement through native editing.

| Source | Native result | What a Bake loses |
|---|---|---|
| Layer or transition | Image, frame sequence or clip retaining timing, alpha and color interpretation | Live effects, editable graph and input responsiveness |
| Paths, graph or mesh | Paths, texture assets, ordinary graph outputs or mesh | Procedural controls and rebuild behavior |
| Audio effect or instrument | Aligned audio region or stem with declared tails | Live synthesis, modulation and automation on that effect. Freeze retains the source edits for Thaw. |
| Object, chart or widget | Native geometry, raster or native chart, as the app can represent it | Guest interaction and any unfixed data or constraints |
| Field, notes, property keys, cells | Styled text, ordinary notes, sampled native keys or literal cells | Refresh, formula or evaluation behavior during later edits |

Preview the bounds, layout, sample grid and precision of the conversion. Recheck authority,
scope and revision at commit. Stage generated assets, then commit the reference and media
as one edit. A failed stage leaves the original editable. The undo record keeps the
original and its fallback, including data the Bake replaced. Freeze survives save and
reopen. Thaw restores live evaluation only when the exact pin is ready for use, or leaves
the native content active with a repair action. Edits beneath a Freeze can make frozen
content stale relative to its source. The editor reports that difference and refresh is
explicit. Final output uses the authored frozen content until Thaw.

Bake and Freeze use the requested grid for a saved, re-evaluated slot. A separate command or exporter may create
native content at a different resolution. Its result cannot qualify as a live fallback on an incompatible grid.

## 9. Presets

Use one `.craftpreset` file for user presets and packaged `asset.preset` entries.
The author writes `presets/<entry-id>/<preset-id>.toml` and `craft-ext pack` checks it against the entry's schema
and writes the canonical `.craftpreset` form into the package under `presets/<entry-id>/`
([sdk.md §4.6](sdk.md#46-presets)). Port the loader, bounded reads and immutable bundled library from
`ext-store/src/presets.rs`. Author and personal presets enter the same validator.

The file is canonical JSON using §2 with a fixed `format` of `craft.preset`,
`version` 1, `name`, `pin`, `entry_state_version` and `semantic_profile`. It is one payload with three parts,
named as the SDK names them: `values`, `state` and `stages`. Null represents an omitted `state` or `stages`.

- `values` holds parameter lanes by parameter ID: a base value and, when captured, its animation.
- `state` is null or a tagged `opaque` or `data` value. The target schema selects one portable
  channel. Check its version and `placement.state` (1 MiB) or `placement.value` (16 MiB)
  respectively. Require an explicit selection if both exist. The other channel is outside
  the preset and remains unchanged. Reject ambiguous or incompatible pairs. Named blobs
  never travel in a preset.
- `stages` is an ordered list of further entries, each with its own `values`, for a stack of effects or develop
  stages. Store each occurrence's stable `id`, target entry pin, state version and semantic profile.
  Check IDs for uniqueness within the stack. In a catalogue each stage follows the published recipe schema.

For a preset bundled with its own target, write `pin.package_digest` as null **only inside the
verified package**. All other pin fields must match the enclosing entry. Resolve the digest from
the enclosing package after verification, before use or extraction. This avoids hashing a member
that embeds the hash of the archive contents including itself. A loose preset, copied program or
placement must carry the full pin. Reject null there.

Resolve packaged resources by digest. An external reference becomes a named empty slot in `refs`, keyed by
`RefId`, with its expected contract and display label. The user binds the slot through the host.
Automation capture is opt-in. Rebase it to zero in the placement's clock and select the anchor time on apply.
The payload accepts portable values and declared portable private bytes.

| Part | `PresetMode::Merge` | `PresetMode::Replace` |
|---|---|---|
| `values` | Set the values the preset names. Replace a lane's keys when it carries animation. Keep other values and tracks. | Set the named values and reset every other parameter to the target default. A null animation clears that lane's track. |
| `state` | Leave the placement's state as it is, even when the preset carries one. | Replace the selected channel whole. Reset that channel to the target default when the preset omits it. |
| `stages` | Apply the stages the preset names, matched by stable stage ID, and append new ones in payload order. Leave other stages and the existing order alone. | Use the supplied stage list in order, or the target default when the preset omits it. |

For a compound effect, capture the graph and its published map in typed `state`. Store lane values
and optional animation in `values`. Children are inside that graph and never separate `stages`.
Merge requires identical active bindings for every addressed lane and cannot change wiring. On
Replace allocate fresh child and lane ids for a foreign graph, remap every typed edge, lane and
captured key together, and retire unmatched lanes. Reuse only proven identical bindings in the same
lineage. Declare graph references as typed node or lane fields in the placement schema for this
remap. Reject opaque references that would need rewriting. Keep external resources unbound until
approved. A dangling edge, unsupported child or overflow rolls back the entire edit.

The user applies a preset through the host with no plugin call. The host's menu applies Merge and offers Replace
when the preset carries state or stages. A session entry applies one with `tx.apply_preset(placement, preset, mode)`
on placements of its own package under `common::OwnData`. Either mode is one undo step.
Preview the consequences, validate all slots, keys, stages and resources, then apply as one edit.
An unavailable preset can be imported into the personal library as bounded data, inspected, renamed and exported again.
Catalogue presets accept `preset.amount` (a unitless factor from 0 to 2) under the catalogue recipe schema.

Apply only to the exact target. Conversion to another digest is a separate reviewed
host action under §3 on a scratch preset with presence tracked for each lane. A migration that needs a missing
old lane as input must either get it from the verified old default or refuse. Never turn
that read into a write to a lane omitted by Merge. Preview any new defaults
and resolved slots. Match package, entry, kind and supported profile across apps. Sharing a
kind alone does not make two effects' parameter IDs equivalent. Same-entry cross-app preset
application uses the same stored values and an explicit native clock/unit mapping.
Check [exact and fractional target frames](research/persistence-review.md#a-preset-in-the-second-host)
before remapping keys. A live transfer of a full project is a separate capability.
A cross-entry mapping is an explicit Replace operation using a kind-defined contract.

### Vocabulary and bank assets

The vocabulary profile on `asset.dictionary` carries keyword paths as ordered segments, with a preferred
spelling and optional aliases. Compare each segment using Unicode normalization and case folding.
An import merges by the resulting full path in the catalogue's keyword tree. Keep the native identity and
preferred spelling of an existing path, union its aliases and add new paths. A matching child label under a
different parent is a different term. If an alias would resolve to more than one path or shadow a preferred
term, show the conflict for review. Apply the reviewed merge in one edit. Existing photo assignments keep
their native term IDs. Removing terms is a separate native edit.

### Bank index version 1

An `asset.bank` is one inert UTF-8 TOML index under `assets/`. Its asset entry supplies the bank ID and
name. The same validator runs at check, pack and install without opening any external sample. See the
[complete Bells index](sdk-examples.md#l-bells-a-streaming-instrument-with-a-preset-bank).

| Key | Contract |
|---|---|
| `version` | Integer 1 |
| `entry` | Local ID of an `audio.instrument` or `audio.effect` in this package |
| `[[program]]` | Nonempty ordered list. Each row below belongs to the current program |
| `id` | Unique within the bank, using the SDK entry ID grammar. Resolve exactly `presets/<entry>/<id>.toml` at source and the corresponding indexed `.craftpreset` in that entry’s `presets` list at install. Take the display name and schema-checked payload from it |
| `[program.streams]` | Required exactly when the target declares stream sets. Each set ID maps to an array of SHA-256 digests in binding order, one per declared slot. Hash the entire encoded file, using §2’s lowercase spelling. Equal hashes may name distinct slots |

Reject unknown or duplicate keys, repeated IDs, missing or extra sets, wrong cardinality, malformed
digests, unsupported targets and missing or incompatible presets. No path field, implicit search or
cross-package reference. Bound reads and counts by `package.member`, `package.members`, `wire.depth`
and `stream.slots`. Reject an invalid bank as a unit. External availability is a separate playback check.

**Selection and repair.** Selecting a program creates a host draft for one pinned target. Apply the
ordinary Merge or Replace rules above. For a streaming program stage expected digests with the draft.
Resolve matching existing bindings or use the host picker for new files. Match every set before
committing. A command on an existing placement uses `tx.bind_streams` for a direct binding or to repair
the saved identities without the bank. Check [file authority](permissions.md#inputs-and-folders), format and exact bytes, then prepare a
replacement off the callback if playing. Recheck target revision, both entries, grants and resources at
commit. Switch the whole program in one undo step at a graph boundary. A cancelled picker, failed arm or
stale result leaves the previous program and graph intact. Revoke still retires affected work immediately.

**Saved dependencies.** Use one `SavedRef::Asset` with role `audio_program` for the host-owned selection
manifest, including for a direct stream binding. Its digest covers §2 canonical JSON with `version` 1,
`bank` (local ID), `program` (preset ID), `name` (preset name) and `streams` (the ordered digest arrays
keyed by set ID). For a direct binding the three selection fields are null. Use an empty map for a bank
without samples. Resolve the entry from the placement pin. Bound the name by `placement.display.name`
and the manifest by `placement.value`. Validate set counts before allocating. Visit every array element
as an external dependency during validation, copy, relink, undo, render fingerprinting and recovery.
One manifest covers `stream.slots` (1,024 regions per placement) within `placement.refs` (512 references).
A missing manifest blocks dependent playback. Preserve the original on save. Keep the applied values,
state and stages on the placement. Store no sample pages, filesystem routes, authority or signal state.
Loss of the bank alone cannot invalidate an applied sound. Resolve missing content with fresh authority
before playback.

## 10. Plugin-owned data on nodes and documents

Keep the `DataBag` idea from `plugin-adapter/src/data.rs` and the scoped document
operations from `doc_core`. One persistent bag belongs to a node or the document root.
Use structured namespaces keyed by package ID and entry ID. Each namespace can contain
one map per package digest. The wire form is an array of
`{package_id, entry_id, package_digest, values}` objects sorted by that tuple.
Each `values` object maps a logical key to canonical base64. Keep map order and blob
bounds in the shared codec. A package version is useful as display metadata elsewhere.
The digest identifies the schema owner of these bytes. A new digest gets a fresh map
unless the user explicitly authorizes a declared conversion with the source bytes.

Apply `wire.key` (128 UTF-8 bytes per key), `bag.value` (64 KiB per value),
`bag.keys` (128 keys per namespace and owner) and `bag.package` (8 MiB per package in a document).
Apply `bag.artifact.bytes` (32 MiB of decoded bag data) and `bag.artifact.keys` (65,536 entries) per document.
Charge counts and bytes during decode, copy, history import and draft commit. Include keys in byte accounting.
Quota failure rejects the edit. Carry the ordering, isolation and round-trip fixtures forward.

The gate derives the namespace from the admitted entry. Read requires scoped `document.read`
and write requires scoped `document.edit`. The host owns the node handle and validates the
target again in the edit transaction. Other plugins cannot enumerate, read or write those
values. A user sharing a file shares the bytes with its recipient. DataBag is for data that
can travel with the document. User settings and secrets belong to local protected storage.
Processors receive any permitted placement inputs through the host plan.

Native duplicate, paste and import carry the bags of the owners created. Move retains a bag.
Split clones node bags to both split nodes. The source document's root bag stays with its root
during a fragment operation. Importing a whole document as a nested document keeps its root
bag in that nested root. Import into an existing single root offers an explicit namespace
merge. Combine distinct keys and show conflicting values. Keep both documents intact if
the merge is declined. A copied bag's contents are unmodified opaque values. Node and asset
references that need rebinding belong to typed host data outside the bytes. Delete and
undo operate on the owner and its bag together. A retained, unavailable namespace round-trips
even if no placement refers to it.

### Saved data links

A `DataLink` is host data on a stable editable `TextRange`, set through `tx.link_range`.
The document keeps the last committed text or values and the link descriptor. A file link can name a saved
`Location` and a relative member within it. On a user's Refresh, the entry can resolve the name through
`cx.location(name)` or ask the host to pick the file. An unattended refresh needs a saved location and a
workflow the user started in this session. The grant lives under the package and app profile. Copy and reopen carry
the link and saved text without carrying grant, handle or credentials. When the location is missing or revoked,
show the saved text and offer Relink. A sibling-app link refreshes through the host. A consume-once transfer
supplies only a snapshot.

For [keyed occurrences](document-api.md#keyed-range-refresh) keep the binding ID, directed
story anchors, typed keys, expected schema, accepted source version and value, local style
evidence and last known resolution status through save, undo and recovery. Treat retained
values as document content under the same read policy. A duplicate gets a fresh occurrence.
A cross-document copy may preserve a dormant descriptor under explicit native copy policy.
Never resolve it against a coincident location name without destination approval. A plain
transfer carries the admitted value only. Neither carries approval, active refresh work,
a staged decision or a source handle. Unsupported readers cannot rewrite live links.

A [WordCraft template](apps/wordcraft.md#one-letter-per-record) stores stable slot
and column keys, expected schema and format. Rebind the source on use. A generated
letter keeps its materialized content, without a live link to the recipient list.
Keep native runs, attribution and coupled change relationships through edit, history
and recovery. Rebuild review handles on every load. Neither a compacted revision
index nor a finding is a saved approval. Refuse an editable rewrite when native
relationships or retained foreign parts cannot survive it.

Network, local-service and device broker calls are refused in the core. A saved link supplies no broker authority.

## 11. Copy, drag and transfer

For native user Copy and drag use a versioned Craft fragment only where both hosts
qualify the projection. A common effect package alone establishes no interchange route. The fragment
contains the selected native projection, placement frames in slot order, owned bags,
transitively included assets and reference information. It can carry both live data and a
native appearance where supported. It carries saved pins and no store or permission state.

1. **Capture.** Clone immutable content from the authorized source snapshot. Include embedded
   dependencies, including blob manifests and pages, fallback media, time and units. For references outside the
   selection, include explicit typed unbound slots or offer to copy the dependencies. The user can pick
   a plain target representation if their destination cannot preserve live semantics.
2. **Validate.** The receiving host validates native records, clocks, asset digests, reference
   closure, slot offers and limits before allocation and commit. A fragment keeps a placement
   inert when the package is absent. Unknown record payloads can move with the same owner
   and preserved identity. For a copy needing ID or ref changes, preserve them only if the
   format can prove the record has no affected references or keep the original identity
   space as a nested document. Otherwise refuse the live copy and offer native content when
   available.
3. **Rebind.** Allocate fresh document-local placement, native node and key IDs as needed.
   Rewrite typed references and native links using one remap for the entire fragment.
   External assets outside it become unbound. Resolve them by current document identity,
   an existing admitted binding, or explicit Relink. Never bind a matching raw integer
   in another document by accident. Translate times exactly, or show rounding before paste.
4. **Commit.** Paste, drag-copy and split commit through the app's native edit boundary.
   A move within a document keeps IDs. A cross-document drag creates a destination copy.
   Removing the source is a separate user-confirmed native edit. Undo works in the owning
   document. Drop stale or denied transfers without changing either document.

Each native Paste can reuse the fragment but needs a fresh destination edit and ID map.
Respect stricter kind rules before capture, including [widget copies](#shared-widget-recovery).
The plain guest clipboard carries text under directional `clipboard` approval. Never put
a privileged native fragment on that route. Report any loss of editable content first.

A brokered guest transfer is independent of the clipboard (D172). Use only a bilaterally
offered projection such as [static paths](document-api.md#static-vector-transfer), within
`transfer.value` (64 MiB). No raw placement, bag, source identity space, grant or executable
dependency crosses that boundary. For larger work separately review file export and import.

1. Bind a fresh host offer ID to the approved envelope digest, participants, target, expiry
   and generations. Identical artwork in two user reviews has two IDs. Reject reuse of an
   ID with different inputs. Serialize release and cancellation at one broker authority.
2. Record consumption durably before exposure. Only the winning live invocation may
   receive the value. A crash even in this gap can spend the offer without delivery.
   Never redeliver. After release, revalidate the destination and approval at adoption.
3. Record adoption by offer ID with the destination group in one recoverable decision.
   Keep the receipt private and local, outside portable history. If the host cannot couple
   these writes, withhold that route. Failure before commit leaves the destination intact.
   A restart or retry queries status only. Report `OutcomeUnknown` until the responsible
   journal resolves a missing reply. Fence late adopters before reporting no adoption.
   An expired or forgotten ID is never fresh. A new attempt requires a new review.
4. Undo and redo affect only the destination edit. They cannot unspend an offer, recall a
   disclosed value, refresh a link or remove the source. Keep only the approved native
   result and its native history in the destination document.

## 12. Caches and saved state

A cache can be discarded before every open. Saved placement bytes, assets, data bags and
frozen content must still suffice to read and save the work. Compile and plan caches and tile and audio-block
caches are evictable. A Processor that needs history declares its initial state, checkpoint semantics and replay
path. Keep recent simulation state within admitted memory. Older checkpoints may use the
host-only part of the rebuildable index store. [Compute §7](compute.md#7-cpu-kernels-and-simulation)
defines retention, exact replay and which results a checkpoint can answer (D130).
An absent or unusable checkpoint triggers replay from a valid earlier point or initial state.
Persistent authored initial state belongs in the placement.

Keep the kit's compiled-module cache design, with engine version, ABI, target, compiler
flags and package digest in its identity. Use the app's render caches for derived media.
Key by the exact pin, semantic profile, host kernel revision, canonical effective parameters,
entry state version, opaque state digest, placement data identity
and blob digests and ranges when used, resolved input and asset identities, mask and auxiliary inputs, time mapping,
history, seed, region, extent, scale, color, quality and backend precision. Include status and
fallback provenance for a degraded preview. Distinct placements with identical effective
inputs can share a content result only if the kind admits reuse and current scope is valid.

The cache belongs to the host. Current authorization is checked on use and publication,
as specified in the [permissions chapter](permissions.md#6-files-and-private-data).
Keep bounded evictable caches in the authorized profile partition. Verify integrity on read.
No document depends on a local cache key surviving. To promote derived bytes to a fallback,
validate them and commit a native asset with coverage and fingerprint in one transaction.

### Plugin store

`cx.store(Scope::{User, Library, Project})` selects a package store from session code
([sdk.md §8.5](sdk.md#85-settings-and-the-store)). It returns `Unsupported` where the app has no library or
project bound. A Processor has no store. Use `.cache()` for evictable content and `.index()` for durable content.
The entry marks an index with `rebuildable(true)` when Clear loses time and not work. Keys are logical, at most
`wire.key` (128 bytes), with no paths. A value is a `Data` value, or bytes written in pages of `blob.page`
(1 MiB) and read by range. The Plugins window shows usage and quota for each scope and part, with Clear.
Apply `store.cache` (1 GiB per package, never more than 5 % of free disk) and `store.index` (256 MiB per package
per library or project). For `Scope::User` apply `store.index.user` (256 MiB per package per app profile).
`Craft.toml` states the expected index size (`store.index_expected`) and a raise prompts with the requested size.
User settings continue in the local settings store.

Use the [bound partition](permissions.md#package-resources-settings-and-store) before any lookup,
write or delete, including after restart. Persist its protected scope and dependency identity
alongside the data. A missing or unverifiable binding cannot become the caller's default partition.
A shared quota does not merge key spaces. Clear invalidates pending writes before returning.

The **index schema pair** is a stable `store.index_schema` ID and a positive
`store.index_version` integer declared by the package. It identifies the exact reader
and writer contract for each retained index, including raw pages and vector columns.
Store the pair with the partition's current generation and data, including portable copies.
Resolve authority first. Create a new index only in a verified empty partition with a
complete declaration. Compare the declaration from the exact loaded digest before
opening keys or granting writes. An absent or mismatched pair returns `Unsupported`
without reading values, initializing a replacement or clearing even a rebuildable index.
Rollback changes the running digest only. Discard incompatible evictable cache data.

For explicit conversion require a declared reader for the exact source and a writer for
the target. Stage separately under the same restrictions. Reserve space for both under
the existing quota or refuse without changing either. Recheck authority and the expected
source pair and generation at commit. Switch pair, generation and data atomically.
Fence every pending write by that same comparison. A stale writer gets `Conflict`.
Retain the predecessor under its original restrictions until release or revocation.

At the first slot offering the store, run C14 with a known page. Interrupt conversion
before the switch and reopen with the old digest. Read the original bytes. Then switch
successfully while holding an old write. Require conflict, `Unsupported` on rollback,
and unchanged new bytes through the matching reader. Revoke access and deny both
generations. Refusing all reads fails both byte comparisons.

Separate access to a local index from release into a document. Permit portable data only
when the host has authorized the entire input set for that document, audience and lifetime
under the document's ordinary commit policy. A portable flag, schema or digest alone cannot
authorize this. Apply the same test to saved labels, previews, fallback text and opaque state.
For unknown existing parts preserve the original bytes within the original protection boundary.
Withhold a wider copy or projection when the host cannot establish that permission.

Tie a library or project index to the scope's native identity. For portable index data, the managed index part
travels with its library or project file. A folder or archive carries the part as a managed member. A flat
file carries it through its managed sidecar or portable bundle, with the index part linked in the manifest.
Save a Copy carries that part. A fragment carries only the selected document content. The local cache and the
user's index stay in the app profile, along with settings, grants, locations and broker handles. The host
validates the index against the attached library or project and its revision before admitting reads.

The store inherits the sensitivity of its inputs. Keep a sensitive index under local protection even when its
scope is a library or project. A library or project copy carries portable index data only. When the grant the
data was read under is revoked or expires, the host retires the derived data first. An entry that makes
signatures or embeddings of people declares it with `.derives(Derived::People)`. Such data lives only in that
scoped store, clears with the store and can leave only through a reviewed user action. The host refuses to copy
it into settings, parameters or placement data, so it never enters a placement record, a preset or a fragment.
An index is never a required asset for opening or saving the native document.

## 13. Autosave, recovery, collaboration and web

- **Autosave.** Copy the last committed native revision, including opaque records and native
  asset IDs. Take no guest snapshot during save. A plugin edit that updates saved state
  stages bytes as part of its host transaction, away from audio and render deadlines.
  Keep the prior recovery generation until the new artifact and its dependencies validate.
  Report quota or write failure. The originating document remains dirty where appropriate.
- **Recovery.** Inspect the header and show dependencies without starting providers. Restore a new copy by
  default, retaining pins, labels, keys, blob links and fallbacks. Verify the base, each replayed record and the
  selected revision. Join media only from that revision's validated closure. Package crash markers stay local.
- **Paused Jobs.** A running Job that keeps checkpointing has a `job.unit` budget per unit. It can keep going
  until done, paused or cancelled. At `cx.checkpoint(&cursor)`, commit the unit's transaction into the run's undo
  group and save the cursor under `job.cursor` (1 MiB). The host keeps a local recovery record for the same
  document, target and entry pin. Partition by app profile, installation and variant. Bind the
  [source and retention checks](permissions.md#job-units-pause-and-resume) to the same checkpoint.
  Keep recovery outside portable files, autosave, undo payloads and sync. Use one host journal
  decision for both sides. If that is unavailable, withhold resumable commits. It holds the cursor, the undo group ID, the run's starting source stamp when
  applicable, and a reference to the last checkpoint's committed partial result, if any. Record them with the
  unit's commit so recovery finds one complete checkpoint.
  Uncommitted work is dropped after interruption. Cancel ends recovery. Keep only the committed
  history and independent outcome records. Bind the cursor to the accepted target write ID
  and lineage, then issue a fresh live generation on verified reopen. A matching payload
  alone cannot reattach it. After pause or interruption show **Resume** for an
  eligible checkpoint. If retention expires remove the cursor and its dependent recovery data.
  Reopening shows the committed result and runs no Job. Resume is a user action. Re-admit the exact entry and
  target, obtain fresh handles and read the saved cursor through `cx.cursor::<T>() -> Result<Option<T>>`. Continue in the
  same undo group. Source-dependent analysis still uses the run's original stamp at commit.
  A run without a saved cursor starts again only on an explicit request. On cancel the host offers to keep
  the last checkpoint's result or undo the run's group. `JobEnd::{Done, DoneWith(report), Partial(result)}` records how
  the run ended. A document copy carries committed edits and their assets. The resume record stays local.
- **Collaboration.** Replicate accepted native groups with the records, bags and immutable
  assets needed to apply them. Validate the entire [shared edit](#undo-and-shared-history)
  before exposure. A peer without the package keeps the same bytes and marks stale results.
  Never replay a guest call, hook or migration to apply a group. Keep previews local.
- **Shared widgets.** A widget stores one state record per author as part of its native placement. The host
  assigns the author from the accepted edit's identity. Apply the [ordering and rendition rules](#shared-widget-recovery)
  below. A replica never invokes the guest to apply, open or repair a remote edit.
- **Web.** Keep canonical snapshot bytes and their media, manifests and pages. Stage immutable
  members and pin them against collection. In one IndexedDB read-write transaction compare the
  current head and owner generation, verify membership and switch head, references and recovery
  record together. Require completion, then validate the entire closure on restore. A separate
  store needs a proven durability and retention barrier before that switch. Without it keep
  the closure in the same database or refuse save. Abort or quota failure keeps the previous
  head and unsaved edits. If the newest closure is incomplete, offer a verified previous
  revision explicitly. If the bucket is gone, require a surviving independent copy. A reviewed
  [download](permissions.md#output) cannot attest that the copy reached disk. Never claim
  recovery from an evicted cache or carry approval in a synced or re-imported file.
- **Multi-file projects under sync.** Stage a complete candidate generation and record its base revision, exact file
  identities and digests in the recovery journal. Guard the manifest switch with the backend's compare-and-publish
  primitive. The guard covers base member changes even when the manifest did not change. Verify the base and
  candidate closure at handoff. Retain the prior complete snapshot and reconcile an
  interrupted commit against the journal before replay. If a sync client changed members or the base, report
  `Conflict` and preserve both recoverable versions. A backend without the required guard refuses in-place commit
  and can offer Save a Copy. Recovery never combines files from different generations.

### Save outcomes

Track an edit, primary save, recovery copy, collected bundle and exported files separately.
A committed edit is already undoable. A save never adds a second undo step. Capture an
immutable revision and retain its entire reachable closure, including pages held by pending
readers. Charge old and new generations, stage, decoded validation, backups and retained
history at peak. Stream bounded members off the UI lane. Refuse before switching if a
required allocation, base guard or first incompatible-save backup cannot be secured.

For each destination record a unique operation ID, expected previous head and member
identities, candidate revision and closure digests. Write and verify immutable members. Independently reopen the staged candidate with the actual native reader. Compare its full owner-and-slot walk, persistent IDs, exact frame bytes and dependency members with the accepted native revision. Reject missing, extra, duplicate or moved records or dependency edges. Guard the switch against the expected base and live authorization.
Keep the decision recoverable across interruption. Use an atomic head with its operation
ID or an equivalent exclusive, journalled protocol. A matching path or digest alone cannot
prove which writer published. Keep new recovery stores outside old cleanup namespaces.

| Evidence for this operation | Result and permitted action |
|---|---|
| No switch, or journal proves abort | Keep the previous head, dirty edits and recovery copy. Release only this operation's unpublished stage. |
| Switch proved, required persistence acknowledgements missing | Report saved with uncertain durability. Preserve the prior verified generation and a recovery warning. Resolve the outstanding barrier or explicitly save a new copy. Never roll back or replay on the strength of an error return. |
| Switch and required barriers proved | Acknowledge this revision on this destination. Only a primary save of the still-current revision clears dirty state. Reclaim only generations outside every retention root. |
| Reply lost, changed owner, or contradictory evidence | Keep both candidates. Resolve by operation and head history under the guard. Report conflict for a proven competing change, otherwise unknown. Block retries and pruning on this target while unresolved. |

Cancellation before the switch wins only if it prevents the switch. After it, report the
actual result. A later invalid read quarantines the candidate and offers a verified earlier
generation explicitly. Never splice assets across generations. Apply the same distinction
between a move and its acknowledgement inside [file publication](permissions.md#output).
A set can still require guarded compensation. An existing-folder journal cannot promise
simultaneous visibility to other readers. See the [two library pins](research/persistence-review.md#after-the-file-changes).

### Undo and shared history

Compare the whole authored change including private bytes, bags, opaque extensions, pin,
tracks and asset links. A state-only change dirties the document. An identical local set
creates no history. Record before and after images or an equivalent reversible delta with
their asset leases. Keep allocator high-water marks outside reversible content. Never merge
a drag across an upgrade, accepted peer change or history boundary. Undo and redo restore
authored bytes without guest calls. Neither restores grants, live handles, Job cursors,
transfer receipts or external files. Advance the live placement generation on replacement,
deletion and history restore, even when the prior pin returns. Revoke outstanding projections
and recheck exact digest, target generation and relevant read stamps on use and commit.
An unrelated edit need not invalidate a result with a proven independent read set.

On a shared document order accepted groups. Deduplicate each by immutable operation identity.
Rebase only when every dependency still holds and intent is preserved. Distinct lane and
key IDs permit an attempted merge. Revalidate the entire result including exact times,
neighbour easing, links, owner lifetimes, schema, asset closure, quotas and rendition stamps.
Keep each private state, typed value or named blob and its stamp whole. Order an independent
blind replacement as one write only where the native policy permits it. A stale dependent
write, pin race or invalid union conflicts as a group. Retain both candidates for authorized
resolution. An upgrade changes the schema for the whole placement.

Condition a shared inverse on authorship, the current accepted write IDs for the entire
group (including tombstones), surviving dependencies and current permission. Apply as a new
group. Redo targets that inverse by its new IDs. A later peer write of identical bytes is
still a different write. Never skip contested members and revert the rest. Preserve unrelated
peer changes. If reconnect loses proof of identity or a grouped Job cannot be inverted intact,
refuse the inverse and offer review. Invalidate resume when its committed result is undone.

### Shared widget recovery

D134 refines D25 and D87. The host maps a verified editor to **one** opaque author key in the
document across tabs and reconnects. Keep the mapping outside portable content. A profile name,
transport client, folder owner or key in imported bytes proves no such identity. Withhold shared
interaction where identity or authoritative order cannot be established. A standalone document
can use its single host journal and local profile. A disconnected replica cannot declare itself
authoritative.

1. Capture lineage, branch, owner and placement generations, entry pin, schema, displayed input
   digest, editor and intent ID. Validate the interaction and editing role. Stage only that author's
   replacement with its expected write. A stale local draft never enters the journal. Persist the
   local edit, immutable intent, base, predecessor intents and undo together before acknowledging local save. Show pending
   changes separately from the confirmed snapshot.
2. On join settle known intents by ID and digest first, subject to current visibility. Never execute
   them again. Check new work against current rights, scope, lineage and pin. Serialize changes to
   one key by host acceptance order. Require the expected predecessor or report a conflict. If the
   action read other records, also require their unchanged digest. An action based only on `mine`
   and unchanged parameters can survive another author's vote. Keep rejected candidates out of the
   confirmed document. Preserve a recovery copy with reason or quarantine it on loss of access
   under host retention policy. Hold dependent intents for new review when any predecessor fails.
   Unrelated records can still settle.
3. Replicate accepted whole writes in order, including deletes. Buffer gaps within budget or obtain
   a confirmed snapshot. Keep deletion keys until a durable checkpoint rejects all earlier retries
   and late inverses. Resolve uncertain receipts against that journal or stop with unknown outcome.
   An inverse replaces only the actor's still-winning write with a new write, even when values repeat.
   For divergent accepted branch histories retain displaced candidates for explicit reconciliation.
   Never combine incompatible pins. Refuse an oversized union before publishing the merge or picture.
4. Bind `SavedRendition.inputs_digest` to ordered author keys, write identities, values or deletions,
   pin, schema, public question and options where present, parameters, resolved dependencies and layout.
   Publish the picture, materialized children
   and accessible summary together for that digest and coverage. On mismatch mark visual and accessible
   output **out of date**, disable obsolete hits and block final use. A later admitted local render
   can replace the rendition only while its inputs still match. For [public choices](kinds.md#elementwidget1)
   derive counts and equivalent accessible text directly from the live map in one pass. Label pending
   totals local. Never add subtotals or treat an old custom graphic as the host tally.

A move within the document keeps identity. A same-document widget duplicate starts a fresh placement
and empty author map with a new initial rendition, or becomes a labelled static copy on explicit choice.
Cross-document copy offers only reviewed inert artwork and summary. Strip identities, author bytes,
timers, live links, grants and pending intents. Refuse if the loss is unacceptable or the rendition is
stale. Preserve the original and its queue. Restore the same document only from verified lineage and
journal, never from a file name.

## 14. Per-app format work

The first writer of a native Craft plugin record must require a feature-aware reader.
Use the next format version at the consuming pin, and reserve it with the format owner
before implementation. The numbers here describe the December snapshots. Plugin-free
old inputs upgrade through their native migration path. Validate the actual serialized
file and every alternate reader. A version bump that an old reader ignores is insufficient.

Compute the minimum reader from every retained root in the artifact, including hidden
branches, version history, inert legacy attachments and required assets. Gate the outer
container and each independently readable snapshot. Never downgrade because only the
visible document is empty. Reject records disguised under a pre-feature version before
legacy migration or repair. A separately managed recovery root needs its own gate. If
unknown dependencies cannot be enumerated, retain their entire possible owner and asset
space within budget. Refuse edits, compaction, remaps or forwarding that cannot do so.

Preserving unknown records comes before every adapter level, including L0. A reader for a supported native envelope
must round-trip opaque records before its app offers any plugin level. The offer remains the source of truth.

| App and current format | Placement location and change | Unknown data today | Old-reader behavior with new native file |
|---|---|---|---|
| EffectCraft · `.ecproj`, `craft-ecproj-format` schema 2 | Schema 3. New tagged effect group in `PropGroup` using its durable UID. Root and node bags. Header check before repair. Carry through XML, collect, templates and workers. | Typed `Project` and property groups drop extra keys. Some unknown variant tags refuse decode. | Schema gate or unknown tag refuses edit. Check ordinary, compact and XML reads. |
| FilmCraft · `.fcproj`, `craft-fcproj-format` schema 22 | Schema 23. New tagged effect variant and project-allocated placement ID in the clip/track/sequence effect list. Include transition and source graphic slots as enabled. Folder manifest layout 3 for plugin-capable history. | Typed flat reader loses extras. Folder overlay can preserve some keyed objects while replacing anonymous arrays and typing historical items. | Flat reader refuses newer schema. Gate folder layout 3 and each historical cut. Checkpoints bypass the manifest and need their own refusal test. Isolate recovery from legacy cleanup. |
| PhotoCraft · `.pcraft`, `craft-pcraft-format` manifest 1 | Manifest 2. Put the tagged record in the smart filter or live layer entry. Keep media in the existing bundle and carry records in layer, smart-content and document clones. | Typed app manifest conversions risk nested extra-field loss. | Unsupported newer manifest. A supported native rendition can still be offered by an inspection reader. |
| VectorCraft · `.vectorcraft`, `craft-vectorcraft-format` envelope 5 and body 3 | Envelope 6, body 4. Tag the live appearance entry on its `NodeId`; Element nodes retain native geometry bounds and fallback assets. | Top-level extra and foreign maps survive. Nested typed preservation is unproved. | Envelope refusal or rendition inspection. Test the placed-document parser separately. |
| FigCraft · `craft-figcraft-format` flat/archive version 1 | Version 2. Native node extension or widget tag keyed by `NodeId`. Include frames in every archive version, branch and collab diff. Require a v2 root even for branch-only records. Leave foreign `plugin_data` inert. | Typed nodes and reconstructed history risk losing extras. Free-form node plugin data is modeled today. | Refuse edit before document decode. Archive previews may show an inert rendition. Check history independently. |
| AniCraft · `.anicraft`, shared base 3, app writes up to 6 | Version 7 when needed. Store durable identities and live filter, player binding or Element records on their owners. Native sampled eases need no live pin. Preserve optional author data separately. Never save a player continuation or run state. Extend representable-version selection and recovery copies. | Typed JSON risks dropping keys. App rejects explicitly newer versions. | Version 7 refuses edit in older app readers. Test stage and cut recovery. |
| LightCraft · catalog journal and snapshot v17 | Version 18. Persist the record in the photo's develop recipe/version or catalog node. Store blob manifests and pages under managed media. Count references across the item's saved versions before committing its recipe or snapshot. Under the catalog lock checkpoint the new-format snapshot before accepting plugin operations. | Typed op replay and compaction risk key loss. Newer catalog header is already a refusal boundary. | Snapshot version guard refuses old writers before log recovery. Preserve the pre-upgrade backup. |
| MaterialCraft · `.mcraft`, SBS XML default grammar `1.1.0.202401` | New native archive layout 2. Put required root `package.craft.xml` and native layout metadata in the archive. Carry placements on graph nodes in the Craft XML namespace. Keep graph IDs in the native package and assets under its resource table. | Typed SBS parse and emit. General unknown XML preservation is unproved. | Old archive reader expects exactly one root `.sbs` and refuses this layout. Isolate layout-2 recovery from the legacy pruner. Keep loose SBS as interchange with explicit conversion rules. |
| TextureCraft · `.tcraft` project 4, `TCTX` tiles 1 | Project 5. Put records on ordered filters and generators of stable layer IDs and texture sets in `project.json`. Keep binary tiles untouched by the record codec. | Typed project layer conversion risks extra-key loss. Shared neutral `craft-tcraft` JSON can retain opaque nested values. | Project version gate refuses newer data before layer decode, including threaded and recovery reads. |
| SoundCraft · `.scraft`, `craft-scraft-format` session up to 3 | Session 4 for inert foreign records and tagged placements at inserts, instruments or clip processors. Durable ID instead of slot ordinal for automation. Keep freeze audio as native media. | Typed session risks extra loss. Modeled insert already carries raw state and named processor data. | Refuse newer session before typed write, in both linked and bundled reads. |
| DesignCraft · `.designcraft`, `craft-designcraft-format` version 5 | Version 6. Item effect stack and story-owned inline anchor for field/object. Persist asset refs before compaction and use the same path in book, snippet and recovery writes. | Typed writer and compaction risk losing nested extras. | Newer document refusal or qualified read-only preview. Check book chapter and snippet readers. |
| WordCraft · `.wcraft.json`, typed `wordcraft-engine` JSON with no verified version field | Add `.wcraft` ZIP family version 1 with a required manifest and `document.json`. Use stable inline anchors and tracked block IDs. Keep plugin-free JSON readable. DOCX, flat Word XML and ODT remain conversions with explicit fallback or refusal for live semantics. | Typed native JSON can discard keys. Retained DOCX paragraph XML depends on unchanged fingerprints and is omitted in native JSON. | An old JSON decoder defaults fields and could open an empty document from an unfamiliar object. The new ZIP has no Word package parts and old readers must refuse it. Separate recovery from old JSON slots. |

#### Additional document envelopes

| App | Placement location and change | Unknown data today | Old-reader behavior with new native file |
|---|---|---|---|
| [LoopCraft](apps/loopcraft.md) | New outer envelope for kit and inert hosted records. Keep rack and playlist ownership. | Study only. Repair can reset a newer version. | Require refusal before repair. Block new writes until demonstrated. |
| [DeckCraft](apps/deckcraft.md) | Use a distinct native package for live placements. Give it a new MIME type, format identity and required versioned manifest member. Omit the legacy `presentation.json` entry. Index by typed owner and local ID. Retain inline metrics, chart links and last good values beside native marks and text. | Foreign chart retention gives no guarantee for nested native placements. | The v1 path expects `presentation.json` and checks the format after decode. A numeric bump alone is insufficient. Require refusal by all legacy open, fallback import and recovery paths before enabling writes. |
| [Craft Anything](apps/craft-anything.md) | On the v10 baseline upgrade the manifest to v11 before adding recipes. Reference the exact evidence generation and separate publication journal. | Preserve opaque records under the manifest lock. Historical booleans lack the roster and source stamps for a current verdict. | Check version and expected generation before saving or migrating. Test old writer refusal on active, recovered and exported projects. Keep viewer bundles inert. |
| [NoteCraft](apps/notecraft.md) | One versioned generation covers affected bodies, order, day keys, occurrence and ink maps, attachment refs and placements. Bind private review history to the local learner separately from shared card content. | A body check misses companion changes. Preserve exact old and proposed bytes, including absence, with the durable decision and each member identity. | Require a versioned root that older writers refuse or a detached native copy. Do not rely on a hidden file an older writer can ignore. |
| [MailCraft](apps/mailcraft.md) | Keep local-only batches, overlay and receipt journal in a versioned local store bound to account, lineage and stable item ID. Keep sidecars out of wire messages. | Check legacy, split and index paths separately. A rebuilt index cannot restore a grant or convert a local-only copy into a connected draft. | Check the store and required companions before migration, repair or auto-save. An old client must be unable to enlist these copies for sync. Otherwise isolate the new store and refuse in-place upgrade. |
| [PdfCraft](apps/pdfcraft.md) | An inert sidecar binds records to the saved PDF lineage and revision. A portable native copy contains both in a versioned envelope. Plain PDF carries standard appearances. | Preservation of private PDF keys on full and incremental writes remains unproved. No placement depends on those keys. | A legacy viewer may read the standalone PDF. Unsupported portable envelopes refuse edit before extraction. Any change to the PDF revision breaks the sidecar binding pending explicit reconciliation. |

In NoteCraft, keep members locked or conditionally replace each against its expected identity
and bytes, including on rollback. Before a durable commit decision recover the old set.
After it finish the new set. A third version, ambiguous identity or missing journal evidence
freezes affected writes and raises a conflict. Do not expose a partial index or replay guest
work. A private learner journal binds to the exact committed card revision. Never sync or
export it with ordinary page content. Test interruption between each pair of member changes,
including a metadata-only edit, an ink-only edit and an external delete.

For a deck with a future placement on a chart series, edit a different slide, recover, save and reopen with
the package missing. Require identical opaque bytes, owner, last good values and inline metrics. Duplicate the
chart and verify independent remapped owners and no copied refresh authority. Try the recovered file in the
old writer. It must refuse before modifying a byte.

For a signed PDF, add a local recipe, save its sidecar, move the pair and reopen. Verify the signed bytes are
identical and the record survives a portable round trip without a guest. Swap the PDF for another revision
at the same name and confirm the sidecar stays detached. Interrupt a save between the two member writes.
Recover one complete generation or report a conflict. Bind owners to verified mappings across
renumbering. Refuse ambiguous recovery even when page counts agree. Exclude transient password-field
values from the sidecar, thumbnails and restored guest projections. Sanitized release must omit the sidecar and history,
including through a subsequent save. Reject an unknown envelope version before touching either input.

The EffectCraft and FilmCraft placement variants are initial live-write gates. EffectCraft
uses the existing group position and uid in `project/src/props.rs`. FilmCraft extends
`EffectInstance`, ID allocation, `FragmentIds::effects` and project folder equality so
state-only edits are stored. Preserve nested-source sharing in both apps. Check EffectCraft's
project import and templates and FilmCraft's history restore using two different schema
versions in one container. Keep MaterialCraft's archived dependencies below the resource
directory in layout 2. Require the new XML root and layout metadata before decoding native
graph nodes. In WordCraft, reject an attempt to write live records through the legacy JSON
route and offer the native package destination. Keep the old file until the new copy validates.

### Shared work in craft-libs

1. Add `StoredPlacement` and a bounded JSON, binary and XML codec in `craft-format`. Use one shared frame budget per native decode or construction pass and preserve untouched payload bytes exactly. Provide `ForeignRecords` as a fallible inventory derived from the native owner walk. Check unique owners, positions and occurrence IDs, exact bytes and complete dependency membership. Keep origin and slot order in the native model.
2. Reuse `document-bundle` and per-format containers for asset membership, verified
   lengths, unique names, aggregate limits and lazy read. Pin referenced fallback media
   through compaction, copy, checkpoint and recovery. Keep typed values, blob manifests and pages under the same
   reachability rules. Reclaim a placement's data after saved state and retained history release their references.
   When an opaque record's dependency closure is unknown, keep its carrier's potential dependencies. Report any
   unresolved live asset with the owning placement.
3. Extend `craft-doc` for inert frame inventory and safe rendition inspection. A preview
   may expose present metadata under budget. Index and browse with zero dependence on a
   local plugin store. A summary or manifest index derives from frames. It cannot override
   a pin or supply an alternate payload.
4. Share version gate and fallible write fixtures. Every app crate supplies the native
   attachment points and migrates its own base grammar. Test the old binary or exact reader
   against every new carrier. Any old reader that would decode and rewrite with loss blocks
   release of live writes for that carrier. A present-day reader must handle both a
   recognized inactive record and an opaque future record under a supported outer grammar.
5. Validate before publication. Qualify each `craft-atomic` pin and native revision backend
   against [save outcomes](#save-outcomes), including failures after replacement. Retain the pre-upgrade file on the first
   incompatible save. Merge the shared change first and update each app's existing
   craft-libs pin with its complete writer/reader pair. A shared library version ceiling
   alone cannot qualify the typed writer.

craft-libs treats payload bytes as opaque. The kit supplies typed projection and conformance.
Neither layer needs the other as a Cargo dependency. The apps join the shared frame
and the kit's record version with a checked conversion. Future native envelopes that
change app semantics still use the app's newer-file guard. Within a supported envelope,
an unknown plugin kind, slot subtype or payload version stays inert and saveable.

## 15. Old documents

The reader keeps legacy data and displays an inert placement. Rules for the old loader
end at the file boundary. No API 3 code, upstream loader, native foreign binary, JavaScript,
or compatibility runtime runs to inspect, save or repair the document. Foreign records stay inert across editor, headless, offline and helper paths.

| Legacy data | Open and re-save |
|---|---|
| Archived API 3 EffectCraft | Keep effect group, animated properties, display data, references and opaque node/project data. Preserve `plugins`, `plugin_refs`, `plugin_files`, project and layer `plugin_data` and the original identifiers as legacy records. Treat file paths as inert historical text. |
| Older upstream effects, smart filters, widget or script bindings | Preserve tagged/native data the format actually saved. Unresolved effect IDs get an inert marker with any saved properties. Keep native edits made previously. Retain foreign data in its original owner or a bounded legacy frame. |
| [SoundCraft](apps/soundcraft.md#49-removing-foreign-hosts) and [LoopCraft](apps/loopcraft.md#7-persistence) hosted records | Capture before repair. Preserve the original kind and ID, owner, order, routes, sample references, opaque state as stored, parameters, preset, active and bypass flags, automation and frozen media wherever present. Mark unavailable. Keep unresolved lanes attached to that occurrence. For affected sound use exact freeze coverage or §4 silence. Stop final output without required coverage. |
| Ordinary old app content | Continue the native version migrations and use built-ins identified by that native format. Data with no saved marker cannot reconstruct deleted private state. |

Use archive labels or saved IDs to help people find the placement. A missing digest means
unknown identity. Dotted or delimited references remain visible historical data.
No installed-prefix inference creates authority. Inert records have their own native tag
and require the same format write gate when carried forward in a new container.
For ambiguous old data, preserve the original bytes and show a related diagnostic.
Offer Bake from materialized native output, explicit replacement from a new entry, or
Remove. Explicit replacement may copy reviewed typed parameters and keys through a
document-native mapping. API 4 guest migrations accept only declared API 4 source state.
Keep the original record in undo and in the pre-upgrade backup.

## 16. Acceptance relations

Run through the public save/open/execute/output route in each applicable app. Preserve
the archived `SavedRefs`, `Guarded`, data and undo fixtures where their behavior still fits.
Carry these relations and the [acceptance matrix](research/persistence-review.md#acceptance-matrix)
into `craft-plugin-test` and adapter conformance. The matrix defines the failure cuts.

- Round trip through JSON, binary or XML → equal native placements, exact opaque bytes and equal fallback assets.
- Two records of one package reordered with one unavailable → each keeps its own pin, lanes, slot order and state.
- Open with package absent → zero guest calls, fallback visible, unrelated edit and save preserve the record.
- Open with exact digest disabled → zero guest calls, disabled status, identical pin and bytes after save.
- Exact digest unapproved or revoked → denial without a new grant, stale work or published output.
- Exact digest approved and already enabled → zero calls during open, first admitted demand resolves the saved entry.
- Same version rebuilt at another digest → Different Build and unchanged saved state after another save.
- Only newer version installed → exact saved pin retained and no migration until the explicit upgrade is accepted.
- Only older version installed → exact version required and no automatic downgrade.
- Equal migration inputs in fresh runtimes → equal canonical output or equal deterministic refusal.
- Migration trap, stale target, rejected loss or quota failure → no change to fields, assets, revision or undo.
- Accepted migration then undo and reopen → original exact pin, refs, keys, fallback and opaque state.
- Copy, paste or import twice → fresh owned IDs, unchanged pin and bag bytes, correct typed references.
  A split keeps the continuing owner's identity and allocates fresh IDs for new occurrences.
- Copy with unresolved external reference → unbound input with the correct contract and no inherited authority.
- Generate reorder, duplicate, insert, delete, undo, redo, autosave and recovery sequences with built-ins beside opaque placements. Check persistent identity, exact payload bytes and native order after independent reread. Change one fixture to have a dropped field, duplicate identity, ambiguous owner, bad frame length or unsupported outer format and require refusal before the writer replaces the source.
- Missing required live output versus unrelated unused plugin → first blocks before publication, second produces the
  requested output.
- Approved rendition versus stale, incomplete or draft rendition → first delivers with its warning and receipt, second
  is ineligible.
- A direct still, clipboard flavor, batch sink or callback with a mid-run revoke → no newly published unauthorized
  result.
- Native recovery copy containing unavailable placements → same graph, pins, state and media with zero guest calls.
- Delete all caches, reopen and repeat a bake fixture → saved presentation survives and replay uses the same declared
  inputs.
- Collaborator without plugin applies an accepted state update → same record bytes and display, zero replicated guest
  calls.
- Independent edits merge only after full validation. Two moved keys at one tick or a stale dependent
  replacement conflict without publishing a partial group.
- Signed PDF carried in a portable bundle → unchanged PDF bytes and signature, exact sidecar records and no guest calls.
- Sync changes a file during a multi-file save or restart → explicit conflict and a recoverable complete revision.
- Missing field or anchored object → layout and accessibility use saved measurements with zero guest calls.
- Missing plugin with placement data → value type, version, digest, source stamps and bytes survive save, copy and
  undo within the native limits.
- Split or same-document copy with a named blob → fresh ID for the new occurrence, common page references and one quota charge.
  Copy to another document → a self-contained destination with quota charged in its scope.
- Trim, slip and source-keyed retime → covered source times reuse analysis. Relink or changed upstream input
  → stale badge. Unrelated edit during a Job → an unchanged source stamp allows commit.
- Missing page or Clear → required data is missing and the kind fallback applies. Undo of Clear restores references.
- Pause, close and reopen with durable eligibility → the last committed unit is visible with Resume. Explicit Resume gets the cursor and
  fresh handles. Opening sends no Job call.
- Failure moving a file in an all-or-none publication → reconcile each switch. Restore reviewed overwrites
  and remove only attributed outputs under guard. Uncertain ownership blocks further writes. Per-item publication keeps the completed items and records outcomes per file.
- Concurrent independent widget edits → both author records survive. Show the host tally or explicitly stale fallback without
  running the widget.
- Saved snap through an entity generation change → explicit remap or a dangling reference, with the saved parameter.
- Move a project bundle → its portable index moves with it. A saved data link opens as a name and previous value
  when the receiving profile has no location grant.
- Draft proxy or mismatched pixel grid → no final rendition or full-resolution Bake.

## Open

- Which native fallback representations and final coverage can each initial app certify
  with fixtures for HDR, routed audio and vector/print output?
- Run the pinned WordCraft and MaterialCraft binaries against the proposed carriers and isolated
  recovery roots. The source and pruning checks do not prove end-to-end refusal.
- Can WordCraft's existing content-control anchors survive tracked changes and clipboard
  moves, or do live fields need the new story and paragraph keys from the document API?
