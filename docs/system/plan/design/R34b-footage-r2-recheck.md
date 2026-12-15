# R34b · Recheck of cross-editor footage, revision 2

> **Integrator note (Fable, 15 December 2026).** Task R34b (Sol Medium), file written 08:40 UTC. Recheck of [D34
> revision 2](D34-cross-editor-footage-r2.md): revise before freezing. The three earlier breaks close in the managed
> routes; three working cells lose some footage support; old warm caches and proxies can still give a wrong picture.
> **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task R34b · EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`,
PhotoCraft `f488dbacd4bb`, craft-libs `51a9d4eea55d` · Sol Medium independent review; source reading only.
Verified the pins and required inputs. Dates, pins, format versions, section and source line references are identifiers.
Route, finding and test totals are counts. No runtime checks.

## Current and proposed placement

EC means EffectCraft, FC means FilmCraft, PC means PhotoCraft. Rows enumerate document-as-footage.
The absence of a file decoder is distinct from the ability to open an editable project or import its items.

| Host ← placed | Reader at the pin | What the editor gets today | What revision 2 gives |
|---|---|---|---|
| EC ← EC | plugins-effectcraft/crates/media/src/layered.rs:51 and :82 | No external project footage. Native precomps are internal. | Refusal, as today. |
| EC ← FC | plugins-effectcraft/crates/media/src/layered.rs:51 and :82 | No FC project media arm. | Refusal, as today. |
| EC ← PC | plugins-effectcraft/crates/media/src/pcraft.rs:33, :106, :117 and plugins-effectcraft/crates/engine/src/interchange/pcraft_import.rs:60 | Displays and can render full or reduced saved composite. Composition import builds an outline of separately decoded saved layers, with limited stack fidelity. | Qualified native full and native layer routes. Reduced is preview-only. Protected footage and whole protected layer import refuse. |
| FC ← EC | plugins-filmcraft/crates/media/src/lib.rs:335, :341 and :377 and plugins-filmcraft/crates/media/src/still.rs:59 | Native project is unrecognized as media. A separately rendered movie or still is ordinary footage. | Native project still refuses. A checked managed render must qualify or refuse. Ordinary media remains available. |
| FC ← FC | plugins-filmcraft/crates/media/src/still.rs:59 and plugins-filmcraft/crates/engine/src/project_import.rs:13 | No project footage. Import Project copies items into the edit. | Project-as-footage refusal. |
| FC ← PC | plugins-filmcraft/crates/media/src/still.rs:72 and plugins-filmcraft/crates/media/src/still/pcraft.rs:16 | Decodes a saved full composite as a still for playback and export. Reduced-only files refuse. | Qualified native-only full still. Protected or unproved source goes offline with a reason and blocks dependent export. |
| PC ← EC | plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:69 and :77 and plugins-photocraft/crates/io/src/lib.rs:1108 | Common importer cannot decode an EC project as Smart Object content. | Refusal, as today. |
| PC ← FC | plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:69 and :77 and plugins-photocraft/crates/io/src/lib.rs:1108 | Common importer cannot decode an FC project as Smart Object content. | Refusal, as today. |
| PC ← PC | plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:69, plugins-photocraft/crates/io/src/lib.rs:1188 and plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:222, :384 | Embedded or linked Smart Object using decoded native document and cached/flattened pixels. | Qualified native-only closure. Protected input is offline and cannot feed parent pixels or export. |

Counts: six cells already lack the feature. Three working cells lose a previously readable class of footage
where protected or unproved saved pixels could play. No working cell is removed wholesale. EC also loses
reduced-composite delivery for otherwise native footage, a count of one additional restriction within that cell.
An FC editor trying to place an EC project will still get an unsupported import. There is no existing direct link
that turns into a slate. A rendered ordinary movie still plays. EC timeline interchange names original media
paths, so a PC reference in that interchange can go offline under the PC source rule.
See plugins-effectcraft/crates/interchange/src/export.rs:253.

The EC full/reduced reader also touches a declared thumbnail and can fail there. FC reads only the selected
composite. A broken selected full does not get a reduced retry. EC's dimension probe can pass a body that fails
decode. Require decoded pixels at the taking route. Layer pixels and masks use a separate strict, versioned path.

## Successful breaks replayed

**Missing EC package → FC, R34 §2.1. Closed in design for the managed route by refusal.**
First EC's plan expects the effect. Missing lookup drops it, and runtime failure can return the input buffer.
See plugins-effectcraft/crates/render/src/pipeline.rs:913 and plugins-effectcraft/crates/effects/src/plugin.rs:725.
Next the producer must compare expected stages to actual successful emissions before queue publication.
D47 names `run_work` and the post-render adoption seam at plugins-effectcraft/crates/engine/src/render_queue.rs:497
and :953. Finally FC refuses any offered managed intermediate with failed, missing or mismatched evidence.
This has release credit for disabled routes and for checked routes once enforced. For a producer that bypasses
the broker and hands FC an ordinary provenance-free movie, the break stays open by the stated scope.

**FC Export Frame → PC edit → FC, R34 §2.3. Closed in design for the managed route by refusal.**
R34's fallback example at plugins-filmcraft/crates/export/src/pipeline.rs:318 is sequence export.
The actual Export Frame command renders directly at plugins-filmcraft/crates/engine/src/keyboard.rs:662 and
writes at :677, optionally reimporting at :681. The Pending check cannot certify a completed wrong frame or slate.
D47 must gate the actual still capture and writer. Next PC either takes the checked handoff or declines it.
A fresh PC receipt describes PC's leg and must retain the FC parent and its actual
emission verdict. Finally the protected PC composite has no legacy full member and the managed return is withheld.
A manually passed PNG with erased lineage remains outside the claim. A failed upstream frame can still look
native after an ordinary import and edit. Do not grant managed provenance merely because a new PC receipt exists.

**Warm original or proxy after change, R34 §2.4. Closed in design in upgraded managed readers.**
First warm the old original, proxy or sequence preview. Next deny or replace the exact build, or swap the proxy
at equal stamps. Old FC can select an attachment without origin and serve a path-keyed original. EC can reuse
a disk entry at equal length and mtime. Finally the new watcher is only a scheduling hint. Use a checked borrow
before selecting displayed pixels, and recheck actual backing and authority at final use and commit. An attached
or restamped proxy needs its own proof. FC's export provider must check the original it actually takes, and EC's
queue must check its selected proxy if used. Old processes remain outside the closure. See
plugins-filmcraft/crates/engine/src/media_pool.rs:317, :868, :1190 and
plugins-effectcraft/crates/render/src/disk_cache/entry_files.rs:161.

All three above are design verdicts (count). The unsupported paths close by withholding them. Credit for an
enabled producer or warm path depends on the D47 and D40 gates at the actual consumer.

## Matching pins and export

Refusal is safe and proportionate for the first release. Matching pins and approvals identify code and current
permission. They cannot establish that the producer ran the intended stage, used the current input, or saved the
successful result. The strongest later exception is a full trusted producer rendition, consumed as immutable
pixels with zero placed guest calls (count). That preserves reproducible output without requiring the host to
reimplement the source editor's stack. Verify a trusted emission statement binds the exact selected decoded
surface and final encoded member, full source and recursive dependency roots, executed stage outcomes and
package pins, requested quality, signal and conversion. Verify local authority at the actual use and terminal
commit and verify the producer's authority at capture. A later policy for live re-evaluation is separate.
D19r4 §6 reserves positive protected footage for G3. D40r2 Roots and D47 provide parts of the check.
Keep export closed for the first release even with exact locally approved pins.

## Sequences

| Sequence | Outcome and deciding check |
|---|---|
| Placed file changes during export | **Refusal** for the in-flight candidate under D34's live-at-commit wording. A stable retry can give the **right picture**. Render from sealed closure, stage privately, re-resolve each live binding including children at commit. Independent path checks can race a later write or each other. Require a stable-version/coordination rule or refuse, as D40r2 allows. |
| Same name and size replacement | **Right picture** from a newly qualified stable native snapshot, or **refusal**. If mtime also matches, old interactive pixels can remain until forced reread or final validation, and pinned export can give the **wrong picture**. FC's sampled FileRecord can miss a middle-only edit even on a reread. Full roots drive final checks. See plugins-filmcraft/crates/project/src/item.rs:97 and plugins-filmcraft/crates/engine/src/media_watch.rs:343. |
| New FC host file opened by pinned old FC | **Refusal** if its FC host schema is raised. D34 does not require that fence for a host carrying a protected file link. For an otherwise compatible `.fcproj` with an ordinary file ref, loaded cold with proxy/preview disabled, the protected manifest parses as a footage envelope and the missing composite yields an **Unreadable Media slate** plus the rest of the sequence. This is source refusal, and the old export can emit that slate. With an eligible recorded legacy proxy or matching stored preview, the monitor can draw the **wrong picture**. |
| Warm original from before the change | **Wrong picture** in an old reader while its old entry remains eligible. In a new reader the same backing needs a new checked borrow. If it cannot qualify it is **refusal**, with history details only when permitted. |
| PC document with one hidden plugin layer (count) | **Refusal** under the protected-document rule across the working PC cells. Current PC composition skips hidden layers, but a saved editable placement still exists, and EC layer extraction makes visibility editable. D34's phrase “every contributing command” could admit a hidden protected record in legacy input. State that inventory ignores visibility and bypass for the protection fence. |
| Placed document itself places another document | **Right picture** only if the full supported native chain is established and the actual outer pixels are bound to it. **Refusal** for a protected leaf, unresolved/cyclic child, missing proof or unsupported document kind. Unchanged baked child pixels can give the **wrong picture** if only parent bytes or a clean graph are checked. Traverse embedded and linked descendants before cache access, using each child's own link context. |

FC host open calls its native project loader at plugins-filmcraft/crates/engine/src/commands.rs:5975 and
plugins-filmcraft/crates/format/src/lib.rs:115. Its TooNew behavior is pinned in
plugins-filmcraft/crates/format/src/lib.rs:679. The existing `MediaRef` and offline/proxy fields are at
plugins-filmcraft/crates/project/src/item.rs:15 and :65. Slate and proxy selection are at
plugins-filmcraft/crates/engine/src/media_pool.rs:317 and :928. Stored sequence previews are selected at
plugins-filmcraft/crates/engine/src/previews.rs:530. D07r3 P7 names the carrier but does not settle D34's
protected-link encoding. State the exact serialized host floor or mandatory old-readable offline encoding.

The placed PC manifest fence is independent. Pinned EC's library refuses TooNew at
plugins-craft-libs/crates/doc/src/pcraft.rs:136 (EC lock `842aedc3b7fd`). Pinned FC's library permits a compatible
newer rendition envelope at plugins-craft-libs/crates/doc/src/pcraft.rs:171 (FC lock `9ed0b22e4e41`), so
dropping both legacy members and declarations forces the cold full-still refusal at
plugins-filmcraft/crates/media/src/still/pcraft.rs:18. Pinned PC's editable migration stops at
plugins-craft-libs/crates/pcraft-format/src/migrate.rs:25 (PC lock `a7dccb62a088`). PC's separate undeclared-full
preview helper returns absence without running the editable migration at
plugins-photocraft/crates/format/src/store.rs:304. A6-O1 remains true for a compatible envelope with a stale
legacy full member. The omission closes that cold branch, with installed acceptance still owed.

PC visibility is at plugins-photocraft/crates/compose/src/render.rs:10. EC imports the visibility as a layer
switch at plugins-effectcraft/crates/engine/src/interchange/pcraft_import.rs:155. PC editable loading restores
children and saved smart surfaces at plugins-photocraft/crates/format/src/convert.rs:584 and :601. The compositor
can then consume the cached surface at plugins-photocraft/crates/compose/src/content.rs:82.

## Old warm caches and the one-time cutover

There is no elapsed-time limit at equal observed stamps. FC's in-process original can last until invalidation,
forced relink or project/session reopen. `StillSource` retains the frame and clones it on demand at
plugins-filmcraft/crates/media/src/still.rs:253 and :314. The pool hit is at
plugins-filmcraft/crates/engine/src/media_pool.rs:868, with proxy cache at :1040 and original export fallback at
:1190. An old attachment with no origin can survive reopening and stay eligible indefinitely
(plugins-filmcraft/crates/project/src/item.rs:241). An on-disk preview can outlive the process
(plugins-filmcraft/crates/engine/src/previews.rs:530). The watcher's first observation and periodic stamps
cannot establish content equivalence (plugins-filmcraft/crates/engine/src/media_watch.rs:343, :414).

EC's media pool at plugins-effectcraft/crates/media/src/pool.rs:942 and persisted stamp test at
plugins-effectcraft/crates/render/src/disk_cache/entry_files.rs:164 leave warm pixels eligible until a successful
reload, purge, eviction or mismatch. Disk entries can survive restart. PC's byte-keyed flatten cache at
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:384 can be held until eviction or process exit.
A persisted Smart Object surface can survive exit and reopen until the child is refreshed or refused.

One cutover operation before protected writing: close old sessions and cancel old jobs, invalidate pre-gate cache
namespaces and detach or quarantine old proxies and stored previews, then reopen in refusing readers and force
linked sources to reread. EC has the memory/disk purge at plugins-effectcraft/crates/engine/src/cmd/edit.rs:860.
FC reopens the pool at plugins-filmcraft/crates/engine/src/commands.rs:5938 and can force re-link at
plugins-filmcraft/crates/engine/src/relink.rs:494. PC can force a linked refresh at
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:336. Refresh only clears the relevant held copy.
Persistent plain media or saved legacy bytes need the same admission afterwards. Another machine running the old
software stays outside the cutover.

## Signal check

D34 binds its ingress to D42's directed descriptors and requires D40's verification at the next stage.
That is enough to describe a gate, and insufficient to fix the following concrete interpretation holes.

- **FC colour.** The current PC loader converts embedded ICC to display sRGB RGBA8 at
  plugins-filmcraft/crates/media/src/still/pcraft.rs:24 and tags it sRGB full at
  plugins-filmcraft/crates/media/src/still.rs:289. With SDR `wide_gamut` the *working* primaries are BT.2020,
  independent of the SDR output label. Today's managed decode applies the transform (see
  plugins-filmcraft/crates/color/src/spaces.rs:418, plugins-filmcraft/crates/color/src/transform.rs:308 and
  plugins-filmcraft/crates/render/src/colorman.rs:31, :72). The flag alone does not establish a wrong displayed
  image today. A proof that uses the sequence's SDR label as its working descriptor can silently certify
  the wrong RGB numbers and downstream effect result. Bind resolved gamut, transfer, scale and interpretation.
- **Straight alpha.** The current FC raster boundary associates on linear decode
  (plugins-filmcraft/crates/frame/src/lib.rs:551). Apply that step once. Association loses hidden RGB at zero
  alpha, and a straight/associated float round trip can change stored words even when re-associated pixels
  compare equal, as R42 §2 shows. EC may work associated in its encoded compositor space. Its PC path declares
  straight alpha then calls the interpreter (plugins-effectcraft/crates/media/src/pcraft.rs:56, :111, :155).
  Declare the actual association domain and mask order, checking any required straight words separately.
  PC's child conversion is keyed by pixel format and has mode/depth branches, which cannot prove agreement of
  same-format ICC profiles (plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:285).
- **Depth and quality.** Make colour, coverage, data and scene depth explicit source roles. A display PNG
  grey value can be transfer-decoded as colour by FC and consumed as an untransformed data sample by another
  host. A generic descriptor and label can silently bless both. D42 §7's named quantity, units, polarity,
  validity and grid relation must control the bind. Refuse required depth/extra planes on the offered flattened
  PNG routes. Quantized or clipped RGBA8 is a declared finish with a bit-depth count of eight per channel,
  and cannot satisfy exact float or HDR. Put these cases beside the proposed sentinel in the fixture table.

## Disposition sample

Take every second row starting with the second (sample count 14). Row identifiers refer to the D34r2 table.

| Row | Finding | Reflected? |
|---|---|---|
| 2 | Moved compositor citation | Yes. `content.rs:82`. |
| 4 | Watcher and nested stale receipt | Yes in the rule. Desktop poll can miss first observation, and the child walk checks before reuse. |
| 6 | Warm policy and proxy | Yes for enabled checked paths. Old attachments and commit revocation get fixtures. |
| 8 | D08 epoch amendment open | No as an outstanding disposition. D08r3 §5.3 already adopts the permanent manifest v2 floor and both omissions. Any remaining implementation gate is separate. |
| 10 | Unknown, nested and baked inputs | Yes. Unknown origins and unresolved children withhold qualification. Hidden protection inventory still needs explicit wording. |
| 12 | Defer proof maps, simplify layer footage | Yes. Protected layer route refuses as a whole and native layer route remains conditional. |
| 14 | Existing fixtures and A6-O1 | Partial. The fixtures and old-reader fence persist. The first-phase A6-O1 verdict depends on the new release gates. State that outcome and gate directly instead of relying on the overwritten revision 1 section. |
| 16 | Pins, selection and repin | Yes. Pinned adapter behaviors are distinguished, including strict layers. |
| 18 | Layer decoding, tiles and editable path | Partial. Strict layer and independent editable path are present. State that per-tile integrity proves stored bytes, with a separate origin and layer-pixel binding at consumption. |
| 20 | EC warm/failed probe and proxy | Yes in the proposed reread, actual selected proxy and failed-probe withdrawal. |
| 22 | Proxy attach, create and restamp | Yes. Unknown and false/stale records cannot qualify, with corresponding fixture cases. |
| 24 | Producer leak | Yes. Reinstall, missing-module resize with full on/off, and pass-through adoption are exercised in proposed fixtures. |
| 26 | Exact capture and transitive validity | Yes as a requirement with first-release refusal for protected input. Native late-binding and race semantics remain incomplete. |
| 28 | Fresh native access, warm equal-stamp and terminal bytes | Yes. Add a write during capture and another after the terminal comparison to prove the stated concurrency policy. |

Rejected row 13: sound in substance. Copying old F1–F3 verbatim would duplicate the normative owner and entangle
deferred protected footage with the narrower first-release gate. Cite D19r4 for current delivery and gates,
carrying forward r3's permanent omissions, and D08r3 for the resolved epoch. Keep the named producer, cache
and old-reader checks operative. The stated totals reconcile as counts: accepted 20, accepted with change 5,
rejected 1, open 2, total 28. Correct row 8 before recounting.

## Verdict by section

| Section | Verdict | Required landing or change |
|---|---|---|
| Scope and owners | Revise | Update current companion references, explicitly include hidden records, and separate protected inventory from contributing native pixel verification. |
| Reader rule | Accept | First-release refusal and local-only approval are coherent. Apply D47's fresh authority check before any historical pixels appear. |
| Hosts and documents | Revise | Record the feature losses and each positive route's pixel-binding test. For a legacy full PNG, a native graph and a valid PNG can coexist with stale pixels. |
| Break replays and handoff scope | Accept | Managed closure by default refusal is valid. Enable a path only after actual D47 producer, receiver and adoption checks. |
| While the host is open | Block | Missing stable live-version boundary across recursive capture and terminal commit. A later filesystem write can outrun a final digest recheck. |
| Signal at the placed source | Revise | Resolve FC SDR wide gamut and PC alpha/ICC/data roles against actual decoder and destination. Check declared finishes or refuse. |
| Manifest and old readers | Block | PC cold reader story is sound. Need an FC parent carrier fence, cold/warm cases and cutover before durable protected references are offered. |
| Dispositions | Revise | Close the retired-epoch item, complete partial rows and recount. |
| Fixtures | Revise | Add stale native PNG with a clean graph, hidden-layer legacy and upgraded cases, concurrent capture/commit and old FC parent with warm preview/proxy. |
| Native patch list | Revise | Map owner and terminal gates for stable capture, FC host serialization, cutover and signal binding within the proposed groups. Counts are four per editor and two shared, with no implementation credit. |
| Unverified | Accept | Keep source-only status and closed release gates for any path without verified capture, conversion, use or publication. |

Required changes (count three):

- **Bind the actual native pixels and signal.** Separate whole-document protected inventory from positive native
  qualification. Independently recompose from the frozen child closure and compare the selected legacy pixels
  under the declared finish, or require trusted evidence with the same binding. Otherwise refuse. Bind actual
  gamut, ICC, alpha/coverage, data/depth and quality before reuse. Try a stale native PNG against a clean graph.
- **Specify live-source export at commit.** Make D40r2 and D47 normative here. Use a coordinated stable version
  across actual source and descendants through the publication decision, or refuse the live route. Stage privately
  and test mutation during capture and between recheck and publication. Preserve the prior destination on refusal.
- **Fence the host carrier and run a cutover gate.** Decide the FC parent schema or equivalent hard offline
  encoding, verify old native-open and both proxy branches, and require cache namespace rollover plus old-session
  quiescence before protected writes. Preserve the PC floor and omission. Reconcile D08r3 and the dispositions.
