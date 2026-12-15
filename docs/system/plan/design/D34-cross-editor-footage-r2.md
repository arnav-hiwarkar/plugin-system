# D34 r2 · Cross-editor footage

> **Integrator note (Fable, 15 December 2026).** Task D34r2, returned by 08:27 UTC. Revision 2 of
> [D34](D34-cross-editor-footage.md) after [R34](R34-three-chapter-review.md). In the first release all six cells with
> an EffectCraft or FilmCraft project as the placed document refuse. No reviewer is assigned yet. **Delivered, not
> accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D34r2 · EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`,
PhotoCraft `f488dbacd4bb`, craft-libs `51a9d4eea55d` · Sol Medium design draft; source reading only;
unreviewed; delta on revision 1.

## Scope and owners

This replaces the footage admission, storage and delivery rules in D34-cross-editor-footage.md §§0, 3–8.
EC, FC and PC name the host editors. Dates, pins, version and task identifiers, and source lines are literals.
Patch sizes and disposition totals are counts of proposed work or findings. All proposed behaviour is untested.

The first release preserves protected documents and refuses their use as footage. Keep the existing native-only
routes where the reader can establish their closure. Defer protected footage, live sibling evaluation, per-layer
proof maps and the managed Edit In round trip. Use D19-placement-record-r3.md §§4, 6, 9 for the persistent floor,
omission and release gates. That decision supersedes D08 r2's manifest-1 epoch for this chapter. The D08 owner
still needs to update that chapter. D38-simple-base.md §8's bare sink tag is insufficient here. Use
D40-validity-rule.md §“The rule” with R40-validity-review.md §§6–7 for admission; retain D40's D21/D33 custody
choice. SINK1.md §§“Uncovered routes” and “Census against type” supply the release bypass list.

A legacy file is positively native-only only if native inspection resolves the relevant graph, including embedded
and linked children, and recognizes every contributing command and cache origin. An unknown native filter,
legacy `plugin.run`, `ext.*`, unexplained bake or unresolved child is sufficient to withhold qualification,
including in a bypassed placement. A clean-looking parent head with unseen dependencies is insufficient.
Use the owning editor's native traversal with D19 §6; when that walk is unavailable, refuse that route.
An independently authored or explicitly verified baked image can use ordinary media import.
Plain legacy media with erased lineage cannot be classified retroactively as a managed delivery.

## Reader rule

On a supported route, positively native-only content plays normally and can export when its actual source,
signal and requested quality qualify, with ordinary source status.
An exact plugin installed and approved here still gives an offline placement in the first release and blocks export,
with “Protected footage is unavailable” and the source name.
An installed but unapproved exact plugin gives an offline placement and blocks export, with “Approval required in
this editor” and the footage limitation in the same source status.
A missing plugin gives an offline placement and blocks export, with the required package identified as missing.
A different exact pin gives an offline placement and blocks export, with the required and installed pins shown.
A saved rendition alone can appear in source details labelled “Historical preview” if safe to show, while the
placement stays offline and export stops with “Current footage unavailable”.
If a later protected reader ships, the approved exact-pin case can show and export an independently qualified
full rendition under D19 §6 and D40/R40, with the source labelled “Verified saved rendition”.

Use the existing source or link details surface as the single screen for each host. Show the path, failing
occurrence and pin when known, approval state and effective remedy (refresh, relink, or open in the source editor).
The offline slate belongs to the editor UI. Export, clipboard delivery and native adoption must surface the reason
before publishing dependent output. Thumbnail-only previews belong to source details, with the same label.
Installation or approval changes update the status and cannot enable the first release's protected links.

**Permission.** Opening, relinking or refreshing a parent never executes the placed document's guest.
Approval in another editor or a stored receipt supplies zero local grants (count). The current editor's exact-pin
approval and denial rules govern any later protected use. Use the existing local approval flow for direct editing,
with no prompt on parent open. R35-foundation-review.md §“Three changes required before freezing” separates
readability, binding and authority. D19 §7 owns explicit upgrade. A8-3-table-or-attachment.md §“Decision”
owns durable Result storage. Footage evidence travels through the existing receipt boundary.

## Hosts and documents

Rows are hosts, columns are placed document kinds (counts: three each). All entries describe document-as-media.
“No reader” cites the inspected dispatch, and the pin there is unused for that document. Opening a project
for native editing, or importing a static copy of its items, is a separate operation.

| Host | EffectCraft project | FilmCraft project | PhotoCraft document |
|---|---|---|---|
| EC | **Refuse.** No file-as-comp reader at plugins-effectcraft/crates/media/src/layered.rs:82. A native precomp is internal. No applicable craft-doc reader. | **Refuse.** No project-footage arm at plugins-effectcraft/crates/media/src/layered.rs:82. No applicable craft-doc reader. | Full or reduced composite at plugins-effectcraft/crates/media/src/pcraft.rs:33 and :106; composition outline and individual cached layer via plugins-effectcraft/crates/engine/src/interchange/pcraft_import.rs:60 and plugins-effectcraft/crates/media/src/pcraft.rs:117. craft-doc `842aedc3b7fd`. Gate every arm before cache lookup. Keep qualified native-only full footage and provable native-only layers. Reduced is marked preview only. Refuse protected layer import as a whole. |
| FC | **Refuse.** No media reader at plugins-filmcraft/crates/media/src/still.rs:59. craft-doc's transitive EC format dependency (plugins-filmcraft/Cargo.lock:1837) opens no footage here. | **Refuse.** No media reader at plugins-filmcraft/crates/media/src/still.rs:59. No applicable craft-doc reader. Static Import Project at plugins-filmcraft/crates/engine/src/project_import.rs:13 is separate. | Full-origin PNG via plugins-filmcraft/crates/media/src/still.rs:72 and plugins-filmcraft/crates/media/src/still/pcraft.rs:16. craft-doc `9ed0b22e4e41`. Keep qualified native-only full stills. Gate before warm source selection and again before export. No layered route. |
| PC | **Refuse.** Smart-object import falls through plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:69. No applicable craft-doc reader. | **Refuse.** Same import dispatch at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:77. No applicable craft-doc reader. | Native import and saved child composition at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:69 and plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:222. No craft-doc; local format uses craft-pcraft-format and bundle `a7dccb62a088`. Walk embedded and linked descendants before flatten or cache lookup. Only qualified native-only closure becomes usable parent pixels. |

A8-1-footage-readers.md §“Readers and selection” gives the lock and dispatch evidence. The corrected PC
compositor reference is plugins-photocraft/crates/compose/src/content.rs:82. At the pins FC reads the selected
composite alone; EC's plural read also touches a declared thumbnail. A corrupt selected full member never falls
back to reduced. A readable PNG header can pass EC probe and fail decode. Publish only after actual decode;
a corrupt named thumbnail must never become a substitute picture. A repin alone adds zero validity checks (count).

## Break replays and handoff scope

**Missing EC package → FC (R34 §2.1).** First the native EC schedule expects the effect. Next a missing registry
entry skips it, or a failure returns the preceding buffer, at plugins-effectcraft/crates/render/src/pipeline.rs:914
and plugins-effectcraft/crates/effects/src/plugin.rs:728. That buffer cannot reach checked queue publication.
If it already exists as a proposed managed intermediate, FC ingress and export require D21/D33 evidence with
the upstream verdict and bytes. Refuse an absent or failed proof and leave the destination untouched.
Closed in design for the producer and the managed route by refusing the route until those seams qualify.
An old or external movie whose provenance was erased can still enter as ordinary media. The reader cannot tell
whether an unrelated past render skipped an effect. EC timeline interchange resolves original media and applies
this chapter per link. Rendered sidecars, pre-render and Import and Replace require their own checked seam.

**FC → PC → FC (R34 §2.3).** First FC Export Frame either publishes checked output or stops on the failed or
substitute frame (plugins-filmcraft/crates/export/src/pipeline.rs:318). Next a managed PC intake carries that
publication's verdict and exact pixels into the edit, or refuses the handoff. Finally a PC result with a fresh
receipt still depends on the upstream verdict. D33-receipts-and-long-tail.md §5 Y1 owns the return, with D40/R40
checked parents. Closed by refusal for managed links in the first release. A manually passed PNG of unknown
origin cannot gain a managed provenance claim on return. PC's protected native save also hits the file fence.
The old plain-media workflow remains a gap wherever the failed producer is outside the qualified release.

**Warm cache or proxy after replacement or denial (R34 §2.4).** First a valid source warms the stores.
Change the local pin, deny authority or replace the proxy in place while the document's stamp stays unchanged.
At reuse the existing checked borrow must match the current authority and the selected source. Where proof is
missing, evict it from current routes and show an offline status, with earlier pixels at most in historical details.
Repeat independently at final use and commit. Closed in design; even an old attached proxy with no origin,
a manually restamped proxy, or FC's warm original cannot qualify. In EC guard the selected input, including a
proxy the queue actually uses. In FC guard the monitor's proxy or sequence preview and export's actual original.
See plugins-filmcraft/crates/engine/src/media_pool.rs:317 and plugins-filmcraft/crates/engine/src/export_tools.rs:568.

**Partial break and stale receipt.** For R34 §2.2, a new child file may leave an old PC surface under unchanged
parent bytes. The native PC source resolver walks all consumed children, including linked grandchildren inside
an embedded child, before granting the parent borrow. A stale, missing, cyclic or unreadable child blocks parent
flat delivery and any promotion to authored pixels. Preserve the edit and mark the link. R34 §4.3's reinstall
similarly cannot qualify the cached pass-through as a successfully emitted stage. Enforce R40 §§6–7 at the
actual source/cache emission and checked borrow, including Rasterize and Convert to Layers. A matching encoded
digest or receipt with a skipped effect remains insufficient. PC save can preserve editable state under D19
without publishing a footage claim. SINK1's unqualified delivery and adoption routes must refuse dependent
final output until individually wired through that borrow.

## While the host is open

The watcher schedules refresh. The native reader owns issuance under R40 §7 and seals the immutable read that
actually supplies the decoder, with the transitive closure for linked sources. Revalidate at first use, relevant
identity movement, forced refresh and final handoff. Cache one checked read per source in an immutable evaluation
snapshot, and allow polling latency for interactive updates. A change while a new snapshot is read or delivered
invalidates it; retry with a new snapshot or refuse before publication. Same-stamp changes can remain unseen in
interactive polling until forced reread or final validation. A warm view describes the last checked snapshot.
Known changes make it pending or offline until checked again.

| Event | EffectCraft owner | FilmCraft owner | PhotoCraft owner |
|---|---|---|---|
| File changes on disk | Footage watcher and Reload Footage. Reopen the actual source, clear media, layer, thumbnail and disk reuse. Replace pixels only after successful qualification. Failed automatic probe must also withdraw current pixels. plugins-effectcraft/crates/engine/src/footage/footage_reload.rs:340 and :398; plugins-effectcraft/crates/engine/src/cmd/file_more.rs:1396. | Media watcher, original pool and Link Media. Reopen on observed change or forced same-path link. Refresh Changed is stamp-driven today. Drop prior original, proxy eligibility and sequence previews on mismatch. plugins-filmcraft/crates/engine/src/media_watch.rs:343 and :414; plugins-filmcraft/crates/engine/src/relink.rs:494. | Linked-content resolver and Update Modified Content. Desktop polls the active document and on focus; first observation only records a stamp, correcting R34's manual-only statement. At open verify the child closure before current use. Rescan on watcher or explicit update. On failure retain old pixels only as historical. plugins-photocraft/crates/ui-egui/src/prefs/prefs_ui/save.rs:181 and :206; plugins-photocraft/crates/engine-core/src/link_watch.rs:209 and :220; plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:336. |
| Placed plugin upgraded | Origin editor owns explicit migration and a new save. The linked occurrence asks for its recorded pin until reread. All hosts rejudge local catalogue/policy changes immediately at reuse, independently of file reload. | Same. Invalidate warm pool/sequence preview selection even with unchanged source. | Same. Invalidate decoded child and stage claims, including caches keyed only by old bytes or command parameters. |
| Older save with legacy composite | Native-only classification before existing decode, including independent layer route. Otherwise offline with “Legacy footage cannot be verified”. | Same classification before full-source decode. Full-origin is only selection. | Native document read inspects child graph and actual cache origins before flatten. An old composite cannot qualify the child. |

A package changed only on another machine is invisible until a new save or a local policy observation.
The host judges the saved snapshot and its declared pin. It cannot claim knowledge of unsaved external edits.
Source-only diagnosis: equal-size and equal-mtime replacement escapes today's polling, and FC's sampled file
record can miss a middle-only change. Explicit EC Reload Footage and FC same-path Link Media reread. PC's
byte-keyed decode cache at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:384 helps only after
the actual linked bytes were reopened. Paths, stamps, sampled bytes and attachment records schedule work.

## Signal at the placed source

D42-signal-identity.md §§2–3, 5, 7–8 governs the directed source and destination descriptors, grid, return
policy and declared finishes. The native ingress states the conversion at reader binding, before cache
qualification. Record it with actual decoder output and verify the next host stage under D40/R40. Show the
interpretation or declared finish in source details. Colour profile name, straight or associated alpha, and
sample precision are independent evidence. Clipping, dither, hidden colour, validity planes and grid changes
require the offered contract. Unsupported demands go offline. Display conversion belongs downstream.

| Route | Conflicts the binding must resolve |
|---|---|
| PC → EC | PC's document space or compositor ICC may differ from EC interpretation, including unmanaged or Preserve RGB. PC full output is tagged RGBA8; EC's adapter probes straight alpha and delegates sample conversion, then the EC effect sees associated float with native return quantization where applicable. Resolve transfer and profile before association. Name the legacy layer route's mask coverage and omitted stack semantics. No inference of HDR, exact float or equal grids from full dimensions. plugins-photocraft/crates/io/src/lib.rs:1529 and :1561; plugins-effectcraft/crates/media/src/pcraft.rs:56 and :155; plugins-effectcraft/crates/render/src/color.rs:61. |
| PC → FC | Existing ICC conversion to display sRGB RGBA8 precedes FC's linear sequence primaries and reference scale. Straight raster alpha must cross to associated linear once. Eight-bit sample depth (count of bits per channel), clipped wide values or hidden straight colour cannot satisfy an exact float or HDR demand. State profile, transfer and scale before Motion and record any allowed quantized finish. plugins-filmcraft/crates/media/src/still/pcraft.rs:27; D42 §§1, 5. |
| PC → PC | Child mode, ICC, sample depth and straight alpha can differ from parent. Same storage format is insufficient evidence of profile equality. The native child flatten path has grayscale and float branches and model-specific CMYK/Lab paths. Bind a declared conversion into the parent's document encoding, with coverage order, depth and return verified. Refuse unqualified mode conversion or unpreserved planes. plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:222 and :285. |
| Shared conflict | Grid origin, phase, scale, PAR, crop and valid bounds may differ. Declare the mapping and filter. Distinguish sample precision from scene depth. A flattened PNG carries no qualified depth peer. D42 §7 requires named quantity, units, invalid rule and relation; refuse required depth or extra channels the carrier cannot preserve. Keep placement transform and output encoding separate from source interpretation. |

## Manifest and old readers

D19 §6 owns manifest 2 at first protected use, the persistent floor, and permanent omission of declarations
**and entries** for `composite/preview.png` and `composite/full.png`. A future qualified full image uses its
new field and path. Finalize evidence at the publication boundary after actual member omissions and recovery
metadata. PC owns that closure at plugins-photocraft/crates/format/src/store.rs:705, :1221 and :1266.
A late full-PNG drop removes its claim; a damaged declaration is a refusal. Protected thumbnail remains UI only.

- Pinned EC's strict reader returns TooNew for whole and layered footage. Version check at
  plugins-craft-libs/crates/doc/src/pcraft.rs:136 at `842aedc3b7fd`.
- Pinned FC admits a compatible newer envelope at plugins-craft-libs/crates/doc/src/pcraft.rs:138 and :171
  at `9ed0b22e4e41`, then refuses the omitted composite at plugins-filmcraft/crates/media/src/still/pcraft.rs:18.
  Its generic PNG suggestion can be misleading. Repinned EC also reads the envelope and cold-refuses missing
  composite at plugins-effectcraft/crates/media/src/pcraft.rs:40; its outline and layer reads remain strict.
- Pinned PC editable load refuses before typed migration at plugins-craft-libs/crates/pcraft-format/src/migrate.rs:25
  at `a7dccb62a088`, called by plugins-photocraft/crates/format/src/store.rs:324. The separate native full-preview
  helper at plugins-photocraft/crates/format/src/store.rs:304 reads the declaration without the editable gate.

**Downgrade.** Keep the protected original on its raised floor and use the source editor to make an independent,
explicitly verified native bake or restore a separate pre-conversion copy under D19 §§4 and 6.
Old warm readers, attached proxies and already-open writers remain outside the new reader's control, so convert
via disjoint Save As and qualify refusing readers before enabling protected writers.

## Dispositions

| Input and finding | Disposition | Answer |
|---|---|---|
| R34 §0, §6 scope and stale handoff | Accepted with change | Scope; managed closure and unsupported routes refuse, plain-media limit explicit |
| R34 §1 moved compositor citation | Accepted | Hosts and documents |
| R34 §2.1, §6 reverse delivery and missing EC package | Accepted with change | Break replays; checked writer plus managed FC admission, carriage deferred |
| R34 §2.2, §6 watcher and linked-child receipt | Accepted with change | While the host is open; desktop watcher correction and child closure |
| R34 §2.3, §6 round-trip laundering | Accepted with change | Break replays; Y1 owned route withheld, upstream verdict required |
| R34 §2.4, §6 warm/proxy policy change including old proxy | Accepted | Break replays; final-use and proxy fixture |
| R34 §2.5, §6 persistent floor and loss of old EC layer footage | Accepted | Manifest and old readers |
| R34 §2.5 stale D08 epoch wording | Open | Scope and owners; D08 owner amendment owed |
| R34 §2.6, §6 receipt before full omission and recovery metadata | Accepted | Manifest and old readers |
| R34 §2.6, §6 unknown native commands, nested and baked inputs | Accepted | Scope and owners; Reader rule |
| R34 §4.3 and §4.1 V1 as applied to footage | Accepted | Break replays; emission and adoption |
| R34 §5 full proof/caches map and layer footage simplification | Accepted | Scope and owners; Hosts and documents |
| R34 §6 request to adopt older F1–F3 verbatim | Rejected with reason | Manifest and old readers; D19 r3 §6 supersedes r2 and owns wording |
| R34 §6 existing fixtures and A6-O1 verdict | Accepted | Fixtures; Manifest and old readers |
| R34 §7 disabled versus removed runtime behaviour | Open | Unverified |
| A8-1 Readers, A: pins, selection and repin without freshness | Accepted | Hosts and documents; Manifest and old readers |
| A8-1 Readers, B: thumbnail, selected PNG damage and late omission | Accepted | Hosts and documents; Fixtures |
| A8-1 Readers: strict layer decoding, tiles and independent editable path | Accepted | Hosts and documents; Manifest and old readers |
| A8-1 C: valid stale full injection and both names needed | Accepted | Manifest and old readers; Fixtures |
| A8-1 Sinks: EC warm/failed probe, missing-output and proxy policy | Accepted | While the host is open; Break replays |
| A8-1 Sinks: FC warm original, slate, preview and export provider split | Accepted | While the host is open; Break replays |
| A8-1 D: proxy creation, attach, absent and manually stamped records | Accepted | Break replays; Fixtures |
| A8-1 E: old resave and typed loss, receipt in params insufficient | Accepted | Manifest and old readers; Fixtures |
| A8-1 Producer leak: resize, absent module, stale stage on replacement | Accepted | Break replays; Fixtures |
| A8-1 F1: new fields/paths, no guest, UI thumbnail, publication allowlist | Accepted | Scope and owners; Manifest and old readers |
| A8-1 F2: exact capture, transitive validity and reader check | Accepted with change | Scope and owners; first release refuses protected use; R40 supplies the checked borrow |
| A8-1 F3: floor after first use and recovery | Accepted | Manifest and old readers |
| A8-1 Fixtures: fresh native access, warm equal-stamp reload and terminal bytes | Accepted | Fixtures |

Disposition counts: accepted 20, accepted with change 5, rejected with reason 1, open 2 (total count 28).

## Fixtures

Nine proposed falsifiers (count). Compare distinctive pixels or an explicit refusal at the taking route,
including absence of final files on refusal. Use existing native controls and verify the bytes the sink consumes.

| Fixture | Wrong implementation exposed |
|---|---|
| Native-only control plus later qualified full | Blanket refusal on supported native routes, implicit reduced-to-full promotion, or a later protected writer leaking legacy entries. Include outline and native layer where allowed. |
| ZIP and directory finalization | Force late full omission and encode failure; verify member inventory after recovery metadata. Test dangling full, damaged PNG with readable dimensions and declared broken thumbnail. Keep per-reader error behaviour. |
| Stale valid PNG | Swap full against changed layers, then pair it with an old receipt matching the PNG alone. CRC, full flag and receipt-byte equality must fail to deliver. |
| Old save and writer | Cold missing-module resize with full requested and off, unrecognized native filter, bypass, nested or baked input, last-placement removal and recovery. Unmodified readers must refuse upgraded footage or resave as specified. Include repins and a legacy-version protected layer. |
| Equal-stamp replacement | Change sampled bytes and then middle-only bytes; exercise automatic refresh, forced EC reload, forced FC same-path link and reopen. Check viewer status, thumbnail, proxy, layer, queue and FC original export. Repeat with PC linked grandchild behind unchanged embedded bytes. |
| Live authority and caches | Warm, then deny, remove or replace the exact build with a same-ID build, with no source edit. Include old and restamped external proxies, EC comp proxy and FC still proxy creation refusal. Assert final refusal on unchanged stamps and after revoke between lookup and handoff. |
| Reinstall and adoption | Cache a missing-plugin pass-through, reinstall the exact build, then attempt Rasterize/Convert to Layers and export. Warm and cold must refuse a pass-through as a result. |
| Render and round trip | Force EC missing-effect skip and FC wrong-frame fallback. A managed receiver refuses missing/failed evidence, including with a fresh PC save on return. Attempt sidecar and Import and Replace bypass. |
| Authority and signal | Side-by-side pins with approval in only the producer, no guest calls on open, and the reason in source details. Use a tagged wide/HDR or hidden-colour sentinel plus partial alpha and a required depth peer; check allowed native words or explicit refusal. |

## Native patch list

Counts are patch groups, not file or line estimates. Small is a local gate or status seam. Medium spans an
owner's input and invalidation. Large spans several handoff routes or persistence. Reuse the D40/R40 and D19
implementation seams. Deferred qualified footage and managed round trips are outside these counts.

| Owner | Size-class count and seams |
|---|---|
| EC | Count 4. Small: refusal and reason through import/shell. Medium: guard composite, outline and layer ingress. Medium: media and disk reread, proxy selection and cache invalidation. Large: queue/offload and SINK1 publication and adoption seams, including selected proxy, pre-render and sidecars. |
| FC | Count 4. Small: still/relink and monitor reason. Medium: full-reader admission and immutable original issuance. Medium: attached proxy, preview and pool invalidation. Large: actual original export and alternate writers, including Export Frame and mixdown; block unmanaged substitution on offered managed routes. |
| PC | Count 4. Small: linked source diagnostic and approval status. Medium: recursive child issuer before flatten/cache or refresh. Large: manifest fence and final inventory across ZIP, directory and recovery. Large: checked cache access at flatten, Rasterize, Convert to Layers and all relevant writers, including Export As. |
| Shared | Count 2. Medium: bounded admission read/classifier inputs in the shared carrier. Large: D40/R40 checked emission, content-root issuance boundary and receipt custody. Native editors supply observations and D42 signal conversion. |

## Unverified

Source traces only. Installed viewer, export bytes, old binaries, proxy and recovery fixtures, mixed concurrent
writes, denial timing, native conversion conformance and performance remain unverified. The pinned PC disable
versus uninstall path and immediate refresh behaviour remain open. Legacy baked provenance, unsigned external
intermediates and legacy thumbnail consumers outside the editor were not traced end to end. No claim of complete
SINK1 wiring or of an accepted D40/R40, D42, protected reader or saved-only export policy. The gate must withhold
each route whose native traversal, emission, conversion or terminal publication cannot yet be demonstrated.
