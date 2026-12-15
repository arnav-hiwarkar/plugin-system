# D31 r3 · Text and type, delta on revision 2

> **Integrator note (Fable, 15 December 2026).** Task D31 r3, file written 08:28 UTC. Revision 3 of
> [D31](D31-text-type-r2.md) after [R31b](R31b-text-sound-r2-recheck.md). Reviewed in [R31c](R31c-text-r3-review.md):
> one earlier break cannot close, and case mapping refuses in a first release because no editor has a host text
> service. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task D31r3 · plugins-effectcraft 212e73e0a0af, plugins-filmcraft 9a5b06ca4b9f,
plugins-photocraft f488dbacd4bb, plugins-craft-libs 51a9d4eea55d, wordcraft 26fd9123a6e3.
Astra Medium design draft; source reading only; unreviewed.

Keep r2 except where narrowed below. All quantities are counts. Dates, pins, task and fixture IDs, line
references, versions, scalar names and key labels are identifiers. All Unicode rules and examples below
are **to verify against the standard**. No release credit follows from a paper route.

## Host ownership of identity

`map(snapshot, span, op) → [(scalar, nonempty set of source scalar indices)] | Refused`

The shared native text service computes the complete projected result privately. The guest asks for a typed
Change. It cannot submit lineage. Indices address decoded Unicode scalars in the sealed base, before display
caps or shaping. Unchanged scalars carry singleton self origins. The complement of all origin sets records
deletions. This function has no free insertions. Paste and literal splices stay on r2's separate edit path.

Capture one complete authored paragraph or one decoded cue (counts) with hard paragraph stops, including
style and language runs, old segmentation and keys, protection, payload offsets and editable tag slots.
For captions map entities to whole raw tokens, preserve untouched bytes, tags, speaker, settings and timing.
Keep line separators in context. Refuse an ambiguous projection, partial token or unsupported markup.
Bind D44's base, scope, principal and typed operations, including IME, grant and selection generations.
Use D36b's private staging discipline (plugins-home/docs/system/plan/design/D36b-wordcraft.md:230).
Here even an equal-text undo invalidates the ticket. No remapping a held request.

Pin a versioned table bundle by digest in the text profile. Include full case mappings, conditional special
casing, case properties, canonical decomposition and combining classes, composition exclusions and pairs,
algorithmic Hangul, grapheme and emoji properties. Capture effective run language, else document language,
else explicit root. No machine locale. Reject unsupported locales or mixed effective languages within a
case dependency. Operations are full upper or lower, or explicit NFC or NFD. Never chain implicitly.

* Case evaluates predicates on original context. Each expansion output carries its emitting scalar's index.
  Context consulted for a decision is separate from material provenance. A suppressed dot has no output.
* Decompose recursively with copied origins, reorder marks stably with their sets, union sets on each
  permitted composition. Thus NFC of e plus acute has both indices, NFD of é repeats its index.
* Recompute on the owner from the sealed input at apply. Check exact scalar sequence and origin sets against
  preview, in-range indices, complete source accounting including rule-backed deletions, bounds and budgets.
  Copy effective style and slot along origins. A union requires matching style, language and slot. Refuse
  lost protected content, crossed slots or order changes across incompatible runs. Escape and decode again
  to verify the output and structure. Never infer a map from matching strings or a length delta.
* Resegment the complete result. Each old grapheme nominates only its earliest logical descendant. The
  earliest old nominee wins each collision. Losing keys retire even with later descendants. Allocate fresh
  keys in logical order for unclaimed clusters. Retire orphan values, reconcile saved ranges once and keep
  exact before/after snapshots. Native typing, replace, import, cue operations and guest apply share this
  owner gate. Rendering, cache reads, undo and redo never run a second reconciliation.
* Missing trusted data, unsupported writer or failed verification means refuse the semantic operation,
  including on replay. Never downgrade it to a rewrite. Keep unrelated literal edits available. No guessed
  key transfer. Recheck authority and the entire ticket before atomic publish. Stale means Conflict with
  no history or mutation. Close PC typing coalescence around a successful Change only. Keep r2 finite fit.

| Adapter input to the service | What the pin actually supplies |
|---|---|
| EC Source Text and run intervals | plugins-effectcraft/crates/keyframe/src/text_doc.rs:418 and plugins-effectcraft/crates/engine/src/cmd/text_edit.rs:476 supply authored data and edit coordinates. plugins-effectcraft/crates/text/src/lib.rs:293 takes the first uppercase scalar for display. |
| FC graphic byte runs or decoded cue | plugins-filmcraft/crates/project/src/graphic.rs:275 and plugins-filmcraft/crates/project/src/caption.rs:148 need native scalar and payload maps. plugins-filmcraft/crates/text/src/layout.rs:342 declines expanding display caps. Plain lines lose structure. |
| PC editable layer and character styles | plugins-photocraft/crates/engine-core/src/cmd/type_cmds.rs:666 finds changed outer boundaries. plugins-photocraft/crates/text/src/layout/shaping.rs:164 guards display caps by byte length. Neither proves origins. |
| WordCraft comparison only | wordcraft/crates/engine/src/cmd/format.rs:677 resolves Turkic language and wordcraft/crates/engine/src/cmd/format.rs:861 has case data before run-level loss of detail at wordcraft/crates/engine/src/cmd/format.rs:776. No complete relation established. |

### Scope is checked before and after

Require approved context read for the whole capture and exact write scope for complete source graphemes.
Internally evaluate context over that capture. Track predicate reads and coupled edits separately. Include
the entire connected transformation of the selection, including dependent removals, composition and
reordering. Leave unrelated mappings elsewhere untouched. Refuse if independence cannot be established.
Any dependent write, key reassignment, changed outside cluster or protected span beyond authority fails
the whole request. No substring fallback, silent widening or guest disclosure of surrounding text.

Compare old and staged placements by surviving keys. A shared glyph crossing a modifier boundary is atomic.
Refuse if a neighbour outside the grant would change glyph, grouping, position or paint, unless that specific
derived layout effect was captured (for example paragraph reflow). Never move a partly granted ligature.
Offer a fresh wider selection with consent. Denied context yields a generic refusal before reading it.

Turkish lower of only I in `I U+0307` fails the grapheme boundary check. Even a scalar editor would need
the coupled dot deletion outside that write grant. With both scalars authorised and compatible, emit `i`
from I, account for the removed dot, retain the cluster key. A protected dot still blocks the entire edit.

### Eight worked edits (count)

Brackets enclose graphemes, suffixes name keys, N labels are fresh per row. Interior splices assume a
scalar-capable native writer. Semantic rows assume a verified service, otherwise refuse unchanged.

| Before | Operation | After in logical order | Decision |
|---|---|---|---|
| [e U+0323 U+0302]A | Delete e | [U+0323 U+0302]A | Keep and document. Marks retain the override even if the base vanishes. |
| [🇺🇸]A | Delete RI-U | [RI-S]A | Keep and document. Flag artwork can disappear independently of ownership. |
| [👨‍👩‍👧‍👦]A | Insert x after 👩 before ZWJ | [👨‍👩]A [x ZWJ]N1 [👧‍👦]N2 | Keep and document. Neither the joiner nor the right family duplicates A. |
| [각]A | NFD | [U+1100 U+1161 U+11A8]A | Keep. Same single unit with expanded scalar provenance. |
| [f]A [i]B | Insert x inside fi ligature | [f]A [x]N1 [i]B | Keep. B's independent delta can reappear after reshaping. |
| [a]A [b]B [a]C | Replace every a by literal aa simultaneously | [a]N1 [a]N2 [b]B [a]N3 [a]N4 | Keep and document. Both halves start fresh at each match. No semantic evidence. |
| [ß]A | Full uppercase | [S]A [S]N1 | Keep and document. Only the first S inherits. |
| [A]A [space]B [space]C [Z]D | Paste אב between spaces in LTR | [A]A [space]B [א]N1 [ב]N2 [space]C [Z]D | Keep and document. Physical left-to-right keys A B N2 N1 C D. Logical reveal shows ALEF before BET. |

Collision witness (regional indicators) — delete RI-A from [RI-A RI-B]A [RI-C RI-D]B.
Result [RI-B RI-C]A [RI-D]N1. B loses to A and cannot nominate again.

Tell authors “Reveal follows reading sequence in stored text, each override follows only its first surviving
fragment unless an earlier key wins, and literal expansions start fresh.”

## Smallest animator and common drawing contract

Follow plugins-home/docs/system/plan/design/D38-simple-base.md:329 for registration. Illustrative body only.

```text
reveal(units, local_time, rate) -> Deltas
  set opacity for each unit to visible iff unit.ordinal < revealed_count(local_time, rate)
```

Counts beyond registration and scaffold — two nonblank lines, three author concepts under r2's rule
(parameter group, timed unit input, delta result). Host counts from zero, clamps to the unit count and
reveals the floor of elapsed time times positive rate. Same package and body throughout. At bind show
title or graphic occurrence time, cue reset at each start, or PC static time zero (all hidden for this
recipe, warn before accepting a still pose and refuse a temporal binding). Caption fit remains unavailable.

Qualify a sink only on an immutable record of logical spans and keys, resolved face instances, glyph IDs,
cluster membership, visual order, line breaks, advances, anchors, transforms, clips, paint layers and
opacity. Preserve mapping through trimming, even for units with no ink. Union shared shaping clusters and
native inline groups transitively. Apply the logical-first leader's delta once after layout and native
animation, before text paint, without reflow. Keep vertical inline order and atomic tate-chu-yoko from r2.
Require whole-cluster fallback and whole colour paint or refuse. No guessed monochrome substitute.

| Sink and source | Difference and proposed outcome after qualification |
|---|---|
| EC title · plugins-effectcraft/crates/text/src/layout.rs:529 and plugins-effectcraft/crates/text/src/layout.rs:975 | Harfrust and Unicode break opportunities. Scalar fallback at plugins-effectcraft/crates/text/src/layout.rs:1265 can split a cluster. Unhinted paths at plugins-effectcraft/crates/text/src/lib.rs:64 and outline animation at plugins-effectcraft/crates/render/src/text.rs:921 do not prove colour paint. Refuse incomplete groups or colour. Native outlines can differ from FC. |
| FC graphic · plugins-filmcraft/crates/render/src/graphic_clip.rs:103 and plugins-filmcraft/crates/render/src/graphic_clip.rs:415 | Rich layout and transformed layer raster. Harfrust at plugins-filmcraft/crates/text/src/layout.rs:377, break opportunities at plugins-filmcraft/crates/text/src/layout.rs:554, unhinted outline at plugins-filmcraft/crates/text/src/render.rs:69. Allow different wrapping and mask edges from EC. Refuse unproved colour. |
| FC cue · plugins-filmcraft/crates/captions/src/burn.rs:126 and plugins-filmcraft/crates/captions/src/burn.rs:199 | Trim and wrap plain lines first, then FC shaping and unhinted mask path per line with rounded baseline. Different breaks and placement from graphics even on the same face. Keep background on base box, move outline with ink, admit halo before clipping. Refuse unsupported colour or lost payload mapping. |
| PC type · plugins-photocraft/crates/text/src/layout/shaping.rs:383 and plugins-photocraft/crates/text/src/layout/shaping.rs:458 | Parley with overflow and area flow, unhinted drawing at plugins-photocraft/crates/text/src/render.rs:447, colour and bitmap candidates at plugins-photocraft/crates/text/src/render.rs:226. Warp and layer antialias at plugins-photocraft/crates/text/src/lib.rs:153. Static hidden result here. Refuse degraded colour paint. |

Unhinted describes the cited outline branches only. No general pixel equivalence across editors. For equal
unit inputs require identical deltas. Within a sink and identical demand require equal records and matching
working pixels against a native reference painting those groups directly. Compare lossless frames before
encoding. Refuse each unqualified sink independently. None of these plugin routes is proven at the pins.

FC overlay owner plugins-filmcraft/crates/render/src/lib.rs:434 must serve Program and nested plans
(plugins-filmcraft/crates/render/src/plan.rs:296 and plugins-filmcraft/crates/render/src/plan.rs:575),
preview hits (plugins-filmcraft/crates/ui-egui/src/frames.rs:1642 layers captions live) and burn-in
(plugins-filmcraft/crates/export/src/pipeline.rs:227). Overlay exactly once. Require explicit plain timed
text for sidecar or embedded delivery, or checked burn-in for appearance. No silent downgrade or live
Upgrade Caption to Graphic transfer. Check EC preview, cache and final frames and PC canvas, refresh,
cache and flattened still against their own accepted records. A stale cache never establishes evidence.

## Rights and adoption

Proposed product policy for the font and licensing owners to confirm. No legal advice. Apply R13c's
distinction between a component licence and evidence for the exact asset and use
(plugins-home/docs/system/plan/design/R13c-licences.md:241). That review clears no font here.
Follow R13e's separation of slot input, document read and host resolution. Proposed profiles below are
restrictions on existing grants, with no new ambient catalogue access.

| Data or action | Admission |
|---|---|
| Bound animator | Host resolves fonts privately. Slot supplies unit keys, ordinals and group anchors only as needed. No additional file grant. No raw text, glyph streams or installed bytes by implication. |
| Advances and positions | Scoped document read with layout projection on the named occurrence and stage, or the same explicitly declared layout input from a bound slot. Return only used group advances and positioned glyph offsets relative to the authorised origin. Require complete in-scope groups and permitted metrics use. No arbitrary face queries. |
| Rendered coverage or colour | Separate declared raster slot for an approved occurrence and use. Check rendering rights independently. No vector fallback or automatic extraction from pixels. |
| Reusable contours | Withhold guest outlines, outline-derived distance fields, installed bytes and plugin-driven shape extraction in the first release. A future outline projection needs scoped document read plus explicit face/use approval and the gate below. Session registration grants none of these reads. |

Catalogue owner must bind digest, collection member, axes, actual fallback faces, licence evidence, allowed
use, destination and grant generation at capture, cache lookup and delivery. A replacement face needs its
own decision. Apply the most restrictive contributing result. No family-name inheritance.

For future reusable paths require valid, unambiguous embedding metadata, outline and subset permission,
and independent affirmative terms for extraction and intended onward use. Installable or editable class
passes only the embedding screen. Preview-and-print alone cannot clear reuse. Limit that class to approved
fixed print/preview workflows. Restricted, bitmap-only, no-subsetting, conflicting, unknown, missing or
malformed flags fail the proposed path screen. These conservative refusals do not determine screen-render
rights. Verify flag meanings against the standard and actual licence before enabling.

plugins-craft-libs/crates/font-catalog/src/embedding.rs:22 requires TrueType tables and allows unreadable
flags. plugins-photocraft/crates/io/src/pdf/text.rs:56 separately checks parsed permissions and outline
and subset allowances. Neither proves general reuse. Classify TrueType, CFF and CFF2 on equal terms before
checking writer support separately. Preserve stricter PDF refusals.

**Conversion receipt.** On explicit user adoption require an authorised Change and the accepted render
record digest, document revision and occurrence, local tick or static pose, stage, face stamps, binding
digest, parameters, grant generation, mapping, colour space, scale and extent. Consume final text paint
after modifiers and text deformation, before downstream layer effects and compositing. Retain downstream
operations exactly once or refuse. Show frozen frame and destination. Revalidate on commit. Refuse stale,
missing, clipped or lossy evidence. Never reconstruct from plain layout. Native owners must qualify these
routes before use with a placement.

* EC geometry at plugins-effectcraft/crates/render/src/text.rs:771 must carry source spans through to
  plugins-effectcraft/crates/engine/src/interchange/vector.rs:635. Name shapes by span, preserve ordered
  paint and hide the keyed editable source atomically. No path adoption until rights and fidelity pass.
* PC plugins-photocraft/crates/engine-core/src/cmd/type_extra_cmds.rs:388 cannot flatten distinct paints
  into a single fill. Offer separately approved exact pixels with mapping. Replace type and retire binding
  and keys in the same checkpoint, restore on undo. Hold unresolved file pixels at
  plugins-photocraft/crates/doc/src/lib.rs:497 across plugins-photocraft/crates/engine-core/src/cmd/type_cmds.rs:755.
  Only an explicit historical-pixels action can adopt those pixels. No live receipt for them.
* FC has no conversion offer here. Rights refusal never silently selects another destination.

## Coverage by task

Loaded the committed cases at ed2af48 as a set (300 distinct IDs, count). Use exactly R31b's text subset,
including shared cases, once per ID. Crosswalk experiments refine the test, never multiply cases. Whole
means every requested step has a conditional design route for an admitted input. Partial means at least a
specific useful task step. A generic string argument alone earns nothing. Count no implementation credit.

| Grade and count | IDs | Route or missing step |
|---|---|---|
| Whole · 5 | AE073 PR024 PR028 PR030 PC014 | Timed slider to formatted editable source. Import SRT or WebVTT to timed track and checked styled burn. Translate a measured full credits block on either axis with fractional motion and clipping. Format remaining graphic duration at each local tick, rebinding on trim. Apply bounded bevel, chrome, fire or glass to live type coverage, invalidated by edits. |
| Partial · 5 | AE020 AE028 AE069 AE070 AE071 | Sample placed points or animate a raster edge, read live bounds, identify words and lay out kerned runs respectively. Missing network, ordered live contour proof, background dependency, camera retiming and composition glyphs. |
| Partial · 5 | AE072 AE074 AE075 AE097 AE100 | Unit timing, cue text, row edits, sealed row substitution and spelling review. Missing complete word/line inheritance, EC timed import, network retrieval, footage batch delivery and track audit respectively. |
| Partial · 5 | PR019 PR020 PR022 PR025 PR026 | Cue projection, timed title application, title source, styled burn and editable animated text. Missing refreshable graphics, sound browser, cut transition, broadcast import and protected extrusion respectively. |
| Partial · 5 | PR027 PR029 PR032 PR062 PR070 | Entrance, lower third, title source, title pixels and labels. Missing selective trails, route animation, tracked composite, padded distortion contract and spatial graph respectively. |
| Partial · 3 | PR076 PR103 PC102 | Review authorised transcript, adopt timed word text, save guest-built font data. Missing take editing, editable graphic generation and artwork-to-font construction respectively. |
| Gap · 1 | PR075 | No footage index or shot retrieval. Query text alone does not qualify. |

Counts — 29 targets, 5 whole, 23 partial, 1 gap, 0 qualified. Relative to R31b, reserve AE028 until the
live outline/reveal experiment in plugins-home/docs/system/plan/design/crosswalk/XAE.tsv:129 passes.
PR075 loses component credit under the explicit useful-step rule. Import seams for PR024 exist at
plugins-filmcraft/crates/engine/src/captions/tests.rs:519 and plugins-filmcraft/crates/engine/src/export_tests.rs:1305.
Use plugins-home/docs/system/plan/design/crosswalk/XPR.tsv:41 and
plugins-home/docs/system/plan/design/crosswalk/XPS.tsv:114 for trim and live-edit checks.

Highest expected reach within text (design judgment, overlapping beneficiary counts, no promised closures)

* Native placed groups with checked paint and bounds (at least 7) — AE020 AE028 AE069 AE072 PR027 PR062 PC014.
* Timed editable graphic creation and cue-linked refresh (at least 5) — PR019 PR020 PR026 PR030 PR103.
* Native mapped subtitle import and row transactions (at least 4) — AE074 AE075 PR024 PR025.

## Falsifiers and owners

Ten fixture families (count), all prospective. An unexpected success on a refusal branch fails qualification.

| ID | Owner and decisive observation |
|---|---|
| A | Shared edit owner replays all eight rows including literal vs semantic expansion and the RI collision. Check exact keys, values, saved Hello range after H deletion, branch-after-undo freshness and reopen. |
| B | Unicode owner traces ß, Hangul, NFC e plus acute and NFD e plus acute then dot below. Dot moves before acute with its original index. Reject swapped origins even with correct text, missing tables and mixed-style composition. |
| C | Adapter owners try Turkish partial and complete grants, protected cue entities, ligature split authority and outside reflow. Require unchanged bytes and history on refusal, preserved tags on success. |
| D | History owners hold case across typing, undo and cue split. Conflict even if text or left cue ID survives. Successful PC typing, apply and typing undo separately. Exhausted fit fails without mutation. |
| E | Layout owners compare group records and painted pixels for marked bases, long skin-tone ZWJ family, ffi, lam-alef, Indic marks, RTL, vertical and tate-chu-yoko. Reject scalar fallback, partial opacity and lost colour layers. |
| F | Render owners compare the same reveal body through every listed sink cold and cached, nested and burned, at start and after a unit appears. PC stays hidden. Verify cue reset, halo bounds, plain-track choice and caption fit refusal. Reject double overlay and excess work. |
| G | Font catalogue and PDF owners vary collection index, substitution, TrueType, CFF and CFF2, every listed flag failure and licence use. Separate metrics, raster and path decisions. No guest paths or installed bytes even on a cleared face. |
| H | EC vector owner converts office with ffi. Name c correctly, retain hidden source and keys. Reject stale stage or lossy paint. PC owner rejects multi-fill loss, checks raster mapping, retirement and exact undo. FC refuses live transfer. |
| I | PC owner reopens with missing font. Preserve file pixels through refresh and revoke. Reject live conversion from historical cache. EC and FC label substitutes and recheck rights. |
| J | Native writer owners run edit, import, regeneration and cue split through instrumentation. Count one reconciliation per committed text edit and zero on cache or undo. Stop regeneration after manual change and reject revoked replay. |

## R31b disposition

| Text finding | Decision | Evidence gate |
|---|---|---|
| Author surface | Revised | F, clocks and sink choice at bind |
| Edit identity and saved data | Withheld pending verified origins | A–D, J, including collision and contextual scope |
| Layout and visible results | Revised | E–F, records plus pixels |
| Changes, fit and undo | Accepted unchanged | D |
| Conversion and native owners | Revised | H–I, exact stage receipt |
| Fonts and permissions | Withheld outline offer | G, independent metrics and raster decisions |
| R31 disposition | Revised | Separate release decisions below |
| Case walks and fixtures | Revised | A–J and counted task set |
| Propagation | Revised | F and J, every writer and sink |

Section counts — 6 revised, 2 withheld, 1 accepted. Separate break counts — 4 withheld, 0 newly proven.
B1 common rendering stays withheld per sink with text/render owners E–F. B2 semantic edits stay withheld
with native edit owners A–D and J even though the design now decides scope. C1 latency compensation and
C6 rendered/mix timing belong to sound owners. Withhold both dependencies here, including sound-driven
text claims. No sound redesign. B3–B6 and C5 keep r2's decisions with D, E, H and I as applicable.

Unverified — Unicode conformance and language data, face terms and flag interpretation, implementation of
origins, consumer equality, colour coverage, conversion fidelity, resource ceilings and every fixture.
No builds, execution, visual comparison, standards lookup or legal clearance.
