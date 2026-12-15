# D31 · Text and type (revision 2)

> **Integrator note (Fable, 15 December 2026).** Task D31-r2, returned by 08:12 UTC. Revision 2 of
> [D31](D31-text-type.md) with a complete edit rule for grapheme identity. Reviewed in
> [R31b](R31b-text-sound-r2-recheck.md): semantic identity and outline access are blocked; no editor exposes the
> origin relation the rule needs. Revision 3 is running. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D31-r2 · Sol Medium draft, revision 2, not reviewed; source reading only.
Pins: plugins-effectcraft `212e73e0a0af`, plugins-filmcraft `9a5b06ca4b9f`, plugins-photocraft
`f488dbacd4bb`, wordcraft `26fd9123a6e3`. Committed design at `ed2af48d7617`, font-catalog evidence at
`a7dccb62a088`. Dates, section labels, case IDs, table tags and revisions identify inputs. Quantities below are
counts or estimates. Every guest route and fixture below is proposed. Execution count is zero.

## Author surface

Use D38 “The guide” and “An undoable structured edit” for scaffolding. Bind a text evaluation or a scoped
command. The host supplies permission UI, tickets, segmentation, layout, preview and history. These signatures
illustrate the contract. Scoped edit grants carry a reason shown at Enable, as in D38.

```text
wave(units, time, amplitude, period) -> Deltas
  offset each unit along the line normal by amplitude * sin(phase(time, unit.ordinal, period))
typewriter(units, time, rate) -> Deltas
  set opacity to visible when unit.ordinal < revealed_count(time, rate)
upper(edit: Edit<Text>) -> Change
  edit.change().case(Upper, DocumentLanguage)
fit(edit: Edit<Text>, box, min_size, max_size) -> Change
  edit.change().fit_box(box, min_size..max_size)
```

These are fixed tasks for the count. Count distinct author concepts beyond entry registration and body
scaffolding. Count ordinary parameters as a group and the required target and access as a group. Include the
same scoped authority in both command comparisons. The revision 1 counts are reconstructed from its §§3.1, 3.3
and R31 “What a first author meets.”

| Task | Revision 1 (count) | Revision 2 (count) |
|---|---|---|
| Wave | 3 · parameters, time and units input, delta result | 3 · parameters, time and units input, delta result |
| Typewriter | 3 · parameters, time and units input, delta result | 3 · parameters, time and units input, delta result |
| Upper case | 3 · scoped text, window-to-string casing, rewrite transaction | 3 · scoped text, case operation with locale policy, Change |
| Fit to a box | 5 · parameters, scoped text, layout boxes, break/size proposals, transaction | 4 · parameters, scoped text, fit operation, Change |

Wave and typewriter use the same package and body on EC titles, FC graphics and visible FC caption cues after
the adapters qualify. EC uses title occurrence time. FC graphics use graphic occurrence time and each caption
cue starts its own clock at cue start. PC type layers supply fixed time zero (counted origin), so a wave can
give a static pose and an all-hidden initial reveal remains all-hidden. A temporal offer is unavailable on PC.
Case has the same body on all three editors, including supported caption payloads. Fit has the same body on EC
titles, FC graphics and PC type. FC captions lack an independently editable type box and size per cue in the
current model. The first offer refuses fit on captions, with the reason shown in the command UI.

### Entry kinds retained

These are typed binding profiles over Evaluation or Change, as in D39 “Request model and evidence.”

| Binding | Author result and host duty |
|---|---|
| (a) Text units, a motion modifier profile | One batched pure Evaluation (count), with logical units, time, seed, layout and ordered deltas. Start with transform and opacity. Colour mixing on a compatible paint profile is optional. A separate qualified EC hook for `time_offset` samples the native animator prefix at shifted time, never the guest stack recursively. FC and PC refuse that hook. |
| (b) Styled source | Evaluation returns a bounded styled fragment from sealed data, params and time. Preview shapes that value. Adoption commits ordinary editable text and a provenance record through Change. User edits to adopted text mark it **Edited** and stop updates from that binding until explicit relink or regeneration. Missing guest shows the committed text. |
| (c) Text command or checker | Read an authorised text window or layout summary, return a checked Change or transient findings. Case and fit use host operations. Expert helpers can read scoped cluster boxes and use typed range edits. Findings expire on revision change. |
| (d) Raster effect with text geometry demand | A declared, admitted input at a named layout and modifier stage. Bounds, vector outlines and raster coverage have distinct profiles. Use vector paths for compatible outlines and raster for effects on rendered colour. |
| (e) Font session tool | Host panel and scoped commands for catalogue queries, checked temporary registration and user-picked file output. The editor keeps requested face references. See Fonts. |

Remove modifier substitutions, per-unit variable-axis deltas and discretionary ligature splitting from the first
offer. Source and Change already handle text replacement, with resegmentation and layout as necessary. Keep
native axis support and optional word/line projections independent of the first grapheme profile. A word spanning
wrapped lines gives a logical selection range, without a shared transform across its pieces in the base profile.
The starter input carries placement-local time, logical ordinal and count, key, anchor, line normal, visual
position and draw-group membership. Transforms use typed text-local distances and a host-provided pivot. Missing
delta entries take the identity transform and full opacity. Validate membership, unique indices, finite supported
values, bounds and output demand before painting. Shaping and wrapping are shared across animation frames while
layout inputs stay fixed. Deltas never change advances or reflow. Keep stage-local evaluation off the UI path.

No caller gets arbitrary host calls in Evaluation. Render or layout caches include exact source/layout identities,
actual font instances, semantic profile, binding pin, grants, params, time and relevant output demand. A failed
evaluation is visible as such. Preview may show clearly labelled plain or historical appearance where allowed.
Affected delivery requires a successful route or an explicitly adopted rendition.

## Edit identity and saved data

Memory rule, **to verify against the standard**: use extended grapheme boundaries, including extending marks,
emoji joiner sequences and the Indic conjunct rule, with a pinned Unicode segmentation version. The host versions
its segmentation and case mapping with the document profile. A version upgrade is an explicit migration with the
same reconciliation and snapshot rule. UTF-8 offsets and code-point indices are revision-local coordinates.

Store an opaque `CharId` on each grapheme in committed text. A key belongs to the unit, independent of the
first scalar, font, line wrap, style and glyph count. The host owns key allocation and the per-key records within
each placement. Values are opaque to the host, but their key fields are typed and indexed. The SDK does not offer
a durable raw-ID map inside opaque plugin data. Randomness uses placement seed and key, while logical ordinals
are computed for the current snapshot. Publish validates that every saved record has a live owner. Snapshot
history owns earlier keys and values. A restored key is the original key, and fresh allocation cannot reuse keys
across abandoned redo or in-flight snapshots.

The native edit primitive builds provenance from surviving source slices and typed replacements. Segment the
result before assigning keys. For each old grapheme, nominate the earliest resulting grapheme containing a
surviving scalar or a host-verified continuation of that source. If several old graphemes nominate the same
result, the old logical-first wins. That result keeps the winning key and its values. Other result graphemes
receive fresh keys with default values. This also fixes a split beside a merge in the same edit. Retire losing
keys and remove their records in the same native transaction. The host reports removed overrides where an edit
discards them. No derived copies, hidden live records, or retargeting to neighbouring unrelated text.
This cleanup runs even if the guest is missing or disabled.
If a stored profile cannot be interpreted, hold its binding and refuse edits that would invalidate its records
until the user can resolve or remove the binding. Never continue with a dangling keyed record.

Reconcile in logical order over source intervals. Preserve untouched key runs and update indexed records for
affected keys. Begin a segmentation rescan at a verified upstream boundary and extend it until segmentation
state and unchanged suffix agree. A joiner or a run of regional indicators can require additional context
(memory, **to verify against the standard**). Charge that work, and use full-scope segmentation where needed.
No fixed character radius. Layout-only changes never run identity reconciliation.

| Native or plugin edit | Key and saved-data result |
|---|---|
| Insert at a boundary, or within a unit through a legal native edit | Keep every surviving unit by provenance. A new standalone unit starts fresh. A mark that joins an existing unit shares its key. A split keeps the key on the first surviving resulting unit. A join uses logical-first among the old contributors that nominate it. |
| Delete first scalar, last scalar, or interior scalar | If the unit still contributes text, its key follows the first surviving fragment, including a leading-mark deletion or deletion of the base before retained marks. An interior deletion can split a conjunct. Deleting the entire unit retires the key and values. A deletion that joins neighbours uses the merge rule. |
| Explicit one-for-one grapheme replacement | Treat the new grapheme as the old unit's continuation, even if every scalar changed. Validate the intended source and result sizes against segmentation after the splice. Neighbour merges still follow the common rule. |
| Whole-text rewrite with only a string | Preserve the longest identical grapheme prefix and then the longest nonoverlapping identical suffix. The changed middle is new. An identical rewrite is a no-op. Use a typed edit when correspondence matters. Ordinal equality and an ambiguous text diff confer no lineage. |
| Paste or duplicate | Incoming units receive fresh identities, including repeated paste in the same document. Any boundary fusion can inherit only from live destination text. Plain and rich paste carry text/style. An explicit native object duplicate may copy supported placement values through a fresh key map. |
| Find and replace | Freeze nonoverlapping matches in the base snapshot and apply together. Unchanged matches stay put. A one-unit to one-unit match preserves its key. Other replacement text is new unless a typed operation provides proven lineage. Untouched text between matches keeps its keys. |
| Case change | Apply pinned locale-aware casing to full contextual text with a source-to-result span map, restricting changes to scope. For an expansion the first output grapheme takes the source key. A contraction follows the merge rule. `office` to `OFFICE` keeps every key, and `ß` to `SS` keeps the key on the first S. |
| Normalisation | An explicit host Unicode operation carries origin spans through decomposition, reordering and composition. Canonically equivalent output preserves the key where a unit still corresponds. Expansion and contraction use the same rules. Ordinary reads, typing and reopen do not normalise silently. |
| Undo and redo | Restore text, style, identity table, saved values and placement from the authoritative snapshot. Undoing a split restores the exact earlier values and has no entry for its newly issued key. Redo restores the accepted result without a guest call. |

Case and canonical equivalence rules are **to verify against the standard**, including contextual mappings and
Turkish dotted and dotless i. The command uses the resolved text or track language, or Unicode default casing
when absent. Normalisation defaults to canonical form for that explicit command. Compatibility rewriting needs its
own intent and follows the same origin accounting. When the host cannot produce a checked map for a promised
semantic operation, that operation fails atomically.

**Words and ranges.** Lines, words, paragraphs and runs can be queried as layout or text projections. A durable
word selection such as R31's `Hello` example uses a host-owned range over member keys, owned by the placement
through D19, with endpoints reconciled over all surviving contributions, including both sides of a split.
Snap outward to resulting grapheme boundaries. Endpoint insertion stays outside unless fused into a member
grapheme. An insertion between surviving endpoints goes inside. This keeps the saved red override on `ello`
after deleting H. Complete removal retires the range and its value. No lexical word at a different position
inherits it. Layout line ordinals and shaping clusters carry no durable records. Words with dictionary
requirements need a qualified segmenter or an explicit approximate label.

Persist committed text and its keys together through native save and reopen. Seed legacy text before offering
durable overrides. Each independently authored source value, including a held keyframe, has its own identity
domain. A plain temporal Evaluation of an uncommitted generated fragment has evaluation-local keys and cannot
receive durable overrides. Editing or adopting a committed fragment uses the same reconciliation. Interchange
without an authenticated identity mapping imports fresh keys and carries appearance only where the format allows.

## Layout and visible results

- **Large graphemes and B1 marks/emoji.** Segment first and choose fallback for the whole grapheme. The
  family 👨🏽‍👩🏽‍👧🏽‍👦🏽 contains eleven scalars (count) and gives one unit (count). The modifier sends
  a delta for the whole unit without shipping its string. A Change or source can carry the whole UTF-8 sequence.
  Enforce total bytes, segmentation and shaping work and output quotas. Over-budget text fails the request
  with a named reason, without truncating, splitting, or modifying the document. If no face can shape the
  grapheme in the qualified route, draw a missing-glyph placeholder for the whole unit and show the diagnostic.
- **Shaping.** The host draws an indivisible group for the transitive union of shared shaping clusters and
  explicit native inline groups. Group metadata identifies member keys and its logical-first leader. Apply
  the leader's delta once about the group anchor. Other members stay addressable for edits and saved data.
  A typewriter using logical ordinals reveals all of a ligature together. An expert variant may stagger on
  drawn-group ordinals. In `office` with an ffi ligature, the c still has its own key. In Arabic lam-alef,
  the effect moves the required form together. In `क्षिति`, the reordered vowel sign travels with its
  conjunct. These shaping examples require pinned engine and font fixtures.
- **Colour glyphs.** Transform and opacity act on the rendered glyph's full paint, including COLR or a bitmap,
  when the adapter can render it. A strict outline or outline-SDF demand refuses the whole requested input
  when a coloured glyph is present, with the face and offending span named. A bevel author can request the
  raster effect route over the composed coverage or colour. A host without colour support either resolves a
  qualified complete alternative for the cluster with a visible substitution indication or shows the
  whole-unit placeholder. A partial paint graph is a failure. Bounds-only queries remain valid.
- **B4 direction.** Logical ordinals always follow source order. Visual order is a pair of line in block
  progression and draw group in increasing physical inline coordinate. Horizontal lines are top to bottom
  and groups are left to right after bidi. Vertical columns follow the declared writing mode's column
  progression and groups are top to bottom. Use layout progression, then logical rank to break positional
  ties, from base layout before deltas. For example, a right-to-left vertical layout starts at the
  rightmost column. Horizontal RTL therefore has reversed logical versus visual order on an RTL run.
  Tate-chu-yoko is an indivisible group with shared visual position and delta. Its internal glyph order stays
  as shaped. Path and warp use the pre-placement layout order. Unicode bidi assumptions are **to verify against
  the standard**.
- **B3 missing fonts.** Keep the requested face and keys. EC and FC can show a labelled deterministic fallback
  layout; drawn counts may change. Missing and substituted are distinct resolution results. Delivery using a
  substitute requires explicit acceptance and pins the actual faces used. Any unqualified route stops with
  a named dependency. PC with file pixels keeps its pixel cache and TySh intact and holds the live binding.
  Show “Original pixels · font missing” and disable fit, outline conversion and other plugin edits that would
  force rerender. Resume after a verified exact resolution or explicit Resolve Missing Fonts adoption. PC
  without saved pixels can show a labelled fallback preview with the same delivery rule. Passive reopen and
  plugin enablement never adopt pixels. Historic pixels can be explicitly retained or rasterised as such.

## Changes, fit and undo

Use committed D04 “Two kinds of request, one life cycle,” extended by D39 “Structured edits, change”
and D36b “The edit-transaction rule.” Start with strict
conflict. An identity key can survive a document edit while a calculation on the earlier layout is stale.

- Capture a host-issued ticket for the action on the owning path. Bind document incarnation, monotonic base
  revision, target text owner and permitted ranges or insertion points, operation scope, input/evidence stamps,
  protection and tracking policy, IME/session context, cancellation and consumer generation. Bind the acting
  principal to the initiating user intent, the entry and package digest, with the grant generation. The
  caller sees the typed scope and snapshot. The ticket and revision proof stay host-owned.
- Read only that projection under the matching scoped grant. Selection, a cue, or an explicit owner grant
  confers exactly that scope. Other layers, headers, notes, hidden stories and preedit require their own
  eligible scope. A text command can read its authorized window and produce a bounded native edit.
  Evaluation receives only declared inputs. Replay rechecks current scope, intent and authority.
- Fit uses a style-size grid bounded by the request and host budget. In a private draft, test candidates
  from largest to smallest with native shaping and wrapping at the requested box and final quality.
  Set the requested box and scale run sizes uniformly from the base to preserve ratios. Target a captured
  authored text value and editable box and style fields. Refuse implicit mutation of other keyframes, track
  style or a generator's transient result. Fit succeeds at the first candidate that meets
  extents and overflow tests, including actual height. Report the applied sizes. No implicit soft breaks, no
  pixel scaling, no monotonicity assumption, and no resizing outside scope. For a path or another target
  without a representable box, a missing layout dependency, no fitting candidate or exhausted work, report
  the reason and leave history alone.
- Check typed operations, permission, actual diff including indirect effects, work bounds, preconditions and
  evidence stamps. On the commit path atomically recheck them and apply once. A changed base is `Conflict`
  even if keys still resolve. Revocation is denial and cancellation invalidates the ticket. No clamping or
  silent retry. User can reinvoke on a fresh snapshot. An empty diff creates no history. A later remap profile
  would require validated anchors, unchanged evidence and identity of reviewed results. It has no offer here.
- Record principal and ordinary native result in the accepted history transition. Where tracking applies,
  keep plugin attribution separate from user edits and enforce native protection. Undo/redo restore exact
  snapshots. An undo to equal text still advances the live revision. A PC type session remains untouched
  on refusal. During active preedit or invalid draft, refuse with “Finish composing text.” On successful
  publish, close the typing coalescing group, insert a separate plugin checkpoint, then start a fresh
  typing group on the new snapshot with reconciled carets. Subsequent typing and type-session undo cannot
  cross the checkpoint. A valid staged draft must first settle as native typing, before capture.

This resolves the layout helper's design block. The offer still needs an adapter and tests. WordCraft can reuse
scoped Change, range reconciliation and the conflict rule through its native session command path
(`wordcraft/crates/engine/src/session/run.rs:164`). Its own story, protection and tracking adapter determines
which edits it can offer. It needs no render placement or pixel ticket for a command.

## Conversion and native owners

**B5 conversion.** Conversion is explicit adoption of checked text-stage output at a captured revision, time and
output demand. The user sees the frame or fixed pose, the destination kind and what becomes frozen. Shapes
adopt representable ordered contours and paint, with new native shape IDs. Rasterisation adopts the checked
pixels and their local mapping. Use D36d “Geometry result and admission” for validation and accounting. A shape
operation that cannot carry colour, opacity, spatial appearance or an active effect accurately refuses and can
offer a separate rasterise action. An unavailable binding or stale render cannot silently bake as successful.
Only an explicit historical-pixels action can adopt the preserved PC cache while the live placement is held.

Keys and values have no destination on new geometry or pixels. Their visible effect is baked to the extent
accepted by that operation. EC Create Shapes from Text retains the hidden editable source and its placement and
keys, and the new shapes have independent identity. PC conversion replaces the type record, removes its live
binding and key records, and keeps them recoverable in undo. Notify the user. A later retyping or tracing
operation starts fresh. FC has no equivalent type-to-shapes or rasterise-text offer here. Upgrade Caption to
Graphic is a different native operation. The initial plugin route must refuse transfer of live keyed caption
effects to graphics until its identity, timing and paint mapping qualify.

| Owner and source at pin | Native patch and boundary |
|---|---|
| EC text model and engine · `plugins-effectcraft/crates/keyframe/src/text_doc.rs:418`, `plugins-effectcraft/crates/engine/src/cmd/layer/contents.rs:250` | Project Source Text to scoped text, wrap all writers in shared reconciliation with native style mapping and snapshot storage. Expand layout queries from the same layout used by the renderer. |
| EC text and render · `plugins-effectcraft/crates/text/src/layout.rs:1265`, `plugins-effectcraft/crates/text/src/lib.rs:282`, `plugins-effectcraft/crates/render/src/text.rs:771` | Grapheme fallback, source-span and group metadata, stable positions before transforms, one plugin batch at the declared animator stage. Keep native animator behavior for existing projects. Thread captured geometry into all qualified picture routes. |
| EC vector and engine · `plugins-effectcraft/crates/engine/src/interchange/vector.rs:638`, `plugins-effectcraft/crates/engine/src/interchange/vector.rs:659`, `plugins-effectcraft/crates/engine/src/cmd/create.rs:183` | Today the glyph index indexes filtered scalars, so an ffi ligature can name the later c group “f” (source inference). Carry each placed glyph's logical span in the evaluated source, including after native substitution. Name each emitted group from its actual source span, using a deterministic suffix for siblings with the same span. Preserve native paint order, skip empty contours and keep source hiding in the same edit. |
| FC graphics and text · `plugins-filmcraft/crates/project/src/graphic.rs:275`, `plugins-filmcraft/crates/render/src/graphic_clip.rs:103`, `plugins-filmcraft/crates/render/src/graphic_clip.rs:415`, `plugins-filmcraft/crates/text/src/layout.rs:490` | Put grapheme keys into authored text snapshots, keep byte-run style mapping native, shape with group provenance and add bounded per-group drawing. Route graphic layers and caption overlays to the same modifier evaluator and placed-group painter. |
| FC captions and engine · `plugins-filmcraft/crates/project/src/caption.rs:122`, `plugins-filmcraft/crates/project/src/caption.rs:148`, `plugins-filmcraft/crates/engine/src/captions.rs:720`, `plugins-filmcraft/crates/captions/src/burn.rs:116` | Bind a modifier at the visible caption track. Each cue projects its decoded text payload with stable keys. Carry spans through trimming, wrapping and line layout. Apply deltas before per-group raster coverage and outline. Admit conservative transformed bounds including halo, then clip at the declared frame. Keep the native cue background tied to its base box and preserve timing. Caption changes use exact cue scope. |
| FC consumer owners · `plugins-filmcraft/crates/render/src/lib.rs:434`, `plugins-filmcraft/crates/render/src/plan.rs:296`, `plugins-filmcraft/crates/render/src/plan.rs:575`, `plugins-filmcraft/crates/ui-egui/src/frames.rs:1646`, `plugins-filmcraft/crates/export/src/pipeline.rs:227` | Drive Program, nested, cache/preview-hit and burn-in paths. Where a route cannot invoke the checked overlay, refuse the affected output with track/placement named. Sidecar and embedded-text captions preserve text and timing, never per-character visual animation. Preflight warns and asks for explicit plain captions or burn-in. |
| PC text and type engine · `plugins-photocraft/crates/text/src/layout.rs:140`, `plugins-photocraft/crates/text/src/lib.rs:153`, `plugins-photocraft/crates/engine-core/src/cmd/type_cmds.rs:755`, `plugins-photocraft/crates/engine-core/src/cmd/type_edit_steps.rs:40` | Extend native grapheme layout with the shared group projection and bounded deltas. Separate accepted live rendition from file-original preserved pixels. Gate refresh on resolution and authority. Route case/fit through the native edit path and seal the typing boundary. |
| PC conversion and preservation · `plugins-photocraft/crates/engine-core/src/cmd/type_cmds.rs:1442`, `plugins-photocraft/crates/engine-core/src/cmd/type_extra_cmds.rs:388`, `plugins-photocraft/crates/engine-core/src/canvas_geom.rs:390` | Adopt checked pixels or representable ordered contours and paint, retiring the placement atomically. Current shape command builds a path with a single fill (count). Refuse what that representation loses until expanded. Keep private native payload with keys and inputs. PSD TySh cannot express the live modifier. Preflight an explicit appearance export or preserve a qualified editing attachment. |

Caption markup tags, settings, speaker data and transport escapes are native structure. Count decoded visible
characters, including entity expansions, with a source map into the payload. Case uses plain text with context,
then serialises changed text safely back into editable spans while keeping tags and metadata intact. Refuse an
edit whose replacement cannot preserve a crossed markup boundary or an unsupported cue's representation. A cue
split that duplicates payload generates fresh keys for the duplicate. A split or merge that moves text uses exact
source slices and transfers records with those keys. New separators are fresh. Without proven correspondence use
the rewrite/deletion rule and report losses. The track binding evaluates each live cue independently. A job
holding a cue ticket across a split gets `Conflict`. Cue data access for transcription and sidecars is a
separate timed-text profile, with no need for a second modifier body.

The native histories are at `plugins-effectcraft/crates/engine/src/history.rs:29`,
`plugins-filmcraft/crates/engine/src/lib.rs:386`, and `plugins-photocraft/crates/ops/src/lib.rs:34`.

## Fonts and permissions

Use a host-owned face-resolution and rights service. Bind the requested face and the exact resolved face,
including collection member, version or digest as available. A substitute never inherits consent for the
request. Catalogue descriptors and layout metrics may be scoped session metadata. Rendering uses native
faces internally. Installed file bytes have no guest offer. A signed package font needs declared rights and
validated data. For a guest-built font, `fonts.session` grants temporary registration of supplied bytes,
under native parse and resource limits. Save a guest-built file only through the user's scoped destination.
No system install or network activation. Losing a session font follows the same missing-font rule.

For any host export of reusable outline data, including guest outline input for a named target, apply the same
face rights predicate to every contributing face and the actual requested use. The first outline offer uses
PhotoCraft PDF's subset eligibility floor: recognized installable, preview-and-print or editable embedding,
outline permitted, subsetting permitted. Reject restricted, bitmap-only, no-subsetting, and undecidable rights.
An allowed flag class alone conveys no redistribution or arbitrary reuse right. Apply narrower known licence
terms and grant, and refuse when that use has no established authority. In particular, preview-and-print
permission alone does not authorize general guest reuse or editable shape extraction. A guest outline offer
can start with explicitly cleared package or user-authorized faces and must still pass the floor. Offer
native rendering or an authorized rendered output where its use is allowed. Do not synthesize an outline
through a second guest API or expose a font-wide SDF atlas from denied faces.

| Native owner and evidence | Proposed responsibility |
|---|---|
| Shared font catalogue · `plugins-craft-libs/crates/font-catalog/src/embedding.rs:22` at `a7dccb62a088` | Current TrueType subset helper requires glyf, loca and head, and handles missing/truncated permission data permissively. Split out a format-neutral exact-face rights classifier. Keep format support in the encoder. A valid CFF/CFF2 face can pass rights and still require a different writer. |
| PC PDF writer · `plugins-photocraft/crates/io/src/pdf/text.rs:56`, `plugins-photocraft/crates/io/src/pdf/text.rs:96` | Current independent ttf-parser check uses permissions, outline and subset flags on actual used faces. Migrate to the shared classifier, preserve restrictive outcomes, and keep PDF representation checks local. Gate any difference on the same cross-format fixture, including absent or malformed rights. |
| Native font resolution · `plugins-effectcraft/crates/text/src/fonts.rs:415`, `plugins-filmcraft/crates/text/src/fonts.rs:444`, `plugins-photocraft/crates/text/src/lib.rs:192`, `plugins-photocraft/crates/engine-core/src/cmd/type_extra_cmds.rs:1006` | Validate font data, distinguish requested versus resolved face and publish actual face stamps. PC owns original pixel retention and replacement consent. The kit owns grant recheck and every guest-facing font port. |

The stated flags describe a proposed product gate. OpenType embedding flags and distribution terms need
verification against the standard and applicable licences before authorizing any new export or outline route.

## R31 disposition

Each row addresses a distinct text finding. The section verdict references identify the affected parts of
revision 1. “Accepted with change” means the concern stands with the implementation below. Caption-only
findings from R31 C5 are included where they affect this chapter.

| R31 finding | Disposition | Decision or owner and deciding check |
|---|---|---|
| §1 / §6.1 §1 native evidence and citation sample | Accepted | Source claims limited to native seams. |
| §1.1 / §6.1 §4 reuse claim and CFF | Accepted with change | Common predicate split from encoding, PDF parity fixture. |
| B1 decomposed marks keep identity | Accepted | Shared grapheme projection, F-A. |
| B1 per-scalar fallback can split joiners | Accepted with change | Grapheme fallback, F-D. |
| B1 substitute cap excludes the long family | Accepted with change | Drop modifier substitution. Typed source/edit accepts the whole admitted grapheme, F-D. |
| B1 colour data has no outline meaning | Accepted with change | Whole-glyph paint or a typed refusal, F-D. |
| B1 FC graphics need per-group drawing | Accepted | FC text/render, F-I. |
| B1 captions need a second body under revision 1 | Accepted with change | Shared placed-group route proposed, F-I. |
| B1 PC evaluation has static time | Accepted | Static pose and explicit temporal-offer refusal, F-I. |
| B2 stable when typing elsewhere | Accepted | Provenance plus durable keys, F-A. |
| B2 first scalar and Hello word lose keys | Accepted with change | Retain on surviving fragments and reconcile saved range, F-A. |
| B2 pasted IDs can collide | Accepted with change | Destination-local allocation and no imported keys, F-B. |
| B2 uppercase rewrite loses all keys | Accepted with change | Host case operation with lineage, F-C. |
| B2 helper has no ticket | Accepted with change | Strict Conflict, bounded whole edit, F-F. |
| B2 EC projection and separate native adapters | Accepted | Scoped Source Text seam and common command body, F-F. |
| B3 EC and FC fallback alters drawing | Accepted | Keep keys, label actual resolution, F-E. |
| B3 PC cache loses file pixels | Accepted with change | Hold modifier and block auto-adoption, F-E. |
| B3 substitute might inherit font access | Accepted with change | Rights bound to actual resolved face and exact intended use, F-H. |
| B4 RTL / required shaping holds | Accepted | F-D exercises the group, including native required forms. |
| B4 vertical order and tate-chu-yoko undefined | Accepted with change | Physical inline order and atomic native group, F-D. |
| B5 conversion ends derived keys and placement fate unclear | Accepted with change | Retain EC source, retire PC type records, snapshot recovery, F-G. |
| B5 EC glyph group naming defect | Accepted with change | Carry actual logical spans through placed glyphs, F-G. |
| B5 bake stage and PC pose unknown | Accepted with change | Explicit checked post-modifier text result, F-G. |
| B6 all hosts snapshot; F1 expects absorbed state | Accepted with change | Exact snapshots, retire live records, F-A and F-F. |
| B6 PC folds plugin and typing history | Accepted with change | Native coalescing boundary on accepted apply, F-F. |
| C5 stale cue job after split | Accepted with change | Cue-scoped ticket and Conflict, F-I. |
| C5 caption markup and entities | Accepted with change | Mapped payload with checked structure, F-I. |
| §4 identity independent of position / D19 linkage | Accepted with change | Host-owned keyed placement values and ranges. |
| §4 principal on every change | Accepted with change | Bind principal at capture; record at commit and in tracked revisions. |
| §4 replay keeps consent | Accepted with change | Replay reacquires authority and scope, F-F. |
| §4 / §6.1 §3.2 adopted text overwritten | Accepted with change | Pause regeneration on user edit, F-J. |
| §4 text read scopes | Accepted with change | Scoped text capability and projection, F-F. |
| §5 removals: discretionary split, absorbed, word pieces, axis deltas, installed bytes and substitute | Accepted | All absent from the base offer. |
| §5 scope retained: time offsets, source, helpers, geometry, font tool and stable keys | Accepted | Expert offset stays EC-gated; each kind has a typed binding. |
| §5 case locale, length and tags | Accepted with change | Locale-aware semantic edit and mapped caption payload, F-C and F-I. |
| §6.1 §§2.1, 2.3 unit vocabulary and scripts | Accepted | Keep projections and indivisible shaped groups. |
| §6.1 §3.5 session font tool | Accepted | Temporary registration and scoped file output. |
| §6.1 §6 walks | Accepted | Keep coverage and first missing seams below. |
| §6.1 §7 first-scalar and emoji fixtures | Accepted | F-A and F-D pin the failure. |
| §6.1 §8 checkpoint | Accepted | Qualification remains conditional. |
| §6.1 §4 new rights claim | Open | Font catalogue and PDF owner run F-H with actual CFF/CFF2 and TrueType faces and review distribution rights. |
| B1/B4 cross-engine rendering qualification | Open | Text/render owners run F-D and F-I for consumer parity and bounded draw work. |

Disposition totals: 15 accepted, 25 accepted with change, zero rejected, 2 open (counts). The frozen cases
set contains 300 distinct IDs (count). Case references below and from R31 §5 were checked for membership.

## Case walks and prospective fixtures

- AE072 needs the qualified EC time-offset prefix and persisted keys. Wave exercises the shared starting
  profile. AE070 adds scoped text, word boxes and native structural edits. AE069 needs declared live bounds
  at the correct stage, not a read of an arbitrary peer.
- AE097 needs sealed table input, typed text adoption, overflow and host Job delivery. PR030 needs styled
  source on FC graphics. Neither a raster counter nor a native-only command proves either case.
- PR024 can consume qualified burn-in. PR103 and PR019 also need an authorized transcript-word read and cue
  change, outside the animator. PC014 can use a raster effect over approved rendered coverage. PC102 needs
  shape reads, generated font bytes, scoped output and temporary registration. System install stays unavailable.

| Fixture | Expected result and cheapest wrong implementation it rejects |
|---|---|
| F-A · Marks, first scalar, saved range and split undo | Delete the combining dot in decomposed Ệ. Delete the base in an Indic conjunct with surviving text, then exercise an interior split. Delete H of a red saved `Hello` range. Assert exact undo and redo, no ghost copy. Reject deriving identity from the first scalar or snapshot restore plus an absorbed record. |
| F-B · Edit provenance | Insert a mark, merge then split graphemes, paste the same rich fragment twice, find-and-replace separated matches, then rewrite with unchanged outer runs. Check uniqueness, defaults, retired keys, branch-after-undo and save/reopen. Reject copy-by-ID or positional rekey. |
| F-C · Semantic transforms | `office` uppercase, Turkish dotted/dotless i, ß expansion and canonical compose/decompose. Check expected output and exact surviving-key/value mapping. Reject whole-string rewrite and casing independent of context. |
| F-D · Placed groups | Use the long ZWJ family with skin tones and a face capable of its whole paint. Run fallback, color raster transform, strict outline refusal, RTL lam-alef, vertical tate-chu-yoko and an over-budget unit. Reject scalar fallback/cap, silhouette masquerading as outline, or screen-x order in a column. |
| F-E · Reopen without a face | PC imported original file pixels and TySh remain equal on reopen and enablement. Hold live output, then resolve explicitly and rerender with unchanged keys. EC/FC fallback shows a badge and actual face stamp. Reject cache replacement by fallback on load. |
| F-F · Fit and Change race | Compare committed fit with its checked preview. Race user typing, undo to equal text, revocation and IME. Verify zero partial history on refusal and distinct PC typing/plugin/typing checkpoints. Try an out-of-scope read and a replay without grant. Reject stable-key-only validation or merged undo. |
| F-G · Adopt appearance | Convert an animated EC `office` and a PC type pose. Assert c group name, time, ordered paint and source survival in EC, retirement plus undo in PC, and refusal of unrepresentable color. Reject glyph-index naming, base-layout baking or stale cache adoption. |
| F-H · Font rights and representation | Give TrueType, CFF and CFF2 faces equivalent permission classes. Exercise restricted, bitmap-only, no-subsetting, unknown flags, absent/malformed data and substituted collection faces. Compare classification with PDF route decisions and check raw bytes stay inaccessible. Reject a glyf gate or permission transfer by family name. |
| F-I · Same package, caption parity | Run the same body on EC and FC titles and a marked-up FC cue through Program/cache/nesting/burn-in, then on static PC. Case changes visible text without touching tags and a cue split conflicts with a held ticket. Reject plain-overlay bypass and raw markup as text. Compare work and peak bytes to host admission. |
| F-J · Adopted styled source | Adopt output, hand-edit it, change generator inputs, remove the guest and reopen. The saved text remains Edited until explicit relink. Reject auto-regeneration overwriting hand edits. |

## Propagation

- **D04 revision 3, “Structured edits, change” and consumer census.** Add the scoped text operations and
  strict revision profile, text layout and font evidence, atomic key/value reconciliation, and a text
  evaluation demand with complete group/paint coverage. Record each bake and caption consumer.
- **D15 revision 2, “Gesture protocol and atomic change” and “Overlays, drafts and preview.”** Keep fit preview
  private. Finish through the same Change and publish check for a panel, command, or gesture. Add composition
  and typing boundaries plus accessible Conflict, Edited, held-font and conversion status.
- **D06 §§2, 6, 8.** Add Source Text projection, all native writers, modifier prefix and actual source-span
  conversion. Qualify frame/layer exports and outline conversion independently.
- **D07 §§1, 2, 8, 9.** Add same-profile graphics and cue placement, text payload mapping, nested and cached
  caption consumers and burn-in. Keep sidecar loss explicit and caption fit unavailable in this offer.
- **D08 §§2, 3, 4, 8.** Add text-stage rendition provenance, missing font hold, scoped Change and separate
  typing undo, conversion adoption, PDF rights reuse and layered-export preflight.

Implementation order is native identity/edit invariants, then checked layout and rendering, then conversion and
delivery consumers. Per-call and cumulative limits must cover segmentation, face resolution, shaping, private
fit layouts, geometry, transfers and downstream painting. Reject excess before publish. The batch interface
bounds call count to one per admitted placement evaluation (count), including for a long title. For a title of
2,000 units (count), illustrative packed records of 64 input and 32 output bytes each (estimates) imply about
192 kB per evaluation (estimate). This excludes transport copies, layout, caches and painting. If render is
steady at 30 evaluations per second (estimate), that is about 5.76 MB/s (estimate) for those records alone.
Measure full cost on each adapter, including output expansion from transforms. No throughput
or latency target, interchange mapping, or existing plugin capability is claimed from this draft.
