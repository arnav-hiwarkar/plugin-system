# Documents that use plugins

12 December 2026 · Design specification. Nothing in this chapter has been built yet.

This chapter specifies [spine §9](00-spine.md#9-documents-that-use-plugins).
The kind names come from [Appendix A](00-spine.md#appendix-a-kind-names-version-1).
The evidence is the [app inventory](research/app-seams.md), [kit audit](research/kit-audit.md),
[EffectCraft audit](research/effectcraft-audit.md), [prior art](research/prior-art.md) and
[paired format study](../redesign/pair/formats.md). The app inventory is a source trace.
The old-reader outcomes below are release requirements with source-based predictions.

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
   and accepts a checked conversion. The host runs the newer entry's pure migration on a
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

The native node, ordered slot, or dedicated attachment collection owns each placement once.
The app may use a persistent native identity, such as EffectCraft's property group UID, as
the placement ID if it is unique in the document and survives every supported save route.
Allocate durable placement IDs for stacks whose items currently use an ordinal.
IDs are document-local. Copy allocates new IDs. Move keeps them. History restores them.
A placement is distinct from a live engine instance, and a shared source has one placement
even when several nodes refer to its output.

Use structured fields for identity and one validator for package IDs and entry IDs in the
manifest, on disk and in the resolver. The spelling `com.example.paper/soft-light` in the
spine is a display form. The package field holds `com.example.paper` and the entry field
holds `soft-light`. The kind name contains its dot and has a separate integer version.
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

### Rust shape

The shared format crate holds the framed record. The kit projects a known record into
checked wire types. Native owners hold the record and the slot data the kind does not own,
such as an effect mask, clip envelope, or surrounding field style.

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
    fallback: Fallback,
    display: MissingDisplay,
    extensions: BTreeMap<ExtensionId, RecordBytes>,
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
    keys: Vec<ParamKey>,
}

pub struct ParamKey {
    id: KeyId,
    at: RationalTime,
    value: ParamValue,
    interpolation: Interpolation,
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
}

pub struct Fallback {
    rendition: Option<SavedRendition>,
    measured: Option<MeasuredFallback>,
}

pub struct MeasuredFallback {
    size: LayoutSize,
    baseline: LayoutLength,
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
replacement. It never merges bytes within it. Collaboration applies these rules independently (§13).

`placement_data` identifies a typed, versioned blob of at most 16 MiB. The referenced asset is part of the saved
placement's dependency closure and travels with the document. This keeps the 8 MiB frame limit in force. The host
preserves the blob and its type and version on save when the plugin is missing, off or incompatible. Only a session
entry of the same package with `document.edit` for this placement can replace the blob in a transaction. The Processor
reads the committed value as an input. It has no calls to read or change the record.

`Fallback` always exists. A null rendition selects the kind's built-in fallback in §4. Inline fields and anchored
objects must carry measured size, baseline and accessible text as host-readable data. Opening and laying out the
document can use those values without running the entry.
A newly authored Element must commit with an initial validated rendition. A later edit
can retain that rendition as stale when its input or coverage changes.
`RenditionContent` is one of `raster`, `audio`, `notes`, `geometry`, `values`,
`text`, `display_list`, or `table`. Except for inline plain text, the tag carries stable
document asset IDs with a digest, or a map of output port IDs to those references.
The kind registry enumerates legal tags and required outputs for its contract. Each rendition
has `coverage` with typed selectors for extent, interval, output ports and target profile.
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
`StoredNodeKey`, `StoredAssetKey` and `ClockId` are native identities through a host mapping.
The document API's live `NodeId` handle is issued only after the host resolves a stored key.
Versioned identifier fields are bounded. Entry, parameter, choice, ref and port IDs use lower
ASCII identifiers of 1–64 bytes, starting with a letter and continuing with letters, digits,
underscore, hyphen or dot. Use the kit's namespace validator for package IDs. It keeps the
existing 64-byte limit and dotted segments. Package version uses the manifest's SemVer
grammar, capped at 128 bytes. Keep the whole version text when comparing a pin.
Runtime indexes, slot positions and resolved handles stay outside the record.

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
- Interpolation is `{"type":"hold"}`, `{"type":"linear"}` or
  `{"type":"cubic","out":[x,y],"in":[x,y]}`. The cubic arrays give normalized time
  and component-value offsets from the segment endpoints. The time control points are
  at `out.x` and `1-in.x` in segment coordinates and must be monotonic. Multicomponent
  `y` uses a value array of matching dimension. The kind profile owns other interpolation
  forms. The host preserves a track with unsupported interpolation, marks the placement
  unavailable for evaluation and keeps its native owner editable.
- Blob strings use standard padded base64, with zero unused pad bits and no whitespace.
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
| `SavedPlacementData` | `data_type`, `version`, `asset`, `digest`. The asset holds the bounded blob under the native asset codec. |
| `MeasuredFallback` | `size`, `baseline`, `accessible_text`. Size is two finite nonnegative lengths in the kind's named layout space. Baseline is a finite length in that space. Text uses the inline fallback cap. |
| Rendition `content` | `type` plus `text` for inline text, otherwise `type` plus `assets`, a map from port ID to `{id,digest,role}`. A single-output kind uses port ID `main`. |
| Rendition `coverage` | `profile`, `ports`, `extent`, `time`. `profile` names a kind-defined surface profile, `ports` is an array of covered IDs sorted lexically, and the kind supplies the shape of `extent` or requires null. |
| Coverage `time` | Null for static data, otherwise `clock`, `start`, `end`, `step` in the declared clock. All times use reduced rational pairs and `step` is positive. The interval is `[start,end)`. |

The record version fixes this outer grammar. Kind versions fix vocabulary such as
node contracts, asset roles, extent coordinates and buffer layouts. Asset and node keys
serialize in their native format's canonical key form, capped at 128 bytes each. A parser
must validate the required type tag and checked ID forms before attempting to bind them.
An unknown placement's frozen frame header still gives its position and local identity.
When the kit cannot read its payload header, use a generic icon and the slot's local
caption, keep the entire payload, and apply Block if any output depends on it.

Shown decoded and indented for inspection, the payload for one saved Radius value is

```json
{
  "display": {"icon": {"type": "generic"}, "name": "Soft Glow"},
  "entry_state_version": 1,
  "extensions": {},
  "fallback": {"measured": null, "rendition": null},
  "opaque_state": "",
  "params": {
    "radius": {
      "animation": null,
      "value": {"type": "scalar", "value": "4030000000000000"}
    }
  },
  "pin": {
    "entry_id": "soft-light",
    "kind": {"name": "raster.effect", "version": 1},
    "package_digest": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
    "package_id": "com.example.paper",
    "package_version": "1.2.0"
  },
  "placement_data": null,
  "refs": {},
  "retired_params": {},
  "seed": "7",
  "semantic_profile": {"id": "default", "version": 1}
}
```

Radius is 16 in the entry's canonical unit. A display range or a localized slider label is
irrelevant to decoding it.

A keyed edit replaces `animation: null` on the same `radius` lane with

```json
{
  "clock": "layer-seconds",
  "keys": [
    {"at": ["0", "1"], "id": "71", "interpolation": {"type": "linear"}, "value": {"type": "scalar", "value": "4030000000000000"}},
    {"at": ["3", "2"], "id": "72", "interpolation": {"type": "hold"}, "value": {"type": "scalar", "value": "4040000000000000"}}
  ]
}
```

The host applies each key's interpolation to the following segment. In this example,
Radius goes from 16 to 32 in one and a half layer seconds. The key IDs survive edits and
reordering of other lanes. The track's final key holds its value.

| Carrier | Embedding |
|---|---|
| Native JSON including ZIP members | A slot with the required tag `craft_plugin` contains the frame as an object. `id` is a decimal string, `bypass` is Boolean, `record_version` is u32, and `payload` is base64. The app owns ordering and association with the node. |
| Binary project section or archive part | Use a length-delimited frame in the native record. Header is u64 placement ID, one bypass byte 0 or 1, then u32 record version, then u32 payload length, all little endian. The record contains exactly that many payload bytes. The container identifies the section. |
| Native XML | A slot contains `<c:placement xmlns:c="urn:craft:document:plugin:1" id="42" bypass="0" record_version="1">BASE64</c:placement>`. Match the namespace URI, treat content as one text value, and reject child elements and duplicate attributes. Force the native outer format gate. EffectCraft's generic JSON-to-XML transport instead carries the unchanged JSON frame fields through its existing XML types. |
| Portable bundle sidecar | When the source format cannot carry records, such as a signed PDF, keep the original bytes and put frames, placement data and fallback assets in the bundle. The manifest binds the sidecar to the source digest and each placement to its native owner. |

A detached archive part is allowed when the native owner holds one required link to it.
Reject missing frame links, duplicate owners, or conflicting inline and detached payloads.
Fallback media uses the native asset table, with per-asset and archive limits. Native JSON
can reference an atomically managed native media bundle. It offers a pass-through or simple
inline fallback when the format has nowhere durable to keep bulk media.

Validate the bundle manifest, source digest, owner mappings and all declared asset links before applying sidecar
records. A mismatch is an explicit unresolved attachment. Retain both byte sets for repair. For a signed PDF the
bundle leaves the signed bytes intact. A plain PDF export uses the output rules in §6.

### Validation and limits

| Item | Limit |
|---|---|
| Frame payload | 8 MiB of decoded payload bytes per placement, including encoded subfields |
| Opaque state | 1 MiB decoded per placement |
| Placement data blob | At most 16 MiB decoded per placement, with its own type and version. Charge applicable smaller transaction and invocation limits on writes. |
| Known parameter IDs, active plus retired | 512 |
| Tracks and keys | One track per parameter, 4,096 keys per track, 65,536 keys per placement |
| Typed refs and extensions | 512 refs, 64 extension entries per placement |
| Extension bytes | 256 KiB decoded per entry |
| Text and icon | Display name 256 UTF-8 bytes, value text 64 KiB, icon at most 64 × 64 × 4 bytes |
| Inline fallback text | 64 KiB UTF-8 |
| Aggregate placement records | 16,384 frames and 64 MiB of decoded frame payloads and placement data blobs across reachable documents in a single artifact |
| Payload nesting | 32 containers |

Stream count and length checks before reserving capacity. Apply aggregate limits during
base64 expansion, archive decode, embedded project traversal and recovery replay. Require the declared type,
version, exact asset digest and byte limit before materializing placement data. Enforce
the app's stricter container limits as well. Version 1 opaque state and extensions contain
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
| Retype or change units | Keep old type and authored bytes | Require a new ID and explicit conversion of base, keys, tangent offsets and link contracts. Block if any value or live link cannot migrate. |
| Change soft slider range or visibility | Keep saved values | Keep saved values. Display overflow and hidden lanes honestly. |
| Narrow hard range or remove enum option | Keep old domain and tokens | Require a lossless mapping or report each destructive conversion and require explicit acceptance. Never silently clamp or choose a new option. |
| Change default | Keep the stored value | Retain existing saved value. Use new default for a new placement, a new parameter or explicit Reset. |
| Unknown or unrecognized field | Preserve lane or raw record. Block evaluation if semantics are critical. | Preserve unknowns and halt the conversion if their meaning is needed. |

The host performs structural mappings in the private upgrade draft. The entry's pure
migration receives copied state plus declared parameter data when a conversion needs it.
A migration cannot edit the app, recover a grant or change the version selected by the user.

```rust
pub struct SavedState {
    values: BTreeMap<ParamId, SavedParam>,
    retired: BTreeMap<ParamId, SavedParam>,
    opaque: StateBytes,
}

pub trait MigrateState {
    fn migrate(old_state: SavedState, old_version: NonZeroU32)
        -> Result<SavedState, MigrationError>;
}
```

The target manifest declares accepted source kind and entry state versions, any accepted
source package releases needed to disambiguate semantics, and the target state version.
Run one bounded call in a fresh wasmi instance using the deterministic replay profile.
The call uses the entry's recorded Wasm migration implementation, even for entries whose
ordinary computation uses a helper. It receives no host calls, clocks, randomness or live
resources. Reuse engine metering and add caps of 64 MiB instance memory, 10 million fuel and
one second to stop a hung worker. The deadline is an operational failure. Invalid output,
traps, budget refusal, revoked approval and cancellation leave the source bytes intact.
The host handles mappings of all references and validates all values and animation in the
target schema. The entry cannot expand the ref table, change placement identity or mark
a fallback final. An identity migration for an unchanged schema can be declared as data.

Placement data has its own declared type, accepted source versions and pure migration. The target manifest declares
these independently of the entry state versions. Run this migration only as part of an explicit upgrade, with the
same isolation and validation as state migration. The host stages the replacement blob and updates its reference
with the new pin in the same undo step. A rejected, unavailable or oversized conversion leaves the original intact.

The migration harness in `craft-plugin-test` runs the packaged target with a clean fake
host for each saved fixture. `craft-ext test` and `craft-ext validate` share it.
Keep fixtures for every declared legacy state version and a broken control.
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
| `cad.feature` | Saved last-good exact geometry with named topology and downstream references intact. Mark it stale when inputs differ. A display mesh is preview only. Stop a rebuild that requires the unresolved feature. | Rendition or block for affected geometry. Exact CAD export requires matching exact geometry and topology or a valid native Bake. |
| `material.node` | Saved per-port maps or typed missing-port values | Rendition or block for reachable ports |
| `paint.brush` | Committed strokes or pixels remain. Live stroke uses its saved output or a marked gap. | Proceed for committed paint. Rendition or block for live strokes. |
| `motion.modifier` | Saved property samples or unmodified native properties | Rendition or block |
| `expr.function` | Saved samples or a property evaluation error with its base value for editing | Rendition or block |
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
| `ui.decorations` | Native item marks remain. Discard the unavailable provider's transient badges. | Proceed |
| `command` | Accepted edits remain. Unavailable command or recipe step is identified. | Proceed after completed edits. Block a requested recipe that needs the command. |
| `ui.panel` | Preserve layout and show placeholder or the built-in body | Proceed |
| `ui.inspector` | Native fields and generic parameter editor | Proceed |
| `ui.param` | Generic editor or read-only typed value | Proceed |
| `ui.page` | Native page or unavailable entry row | Proceed. A chosen missing exporter keeps its own block. |
| `ui.status` | Host status stays visible | Proceed |
| `ui.overlay` | Native adornments. Discard transient guest overlay. | Proceed |
| `ui.lane` | Native lane or an inert row at the saved location | Proceed for UI. A dependency in the lane uses its own kind policy. |
| `tool.pointer` | Cancel the gesture. Keep prior committed edits. | Proceed |
| `job` | Stop pending work. Keep committed results. | Proceed for committed data. Block a requested unavailable job. |
| `hook.event` | Recorded edits stay. Report unavailable subscription when configured. | Proceed. Report any configured delivery notification that did not run. |
| `hook.timer` | Stop ticks. Keep committed changes. | Proceed |
| `hook.check` | Show the configured check and its status. No check on open. | Warn for an advisory delivery check. Block if the delivery policy requires a result. |
| `element.object` | Saved display list and bounds, or a locked-content marker. Anchored objects retain measured size, baseline and accessible text. | Rendition or block. Require native geometry or Bake for targets that cannot carry the list. |
| `element.field` | Saved styled text or an explicit unresolved field marker. Inline layout uses saved size, baseline and accessible text. | Warn with saved text for static output. Block required live fields or missing saved text. |
| `element.widget` | Saved host-rendered tree as a display list, with interactions absent | Rendition or block |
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
| `asset.shader` | Uses its derived raster kind and that kind's fallback | Derived raster kind's rule |
| `asset.dictionary` | Built-in proofing and any saved native terms | Proceed. Warn for an explicitly requested check that is unavailable. |
| `asset.snippet` | Inserted native content remains | Proceed |
| `asset.macro` | Recorded steps remain inert. Identify unavailable steps. | Proceed after prior completed edits. Block requested execution with unresolved steps. |
| `asset.model` | Materialized media remains. Unavailable model is shown at its consumer. | Proceed for committed results. Block a required evaluation without the model. |
| `asset.locale` | Built-in strings and saved names | Proceed. Authored locale and document text stay as saved. |

Commands, tools, jobs, hooks and views normally leave native edits, local settings or
workspace pointers. Those records do not create a live content dependency. A chosen output
profile or required check can reference an exact entry. Its inability to run is evaluated
at that operation. Applied asset data becomes native content wherever the app can embed it.
Asset provenance does not become a live pin unless the document needs the entry for a result.

### Renditions and hard cases

A rendition is a saved copy of content, captured by an authorized host action in the app.
It records the dependency fingerprint at capture. Hash the canonical effective placement
inputs, excluding display data, fallback and retired lanes. Include the placement data type, version and digest when
used, plus resolved upstream identities, media digests, transforms, selected outputs, seed and time mapping.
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
  rate, source range, alignment and tail. On failure silence only affected outputs.
  Remove held notes for that path without cutting unrelated voices. Host bypass of an
  audio effect is an intentional dry route, distinct from missing-entry silence.
- Material graph nodes retain stable port IDs, wire order and schemas as host data.
  A missing node can use saved channel-typed maps for exact coverage. Uncovered
  ports propagate a missing dependency. A neutral editor swatch for one port cannot
  satisfy a different output or make the graph successful for delivery.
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
supplies no demand and grants no authority to enable an entry. Save serializes the committed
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
extensions, placement data and fallback in every availability state. Explicit placement edits can change
the bypass, position or other host-owned facts. No runtime failure, stale test or local
permission result becomes authored document state.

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
cannot waive a Block. The output receipt lists stable placement IDs, display names,
scoped diagnostics and the result delivered. Drafts have a visible marker.
An app can open a report at an affected placement from the result.

Admission and publication both check the relevant document and authority snapshot.
Mid-job failure is an output failure, even if the renderer returns pixels with pass-through.
Stage each target privately while checking completion, lengths and native sink errors.
For compound output use a native atomic directory publish where supported. Otherwise stage
the whole result and publish the approved file manifest under the app's existing sink policy.
A dependency block or cancellation before publication publishes none. A filesystem failure
after a multi-file commit begins reports exact committed, failed and unknown destinations.
Retain prior files when the corresponding replacement fails.

| Output route | Intent and policy |
|---|---|
| Normal render, export, publish, print, device delivery and batch | Delivery. Apply §4 to reachable live work and selected checks. Every file or device job needs an admitted plan before irreversible output. |
| Direct still, snapshot file, layer art, viewport render or screenshot saved as the user's output | Delivery. A visible preview buffer is insufficient as an admission receipt. |
| Proxies, internal thumbnails, timeline preview and draft buffers | Draft. Continue with labeled fallback. Key by degradation, quality and coverage. Save in the preview partition only. |
| Ordinary source proxy or original media copy | Proceed with verified source identity if it does not evaluate a placement. A generated proxy has Draft intent. |
| Clipboard and drag | Native fragment uses NativeCopy. Foreign pixels, paths or text use Delivery when the user requests them. If the optional foreign form is blocked, publish only the offered native flavor and report the omitted form. |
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
clock, seed, semantic profile and qualified host operations. Use fresh wasmi state and a
pinned numeric and metering profile for strict replay. GPU and native media paths require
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
Port the loader, bounded reads and immutable bundled library behavior from
`ext-store/src/presets.rs`. A package preset is the same bytes under
`presets/<id>.craftpreset`. Author and personal presets enter the same validator.

The file is canonical JSON using §2 with a fixed `format` of `craft.preset`,
`version` 1, `name`, `pin`, `entry_state_version`, `semantic_profile`,
`params`, and optional `opaque_state` represented by null when omitted.
It uses the placement state validation limits. Parameters may omit their entire lane.
Automation is opt-in when capturing and uses the placement clock contract rebased to
a zero origin. The destination selects the anchor time. Only portable values and
declared portable private bytes belong in the preset. References become named empty
slots in a `refs` map keyed by RefId. Each slot gives its required contract and display
label. A user preset cannot read local media merely because it contains an asset name.

**Merge** changes included lanes and keeps other saved values. **Replace** applies included
lanes and initializes missing lanes from the target manifest. Included automation replaces
that lane's keys, and a null animation clears it under Replace. Under Merge, a null
animation applies the base value and keeps the destination track. Show these consequences
before applying. An omitted opaque state keeps destination bytes under Merge and resets
to the target default under Replace. A supplied opaque state replaces it as one unit.
Validate all slots and keys, then apply as one edit. An unavailable preset can be imported
into the personal library as bounded data, inspected, renamed and exported again.

The exact target is the default. Applying to another digest runs the approved migration
on a scratch preset with presence tracked for each lane. A migration that needs a missing
old lane must either get it from the verified old default or refuse. Preview any new defaults
and resolved slots. Match package, entry, kind and supported profile across apps. Sharing a
kind alone does not make two effects' parameter IDs equivalent. Same-entry cross-app preset
application uses the same stored values and an explicit native clock/unit mapping.
A cross-entry mapping is an explicit Replace operation using a kind-defined contract.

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

Apply 128 UTF-8 bytes per key, 64 KiB per value, 128 keys per namespace and owner,
8 MiB combined per package ID in one document, and 32 MiB total decoded bag bytes
per artifact. Limit the artifact to 65,536 key/value pairs. Charge counts and bytes
during decode, copy, history import and draft commit. Quota failure rejects the edit.
Replace the archive's handwritten base64 path, which decodes map entries without quotas.
Carry the tests for ordering, isolation and round-trip forward.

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

## 11. Copy, drag and transfer

Use one versioned Craft fragment for clipboard and drag between capable hosts. The fragment
contains the selected native projection, placement frames in slot order, owned bags,
transitively included assets and reference information. It can carry both live data and a
native appearance where supported. It carries saved pins and no store or permission state.

1. **Capture.** Clone immutable content from the authorized source snapshot. Include embedded
   dependencies, fallback media, time and units. For references outside the selection,
   include explicit typed unbound slots or offer to copy the dependencies. The user can pick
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

Own clipboard commands use user intent and native app policy. Plugin-initiated clipboard
activity goes through `clipboard`. A plugin-mediated transfer between apps additionally
requires `transfer` for that transfer. The receiver resolves its own grants for execution,
document scope, and external files. Embedded data is a document resource, and supplies
no new access right. A plain text, image or foreign rich-format paste yields native content
under the chosen fallback policy. The host reports when the destination drops live fields,
keyframes or editable geometry.

## 12. Caches and saved state

A cache can be discarded before every open. Saved placement bytes, assets, data bags and
frozen content must still suffice to read and save the work. Compile and plan caches,
tile and audio-block caches, and simulation checkpoints are evictable. A processor that needs
history declares its initial state, checkpoint semantics and replay path. An evicted or
unusable checkpoint triggers replay from a valid earlier point or initial state. Persistent
authored initial state belongs in the placement.

Keep the kit's compiled-module cache design, with engine version, ABI, target, compiler
flags and package digest in its identity. Use the app's render caches for derived media.
Key by the exact pin, semantic profile, host kernel revision, canonical effective parameters, placement data identity
when used, resolved input and asset identities, mask and auxiliary inputs, time mapping and history,
seed, region, extent, scale, color, quality and backend precision. Include status and
fallback provenance for a degraded preview. Distinct placements with identical effective
inputs can share a content result only if the kind admits reuse and current scope is valid.

The cache belongs to the host. Current authorization is checked on use and publication,
as specified in the [permissions chapter](permissions.md#6-files-and-private-data).
Keep bounded evictable caches in the authorized profile partition. Verify integrity on read.
No document depends on a local cache key surviving. To promote derived bytes to a fallback,
validate them and commit a native asset with coverage and fingerprint in one transaction.

## 13. Autosave, recovery, collaboration and web

- **Autosave.** Copy the last committed native revision, including opaque records and native
  asset IDs. Take no guest snapshot during save. A plugin edit that updates saved state
  stages bytes as part of its host transaction, away from audio and render deadlines.
  Keep the prior recovery generation until the new artifact and its dependencies validate.
  Report quota or write failure. The originating document remains dirty where appropriate.
- **Recovery.** Inspect the header and show dependencies without starting providers.
  Restore a new copy by default, retaining pins, labels, keys and fallbacks. Verify the
  versions of the base, each replayed record, and the revision selected for restore. Avoid
  stale media joins when recovery mixes snapshots. Pending Jobs are cancelled. An explicit
  Restart Job follows fresh admission and a current target. Package crash markers stay local.
- **Collaboration.** Replicate validated native operations, including placement bytes,
  base values, keys, bags and assets. A peer without the entry can apply the same changes
  and show the fallback. Merge values and keys by stable parameter id and key id using the app's ordering rules.
  For concurrent opaque state replacements the app picks one writer using its native ordering. Keep the winning blob
  whole. Apply the same whole-value rule to placement data. A pin change is revision-checked atomic data.
  If one peer upgrades while another edits the old state, retain both candidate edits in a
  conflict the user can resolve. Peers never run a migration or hook by replaying an edit.
  Keep locally captured display previews private until a saved rendition is committed.
- **Web.** Use the same canonical files in browser downloads and import. Store committed
  snapshot bytes and media through the existing web document storage layer, with an atomic
  manifest commit last when media lives separately. Validate the manifest's closure on
  restore. Keep a previous complete revision and expose local download when browser storage
  fails. Browser eviction remains possible. Local browser approval stays separate from
  document sync. Browser worker and cache loss leaves the file readable. Runtime profiles
  unavailable on web use the ordinary missing-placement display.
- **Multi-file projects under sync.** Stage a complete candidate generation and record its base revision, exact file
  identities and digests in the recovery journal. Guard the manifest switch with the backend's compare-and-publish
  primitive. The guard covers base member changes even when the manifest did not change. Verify the base and
  candidate closure at handoff. Retain the prior complete snapshot and reconcile an
  interrupted commit against the journal before replay. If a sync client changed members or the base, report
  `Conflict` and preserve both recoverable versions. A backend without the required guard refuses in-place commit
  and can offer Save a Copy. Recovery never combines files from different generations.

## 14. Per-app format work

The first writer of a native Craft plugin record must require a feature-aware reader.
Use the next format version at the consuming pin, and reserve it with the format owner
before implementation. The numbers here describe the December snapshots. Plugin-free
old inputs upgrade through their native migration path. Validate the actual serialized
file and every alternate reader. A version bump that an old reader ignores is insufficient.

Preserving unknown records comes before every adapter level, including L0. A reader for a supported native envelope
must round-trip opaque records before its app offers any plugin level. The offer remains the source of truth.

| App and current format | Placement location and change | Unknown data today | Old-reader behavior with new native file |
|---|---|---|---|
| EffectCraft · `.ecproj`, `craft-ecproj-format` schema 2 | Schema 3. New tagged effect group in `PropGroup` using its durable UID. Root and node bags. Header check before repair. Carry through XML, collect, templates and workers. | Typed `Project` and property groups drop extra keys. Some unknown variant tags refuse decode. | Schema gate or unknown tag refuses edit. Check ordinary, compact and XML reads. |
| FilmCraft · `.fcproj`, `craft-fcproj-format` schema 22 | Schema 23. New tagged effect variant and project-allocated placement ID in the clip/track/sequence effect list. Include transition and source graphic slots as enabled. Folder manifest layout 3 for plugin-capable history. | Typed flat reader loses extras. Folder overlay can preserve some keyed objects while replacing anonymous arrays and typing historical items. | Flat reader refuses newer schema. Older folder tooling refuses layout 3, including checkpoints and historical restore. |
| PhotoCraft · `.pcraft`, `craft-pcraft-format` manifest 1 | Manifest 2. Put the tagged record in the smart filter or live layer entry. Keep media in the existing bundle and carry records in layer, smart-content and document clones. | Typed app manifest conversions risk nested extra-field loss. | Unsupported newer manifest. A supported native rendition can still be offered by an inspection reader. |
| VectorCraft · `.vectorcraft`, `craft-vectorcraft-format` envelope 5 and body 3 | Envelope 6, body 4. Tag the live appearance entry on its `NodeId`; Element nodes retain native geometry bounds and fallback assets. | Top-level extra and foreign maps survive. Nested typed preservation is unproved. | Envelope refusal or rendition inspection. Test the placed-document parser separately. |
| FigCraft · `craft-figcraft-format` flat/archive version 1 | Version 2. Native node extension or widget tag keyed by `NodeId`. Include frames in every archive version, branch and collab diff. Leave foreign `plugin_data` inert. | Typed nodes and reconstructed history risk losing extras. Free-form node plugin data is modeled today. | Refuse edit before document decode. Archive previews may show an inert rendition. Check history independently. |
| AniCraft · `.anicraft`, shared base 3, app writes up to 6 | Version 7 when needed. Store live filter, ease or Element record on the owning layer, symbol or element. Extend representable-version selection and recovery copies. | Typed JSON risks dropping keys. App rejects explicitly newer versions. | Version 7 refuses edit in older app readers. Test stage and cut recovery. |
| LightCraft · catalog journal and snapshot v17 | Version 18. Persist record in the photo's develop recipe/version or catalog node. Extend typed Op and snapshot. Under the catalog lock checkpoint the new-format snapshot before accepting plugin operations. | Typed op replay and compaction risk key loss. Newer catalog header is already a refusal boundary. | Snapshot version guard refuses old writers before log recovery. Preserve the pre-upgrade backup. |
| MaterialCraft · `.mcraft`, SBS XML default grammar `1.1.0.202401` | New native archive layout 2. Put required root `package.craft.xml` and native layout metadata in the archive. Carry placements on graph nodes in the Craft XML namespace. Keep graph IDs in the native package and assets under its resource table. | Typed SBS parse and emit. General unknown XML preservation is unproved. | Old archive reader expects exactly one root `.sbs` and refuses this layout. Keep loose SBS as interchange with explicit conversion rules. |
| TextureCraft · `.tcraft` project 4, `TCTX` tiles 1 | Project 5. Put records on ordered filters and generators of stable layer IDs and texture sets in `project.json`. Keep binary tiles untouched by the record codec. | Typed project layer conversion risks extra-key loss. Shared neutral `craft-tcraft` JSON can retain opaque nested values. | Project version gate refuses newer data before layer decode, including threaded and recovery reads. |
| SoundCraft · `.scraft`, `craft-scraft-format` session up to 3 | Session 4. Tagged native placement at insert, instrument or applicable clip processor. Durable ID instead of slot ordinal for automation. Keep freeze audio as native media. | Typed session risks extra loss. Modeled insert already carries raw state and named processor data. | Refuse newer session before typed write, in both linked and bundled reads. |
| DesignCraft · `.designcraft`, `craft-designcraft-format` version 5 | Version 6. Item effect stack and story-owned inline anchor for field/object. Persist asset refs before compaction and use the same path in book, snippet and recovery writes. | Typed writer and compaction risk losing nested extras. | Newer document refusal or qualified read-only preview. Check book chapter and snippet readers. |
| WordCraft · `.wcraft.json`, typed `wordcraft-engine` JSON with no verified version field | Add `.wcraft` ZIP family version 1 with a required manifest and `document.json`. Use stable inline anchors and tracked block IDs. Keep plugin-free JSON readable. DOCX, flat Word XML and ODT remain conversions with explicit fallback or refusal for live semantics. | Typed native JSON can discard keys. Retained DOCX paragraph XML depends on unchanged fingerprints and is omitted in native JSON. | An old JSON decoder defaults fields and could open an empty document from an unfamiliar object. The new ZIP has no Word package parts and old readers must refuse it. |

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

1. Add the bounded opaque frame codec to `craft-format` with JSON, binary and XML carrier
   support. Expose sequential read, validated construction and byte-for-byte forwarding.
   Extend the existing `Family` version and `newer` handling. Share a reusable frame
   field/variant for typed native format crates so ignoring it takes an explicit decision.
2. Reuse `document-bundle` and per-format containers for asset membership, verified
   lengths, unique names, aggregate limits and lazy read. Pin referenced fallback media
   through compaction, copy, checkpoint and recovery. Keep placement data assets under the same rules. Drop a
   placement's assets only after no saved state or retained history references them. When an opaque record's
   dependency closure is unknown, keep its carrier's potential dependencies. A forced write must report any
   missing live asset with the owning placement.
3. Extend `craft-doc` for inert frame inventory and safe rendition inspection. A preview
   may expose present metadata under budget. Index and browse with zero dependence on a
   local plugin store. A summary or manifest index derives from frames. It cannot override
   a pin or supply an alternate payload.
4. Share version gate and fallible write fixtures. Every app crate supplies the native
   attachment points and migrates its own base grammar. Test the old binary or exact reader
   against every new carrier. Any old reader that would decode and rewrite with loss blocks
   release of live writes for that carrier. A present-day reader must handle both a
   recognized inactive record and an opaque future record under a supported outer grammar.
5. Use `craft-atomic` and native revision commits so a rejected decode, write or post-write
   check leaves the last valid artifact in place. Retain the pre-upgrade file on the first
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
or compatibility runtime runs to inspect, save or repair the document.

| Legacy data | Open and re-save |
|---|---|
| Archived API 3 EffectCraft | Keep effect group, animated properties, display data, references and opaque node/project data. Preserve `plugins`, `plugin_refs`, `plugin_files` and the original identifiers as legacy records. Treat file paths as inert historical text. |
| Older upstream effects, smart filters, widget or script bindings | Preserve tagged/native data the format actually saved. Unresolved effect IDs get an inert marker with any saved properties. Keep native edits made previously. Retain foreign data in its original owner or a bounded legacy frame. |
| SoundCraft foreign inserts and instruments | Preserve insert ID, sample reference, raw state, preset, bypass and automation. Mark unavailable. Honor native freeze media and use §4 silence for an unresolved live audio dependency. |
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
Carry these relations into `craft-plugin-test` and adapter conformance.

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
- Copy, paste, split or import twice → fresh owned IDs, unchanged pin and bag bytes, correct typed references.
- Copy with unresolved external reference → unbound input with the correct contract and no inherited authority.
- Unknown bounded record beside a known edit → original unknown payload bytes survive in the same native owner.
- Invalid length, duplicate identity or unsupported outer format → refusal before repaired or truncated content can
  overwrite the source.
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
- Concurrent edits to distinct parameter ids and the same opaque state → both values survive and one whole writer wins.
- Signed PDF carried in a portable bundle → unchanged PDF bytes and signature, exact sidecar records and no guest calls.
- Sync changes a file during a multi-file save or restart → explicit conflict and a recoverable complete revision.
- Missing field or anchored object → layout and accessibility use saved measurements with zero guest calls.
- Missing plugin with placement data → type, version, digest and bytes survive save, copy and undo within the native
  limits.
- Draft proxy or mismatched pixel grid → no final rendition or full-resolution Bake.

## Spine change requests

None open. Spine §9 covers the four pins, the explicit upgrade and the native version guard. D24 settles inert open.
D25 settles record preservation and sidecars. D27 places unknown-record preservation ahead of every adapter level.

## Open

- Which native fallback representations and final coverage can each initial app certify
  with fixtures for HDR, routed audio and vector/print output?
- Which exact file, history and recovery routes do the older WordCraft and MaterialCraft
  readers refuse before write? Qualify the proposed new native carriers against those readers.
- Can WordCraft's existing content-control anchors survive tracked changes and clipboard
  moves, or do live fields need the new story and paragraph keys from the document API?
