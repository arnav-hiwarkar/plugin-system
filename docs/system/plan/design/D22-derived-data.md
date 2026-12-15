# D22 · Derived data that outlives a request

> **Integrator note (Fable, 15 December 2026).** Task D22, Opus 5.5 High, last written 06:59 UTC. Recorded as
> delivered, not reviewed. It proposes a third kind of published result, the derived record, and would replace the
> placement data in D19. That is a cross-contract change and is not adopted: Astra votes in task A6 and task R22
> reviews it against source. Its relink finding is marked by its author as an inference that was not traced. Public
> pages were read as search excerpts only.

**15 December 2026 · task D22 (domain architect, derived data) · draft, not reviewed.** Inputs: plugins-home
`7c1762d` (`docs/system/plan/design/{BRIEF,D03-fable,D03-astra,D03-merge,D04-contract,D13a-temporal,
D19-placement-record,QUEUE}.md`, `docs/system/{00-spine,persistence,sdk}.md`), the private unreviewed discovery
draft D16 (C08–C11, brief B1, section 3), and read-only source at EffectCraft `212e73e0a0af`, FilmCraft
`9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb` (all three checkouts clean at those pins). Public manuals read
15 December 2026 through search excerpts only. No code ran; nothing was built or measured. Labels: **Observed**
(source or manual), **Inferred**, **Proposed**. Nothing here earns delivery credit. EC, FC, PC = EffectCraft,
FilmCraft, PhotoCraft; paths are relative to each `plugins-<app>` repository at its pin.

## 0. Decision

1. **Yes: the contract must name a third result kind**, the *derived record*. It is typed data computed from
   stamped inputs, owned by a placement, a source item or the document, read by declared readers that may include
   other placements and native features, valid per key range, and installed outside authored undo.
2. It is **not a third request kind**. Requests stay render and change. A Job's commit gains a second publish
   target, "install a record revision", beside "one undo step". D04's seven states stay.
3. It **replaces** D19's `placement_data` and the stamp fields on `placement_blobs`. Placement data becomes the
   degenerate record (owner = one placement, reader = that placement). The author's concept count is unchanged;
   the saved shape changes, which is why it must land before the first escape from disposable storage.
4. Native consumers do **not** bind live in the first increments. They adopt values once (one undo step) and carry
   a host-readable **provenance mark**, which gives stale badges, preflight naming and a selective "Update from
   record" with no guest code.
5. D16's exit test is right about silence and wrong about uniform staleness. After a 12-frame trim a source-keyed
   solve is still a correct answer. §7 requires exact remap *or* a named stale state per consumer, and rejects
   both silent offsets and false stale marks.

## 1. What already exists, read fairly

**Observed in the design.** The packet covers more than D16 credits; D16 did not read `persistence.md`.

- `persistence.md` "Source stamps for analysis" stamps placement data and blobs with rendition fingerprint, source
  range and time map; defines `Stale(Relinked | UpstreamChanged | Retimed)`, a split/trim/slip/move/retime table and
  `.source_keyed()`; compares the stamp at Job commit (`Conflict` on change).
- `sdk.md` §5.14 exposes `cx.data::<T>()`, `cx.data_state()`, `g.blob(name, range)` and the edit table "Trim,
  slip, move: still `Fresh`". A checkpoint "commits the unit's transaction into the run's undo group, so one run
  is one undo step"; placement-data writes happen inside that transaction.
- D19 §2 carries `SavedPlacementData { data_type, version, asset, digest, source_stamp?, stale_reason? }` and
  `SavedPlacementBlob { digest, source_stamp?, stale_reason? }` inside `PlacementV1`: 16 MiB typed values,
  1 MiB pages, 4 GiB per blob, 1 GiB per package per document.

D16's claim that placement data is "keyed to no source identity" and not "invalidated when a trim changes its
input" is **false on paper**. Its other claim stands: placement data is per placement, readable only by that
placement's Processor and same-package sessions, owned by nothing but a placement, and invisible to natives.

**Observed in the editors.** All three already keep derived data outside the two request kinds.

- **FC Warp Stabilizer.** Analysis is 16 B/frame on the effect instance (`crates/project/src/effect.rs:146`). It
  is keyed by FNV `clip_key` over item id, duration, source in, speed, reverse and hold (`crates/render/src/
  vfx.rs:216`). On mismatch render silently returns unstabilised (`crates/render/src/vfx/temporal.rs:747`) and
  Effect Controls shows "needs analysis" (`crates/ui-egui/src/panels/effect_controls.rs:201`). It is installed
  **without a history entry**, and history snapshots are patched (`crates/engine/src/stabilizer.rs:637`, `:643`).
- **FC transcripts.** Words in media time, owned by the **project keyed by source media item**
  (`crates/project/src/lib.rs:114`). A run's commit drops items whose media or transcript revision moved
  (`crates/engine/src/transcript.rs:1069`, `:1197`), as one undo step "Transcribe". Partial redo by `splice`
  (`crates/project/src/transcript.rs:186`).
- **FC sequence transcript.** Never stored: projected through current track items every time
  (`crates/edit/src/transcript.rs:3`, `:68`). Ripple delete includes sync-locked caption tracks (`:376`).
- **FC export loudness.** Measured over the export range inside the export (`crates/export/src/job.rs:7`, `:588`).
  **FC transcript cache.** Local, keyed by content fingerprint, model and options (`engine/src/transcript_cache.rs:1`).
- **EC 3D Camera Tracker.** Tracks and solve as JSON in hidden effect params with `tracksKey` (frames, masks,
  effects above, precomp) and `solveKey` (shot type, method, **deleted points**), so a re-solve skips
  retracking (`crates/effects/src/camera_tracker.rs:3`). On input change they are **cleared** inside the next edit
  and re-queued (`crates/engine/src/analysis/camera_track.rs:160`). Fingerprint: `crates/engine/src/analysis/
  frames_key.rs:101`, versioned, omitting data that never changes pixels (`:1`).
- **EC created camera.** "3D Tracker Camera" with **per-frame keys at layer time**; the tracker stores its layer id;
  a repeat Create rewrites all its keys (`crates/engine/src/cmd/camera_cmds.rs:398`,
  `crates/engine/src/analysis/camera_track.rs:567`).
- **EC Roto Brush.** Strokes authored; mattes **derived** with per-frame chain keys in a process cache and optional
  disk store; Freeze stores mattes used "while their key still matches"; undo and reopen "never see stale mattes"
  (`crates/effects/src/roto.rs:3`, `:259`; `crates/engine/src/analysis/roto.rs:1`).
- **EC Warp Stabilizer** can apply one layer's analysis to a Target Layer (`crates/effects/src/warp_stab.rs:59`),
  cleared like the tracker (`crates/engine/src/analysis/warp.rs:104`).
- **PC.** Model selections are adopted as a selection, mask or layer (`crates/engine-core/src/cmd/
  smartselect_cmds.rs:1`). `SmartObject.cache` is a rendered surface with no provenance key
  (`crates/doc/src/lib.rs:636`, L-13).

**Inferred.**

- **I1.** Every native video analysis keys validity on a host-computed input fingerprint. EC's `frames_key` is the
  native precedent for a host-owned stamp.
- **I2.** Natives disagree on trim. FC's key includes duration and source in (`vfx.rs:222`); EC's signature
  includes in, out and start (`frames_key.rs:223`); `sdk.md` says `Fresh`. Adobe's help offers Warp Stabilizer
  re-analysis after In or Out points change. The reason is real: the stabiliser's framing scale is a worst case
  over every analysed frame (FC `crates/render/src/vfx/temporal.rs:664`, `:760`), so a shorter span gives a
  different correct answer for the kept frames. Tracks, a solve and words do not change. **The trim rule must be
  declared per data type, not global.**
- **I3.** Natives keep analysis outside undo where they can (FC stabiliser, EC roto), patching history to do it.
- **I4.** EC shows D16's "easy failure" natively: the solve is cleared on input change, the camera keeps its keys
  unmarked, and a second Create rewrites every key including hand edits.
- **I5.** FC's `clip_key` hashes `item.0`, and a relink keeps item ids (`crates/project/src/script.rs:474`). Not run:
  a same-length relink to different footage keeps a stabiliser analysis usable. A content digest prevents it.

## 2. Eight workflows, first action to the action after the demo

Sizes are arithmetic, unmeasured. "Existing" means the agreed packet without D22. Verdicts: **C** one adopted
change is honest; **R** render plus cache is honest; **P** placement data with small fixes is honest; **N** needs
the new kind.

**W1 · Point or planar track applied to another layer.** Next: retrack 80–120 after an occlusion; hand-adjust the
target. Producer: Job; 240 frames × 4 points × 24 B = 23 KB, planar 72 B/frame. Readers: the target's native
position or corner-pin keys; optionally a plugin on a third layer. Invalidated by relink, upstream change of the
tracked layer, retime. Partial: per frame. Stale: tracker badged; target "out of date with track". Export: warn on
outdated adopted keys, block live readers of stale data. Existing: a Job writes target keys (one change) and
placement data on the tracker. Breaks: the target cannot be badged; Apply again overwrites hand edits; a plugin on
another layer cannot read another placement's data. **C + provenance; N only for the cross-layer live read.**

**W2 · Camera solve creating camera, text and null.** Next: delete four points, re-solve, cancel halfway, undo,
trim the plate, send to a colleague. Producer: Job; tracks ~5,000 features × 40 frames × 8 B = 1.6 MB; solve
240 × 104 B = 25 KB; point cloud 120 KB. Readers: native camera keys, static text and null positions, a plugin
emitter reading the scene camera, export preflight. Invalidated: tracks by frames, masks, effects above, relink;
the solve additionally by deleted points, shot type, method. Partial: re-solve without retracking (EC `solveKey`).
Stale: tracker, camera (via provenance), emitter (inherits the camera's state). Existing: a one-change Job leaves
camera keys offset after trim-and-slide with no mark anywhere; a re-solve duplicates the camera or overwrites hand
edits (I4); placement data has no native reader. **N.**

**W3 · Roto propagated 0–99 from base frame 50.** Next: correct frame 70, re-propagate, freeze. Producer: a tool
writes strokes; mattes RLE ~50–500 KB/frame, raw UHD 8.3 MB/frame. Reader: the roto placement; downstream layers
read its rendered output, not the data. Invalidated by frames, masks, effects above, strokes, model. Partial:
**chain** outward from anchors, so a stroke at 70 invalidates 70–99 only. Stale: 70–99 computing or stale, 0–69
valid. Export: blocked while any frame in range is stale unless a frozen copy matches. Existing: a placement blob,
replaced whole; validity all-or-nothing; without the guest the host cannot tell which frames a correction
invalidated. **P + chain dependence and ranged validity.**

**W4 · Stabilise, then trim 12 frames.** Next: export. Producer: Job; 16 B/frame. Reader: the stabiliser only.
Invalidated by frames, upstream and **range shrink**. Partial: none. Stale: "range changed, re-analyse"; preview
may use old data marked. Existing: placement data works, but `sdk.md` says trim stays `Fresh`, against both natives
and the reference manual. **P + per-type shrink rule.**

**W5 · Optical-flow retime of 10 s UHD.** Next: scrub, change the speed curve. Producer: render pre-pass;
2 directions × 2 × f32 × 8.29 Mpx = 133 MB/frame, 31.9 GB for 240 frames. Readers: the retime placement; another
placement on the same source may share by content key. Partial: per frame pair. Stale: draft or computing, never a
fresh-looking frame. Existing: render request plus content-keyed cache; D04 §3 admits global work only as an exact
multi-pass plan. Too large to save. **R.**

**W6 · Particle or fluid simulation shared by two emitters, then bake.** Next: change emitter B at frame 120,
scrub to 150. Producer: Job or render with feedback; 1 M particles × 32 B = 32 MB/frame; 256³ fluid × 16 B =
268 MB/frame. Readers: two emitter placements, preview, export. Partial: **causal**, from the earliest changed
time. Stale: frames ≥ 120 computing; no free scrub past the valid frontier. Export: needs the full valid range or a
bake. Existing: `feedback@1` checkpoints are **per placement** (spine); one solver read by two placements has no
owner. **N (document owner); bake C.**

**W7 · Transcribe, make captions, ripple-delete fillers.** Next: ripple again, export burned-in captions. Producer:
Job; a few MiB per 10 h (FC comment). Readers: text panel, search, text-based edits, caption adoption, a plugin
kinetic-type effect. Invalidated by relink, model or options. Partial: splice a media range. Stale: captions "out
of date with transcript" when adopted blocks differ from the projection. Export: burned captions warn and name;
sidecars regenerate from the projection. Existing: placement data cannot be owned by a source item, though FC's own
transcripts are; a plugin transcriber cannot write `Project.transcripts`. **N.**

**W8 · Loudness or scene analysis consumed by an export check.** (a) Loudness-normalised export: measured inside the
export, as FC does: **R**. (b) Scene cuts and a loudness series of a source (10 values/s × 4 B = 144 KB/h) read by
export preflight. Invalidated by relink and upstream change; stale makes the check report "analysis stale", never
"pass". A native reader of plugin-made data has no route today: **N**. Cuts adopted as markers: **C**.

**Tally.** Needs the new kind: W2, W6, W7, W8b, W1's cross-layer reader. The common cause is not "outlives a
request" (placement data already does) but **an owner or reader other than one placement**.

## 3. Exactly where the existing design fails

- **F1, no foreign reader** (SDK operation). W2: the emitter asks for the solve; `cx.data::<T>()` is own-only.
- **F2, no owner but a placement** (SDK operation, host change). W7: `tx.set_placement_data` needs a placement.
- **F3, natives cannot see staleness** (host change). W2: after trim-and-slide the camera's keys are plain keys.
- **F4, global trim rule** (SDK operation). W4: trim → `Fresh` per `sdk.md` §5.14.
- **F5, whole-value validity** (SDK operation). W3: without the guest the host says all stale or all fresh.
- **F6, analysis inside the undo group** (`sdk.md` §5.14). W2: undoing a deletion and the re-solve are two steps.
- **F7, stale bit inside the authored payload** (saved shape). A non-authored change rewrites `PlacementV1`.
- **F8, footage identity** (host change, A2-O2 and D13e). FC keys by item id (I5).

F1, F2, F3 and F7 are saved-shape questions. F4–F6 are rules that can be added later but cost less now.

## 4. Proposed design: the derived record

### 4.1 Types (notation as D19 §2: V = NonZeroU32, Id = NonZeroU64, Hash = SHA-256, ? = nullable)

```text
RecordId = Id                       // document scope; allocator high-water beside placement ids
DerivedRecord {
  id: RecordId, owner: RecordOwner, producer: EntryPin?,       // null for a host-native producer
  record_type: RecordType, dependence: Dependence, key_clock: KeyClock, tier: Tier,
  stamp: RecordStamp, head: RecordHead?, chunks: Vec<RecordChunk>,
  retained: Vec<RetainedRevision>, display: MissingDisplay, extensions: Map<ExtensionId,RecordBytes>
}
RecordOwner = Placement(PlacementId) | Source(NativeSourceKey) | Document
RecordType  { name: KindName, version: V, schema: Private | Published(SchemaId) }
KeyClock    = Source(PortId) | Placement | Still
Dependence  = Pointwise { reach: u16 } | Chain { anchors: ParamId } | Causal
            | WholeSpan { shrink: ShrinkRule }
ShrinkRule  = KeepSuperset | Stale
Tier        = Saved | Rebuildable                   // Rebuildable chunks never enter the document
RecordStamp { inputs: Map<PortId, SourceStampInput>,  // D19 SourceStampInput, unchanged
              authored: Hash,   // declared authored inputs of the producer placement
              settings: Hash,   // declared result-affecting params
              upstream: Hash,   // host fingerprint of upstream stages (EC frames_key precedent)
              producer: Hash }  // package digest, entry, record type version
RecordHead  { digest: Hash, asset: StoredAssetKey, len: u32 }          // typed value, at most 1 MiB
RecordChunk { range: KeyRange, fingerprint: Hash, blob: Hash, validity: Validity }  // blob: D19 manifest
KeyRange    { start: RationalTime, end: RationalTime }                 // half-open on key_clock
Validity    = Valid | Stale(StaleReason) | Missing
StaleReason = Relinked | UpstreamChanged | Retimed | RangeChanged | InputsEdited | ProducerChanged
RetainedRevision { fingerprint: Hash, head: RecordHead?, chunks: Vec<RecordChunk> }
SavedRef   += Record { id: RecordId, contract: RecordType, channel: Name? }  // consumer side
Provenance  { record: RecordId, revision: Hash, time_map: Hash,             // on an adopted native object
              wrote: Map<NativePropPath, Hash> }                            // digest of each value written
```

Runtime-only, never saved: `Computing { from }` and `Partial`. The host derives both.

### 4.2 Identity, owner, lifetime

**Proposed.** One owner per record. Deleting the owner deletes the record, unless a reader holds a
`SavedRef::Record`; then the host asks once (re-own as `Document`, or make readers `Unbound`), as one undo step.
`Placement` serves trackers, roto, stabilisers and single-emitter simulations. `Source` serves transcripts, scene
cuts, source loudness and a solve promoted to its clip: FC's `Project.transcripts`, generalised. `Document` serves
a shared solver and is created only by explicit artist action.

Authored inputs stay in the producer placement (params, keyed strokes, deleted point ids in opaque state) as
ordinary undoable edits. **A record is never authored**; its bytes are a function of its stamp.

### 4.3 Where the bytes live, with limits

- **Record table** (ids, owners, types, stamps, chunk index): EC `Project.records` beside schema 3 (D19 H1); FC
  `Project.records` beside schema 23 and folder layout 3 (D19 H2); PC `Document.records` in manifest 2 (D19 H3).
  Limits: 16,384 records, 64 MiB decoded table, depth 32.
- **Head**: a native asset, inline in flat files; at most 1 MiB.
- **`Saved` chunks**: D19 managed pages of 1 MiB, 4 GiB per record, counted in `data.document` (1 GiB per package
  per document). Flat EC and FC files carry them only while self-contained (D19 §4); FC folder objects must be in
  the integrity and retention walk; PC uses its ZIP and directory store.
- **`Rebuildable` chunks**: local cache only, keyed by chunk fingerprint, evictable. EC beside the roto `SegStore`
  (`crates/effects/src/roto.rs:259`); FC beside the transcript cache; PC none initially.

From §2: W1, W2, W4, W7, W8b are `Saved` (KB to MB). W5 and W6 caches are `Rebuildable` only (tens of GB). A W6
bake is a `Saved` record under 4 GiB (particles, coarse grids) or native media adopted as a change. W3 mattes are
`Rebuildable`; Freeze copies current chunks into `Saved`.

### 4.4 Staleness: what is stamped and how edits are detected

**Proposed.** The host computes each chunk's expected fingerprint from host data only: current stamp inputs
(rendition digest from D13e decoded identity, source range, time map), `authored`, `settings`, `upstream`,
`producer`, and neighbour chunks under the dependence rule. Saved equals expected → `Valid`. No guest call is
needed, so reopening without the package yields the same states.

- **Move, split:** `Valid`; source-keyed lookups remap through the current map.
- **Trim or slip inside the analysed range:** `Valid`, uncovered keys `Missing`; but `WholeSpan { Stale }` →
  `Stale(RangeChanged)`. **Beyond it:** new keys `Missing` and computed alone (`Causal`: from the first new key);
  `WholeSpan` → `Stale(RangeChanged)`.
- **Retime:** source-keyed `Valid`; placement-keyed and `Causal` → `Stale(Retimed)`.
- **Relink or content change of a stamped input:** all chunks `Stale(Relinked)`. **Producer upgrade:** all
  `Stale(ProducerChanged)`.
- **Upstream change** (`UpstreamChanged`) or **authored input edit** (`InputsEdited`): `Pointwise` chunks whose
  reach covers the changed keys; `Chain` from the changed key outward to the next anchor; `Causal` from the
  earliest changed key; `WholeSpan` all.

`Chain { anchors }`: chunk k depends on input k, on authored anchors at k, and on the neighbour chunk nearer the
nearest anchor. `Causal` is a chain anchored at span start, forward only. Both are host-computable from key times.

### 4.5 Partial validity and incremental update

A producer Job reads `cx.record_plan(&rec)`, the host-computed invalid ranges, and writes chunks for those ranges
only, into a **record draft** that installs at checkpoint under the existing stamp compare: if the stamp of any
input the staged chunks used has changed, `Conflict` and the draft is dropped. Committed chunks stay. Cancel drops
the open draft; the previous revision stays current.

### 4.6 Readers and permissions

- **Owner placement's Processor and its package's sessions:** always, under `common::OwnData` (existing).
- **Another placement of the same package digest:** via `SavedRef::Record` with matching `RecordType`, under
  `common::OwnData` extended to same-package records.
- **A placement of another package:** only for `Published(schema)` types with a host-registered schema, and only
  with a new per-entry grant `records.read:<schema>` shown on the consent sheet.
- **A native feature:** `Published` types whose schema the editor implements. No guest code runs.
- **A `Private` type of another package:** never; `Denied` at `plan`.

Initial host-registered schemas: `craft.track2d@1`, `craft.planar@1`, `craft.camera_solve@1`,
`craft.transcript@1` (FC's `Transcript` shape), `craft.loudness@1`, `craft.cuts@1`. The kit holds each decoder and
validates guest-written bytes before any native read; FC already treats a saved analysis as untrusted
(`crates/render/src/vfx/temporal.rs:404`).

### 4.7 Native consumers: adopt once, keep provenance

**Proposed for the first increments.** A native object built from a record is written by one change, as natives do
today, which also writes `Provenance`. The host shows **out of date** when the record's current revision differs
from `Provenance.revision`, when the record is stale, or when the object's time map differs from
`Provenance.time_map` (trim-and-slide). **Update from record** is one change that rewrites only properties whose
current value digest still equals `wrote[path]`; hand-edited properties are listed and kept. That answers D16's
"re-solve updates the linked camera without touching a hand-keyed camera property" with no live native driver.
Live binding is DR-04, later.

### 4.8 Undo, copy, save, reopen, export

- **Undo.** Record revisions are not undo steps. `retained` keeps up to four revisions per record within quota,
  keyed by whole-record fingerprint. Undoing an authored edit changes the expected fingerprint and the host selects
  the matching retained revision at once. Evicted → `Stale(InputsEdited)` and a recompute offer.
- **Copy and paste.** Same document: new `RecordId`, shared pages (D19 blob rule). A reader copied without its
  record: include by consent or `Unbound` (D19 §5). Cross-document: import pages.
- **Save and reopen without the plugin.** Table, head, chunks, stamps and validity survive byte for byte; states are
  recomputed from host data; native readers of published types keep working; recompute is unavailable; lost
  `Rebuildable` chunks are `Missing`.
- **Export.** Preflight walks records reachable from placements in the export closure and from provenance marks. A
  live reader of a stale or missing chunk in range blocks final delivery unless the artist accepts that record by
  name, recorded on the D21 receipt. An outdated provenance mark warns and names the object; its keys are authored
  content now. A computing range always blocks.

## 5. The strongest alternative that adds no kind

**Alternative A.** Keep two kinds and extend placement data: add `Dependence`, ranged validity and `ShrinkRule` to
`SavedPlacementData`; let `SavedRef::Node` point at a producer placement with a public data type; give a source
item a hidden "analysis placement"; add a native-only provenance field.

- **W1–W5:** both work (W2 through provenance) with identical bytes.
- **W7, a transcript shared by 20 clips of one interview:** A needs a hidden placement on a source with no authored
  values and no render, which is D16's B3 "placement on a source" by the back door. The record has `Source`.
- **W6 shared solver:** in A one emitter owns it, so deleting that emitter deletes the other's input. The record has
  `Document`.
- **Stale transition:** A rewrites the producer's `PlacementV1` payload (F7); the record rewrites only its table.
- **Undo restores the earlier solve:** A keeps data in the run's undo group and needs FC-style history patching;
  the record selects by fingerprint.
- **Readers' saved shape:** in A a reader references a *placement* to reach data; in the record design it
  references the *data*. Retargeting after freeze is a record-version bump either way.

**Where the record loses.** A new document-level table must join every serializer, subset walk, historical cut and
recovery path in three editors, which D19 §6 calls "particularly easy" to get stale or missing, worst in FC's
independent cut extraction and PC's cloned smart filters. Mitigation as in D19: one traversal per editor that seeds
records from owners, `SavedRef::Record` and provenance, and D19's H2 fixture extended with a record-only edge.
**Where A loses:** no honest owner for source data or a shared simulation, and a stale bit inside authored payloads.
Both are saved-shape mistakes that cost a `record_version` bump and a migration after freeze.

## 6. Consequences

### 6.1 D04 must change

1. §1 becomes "Two kinds of request, three kinds of published result": a render to one consumer; a change as one
   transaction and one undo step; **a record revision installed outside authored undo, guarded by stamp compare**.
   One checkpoint may publish a change and a record (camera keys and solve); they settle together or not at all.
2. Capture: the ticket includes the record table revision. Declare: `plan` declares
   `Need::Record { binding: RefId, range: KeyRange }`. Resolve: binds revision fingerprint and per-chunk validity
   for requested keys. **A record revision is an input identity** in the sealed request and the cache key. Publish
   rechecks that the revision is still current for this consumer.
3. Placement states gain record causes; native objects with provenance get the same states per occurrence ×
   generation × route.
4. §2 consumer table adds record readers per editor (EC Create from solve; FC captions from transcript; FC export
   preflight from loudness and cuts): **driver** for live readers, **frozen with provenance** for adopted objects.
5. `sdk.md` §5.14 and `persistence.md`: analysis writes leave the run's undo group; §4.4 replaces the global trim
   row.

### 6.2 D19 must change before the first escape from disposable storage

1. `PlacementV1`: replace `placement_data: SavedPlacementData?` with `records: Map<Name, RecordId>`. Keep
   `placement_blobs` for **authored** bulk bytes only, without `source_stamp?` and `stale_reason?`.
2. `SavedRef` gains `Record { id, contract, channel? }`, a critical payload grammar change.
3. Each native document root gains the record table and its allocator high-water mark (D19 "Identity").
4. Adoptable native objects gain an optional, inert `Provenance` (EC layer and property group, FC clip and caption
   track, PC layer). An older reader that drops it loses only badges.
5. The closure walk (D19 §5) seeds owned records, `SavedRef::Record` targets and provenance targets.
6. The freeze list (D19 §7) adds published schemas, `Dependence`, `ShrinkRule`, `StaleReason`, the chunk
   fingerprint domain and record table limits.

### 6.3 D20 (saved results with the guest gone)

Records answer D20 for analysis-shaped results: their validity is computable from host data, so a rendition whose
`inputs_digest` includes record fingerprints can be checked without the guest. **Inferred:** D20 should treat
"derived from records only" as a qualifying subclass, not as the general answer for dynamic graphs.

### 6.4 Native symbols that would own the store

- **EC.** `Project` (`crates/project/src/lib.rs:60`) gains `records`. `upstream` comes from
  `analysis::frames_key::analysis_key` (`frames_key.rs:101`). The hook sits beside `warp::invalidate` and
  `camera_track::invalidate` but marks instead of clearing. `create_from_solve` (`cmd/camera_cmds.rs:360`) and
  `write_camera` write `Provenance`.
- **FC.** `Project` (`crates/project/src/lib.rs:95`); `transcripts` migrates to `Source`-owned records. Stamp
  replaces `clip_key` (`vfx.rs:216`) and adds a content digest (I5). Record install replaces the history patching
  in `stabilizer::store_analysis`. Readers: text panel, `caption_blocks` (`crates/edit/src/transcript.rs:439`),
  export preflight.
- **PC.** `Document` (`crates/doc/src/lib.rs:1050`); stamps from layer and smart-object revisions (L-13 work);
  `Still` records only (depth, segmentation); no native readers initially.

### 6.5 Author source (proposed SDK; compiles nowhere yet)

A tracker that produces a published point track, and an effect on another layer that consumes it.

```rust
use craft::prelude::*;
use craft::records::{Track2d, TrackSample};          // host-registered schema craft.track2d@1

#[derive(Params)]
pub struct TrackParams {
    #[param(point)] start: Point,
    #[param(range = 8.0..=256.0)] search: f32,
}
pub struct Tracker;
impl Entry for Tracker {
    type Params = TrackParams;
    type Access = (common::OwnFrames, common::OwnData);
}

impl Job for Tracker {
    fn run(&mut self, cx: &mut JobCx<'_, Self>, p: &TrackParams) -> Result<JobEnd> {
        let me = cx.target().ok_or_else(|| Error::user(t!("track.no-target")))?;
        let rec = me.record::<Track2d>("track")?;            // owned record, declared at registration
        for range in cx.record_plan(&rec)?.invalid() {        // host-computed ranges, section 4.5
            let mut at = p.start;
            let mut draft = cx.records().draft(&rec, range)?;
            let page = match cx.media().frames(&me.input(), range.frames())? {
                ReadState::Ready(page) => page,
                ReadState::Pending => return Err(Error::new(ErrorCode::NotReady, t!("track.retry"))),
                _ => return Err(Error::user(t!("track.missing"))),
            };
            for frame in page.iter() {
                let (next, confidence) = match_patch(frame, at, p.search)?;
                draft.push(TrackSample { key: frame.source_time(), at: next, confidence })?;
                at = next;
            }
            draft.finish()?;                                  // staged; installs at checkpoint
            cx.progress(range.end_fraction(), t!("track.progress"));
            cx.checkpoint(&range.end)?;                       // Conflict if a used stamp moved
        }
        Ok(JobEnd::Done)
    }
}

#[derive(Params)]
pub struct FollowParams {
    #[param(record = "craft.track2d@1")] track: RecordRef<Track2d>,   // SavedRef::Record
    #[param(range = 1.0..=512.0)] radius: f32,
}
pub struct FollowTrack;

impl Raster for FollowTrack {
    type Inputs = Unary;
    fn plan(cx: PlanCx<'_>, input: Unary, p: &FollowParams) -> Result<Plan> {
        let mut g = cx.graph();
        let src = g.read(input.image, Sample::Current, Stage::BeforePlacement, Edge::Require)?;
        match cx.record(&p.track, Sample::Current)? {        // binds revision fingerprint (D04 Resolve)
            RecordRead::Valid(s) => {
                let spot = g.kernel(kernels::RADIAL_MASK, &[], args![s.at, p.radius])?;
                g.output(g.kernel(kernels::MULTIPLY, &[src, spot], args![])?)
            }
            RecordRead::Stale(_) | RecordRead::Missing => g.output(src),  // host badges; export blocks
        }
    }
}

pub fn register(r: &mut Registry) {
    r.job("track", Tracker).record::<Track2d>("track").dependence(Dependence::Pointwise { reach: 1 });
    r.effect("follow", FollowTrack);                     // a published type: needs records.read
}
```

The author did not write stamps, invalidation, staleness, ranged validity, undo, copy, save or export checks.
Concepts beyond D04 r2: one (record, replacing placement data). New calls: `record`, `record_plan`,
`records().draft`, `RecordRead`, `.dependence(..)`.

## 7. Negative fixtures

Each has a control a cheap implementation passes, and named wrong implementations it must reject.

### NF-1 · The 12-frame trim (D16 B1, restated)

**Setup.** EC, 25 fps composition. Plate: 300 synthetic frames with frame-labelled pixels, a known rigid scene and
a known camera path. Package P1: tracker producing `craft.track2d@1` tracks and a `craft.camera_solve@1` solve.
Package P2: emitter reading the solve through `SavedRef::Record`, granted `records.read`. Solve, delete four
points, re-solve. Create camera and a text layer on the ground plane; hand-key the camera's Zoom at frame 100. On a
duplicate of the plate, a P1 stabiliser declared `WholeSpan { Stale }`. Save.

**Control.** Frames 0, 100 and 299 and an export match the known path within solve tolerance.

- **Leg A.** Trim the plate's head by 12 frames and slide it so source frame 12 sits at comp frame 0. Required:
  track and solve `Valid` with zero producer calls; P2's emitter at comp frame f uses the solve at source f+12
  exactly; camera **out of date (time map)** and named by preflight; stabiliser `Stale(RangeChanged)` and named;
  text layer carries **no** stale mark (a static world placement does not depend on the time map).
- **Leg A2.** Update from record on the camera. Position and orientation rewritten through the new map; the
  hand-keyed Zoom untouched and listed.
- **Leg B.** Undo the update and the slide. Every state returns to its leg-0 value with zero producer calls.
- **Leg C.** Relink the plate to a re-render with the same name and duration and one changed pixel per frame.
  Every record `Stale(Relinked)`; P2's preview stale-marked; camera out of date; final export blocked, naming the
  tracker records, P2's placement and the stabiliser.
- **Leg D.** Start a re-solve and cancel at 50%. Previous revision current, no partial camera keys, no undo step.
- **Leg E.** Remove P1 and P2 and reopen. Table, chunks and states byte-identical; P2 missing per D04; camera and
  text render from native keys.

**Wrong implementations rejected.** (1) Solve baked into camera keys only (D16's easy solution): leg A renders 12
frames off with no mark. (2) `sdk.md`'s "Fresh" trim rule for all data: the stabiliser is not stale in leg A.
(3) Stale on any in or out change (FC `clip_key` style): the solve is stale in leg A, a false positive that fails
the zero-call assertion. (4) EC-style clear-on-change: leg B recomputes. (5) Item-id or filename stamp: leg C stays
`Valid`. (6) Placement data plus a reader exception: the camera is unmarked in leg A and P2's state is lost in E.

### NF-2 · Roto correction mid-span

Span 0–99, base frame 50, `Chain { anchors: strokes }`. Propagate, add a correction stroke at 70, reopen without
the package before re-propagating. Required: 0–69 `Valid`, 70–99 `Stale(InputsEdited)`, computed with no guest
call; re-propagation computes exactly 30 chunks; Freeze copies exactly 100 chunks to `Saved`. Rejects whole-blob
validity (all 100 stale or all fresh) and pointwise keying (71–99 stay `Valid` though they depend on 70).

### NF-3 · Transcript after ripple

FC. Two clips cut from one interview item; `Source`-owned transcript; captions adopted on an unlocked caption
track. Ripple-delete 2 s inside clip one. Required: record `Valid`; sequence projection correct at word level;
caption track **out of date** naming the range; burned-in export warns and names it; a regenerated sidecar matches
the projection. Rejects a transcript stored as placement data on clip one (clip two empty, or a copy that diverges
after `splice`) and a sequence-time record (stale after every ripple, or silently desynchronised as the reference
product's forum report describes).

### NF-4 · Shared solver

Two emitters on one `Document`-owned `Causal` simulation. Change emitter B at frame 120 and scrub to 150. Required:
0–119 `Valid`; frame 150 shows computing, never a final-looking frame; export blocked until 120–end is recomputed
or a matching bake exists. Rejects per-placement `feedback@1` history (emitter A keeps the old interaction unmarked).

### NF-5 · Reader authority

P3 reads P1's `Private` type: `Denied` at `plan`, zero bytes leased. P2 reads a published type without
`records.read`: needs consent, never a silent pass-through. Revoke P2 mid-export: D04 publication closes at once.

## 8. Partial and blocked items

Format: claim · first failing step · cause · remedy · phase · deciding test · remaining loss.

- **DR-01** Camera follows a re-solve · no `Provenance` or Update command · host change · §4.7 in EC
  `create_from_solve` · editor extensions · NF-1 A2 · live following waits for DR-04.
- **DR-02** Bulk records travel in flat EC and FC files · D19 §4 refuses bulk dependencies without a managed bundle ·
  host change · managed bundle, or `Saved` only within self-contained limits · foundation · D19 H2 with a
  record-only edge · mattes and bakes stay local meanwhile.
- **DR-03** Flow and fluid caches saved with the project · 31.9 GB and 64 GB per 10 s against a 1 GiB quota ·
  hardware, policy · `Rebuildable` tier plus bake · advanced media · NF-4 and a W5 cold-cache export · a colleague
  recomputes or receives baked media.
- **DR-04** Native properties bound live to a record · no native driver concept · host change · a record-driven
  property in EC beside expressions · later · camera evaluates the solve per frame and keeps hand offsets ·
  adopted keys meanwhile.
- **DR-05** Another package reads a private record · refused by design · policy · publish a host schema · n/a ·
  NF-5 · vendor-private interchange only within one package.
- **DR-06** Source-keyed remap under FC speed ramps · `source_time_at` ignores ramp keys (L-01) · host change · D07
  ramp integral · first portable preview · NF-1 leg A on a ramped clip · ramped clips mark `Stale(Retimed)`.
- **DR-07** Stamps prove the decoded picture · a timestamp is not identity (A2-O2) · host change · D13e
  presentation index · foundation · NF-1 leg C on variable-rate footage · VFR sources cannot be `Valid` on reopen.
- **DR-08** Plugin transcription · no legally usable local speech model chosen · external dependency, licensing ·
  a J1-style qualification · specialized workloads · a pinned-model transcript reopens without the model · native
  FC transcription only.
- **DR-09** Temporal records in PC · no plugin temporal offer (D13a) · host change · `Still` key clock only ·
  image preview · a depth record read by two smart filters · no PC video analysis.
- **DR-10** Producer Jobs on EC's remote background · remote frames refused (D04 §2) · policy · qualify remote
  execution · later · a remote result rejected on stamp mismatch · local only.
- **DR-11** Partial validity inside a frame · chunks are time ranges only · SDK operation · spatial key ranges for
  stills · image preview · a tiled depth record · whole-image recompute.
- **DR-12** An export check from a plugin analysing final output · output analysis is D16's B4 · missing
  information · B4 owner · editor extensions · a check bound to the receipt · checks from source records only.

## 9. What stays impossible or refused

- Policy: a guest writing a native type directly (FC `Project.transcripts`; it writes a published schema
  instead); service-backed analysis (L-08); a record standing in for missing code to recompute; a record from
  another producer digest silently accepted (always `Stale(ProducerChanged)`); live links between documents.
- Free scrubbing of a fluid or flow cache without computing the causal prefix: impossible by nature; the host shows
  the valid frontier. Hardware.
- Bit-identical recompute on another machine: not promised; a recomputed chunk gets a new digest and its readers'
  renditions re-qualify (D16 question 6, open). Missing information.

## 10. Exit statement

- **Decision:** a third *result* kind, the derived record, replacing placement data; no third request kind.
- **Routing:** W1 adoption plus provenance (record for cross-layer reads); W2 record plus adoption plus provenance;
  W3 placement-owned `Chain` record, `Rebuildable`, Freeze to `Saved`; W4 placement-owned `WholeSpan { Stale }`;
  W5 render plus cache; W6 `Document`-owned `Causal` record plus bake (saving blocked by DR-03); W7 `Source`-owned
  published record with native readers; W8a render pre-pass; W8b published record with a preflight reader.
- **Before the first escape from disposable storage** (autosave, queued snapshot, clipboard fragment): D19 must
  carry `records: Map<Name, RecordId>` in `PlacementV1`, the `SavedRef::Record` variant, the per-document record
  table and allocator, the inert `Provenance` field on adoptable native objects, record seeding in the closure
  walk and the frozen vocabularies of §6.2 item 6, and `SavedPlacementBlob` must lose its stamp fields. D04 must
  name the third publish target, record reads as input identities and record-derived states. The `sdk.md` trim row
  and the undo-group rule for analysis must be replaced before any author writes code against them.

## Sources

Public pages, read 15 December 2026 through search excerpts, not opened in full.

- Adobe, Warp Stabilizer settings (Premiere): re-analysis offered after In or Out point or upstream changes.
  https://helpx.adobe.com/premiere/desktop/add-video-effects/commonly-used-effects/warp-stabilizer-settings.html
- Adobe, Tracking 3D camera movement (After Effects): deleting points re-solves; Create Camera; layers on points.
  https://helpx.adobe.com/after-effects/using/tracking-3d-camera-movement.html
- Adobe, Roto Brush and Refine Matte: freeze locks the matte; correct the first wrong frame; re-propagate.
  https://helpx.adobe.com/ca/after-effects/desktop/roto-brush-and-refine-matte/roto-brush/roto-brush-refine-matte.html
- Adobe, Text-based editing (Premiere), and a 2026 forum report of transcript desynchronisation after ripple
  deletes, both as cited by D16 (not reopened): https://helpx.adobe.com/premiere-pro/using/text-based-editing.html
- Maxon, Trapcode Particular fluid physics, as cited by D16 (not reopened):
  https://help.maxon.net/rg/en-us/Content/html/34-Trapcode-Particular-physics-fluid.html
