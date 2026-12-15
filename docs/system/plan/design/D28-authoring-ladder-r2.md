# D28 r2 · Authoring ladder

> **Integrator note (Fable, 15 December 2026).** Task D28 r2, file written 08:27 UTC. Revision 2 of the [authoring
> ladder](D28-authoring-ladder.md). All 300 cases are reclassified in [D28-ladder-r2.tsv](D28-ladder-r2.tsv): Declared
> 7, Recipe 62, Node 34, Reducer 145, Program 27, Gap 25. Reviewed in [R28b](R28b-ladder-r2-recount.md): blind
> agreement on 39 of 60 sampled cases; the review's answer to "simple enough?" is no. **Delivered, not accepted.**
> Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D28r2 · plugins-effectcraft `212e73e0a0af`, plugins-filmcraft `9a5b06ca4b9f`,
plugins-photocraft `f488dbacd4bb`; case set and QUALITY at plugins-home `design/three-editor/medium-ed2af48`.
Sol Medium design draft; source reading and arithmetic only; unreviewed; delta on revision 1.

## The ladder

Each row is an entry shape. Packages can mix shapes. Grade a workflow by its highest necessary entry.
Ranks below describe required author work. Raster Nodes and session Reducers are sibling entry shapes.
D41 owns operation definitions. D42 owns signals and conversions. The ladder requires a qualified revision of both.
Cardinalities and traversals are counts. Dates, task IDs, digests, section labels, bit formats and case IDs are
identifiers. Coordinates, thresholds, scales, limits and numerical bounds are settings or arithmetic.

| Rung | Author writes | Host guarantees | Author cannot get wrong | Author can still get wrong |
|---|---|---|---|---|
| Declared | Parameters, handles, assets or shortcut bindings | Validate schema and pin assets; check invocation authority | No authored pixel code, history mutation or undeclared reads | Wrong asset, control or shortcut |
| Recipe | Closed typed graph of pinned host ops over declared ports | Seal graph and bounded reads before execution; account for the whole graph; validate result before publishing | Kernel stencil, tile seams, native substitutions, hidden stage changes, extra grants | Poor tuning, wrong explicit policy, cropped effect if placement is chosen poorly |
| Node | Custom Wasm tile/point function or shader and a bounded footprint | Admit declared reads and writes; hand out checked views; validate output and retire work off playback | Read outside footprint, ambient I/O, writing another placement | Bad arithmetic, excessive reach, tile-size-dependent algorithm |
| Reducer | Event or bounded job turn over declared snapshot projections and host-held state; return marks, a private chunk or a proposal | Check grants and target version; guard atomic final adoption and undo; carry job cursor | Partial visible commit, reusing stale write authority, hidden cross-turn state | Wrong order, names, policy or expensive analysis |
| Program | Bounded request planner or prepared audio/stream instance built on the same port declarations | Seal resolved reads before use; meter all rounds together; enforce family-specific state, replay and commit rules | Unmetered probing, implicit grant escalation, direct document mutation | Expensive or incorrect plans, wrong sampling, state that produces a poor result |

A gap means there is no rung under the stated policy or named required host offer. None of these entries has
network, arbitrary native or ambient file access. An explicit structured capability applies in development too.

A recipe uses constants, parameters, checked unit arithmetic, closed operation calls and fixed branches.
Admit a clock, seed expression, charged reduction or record channel only with a bounded dependency declaration
and conformance case. Composition with a custom Node is a package option and earns Node credit. Keep D28-O1
open until the retained recipes, the original hardest no-code candidates and the SDK examples have executable
witnesses or revised classifications. Each new grammar form names cases it independently enables.

The current raster template picks Current at BeforePlacement. Reach is zero for a point port and derived from
host ops for a recipe; custom ports declare support. For other times, declare stage, basis, frame-count ceiling,
edge and reach. Use named current/before/after accessors rather than ordinal window indexing. A recipe may take
a frame window only when the host can prebind exact samples and D41 supplies the operations over them. The
temporal Glow's weighted sum still needs a constructive witness with matching colour and coverage arithmetic.
A record read must declare the producer basis and coordinate space, with explicit mapping to the consumer.
No special access is introduced by changing rungs. Keep stable port and parameter IDs, units and grants
derivation. A changed digest goes through ordinary validation and migration, and tests address the same entry ID.
Nodes and programs use the same offset accessors. Program plans refine declared bounds.

The first version has private staged work and final guarded adoption. A conflict terminates the invocation;
a fresh attempt needs fresh intent. A committed turn is never replayed. Workflows needing already committed
intermediate edits remain conditional on a settlement contract. The E6 staging model earns no admission by itself.

## Glow and invert

Proposed SDK source. Scaffold with `craft-ext new glow --id <owned-id>`. The template writes registration,
stable descriptor IDs, locale and fixture harness. It rejects placeholder IDs at build and pack. The argument
sets the ID without a second edited file. Enable the development package and later the installed package.
Each has no extra permission prompt. A single save is the repeated preview action once configured.

```rust
use craft_plugin::prelude::*;
#[derive(Params)]
struct Glow {
    #[param(default = 24.0, range = 0.0..=200.0)]
    sigma: Px,
}
fn glow(source: Image<Linear709>, p: &Glow) -> Result<Image<Linear709>> {
    let bright = source.bright(white(0.8));
    Ok(source.light(bright.blur(p.sigma), 1.0, Halo))
}
craft_plugin::plugin! {
    effect "glow" => glow;
}
```

The author writes the attribute, field and body lines. `white` is proposed type-checking syntax for D41's
relative-white threshold argument. It prevents feeding display percentages into that argument. It subtypes
the existing units concept with `Px`, which prevents applying a pixel scale twice or leaving it out. `Halo`
prevents accidental alpha preservation where the author wanted coverage in clear pixels. Placement eligibility
is learned from `inspect`, which prevents guessing that a default document can hold the result. These are the
coverage and placement concepts R41 added to AU1. The remaining source concepts are inherited from the guide.
The extent policy is fixed by the template and shown at the placement. Halo cannot enlarge the placement.

For invert use `craft-ext new invert --id <owned-id>` with the point Node template. This is a guest body even
though a recipe could express the same picture as a grade. It has no planner, parameters or guest imports for I/O.

```rust
use craft_plugin::prelude::*;
fn invert(tile: PointTile<Linear709>) -> Result<()> {
    tile.map_straight(|[r, g, b]| [1.0 - r, 1.0 - g, 1.0 - b])
}
craft_plugin::plugin! {
    point_effect "invert" => invert;
}
```

The author writes the map line. The generated point view binds only corresponding input/output pixels. The
helper takes straight RGB, preserves coverage, handles clear and writes through the checked output view. It
prevents inverting premultiplied RGB directly, touching alpha or inventing a neighbour at a tile seam. Values
outside the white range follow the arithmetic. On the proposed CPU Wasm path each tile copies input and output
at the guest boundary (2 copies, count); tile count, check fusion and transfer bytes depend on admission.

| Exercise | Source lines (count) | Authored source lines (count) | Concepts (count) | Steps through installed use (count) | Meaningful author choices (count) |
|---|---:|---:|---:|---:|---:|
| Glow | 13 | 4 | 18 | 10 | 6 |
| Invert | 7 | 1 | 19 | 10 | 2 |

Concept counts use AU1's granularity. Glow counts setup 3 (package, ID, entry), edit/preview 8 (parameters,
units, profile, graph, Result, purity, development pin, Halo), tests 2 (reference fixture and tiling), Enable 1,
packaging 2 (inspect and version), installed use 1 (filter versus smart filter). Add placement eligibility 1.
Invert drops parameters, units and graph (3 concepts) and adds point entry, checked tile view, straight/coverage
math and guest transfers (4 concepts). These are paper walkthrough counts. Step counts for either are tool
install and scaffold with ID (2), edit/save, inspect and start dev (3), dev Enable (1), run independent tests
(1), pack (1), install and Enable (2). Checking all editors in dev with one comparison invocation adds 4 actions,
for 14 total. Installing and enabling in the other editors adds 4 more, for 18. Choosing/configuring a compatible
document is a prerequisite; the first-boot/default document flows are unmeasured. Development preview starts
only after binding validation. Independent reference fixtures at full and reduced grids plus cropped extent and
tile splits gate packaging. No bless-from-current-output shortcut.

Explicit Glow choices are owned ID, sigma default, sigma range, threshold, gain and `Halo`. Explicit invert
choices are owned ID and the RGB inversion expression around unit white. Identical author defaults in all
editors are entry/port identity from the template, Current/BeforePlacement, registered signal, exact float
return, fixed output rectangle equal to bound input, zero outside, no proxy substitution, and no extra grants.
The rule for the rectangle is identical. The rectangles, real inputs, converters, sinks and control offers
are placement facts. Glow uses the current sample of sigma in timelines and a constant in a still.
The installed walkthrough uses a smart filter in PhotoCraft. Baked filter versus smart filter is a user choice.

## What inspect prints

`craft-ext inspect` takes the placement and demand, or prints conditional requirements without a document.
At preview and install reuse binding diagnostics. Report actual resolved stage, full rectangle and grid,
current converter and op revisions, input provenance, sink and downstream boundary. An unknown required fact
means refusal. Include a reduced-input warning when native sampling differs; never make matching percentages
an equivalence claim. Test equal canonical inputs at equal demands before comparing words across hosts.

Exact specimen text for controlled hypothetical receipts follows. The fixture holds the same dimensions and
square pixels, with different native origins, opaque matching float pixels and normal outer blending. Each
receipt describes a native half-size input. The names in square brackets are fixture receipt IDs standing for
real content-addressed bindings. The indicated op revision is pending, so every specimen is withheld. The cost
is the conditional cold resident CPU whole-plane path, excluding native reduction and outer blend. Four
logical compute sweeps count bright, both blur axes and light. One separate validation sweep is charged for
direct return. PhotoCraft's conditional return models the next read in its conversion sweep, else add a sweep.
Named conversions, validation and rule for checking return must reflect the selected actual route.

```text
Glow | EffectCraft layer | WITHHELD: catalogue revision and route unqualified
Ops [glow-fixture]: straight linear Y threshold .8 white; sigma 24 full raster px; Halo gain 1
Current / BeforePlacement | layer buffer [64,704) × [32,392) full px | PAR 1:1
Clear outside buffer; halo cropped at that rectangle; outer Normal blend outside result
Managed matching linear Bpc32 P → direct → same Bpc32 P next read; format sweeps 0 (count)
Refuse unmanaged, integer sink, unproved conversion, hidden colour, unknown grid
Preview scale 1/2 each axis | [ec-reduced] renderer supplied; no proxy; bright reads reduced pixels
Preview sigma 12 px; reach 36 px per axis; editor sampling may differ from other editors and full render
Cost (counts): 4 compute + 1 check; 0 guest copies, 0 staging copies on resident CPU
```

```text
Glow | FilmCraft clip | WITHHELD: catalogue revision and route unqualified
Ops [glow-fixture]: straight linear Y threshold .8 white; sigma 24 full raster px; Halo gain 1
Current / BeforePlacement, before Motion | clip frame [0,640) × [0,360) full px | PAR 1:1
Clear outside frame; halo cropped at that rectangle; outer Normal blend outside result
Matching linear Rec.709 f32 P → direct → same float P next read; format sweeps 0 (count)
Refuse unproved HDR BT.2020 matrix or 203 cd/m² white mapping, integer sink, hidden colour, unknown grid
Preview scale 1/2 each axis | [fc-reduced] box-reduced clip fixture; no proxy; bright reads reduced pixels
Preview sigma 12 px; reach 36 px per axis; editor sampling may differ from other editors and full render
Cost (counts): 4 compute + 1 check; 0 guest copies, 0 staging copies on resident CPU
```

```text
Glow | PhotoCraft smart filter | WITHHELD: catalogue revision and route unqualified
Ops [glow-fixture]: straight linear Y threshold .8 white; sigma 24 full raster px; Halo gain 1 | constant
Current / BeforePlacement | placed layer surface [16,656) × [24,384) full px | PAR 1:1
Bound layer surface supplies extent; clear outside; halo cropped; outer Normal blend
Matching tagged linear F32 S → associate [pc-in] → unassociate [pc-out] → F32 S next read
Opaque input and output proof only; refuse unproved fractional round trip, hidden colour, integer or unknown
profile, Lab/CMYK, unknown grid. Refused routes: 0 execution sweeps (count)
Preview scale 1/2 each axis | [pc-reduced] reduced-document fixture; no proxy; bright reads reduced pixels
Preview sigma 12 px; reach 36 px per axis; editor sampling may differ from other editors and full render
Cost (counts): 4 compute + 2 format (return check fused); 0 guest copies, 0 staging copies on resident CPU
```

P means associated and S means straight. For an actual candidate conversion, print the transform digest and
directional work, plus native tags and known white. An unmanaged EC composition or a tagged sRGB U8 PC sink
fails with zero execution sweeps (count). A different downstream mode is named with any documented clamping,
such as FilmCraft Multiply. A host cannot assume square pixels. Until D41 qualifies a non-square rule the
fixture has a square-pixel gate. Use the bound layer extent including any qualified host padding, never a
viewport/tile rectangle. Growth outside it would require a distinct offered output extent and explicit demand.

Arithmetic inputs for the cost check: width 640, height 360, sigma 24 or ceiling 200, full scale 1 or half
scale .5 each axis; the 3 operations give bright 1, blur axes 2, light 1 sweeps (counts).
Upper input visits per output pixel count 1 + 2 × (2 × ceil(3 × scale × sigma) + 1) + 2. At default this is
293 full or 149 half (counts); multiply by 230,400 or 57,600 pixels (counts) for 67,507,200 or 8,582,400
visits (counts), before checks and conversion. The full ceiling gives 554,112,000 visits (count), above
D28's illustrative device cap of 268,435,456 visits (count), even before extra route work. Print actual
bounds, overlap bytes, copies, budget and refusal when a selected live route cannot fit. This sweep model
counts scratch traffic through intermediate sweeps but leaves native decode, display, allocation and timings
unpriced. An applicable separate readback, validation or conversion must appear in the route receipt.

## Disposition

Each row is one disposition unit (count). Grouped observations share a decision; references identify the
specific finding. Accepted with change means this draft changes the proposal or the review's suggested remedy.
Open means the ladder depends on evidence or a decision owned elsewhere.

| Finding | Disposition | Delta or reason |
|---|---|---|
| R28 verdict §§0, 4, 7, 8 and §2 policy categories | Accepted | Keep declared-first D04, original admission arithmetic and withheld policy. Keep remote or vendor tasks in gap when partial local work omits the essential verb. |
| R28 §1 Tables A/B, basic disagreements | Accepted with change | AE002/AE085/AE050/PC007 to Reducer; AE039 to Program for live global flow; AE019 is a gap until scene offers exist. |
| R28 §1 Table B, hardest disagreements | Accepted with change | No hardest column in this delta. Hardest AE017/AE019 need Program work and missing offers; AE039 needs sealed global work; AE045 needs its staged job; AE050/AE011 stay jobs where baking suffices; PR082 needs stream work and missing byte access; PC038/PC107/PC114 live variants need Program; PC105's stock lookup is gap. |
| R28 §3 PR101, PR061 and PR051; AE065/AE069/AE036/PR043/PR063 controls | Accepted with change | PR101 row profiles and PR061 live white/black estimates to Program; PR051 bounded pyramid plan to Program; the four controls stay where they are; PR063 has a binding gap. |
| R28 §4.1 and §4.2 hidden defaults, denoise equivalence and tracker paging | Accepted with change | List units, stage and reach; the old examples earn no equivalence credit. No mandatory Glow guest planner. Tracker paging lowers peak only for the stated page model; metadata and crossing cost unmeasured. |
| R28 §4.3 fixed-window over-fetch, cap split and brushes | Accepted | Count repeated reads, halo, copies and replay. At UHD, 5 versus 3 planes adds 2 planes and 16,588,800 visits (counts); 45N joint versus 14N separable is different math. Brush traffic for 240 events/s and 128 KiB/event is 30 MiB/s (arithmetic), plus reads. |
| R28 §4.3 global-kernel rows | Accepted with change | Audit all 30 claimed cases (count). Drop global assumptions on retained Recipe rows. Others need scoped jobs or plans with budget proof. No whole-frame waiver. |
| R28 §5 denoise basis, stage mismatch, edge, centre, reach, tiling | Accepted with change | Explicit temporal intent and one stage per port; checked views, named offsets at every code rung and paired tile-size fixtures. Wrong chosen basis or edge still possible. |
| R28 §5 tracker state, wrong Pointwise/Chain and stale branching | Accepted with change | Show state dependencies and admit only a qualified record contract; host validates stamps and freshness. No claim that either old listing type-checks. Undeclared state across turns is unavailable; wrong declared dependence remains a fixture concern. |
| R28 §5 threshold, record clock/space and alpha multiply | Accepted | Name white units and producer mapping. Resolve coverage through pinned operations and refuse an unproved sink. |
| R28 §6 E1 keyed reads and E2 reductions | Accepted with change | No Rust closure in recipe grammar; frame-count ceiling, stable ports and finite reduction kinds before credit. AE047's point offset alone does not need dynamic planning. Histogram, moments, min/max, bounds, log-mean and row/column profiles are candidate kinds with charged passes. |
| R28 §6 E3 feedback and E4 record-keyed reads | Open | Need replay/time/space, correct dependencies, offer for the scene camera and record bounds. No free state; AE005 can exceed the proposed anchor limit. |
| R28 §6 E5 user-authored placement recipes | Accepted | Defer saved program grammar until required by qualified workflows. |
| R28 §6 E6 staged proposals | Accepted with change | Keep private staging and final guarded adoption. AE083 still needs an interpreter; AE097 needs a qualified render wait. Intermediate committed steps remain open. |
| R28 §6 D28-O1 and §8 amendments 8/10 | Accepted with change | Keep the grammar and port surface finite and visible. Retained recipes, hardest candidates and examples need witnesses. |
| R28 §7 growth, and §8 amendments 1–7/9 | Accepted with change | Use one declared port, grant and parameter vocabulary and preserve black-box entry tests. Budget whole demand, allow optional planner, and terminate conflicted work. Jobs and preparation stay bounded. |
| R28 §10 independent sample and cost limits | Open | Need rerun of blind grading, host charge proof, model measurements and brush traffic validation. |
| AU1 §1 setup, temporary ID, extra manifest, version/toolchain and enablement | Accepted with change | Scaffold accepts an owned ID, rejects placeholder at build/pack and displays kit pin, version, preview target and exact Enable state. Hardware and installation onboarding unverified. |
| AU1 §1.3 opacity, overflow, edges, preview and all-editor promise | Accepted | Make no default profile guesses. Print actual extent, input lineage and sink limits. Different reduced inputs are visibly different; floating HDR remains eligible only through a proven route. |
| AU1 §§1, 5, 6 golden regeneration and failing tests | Accepted with change | Independent reference checks gate pack. Build/binding failures block preview; a separate fixture failure is visible in dev. No recording current pixels as expected. |
| AU1 §§2, 6 temporal Glow recipe, frame order/rate, edge and holds | Accepted with change | Recipe windows can be prebound if offered, with exact sample mapping and named offsets. Print effective clock, hold/retime examples, edge refusal and scoped live bytes; temporal mixing and fixtures still need proof. |
| AU1 §2 entry changes, fixtures and carried state | Accepted with change | New dependencies change the digest, keep or explicitly migrate the entry. Use retime fixtures and require declared state/replay. |
| AU1 §§3, 6 ordered selection, names, clips, parameter UI, undo and staleness | Accepted with change | Require named target order and specific supported scope, surface empty selection and schema errors. Host presents typed inputs, entry label for undo and structured stale/denied result; revisions stay guarded. Exact clip projection, name policy and conflict granularity remain open with the edit owner. |
| AU1 §§4, 5, 7 counts, install choice and catalogue blocker | Accepted with change | Catalogue is D41; recount all stages and meaningful decisions. Keep the actual editor eligibility and installed filter choice visible. The temporal and rename time estimates remain unverified. |
| R41 §1 source corrections and §7 catalogue size | Accepted | Refer Gaussian edge, minification, threshold clear and hidden colour corrections to D41; assess removals by witness incidence and pass cost. This ladder adds no operation. |
| R41 §§2, 8 blur, edge, cube, ramp, PAR and evaluation trees | Open | D41 must close semantics and pin trees before qualification. Preview and non-square geometry must carry an exact binding. |
| R41 §3 PC030, PR063 and AE085; observed split | Accepted | Move PC030 to custom math, PR063 to gap and AE085 to Reducer. Keep AE009 and PR067 only on the scoped fixed-distance witnesses. Sample sensitivity is review evidence, not the revised census. |
| R41 §3 PC012 two independent words | Accepted with change | Select Clear from a finite transparent leak plate's documented boundary; spell it in the witness. Halo remains the one discretionary word. Plate extension would be another choice and is outside this witness. |
| R41 §§4, 5 8-bit/unmanaged, HDR, alpha, unknown profiles and costs | Accepted | Require a proved sink/profile match. Direct, conditional conversion and refused routes have separate receipts. Expose downstream clamps and opaque-only fixture. |
| R41 §§4, 5 extent, half-preview and author concept recount | Accepted | Print the actual rectangle and cropping, PAR, input/disagreement badge and bound cost. Count placement eligibility and the coverage word, with 13 lines and 18 concepts (counts). |
| R41 §§4, 8 colour parameters and fixtures | Accepted with change | Block unqualified colour parameters. Use D42 for saved colour and interpolation; require the keyed picker, smaller layer and per-editor reduced-source comparisons. |
| R41 §§6, 8 revision retention, new placements, withdrawal and preview revisions | Open | Bind a new placement of an old exact package to its digest if offered. Preserve unavailable saves and show the specific withdrawn or missing revision. Leads must decide support lifetime and withdrawal. Pin operation sampling and the resolved rendition separately; route improvement earns same-revision credit only with unchanged semantics. |
| R41 §6 implied global revision bump for every preview improvement | Rejected with reason | A changed rendition is a new input and invalidates cached results. A change to an operation's pinned sampling re-versions affected semantics, with no reason to re-version unrelated operations. |

## Reclassification

The TSV grades the basic column of revision 1 and keeps its IDs, joined as sets to the committed cases.
AE, PR and PC are the case groups mapped to EffectCraft, FilmCraft and PhotoCraft for reporting. These are
workflow counts, independent of route qualification. Compare the same basic slice where it is meaningful.
Do not omit a verb essential to that slice: tracking, fitting, placing and live reductions need their own
entry. Preserve local-only sub-workflows already identified by revision 1 where independently meaningful.
PR082 needs Program-level staged encoding/trim and is gap at this evidence level because the required
byte/container access is missing. Do not count a small partial workflow as satisfying the full hardest task.

`determined` fixes semantics once supplied inputs and values are bound. `one choice` has one remaining policy
word; the TSV names a constructive choice, not a default. `move up` is a higher authored rung with a bounded
candidate shape, `guest code` is existing authored computation at its current rung, and `gap` lacks an in-scope
path or necessary offer. Authored shaders count as custom code here. The reasons identify the decisive basic
feature. Examples are proposed witnesses. Source evidence cannot prove their exact output or admission.
AE009 earns only a screen-distance slice with supplied picks; a full multi-sample key needs separate proof.
PR067 earns RGB-distance or Y protection; a hue interval needs a different witness. PC010 keeps local smoothing;
PC038 and PC113 keep a fixed still-image shoulder. Their conditional global versions receive no Recipe credit.
Other disputed global cases require a priced plan or staged job; those tiers give a shape, not a route promise.

| Rung (counts) | EC r1 → r2 | FC r1 → r2 | PC r1 → r2 | All r1 → r2 |
|---|---:|---:|---:|---:|
| Declared | 3 → 2 | 3 → 3 | 2 → 2 | 8 → 7 |
| Recipe | 29 → 13 | 32 → 22 | 37 → 27 | 98 → 62 |
| Node | 18 → 16 | 11 → 10 | 6 → 8 | 35 → 34 |
| Reducer | 42 → 52 | 33 → 34 | 52 → 59 | 127 → 145 |
| Program | 4 → 11 | 8 → 15 | 0 → 1 | 12 → 27 |
| Blocked → Gap | 4 → 6 | 13 → 16 | 3 → 3 | 20 → 25 |
| Total | 100 → 100 | 100 → 100 | 100 → 100 | 300 → 300 |

| Class (counts) | EC | FC | PC | All |
|---|---:|---:|---:|---:|
| Determined | 10 | 15 | 21 | 46 |
| One choice | 5 | 10 | 8 | 23 |
| Move up | 21 | 13 | 11 | 45 |
| Guest code | 58 | 46 | 57 | 161 |
| Gap | 6 | 16 | 3 | 25 |
| Changed rung/status with labels normalized | 23 | 16 | 11 | 50 |
| Changed literal rung string | 27 | 29 | 14 | 70 |

Among the original 106 no-code cases (count), 46 determined and 23 one-choice stay no-code, 34 move to
authored code and 3 become gaps (counts). Original no-code cases with no Recipe witness include unavailable
bindings, plus scope corrections where fixed-input examples skipped essential author work. This explains why
the changes exceed D41's 28 initial move-ups (count). The TSV records all basic cases; no hardest total is
claimed. Dispositions above (counts): 9 accepted, 19 accepted with change, 1 rejected and 4 open.

## Likely author mistakes

Use AU1's nine likely mistakes (count), excluding its stated `f32` control, plus R28's two (count).
Credit a pre-run catch when the shape forbids the mistake or a placement-specific diagnostic exposes the
concrete consequence. A written explanation or a generally available inspect command earns no credit by itself.

| Mistake | Earliest catch | Mechanism |
|---|---|---|
| AU1 ships a placeholder ID | Build | Descriptor validation rejects placeholder owners before a usable package is built. |
| AU1 tunes .8 expecting display-code brightness | Not caught | White units reject a typed display number; a plausible wrong numeric value still passes. |
| AU1 blesses a cropped edge | At inspect | Print actual rectangle and explicit halo crop before preview; independent small-layer fixture cannot be replaced by self-bless. |
| AU1 reads the oldest sample as the current frame | Build | Named offsets; positional window indexing and implicit iteration absent. |
| AU1 picks Source expecting a trail on holds | Not caught | A witness shows actual repeated samples; a declared Source intent is valid and a host cannot infer the intended trail. |
| AU1 exceeds memory with UHD float frames | At inspect | Placement-specific tile/overlap and concurrent memory bound refuses a route that cannot fit. A cold whole-frame estimate alone is insufficient. |
| AU1 assumes selection order means stack order | Build | Selection-dependent iteration requires an order word, with guides giving the observed order. A deliberately wrong word is valid. |
| AU1 expects layer edits to cover FilmCraft clips | Install | Capability/target match reports unavailable scope on that editor before invocation. |
| AU1 creates duplicate or empty names | First run | Validate actual names against the host's field rules at proposal check; supported duplicate names remain possible. |
| R28 same threshold changes meaning with document colour | Build | Typed white-level threshold on a fixed canonical signal; binding refuses documents with no qualified mapping. |
| R28 track read silently uses consumer clock and space | Build | A record channel requires producer basis and space with explicit consumer mapping. Missing mapping fails validation. |

Count 8 of 11 caught or concretely exposed before first run, including 2 inspect diagnostics (counts).
Count 1 first-run check and 2 uncaught intents. No catches have been demonstrated in tools.

## Limits and decisions for the leads

Verified input pins, file presence, case-ID join, reason lengths and arithmetic counts only. Did not compile
the sketches, run guests, measure speed or transfers, qualify any slot or verify a conversion against an
actual sink. Did not test reference words, guards, editor preview receipts, non-square grids, file lifecycle,
save/reopen/disable/upgrade/rollback or an unfamiliar author's timing. The source snippets and output are
a proposed contract. D41's Glow Halo conflicts with the alpha-preserving design in D39 and D42's Glow note;
the listing follows D41. Do not offer the entry before the owners settle this and pin the applicable semantics.

- **Kit lead** — Will the first Glow pin D41 Halo and the typed threshold, and which revision pairs qualify together?
- **Editor lead** — Which exact extent and preview-input receipts can each editor expose at its first float slot?
- **Both leads** — What revision support lifetime and defect-withdrawal rule can old placements rely on?
