# PK-FOOT-r2 · Cross-editor footage closing set

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-FOOT-r2, file written 09:05 UTC, sha256 of
> the original `b6044e2bad46533b…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: (none) **Delivered, not accepted.** Votes are in the V records; findings in the
> [register](../../LIMITS.md).

15 December 2026 · PK-FOOT-r2 · gpt-6.2-sol Medium · Archbox · EffectCraft 212e73e0a0af · FilmCraft 9a5b06ca4b9f
· PhotoCraft f488dbacd4bb · source reading and arithmetic only; nothing built or run. Input SHA-256 follows.

6a5de128c560195df4cb1dad315bb608b3ca2da4cd3bc731a0de7af6ee4ae65f  D34-cross-editor-footage-r2.md
d8071ffec38c5290a1751552c6247dc1a319e43da2ae1bd0000fdef7e94ccfce  R34b-footage-r2-recheck.md
3bd55e241b4b0a2533353a825f33d78fe1d7e4dc170948f6a25623a6b66d7f86  D34-cross-editor-footage.md
fa436877b8d95b6ece8f7eaa9ed3ffac15f23c926431de9a2669dcf1897f57a7  A8-1-footage-readers.md
766f0135ecc93a1c3131446a5fce85d1b4513996079bb525d92c26aee156d4be  R34-three-chapter-review.md
0bcc05c1246992d562ab90c28a67f74367199dfe6857f0e54013f26c20fcee54  D40-validity-rule-r2.md
2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23  cases.tsv
0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445  PACKETS.md
d05ccbc22a90eeafd37d0ddff8071cd3b1af65e1312ca65cad7d7d2a5ae885a1  PACKETS-2.md
edeb0ad263ea2f0a1c525e5466bc2a8bb85d53fe2911a69967d2a22cb91371d1  PK-FOOT-final.md
fb5c07ddbbc1ddf05690fb79150d514ad611e6844ebb1f73a423bcb135d5cb23  RV-PK-FOOT-final.md
b319c91443c2004695a4dd09297ecefbf499e8f45a31b521d4b598ed75e7a794  RV-PK-FOOT-m3-replay.md
43011af233471bd85523c48aacceee48a06559a2f4082993cd6a5ee55d0d1bf8  RV-PK-FOOT-m4-breaks.md

## First release

| Reader | EffectCraft project | FilmCraft project | PhotoCraft document |
|---|---|---|---|
| EffectCraft | Unsupported now and in the first release. Internal precomps remain. | Unsupported now and in the first release. | Today full/reduced composite, outline and canvas-sized layers. First release keeps clean full and supported whole-layer routes as ordinary media. Reduced-only is source-details preview, so its timeline and export use is lost. Unreadable full and protected layer imports refuse. |
| FilmCraft | Unsupported now and in the first release. A separately rendered clip remains ordinary media. | Static Import Project copies items today. A live link is unsupported now and in the first release. | Today full-origin PNG still. First release keeps clean full still playback and export as ordinary media, including clean legacy files. Protected stills go offline and old unqualified proxies lose use. |
| PhotoCraft | Smart Object reader absent now and in the first release. | Smart Object reader absent now and in the first release. | Today embedded and linked native children can use saved surfaces. First release uses fresh native recomposition from the qualified child closure. The editable link remains when protected, missing, cyclic or unproved children lose current parent pixels. |

Nine cells = six unsupported + three enabled subject to their intake gates (counts). Loaded case IDs as a set.
There are 300 distinct IDs and 100 each for AE, PR and PC (counts). PR007, PR098, PR102, AE097 and PC101 occur in
the set. Their rendered-media and image workflows supply zero file-as-footage case credits (count).

Required change 1 closes in this design. EC and FC admit a clean legacy full as ordinary pixels. The imported
asset can play and export with the stored picture even when it differs from the graph. This also describes
an independently extracted PNG. Managed use of that handoff refuses in either form. Destructive legacy bakes
are ordinary pixels. A saved legacy smart filter with command `plugin.run` is a protected occurrence even
when hidden or bypassed. This matches the raster/channel and smart-filter branches at
plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:125 and :146.

Pinned dispatch: plugins-effectcraft/crates/media/src/layered.rs:82, plugins-filmcraft/crates/media/src/still.rs:59,
plugins-filmcraft/crates/engine/src/project_import.rs:13,
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:69.

## Actual pixels and signal

Proposed first-release gate: inventory the entire captured document before accepting any cache or rendition.
Include hidden and bypassed records, known legacy `plugin.run` smart filters, kit placements, and recursively
resolved child references in each child's own context. Refuse unknown active or saved operations, unresolved or
cyclic children, and protected records even if locally approved. Existing destructive raster/channel bakes have
ordinary pixel semantics. Their history is unavailable to this gate. The same inventory gates EC layer import
as a unit. Decode and validate the selected pixels before accepting the import.

| Owner | Actual path at the pins | Proposed check |
|---|---|---|
| EffectCraft media and interchange | plugins-effectcraft/crates/media/src/pcraft.rs:33, :56, :106–155 and plugins-effectcraft/crates/engine/src/interchange/pcraft_import.rs:60 | Gate before outline or cache. Decode the actual selected composite or layer/mask as ordinary media, bind grid, coverage order and compositor association. Check the backing actually selected by the queue. A corrupt full refuses even with a good reduced entry. |
| FilmCraft media and render | plugins-filmcraft/crates/media/src/still/pcraft.rs:16–30, plugins-filmcraft/crates/media/src/still.rs:289, plugins-filmcraft/crates/render/src/colorman.rs:72 and plugins-filmcraft/crates/frame/src/lib.rs:551 | Bind decoded full-origin pixels, ICC to sRGB RGBA8 and working signal before Motion, including BT.2020 working primaries for SDR wide gamut at plugins-filmcraft/crates/color/src/spaces.rs:418. Associate once. Check the actual monitor or full-res export selection. |
| PhotoCraft Smart Object reader | plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:17, :44, :222, :285, :384 and plugins-photocraft/crates/compose/src/content.rs:82 | Capture child closure before reuse. Use the recomposed child surface directly. Bind source and parent ICC even at equal sample format. Gate Rasterize, Convert to Layers and export against stale adoption. |
| PhotoCraft save and recovery | plugins-photocraft/crates/io/src/lib.rs:1529, :1561 and plugins-photocraft/crates/format/src/store.rs:705, :1221, :1266 | Enforce protected floor and verify final entry inventory after archive or directory finalization. |

Bind actual profile, transfer, range, reference scale, association domain, coverage, precision and grid.
Preserve separate straight words where required. Refuse requests for hidden colour, exact float, HDR,
depth or extra planes a flat quantized PNG cannot supply. Depth requires named units, polarity, invalid
samples and grid relation. Refuse unsupported signal interpretations. Show the actual finish in source details.

Cold acquisition reads each distinct input once into an immutable backing while hashing, plus graph traversal,
decode and conversion. PC adds native recomposition and uses its result directly. EC/FC recomposition and
comparison are unavailable at the pins. This release omits both, along with trusted production binding and
custody. Packed 3840 × 2160 × 4 × 1 B = 33,177,600 B and × 4 B = 132,710,400 B for float RGBA (arithmetic).
Comparing two packed RGBA8 planes would read 66,355,200 B (arithmetic, counterfactual). No timing measured.

## Cutover order

1. Ship and qualify refusing readers and terminal gates while protected writing remains disabled.
2. Close old sessions and cancel or drain old jobs on each participating machine. Prevent stale queues
   from resuming. Use disjoint Save As paths and retain original copies. Preserve relative links in their
   original context. Refuse shared-path cutover when old users and jobs cannot be quiesced.
3. Invalidate pre-gate memory and disk namespaces. Detach or quarantine unchecked proxies, sequence previews
   and saved Smart Object surfaces. Force reread under new readers before protected writes. Failed refresh
   withdraws current pixels. Watchers and stamps trigger refresh. Explicit refresh and final capture catch
   replacements missed by background polling.
4. Enforce the PhotoCraft manifest floor 2 from first protected use, after last placement removal and through
   recovery. Omit the declarations and actual members for `composite/preview.png` and `composite/full.png`.
   Protected thumbnails serve source details as historical UI only after fresh authority validation. The
   pinned EC adapter rejects the floor (plugins-craft-libs/crates/doc/src/pcraft.rs:136 at 842aedc3b7fd).
   Pinned FC can parse the envelope, then refuses absent full (plugins-craft-libs/crates/doc/src/pcraft.rs:171
   at 9ed0b22e4e41 and plugins-filmcraft/crates/media/src/still/pcraft.rs:18). The pinned PC editable decoder
   rejects the floor (plugins-craft-libs/crates/pcraft-format/src/migrate.rs:25 at a7dccb62a088). The separate
   full-preview helper sees the absent declaration (plugins-photocraft/crates/format/src/store.rs:304).
5. Enable durable FC protected references only after proving the per-document schema decision in M4.
   Prove cold older readers and warm proxy and preview paths. Separate protected recovery names from old rotation.
6. Downgrade using an independently verified ordinary bake or retained pre-cutover copy. Older still-open
   readers may retain prior pixels. Their quiescence is a prerequisite to the cutover.

## FilmCraft carrier and final delivery

### FilmCraft carrier

Required change 2 closes in this design. For this change, write schema 23 only when the serialized FilmCraft
project contains a protected-source reference, including a typed offline reference. Otherwise write the
schema-22 representation. These are schema values. The pin has 21 migrations (count), so the current schema
is 21 + 1 = 22 and the next is 22 + 1 = 23 (arithmetic). Use the next unused version on rebase.

The FilmCraft format wrapper derives the format from the typed project actually being serialized. The shared
encoder takes that selection as a parameter. Apply it to save, Save As, recovery, and persisted queue projects
through the same boundary. A protected link stays typed and fenced when missing, offline or unapproved.
Decoding schema 23 must retain that type. Keep the carrier gated until protected recovery rotation and queued
job reopen pass the same check. Keep schema 22 projects readable by the pinned editor when they contain no
protected references. A separate pre-cutover copy owns the downgrade path for a fenced project.

Today the wrapper at plugins-filmcraft/crates/format/src/lib.rs:103 and :110 invokes the fixed-version writer
at plugins-craft-libs/crates/fcproj-format/src/lib.rs:63–64 at 9ed0b22e4e41. The old reader rejects higher
versions before typed deserialization at :70 and :134. Save, Save As and autosave use the wrapper at
plugins-filmcraft/crates/engine/src/commands.rs:5821, :6120 and plugins-filmcraft/crates/engine/src/autosave.rs:1272,
:1340, :1356. A global bump would lock plugin-free projects out of old FilmCraft too.

### Stable export commit

Required change 3 closes in this design. For ordinary qualified footage, resolve source paths anew at
capture. Read each input once into a host-owned immutable backing. Inventory, decode and bind the captured
bytes the render will actually consume. Use that backing through publication. Detected unstable reads,
corrupt decode, failed inventory or unavailable required pixels refuse. Native snapshot export describes the
bytes successfully captured, with no common live timestamp promised for independently written files.
A source replacement after capture affects the next capture. Authority-bearing sources require live validity
and stable coordination through terminal publication under D40 r2 and D47. Those routes refuse in release one.

FilmCraft's full-res provider attempts private readers and can fall back to a shared original for whole-file
stills. Route the PC still from the captured original explicitly, including for Export Frame.
See plugins-filmcraft/crates/engine/src/export_tools.rs:570 and
plugins-filmcraft/crates/engine/src/media_pool.rs:1034, :1190. Monitor proxies and stored sequence previews
cannot supply those original bytes. Sequence render and Export Frame refuse when a contributing source is
offline or refused. For both Source and Program Export Frame, use the verdicts of the sources actually taken
by the render, before encode, write or optional reimport. Pending is a separate check.
See plugins-filmcraft/crates/engine/src/keyboard.rs:657, :668, :677, :681.

Stage output and sidecars privately. Validate successful required emissions and final members. Order the final
cancellation verdict with atomic destination publication. Preserve the prior file on refusal, cancellation
before commit or publish failure. Put reimport, clipboard and adoption behind their checked delivery points.
Keep a multi-file or custom sink route withheld until it can publish its set atomically. Pinned FilmCraft writes
a sidecar early at plugins-filmcraft/crates/engine/src/export_tools.rs:565 and can truncate a destination before
render completion at plugins-filmcraft/crates/export/src/output.rs:36, :61. Those are patch seams.

## Review disposition and replay

### Required changes in RV-PK-FOOT

| Change | Disposition and new text |
|---|---|
| 1 · Remove EC/FC comparison and trusted binding | **Closed in design.** A clean inventory permits captured full pixels as ordinary media. A protected record or legacy `plugin.run` smart filter refuses. Destructive legacy bakes are ordinary pixels. EC/FC provide no graph-to-pixels guarantee and no managed credit. PC uses its recomposed child surface. |
| 2 · Per-document FilmCraft floor | **Closed in design.** Encode schema 23 only when the serialized project contains a protected-source reference, including offline. Otherwise encode schema 22. Save, recovery and persisted queue snapshots share that boundary. |
| 3 · Narrow live-at-commit and gate Export Frame | **Closed in design.** Export ordinary qualified footage from the backing read at capture. Authority-bearing sources require coordination through publication and refuse in release one. Export Frame refuses before writing or reimporting if any contributing source is offline or refused. |

### Replay of R34b required changes

| Change | Disposition against this release |
|---|---|
| 1 · Actual pixels and signal | **Closed in design** for PC recomposition, whole-document inventory and actual converter checks. **Refused** for EC/FC graph comparison or trusted evidence on ordinary media. A stale native PNG may be imported directly with the same pixels. Managed delivery remains refused, so adding producer custody would remove legacy playback without protecting an offered managed route. |
| 2 · Live export boundary | **Closed by refusal** for live authority-bearing routes. **Refused** as a requirement on ordinary exports. Validate and stage the captured snapshot. Mutate after capture and expect the frozen picture. Induce invalid capture or cancel before commit and expect the previous destination exactly. |
| 3 · FC parent fence and cutover | **Closed in design.** Per-document FC schema, permanent PC floor and omissions, protected recovery separation, cache namespace rollover and old-session quiescence. Cold and warm tests remain gates. |

Retire D34r2's disposition table as a current decision record. Its historical tally was 20 accepted, 5 accepted
with change, 1 rejected and 2 open = 28 (counts and arithmetic). Row 8's D08 epoch is superseded per R34b's
D08r3 finding. D19 owns the permanent PC floor and omissions. Older F1–F3 wording remains superseded by those
owning gates. The replay and issue mapping here govern this closing set.

### Eight replay results

These are design walks of RV-PK-FOOT M4. Each result names an observable outcome for an installed check.

| ID | Input and replay | Expected result and wrong implementation exposed |
|---|---|---|
| B1 | Apply the pinned legacy plugin destructively to a raster layer or channel, save, link into EC and FC, then export. Include an unaffected legacy control. | Both play and export their stored full pixels as ordinary media. Catches a blanket refusal or an invented provenance detector. |
| B2 | Make the clean graph red, leave its valid full PNG blue and pair it with a receipt matching the PNG. Link the document in EC/FC, import separately extracted PNG, and link the same document in PC. | EC/FC native and PNG routes give blue as ordinary media. PC recomposes red. Every managed handoff refuses. Catches legacy offline regression and treating a valid receipt or stale cache as PC's current output. |
| B3 | Save a legacy `plugin.run` smart filter and uninstall the plugin. Repeat with an invisible/bypassed filter in a linked grandchild and with a new kit placement. Warm old pixels first. | Refuse across EC, FC and PC. EC whole-layer import commits nothing. PC retains the editable link. No guest runs. Catches inventory limited to visible layers, new formats or outer documents. |
| B4 | Save a plain FC project and one with a typed offline protected-source reference. Repeat via recovery and persisted queue output. Load with pinned FC, with warm proxy/preview prepared for the protected case. | Plain opens at schema 22. Protected is TooNew at schema 23 before source selection on cold and warm branches. Catches global writer bump or reuse of an old-readable protected carrier. |
| B5 | Export a qualified native PC still in FC with no writer. Repeat with a replacement after capture, detected corruption during acquisition, and cancellation before atomic commit. | First two publish the captured frame. Corruption and cancellation preserve the prior destination and publish no sidecar. Catches requiring a native file writer lock, reopening the live path, and writing early. |
| B6 | Corrupt the selected full PNG in EC while keeping good reduced bytes. Repeat with readable PNG dimensions and corrupt image data. | Refuse, including at final decode after a successful probe. Catches reduced fallback and using dimensions or ZIP integrity as pixel admission. |
| B7 | Place an offline or refused still in FC. Export Frame with import on, from Source and Program, including a Program frame with a good layer above or below the offline source. Test absent and pre-existing output. | Refuse before write and import. Existing output remains byte-identical. No new item. Catches the saved slate, partial picture and successful Pending-only verdict. |
| B8 | Replace a PC linked grandchild under unchanged parent bytes and equal path, size and mtime. Explicitly refresh and perform final adoption/export. | Fresh child pixels after reread or refusal when unreadable. Any earlier unrefreshed ordinary view is provisional. Catches a parent-only key and using matching stamps as validity. |

Five rows exercise successful delivery or open (B1, B2, B4, B5, B8). Three primarily exercise refusal (B3, B6,
B7). B2, B4, B5 and B8 also contain refusing controls. Total is eight replay rows and zero installed results
(counts). The original review's two wrong outcomes, B4 and B7, now have explicit guards.

## First-release owners and acceptance gates

Opening, refreshing or relinking executes zero guest calls and asks for zero grants (counts).
There are zero new plugin-author concepts or permissions (counts). Keep editable source and parent records
on refusal. Report the failing occurrence, expected package pin if known, approval state and remedy.
Show retained historical pictures only in source details after a fresh authority check.

| Owner | Patch boundaries and decisive installed check |
|---|---|
| EffectCraft media, interchange and queue | Inventory before probe, outline, layer intake and cache eligibility. Withdraw current pixels on failed watcher probe. Reread equal-stamp originals. Check the queue's actual selected backing before encode and adoption. Test mask and coverage, hidden protected layer, and a swapped warm proxy. |
| FilmCraft format, media and export | Format owns per-document envelope, recovery naming and queue snapshots. Media owns still/relink diagnostics, source roots and proxy/preview invalidation. Export owns the actual full-res provider, Export Frame, mixdown where footage contributes, sidecars and final sinks. Test old open, SDR-wide and alpha sentinels, cancellation and reimport. |
| PhotoCraft Smart Objects, compositing and save | Root the child closure before flatten/cache. Bind child output at conversion, including equal-format unequal ICCs. Gate Rasterize, Convert to Layers and Export As after plugin reinstall. Verify actual ZIP, directory and recovery inventories with full requested and off, last-placement removal and late omission. |
| Shared carrier and validity | Reuse bounded inventory reading in the shared carrier. D40 owns captured-byte roots, D47 owns final checked use and authority-bearing sinks, and D19 owns the permanent PC floor. Defer portable trust and managed binding. |

L-044 / A6-O1 has a design answer for protected old reads through the PC floor and omissions, with installed
proof owed. A stale clean legacy full remains ordinary EC/FC media. For L-033 and L-061, ordinary delivery
uses capture and atomic commit. Managed delivery stays withheld and live coordination stays open. L-002,
L-032 and L-045 follow the D19 floor, omissions and recovery decision, including retirement of the D08 epoch.
The R34 producer-skip round trip refuses as managed. EC's missing effect can leave an input buffer. A fresh PC
render after a failed FC leg cannot qualify that leg. Independent ordinary PNG and movie imports remain
available. Test the actual skip, wrong-frame and adoption paths before enabling a managed route.

Ready for the two leads' design vote. Implementation and installed checks remain outstanding. Runtime
disable-versus-uninstall behavior, inventory coverage in old files, conversion fidelity, old-process
quiescence, capture cost and destination behavior on cancellation remain unverified.

## Vote sheet

| Decision | Proposed vote | Alternative and cost | Only an installed editor can settle |
|---|---|---|---|
| EC/FC clean legacy footage | Keep full playback/export and supported EC layer import as ordinary media. Accept the stored picture, including a stale full. | Require PhotoCraft verification/re-save with trusted custody. Users lose legacy playback and export until verification. | Clean legacy bakes play, hidden legacy filters refuse and warm selectors use the intended backing. |
| PC Smart Object footage | Recompose qualified native children from the captured closure. Keep editable links on refusal. | Use persisted child surfaces as current pixels. | Stale child and equal-stamp grandchild fixtures, ICC conversion, Rasterize, Convert to Layers and Export As. |
| Reduced rendition and protected layers | EC reduced-only is source-details preview. Refuse a protected layer import as a unit. | Permit reduced timeline/export and partial layer import. | User sees the reason and affected link. A corrupt full refuses even with a good reduced entry. |
| Old readers | Permanent PC floor and omissions. FC fences only projects carrying a protected reference. Run the ordered cutover. | Global FC bump locks old editors out of plugin-free saves. A source-only fence leaves an old-readable parent able to emit a slate or stale proxy. | Cold TooNew, warm proxy and preview, old autosave matching, queue reopen and legacy-session quiescence. |
| Native final delivery | Immutable capture, private staging and atomic publication. | Require native live-at-commit coordination and lose ordinary linked-still export on uncoordinated platforms. | Publish the captured picture after replacement. Cancel or corrupt capture with no partial files and old output intact. |
| Export Frame | Refuse for any offline or refused contributor before file write or reimport. | Rely on pending alone and risk saving a slate or partial picture. | Source and Program with import enabled and a pre-existing target. |
| Managed routes | Defer protected footage, trusted producer binding and managed round trips. | Add producer verification, custody and live-at-commit coordination now. | Future approved producer and receiver fixtures reject missed effects, wrong frames and revocation before publication. |
