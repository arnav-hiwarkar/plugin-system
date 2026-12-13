# D26 · EffectCraft undo and queue negatives

2026-12-13 15:48 UTC. **Source** pin `plugins-effectcraft@c365cc90aa69`. E and R stand for `crates/engine/src/` and `crates/render/src/`. S-19/21/24/39 appear as E-19/21/24/39 in the installed joins. **Paper** cases, **hypothesis** outcomes.

## Verdicts

- **X26 true if Jobs use the helper.** `edit_inner` saves whole-project snapshots. `collapse_undo` finds the baseline by `Arc` identity and drops the whole suffix, including the mask entry. The mask stays visible until `undo` restores the baseline. The only caller is synchronous `SplitPrecompose`. `poll_track` separately writes frames before finish. (source · E/session/edit.rs:89–100,164–178; E/background/jobs.rs:326–333; E/cmd/scene_detect.rs:130–167; E/analysis/tracking.rs:350–370.)
- **X31 narrowed.** `add_one` stores a comp ID and settings. `start_render_with` captures the live project at start and `run_items` clones the worker project. Both viewer and queue reach `Renderer`. Native Classic 3D shades with every active, enabled non-environment light. `FxHost::comp_scene` selects `.first()` on both routes. The pinned guest has peer reads and no scene import. (source · E/cmd/render_queue.rs:620–648; E/render_queue.rs:407–426,480–497,751–778; crates/host/src/lib.rs:47–76; crates/export/src/pipeline.rs:552–587; crates/ui-egui/src/frames.rs:2180–2184,2260; R/three_d/compose.rs:496–498,527–546; R/three_d/light.rs:119–131,214–220; R/pipeline.rs:891–895; R/fx_host.rs:35–56,166–168; crates/effects/src/plugin.rs:296–329.)
- **X31 stage mismatch confirmed.** For an ordinary peer, `layer(id,false)` reads raw source and `layer_at(id,t,false)` reads masked prefix zero at the same time. The pinned test asserts this difference. The legacy guest merges both stages into the timed false branch at other times. (source · R/fx_host.rs:70–96,170–195; R/pipeline.rs:1469–1496,1694–1725; R/tests.rs:1421–1439; crates/effects/src/lib.rs:661–669; crates/effects/src/plugin.rs:665–677.)

## Exact replacements in `docs/system/apps/effectcraft.md`

### §3.7, lines 441–444

Before

```markdown
A Job runs in units (D58). `cx.checkpoint(&cursor)` commits the unit's transaction and its cursor together within
`job.cursor` (1 MiB). All committed units of one run collapse into one native undo step through
`collapse_undo` (`E/background/jobs.rs:326`). The run holds no write lock between units. A checkpointing Job has no
total time cap. `job.concurrent` (2) Jobs run per installation. Reopening a project never resumes a Job.
```

After

```markdown
A Job runs in units (D58). `cx.checkpoint(&cursor)` commits the transaction and cursor together within
`job.cursor` (1 MiB). Record changes by run and destination. Fold only that run's edits at its last committed
position, rebuilding surviving undo states in their original order. Validate dependencies and the final state
before replacing history. `collapse_undo` (`E/background/jobs.rs:326`) truncates unrelated entries.
Keep speculative tracking private. Refuse an unsafe overlap with `Conflict` before publishing a unit.
If a user edit would invalidate the open group, close the group and stop the run before recording the edit.
Undo of unfinished work also stops the run. Both stops invalidate the cursor. Release the write lock between
units. A checkpointing Job has no total time cap. `job.concurrent` (2) Jobs run per installation.
Reopening a project never resumes a Job.

case: Start with empty history and room for eight entries. Checkpoint A opacity keys at frames 0, 1 and 2
(10%, 20%, 30%). Between units 2 and 3, use native `mask.setVertex` to move B's vertex 0 from (8,8) to (12,8) px.
Expect history [mask edit, Job], oldest first. Track (key count, vertex x in px) through both undos and
both redos: (3,12) → (0,12) → (0,8) → (0,12) → (3,12). Require the original key values on redo.
The pinned helper yields only (3,12) → (0,8). A no-op Job leaves only the mask entry. Repeat with unit 3
writing the path with its unit 2 stamp. Expect `Conflict`, cursor 2, two keys and the user's vertex at 12 px.
```

Trace · Checkpointed tracking uses `cx.checkpoint(&cursor)` and `tx.keys_set` under `document.edit`. Native mask path goes through `mask.setVertex` (E/cmd/mask.rs:52–54,118–138,198–215).

### §3.1, line 234

Before

```markdown
| Queue row | queue id, submitting revision, composition snapshot, span, render preset, outputs, status, progress, optional run stamp | immutable snapshot, destination shown as a label only |
```

After

```markdown
| Queue row | queue id, submitting revision, composition snapshot, span, render preset, outputs, status, progress, optional run stamp | pin the snapshot and both preset versions at `tx.enqueue` commit; start resolves inputs from that pin; destination shown as a label only |
```

### §9, lines 1273–1277

Before

```markdown
12. **Queue and joined output (L2).** `tx.enqueue`, stamped notices, file outcomes, `Streams` and `MuxPlan`: change items 9 and
    19. *Proof:* enqueue three rows from a data file under `batch@1`. Nothing starts before confirmation. Edit the
    composition after enqueue. Check the output against the pinned revision in its run stamp. An exporter
    receives picture and sound in presentation order. Cancel after staging file two but before handoff of the set and expect no publication. Repeat during a switch
    with an outside replacement and require [guarded recovery](../permissions.md#output).
```

After

```markdown
12. **Queue and joined output (L2).** `tx.enqueue`, stamped notices, file outcomes, `Streams` and
    `MuxPlan` cover items 9 and 19. Validate required plan inputs against the pinned row before dispatch.
    Resolve Source and Masked explicitly through one resolver for viewer and queue at either time. Include
    stage, occurrence and sample time in cache identity. Refuse an unsupported required stage before pixel delivery.
    Withhold live sampled lights until both routes resolve and cache all supported lights by ID and
    transform at each shutter sample. Refuse a missing required light before dispatch or publication.
    Offer explicit bake or manual input where supported.

    case: Under `batch@1`, enqueue three data rows. Use the same comp for rows A and B, enqueue A on red,
    change the solid to green, then enqueue B. Before confirmation expect no output. Decode A as red and B
    as green at frame 0, with distinct run stamps naming their enqueue revisions. At the pin both read green.
    A no-op submitter leaves the queue and files unchanged.

    case: At frame 0 in Classic 3D, light a white card (accepts lights, 100% ambient) with active red and
    green ambient lights at 25% and 50%, red first. A separate black probe patch writes the sum of sampled
    lights. Require both patches to give linear RGB (0.25,0.50,0) within 1/1024 in the viewer buffer and
    decoded float EXR at the same revision. Use full-resolution linear CPU renders with draft and blur off.
    Reverse the light order and expect the same color and IDs. Restore order, warm the cache and change
    green to 12.5%. Expect (0.25,0.125,0). The pinned adapter loses green and shows only green on reorder.
    While withheld, require a refusal with no guest dispatch or output file. A no-op probe leaves black.

    case: At frame 0, bind a static 200 × 100 px opaque green peer with an unfeathered Add rectangle
    80 × 80 px centered at (50,50) px and an Invert effect after masks. Match the probe and peer grids.
    At (50,50) and (150,50) px, both read routes give Source alpha (1,1) and Masked alpha (1,0).
    Both give green inside. Encode (sample alpha, sample green, 0) as opaque markers over black. Compare
    viewer and decoded queue markers. Repeat requesting frame 1 while rendering frame 0, with a warm cache.
    The pinned timed false branch gives Source alpha (1,0). Withhold any stage that cannot meet the contract.
    A no-op probe leaves black.

    The exporter receives picture and sound in presentation order. Cancel after staging file two but before
    handoff of the set and expect no publication. Repeat during a switch with an outside replacement and require
    [guarded recovery](../permissions.md#output).
```

Trace · Delivery uses `tx.enqueue` with `document.edit` and `files`. A native control needs no guest grant. A light-aware effect needs `missing:sampled-light` with scoped `document.read`. A peer composite uses `layers.layer` and `temporal.at` with scoped `media.read`.

## Full replacement row in `docs/system/plan/joins/effectcraft.tsv`

```tsv
AE026	ui.page,interact@1,raster.effect,layers.layer,missing:sampled-light,asset.preset	common::OwnData, media.read(Layers)[occluder], document.read[light]	workspace + center handle	E-01,E-02,E-03,E-04,E-05,E-06,E-08,E-09,E-10,E-11,E-12,E-13,E-14,E-15,E-16,E-17,E-20,E-21,E-23,E-24	gpu-plan	Withhold live light binding pending scene parity across viewer and queue. Reject a missing light ID. Offer manual center or explicit bake	lens stack, center, occlusion source and intended light	native projected flare sprites with occlusion	Save two locally authored flare centres at x=12 and x=32 on black and bind the second by ID. With the chosen flare preset's isolated core, decode its centroid at x=32±0.5 after reversing source order and at x=37±0.5 after dragging that source by +5. null: black contains no flare core.	partial	paper:W05:AE026
```
