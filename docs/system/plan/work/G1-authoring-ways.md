# G1 · What survives the next edit?

**Decision · keep X9.** A node editor, a template containing that native graph and a builder used as a graph canvas can edit the same definition. That is **three restricted uses out of six ways** below, by design. No four-way lossless round trip is demonstrated. A panel needs its own layout and action source. A host field can hold an expression intact. Neither turns the enclosing program into graph edges. Keep `Plan` as a read-only view of one request. Leave the shared `Recipe` decision to Q17. [X9](../README.md) · [Mosaic comparison](S1-ir-challenge.md#decision-test)

**Freeze consequence · require more identity than Q16's outer frame.** A macro can target a layer without any placement. An expression can lose a parameter while its placement survives. Require exact saved links, stable lane IDs, retirement and checked remapping wherever the first kit writes those references. The document and persistence chapters already specify these ingredients. Add refusal tests and an explicit recording contract. Keep the four-field frame unchanged. A host without durable links must withhold replay against fixed objects. [Identity](../../document-api.md#identity-and-structure) · [Lane evolution](../../persistence.md#3-parameters-and-state-evolution)

## Six ways

**Paper** references use plugins-home `77350c29cb37`, paths relative to `docs/system`. Each row in [G1-matrix.tsv](G1-matrix.tsv) gives chapter lines, a pinned **source** seam, a falsifier and a null control. They apply to the same row here. **Hypothesis** covers the fit judgments, blocker calls, proposed additions (H) and unrun tests. A seam identifies where to integrate. It establishes no working API 4 route.

A round trip saves, closes, reopens without the original author project and makes the next edit. Keep typed identities, binding rules, inactive choices and editable structure. Equal pixels today are insufficient. Packing another language as opaque bytes preserves that file but gives the graph editor no way to make its next edit. A regenerated view counts only if the graph determines all of its author choices.

**Source · CLI baseline.** Every tooling need below is **new at the kit pin**. In plugins-craft-extensions `7c9c70be34e1` the `crates/` tree contains only `ext-core` and `ext-store`. The read-only archive `68bd8c3e27f5` has `new`, `build`, `check`, `pack`, `render --compare`, `bench` and `dev` (crates/cli/src/main.rs:20–42). Its templates are listed in crates/cli/src/new.rs:95–106. These are historical commands. The API 4 templates, offer checks, test harness and reproducible packing below are proposed work. The TSV marks the archive counterpart separately in every row. See [W10](W10-base.md) lines 21–22 and [G3](G3-author-loop.md) at `603fc57` lines 60–71 and 84–95.

| Way | Stored form | Editable after save | Round trip through host graph | SDK | `craft-ext` needs | UI | Permissions for this use | First kit blocker? |
|---|---|---|---|---|---|---|---|---|
| Rust SDK code | Rust project, package, pinned placement | Project source separately. Lanes in host | No. Retain a reference to code | `Entry`, `Params`, `Raster`, `Graph`, `kernels` | New · Graph and kernel scaffolds, build, offer check, test, pack twice | Inspector and plan viewer | None beyond supplied inputs | Yes, planner and distinct kernel |
| Line scripts and expressions | Tagged text or `ExpressionPlan` with grammar, bindings and base track | Text, source links and keys | No for programs. An expression survives as a field | Later `command` with `scripts@1`. Host `authored`, `set_expression`, pure `expr.function` | New · Offer check. H grammar and broken links | Review script source. Edit expression with diagnostics | `document.read` for reads, `document.edit` to set, `media.read` for colour samples. None for pure inputs | No, retain field identity now |
| Node graphs | Native nodes, ports, edges, layout and pins | Topology and bindings | Yes within host. Kernel remains external | `MaterialNode`, `Ports`, `kernels`, `nodes`, `ports`, `connect` | New · Node scaffold, kernel and offer checks. H edge edits | Native canvas. H repair missing node | None for supplied inputs. Guest rewiring uses `document.read` and `document.edit` | No, keep typed signatures and pins |
| Recipes and templates | Native `asset.template`, preset values or nested data | Fork graph or edit applied values | Yes for native graph template. Values alone lose topology | `asset.preset`, `apply_preset`, later `Compound` | New · Asset pack, schema checks, pack twice. H fork test | Library, merge or replace, native editor | None for host apply. `common::OwnData` for bound session apply | Yes for presets only |
| Recorded macros | Ordered `asset.macro` steps, typed args, answers, stops and conditions | Steps and targets | No. Result omits choices and order | `command`, `save_link`, `resolve_link` | New · C3110/C3111 and `host.macro_(id).run()` | Record resolved answers. H show target mode and stale step | None for macro. Recheck each condition and command including `document.read` and `document.edit` | No, require exact links before recording |
| Visual drag-and-drop builder | H native graph plus panel and action source | H reopen canvas and widget tree | H yes for canvas only | `Params`, later `View`, `Ui`, `ui.bound`, `ui.panel`. H `missing:builder-source` | New · Multi-entry scaffold, offers, semantic tests. H reproducible generation | Stable keys, accessible slots, inert restore, protected review | None for layout. `common::OwnData` for own bound changes. `document.read` and `document.edit` for other reads and edits. `ui.replace` for replacement | No, protect consent and places now |

“Blocker” means the proposed first proof candidate needs that author path. D1 also includes the pure `text.checker`. All later capabilities required for replacement still gate that host's cutover. D1-core.md:48–65 and S2-core-challenge.md:11–15 are proposals. Keep the package-wide registry check. A genuinely newer panel schema can raise the entire floor. Use a separate compatible artifact for an older reader until the change in S2:45–54 qualifies.

The interpreter in tooling.md:1756–1774 is conditional on O4. Keep it off render and audio threads. A host expression grammar, compiled `expr.function` and a user script have different owners. A session using tracked input frames needs `common::OwnFrames` on the actual binding and `common::OwnData` to write its own track data. An extra layer read needs the relevant `media.read`. None of these routes enables guest network. See permissions.md:123–127,154,191–214 and RULES 16. The optional mask used below is a stress case outside D1's single-source proof.

## Two observations that change the tests

### A chain can lose meaning before a request exists

**Measured · scratch only, 13 December 2026 UTC.** I copied [C2](../probes/c2-recipe/) unchanged to the G1 cache and added one public-API test there. All eight existing tests and the witness passed offline with three build jobs. Formatting and Clippy with warnings denied passed. This measures C2's symbolic evaluator, no host rendering.

Start with this text. In a second copy add `in=#src` to the blur.

```text
chain 1
param radius px 24.0
input source
input mask optional
step src read input=:source
step soft blur radius=px($radius)
```

1. Parse both. Each survives `print_chain` and a fresh parse. The two chains differ, yet `Chain::lower` gives **equal Recipe values**, even before sorting. It fills in the omitted input from the preceding image (src/lib.rs:484–513). The original test compares chain text and output equivalence separately (tests/round_trip.rs:99–113).
2. Insert `step gate mask_if_bound coverage=:mask` before the blur in each source. Lower again. Both new graphs survive recipe print and parse. Set radius to 40 px and scale to 0.5. Unbound mask gives equal results at 20 px.
3. Bind the mask. The implicit chain now blurs the masked source. The explicit chain still blurs the raw source. A reader of the original equal graphs cannot infer which edit to make. This is a difference in dependencies even if the two texts had identical formatting.

**Hypothesis.** A canonical line editor over a graph can deliberately define every input as fixed. It would be a view of the graph. To preserve both behaviors, store predecessor intent and authored order, and specify how a canvas rewire changes them. That still leaves script loops, commands and side effects outside this grammar. Keep S1-ir-challenge.md:28–37's lag, probe and forward-label failures in the comparison.

### A saved number can select a different layer

**Measured · extracted resolver, one passing scratch test.** From plugins-effectcraft `c365cc90aa69` I compiled the function bodies for `digits_id` and `resolve_layer` (crates/engine/src/cmd/params.rs:108–113,117–131) and `Comp::layer` (crates/project/src/comp.rs:237–239) with Rust test doubles for the layer structs and JSON strings and unsigned numbers. This exercises the lookup branch, not the command dispatcher or a running macro.

| Fixture in list order | Saved name “Hero” | Numeric argument 2 | Exact LayerId(2) |
|---|---|---|---|
| 2 Hero, 99 Spare, 101 Third | 2 | 2 | 2 |
| Rename 2 to Subject and 99 to Hero | 99 | 2 | 2 |
| Delete 2 | Not tested | **101** by ordinal | Missing |

**Source.** `layer_p` also uses current selection for an omitted layer (params.rs:134–146). `find_fx` can convert a missing effect UID into an ordinal (cmd/effect.rs:314–327). `set_layer_name` changes the label (cmd/layer/switches.rs:153–170). `Project::alloc` uses one counter for layers and properties (crates/project/src/item.rs:220–225). Undo swaps project snapshots (crates/engine/src/session/edit.rs:146–178). This calls for an undo-branch test. It does not prove live ID reuse.

**Hypothesis · replay contract.** Resolve author-friendly selectors at recording. Store one of two intentions. A fixed object uses the host's inert `SavedNode` bound to lineage, kind and generation. A deliberately contextual step stores a typed argument such as current selection with required kind and cardinality. Expose that choice before export. A shared macro cannot carry a fixed link into another lineage and silently acquire a target there. Require explicit rebinding or stop. Never send a missed fixed key back through the flexible command parser.

Store the qualified command identity and version, argument contract, question IDs, schemas and eligible answers. For plugin commands require an exact implementation binding or explicit reviewed conversion if its meaning changes. This last rule needs specification for standalone macro files. Never record handles, approval, private data without retention rights or picker authority. Check enabled dependencies and re-resolve the current scope at each step, including conditions. A stale step makes no edit. Do not promise rollback of earlier committed commands. See document-api.md:81–106,2373–2388, permissions.md:740–755 and persistence.md:729.

**Hypothesis · expression control.** Bind a dependent radius to a second placement's public parameter. Rename its label and reopen with the old digest. The link follows the same placement and parameter and responds to a changed key. Install a new digest that removes the lane and adds a same-label decoy. Installation leaves the old pin intact. On explicit upgrade report the dependent occurrence and require repair or detach before accepting a broken live link. Keep the retired track. Undo restores pin, source and keys together. A compatible ID rename requires an explicit mapping in that draft. Missing dependency diagnostics preserve source and type. Do not treat an absent lane as a missing function with a usable bake. See persistence.md:40–46,546–598 and document-api.md:1117–1148,1164–1174.

## What the first kit must leave possible for a builder

**Hypothesis · design constraints.** Freeze the contracts in the first column. The editor, palette, layout file grammar and generated code can follow later.

| Frozen surface protected | Constraint and observable check | Paper or source at the pin above |
|---|---|---|
| SDK schema, wire registry and offer | Generate the palette, typed pins, units, defaults, ranges, optional inputs and output roles from the same definitions as SDK checks. A missing offer disables a block with a reason. Building a headless package from the same inputs must reach the same verdict. | compute.md:443–444, sdk.md:501–507,1481–1505, tooling.md:526–542,900–908 |
| Placement and link codec | Give generated fields explicit IDs independent of Rust field names, labels, positions and list indices. Bind the generated inspector and later custom controls to one host lane. Preserve hidden defaults, retired tracks and opaque bytes. Copy with a checked remap or refuse. Undo followed by a new copy must never reuse the discarded ID. | sdk.md:503–507, persistence.md:546–589, Q1A-preservation.md:156–174 |
| Package, entry pin and dependency checks | Persist verified implementation identity, profile and required output bindings. Distinguish an optional editor from a required kernel. With code absent keep the graph editable where safe, mark the affected node and refuse the required output without a valid allowed rendition. Disable a required sibling before staging and demand no publication. | D1-core.md:472–486, S2-core-challenge.md:15,49–54,61–95 |
| Asset boundary and reproducible tools | Use the native graph as canvas source. Keep panel layout, order, labels, bindings and action targets as author project data. Generate ordinary supported entries. Regeneration must preserve stable IDs, report errors on the originating control and pass the new API 4 `check`, `test` and `pack --twice` checks. Reject unsupported hand edits to generated output with a diagnostic. Never run project code to index an asset. | sdk.md:3199–3212, tooling.md:314–323,515–518,718–731,1094–1098, S1-ir-challenge.md:20–21 |
| Compute wire and host draft | Keep disconnected branches, layout, references and ordered edits outside the request. Validate the final draft against its base before a single undoable adoption. Reject stale or cyclic rewires without a cook. Show the admitted plan read-only. | compute.md:316–330, document-api.md:1948–1971, S1-ir-challenge.md:13,19 |
| Mount and saved workspace | Keep a place key separate from node, widget and placement IDs. Restore an inert missing tab before dock reconciliation. Use explicit widget keys for generated repeats. Reorder two controls and check focus and accessible names still follow their targets. Do not revive a grant from layout. | ui.md:70–74,169–182,444–449,1104–1108, plan/LEDGER.md:235 |
| Edit transaction and authority | A binding is a typed target, never a permission. Check the displayed target, document, selection, mount, current grants and independent action generation at commit. Undo and redo cannot revive a queued drop. A successful drag changes one lane once. Cancel changes nothing. | ui.md:144,169–186,627–635, permissions.md:104–111,191–205 |
| Trusted presentation and input, X33 | A generated panel cannot choose global z-order or draw approval. Try an oversized tooltip and a deferred floating child over Allow. Fence pending gestures and assistive actions across windows. Require unobscured host pixels and matching semantics, exclusive input and one fresh host activation. If isolation fails, issue no grant. A disjoint inert panel can remain. | ui.md:1593–1612,2246, P1-authority.md:100–132 |
| Text and shortcuts, X43 open | Design for proposed Rule K. Host owns keystrokes, shortcuts, preedit and drafts. A panel gets committed values. End composition on foreign commands and refresh. Withhold guest text fields until `undo_chord_during_plugin_field_preedit` passes in each host. A stale commit cannot overwrite the undone value. | plan/README.md:35, C3-ui-seams.md:120–145,206–223 |

Two details still need agreement before a compatibility promise. The example `EntryPin` in persistence.md:141–147 lacks the implementation field proposed by D1. The [stub](D1-stub/src/negotiation.rs) at lines 169–189 models path, variant, profile and depth. Its candidate has no live sibling set. S2's disabled-sibling witness is a reason to check the full dependency set at use and settlement. A builder must not infer authority from successful static binding.

## What would overturn each verdict?

**Hypothesis · one distinguishing observation per way.** Compare an independently edited control with the reopened artifact. For negative claims require the same editable distinction without the original source, a hidden side file or an embedded copy of the program. Positive claims fail on a single lost distinction. The last column describes a do-nothing implementation on the positive leg.

| Way | Observation against this verdict | Null outcome |
|---|---|---|
| Rust | Two planners agree on preview and differ in an inactive final-quality branch. From the same preview graph recover and edit the correct final branch of each, then get the two distinct expected final outputs. | Final output remains the source. |
| Lines | After graph-only reopen, inserting the bound mask still separates the two C2 inputs exactly as above. | Both blurs behave alike. |
| Nodes | Swap compatible inputs, save, remove the custom kernel and reopen. Losing either the swapped port binding or the exact leaf identity refutes structural preservation. Restore the pinned implementation to verify changed output. | Original wiring and output survive unchanged. |
| Templates | Edit one internal edge of a writable fork. A reopened pinned instance also changes despite unchanged overrides. | Fork keeps its original edge and pixels. |
| Macros | Record a fixed-layer edit and a selection-relative edit with identical starting targets and results. After graph-only reopen rename the target, give its old name to a selected decoy and recover both replay behaviors. Only the fixed run must change the original. | Neither layer changes. |
| Builder | Recover two distinct reading orders and button targets from the same effect graph alone, then activate each and change only its intended lane in one undo step. | Neither lane changes and there is no undo step. |

**Source · app boundaries.** The matrix uses EffectCraft's `run_effect_stack`, `panel_body` and inspector path from W05-effectcraft-seams.tsv:10–11,17, plus the direct resolver above. In materialcraft `98c6be8ff8aa`, crates/core/src/graph.rs:34–84,185–193,231–261 stores authored nodes, frames, comments, pins and inheritance and connects named ports. crates/engine/src/connection_commands.rs:22–101 supplies `connect` and `validate_connection`. In texturecraft `9c352ba017d4`, crates/formats/src/mcmat.rs:11–33 `validate_mcmat_version` checks the manifest version. This cannot establish editable interiors in both hosts.

## Ranked open questions

1. **Can a durable target ever be silently reused?** Exercise save, autosave recovery, duplicate, deletion, undo fork, import into another lineage and same-label replacement. Require exact reacquisition or refusal. Decide how a standalone macro records an exact plugin command binding and how a user reviews its replacement. This blocks fixed-target replay on any failing host.
2. **Can either graph route pass Mosaic?** Run [Q17](S1-ir-challenge.md#decision-test) after the first proof (plan/LEDGER.md:196,210). Compare one editable definition, two instances, a diamond and six named outputs across MaterialCraft and TextureCraft. Include the unwired versus black mask, per-output cache checks, stale edits and atomic refusal. Count maintained validation, translation, migration and persistence code. Reopen the bounded Recipe decision on a demonstrated native gap or net duplication. A fourth lossless author route with distinct edit intent would also reopen it.
3. **Which authoring behaviors need a separate source format?** Test line insertion and rewiring with real authors before adopting a chain grammar. Distinguish a generated inspector from an independently designed accessible panel. Require a task beyond typed macros before selecting an interpreter. No G2 artifact was available at this pass.
4. **Can every host isolate review and cancel stale composition?** Run X33 with a deferred child and assistive input, then X43 with a foreign undo. A failed route stays unavailable. Keep host-generated controls usable independently.

The two scratch checks above are the only new execution evidence. No app, GUI builder, plugin package, migration, writer or cross-host Mosaic run was verified.
