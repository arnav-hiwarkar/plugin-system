# Motion operations recounted against the two API chapters

12 December 2026 · Independent design review at `436f928` in plugins-home

For the current assessment see [D127–130 and the worked examples](motion-contract.md).
Keep this review as the before column.

**193 of 234 operations have a route in the document design. Of those, 17 conflict with the SDK.**
That leaves 176 routes with no direct contradiction found, 36 incomplete contracts and 5 exclusions.
The [earlier check](ae-ops.md) credited 229. The 36 changes come from requiring a way to make the input,
address the intended instance or recover the identity the [census](../ae-ops.md#1-operation-census) requires.
Even a complete route here still needs an advertised offer, a generated binding and a working adapter.

## What counts

I scored each whole operation once, including both directions for “Both”. I used the census's **Stable ID**
column for the logical object being edited. Reopening can issue new handles. A caller must still be able to
identify that object. A field is identified by its saved owner and schema key. A keyframe can move within
a field. Its time alone cannot identify it.

- **C · 176 compatible routes.** A named read, typed field and edit, or generated host command describes the
  outcome. I credit [document-api.md](../../document-api.md) for the family details delegated by
  [sdk.md](../../sdk.md) §§7.1, 7.5 and 7.7. SDK silence alone does not prove a contradiction.
- **D · 17 disputed routes.** The document chapter has a route but an explicit SDK signature, result or
  access rule disagrees. [D51](../../decisions.md) gives the SDK authority over author signatures.
- **P · 36 partial routes.** A required step is unresolved even using the document chapter. This grade takes
  precedence over SDK disagreement.
- **R · 5 refused or deferred.** The core intentionally omits these powers. No further wholly missing row found.

These are contract counts. **Zero operations verified in an app.** I checked the two design chapters,
[spine](../../00-spine.md) and relevant decisions, including D51, D57, D60, D67, D70–72, D94, D98 and D102.
I did not inspect any vendor SDK or source, launch an editor, compile an SDK or test a host offer.

## Full disposition by census ID

Ranges include both ends. Section references without a prefix point to the document API. For a detailed
positive route by ID, read the corresponding [earlier check row](ae-ops.md#rows-with-a-gap-before-the-edit)
or its [second table](ae-ops.md#rows-covered-before-the-edit) with the corrections below.

| Area | C | D | P | R | Governing routes |
|---|---|---|---|---|---|
| Project (29) | P01–P05, P08–P10, P12, P13, P15–P29 | P06, P07, P14 | P11 | — | §§2–3, 5, 7.1 project slots, §8 project and media operations, §10 media metadata and broker. SDK §§7.2–7.3, 7.7–7.8. |
| Composition (20) | C02–C11, C14–C20 | C12, C13 | C01 | — | §7.1 composition fields, nested layers, copies, markers, guides. §8 precompose and viewer. SDK §§5.12, 7.3. |
| Layer (30) | L01–L11, L14–L22, L24–L28, L30 | L12, L13 | L23, L29 | — | §7.1 layer initializers, transform, stack, clocks, matte, styles, fragments. §8 source replacement and capture. SDK §§7.3, 7.5, 7.7. |
| Property (17) | V01–V10, V12–V17 | V11 | — | — | §§2, 5, 7.1 schema, child slots, references, split axes, draft fields and §9 selection. SDK §§7.2–7.3, 7.7. |
| Key (19) | K02 | K03, K04 | K01, K05–K19 | — | §§2–3, 7.1 ordered curves, tie rule, interpolation, ease, list edits and §9. SDK §§7.2–7.3, 7.7. |
| Expression (15) | X01, X02, X04–X07, X09, X11, X13, X14 | — | X03, X08, X10, X12, X15 | — | §7.1 eligibility, authored plan, base evaluation, samples, grammar and typed bindings. §8 bake and restore. SDK §§5.8, 7.7. |
| Shape (14) | S01–S04, S06–S11, S13, S14 | — | S05, S12 | — | §7.1 shape contents, gradients, scope and topology. §7.4 vector buffers and §8 shape commands. SDK §§5.4, 7.3. |
| Text (11) | T01–T05, T07, T08, T10, T11 | T06 | T09 | — | §§7.1, 7.5 styled fragments, runs, layout, animators and §8 face replacement. SDK §§5.7–5.8, 6.6, 7.7. |
| Mask (9) | M01, M03–M09 | — | M02 | — | §7.1 masks, feather samples, tracked geometry, point curves and existing pins. §8 mask tracking. SDK §§7.3, 7.5, 7.7. |
| Effect (9) | F02, F03, F05, F07–F09 | F04 | F01, F06 | — | §7.1 effect slots, controls, parameter schema, codec, menu and masks. SDK §§5.2, 7.2–7.3, 7.7, 12. |
| Template (9) | G01–G04, G08, G09 | — | G05–G07 | — | §7.1 control slots, eligibility, origins and overrides. §8 publish, restore, promote and export via SDK §7.5. |
| Scene (8) | Z01–Z08 | — | — | — | §7.1 depth, transform, camera and light initializers, optics, active camera, material and extrusion. SDK §§7.2–7.3, 7.7. |
| Audio (4) | A01, A02, A04 | A03 | — | — | §7.1 sound and channel gains, §8 conversion, §10 samples. SDK §§7.6, 7.8, 13. |
| Queue (19) | Q01, Q03–Q16, Q18 | Q02, Q17, Q19 | — | — | §7.1 frozen rows, ordered outputs and status, §8 versioned edits, control actions and encoder hand-off. SDK §§7.4–7.5, 7.10. |
| Application (12) | O01, O02, O05–O07, O12 | O04 | O03 | O08–O11 | §§5, 8, 10 history, preferences, commands, files and swatch decoder. SDK §§7.3, 7.5, 7.8, 12. |
| Interface (9) | U01–U06, U09 | — | U08 | U07 | §§9–10 interaction, host profile and preview. SDK §§5.10, 5.12. |

To reproduce the totals, expand each range within its letter, concatenate the sixteen rows and group by column.
The area counts in order are 29, 20, 30, 17, 19, 15, 14, 11, 9, 9, 9, 8, 4, 19, 12 and 9.
C + D = 193. C + D + P = 229. With the five exclusions that gives 234.

The largest judgment call is key identity. If the host preserving an internal key is enough, **15 rows**
move from P to C (K01, K05–K16, K18–K19). That gives **208** document routes and **191** compatible routes.
K17 still lacks a way to construct path data. The operation column measures work per action separately
from the stability requirement. A keyed text or mask property can have a durable owner even when its
individual keyframes lack a saved reference.

## Why 36 routes are partial

Line numbers refer to the reviewed revision. These are the smallest counterexamples I found.

| IDs | Where the route stops | Contract needed and proof to request |
|---|---|---|
| K01, K05–K19 (16) | §§2–3 and 7.1, lines 97–110, 137–138, 355–358, 831–879. The host retains the logical key. `save_link`, `resolve_link` and page pinning take node identities. Keys expose `KeyId` and no conversion to a node, saved key or comparable durable token. `keys_set` returns unit. | Offer inert key references bound to owner, field and key generation, with checked re-resolution. Pin key handles or keep them valid through staging. Retime a key, insert another at its former time, undo, reopen and recover the intended key. Reject a deleted key replaced at the same tick. |
| X03, X08, X12, X15 (4) | §7.1, lines 801–813 and 1007–1086. The chapter requires instance paths for evaluated reads. `PropertyRef::Existing` carries owner and field. `Binding::Input` adds clock and offsets but no instance path. `evaluated` and `sample` take only times after choosing the property. Only some probes, including colour, identify the instance. | Carry the admitted instance path for property inputs and evaluated reads. Sample two occurrences of one nested composition with opposite time maps and different overrides. Copy one occurrence, rename the other and verify all three results. |
| S05, S12, M02 (3), also K17 above | §§3, 7.1 and 7.4, lines 433–437, 947–954 and 1336–1365. `ContourValue` exposes an immutable buffer. A vector edit accepts `Geometry`. SDK §5.4 gives `PathsMut` to a Processor. The session has no checked builder or writer to turn edited anchors into a fresh contour value. The grammar's `path_build` is inside expressions. | Define session creation of a contour from local anchors, relative handles, closure and topology evidence. Use it for both static and timed writes. Rotate a feathered mask's first anchor and verify the shape and feather positions after reopening. |
| C01, P11 (2) | §§2, 5, 7.1 and 10, lines 292–296, 732, 768 and 2135–2136. Duration needs a `Time` with a clock. The new composition has a read-only clock. The placeholder gets its source clock only at commit. A `Made` cannot read either from the captured snapshot. | Accept an exact duration with an explicit rate in each initializer or allow a typed draft clock. Create a fractional-rate composition and placeholder in one edit. Reject inexact conversion before either appears. |
| L23 | §7.1, lines 783–788. The test for a remappable layer is presence of a fixed slot in the schema. All layer roles have the same `motion.layer` type. §2's `child_slot` checks permission to create a child, while the switch itself materializes this fixed child. | Expose a per-layer switch eligibility read. Compare eligible footage with a control layer in the same snapshot. On first enable, inspect both seeded endpoints. On re-enable, retain the authored curve. |
| L29 | §8, `animation.capture` returns an inert `FragmentRef`. The instruction to persist it has no matching local template insertion, encoder to a staged writer or reopen operation for that reference. | Provide one host-owned save and lookup route. Capture selected fields, restart, remap to an unrelated layer and apply once. |
| X10 | §8, `animation.bake` returns a record id through a ticket. `animation.restore` needs that id. There is no query from a property to its current bake record after the ticket and session disappear. | Expose the current record through the property's authored state or a checked lookup. Restore after reopen, and reject a conflicting edit to a baked key. |
| T09 | §7.1, `motion.text_expression.amount` accepts an expression but no binding supplies the current text unit, unit count or incoming selector result. SDK §5.7 supplies per-unit inputs only to a separate Processor. | Define the selector evaluation context and order. Stack two selectors on a line of text and show different amounts for its first and last units. |
| F01 | §7.1, `catalogue(Effect)` gives offered types. Missing is a way to distinguish an installed but disabled or incompatible effect from an uninstalled one. | Either narrow the requirement to offered effects or publish an admitted inventory with availability state. Keep the host in charge of enablement. |
| F06 | §7.1, the opaque descriptor is read-only but `tx.set_value` is allowed for compatible replacement. §§2 and 5 give no separate replace permission or way to discover it for a read-only field. | Publish a codec-specific adoption operation and its availability. Prove same-owner adoption and rejection of incompatible data. Preserve unknown bytes without decoding. |
| G05–G07 (3) | §§7.1 and 8 define edits on an override id. No rule creates one for a freshly published control on an existing instance, or identifies linked and detached state. Restore and promotion need master and instance revisions without saying whether these are `Node::revision` values. | Specify when each override is created, what inherits, how a first write detaches it, and how restore and promotion relink. Publish after two instances exist. Override just one, then restore or promote with a stale master. |
| O03 | §8 exposes a catalogue and statically negotiated operations. A menu lookup cannot run an arbitrary command number. | Document the narrower approved workflow. Let the user choose among declared bindings. Keep raw dispatch unavailable. |
| U08 | §9 and SDK §5.10 store a user's command and arguments. §9 says an entry can read its own bindings, but supplies no query, durable button id or result containing the saved arguments. | Provide an entry-scoped binding read. After restart distinguish two buttons for the same command with different arguments and refuse a stale target. |

## The 17 SDK disagreements

Each row here has a route in the document chapter. Some disagreements affect spelling alone.
Others change what the caller can safely do.

| IDs | Document chapter | SDK and consequence |
|---|---|---|
| P06, V11, K04 | §§5, 9 require `select(domain, edit, targets)` with replace, add or remove. | §7.3 line 2933 omits the edit argument. Deselecting one target cannot safely be emulated by replacing a filtered selection. |
| K03 | §7.1 line 854 and §16B return `Page<KeyTarget>` with curve identity and neighbour links. | §7.7 line 3104 says `Page<Key<T>>`, which omits the curve and neighbours and assumes one value type for a mixed selection. |
| C12, C13 | §7.1 lines 1139–1147 use `Deep(CopyOptions)` and an explicit rewrite policy. | §7.3 lines 2938–2945 expose a unit `Deep` for owned children. A nested composition is a reference edge. No argument specifies how to follow it or keep an expression on the original. |
| L12, L13 | §7.1 makes the parent read-only and supplies a compensated or local `parent` edit. | §7.5 line 3010 links `common::PARENT` directly, without a pose choice. §7.3 also limits `link` to nonnullable references. |
| P07 | §10 allows `relative_source` under a folder grant. | §§7.8 and 12 exclude paths. Explicitly distinguish a display-only relative name from file authority. |
| P14, O04 | §7.1 takes `FileRef` by value in `relink`. §10 calls `pick_folder(filter)`. | §§7.7–7.8 show `&file` and `pick_folder()`. Both workflows are present. Pick one signature for each. |
| T06 | §7.5 resolves a saved face id as exact, missing or substituted and lists installed faces. | §6.6 resolves a query to a font handle or error. Authors cannot infer substitution from a display name or matching result. |
| F04 | §7.1 projects declared public effect parameters and links. | §12 excludes reading another package's placements. Specify which public host-owned parameter fields a document grant may see while keeping private state sealed. |
| A03 | §10 puts `samples` under `media.read`. | §7.8 permits `OwnFrames` on a bound input. §13 question 4 explicitly leaves audio coverage unresolved. The route with `media.read` works on paper either way. |
| Q02, Q17, Q19 | §§7.1, 14 return a draft queue id, accept `batch_row` and attach a frozen stamp to events and receipts. | §7.10 lines 3263–3286 return unit, omits the batch token and delivers only row id and event. Progress and failure have no payload. Two runs on the same row cannot be distinguished from these events alone. |

## Positive routes and limits on the count

- **P09, P15, P24, P25.** §10 takes ordered brokered files and checks interpretation. §8 delivers a reduced
  copy with optional sources and proxies. A save to a chosen file is credited through `project.save-copy`.
  It leaves the active project's save target unchanged.
- **V03, V15–V17.** §2 checks child admission. §5 resolves a fixed child after a switch. §7.1 uses a
  `DraftRef` to key or bind it. `save_link` covers a persistent child node. L23 concerns the earlier question
  of whether a particular layer can enable the switch.
- **K02, L22, S11.** Ordered key scans break nearest-time ties toward the earlier key. Signed playback
  covers reverse source time. No assumption about automatic reversal of all other keys. Explicit ordered
  input lists preserve an operator's legal scope. A move leaving a forward reference must fail.
- **X09, X14, M09.** Sampled baking can reject failed or fallback values before writing keys. The host grammar
  describes path operations independently of the smaller SDK §5.8 function signature. Existing admitted pins
  can be driven. Arbitrary native mesh construction is outside this row.
- **Q03–Q16, Q18.** Credit applies to the proposed §8 host offers. A frozen read can coexist with a versioned
  patch on an idle row. External encoding needs a host-reviewed integration that reports outcomes.
- **U06, U09.** A focused canvas can receive owned keys. `PreviewSource::Item(NodeId)` supports a library item
  already admitted by the host. A bare `FolderRef` listing alone supplies no such node.
- **O08–O11, U07.** Shell execution, raw sockets, arbitrary scripts, scheduled scripts and external global
  bindings stay outside the core. Timers, typed macros and app shortcuts cover different operations.

## Manual checks

Read 12 December 2026. These establish user-visible behavior. They give no evidence of private script calls.

- **L22–L23.** The [time controls guide](https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/time-stretching-and-time-remapping/time-stretching-time-remapping.html)
  describes two initial keys, reversal of layer keys and reversing keys independently. These are separate tests.
- **S09–S11.** The [shape operations guide](https://helpx.adobe.com/after-effects/desktop/drawing-painting-and-paths/shapes-and-shape-attributes/shape-attributes-paint-operations-path.html)
  ties the set of repeated paths and paint to order within the group. Include paint when checking a move.
- **T09.** The [text animation guide](https://helpx.adobe.com/after-effects/desktop/animating-text/text-animation/animating-text.html)
  describes per-character evaluation, a unit index and count, and the previous selector's result.
- **X09–X10.** The [Rubberhose manual](https://battleaxe.co/rubberhose/docs/power)
  describes disabling live expressions and deleting all path keys on reversal. Selective restore is an
  additional census requirement.
- **G05–G07.** The [instance editing guide](https://helpx.adobe.com/after-effects/desktop/motion-graphics/essential-properties/essential-properties.html)
  describes relinking after either operation. Promotion can include animation and expressions, and affects
  other linked instances. Merely changing a scalar on the master proves less.
- **Q06–Q07, Q19.** The [batch rendering guide](https://support.dataclay.com/templater/content/how_to/output/rendering_versioned_video_in_a_batch_process.htm)
  shows separate settings and output choices, a row range and a filename prefix. It does not establish
  version-bound receipts.

## Order of repair

1. **Key and selection identity.** Fix the typed reference and lease rules first. K01 is required by ten of
   the twelve census scenarios. Test a selection crossing a page boundary, a hidden neighbour, undo and reopen.
   SDK §7.2's `Named` example puts a `NodeId` into a plain projection despite D57. Replace it with a handle
   page and pin retained targets. Show how §16B retains key targets across pages.
2. **Draft and instance addressing.** Resolve clocks, per-layer eligibility, instance paths and copy policies.
   Generate both chapters' signatures from the same schema. Include `child_slot`, `tx.child`, saved links,
   selection domains and nullable links in SDK §§7.2–7.3. Compile the same examples against the generated API.
3. **Jobs and render correlation.** Add the §8 host `JobTicket<T>` and status read to SDK §§5.10 and 7.5.
   Its existing `JobHandle` belongs to a package Job. Generate a single request, stamped event envelope and
   output receipt. Retry a row with two outputs, deliver the earlier completion last, and reconcile after reconnect.
4. **Editable animation data.** Supply the session contour builder, selector context, fragment storage and
   bake lookup. Test a keyed path with unequal topology and a mixed-style text run in a copied composition.
5. **Template and effect boundaries.** Define first override creation, linked state and review on promotion.
   Resolve the inventory and sealed-value rules, the audio grant, and the remaining broker and button differences.
   Keep deliberate exclusions visible. Do not add raw process, script, network or command-number access.
