# D46 · Peer inputs, combined placement and shared results

> **Integrator note (Fable, 15 December 2026).** Task GAP-4, returned by 08:20 UTC. Peer ports, combined placement and
> shared results. Its row estimates (up to 32, 19 and 25 first blockers addressed) are design estimates. Review R46 is
> running. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task GAP-4 · EffectCraft 212e73e0a0af · FilmCraft 9a5b06ca4b9f · PhotoCraft f488dbacd4bb ·
design ed2af48. Sol Medium draft, a proposal, not reviewed; source reading only.

Dates, pins, IDs, line references, section numbers and schema versions identify things. Quantities are marked
as counts or estimates. Time and scale examples are fixture values. No build, editor, guest or fixture ran.
The tables describe native behavior inferred from the pinned source. Demonstrated plugin capabilities: 0 (count).

## Native behavior at the pins

### EffectCraft

| Question | Source reading |
|---|---|
| Pick and save | In Effect Controls the picker shows the current comp's layers and writes the selected ID into the layer-valued effect property, with a companion enum for Source, Masks, or Effects & Masks. Displacement Map defaults to source and Set Matte to content when the companion is absent. `plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/rows.rs:476`, `plugins-effectcraft/crates/effects/src/lib.rs:661`, `plugins-effectcraft/crates/effects/src/distort2.rs:187`, `plugins-effectcraft/crates/effects/src/channel.rs:366` |
| Stage, time and space | Current lookups use the requesting render's comp instant and the peer's own layer timing. Source is raw, Masks is the zero-effect input, and Effects & Masks reads peer content before its ordinary placement/composite. The buffer comes with the peer's effect bounds and origin. Displace centers, stretches or tiles it onto its own grid. Comp-promoted and solo camera-rendered model layers have special handling. `plugins-effectcraft/crates/render/src/fx_host.rs:19`, `plugins-effectcraft/crates/render/src/fx_host.rs:70`, `plugins-effectcraft/crates/project/src/layer.rs:715`, `plugins-effectcraft/crates/effects/src/util.rs:568` |
| Off-time and recursion | A content self-read returns None. Source and mask prefix reads can target self. Recursive effect reads stop at the render depth guard (8 levels, count, as the threshold); there is no bind-time graph check on this effect-parameter path. Displace falls back to its own pixels. The legacy guest bridge conflates Source and Masks off-time and adds a consumer-layer delta to comp time. The cross-layer false branch returns the masked prefix; the self false branch returns raw. Reported bounds can come from the current context. `plugins-effectcraft/crates/render/src/fx_host.rs:59`, `plugins-effectcraft/crates/render/src/fx_host.rs:170`, `plugins-effectcraft/crates/effects/src/distort2.rs:205`, `plugins-effectcraft/crates/effects/src/plugin.rs:665`. See D06 §4 and D17 L-006. |
| Copy and duplicate | Layer duplicate/paste reassigns layers and property UIDs, then relinks parents and native track mattes. That relinker leaves effect layer-value properties as copied, so they can keep referring to the original in the same comp or fail lookup across comps. Duplicating a comp remaps typed layer values, including keys, through the comp's copy map. Fresh UIDs alone cannot fix text expressions aimed at an original lane (A8-2, E-copy). `plugins-effectcraft/crates/engine/src/cmd/edit.rs:89`, `plugins-effectcraft/crates/engine/src/cmd/edit.rs:163`, `plugins-effectcraft/crates/engine/src/cmd/edit.rs:644`, `plugins-effectcraft/crates/engine/src/cmd/project_items.rs:254` |
| Nest and delete | Precompose moves co-selected layer IDs into the child comp and shifts their timing; it clears crossing parent and track-matte links but leaves effect properties in the cloned stack. Those lookup paths can lose the peer across the boundary. Unprecompose maps internal layer-valued refs to fresh IDs and clears those outside the map. Direct layer deletion clears matching value and key refs and native track mattes in the same edit. `plugins-effectcraft/crates/engine/src/cmd/layer/timing.rs:290`, `plugins-effectcraft/crates/engine/src/cmd/layer/timing.rs:541`, `plugins-effectcraft/crates/engine/src/cmd/layer/timing.rs:613`, `plugins-effectcraft/crates/engine/src/cmd/edit.rs:250` |

Native Track Matte has its own saved `TrackMatte { layer, kind }` and rejects a direct self-pick at edit time.
That is a distinct control from the Set Matte effect. `plugins-effectcraft/crates/engine/src/cmd/layer/switches.rs:212`

### FilmCraft

| Question | Source reading |
|---|---|
| Pick and save | Track Matte Key stores a numbered effect choice in the clip's stack; None returns immediately and the numbered choice indexes the current sequence's video tracks. Compound Blur and Gradient Wipe (Legacy) do likewise. The track's stable ID and the name shown in the timeline are not the effect selector. `plugins-filmcraft/crates/project/src/track.rs:87`, `plugins-filmcraft/crates/project/src/effect.rs:130`, `plugins-filmcraft/crates/project/src/effect.rs:843`, `plugins-filmcraft/crates/project/src/effect/vfx.rs:23`, `plugins-filmcraft/crates/render/src/vfx/color.rs:262`, `plugins-filmcraft/crates/render/src/vfx/blur.rs:164`, `plugins-filmcraft/crates/render/src/vfx/stylize.rs:388` |
| Stage, time and space | The environment renders the selected track alone at the same sequence tick, in the working output canvas without captions. Its active clip uses its own source/effect maps, effects, masks, Motion and opacity; a covering transition takes precedence. The explicit track read bypasses ordinary track-enable filtering. Matte samples the sequence canvas by mapping the receiving layer pixel through its Motion and render scale; the other effects have their own fit modes. `plugins-filmcraft/crates/render/src/vfx.rs:153`, `plugins-filmcraft/crates/render/src/lib.rs:247`, `plugins-filmcraft/crates/render/src/lib.rs:649`, `plugins-filmcraft/crates/render/src/lib.rs:771`, `plugins-filmcraft/crates/render/src/vfx/color.rs:272` |
| Missing and recursion | The track helper bounds-checks the index but does not reject self by identity. Subrenders increment depth and over-depth renders return an empty canvas. Out-of-range index leaves Track Matte Key unchanged and the other two effects can use own imagery. A valid empty track yields an empty canvas. These cases can look like real pictures. Sequence nesting has a separate project cycle guard. `plugins-filmcraft/crates/render/src/vfx.rs:153`, `plugins-filmcraft/crates/render/src/lib.rs:247`, `plugins-filmcraft/crates/render/src/vfx/color.rs:262`, `plugins-filmcraft/crates/render/src/vfx/blur.rs:170`, `plugins-filmcraft/crates/project/src/lib.rs:380`, `plugins-filmcraft/crates/engine/src/lib.rs:1291` |
| Copy and duplicate | Clipboard captures clips by value; paste and Alt-copy allocate clip IDs. The numbered matte parameter stays a number, including across sequences. Clipboard transitions accompany a full endpoint selection and paste remaps their endpoint IDs. Sequence duplicate re-IDs tracks/clips/transitions and their native endpoint links; copied track choices still resolve by index in the copied sequence. `plugins-filmcraft/crates/engine/src/commands.rs:4913`, `plugins-filmcraft/crates/engine/src/commands.rs:5001`, `plugins-filmcraft/crates/edit/src/lib.rs:659`, `plugins-filmcraft/crates/project/src/lib.rs:271`, `plugins-filmcraft/crates/project/src/sequence.rs:264` |
| Nest and delete | Nest copies/moves the selected items, preserves video track positions via the new track layout, and carries transitions whose endpoints come along. A matte choice resolves inside the child sequence now; unselected material does not come along. Track deletion removes entries from the vector without repairing these numbered effect choices. The index can shift to an unintended track or become invalid. Deleting or separating a transition's clip endpoints removes orphan transitions on edit. `plugins-filmcraft/crates/engine/src/commands.rs:5076`, `plugins-filmcraft/crates/engine/src/commands.rs:5119`, `plugins-filmcraft/crates/engine/src/commands.rs:5148`, `plugins-filmcraft/crates/engine/src/sequence_tools.rs:968`, `plugins-filmcraft/crates/edit/src/lib.rs:190` |

### PhotoCraft

| Question | Source reading |
|---|---|
| Pick and save | Displace accepts an open document index, document name/path match or map file, with optional numeric map-layer ID. A raster filter commits pixels. An open-document map for a Smart Filter is embedded as pixels in params, with selectors stripped; an explicit map path can remain a path resolved on rerender. Choosing a map anew replaces the embedded payload. These are snapshot and local-file routes. `plugins-photocraft/crates/ui-egui/src/dialogs/filter_dialog.rs:1977`, `plugins-photocraft/crates/engine-core/src/filters_ext.rs:559`, `plugins-photocraft/crates/engine-core/src/filters.rs:475`, `plugins-photocraft/crates/io/src/displace_map.rs:230`, `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:187` |
| Stage, time and space | The command captures the existing map document. Without a resolved layer it flattens the document; with one it renders the layer alone over content bounds (or document bounds), through the compositor with a standalone context. This can include the layer's masks and rendered Smart Object surface, and supplies neither a raw-only offer nor a selectable prefix. Map coordinates are fit/tile relative to target output coordinates in the filter. This path uses a captured still buffer and issues no peer clock query. `plugins-photocraft/crates/engine-core/src/filters_ext.rs:544`, `plugins-photocraft/crates/compose/src/render.rs:452`, `plugins-photocraft/crates/algo/src/distort2.rs:146` |
| Missing and recursion | Missing map document, unresolved required map or empty capture errors. A bad explicit map-layer ID falls through to document flattening. A same-document capture reads the current pixels before the filter edit and saves a finite buffer; it creates no recurring dependency edge to check for a cycle. `plugins-photocraft/crates/engine-core/src/filters_ext.rs:544`, `plugins-photocraft/crates/engine-core/src/filters_ext.rs:570`, `plugins-photocraft/crates/engine-core/src/filters.rs:483` |
| Copy and duplicate | Whole-layer paste regenerates IDs; duplicate clones the layer and filter params, including any embedded map. Same-document duplicates can share Smart Contents, while their outer filter state is copied. Pixel-only copy carries the rendered pixels. A saved relative map pathname still resolves through the destination document's file context. `plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:719`, `plugins-photocraft/crates/doc/src/lib.rs:893`, `plugins-photocraft/crates/engine-core/src/cmd/layer_multi_cmds/structure.rs:592`, `plugins-photocraft/crates/engine-core/src/filters_ext.rs:625` |
| Nest and delete | Groups and conversion to embedded Smart Contents move or clone authored layer data into their new scope. The embedded map travels as filter data where the slot survives; raster adoption carries pixels. Neither moving nor deleting the map donor can update that snapshot. Deleting the filter owner removes its filter stack. A new request using a removed layer ID can capture the whole document through the native missing-layer branch. `plugins-photocraft/crates/engine-core/src/cmd/layer_multi_cmds/structure.rs:275`, `plugins-photocraft/crates/engine-core/src/cmd/layer_multi_cmds/structure.rs:528`, `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:281`, `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:323`, `plugins-photocraft/crates/engine-core/src/filters_ext.rs:545` |

## One saved binding for pictures and records

Use named typed ports. A port declares payload, the exact stage or typed record channel, evaluation clock/basis,
coordinate space/grid, and requiredness. A temporal picture offer also fixes D13a's edge, support and
exact-or-bracket policy. The saved binding is port name to a host-issued occurrence address, including document
namespace and full instance path to an immutable native ID plus the output stop. A record address adds its
RecordId and typed channel. The saved placement owns the selections. The pinned offer fixes the semantics.
Display names and ordinals are picker labels. A new interpretation of a port needs an explicit rebind.

Native endpoints can populate reserved names on slot creation. Store their targets in the native slot once,
and expose the checked bindings from there. User-selected ports persist in the same placement. The guest
reads typed leases and can name only the ports already declared. For example, a same-comp picture read starts
at the shared comp instant (or an explicitly declared local offset), then evaluates peer timing, keyed masks,
effects and transform in that peer occurrence. A consumer-layer offset maps back through the consumer's
occurrence to a unique containing instant before mapping into the peer. Refuse an ambiguous inverse instead
of adding a delta. A source-ordinal read still requires the raw-leaf restrictions of D13a revision 2.
R06b A2-O1 also requires a peer-coded clock sentinel. Use independent clocks and distinct sample values
so a consumer-time mistake cannot pass when both layers happen to share a rate or start.

Resolve declared edges at bind time over expanded stage, owner and native dependency nodes in one immutable
candidate graph. Reject a port targeting its consuming occurrence even if a different stop could terminate.
The ordinary self input is a host-supplied strictly earlier prefix, outside the peer selector. Reject an
indirect return path, including through native tracks, record producers, temporal offsets or a nested instance.
A semantic track target is an occurrence under its containing sequence instance. Its graph includes all
contributors over the declared interval, including extensions and transition outputs. A guest transition
cannot bind its own track output as a matte. Its host-authorized endpoint reads stop before the transition.
Use the conservative union of declared intervals and dependencies. Refuse opaque dependencies that cannot be
bounded. Run the same graph check on edits that change its closure and validate again at resolve/reopen.

On refusal, show the placement, port, candidate, dependency chain and an action. Example: “Matte on Wipe
reads this wipe through Overlay. Pick a separate matte clip or move the matte upstream.” Rejected rebinds leave
the previous binding intact. A deleted peer is a saved broken edge (undo can restore it), never retargeted.
Required unbound ports and all broken, denied or missing selected peers refuse affected output. Optional
means a deliberate `Unbound` is representable as absent. A declared empty side or true transparent pixels
have explicit coverage and valid identity. Preview may mark a historical image stale under D04.

At copy, duplicate, import, split or nest, construct an old-to-new occurrence map before first evaluation.
Internal bindings and structured expression/lane references follow the copy. A boundary edge may survive only
when the destination explicitly retains that exact external occurrence and still has authority. Otherwise refuse
the edit with a rebind action or offer an explicit copy with unresolved ports, blocked until the user repairs
them. Never resolve by name, index or a naked reused ID. Apply the rule to incoming edges when moving a
subtree. Treat opaque expressions that may reach old lanes as unresolved unless their dependencies can be
validated against the new scope. Publish the identity map, checked graph and edit together. See A8-2 E-copy.

| Case | Binding and decisive check |
|---|---|
| AE003 | EC composition-owned transition/effect placement reads named `from` and `to` from distinct independently keyed placed stacks at the comp instant, in the same comp grid before their blend into the backdrop. Include each endpoint's required placement, masks and coverage. Each remains independently editable after reopen. A self-pick or a peer stack reading the transition output refuses. D06 §4 and U5 require a native endpoint renderer for this cut. |
| PR063 (rank and case) | FC's cut provides chronological `from` and `to`. `matte` is a required port bound to a third clip occurrence or an explicitly selected isolated TrackId under that sequence instance. Its result is in the transition's sequence grid with full effect and coverage receipts. Track reorder preserves the target, the transitioned track is refused, and removal or exhausted matte coverage blocks final. Animate only the matte on a warm render to detect a stock wipe ignoring it. D07 Transition contract and D17 FC6. |

## Combined placement in FilmCraft

An ordinary PiP overlay can own the output and read a second clip as a reference or image input. If it emits a
full-frame mix containing both, a host-owned isolated group must consume the originals exactly once. Otherwise
the ordinary track stack composites the base and the overlay emits only its contribution. Named ports supply
inputs in both arrangements. A simultaneous two-track edit or clip/audio/graphic bundle needs a revision-checked
native transaction. A read lease supplies no authority to trim, select angles, or suppress originals.

A cut transition needs native ownership. Use the existing transition slot kind with a guest payload. The
engine's preview resolves track, adjacent clips and cut and clamps to timeline geometry. Apply creates one
track-owned transition with `from`/`to`, alignment, span and reverse. CPU and GPU-plan consumers intercept the
track at the covered tick before ordinary clip compositing. Isolated endpoint images include each side's stack,
Motion and coverage. The native renderer can create transparent sides; native geometry alone cannot attest
decodable media handles. Capture cut ownership and half-open overlap, independent source handles for each
side, elapsed/timebase and progress, one direction operation, per-side temporal coverage (including
look-ahead), and linked audio intervals when requested. Reject conflicting overlaps, removed sides and
unqualified decode before native shortcuts. A declared one-sided fade may intentionally supply an empty side.

Trace: `plugins-filmcraft/crates/engine/src/commands.rs:5571`,
`plugins-filmcraft/crates/engine/src/commands.rs:5586`, `plugins-filmcraft/crates/project/src/track.rs:267`,
`plugins-filmcraft/crates/edit/src/transitions.rs:60`, `plugins-filmcraft/crates/render/src/lib.rs:263`,
`plugins-filmcraft/crates/render/src/plan.rs:420`, `plugins-filmcraft/crates/render/src/audio.rs:114`.
Apply chronological sides plus direction at one documented boundary so CPU and GPU cannot reverse twice.
Native picture fetch maps the sequence tick with the clip's speed, reverse and hold; this can request media
beyond the edit edge. The base media path can also keep the first picture if a requested interpolation
contributor fails. A strict guest cut needs positive receipts for both side spans and each required contributor.
`plugins-filmcraft/crates/project/src/track.rs:194`, `plugins-filmcraft/crates/render/src/lib.rs:714`,
`plugins-filmcraft/crates/render/src/lib.rs:744`.

Multicam has a different native owner. The source is a nested sequence with camera-to-track metadata and sync.
The timeline clip stores its angle/enabled selection. At render the outer clip maps to child time and the
angle resolves to the child's selected track by TrackId through camera metadata, or by index for a plain
nested sequence used as a multicam source. An audio-only angle can yield no picture.
Angle switching and recorded cuts edit the outer sequence,
including linked audio according to native edit policy. Keep this ownership: ports can read bound angle
occurrences and produce a monitor/mix; actual active-angle switching or recorded edits go through the native
multicam transaction. Two fixed peers cannot represent a switch history or audio-follow policy.
`plugins-filmcraft/crates/engine/src/multicam.rs:610`, `plugins-filmcraft/crates/engine/src/multicam.rs:692`,
`plugins-filmcraft/crates/project/src/multicam.rs:72`, `plugins-filmcraft/crates/project/src/multicam.rs:125`,
`plugins-filmcraft/crates/project/src/multicam.rs:178`,
`plugins-filmcraft/crates/render/src/lib.rs:780`, `plugins-filmcraft/crates/edit/src/multicam.rs:163`.

## Shared analysis and native keys

Choose a shared versioned record before freezing links (D22 §§4–5, D06 U18). A private bake remains a useful
one-off native adoption, but cannot identify a common head, signal stale spans to other readers, or replay a
partial update against hand edits. Producer Jobs stage schema-validated typed chunks with producer pin,
declared inputs, clock/grid, support and dependency rule. The document stores a record table, with one
logical owner per record. The tracker placement owns a shot-specific solve; the source can own analysis
defined solely by its source support, and an explicit document owner serves a shared solver. A8-3 keeps strokes,
mask keys, authored anchors, deleted points and output keys on their native owners. Readers save the typed
record address with their own placement. Owner deletion atomically leaves readers broken or explicitly
re-owns the record under a freshly checked scope. Record pages follow the document closure and history.

A partial retrack stages the changed span plus its dependency expansion (directed chains, causal suffix or
whole span as declared). Keep the committed head. Readers outside the affected support can use committed
valid chunks. Inside it report Computing for live reads and block adoption/final; any old sample shown in a
marked preview is historical. Commit a validated coverage manifest atomically against the expected old head
and current declared-input fingerprints. Cancel, conflict or a bad chunk drops the draft. Recheck old chunks
against current inputs before serving them again and identify any stale or missing span. Keep sample receipts
consistent with one captured head during a request. Derived publication stays outside authored undo; a
restored authored snapshot can select a retained revision only if it matches its own inputs (D22 §4.8).

For a native key update, first project the intended range to destination lane time. Save per-key provenance
with resulting revision, mapping and last generated value plus interpolation/tangent state using persistent
key identity, and retain user-edit ownership and deletion tombstones for the link. Refresh only still-generated
unchanged keys in the projected span. Insert into genuinely empty, unclaimed times; remove obsolete untouched
generated keys there. Preserve hand moves, edits, inserts and deletions, even if a hand edit recreated a
baseline value. At a collision the manual key wins and the update reports it. Protect authored keys and
interpolation outside the span; if a boundary cannot preserve that segment, retain it and report the conflict.
Adopt refreshed keys and provenance in one native undoable change with lane revision checks. Review stale
adoptions as authored content with a badge; live readers of invalid samples refuse.

**AE006.** A track Job owns a planar/corner record for the sign occurrence. A replacement art effect can
read its identified corners live; an explicit bake can put editable corner keys on the replacement. For an
occlusion retrack only the affected support. A hand-adjusted corner key and its handles inside that interval
survive the update, while eligible generated keys in it move to the new track. This also applies to U18's
native camera keys, for which the existing writer can replace whole lanes. Native source precedent:
`plugins-effectcraft/crates/effects/src/camera_tracker.rs:3`,
`plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:160`,
`plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:556`.

**PR013 (rank and case).** Publish the evaluated, versioned motion of the selected tracked mask as a typed
channel keyed by tracked clip media samples and expressed in that clip's pixel grid. Host attestation names
the exact mask lane and anchor/projection rule. The native tracker steps media frames and currently writes
Mask Path keys as results arrive; keep those authored inputs separate from the published channel. A command
projects a unique covered span into the overlay's Motion lane and adopts positions with per-key provenance.
Ambiguous, missing or stale samples abort the proposed bake as a unit. After partial retrack, review changes
only to still-owned generated keys; an overlay's later hand correction survives. Native precedent:
`plugins-filmcraft/crates/engine/src/masks.rs:613`, `plugins-filmcraft/crates/engine/src/masks.rs:638`,
`plugins-filmcraft/crates/engine/src/masks.rs:755`.

**Fix `track.at` by construction.** A typed port exposes only a host-projected read for a declared anchor and
destination grid. At the consumer's requested instant, resolve the unique shared comp/sequence anchor, map
forward into the tracked occurrence's record clock, acquire the exact sample or declared bracket, and carry
its support and sampled space. Map its points through the producer's evaluated geometry into the shared
canvas, then through the receiving cut's inverse into its working grid. Evaluate geometry at the associated
instants and make interpolation order part of the registered schema. A record-native keyed lookup, when
offered, takes an opaque token from that record's own resolver. No raw consumer time or unlabelled point
coercion is accepted. Refuse singular transforms, missing support and non-unique inverse mappings, including
hold/reversal ambiguity during a bake, unless a declared branch disambiguates. A forward lookup from an exact
shared instant may legitimately see a held sample. See R28 §5 and D13a “Records and propagation”.

## Validity and authority

D40's canonical digest includes only actual declared inputs, with separate ticket-level live checks. Keep
ordered support receipts, including bracket weights, and verify current authority and desired snapshot on
lookup, lease, admission and publication. Tag each result with its pinned recipe/implementation and quality,
offer semantics and target/output demand. Hash keys canonically with type and order boundaries.

| Input | Add to reader input digest | What invalidates it |
|---|---|---|
| Peer picture | Exact occurrence path/stop and port schema; immutable actual media or nested stage bytes/proof and transitive upstream dependency receipts; effective source/time map and selected rows/weights, stage, extent/region, grid and transforms/fit, planes, format, colour/alpha and actual decode/rendition/quality. For track isolation include selected contributors, activation, coverage and overlap policy. | Rebind, deletion, relink under same ID, changed contributor, declared upstream edit or presentation change. A mask edit can invalidate Masked and Content while leaving Source reusable. A peer motion edit stales a placed read where motion is used. |
| Peer record | RecordId, owner occurrence, producer/entry and schema/channel pin, consumed chunk fingerprints and payload digests, expected producer input closure and validity, support/keys/weights, chosen map branch, both evaluated projections and destination grid. Pin one verified head in the ticket; use consumed chunk receipts for reuse across unrelated head changes. Hash the head itself if exposed or whole-span dependent. | A changed/replaced used chunk, new holes, stale provenance, relink, invalid producer upstream input, producer/schema change, changed time/space projection, or missing owner. A trim can leave source chunks reusable while changing consumer projection. A whole-span solve obeys its declared shrink rule. |

Revocation, stale requests and failure to prove the saved closure are live refusals even if a digest matches.
Producer stamps include only clocks/inputs used by the producer. Consumer placement mapping belongs to
the reader's digest unless it was also part of the solve. A permission change cannot be hidden behind a cache
hit. Preserve exact binding/record/provenance closure in save, recovery, export, collection and subset transfers.

Own input is granted through the chosen native slot. Installing/enabling a package may approve its proposed
peer picture or published record read class, but activation or rebinding gives separate explicit approval to
this entry, placement, chosen occurrences, stages/planes, time reach and purpose. The cut UI can present
its endpoints in that same approval. Show an isolated track's accessible span and contributor scope;
new contributors beyond the approval require renewed consent before use. Cross-placement records, even
from the same package, require a bound reader grant; across packages the record schema must also be host
registered and published. Show producer, channel and scope when linking. The host can evaluate a qualified
upstream stack inside the declared boundary and exposes only the admitted result. Directory enumeration,
other layers, raw upstream access, cross-document live reads and network are outside this initial offer.
Revocation closes future reads and in-flight delivery. Copy or import checks destination authority before
activation; narrower undo or relink keeps authority only for what approval still covers.

## Cost at UHD

Arithmetic estimates for a chosen full-frame schedule, with warm same-device source and peer already evaluated,
premultiplied RGBA16F, fixed grids, fitting folded into sampling, no margin growth or readback. UHD
3840 × 2160 is 8,294,400 pixels (count). Each RGBA16F plane is 63.3 MiB (estimate); an RGBA32F plane
is 126.6 MiB (estimate). Count materialised full-image passes and full-frame copies separately. A write to
a result or a scratch plane is a pass output. Exclude ordinary placement/composition and initial decode.
Lossless tiling/banding can reduce working set with bounded halos and valid edge support.

| Work | Proposed admitted schedule, estimates | Native comparison, estimates |
|---|---|---|
| Displacement map | 1 fused sample-and-warp pass, 0 image copies, 1 new result plane (63.3 MiB estimated). Two input leases give about 189.8 MiB of live RGBA16F including output. A cold or CPU-only peer adds its evaluation and potentially 1 upload, explicitly charged. | EC GPU resolves the host map, builds axis data and uploads the map before 1 displacement pass, at least 1 full map transfer when the peer is a UHD buffer; effected peer may first clone CPU content. EC CPU materialises a fitted map and clones the source, then warps, about 2 passes plus 1 full source copy for the peer arm (plus possible content clone) at 126.6 MiB per full float image. PC CPU captures/flat-renders then copies the RGBA map into algorithm storage, gathers source support and performs 1 output warp; at least 1 full map copy for this capture, with source gather and smart embedding costs additional. FC Turbulent Displace generates its own field; Compound Blur is a native map consumer with different output. |
| Light wrap | Use a named background in the foreground grid, separable horizontal and vertical blur and a composite pass that also computes the edge weight from foreground alpha. 3 passes, 0 image copies, 2 new full planes at peak in addition to live inputs (about 253.1 MiB total). Reuse the first scratch after the vertical pass. A separately painted edge mask or prewarp needs its own charged pass/plane. | No dedicated equivalent located in the pinned native effects. A native construction using the same blur and matte/over math has a 3-pass arithmetic minimum under the same fusion assumptions, or 4 passes if matte and blend materialise separately, and 0 full copies only with resident inputs. EC's native layer effect helper clones cached content and GPU Displace illustrates the additional upload boundary; FC's selected-track matte first renders a working canvas; PC's open-document Displace demonstrates a map copy. Those are source-backed costs of comparable peer acquisition, without imputing a shipped light-wrap implementation. |

Anchors: `plugins-effectcraft/crates/effects/src/distort2.rs:187`,
`plugins-effectcraft/crates/gpu/src/fx_distort.rs:203`, `plugins-effectcraft/crates/render/src/fx_host.rs:84`,
`plugins-filmcraft/crates/render/src/vfx/distort.rs:117`, `plugins-filmcraft/crates/render/src/vfx/blur.rs:164`,
`plugins-photocraft/crates/engine-core/src/filters_ext.rs:544`,
`plugins-photocraft/crates/algo/src/distort2.rs:79`, `plugins-photocraft/crates/algo/src/distort2.rs:146`.
Admission meters actual passes, bytes, transfers and support, including any ancestor work, before lending.

## Reach by row and native patch points

Filtered XAE/XPR/XPS using GAP1 “Recount rules”, with ranked and case blocks kept distinct and the case
IDs checked against the committed cases.tsv set for each editor. Include gap and routed-native-change rows.
Counts below are primary assignments. T-AE-003 and T-PR-010 are unknown and outside these counts.
“Addressed” means an estimate of the ceiling of first-blocker progress if the named native work qualifies.
It carries no demonstrated capability and assumes remaining row checks still have to pass.

| Package | EC/FC/PC, count | What the design supplies and what remains |
|---|---:|---|
| Peer | 17/9/6, 32 total | Up to 32 first blockers addressed (estimate). EC includes AE003, AE031 and T-AE-094; placed endpoints need U5 and actual scoped backdrops still need U6 (T-AE-089, AE010, AE068). FC PR057 depth and PR049 registration need their own profiles or algorithms; PR034, PR063 and PR065 also depend on the cut slot (both blocks). PC114 needs typed reference pixels; T-PS-019, T-PS-022, T-PS-023 and both PC101 rows still need exact Smart Contents refresh/replacement and job routes. |
| Combined | 0/17/2, 19 total | Ordinary ports alone address the input part of 2 local-asset rows (estimate), PC105 and PC122 cases, with editable adoption/local asset handling still required. No FC primary combined row closes from ordinary ports alone (estimate). FC cut slot and exact handles directly address 6 handle rows (estimate): ranked and case PR064/PR066, case PR068/PR069. Native cut-relative bundle transactions address 11 more (estimate): T-PR-011/T-PR-012/T-PR-001 and both blocks of PR020/PR021/PR022/PR023. These also need their listed panel, sound, title, overlay or backdrop work. PR063 and AE003 count under Peer. Multicam PR015 is in Analysis, with native edit work beyond its record. |
| Shared analysis | 8/17/0, 25 total | Up to 25 first blockers addressed (estimate). AE006 and PR013 both have a checked projection and safe rebake design. BeatEdit PR011 can use a typed audio-clock record with explicit marker adoption. PR015 still needs multicam edits; other rows need their declared analysis algorithms, schema, input authority and adoption. |

| Editor | Proposed native delta and first files |
|---|---|
| EC | Add stage-resolved picture leases, requested-time bounds, typed clock edges and comp-grid endpoint rendering in `plugins-effectcraft/crates/render/src/fx_host.rs`, `plugins-effectcraft/crates/render/src/pipeline.rs` and `plugins-effectcraft/crates/effects/src/lib.rs`. Admit before both renderer backends and writer paths. Store IDs/edges and table in `plugins-effectcraft/crates/project/src/item.rs`; remap on edit, comp duplicate and precompose in `plugins-effectcraft/crates/engine/src/cmd/edit.rs`, `plugins-effectcraft/crates/engine/src/cmd/project_items.rs` and `plugins-effectcraft/crates/engine/src/cmd/layer/timing.rs`; wire record stamps and key adoption in `plugins-effectcraft/crates/engine/src/analysis/frames_key.rs` and `plugins-effectcraft/crates/engine/src/analysis/camera_track.rs`. Legacy off-time helper remains a failure control until the replacement qualifies. |
| FC | Add stable slot/port payload and table in `plugins-filmcraft/crates/project/src/track.rs` and `plugins-filmcraft/crates/project/src/lib.rs`; qualify handles and atomic cut bundles in `plugins-filmcraft/crates/edit/src/transitions.rs`, `plugins-filmcraft/crates/edit/src/lib.rs` and `plugins-filmcraft/crates/engine/src/commands.rs`. Resolve isolated track/endpoint/support and gate plan/CPU/audio before shortcuts in `plugins-filmcraft/crates/render/src/vfx.rs`, `plugins-filmcraft/crates/render/src/lib.rs`, `plugins-filmcraft/crates/render/src/plan.rs` and `plugins-filmcraft/crates/render/src/audio.rs`. Use `plugins-filmcraft/crates/edit/src/multicam.rs` for angle changes and `plugins-filmcraft/crates/engine/src/masks.rs` for record publication and host projection entry. Persist the closure through project-folder/checkpoint paths (D07 Persistence and native patch order; D40 “Sibling readers and records”). |
| PC | Add stable outer filter IDs, nested occurrence addresses and a document record table in `plugins-photocraft/crates/doc/src/lib.rs`; resolve declared stages and geometry before cached filter refresh in `plugins-photocraft/crates/compose/src/render.rs` and `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs`. Keep native Displace capture distinct from the new live same-document port. Reidentify edges before refresh in `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs`, `plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs` and `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs`; serialize with the Smart Contents closure in `plugins-photocraft/crates/format/src/convert.rs` and `plugins-photocraft/crates/format/src/store.rs`. Still-image projection first; local asset adoption remains a native change. |

## Deciding fixtures

All are proposed. Check the stated behavior through the normal entry point and, for live pixels, a writer.
Use cold and warm where specified. This is a set of 9 fixtures (count).

| Fixture | Behavior to assert | Cheapest wrong implementation it rejects |
|---|---|---|
| Bind self and loop | Refuse EC direct self at Source, PR063 matte on its own transitioned track, and an indirect post-effect/record loop across a nest with time offsets. Report chain and retain former binding. | Only rejects immediate self or keys cycle detection by exact sampled frame. |
| Delete and reopen | Delete a required peer, add a namesake at the same position, then save/reopen. Final refuses and undo restores the original exact target; an intentionally unbound optional port remains absent. | Transparent/own-image fallback or name/index retarget. |
| Retime and stage | EC consumer at comp 2.00 s and 50% stretch, asks for layer time 3.96 s: comp anchor is 1.98 s. Comp-local previous frame at 25 fps is 1.96 s (fixture values). Give the peer its own stretch, keyed bounds, and distinct Source/Masked/Content colors. | Adds consumer delta to comp time, conflates stages, or returns current bounds. |
| Copy and nest | Copy consumer and peer with a copied expression referring to an internal lane, then change only the copied lane. Nest and reopen. A crossing edge without a qualified external address refuses. | Rekeys IDs or ports but leaves expression lane on the original. |
| Asymmetric cut and matte | AE003 independently keyed endpoints survive reopen. For PR063 reverse an asymmetric translucent cut and animate/reorder the isolated matte after warm render. Trim past exact handles and reject ambiguous overlapping ownership. | Stock wipe ignoring matte, double reverse, shifted track index or cloned edge frames. |
| Track projection | Retimed/offset tracked clip and independently scaled overlay, with unequal clock values and grid origins. Check expected mapped point, valid forward hold and ambiguous inverse bake refusal. | Evaluates `track.at` on overlay time or treats record coordinates as overlay pixels. |
| Partial retrack and races | AE006 and PR013 with edited, moved and deleted keys inside the affected span plus a held segment outside it. Concurrent lane edit, cancel, then a successful retrack. Verify unaffected reads, pending refusal, atomic head and undoable adoption. | Whole-lane hash skips all useful updates, overwrites a manual key, resurrects a deletion or leaks a partial draft. |
| Warm authority and validity | Affect source bytes under an unchanged ID, change stage/mask and record support independently, and revoke a live grant during export. Valid unaffected support remains reusable; dependent outputs fail or refresh. | Cache keys on ID/head alone or serves warmed output after revocation. |
| Resident budget | Count UHD peer leases, image passes, uploads/readbacks and peak scratch for displacement and light wrap. Force a nonresident or over-budget case and require re-admission or refusal. | Uncharged CPU↔GPU upload, implicit rerender/readback or budget checked after leasing. |

## Exact amendments

**D04-contract.md §1, append to Declare/Resolve rules**

> A placement saves named bindings to host-qualified occurrences. Each port declares payload, stage or
> record channel, clock basis, space and requiredness, with edge and exact or bracket sampling policies
> when applicable. A native slot may supply reserved bindings from its authored endpoints. The host validates
> scope, authority and the expanded stage dependency graph before accepting a binding or topology change.
> A peer cannot target its own occurrence or close a dependency cycle. A selected peer that becomes missing
> or denied refuses the affected output. An optional port may be deliberately unbound. Structural edits remap
> the whole closure or refuse affected links. Resolve seals actual sample and projection receipts under D40.
> A record port resolves and projects through its producer occurrence before lending a typed result.

**D06-effectcraft-r2.md §4, append to Native change; replace U5 and U18 remedy cells**

> The staged reader implements named peer ports bound to comp instance occurrences. It evaluates the requested
> stage and geometry at the resolved anchor. Source and Masked stay distinct at every instant. Peer self-edges,
> cyclic closures and broken required bindings refuse with the named port before output. Requesting the
> placement's own earlier input uses the native stack-prefix path.
>
> U5: Offer placed endpoint stages under named ports on a comp-owned placement. Each endpoint keeps its
> independent stack, time map, transform and coverage. Qualify a common comp grid for AE003 before enabling it.
>
> U18: Adopt from a shared versioned solve record. Project through the tracked occurrence and keep per-key
> provenance on the destination camera or layer. Re-solve updates only eligible generated keys in its span.

**D07-filmcraft-r2.md §3 Transition contract, append; §8 Persistence and native patch order, append**

> The track-owned transition supplies named chronological endpoint ports at the pre-transition cut. An extra
> named port may bind an isolated clip or track occurrence. Reject edges returning through this transition,
> ambiguous overlap, missing selected peers and unqualified handles before preview or writer submission.
> Apply direction once and validate temporal support on each side, including look-ahead. Multicam retains
> its source-sequence and clip-angle owners. Angle edits and linked cut bundles are native transactions.
>
> Save the typed reader bindings, document record table and required closure through every save, copy, subset
> and checkpoint path. A tracked mask result can publish a versioned record. PR013 adopts projected positions
> only over a unique valid mapping, with per-key provenance and manual ownership preserved on partial refresh.
> The live reader uses committed valid support; changed support reports Computing until verified publication.

**D22-derived-data.md §§4–5, replace foreign reader, adoption and alternative decision rules**

> A shared published analysis lives in the document record table under its logical owner. Authored controls
> and adopted keys remain on their native owners. A foreign reader saves a named typed binding to the record
> and its owner occurrence, with separate authority and schema validation. Reads take a declared anchor and
> destination space. The host resolves sample time through the producer occurrence and projects from the
> sampled grid into the destination grid. Ambiguous, missing, stale and computing support refuses live use
> and final publication. A historical preview may be marked; it cannot supply a fresh sample.
>
> Stage changed chunks privately and publish a coherent head only against the expected head and current
> inputs. Unaffected committed support remains readable. Adopt native keys in a checked transaction with
> per-key provenance. Replace or remove unchanged generated keys only within the projected update span.
> Preserve manual keys, moves, deletions and protected interpolation. Record refresh cannot overwrite them.
> A private bake is an explicit adoption route. Shared or partially refreshable links use the record table.
