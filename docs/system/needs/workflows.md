# Checking every plugin workflow against its host

The unit of review is the user's task in a specific app. The same plugin on two hosts can need different
bindings. One product can supply an instrument, an editor and a file workflow. A successful insert cannot
stand in for all three. Keep the [product studies](README.md), [host verdicts](../apps/README.md),
operation censuses and [workflow inventory](../../redesign/apps/) separate.

## What is accounted for

On 12 December the existing local plan join returned 2,300 unique IDs, 001 through 100 in each of 23
tables for 22 apps. SoundCraft has two inventories. From the repository root the read-only query is
`cargo run --offline --locked --manifest-path tools/xtask/Cargo.toml -- plan docs/redesign`.
Each row has a workflow, needs, access, source, accountable plan, dependencies, delivery, first slice
and refusal or check. EC and FC have individual delivery labels for 200 workflows. The other 2,100 rows
point to 132 distinct group labels. This establishes traceability to the earlier plans only. Recheck
the action, evidence and public calls under the current design. A group example can miss the defining
feature of another member.

Pass 08 adds [individual FilmCraft](checks/filmcraft-workflows.md) and
[AniCraft](checks/anicraft-workflows.md) checks. Use the [video review](checks/video-contract.md)
for pins and arithmetic. Each inventory remains distinct from its product grades.

Pass 09 adds [individual FigCraft checks](checks/figcraft-workflows.md). Their 195 references reach
100 distinct [Figma and FigJam operations](figma-ops.md). The census also covers 211 other editor tasks.
Pass 10 [recounts all 311 operations](checks/design-contract.md), reassesses 47 product rows,
revisits the [100 VectorCraft checks](checks/vector-workflows.md) from pass 06 and adds
[100 DesignCraft checks](checks/designcraft-workflows.md). The three inventories have 300
distinct IDs. VectorCraft task labels paraphrase the inventory. FigCraft and DesignCraft retain
its task text. None of the three counts supplies an implementation result.

Pass 11 checks [100 PhotoCraft](checks/photocraft-workflows.md) and
[100 LightCraft tasks](checks/lightcraft-workflows.md) by ID, name and workflow. The
[photo review](checks/photo-contract.md) separately reconciles 361 Photoshop operations
and 56 product rows. Its manual sample covers only selected claims.

Pass 12 checks [100 GridCraft](checks/gridcraft-workflows.md) and
[100 WordCraft](checks/wordcraft-workflows.md) tasks. Each ID, name and task matches
the inventory. See the [Office review](checks/office-contract.md) for the separate
operation recount, manual sample and product grades. Typed trials, rewrite pieces,
review decisions and keyed letters remain proposals.

Pass 13 adds [DeckCraft](checks/deckcraft-workflows.md), [PdfCraft](checks/pdfcraft-workflows.md),
[MailCraft](checks/mailcraft-workflows.md), [NoteCraft](checks/notecraft-workflows.md)
and [Craft Anything](checks/craft-anything-workflows.md). The [review](checks/publishing-contract.md)
checks 500 more IDs, names and tasks. Reuse the DesignCraft table for publishing.

**Current coverage.** Count IDs at the start of individual rows and bold list entries in
`checks/*-workflows.md`. These identify 2,000 distinct checks in 20 inventories. Expand
the [audio study](audio.md) §3 heading tags and §4 ranges for another 34 direct and 266
grouped IDs. The union matches all 2,300 IDs exactly once across 23 inventories for 22
hosts. Check both SoundCraft tables. A direct audio tag need not be a dedicated test.
Manual sampling and runtime qualification remain separate. The earlier plan join above
describes the historical evidence only. Pass 15 checks [nine foreign-format exclusions and mobile
project exchange](../research/platform-review.md#affected-workflows) within the existing audio groups.

Pass 17 adds [saved-data checks](../research/persistence-review.md#bounded-checks) for
EC026, FC022, FG092, WC008, MC081 and VC093. A shared package alone gives no project
exchange. Recheck the native format and each handoff independently.

## Evidence to keep with each review

1. Keep each inventory ID and plugin name attached to the task. Expand products with several distinct
   tasks. Record additions outside the original sample separately. Read the workflow and access columns
   even for entries marked host, excluded, deprecated or partial.
2. Check the public user manual or standard for the observable behavior. Record the link and relevant
   section or state exactly what remains unverified. Older developer references are leads only. Keep
   source facts about Craft pinned separately from product requirements.
3. Trace input and selection through the editor, SDK entry, typed reads, compute, output and saved result.
   Name the app slot, host method or missing adapter work, required authority, size bound and safe failure.
   Show what a user can still edit, undo or recover after reopening without the package.
4. When a call is missing, give the smallest needed API change, the owner and a test that fails without it.
   Distinguish a missing binding, an absent shared operation, a resource qualification and a deliberate
   exclusion. Check host-owned actions too. Never infer a grant from another feature of the package.
5. Carry the IDs into the review evidence. Share a proof only after checking every member against identical
   inputs, authority, outputs and failure semantics. List exceptions by ID. Recount unique IDs and show
   which still have only grouped or historical evidence. Count a buildable design separately from a run.

## Host checks that can break a group verdict

These are proposed tests derived from the named inventory rows. They illustrate where to start the
[assigned reviews](../work-plan.md). Each pass still covers the rest of its app's IDs. The examples
do not establish product compatibility or a new offer.

| Pass and inventory | Example to check | API or host behavior the test must distinguish |
|---|---|---|
| 04 SC | SC001 Alchemy | Bind sample zones and per-voice modulation. Load a missing zone without replacing the working patch. |
| 04 PT | PT001 Auto-Align Post | Align two separately authorized recordings. Invalidate the proposed edit when the guide changes. |
| 04 LP | LP001 Riff Machine | Apply a seeded pattern patch and undo every shared occurrence. Expose the affected pattern before commit. |
| 06 CC | CC001 Architecture | Change a wall style. Check door anchoring and derived section regeneration beyond plain line edits. |
| 06 SO | SO001 Parameter I/O | Import a unit-bearing parameter table. Reject a dependency cycle before any recompute becomes visible. |
| 06 ST | ST100 Trace Image | Preview paths against the selected crop. Confirm no read outside that crop or implicit output promotion. |
| 06 MC | MC100 MaterialX | Preserve graph ports, units and roles. Identify any unknown node before publishing a flattened result. |
| 06 TC | TC100 Substance Bridge | Bind a mesh and surface map to strokes. A revised topology needs a checked reprojection. |
| 06, 10 VC | VC001 ColliderScribe | Snap against a transformed contour and rotate about the contact point. Cancel a drag after a competing edit. |
| 07 EC | EC001 Sapphire | Bind each required effect or transition separately. One tiled glow cannot prove temporal or paired input processing. |
| 08 FC | FC100 Syncaila | Match camera and sound timelines. Two plausible offsets must leave the take unplaced. |
| 08 AC | AC100 SVG Sequence | Preserve editable per-frame paths and timing. An image-only bake fails this case. |
| 09–10 FG | FG001 Iconify | Search a local index and insert editable paths. Separate catalog acquisition from vector creation. |
| 10 DC | DC001 InData | Flow structured records through a template. A duplicate record or failed page must preserve the previous publication. |
| 11 PC | PC001 Topaz Photo AI | Qualify each model and preserve the layer mask and working color through all three stages. Test cancellation before adoption. |
| 11 LC | LC001 Collection Publisher | Reconcile prior output identities and changed masters. A renamed collection cannot overwrite an unrelated file. |
| 12 GC | GC001 Analysis ToolPak | Snapshot selected cells, stage an output rectangle and reject a conflicting formula or protected cell. |
| 12 WC | WC001 Grammarly | Anchor suggestions across styled runs. A concurrent edit must invalidate the affected suggestion without replacing neighboring styles. |
| 13 DK | DK100 GeoGebra | Separate an editable worksheet from static slide artwork. Test player state on revisit with no external runtime. |
| 13 PD | PD001 AutoBookmark | Build destinations from headings and check page identities after reorder. Preserve the signed revision. |
| 13 MA | MA001 HubSpot Sales | Distinguish reading the selected sender from sending a message to a service. Withhold external logging. |
| 13 NC | NC100 TOC in Current Page | Resolve heading identities after a move and refresh without duplicating the generated index. |
| 13 CA | CA100 Shortcuts | Bind each transform to reviewed inputs and intermediate results. A nested action cannot expand its authority. |

The [audio review](checks/audio-contract.md) traces 30 named workflows, expands the 300 IDs and records
exceptions to earlier group claims. The [inference review](checks/model-contract.md#workflow-checks)
checks model requirements for 69 IDs. The [geometry review](checks/geometry-contract.md) adds a distinct
proposed check for each of the 600 VC, CC, SO, ST, MC and TC IDs. The [EffectCraft checks](checks/effectcraft-workflows.md)
cover EC001–100. The [worked examples](checks/motion-contract.md) exercise a subset. Model needs
overlap several reviews.
Do not sum overlapping reviews. The [pass 19 review](../research/api-scope.md) rejoined
all IDs and traced representative failures across the twelve document families. Keep the
266 group-only audio IDs open for individual checks. The [pass 20 join](checks/coverage.md#inventory-join)
lists their exact ranges and distinguishes direct tags from individual test descriptions.
Its [boundary checks](checks/coverage.md#boundaries-that-keep-their-grades) retain the gaps
in chart insertion, watch-triggered Jobs, draft rules, editable stems and timed vector output.
Carry grouped evidence, unchecked manual claims and missing host proofs into the final review.
