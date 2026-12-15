# D13b r3 · Runtime and permissions, delta on revision 2

> **Integrator note (Fable, 15 December 2026).** Task D13b r3, file written 08:28 UTC. Revision 3 of
> [D13b](D13b-runtime-permissions-r2.md) after [R13e](R13e-permissions-r2-walk.md): an authorised-operation type at
> the registry seam, a scoped Edit family and limits. Reviewed in [R13f](R13f-permissions-r3-recheck.md): hold the
> vote; dispatch and revocation are blocked; raw paths still run in all three editors. **Delivered, not accepted.**
> Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D13br3 · confirmed HEAD pins: plugins-effectcraft `212e73e0a0af`,
plugins-filmcraft `9a5b06ca4b9f`, plugins-photocraft `f488dbacd4bb`,
plugins-craft-extensions `7c9c70be34e1`, plugins-craft-libs `51a9d4eea55d`.
Sol Medium design draft; source reading and arithmetic only; unreviewed.

Keep the prior edit semantics and fixture intents. The following replaces the corresponding policy, seam and
limit text. IDs and source line numbers are references. Quantities below are explicit counts or arithmetic.

## 1. Required proof at dispatch

Each editor has the same mandatory argument type, `Authorized<Op>`, at its private host dispatch boundary.
The registry's `Run` becomes the command specialization. Register render and edit dispatch through the same
proof-taking boundary with their own operation types. Frame and audio workers take typed requests directly.
Public command IDs and descriptors remain available for UI and discovery.

| Editor | Existing registry seam | Proposed handler and dispatch boundary |
|---|---|---|
| EffectCraft | `Run` and `CommandSpec.run` at plugins-effectcraft/crates/engine/src/cmd.rs:101 and plugins-effectcraft/crates/engine/src/cmd.rs:117 | Private `Run` consumes `Authorized<Command>` and a scoped draft/read context. Close raw Session construction of edits at plugins-effectcraft/crates/engine/src/session/edit.rs:12. Render and thumbnail admission require `Authorized<Render>` at plugins-effectcraft/crates/engine/src/session/render.rs:87 and the worker adapter below. |
| FilmCraft | `Run` and `CommandSpec.run` at plugins-filmcraft/crates/engine/src/commands.rs:21 and plugins-filmcraft/crates/engine/src/commands.rs:35 | Same command signature, through admission at plugins-filmcraft/crates/engine/src/lib.rs:1098 before plugin-dependent job polling or guest dispatch. Checked render plans feed plugins-filmcraft/crates/render/src/plan.rs:527 and plugins-filmcraft/crates/render/src/lib.rs:598. Edit, rollback and sequence paths at plugins-filmcraft/crates/engine/src/lib.rs:1322, plugins-filmcraft/crates/engine/src/lib.rs:1447 and plugins-filmcraft/crates/engine/src/lib.rs:1493 take `Authorized<CommitDraft>` or the appropriate native history operation proof. |
| PhotoCraft | `Run` and `CommandSpec.run` at plugins-photocraft/crates/engine-core/src/registry.rs:12 and plugins-photocraft/crates/engine-core/src/registry.rs:26 | Same signature through plugins-photocraft/crates/engine-core/src/session/execute.rs:98 and plugins-photocraft/crates/engine-core/src/jobs.rs:1976. The smart runner takes a render proof, and destructive Apply and edit-with take scoped draft authority at plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:118 and plugins-photocraft/crates/engine-core/src/session/execute.rs:334. |

Only the trusted coordinator constructs the move-only proof by resolving IDs, principal, verb, transitive effects,
pin, origin, generations and bounds through the same gate. The proof owns its checked arguments. Dispatch ports
expose bounded snapshots and drafts. Registry callbacks have no raw mutable Session. Split native-only commands
into proof-taking native endpoints, with host intent issued only at trusted ingress or for independent native
maintenance. Nested and queued work carries initiating origin. An Edit grant supplies structured changes via the
edit port. It supplies no general command dispatcher. Delete optional gate swaps and permissive fallbacks.

Registration accepts the typed signature only, including across app extension crates. Registration also rejects
unresolved operation descriptors or undeclared nested operation kinds. A raw handler has the wrong signature.
External callers cannot invoke a handler field, forge a proof, replace project or History state, or get a raw
writer. Edit/adopt commits and actual render/cache/delivery consumers require their own live proof or a
`Checked<View>` issued under the same gate. A render proof allows private execution. Each hand-off still verifies
D40 eligibility against independently rebuilt demand and actual emission, with the expected producer closure,
current generations and ordered custody through conversion, file read and writer. Treat paths and cache keys as
candidate locators. Give raw state, render entry points, surfaces and writers only to private trusted adapters.

The types enforce required evidence at the exposed interfaces. Trusted core code still owns correct target
resolution, origin tagging, producer enumeration, canonical input reconstruction, final guards, OS confinement and
safe wrapping of native sinks. The pinned gates are conventions today. New raw access within the trusted core can
still bypass a check. Audit SINK1's 272 hand-off rows (count), including its 80 uncovered rows (count).
Keep D40's live rule and R40's requirement for emission evidence. The digest redesign remains a separate dependency.

### Ungated route migration (14 route groups, count)

| Route | Verified anchor(s) | Required port |
|---|---|---|
| EC nested setter | plugins-effectcraft/crates/engine/src/cmd/nav_more.rs:96 | Resolve child fields/targets under original intent, stage in the same authorized draft, commit only the full authorized diff. |
| EC project and History | plugins-effectcraft/crates/engine/src/lib.rs:107, plugins-effectcraft/crates/engine/src/lib.rs:108 | Seal actual fields and write helpers. Expose immutable projections and checked commit/history ports. |
| EC control/synthetic swap | plugins-effectcraft/crates/ui-egui/src/app/frame.rs:94, plugins-effectcraft/crates/ui-egui/src/app/frame.rs:100 | Explicit origin and footage scope on control and every deferred input event, including the sibling input path. Remove ambient fields/swaps at plugins-effectcraft/crates/engine/src/lib.rs:305 and plugins-effectcraft/crates/ui-egui/src/app/input.rs:92. |
| EC render worker | plugins-effectcraft/crates/engine/src/render_queue.rs:785 | Take the frozen cut and an admitted render ticket at spawn, retain closure and recheck actual reads and set commit. |
| EC empty slot | plugins-effectcraft/crates/effects/src/plugin.rs:707 | An expected empty slot returns typed Unavailable. Pass-through requires an authored disabled occurrence; UI substitutes are typed separately and never satisfy expected producers. |
| FC nested graphics and marker handlers | plugins-filmcraft/crates/engine/src/graphics.rs:842, plugins-filmcraft/crates/engine/src/graphics.rs:867, plugins-filmcraft/crates/engine/src/marker_color_commands.rs:92 | Resolve every child operation under parent authority and stage together. Remove direct handler calls. |
| FC stabilizer adoption | plugins-filmcraft/crates/engine/src/stabilizer.rs:572 | Private analysis candidate plus guarded adoption on editor owner path. Preserve native undo-merge behavior only under the appropriate native history proof. Plugin Changes follow D44. |
| FC dynamic trim and History | plugins-filmcraft/crates/engine/src/trim.rs:607, plugins-filmcraft/crates/engine/src/trim.rs:613, plugins-filmcraft/crates/engine/src/trim.rs:650, plugins-filmcraft/crates/engine/src/trim.rs:673 | Replay from validated captured base in the private trim draft; accept/cancel/restore and History update via scoped transaction. |
| FC media refresh | plugins-filmcraft/crates/engine/src/media_watch.rs:423 | Issue independent native refresh intent scoped to affected assets. Stage refresh and issue source-generation invalidation on commit. Plugin-triggered reads cannot mint this intent. |
| FC project replacement/rename | plugins-filmcraft/crates/engine/src/commands.rs:1831, plugins-filmcraft/crates/engine/src/commands.rs:5812, plugins-filmcraft/crates/engine/src/commands.rs:5904, plugins-filmcraft/crates/engine/src/commands.rs:5945, plugins-filmcraft/crates/engine/src/project_tools.rs:732 | Trusted new/open/template replace operations retire the old incarnation. Save As metadata change takes guarded native metadata and writer proofs, preserving its no-undo semantics. Seal project and History at plugins-filmcraft/crates/engine/src/lib.rs:625 and plugins-filmcraft/crates/engine/src/lib.rs:628. |
| PC nested fill handlers | plugins-photocraft/crates/engine-paint/src/cmd/fill_key_cmds.rs:69, plugins-photocraft/crates/engine-paint/src/cmd/fill_key_cmds.rs:78, plugins-photocraft/crates/engine-paint/src/cmd/fill_key_cmds.rs:96, plugins-photocraft/crates/engine-paint/src/cmd/fill_key_cmds.rs:112 | Route all child calls through typed admission and validation of the resolved shape/style/layer and verb. |
| PC presets | plugins-photocraft/crates/engine-core/src/presets.rs:631 | Resolve preset commands as bounded native steps with same-origin full admission including guards at plugins-photocraft/crates/engine-core/src/session/execute.rs:118. Plugin preset data grants no command authority. |
| PC optional authorize field | plugins-photocraft/crates/engine-core/src/lib.rs:309, plugins-photocraft/crates/engine-core/src/jobs.rs:74 | Remove public installation and `None => Ok` behavior. UI, CLI and thread/stepped paths use mandatory proof ports and distinct, checked ingress identities. |
| PC committed job | plugins-photocraft/crates/engine-core/src/jobs.rs:257, plugins-photocraft/crates/engine-core/src/jobs.rs:2369, plugins-photocraft/crates/engine-core/src/jobs.rs:2400, plugins-photocraft/crates/engine-core/src/jobs.rs:2435 | Split delivered-file acknowledgment from pending document adoption. Gate before any hooks or state changes, and recheck at the actual transaction. |

| Citation correction or extra boundary | Landing |
|---|---|
| EC disk and remote (moved) | Key/lookup at plugins-effectcraft/crates/ui-egui/src/frames.rs:2154 and plugins-effectcraft/crates/ui-egui/src/frames.rs:2155. Check at remote consumption and sealed reply delivery from `resume` at plugins-effectcraft/crates/engine/src/background/remote.rs:448. Renderer construction alone authenticates no reply. |
| EC queue and PC materialized surface (wrong prior sites) | Queue spawn at plugins-effectcraft/crates/engine/src/render_queue.rs:785, status at plugins-effectcraft/crates/engine/src/render_queue.rs:854. PC materialized surface read at plugins-photocraft/crates/compose/src/content.rs:82 and buffer construction at plugins-photocraft/crates/compose/src/content.rs:169. Trace producer/custody into the reader, including warm smart-cache paths. |
| Kit install (moved) | Rename at plugins-craft-extensions/crates/ext-store/src/store.rs:197, auto-enable at plugins-craft-extensions/crates/ext-store/src/store.rs:200 and plugins-craft-extensions/crates/ext-store/src/store.rs:201. Remove auto-enable and recover to verified Off or absent. |
| FC label and preview/final | Clip rename writes at plugins-filmcraft/crates/engine/src/commands.rs:2559, different from item rename at plugins-filmcraft/crates/engine/src/commands.rs:2555. Check warm preview at plugins-filmcraft/crates/ui-egui/src/frames.rs:1620, export start at plugins-filmcraft/crates/engine/src/export_tools.rs:545 and actual frame hand-off at plugins-filmcraft/crates/export/src/pipeline.rs:288. |
| PC stage and pending completions | Check at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:590 and at the actual cache/materialized reader. Pass the adoption proof through plugins-photocraft/crates/engine-core/src/jobs.rs:1674 and the inline/stepped equivalents. |

Drag/drop, scripts, UI-only invokes, history, recovery and headless ingress remain in the census. A command
passing today's execute path does not prove its downstream output safe. Recovery carries structure only
unless the specific derived output has its own proof.

## 2. Permission families and scopes

Keep six families (count): Document Read, Propose, Edit, Media Read, Files and Clipboard. Keep review separate
from standing edit authority in the signature and on screen. Review authorizes the displayed diff for that
invocation only. Remove time-limited consent and generic Once from the base. A file pick, review, copy or paste
still supplies its own bounded gesture or resource handle as appropriate. Offline rollback resistance stays
unclaimed, including for licensing and store restoration. Reinstall or pin change requires new consent.

| Missed need | Decision |
|---|---|
| Peer images and records | Slot input under D38 A28 and D46 “One saved binding” and “Validity and authority.” Native endpoints resolve with slot admission. User-chosen peers require a trusted activation/rebind for this placement and these port targets, stages, clocks, range, grid and purpose. A declared peer-role approval at Enable never authorizes a new target on open. Persist the full occurrence path and stop, check cycles over expanded dependencies, and rebuild ordered evidence before leasing. A selected broken or denied port fails; optional absence means explicitly unbound. A published record adds exact channel and reader binding. |
| PC other layers | Same D46 role. Layer Exporter Pro offers a bounded set of layer ports chosen for that Job and uses a separate Files write pick. TK9 may take the host-produced composite at an explicit earlier stop, with no read of its own output. EC Supercomp binds its backdrop and peer stops the same way. Layer-list Read grants only metadata. |
| Fonts | Host-resolved input supplies shaped runs or host-approved outlines for the exact declared text/style. Hash actual face inputs, variations and fallback used under D40. Withhold system font file access and enumeration. Bodymovin-style embedding needs a packaged redistributable font or a separately picked licensed file under Files; host outlines cover an export only where the selected output supports them. |
| Colour profiles | Host-resolved transform/profile for the declared source and rendering intent, with exact ICC content root and converter in D40. A packaged or explicitly picked user LUT/profile is valid via slot resource or Files. System-wide profile enumeration and raw system paths stay unavailable. |
| Lasting presets directory | Narrow Files grant `PresetFolder<Read, WriteOwn>` with direction per entry; user picks a dedicated folder once. Read bounded declared preset records and update only plugin-owned entries, with atomic writes and quotas. Bind to local profile, immutable install, entry and verified directory identity; broker rejects escapes, link substitutions and changed providers. Show folder and direction in Plugins, with Change/Remove. Drop generic standing Directory List. |
| Second open document | Withhold live cross-document reads and edits. A ColourMapX-style map can use an explicit file pick or a host-created native snapshot of a chosen layer/composite, if that capture has its own current authority. Bind the immutable asset in the destination. Re-reading the donor requires another user action. |
| Stylus hardware, command invocation | Withhold devices and command invocation. Host-forwarded gesture samples cover supported strokes only; Lazy Nezumi-style drivers stay outside the offer. Use typed Change verbs for supported Excalibur or TK9 actions. |

Media Read names the resource or binding, fields/planes, stage, clock, time and extent. A PluralEyes-like Job
gets chosen clips' audio in their captured ranges, plus separately scoped sync edits. A missing range refuses.
Templater uses a user-started bounded Job with typed read/edit/write; a qualified headless deployment can use
only existing local exact-pin authority and explicitly provisioned inputs. OD-20 still holds public headless
policy. AfterCodecs needs its own qualified writer slot with brokered output and terminal custody. Files alone
never registers a codec. These are proposed routes for original equivalents.

| Edit scope | Allowed |
|---|---|
| Selection | Capture identities, order, prior fields and optional pixel mask. No implicit parents, mates, source relabels or adjacency expansion beyond the captured authority. |
| Placement owner | Explicit owner occurrence and declared fields/verbs; creation only at a named child gap or attached resource. Apply D44 named-scope witnesses and validate every affected shared definition/use. |
| Document | Exact live incarnation and named object kinds, fields and verbs. Require explicit broad consent. Template and batch entries can use reviewed Propose by default; no ambient access to other documents, preferences, locks, files or arbitrary commands. |

Example consent copy for capabilities of original equivalents. The Enable presentation uses the supported entry's
trusted label and declares purpose, exact reach, and whether the scope is required. The host binds concrete targets
at use. Denial of a required scope leaves the entry Off.

| Plugin workflow | Consent copy |
|---|---|
| Expressionist | “Read expression text on the properties you select. Replace expressions only on those properties when you choose Apply. Each Apply is one undo step.” |
| Motion Bro | “Insert the chosen preset at the timeline location you pick. Read preset files from the folder you choose. Save and update only this plugin’s presets in that folder. The folder choice is remembered until you remove it in Plugins.” |
| Retouch4me D&B | “Use pixels from the layer you choose and add a retouch layer beside it. Apply leaves the source pixels intact. You can undo the added layer in one step.” |

D44 owns capture, old-value checks, private reduction, actual-diff validation and one guarded undo transaction
(count). Motion Tools Pro can ask for each selected-target verb or submit a broad reviewed proposal. Native
already-adopted pixels and edits keep their ordinary undo behavior. Off, revision changes and denial still
fence all dependent operations.

## 3. Colleague's document walk

These are product behavior proposals under OD-17, OD-18 and OD-25. On open the host resolves exact local pins.
An inert entry triggers neither guest execution nor consent, installs, picks, clipboard access, commands or Jobs.
Header/title overlays are host UI only. For installed Off or denied, the trusted button opens Plugins at that
exact entry and offers Enable/Review. For absent pins, it opens the missing-pin row and offers **Install from
file…**, followed by separate Enable. The document supplies only the pin. A replacement needs explicit rebind.

### EffectCraft

1. Open the composition. Native layers with independent producers render normally.
2. At the blocked layer or effect region draw a hatched “Unavailable” placeholder. If extent or blend damage
   cannot be bounded, show it over the whole viewer. Never present the input buffer as a processed result.
3. Show “Plugin unavailable: {name} on {layer}.” Click **Open Plugins** to view the exact pin.
4. Save writes the editable comp, pin, parameters and bound references. Omit dependent rendered previews.
5. Export refuses with the named occurrence. To export without it, the user explicitly disables/removes it in
   the composition as a native undoable edit, sees the changed preview, then starts a fresh export.
6. After approval, revalidate the occurrence and its inputs and re-render. A previously refused export stays
   settled. Start it again from the approved or edited comp.

### FilmCraft

1. Open the sequence. The timeline and independent clips remain editable.
2. The Program Monitor marks affected video with a hatched region or whole-frame card if the dependency affects
   the mix. A blocked transition marks its affected span. When qualified for live playback, blocked audio uses
   latency-aligned dry or silence with a visible status on the affected span.
3. Show “Plugin unavailable: {name} on {clip, cut or track}.” Click **Open Plugins** to view the exact pin.
4. Save writes sequence edits, effect settings and pins. Omit affected rendered previews and proxy reuse records.
5. Export and mixdown refuse affected ranges by name. The user may explicitly disable/remove the insert or
   replace a transition with a native cut, review the new sequence, and start export again.
6. Approval re-plans the affected video/audio and allows new playback or a new export under current authority.

### PhotoCraft

1. Open the layer stack. Independent native layers and previously adopted destructive pixels render normally.
2. Show a hatched placeholder for the affected smart layer area. If masking, adjustment or blend reach is
   uncertain, mark the canvas. The stored smart surface and unfiltered prefix supply no substitute pixels.
3. Show “Plugin unavailable: {name} on {layer}.” Click **Open Plugins** to view the exact pin.
4. Save editable native `.pcraft` in the proposed manifest version 2, with original layers, smart inputs,
   parameters, bindings and exact pins. Omit dependent smart caches, thumbnail and both composites. A listing
   gets a generic unavailable icon, and readers requiring a composite get a named refusal. Today the native
   writer assembles these previews at plugins-photocraft/crates/io/src/lib.rs:1437 and
   plugins-photocraft/crates/io/src/lib.rs:1453.
5. PSD/PSB Save As refuses if the required merged image or layer representation is unavailable. Offer Save
   Native Copy. Flatten, Export As and layer exports refuse any affected demand. Explicitly disable/remove the
   filter in an undoable native edit before a new flat export. If a format cannot preserve the pin, require
   an explicit compatible copy with its loss disclosed. Never serialize the placeholder as the composite.
6. Approval rerenders the exact smart stage. A later qualified save can write current composites, and a new
   export can proceed. Approval itself leaves authored pixels and the layer stack intact.

## 4. Revocation and commit order

Revocation fences the affected generation before acknowledgment and wins over pending work until each actual
transfer, native transaction or writer commit has won its current-authority guard.
Worker `COMMITTED` is cancellation bookkeeping and gives no authority to adopt an edit or publish another result.
Previously delivered bytes and won native edits remain, and any new reuse of a derived result requires current
rights for its original producer closure.

PC splits `JobCtx::commit` from editor adoption. Check before any side-effecting `apply_job` hook or selection
change, then under D44's owner-path transaction guard before swap, with current pin, incarnation, review
generation, witnesses and grants. Closed or replaced targets cannot adopt into the active document. If revoke
wins, settle Denied, discard private payload and leave History alone. For a won file publication allow
receipt-only host bookkeeping after close. The writer checks at staged-set publication itself. Apply the same
order to FC stabilizer adoption and to gesture drafts. Revoke after a winning commit preserves native history.

At EC proxy attach and read, retain producer closure even when the file is already delivered. Check attachment,
lookup, before decode is lent, preview and terminal use. A revoked proxy becomes unavailable as a substitute for
the live producer. Keep the file untouched. A queue's import-and-replace cannot strip that dependency to get
around revocation. A separate, explicit adoption made while eligible can create a native input. Anchors:
plugins-effectcraft/crates/engine/src/render_queue.rs:952 and plugins-effectcraft/crates/render/src/pipeline.rs:1094.

## 5. Qualification limits and isolation

Candidate defaults and hard ceilings for this design, pending qualification. MiB = 2^20 bytes (arithmetic).
Memory below is guest linear memory. Stack, runtime overhead, tables, host backing and device charges are extra.
Output limits apply before encoding or staging bytes are accepted. Time covers admission to publication, with
slices bounded separately. The manifest can request a higher qualified profile to the ceilings below. A trusted
user may accept its larger reservation or choose a lower limit. Neither can exceed the host, platform or pool cap.

| Profile | Guest memory arithmetic | Time per call / total arithmetic | Output arithmetic |
|---|---|---|---|
| Interactive | 128 MiB default = 2 × 64 MiB; 768 MiB ceiling = 12 × 64 MiB under the qualified D14 whole-frame exception. | 100 ms default = 1/10 s; 250 ms ceiling = 1/4 s. Keep the 1 ms epoch cadence as a candidate. Hard termination request by soft expiry + 500 ms, or cancel + 500 ms if earlier. | 64 MiB default = 1 × 64 MiB; 512 MiB ceiling = 8 × 64 MiB for the admitted call. Command and structured reply envelope separately fixed at 1 MiB = 2^20 B. |
| Explicit Job / offline writer | 256 MiB default = 4 × 64 MiB; 1 GiB ceiling = 16 × 64 MiB. Models and retained/staged data need separate admission. | 1 s fixed maximum slice; 60 s default = 60 full slices and 600 s ceiling = 600 full slices at that slice size, before wait/dispatch overhead. Charge wall and work cumulatively. Escalate as above from the earlier of slice deadline, total deadline or cancel. | 64 MiB default / 512 MiB ceiling per reply as above; staged plugin output 4 GiB default = 64 × 64 MiB, 16 GiB ceiling = 256 × 64 MiB total, sidecars included. Native container writes use the host writer budget. |
| Live audio, proposed desktop offer | 16 MiB fixed while armed = 256 × 64 KiB Wasm pages; a qualified larger declaration may arm with up to 64 MiB = 1,024 pages, still fixed once armed. Reserve all model, graph and ring memory before arm. | Fixed 48,000 frames/s and 128-frame quantum, 128/48,000 s = 2.667 ms per period. Lead 1 period (count), worker cutoff 2.000 ms from release, 0.667 ms arithmetic margin for transport and claim. Off-thread 20 ms retirement escalation = 7.5 periods; callback never waits for it. | Fixed mono/stereo f32, at most 128 × 2 × 4 B = 1,024 B per output, same for input. Ring depth 3 blocks per direction (count) = 6,144 B for stereo samples in both directions, excluding metadata, substitute and retirement. First miss (count 1) closes the lineage and selects aligned dry/silence; no automatic resume within that lineage. |

One guest memory and at most four bounded tables (counts), stack allowance 256 KiB = 4 × 64 KiB (arithmetic)
per active instance. Jobs stage privately. No progress renewal or extra grace after escalation. A deadline
requests a kill when necessary. Charge until witnessed exit and last reader/fence. Overflow, dirty-reset cost,
broker/evaluator bounds and OS stop latency need signed-host measurements.

| RGBA32F frame arithmetic | Bytes and implication |
|---|---|
| UHD 4K = 3840 × 2160 × 4 channels × 4 B | 132,710,400 B = 126.5625 MiB; 0.989 × 128 MiB and 1.978 × 64 MiB. Only 1.4375 MiB guest headroom even with a single packed frame; input + output alone is 253.125 MiB. Exact tiles or admitted whole-frame exception are required. |
| UHD 8K = 7680 × 4320 × 4 channels × 4 B | 530,841,600 B = 506.25 MiB, 4 × UHD 4K. A packed frame fits the raised span but two planes take 1,012.5 MiB before scratch, above interactive ceiling and with only 11.5 MiB left at Job ceiling. Tile or use qualified host-resident processing when equivalent. |

Live audio stays qualification-only (OD-30). Smaller periods at 48,000 frames/s are 32/48,000 = 0.667 ms and
64/48,000 = 1.333 ms. The 1 ms raster epoch spans 1.5 of the smaller period and is unsuitable for the callback.
The realtime callback admits only ready, current contiguous wet blocks with an atomic generation/sequence claim.
It uses bounded mixing/copies and counters with zero waits, allocations, locks or guest calls (counts).
One miss closes the suffix. Dry is delay-aligned; when dry is unavailable use silence. Mark the audio gap.
Resume needs a fresh admitted lineage and bounded pre-roll, after retirement if capacity requires it.
Freeze is a scheduling flag and supplies zero render bytes (count). The output still needs a qualified result.
Process sidechain/key reads in actual graph order with their own bindings, including solo/stem demand. Disabling
or failing an insert keeps compensation aligned; reset and bounded tail obey the declared boundaries. Offline
bounce requires wet or refuses. Large Clear-like models exceeding the live cap use a qualified offline Job.

Use lazy runners per placement, partitioned by document incarnation and execution class. Standalone commands and
Jobs without placements use a request-bound runner. Cache trusted compiled code by r2's compiler key. Run one
active worker per runner (count), with up to four concurrent raster workers per editor (count) subject to the
shared ledger. Live audio uses independent runners and capacity; batch work cannot fill a live reservation.
A trap discards its instance. A hang or unknown allocator failure retires its runner and invalidates just that
placement/class or standalone request. Other placements, including those of the same plugin, can continue
within the pool. Quarantine after two abnormal exits (count) for that binding in the open incarnation, clear
only on explicit trusted Retry after disposal. A foreign placement cannot trip another document's counter.

For isolation cost, let H be measured private runtime base per runner and M its reserved active instance memory,
including stack. For N placements and W simultaneously active workers (counts), a shared installation runner
costs H + W×M and can take down all N; with one worker it serializes them. Isolated lazy runners cost
W×(H+M) + idle and retiring charges. Retire idle runners under pool pressure. At four active interactive defaults
(count), linear pages alone are 4×128 = 512 MiB in either architecture; private base is 4H versus H. A serialized
shared runner uses 128 MiB (linear arithmetic). Stack at four active workers is 4×256 KiB = 1 MiB. H, code-page
sharing, IPC and scheduling costs are unmeasured. Never charge only those pages.

| UHD distinct backing schedule, arithmetic before runtime overhead and extra native scratch | One active worker (count) | Four active workers (count) |
|---|---:|---:|
| Each worker has 3 × (input count + 1 output) planes across host, region and guest. Add 1 distinct final sink plane and one full retiring worker (counts). One input. | ((1+1)×6+1)P = 13P = 1,645.3125 MiB | ((4+1)×6+1)P = 31P = 3,923.4375 MiB |
| Same schedule, five inputs (count). | ((1+1)×18+1)P = 37P = 4,682.8125 MiB | ((4+1)×18+1)P = 91P = 11,517.1875 MiB |

P = 126.5625 MiB per UHD frame (arithmetic). These are backing charges for comparison.
Guest planes alone can exceed an admitted profile. Charge each actual backing once
and add sink, old runners, decode, device, history and staging as distinct owners when live. D14 allows exact
tiling and proven aliasing; otherwise refuse or queue within the same admitted deadline. Retiring work counts
even when all its slots look free. Keep r2's paired signed-editor qualification and equal-quality baseline.

## 6. Author model

Your plugin gets its own parameters, its own state and the typed inputs the host binds to its slot.
Other access uses six typed requests (count) that name target, scope and purpose: read document fields, propose
a change, make a change, read media, open or save files, or copy and paste.
The user sees those requests when turning your entry on, documents grant nothing, and the user can revoke access.
The host checks again at use, returns `Denied` without authority or `Conflict` when the target changed, and
applies a change atomically.
Your Wasm runs within time and memory limits, with no network, devices, ambient background work or native code,
and a failed turn discards its pending work.

## 7. Falsifiers and review disposition

| Fixture (9 groups, count) | Falsifier |
|---|---|
| Dispatch matrix | For each of the 14 migration rows (count), try raw entry/field/buffer access without proof and require compiler or registration failure. Run denied cases on the replacement ports with unchanged state. Include UI, native batch, CLI/control and deferred origin. |
| Scope and gestures | Escape peer stage/range, bound folder or captured selection; try to spend Copy as Paste, reuse a consumed gesture, silently retarget a broken peer or read another open tab. Check no bytes and no writes. |
| Structured Change | Race a selected rename with revoke, relabel, lock or linked expansion, and a stroke with close. Success is a single atomic undo step (count); refusal adds zero (count). |
| Consent/recovery/foreign walk | Crash after store rename, race Escape with late approval, and open each editor's installed-Off and absent-pin fixtures. Check no guest, labelled placeholder, correct entry deep link, exact structural save, PC composite omission and explicit native bypass. |
| Warm consumers and custody | Substitute a prior pass-through, forged warm result or wrong backing at EC disk/remote, FC direct RGBA or PC smart/rasterize, Export As and Copy Merged. Revoke between lookup, submission and final writer check. No partial file-set wins. |
| Committed work and proxy | PC inline/thread/stepped completion with worker committed, followed by revoke or close before adoption. FC stabilizer and EC delivered proxy attach/read races. Winning file stays delivered; stale adoption/reuse refuses. |
| Isolation and retirement | Trap, hang, growth exhaustion, stack overflow and closed channel with live process. Check actual reap, charged retirement, other placements still progressing and quarantine locality. |
| Runtime evidence | Paired signed cold/warm runs at one and four raster workers (counts). Instrument deadlines, real backing ledgers including sink/retirement, exact tiled pixels and equal-quality native baseline. |
| Audio | Hold worker across a device deadline, send late suffix, change rate or seek, solo a key-input stem, issue freeze and revoke at atomic claim. Check aligned fallback and suffix fence, bounded callback, and wet-only qualified bounce. |

| R13e finding | Disposition in this delta |
|---|---|
| Citation audit, 27 sites = 22 exact + 3 moved + 2 wrong (counts) | Correct moved/wrong sites in §1, and distinguish clip vs source label, empty slot and actual smart-surface consumption. |
| 14 bypass groups (count), missing routes in earlier census | Enumerate and migrate each in §1. Fixture matrix covers each group and its individual arms. |
| Every current gate is convention; public handler, EC storage and PC authorize | Seal public storage and optional gate; mandatory proof signature and checked terminal views in §1. |
| Bound lookups, write scope, peer/composite and missed fonts/profiles/presets/second document | Keep six (count); named inputs, scoped Files and explicit withholding in §2. |
| Hardware/command refusal, Templater Job, AfterCodecs writer, Clear memory | Explicit refusals, Job and writer entry dependencies in §2, offline route above live cap in §5. |
| Motion Tools Pro/Motion Bro broad Edit and PluralEyes broad Media Read | Exact verbs, captured selection or owner scope, declared clip ranges and opt-in document reach in §2. |
| Colleague display, UI link, deliberate bypass and PC composite | All editor scripts in §3. Missing-build rendition stays blocked pending OD-18. |
| Render/stroke, committed job, cached reuse, delivered proxy | Three-sentence order (count) in §4 and live reader/writer checks in §1. |
| Limits only fixture inputs; large frames and live audio | Candidate defaults and ceilings, explicit quantum/lead/ring/miss/worker budgets, arithmetic in §5. |
| Shared hangs, worker count and session-wide suspension | Per-placement/class isolation and local quarantine in §5. |
| R13b §3 walk 11, §8 schedule; D36a F3–F5 and F7–F9 | Offline rollback unclaimed in §2; sink/retiring arithmetic, freeze, sidechain/stems and live bypass in §5. |
| §4 edits and §8 fixtures accepted | Keep D44 atomic semantics. Keep the accepted fixture intents, with named route matrix and revoke races. |
| Simplicity suggestions | Keep Propose distinct for review-only entries; remove generic Once, time-limited approval and standing Directory List; preserve five author sentences (count). |

13 disposition rows (count) group the review's findings. The earlier 76 rows and 25-row sample (counts) are
R13e's accounting. This delta addresses its three sample misses (count) and the additional F5 and audio bypass gaps.

Unverified: compilation and registration failures, completeness of the sink census, runtime confinement and stop
latency, audio deadlines and playback quality, real memory and performance, full custody adapters and readers.
PC manifest/old-reader behavior and PSD refusal need fixtures. The pinned FilmCraft renderer supplies native
anchors rather than an equivalent guest path. Headless policy, format transition, missing-plugin public export
behavior and live audio require owner decisions in OD1. This draft qualifies no plugin or product route.
