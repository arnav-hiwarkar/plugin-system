# EffectCraft automation · 50 second checks

[Product tasks and sources](ae.tsv) · [Selection evidence](ae-evidence.md#product-ledger) · [Review 07](reviews.md#07--effectcraft-automation)

**19 full, 26 partial, 5 blocked on paper.** This slice includes the physics bake,
the bend with controller layers, all scripts and panels, and their interchange and
delivery neighbors. Each row below challenges a different primary test. The seven original
arrows compare with review 01. [Review 10](media.md#four-grade-changes) revises
AE087, AE092 and AE093. The grading unit is the operation in the row.

[Baseline](../../redesign/BASELINES.md) kit `7c9c70be34e1` contains package validation
and storage in `crates/ext-{core,store}/src/lib.rs`. The author calls below belong to
[proposed API 4](../sdk.md) at `fe0fa21`. Source references use EffectCraft
`c365cc90aa69`, relative to `crates/<name>/src`, with E = engine, K = keyframe,
P = project, R = render and X = export. A native implementation is evidence about
the adapter work. It cannot establish an [offered operation](../apps/effectcraft.md#2-kinds-hosted-and-slots).

## What an author can submit

| Phase | Typed exchange | Where to stop |
|---|---|---|
| Capture | [Invocation](../document-api.md#9-selection-focus-and-invocation) fixes the view, clicked target, active composition, clock and selection epoch. Read `doc.selection_in(domain)` and `Page<KeyTarget>` under the declared `document.read` fields. | A click outside selection leaves it intact. Do not interpret an omitted neighbor as the end of a track. Reject an away-and-back selection even at the same count. |
| Build | [Edit](../document-api.md#5-edit-once) under `document.edit` uses `tx.motion()?.layer(comp, init) → Result<Made<LayerId>>`. Locate its fixed transform with `tx.child`, then address a property with `PropertyRef::Created(made.property(key)?)`. | The snapshot cannot read the proposed layer. Check result kind, owner and list length before commit. Report the failing input index. A locked member, bad reference or unauthorized indirect change discards all writes. |
| Preview | A [docked panel](../ui.md#82-staged-preview-in-a-panel) calls `cx.stage` from the captured base, then `commit_pending` on fresh Apply or `cancel_pending`. A command using `preview@1` instead ends with `cx.open_page(page, Bind::Draft(id))`. | Restage replaces the candidate. A failed restage invalidates it. Intersect page and command grants again at acceptance. Never publish from drawing, wait on a page or export its trial state. |
| Settle | [One command](../sdk.md#510-session-entries-and-command) submits at most one transaction. Check the host receipt by invocation and batch digest. Restore graph **and selection** on undo. | `Ok(())` means submitted. Resolve an unknown outcome before retry. Stale Apply gives `Conflict`. An expired authorized handle gives `StaleHandle`. Missing authority gives `Denied` before lookup. |

E/session/edit.rs:52–104 clones project and editor state, synchronizes dependent
properties and queues invalidations. Undo at 164–182 swaps projects and sanitizes
selection. For API 4 delay even pending work until validation succeeds and store
before/after selection with history. E/cmd/batch.rs:66–118 executes successive
native commands and can retain a prefix. Do not expose that dispatcher. A list
costs one step but every encoded value counts toward [draft limits](../document-api.md#lists-history-and-jobs).
A Job checkpoint publishes a unit and ends handle leases. On cancellation discard
the open unit. Offer to keep the last checkpoint or undo the group. Neither choice
can retract a delivered file.

## Controllers and expressions

### Duik and the meaning of selection

[Duik Auto-rig](https://duik.org/guide/Angela/guide/bones/autorig/index.html)
recommends tip first for unparented art. [Limber](https://limber.docs.animatable.co/new-limbs/)
fills roles from the other end. Click hand, elbow, shoulder, then elbow, hand,
shoulder with the same stack and primary. Both yield the same ordered layer page.
Use existing validated parents or request explicit roles with `cx.ask`. Match `Answer::Given` against the
selected IDs. On `Cancelled` stop before any edit. Show the chain before creation. Click history is unavailable.

1. Create or reuse an admitted control and two bone transforms. Stage
   `parent(child, Some(parent), compensate)` in dependency order. Compensation
   only preserves the captured pose. Reject cycles and singular inverses first.
   E/cmd/layer/parent.rs:241–264,399–414 can return no fixes yet still set a parent.
2. For [two-link IK](https://duik.org/guide/Angela/guide/constraints/kinematics.html)
   bind the wrist and independent rest inputs using [an expression plan](../document-api.md#expressions).
   Name each property, occurrence path, clock, zero offset and authored or evaluated
   sample. Map both ends into the same parent space with `SpaceMap`. Call a pure
   `expr.function` with values and bend sign. Never bring a solved child back into
   its own dependency chain. For equal lengths 5, reach (6,0) gives (3,±4) at
   the elbow. Translating both ends equally must preserve angles. In this fixed
   length test reject zero reach and distances above 10. Stretch is another mode.
3. Check `PropSpec::expression`, grammar and units before `set_expression`.
   `authored()` reads the source, status, diagnostics and bake identity without
   running it. `sample(times)` returns ordered evaluations, up to 32 per call.
   A missing package gives a diagnostic and either a flagged bake or `Missing`.
   Refuse both for a fresh bake. Keep ranges as UTF-8 byte offsets. The native
   evaluator detects recursion in expr/src/lib.rs:141–160. It still needs bound
   inputs and per-occurrence checks.

| ID | Verdict | Second check and refusal |
|---|---|---|
| AE025 | Full | [Newton](https://www.motionboutique.com/files/newton4/) uses rectangles for ordinary footage. Pick those bodies explicitly. Start the solve before the cropped output interval and compare to a slice of the whole fall. A cold restart at crop-in changes velocity. Write all keys in the last Job unit. |
| AE052 | Full | [Bendio](https://bendio.docs.animatable.co/attach-points/) exposes eight attachment origins. Bind just the chosen origin and shared bend controls. Animate slot two while following one, then rebind. Apply the source parent exactly once, even with follow-rotation off. |
| AE053 | Partial | Reuse one wrist for two chains. Swap click order as above. Without roles the host must ask. Rename one elbow, copy the other chain and ensure only the bound controllers drive it. |
| AE054 | Partial | [Rubberhose](https://battleaxe.co/rubberhose/docs/power) removes all path keys on unbake. Use the [bake Job ticket](../document-api.md#motion-host-operations), then restore only a matching record. One edited path blocks the whole restore. E/cmd/prop.rs:1517–1577 converts one property and sorts reversed times. |
| AE055 | Full | [Pose instructions, pp. 3–4](https://s3.amazonaws.com/appforest_uf/f1627806410631x811112555355082400/Joysticks_n_Sliders_instructions_v1.7.pdf#page=4) require even unchanged keys. Map frames 0…4 into each track, including reverse, and capture constants. Delete one repeated key. Equal evaluated values cannot repair the missing pose. |
| AE056 | Partial | Reverse guide vertex order without changing its outline. Reconfirm root and tip, then check pin attachment and mesh revision. An unchanged painted shape cannot establish the old attachment. |
| AE059 | Partial | [End only](https://aescripts.com/ease-and-wizz/) changes when a third linear key is appended. At ¼ the value, velocity and nearest key can all stay identical. A captured final segment needs rebinding. |
| AE061 | Full | For [linked swatches](https://www.sandervandijk.tv/tools) nest one transparent palette composition P in A and B. Bind the authored color through each local `InstancePath::root(owner).through(paletteLayer)`. Reject a direct A→B read. Remove B’s hop. Only A can still resolve P. |
| AE081 | Partial | [Expressionist](https://supa.supply/expressionist/manual) loads the first listed property. Toggle mixed enabled states independently. Reject an invalid plan for the entire group. E/cmd/prop.rs:794–850 can disable bad source and skip ineligible fields. Host code editing gives no multi-cursor guarantee. |

## Timing and layout

### Flow across different segments

[Flow](https://aescripts.com/flow/) separates a normalized preset from the graph
it edits. Store four finite coordinates independently of the target. On Apply page
[the selected keys](../document-api.md#keys-and-time) in property and local time
order. Call `page.pin_key(row)?` **before** advancing a 512-handle page.
Use `SavedKey` across actions and resolve again on the current selection. Rejoin the pair
across a page boundary only when the complete native neighborhood agrees in both
directions. K/lib.rs:574–597 omits muted keys during evaluation. Editing through
one would change the curve heard or seen after unmuting.

For handles (x₁,y₁), (x₂,y₂), signed scalar change v and duration d in local seconds,
write outgoing influence x₁ and incoming influence 1−x₂. Their speeds are
`v y₁ / (d x₁)` and `v (1−y₂) / (d (1−x₂))`. For (¼,½), (¾,1¼),
+8 over one second gives +16 and −8. For −12 over two seconds use −12 and +6.
Compare the curve at matched normalized times, including overshoot. Preserve
crossed time handles within the native interval. Reject nonpositive duration,
unrepresentable vertical tangents and missing explicit speeds for a flat segment.
Spatial progress uses arc length in K/lib.rs:682–706. A signed scalar conversion
cannot be applied to each coordinate of an unsplit spatial path.

Use `ease_many(&[(KeyId, Side, Ease)]) → Result<()>` for facing manual scalar
cubic sides. For mode, component or value changes call
`tx.keys_set(property, &records, KeyMode::Upsert) → Result<Vec<Made<KeyId>>>`
preserving IDs and all untouched fields including opposite sides, interpolation
flags, spatial tangents, roving, labels and mute. Check automatic neighbors.
K/lib.rs:748–768 preserves **old** sides on an equal-time write. In a 0→8
one-second test with ¼ influences, changing normalized y₁ from 0 to 1 with y₂=1
requires midpoint 7. Native `set_key` kept 4.

| ID | Verdict | Second check and refusal |
|---|---|---|
| AE057 | Full | Save and reload the curve above. Select keys 512 and 513 across pages. Replace one at the identical tick after staging. A new key generation must cancel Apply. |
| AE058 | Full | [EaseCopy](https://aescripts.com/easecopy/) also offers pass-through. Equal normalized slopes on adjacent secants +2 and +6 demand different speeds. Preserve facing handles for this task. Never silently force a shared velocity. |
| AE060 | Full | [Rift](https://aescripts.com/rift/) separates start, in, out, keys and markers. At −200% stretch, start +4 and desired world shift +10 require local shift −3. A tied marker is legal. A duplicate key tick fails. Check the final set simultaneously. |
| AE062 | Full | Capture [operator inputs](../document-api.md#contents-controllers-and-pins) before moving groups. Half of a shared trim on lengths 2 and 6 reveals 2 and 2. Splitting into independent trims reveals 1 and 3. Refuse that split. R/shapes.rs:272,383–390. |
| AE063 | Partial → Full | [True Comp Duplicator](https://aescripts.com/true-comp-duplicator/) reuses a shared child. Deep-copy A→C and B→C,C with one [IdMap](../document-api.md#fragments-and-copies). Require one C′, three paths and distinct overrides. E/cmd/project_items.rs:228–279 remaps within each item. Name-only expression repair remains outside this typed test. |
| AE064 | Partial | Two overlapping opaque children at group opacity ½ produce alpha ½. Moving the opacity onto each yields ¾. Refuse even when timing maps cleanly. See E/cmd/layer/timing.rs:338–425,573–600. |
| AE065 | Partial | [Auto Crop](https://batchframe.com/support/manuals/auto-crop) excludes Expand during Crop Duration. Test an in-bounds middle frame first. `RenderSpec` has no time field. A timed media input may omit layer masks and effects. Require a timed isolated layer result. Off-canvas recovery is a stronger Craft test. |
| AE066 | Full | One entry stores tags and old solo bits in [node bags](../persistence.md#10-plugin-owned-data-on-nodes-and-documents) under `common::ReadData` and `common::SetData`. Reject `tx.select` if replacing the set would clear a withheld layer. Detect a user's later solo edit before restoring. |
| AE067 | Partial | After `layer.precompose` returns the outer layer, child and moved-id map, a snapshot read still sees the original. Do not compute a new crop from the old combined mask. |
| AE068 | Partial → Full | [Workflower linked mode](https://workflower.constantin-maier.com/layer-functions/adjustment-layers) copies effects on refresh. Use `tx.set_data` for membership. Stage effect copies and scalar bindings to one controller in the same panel edit. Diff by ID on refresh. R/layers.rs:616–621 adjusts the backdrop instead. A nonmember between members must stay untouched. |
| AE069 | Partial | [Moving and static pins](https://docs.mamoworld.com/ebook/content47.html) require live bounds at the current or marker time. A 100→200 px width plus 30 px padding gives 130→230. A later translation moves only the moving pin. Font substitution invalidates both. Session `bounds` has no matching expression binding. expr/src/host.rs:524–547 ignores extents. |
| AE070 | Partial → Full | [TypeMonkey, pp. 1–3](https://aescripts.com/pub/media/author/author_media/ebberts-zucker/TypeMonkey%20User%20Manual.pdf) moves the camera and type without slowing the word entrance. Bind the actual marker fields as below. The static camera test in review 01 still fails. |
| AE071 | Partial → Full | [Font Manager](https://animography.net/products/font-manager) imports kerning. Read picked metrics under `files::Open`. Save symbol links as `SavedNode` and resolve again before layout. Place `LayerContent::Nested` per occurrence. Verify AV and AA against the primary proof, then stagger two uses of A without changing their shared source. |
| AE072 | Partial | [TextDelay](https://www.plugineverything.com/textdelay/) delays eased motion. Change the earlier animator after capturing the curve. A current modifier delta cannot supply the changed history. Exclude rotation and Z from the reference. |
| AE073 | Partial | Change a counter after baking 009→010. Held fragments remain stale even if padded widths agree. Require a new bake until live styled source text accepts the formatter. |
| AE074 | Full | Import picked basic cues as held fragments, blank gaps explicitly and pair each occupied span with a fixed rectangle. For times in seconds and rate r, use [ceil(ar), ceil(br)) for [a,b). At 25 fps [1,41) ms includes the sample at 40 ms only. A cue containing no frame sample must be reported before quantization. |
| AE075 | Partial | Keep original rational cue times beside display keys. Round-trip [1,41) ms after a group move without shifting its endpoints to frame boundaries. Deny a remote subtitle request before creating any row. |

**Why AE070 changes.** A marker's `time: Time` is a field in the [motion schema](../document-api.md#motion-schema).
Create cues with `tx.motion()?.marker(owner, init) → Result<Made<MarkerId>>`.
Bind three marker time fields as authored inputs with offset zero. Add a linear
clock ramp and three fixed aim points. Seven arguments fit the [function signature](../sdk.md#58-exprfunction-and-tablefunction).
Convert the ramp to the same clock as the cues. A pure piecewise interpolation
can now follow a moved cue without sampling any property at a guest-chosen time.
Start with the first word visible. For later words use a two-tick entrance
ending at each cue, independent of camera speed. Reject non-increasing
times and missing links. The test fixes membership and requires typed marker inputs,
an expression-eligible aim and stable marker IDs. P/settings.rs:275 and
E/cmd/markers.rs:53–65,143–151 currently rely on position or nearby time and snapping.

## Panels and delivery

### FX Console and capture authority

The [gallery](https://www.videocopilot.net/blog/2016/10/new-workflow-plug-in-fx-console-is-now-available/)
holds multiple captures and supports sampling. A [user-assigned shortcut](../ui.md#37-menus-and-context-menus)
can launch the registered panel. There is no need for a command to open an arbitrary dock.
Keep search, placement, capture and export separable so refusing one leaves earlier work intact.

1. Search `doc.catalogue(&[CatalogueKind::Effect])` by title. Disambiguate by
   category and stable type ID. Recheck the chosen type and `child_slot` on each layer. Stage
   one `tx.create(ty, place) → Result<Made<NodeId>>` per layer, then Apply once. E/cmd/effect.rs:273–311
   and effects/src/lib.rs:915–927 accept names. Never retry a vanished ID by name.
2. On a separate action bind the committed composition, revision and tick.
   Under `media::Pixels` request [evaluated pixels](../document-api.md#evaluated-pixels-and-statistics)
   at scale 1 with no crop, isolation or trim. Only `Ready(RasterSource)` can
   produce a capture. Leave the index unchanged for `Empty`, `Missing`,
   `Pending` or a denied dependency. Check actual grid, time, association and
   color. Read tiles relative to the origin in `source.grid()`, at most 64 MiB per
   `source.read(region)`. The [viewer tap](../ui.md#46-images-textures-and-frame-taps) drops frames.
   E/cmd/viewer_cmds.rs:157–170,310–323 stores a single snapshot with viewer
   choices and converts to straight display bytes. Neither is the full gallery.
3. Under durable authority keep an immutable encoded image plus its identity and
   interpretation in the [project index](../sdk.md#85-settings-and-the-store).
   Use `cx.store(Scope::Project)?.index().write(key)`. Keep thumbnails in
   evictable cache. Sample and export PNG from the captured bytes. At 1920×1080, tight RGBA32F needs 33,177,600 bytes. Eight
   raw captures fit a vacant 256 MiB index before overhead. Nine exceed it. Charge
   actual bytes in pages up to 1 MiB. On quota failure do not advertise a partial image.
4. Check the [partition before lookup](../permissions.md#package-resources-settings-and-store).
   Export one selected capture with a fresh `files::Save` gesture, straight alpha
   and a verified profile. `pick_save(filter, name)` returning `None` ends the
   action. With a picked `FileRef`, call `create(&file)`, write and `publish()`.
   Revocation retires derived access. Await the [outcome](../sdk.md#file-outcomes)
   before reporting delivery. Undoing the placement cannot recall a file.

| ID | Verdict | Second check and refusal |
|---|---|---|
| AE076 | Partial | [Motion Studio](https://mtmograph.com/products/motion) can preserve position on pivot change. Anchor delta (2,0), scale (2,1) and 90° turn need parent delta (0,4). A varying turn defeats one offset. E/cmd/layer_menu.rs:290–342. |
| AE077 | Partial | Reorder [widgets](https://motiondesign.school/products/motion-tools-pro-2025/) while an activation is in flight. Reject the prior widget generation. Dropping a script link cannot authorize code. |
| AE078 | Partial | Resolve two favorite actions with identical translated names by declared ID and version. Unavailable command bindings remain disabled even when the catalogue has another match. |
| AE079 | Partial → Full | In the granted gallery above, capture the same tick before and after a color change. Purge the cache. Sampling the first image must still return its old color. Refusing PNG leaves the accepted effect in history. |
| AE080 | Partial | Store inert arguments with the profile button. Change its command schema, import the layout and require rebinding. A saved answer cannot satisfy a later file picker. |
| AE082 | Partial | [Free edition](https://aescripts.com/automation-toolkit) supports loops and conditions. Compile the bounded button as solid creation, opacity change and rename via draft references. Deny a hidden predicate before branching. No dynamic macro registration follows from `asset.macro`. |
| AE083 | Blocked | [While and until](https://docs.mamoworld.com/automation-blocks/block-reference/loops/) can differ on the very first iteration. A finite macro with checked stops cannot run a user program. Reject before iteration one. |
| AE084 | Partial | Fit a two-ended fragment to a shorter layer. Scale unprotected intervals and speeds only. Reject when fixed spans no longer fit. [Expression baking](https://help.misterhorse.com/hc/en-us/articles/4828682494865-Convert-animations-to-keyframes-usually-for-Lottie-Bodymovin-compatibility) is a separate conversion. |
| AE085 | Full → Partial | [Select two layers and Apply](https://motionbro.com/help/how-to-apply-presets-in-after-effects/) requires pair creation. [EC rendering](../apps/effectcraft.md#ordered-stack) consumes an existing pair. [Timeline](../document-api.md#72-timeline) describes a clip cut. [Preset application](../sdk.md#46-presets) needs an owned placement. None specifies a panel edit carrying both layer occurrences, interval, transition and preset together. |
| AE086 | Partial | Drop a local asset after changing the destination tab. Reject expired source and destination handles. A preview or package identity supplies neither a download nor a fresh file grant. |
| AE087 | Full | Replace the media override on one nested layer and exposed slot. Check both revisions at restore. A global `tx.relink` would also change the sibling. See [older templates](https://help.maxon.net/mxs/en-us/Content/html/Tips_Tricks_Extras.html) and E/cmd/essential.rs:642–661. |
| AE088 | Blocked | [Overlord](https://battleaxe.co/overlord) can transfer editable art. Verify two independently editable paths after picked-file import. A flattened image cannot prove a live transfer. |
| AE089 | Blocked | Differentiate a local cache hit from a new provider query. With no provider authorization, report unavailable even if the search string matches a cached filename. |
| AE090 | Partial | [Swap](https://mtmograph.com/products/boombox) at 24 fps with cue 12→5 and playhead 30 needs layer start 18→25. Both hit sample 60,000 at 48 kHz. [EC §5](../apps/effectcraft.md#5-ui-integration) withholds `PreviewSource::Item`. A thumbnail cannot audition sound. |
| AE091 | Blocked | Style offline attributes twice, then move beyond the supplied tile set. No live lookup or repeated edge tile is a valid continuation. |
| AE092 | Partial | [MKV](https://www.autokroma.com/Influx/) with audio starting later than picture requires stream IDs, time bases and first timestamps in `ImportReport`. Preserve the delay through seek. E/cmd/file.rs:453,589 handles native probe and adoption. |
| AE093 | Full | Export two shape trees with equal sampled frames but different trim grouping. A timed traversal must preserve operator scope or report loss before staging JSON. |
| AE094 | Partial | Bind an archive bitmap by digest. Replace its bytes under the same name after preview. Reject stale import and verify the actual exported archive separately from the working composition. |
| AE095 | Full | [One software MOV profile](https://www.autokroma.com/AfterCodecs/) uses `Streams` and `Output::Mux`. Preserve both timestamps through drain. Compare the last impulse with the decoded picture clock. X/lib.rs:311–325 selecting a writer alone proves neither feed. |
| AE096 | Partial | X/lib.rs:527–547 carries centisecond error. Twenty-four equal frames need twenty delays of 4 and four of 5 to total 100. Reject a repeat outside the approved run. |
| AE097 | Partial | Reverse two same-title rows with different images and two targets each. Require four distinct frozen inputs and inspect delivered content, even if all queue notices say Finished. |
| AE098 | Blocked | [Parallel control and remote progress](https://aescripts.com/bg-renderer/) require more than a scoped status page. An unrelated submitter's update must never reach this panel. |
| AE099 | Full → Partial | [QueueMaster](https://aescripts.com/queuemaster/) routes by bin label. P/item.rs:48–55 carries a color/src/lib.rs:171 enum. E/settings/prefs/queries.rs:14–16 allows mutable RGB. `common.label: Option<Colour>` lacks the indexed identity of `KeyLabel`. Distinct slots with equal colors cannot safely select different presets. |
| AE100 | Full | [PreFlight](https://aescripts.com/preflight/) distinguishes layer and output errors. Use `has_sound`, `sound` and `solo`. `audible` precedes gain. R/audio.rs:103–117,377–383 separates mute and gain. A silent sample alone proves neither a muted switch nor a disabled output. |

Two candidate repairs for a later design review would preserve intent without
guessing. For AE085 take both layer occurrences, their revisions, the overlap
span, transition type and preset in one motion edit returning a new placement.
Reject a moved endpoint before inserting anything. For AE099 project an opaque
slot key alongside the display color. Recoloring a slot must preserve its route.
Reassigning the composition to another slot must change it.

For AE100 use [anchored findings](../document-api.md#6-propose-a-fix) on the
reachable delivery revision, complete text and explicitly checked switch fields.
A checker returns `Result<Vec<DocFinding>>` with at most 128 per page. A proposed
fix needs `Propose<Op>` and `document.propose`. The host reviews it. Reject a
changed source with `StaleRevision` and an unmappable anchor with `StaleAnchor`.
Check layer switches only. The queue preset reference alone cannot establish output audio settings.
An incomplete check cannot clear delivery. EC lacks `live@1`, so rerun on demand.

### A batch with two rows and two targets

[Templater 3.8](https://support.dataclay.com/templater/content/introduction/welcome/whats_new.htm)
allows per-target settings, module and name. It can fall back on a template mismatch.
[Output names override row IDs](https://support.dataclay.com/templater/content/how_to/output/creating_custom_output_file_names.htm).
Keep the two identities separate. A missing reviewed preset must stop that Craft
request before rendering. Never select a different output profile by title.

1. Freeze keyed rows under one source revision. [Connector](../sdk.md#511-providers)
   `pull` fills a `RowSink` and returns `Pulled { revision, next }`. Reject a duplicate
   across pages. EC offers template sources but no general table read. A bounded
   command can parse a picked snapshot directly. Bind row key, target, template
   revision, typed substitutions and media digest. Validate every required slot.
2. **Counterexample.** Edit one title to A, enqueue it, change to B, enqueue again
   in the same draft. [Both freeze B](../document-api.md#render-queue). Nor can a
   new draft copy go straight into `RenderRequest.composition: CompId`. Prepare
   separate copies in a reviewed edit and reacquire actual IDs before queueing.
   This costs another undo step. Alternatively checkpoint each edit and enqueue
   on an existing working copy. Cancellation can retain earlier units. Do not
   promise one indivisible batch across those checkpoints.
3. For each row and target, query [both preset classes](../document-api.md#motion-host-operations).
   Bind `RenderPresetRef`, `RenderOutput::Preset(OutputPresetRef)`, exact half-open
   range, relative name, saved write `Location` and distinct opaque batch token.
   Listing versions also needs `files::Folder` and authorized contents. A write
   root alone cannot list. If v009 exists, request v010 create-new. Another writer
   winning requires reconciliation and fresh review. Do not silently increment.
4. [Enqueue](../sdk.md#710-the-render-queue) returns `Result<Made<QueueId>>` under
   `motion::Enqueue`, document edit and `files::Location` with saved write authority.
   A bad preset class or range gives `InvalidArgument`. A changed preset revision
   gives `Conflict`. One committed request creates one
   waiting row with one output. Patch inactive versions only. Start exact row
   versions with confirmation or reviewed batch coverage. Otherwise expect
   `NeedsUser`. E/cmd/render_queue.rs:591–638
   deduplicates composition IDs in a native list. E/render_queue.rs:705–780
   snapshots at **start**. The adapter must preserve the version at enqueue
   commit and route only the confirmed rows.
5. Match `RenderStamp`, output and file IDs across stop, retry and reopen.
   Read `runs()` then terminal `run.files()` under separate queue read scope.
   A retry changes run ID. A notice may have zero files. Verify the actual title
   and image after decoding each published file. Revoke before the second handoff
   and require no second delivery. Repeat [after handoff](../permissions.md#output)
   before its first move. The broker must finish or reconcile that item. Preserve
   earlier deliveries. No render event grants access to the publisher's receipt.
