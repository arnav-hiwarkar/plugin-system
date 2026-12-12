# Which capability is missing?

Pass 19 · 12 December 2026 · Design review against `32c628b`, with D178–182 applied.
Three independent reviews examined processors, session entries and providers with elements
and assets. The checks below cover proposed contracts. No API 4 host or guest ran.

## Two requests with different answers

Start with the [author request](../sdk.md#requesting-a-capability). The most useful evidence
is a tiny input on which the nearest supported sequence gives the wrong visible result.

**Separate a clip into editable tracks.** In [Logic Pro](https://support.apple.com/en-mn/guide/logicpro/lgcp61bae908/mac)
the original region is muted and the parts can be edited independently.
[FL Studio](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/playlist_stemseparation.htm)
lets the user choose how to treat the source and whether to route the parts to separate mixer tracks.
This matters for SC027 and LP039. The early LP039 inventory mentions files. The
[audio study](../needs/audio.md) requires editable results.

Give the adapter one selected region and an unrelated region on the same track. Ask to mute
only the selection and place two aligned results. Existing `region` needs assets and tracks
that already exist. A file receipt supplies neither. Publishing one track per checkpoint
would leave half a mix on cancellation. Request [one reviewed adoption](../needs/checks/audio-contract.md#missing-operations)
over sealed buffers, roles, clocks and destinations. Keep optional grouping and routing explicit
per offer. A stale source, missing channel or second destination locked at review must leave
both original regions and history untouched. Model qualification is a separate prerequisite.
No new kind is justified. This family operation remains a proposal.

**Cite one book on two pages.** [Zotero's Word guide](https://www.zotero.org/support/word_processor_plugin_usage)
assigns locators to individual occurrences and describes bibliography updates after citation
changes. In [WC021 and WC024](../needs/checks/wordcraft-workflows.md) fetch one record,
cite pages 4 and 17, then correct the title. Keep two locators and one bibliography entry.
Putting the page in the source record loses a locator. Fetching a second copy risks duplicate
bibliography entries. Keep lookup in `Library<Cite>` and require an atomic host refresh.
A conflicting field rejects the refresh. [NC014](../needs/checks/notecraft-workflows.md)
needs a reviewed local note and collision handling. It gives no evidence for a common
guest formatter. WordCraft still needs generated edits before a command can perform that refresh.

## How much surface to add

Use the [decision table](../kinds.md#18-adding-a-kind-or-an-extension) and
[release checks](../tooling.md#11-versioning-and-compatibility-for-authors).
An answer to the author should identify the closest working route, first missing guarantee,
owner and smallest test that could change the outcome. An implementation missing from a
particular build goes to its adapter. A refused permission stays refused. Record a policy
dependency separately when a proposal would change consent, limits or an excluded service.
O17 remains a proposed delegation rule.

| Entry shape | Keep one contract where possible | Refusal or remaining boundary |
|---|---|---|
| Processor | One lagged history request, including lag one. Reuse function code under distinct expression and table entries. | A buffer callback cannot submit graph passes. Withhold scene and geometry inputs. FC084 flat planes cannot preserve deep samples. |
| Command | One typed operation per observable effect. Generate selection helpers from the same row. | Reject an unsupported delta even if replacement is available. A command cannot lend a broader draft to its page. |
| Provider | Use a typed library for item lookup and a reviewed transaction for fixes. | No partial completion stream, arbitrary pick filter or direct checker edit. A Job lane gives a provider a budget only. |
| View | Four widget surfaces share a trait. Value drafts and retained marks have separate callbacks. | EC033 can display a nested look on a bound page. A preview gives no private draft pixels. A lane cannot host the piano roll. |
| Tool | Restate ordinary gestures from base. Append only new ordered stroke samples. | Replaying the prefix doubles paint. Cancel must discard the entire stroke. |
| Job | One checkpoint for each nonfinal unit. A single successful unit can finish directly. | Cancel before publication drops open work. Lost acknowledgement after commit cannot justify a second write. Wrong cursor type stops the segment. |
| Hook | Observe committed events or use an event's bounded reply. | LC023 cannot launch a Job from a folder notification. A postcommit correction cannot enforce a constraint in the triggering draft. |
| Element | Reuse native binding, rendition and saved fallback. | FG038 needs stable mark keys. A chart renderer cannot edit marks. FG091 needs a blind reveal that a public record cannot provide. |
| Asset | Deliver data to the host's checked action. | MC003 and NC030 need fresh identities on each deliberate insert. Deduplicate only redelivery of the same action. |

### Document families under stress

These are design tests selected from the [workflow inventory](../needs/workflows.md).
The links lead to the individual or grouped evidence. A route can satisfy part of a workflow.

| Family | User task and smallest route | Check at the boundary |
|---|---|---|
| Motion | [EC074](../needs/checks/effectcraft-workflows.md) copy facing eases with one `ease_many` list | Preserve the outer sides. Reject a replacement key at the same time. EC083–084 still need timed vector export inputs. |
| Timeline | [FC100](../needs/checks/filmcraft-workflows.md) align footage against an admitted sound guide | Reject tied matches and stale maps. Processor time sampling cannot move a clip. |
| Image | [PC001](../needs/checks/photocraft-workflows.md) denoise and sharpen in place, enlarge by a separate layer edit | Preserve the mask and profile. Export-only grid change grants no canvas resize. |
| Vector | [VC001](../needs/checks/vector-workflows.md) snap two transformed paths then rotate about contact | Revalidate both contours. A point candidate cannot solve contact. [AC100](../needs/checks/anicraft-workflows.md) needs editable paths at every frame. |
| Text | [WC001](../needs/checks/wordcraft-workflows.md) propose an anchored change across styled runs | Reject stale evidence and preserve styling. A plain edit grant cannot substitute for proposal authority. |
| Table | [GC001 and GC031](../needs/checks/gridcraft-workflows.md) stage an output block, then bind a plot | A protected cell rejects the block. Moving a chart anchor cannot insert a plot against draft data. |
| Audio | [PT001](../needs/checks/audio-contract.md#missing-operations) align two recordings | A bound scan reads one placement. Require independent scopes and stamps for joint adoption. |
| Graph | [MC100](../needs/checks/material-workflows.md#materialcraft-inventory) exchange typed graph edges | Check port direction, units and operator identity. Report unknown nodes before a requested bake. |
| Scene | [TC100](../needs/checks/material-workflows.md#texturecraft-inventory) move paint to a revised sculpt | A mesh read grants no correspondence between topologies. Withhold ambiguous reprojection. |
| Page | [PD001](../needs/checks/pdfcraft-workflows.md) build bookmarks against stable pages | Reorder before commit and reject stale destinations. [DC019](../needs/checks/designcraft-workflows.md) needs an editable imposed document beyond a PDF plan. |
| CAD | [SO001](../needs/checks/fabrication-workflows.md#solidcraft) import dimensioned parameters | Check unchanged dependents for cycles before publishing. A guest reactor remains withheld. |
| Catalog | [LC001 and LC023](../needs/checks/lightcraft-workflows.md) reconcile a local mirror and watched arrivals | Check source, recipe and output identity. Preserve an outside replacement. Automatic chaining still lacks an admitted trigger. |

A missing projection, an unqualified backend and a deliberate exclusion need different
answers. Keep deep images, timed vector export, joint audio adoption and mesh reprojection
open until their typed inputs and results exist. A declared model, native helper or file
destination still needs target-specific qualification. [Core exclusions](../kinds.md)
include guest network and local services, direct device control, foreign plugin hosting
and collaboration transport. A new operation name cannot change those boundaries.

## Checks run

- Joined spine Appendix A to the 46 code headings, SDK builders and trait rows by kind
  and checked their shapes. Matched 19 assets separately. Matched 45 shared extensions
  to SDK rows including three withheld, one deferred and one reserved. All twelve
  document family headings have SDK features, readers and edit accessors.
- Compared the 22 host plans' level tables with kinds §§2.13, 3.2 and 6. Read names in
  the first column of rows with L0–L3 in the first 210 lines, strip version suffixes,
  expand grouped names and exclude app-local names. Compared all 1,430 kind cells
  (852 targets) and 990 extension cells (184 targets). Each extension target has at
  least one candidate kind in that host, treating category names as sets. Eight cells
  are withheld (five geometry, one scene, two reactor). This test cannot establish
  version, slot, phase, permission or implementation compatibility.
- Recounted [K01–K141](../kinds.md#5-traceability-the-141-workflow-kinds) by row.
  The old summary said 86 covered. The rows gave 84 covered, 48 losses and K96 with
  a native-only description. Classify K96 as a loss for DC019. Move K12, K22, K52,
  K55, K79, K85, K87, K93, K101 and K103 to loss. K12 includes the deep-image claim
  in its heading even though its narrower auxiliary-plane contract remains possible.
  K93 inherits the limitations of K87 and K127. The recount gives **74 covered, 59 with loss,
  one after core, six unsupported, one outside the kind list**. These are design labels.
- Joined IDs from the 23 earlier TSVs to table rows and bold list entries in the 17
  workflow check files, plus audio §3 heading tags and expanded §4 ranges. Each ID
  001–100 per inventory appears once. Of 2,300 IDs, 2,000 have individual proposed
  checks, 34 have direct audio tags and 266 still depend on groups. The separate
  [product index](../apps/README.md) summed to 332 (79, 200, 53) at pass 19. The
  [pass 20 audit](../needs/checks/coverage.md) revises seven underlying grades and
  recounts the operation censuses independently.

### Reproducible counterexamples

These finite comparisons ran in temporary local probes. They test design rules independently
of the future registry generator, runtime and adapters.

1. For four ordered operation positions vary the required prefix length from zero to four.
   Cross every four-bit known-schema mask, two slot offer masks and a grant mask.
   Compare indexed binding with set membership for **327,680** combinations. Reject
   unknown schemas first, missing required slots next, then distinguish unavailable
   optional operations from denied calls. In 106,496 combinations all required schemas
   were known but an optional one was unknown. Unioning offers falsely bound 2,080
   combinations where neither slot sufficed. With position 1 absent in a four-row table,
   compaction redirects index 2 to row 3.
2. For all 256 subsets of eight sample frames, form maximal contiguous intervals. Compare
   containment in one interval with pointwise membership for all 36 nonempty half-open
   spans. They agreed on **9,216** queries. A single enclosing range admitted 4,092
   requests crossing gaps. For example, a scan of frames 0 through 2 cannot use a grant
   for frames 0 and 2 alone.
3. For source and destination width and height independently use 0, 1, 2, 63, 64, 65,
   4095, 4096, 4097 and the maximum unsigned 32-bit value. Compare exact positive
   resampling ratios in [1/64, 64] with wide integer cross-products. Of **10,000**
   grids, 1,849 pass this scale test alone. In 85 passing cases a product by 64
   exceeds 32 bits. Memory, encoder, aspect, plane and frozen-stream checks still apply.
4. Enumerate every placement of page breaks between adjacent frames for scans of length
   1 through 13. Advancing by the returned length visits each frame once across **8,191**
   partitions. Advancing directly to the requested end loses frames in the 8,178 partitions
   whose first response is short. The [Job example](../sdk.md#514-job-and-placement-data)
   checkpoints the consumed index and reacquires its input.
