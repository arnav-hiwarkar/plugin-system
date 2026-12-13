# A2 · Audio, records and exact geometry

Design proposals, 2026-12-13. The [join tables](A2-joins/seams.tsv) identify source seams for a proposed workflow. Source
pins establish what the host owns today. The product sample establishes the comparison tasks. Neither supplies a
qualified API 4 implementation. [Publisher rechecks](A2-evidence.tsv) use the requested access date. No app, guest,
benchmark, proprietary plugin or competitor SDK ran.

## Decisions for integration

Keep the Processor and Provider split in [00-spine](../../00-spine.md). Add execution and adoption constraints to
existing kinds. Audio has stream state and one clocked delivery per slot. Records have immutable observation and
host-owned settlement. Exact geometry has typed plans, identity through regeneration and kernel-owned settlement.
The shared invariant is that a successful guest return gives the host a candidate, and only the native owner can
establish current output or commit. Keep Command, Job, Hook and Element contracts for work that needs them.

| Correction | Design location | Proposed typed change and discriminating control |
|---|---|---|
| A2.1 | Spine §§1, 3, kinds §1.5, W07 X5 | Make each existing slot offer carry the input schema, mode, target profile and required semantics. Issue its binding only after the adapter supplies the required semantics and authority. Bind per occurrence and per mode. Load one unchanged instrument archive with and without per-note slides. Basic note playback may admit a separate baseline entry. The slide entry must refuse on the narrower offer. |
| A2.2 | SDK §§4.4–4.5 and 5.9, engine §11.6, persistence §§2–4 | Resolve saved lanes by `AutomationTarget { placement_id, param_id }` using the existing exact-predecessor migration plan. A rename in UI retains `ParamId`. Replacing an ID needs a typed, one-to-one remap for the exact predecessor or explicit repair. Validate unit, type, key/ramp and modulation semantics before atomic adoption of state and lanes. Preserve unresolved original bytes and require a reviewed upgrade. Test rename plus reorder plus missing entry, then reinstall and verify each ramp on the intended sample. |
| A2.3 | Engine §11.6, limits §12, compute §8, O18 | Split `AudioOffer` into `Offline` and target-qualified `Live`, with an internal distinction between a bounded in-callback route and a scheduled worker route carrying a declared presentation delay. Separate `DevicePeriod`, `CpuStopBudget` and `PresentationSlot`. Encode `Complete`, `Overflow`, `MissedSlot`, `Retired`, `Trapped` as disjoint outcomes. Completion carries its generation and elapsed result. A correct late block and an over-budget spinner must produce different diagnostics. |
| A2.4 | SDK §5.8, GridCraft calc, persistence | Define `FormulaBindingKey` from normalized symbol, exact entry/implementation and wire/signature revision. Bind canonical argument types, dependency stamps, evaluator semantics and explicit recalc inputs in the request/result identity. Only calc can turn a qualifying result into `CurrentCalcValue`. A read cache supplies `SavedDisplayValue`. Publish `Pending`, `Unavailable`, `Stale`, and deterministic cell errors through native calc semantics. A same-name symbol and an out-of-generation spill can never satisfy this binding. |
| A2.5 | SDK §5.11, kinds §2.6, document API §6, W07 D3–D4 | Add a bounded projection-only `doc.checker` profile. `CheckPage { rule, observation, projected_rows, exposed_edges }` produces findings and typed fix intent against issued local anchors. Host joins completed pages into `CheckReceipt { roster, observations, result, coverage }`, resolves and shows affected edits, then applies them through the native transaction after review. Rule preparation may be host-cached immutable data. Withhold negative claims when evidence is incomplete. A required check missing from discovery never becomes a pass. |
| A2.6 | SDK §7, permissions, Job API | A record draft binds `OwnerStamp { account_or_doc, occurrence, revision, projection }` and exact allowed operations. Add destination proof and reviewed batch identity for publish. Mail read, private recipients, attachment bytes, local edit, synchronization and Send remain independently gated. Page content, hierarchy and ink bind separately. Reorder recipients or pages during review and require zero writes. |
| A2.7 | SDK §5.4, kinds §2.3, document API CAD, persistence | Bind exact plans to `TopologyStamp { document, insertion_or_occurrence, configuration, history_tip, kernel_profile }`. Rebind named entities only with a unique lineage resolution under valid tolerances. `ResolvedExact` carries the rebuilt result and coverage. `DisplayRendition` carries display data. Final writer input admits exact results or explicitly frozen exact derivatives with equivalent coverage over the requested sink. Kill a stamped face, recreate an equal-looking face, and require refusal. |
| A2.8 | Persistence §6, per-reader and per-writer assertions | Extend the existing `ReadyOutput` and consumed-coverage checks to the native bounce, workbook and geometry sinks. Each must consume source-matched output coverage at file adoption for every required branch including headless routes. Preview and recovery can use a typed fallback. A legacy-compatible flattened derivative uses a separate explicit action with scope and provenance. Mutation tests must force the writer to consume previous valid content and confirm the comparison fails. |

These are proposed shapes, not registry names. The `missing:` operations in the tables identify unresolved design
capabilities or excluded workload requirements. They grant no authority.

## Host model traces

| Host / study | Current source chain and first boundary |
|---|---|
| **SoundCraft**, Logic Pro and Pro Tools | **[source]** Mixer `crates/mix/src/midi.rs:schedule_notes@6d26c3317e52` → `strip.rs:render_instrument`, `run_inserts`, `apply_params` → `lib.rs:compensate_delay` and `render_auxes` → `crates/playback/src/callback.rs:render_next`. Offline `crates/mix/src/offline.rs:RangeRender` feeds `crates/engine/src/io.rs:render_blocks` and staged completion. The same adapter has two product comparisons. CLAP/VST3/AU are replacement scope. Existing plugin parameters are string keyed by slot on this processing path. Keep clip analysis at its bound source/occurrence and adopt under the command owner. SC-01–16. |
| **LoopCraft**, FL Studio | **[public]** Opened the README and manifest on 2026-12-13 at `ecb7062f08eaf81a3342d738ec7a806f8eb5dfba`. The W01 read of the pinned project model reports a pattern map keyed by channel and a note slide flag. **[paper]** Channel identity alone cannot key repeated playlist occurrences, overlapping note events and legato slides. Separate pattern occurrence, note instance and control timing. The renderer, callback, automation, persistence and alternate writer remain unqualified. No local checkout. Every row is paper with zero source seams. [README](https://github.com/storytold/loopcraft/blob/ecb7062f08eaf81a3342d738ec7a806f8eb5dfba/README.md), [manifest](https://github.com/storytold/loopcraft/blob/ecb7062f08eaf81a3342d738ec7a806f8eb5dfba/Cargo.toml), [W01 source reads](W01-census.md#source-key). |
| **GridCraft**, Excel | **[source]** `crates/calc/src/eval/call.rs:builtin@607466faeaf4` → native `crates/functions/src/lib.rs:lookup`/defined names → `crates/calc/src/recalc.rs:write_back` for values and spills. `crates/engine/src/cmd/solver.rs:run` and `crates/engine/src/lib.rs:execute` are separate mutation paths. `crates/xlsx/src/read.rs:read_xlsx` and `write.rs:write_xlsx_named_with` are separate persistence/writer seams. Add-ins placeholder proves a mount point. Start with a pure formula plus exact dependency and spill invalidation, then the closed native solver. GC-01–12. |
| **MailCraft**, Outlook | **[source]** `crates/model/src/message.rs:Message@fc280110faa7` and `Attachment` → `crates/engine/src/session.rs:original_readable` and scoped account projection → `cmd/compose.rs:save_draft`, history `undo.rs:Touched`, durable `store.rs:save_within`. `cmd/compose.rs:send_now` is irreversible native execution. A local task from mail or checked compose fragment is a plausible replacement slice. A CRM sidebar, mail tracking, encrypt-and-send, calendar synchronization, webhook or cloud filing also requires a service outside the local contract. MA-01–08. |
| **NoteCraft**, OneNote and Onetastic | **[source]** `crates/engine/src/session.rs:run_with_page@544156880190` → `crates/ui-egui/src/pageedit.rs:apply` and `crates/store/src/coordination.rs:Snapshot` → `page.rs:save_body_checked` and native import/export. An expected body revision alone cannot defend a hierarchy patch or a changed ink snapshot. Start with a metadata-only title/section index and checked native grouped transaction. X13's 86 scripts resample one ecosystem. They exercise page transformations and supply weak evidence about third-party adoption or general-purpose script compatibility. NC-01–08. |
| **CADCraft**, AutoCAD | **[source]** `crates/doc/src/store.rs:EntityStore@8273ef22d617` and `entity.rs:Unknown` → `crates/engine/src/snap.rs:SnapSource`, `assoc.rs:SnapIndex` and `session/execute.rs:execute_guarded`. DXF `read_objects` and `proxy_layout` own exchange, `crates/io/src/plotter.rs:plot_noted` owns plot bytes. Distinguish stable drawing/entity identity, insertion path and source unit/frame. Start with proxy impact, then exact pick/constraint refits and plot gate. CC-01–10. |
| **SolidCraft**, SOLIDWORKS and Fusion | **[source]** `crates/doc/src/document.rs:FeatureKind@fbbba21c490a` → `persistent_name.rs:FaceName`, `project.rs:resolve_face_indices`, `assembly.rs:Occurrence` → `crates/engine/src/lib.rs:compute_commands`, `coalesce_undo`, `rebuild_on_kernel`. Native import and export own saved exact outputs. Both samples test this one host. Mechanical cam feature generation and manufacturing toolpaths have distinct inputs and writer evidence. SO-01–13. |
| **Craft Anything**, VS Code references | **[source]** `crates/engine/src/project.rs:load_evidence@b8be97a8ce47`, `workspace.rs:CheckResult` and `session.rs:open_project` provide a better primary comparison than editor extension breadth. `crates/platform/src/fs.rs:open_regular_file` and `write_atomic` are distinct, as is `crates/ai/src/rebuild/check.rs:run_in`. A bounded read-only check or navigation result fits the first slice. LSP processes, debug, remote SSH, terminals, arbitrary execution and editor swaps do not follow from a saved/build evidence read. This sample has 100 references and no prior graded product study. CA-01–09. |

**ArtCraft candidate [source, hypothesis].** `frontend/libs/components/pagescene/src/lib/PageSceneStore.ts:addCamera@14fefebf386f` and
`updateCamera` distinguish camera identity in the scene editor.
`frontend/apps/artcraft/app/src/pages/PageScene/useTauriPageSceneAdapter.tsx:saveScene@14fefebf386f` implements desktop
save by uploading new or updated scene data and optionally a cover image. W01 gives the independent browser save trace.
A camera-only candidate should bind camera ID and scene revision,
review in host chrome, then prove one local undo. Repeat after replacing the camera and require zero remote save,
generation and unrelated object writes. Keep the candidate deferred, with no join.

## Audio callback verdict

**Guarded Wasm may be eligible for bounded live execution on a named desktop profile. Ordinary guarded Wasm is
insufficient for hard real-time admission inside the device callback.** D109 preserves a correct late result for an open
destination and suppresses automatic bypass for lateness alone, consistent with O18. It still permits a valid late
callback and measures a CPU stop at the longer bound of two device periods and 20 ms of that call's own thread CPU.
At 48 kHz and 64 device frames, one period is about 1.33 ms. Even a perfectly enforced 20 ms CPU stop cannot guarantee
delivery by the current deadline. A monitor thread or epoch signal can itself be delayed, variable-cost instructions and
traps can have unmeasured tails, and allocation, page faults and mixed host work can dominate the DSP loop. D85's late
discard and repeated-late bypass were superseded. A zero measured underrun run supports qualification for its test
conditions. It cannot prove a hard bound for a general module or OS scheduler.

For a true in-callback offer require an admitted bounded program class with a bound across guest and native callback
work on each profile, fixed resident pre-touched memory and code, bounded buffers and event counts, no imports,
allocation, lock, waits, I/O, lazy page loads, instantiation or teardown. Charge control restate/reset and validation
with processing. Require bounded fallback and reachable interruption points for every admitted path. Hardware and
scheduler assumptions belong in the offer. Until there is evidence for that class, use host DSP on the device lane,
or try a worker lane with prebudgeted fixed delay and close the slot at its deadline, or use offline processing.
A worker misses its closed slot even if it later finishes successfully. Drop the entire retired batch and retire
the instance off the callback. Worker delay makes certain insert positions and same-block note chains ineligible.

Run guarded versus matched native arithmetic at 44.1/48/96 kHz over 32/64/128-frame device configurations with
full mixed graph load and warm/preempted/failure runs. Use a split quantum, one valid over-period call, a spinner,
two serial sub-period calls over one cycle, a closed worker slot and revoke during final handoff as separate controls.
Record deadline misses, callback elapsed, call CPU, peak/p99 cycle share, native baseline, allocations/faults/waits,
and independent device, disk and worker misses. Check that no late valid block auto-bypasses and no expired result
spills into a new slot. The product manuals do not establish the Craft executor's envelope.

W08 U10/M4's 100 μs maximum disturbance at 64 frames / 48 kHz is a screening threshold. Keep a large differential as
grounds to revise the audio execution profile. The CPU monitor by itself cannot unwind an active core-Wasm call without
a bounded interruption path. A passing biquad under load is a first measurement. Full callback composition, resource
residency and failure controls remain open.

**[public, 2026-12-13]** FL Studio documents its dedicated slides and portamento for its native instruments and
channel-pitch automation as the VST alternative. LP073's per-note slide is an explicit Craft adapter challenge.
The external instrument listing gives no support for that binding. Pro Tools documents that Offline Bounce may use an
available native variant and excludes some paths. Qualify live and offline independently. [FL Studio Piano roll](https://www.image-line.com/fl-studio-learning-content/fl-studio-online-manual/html/pianoroll.htm),
[Avid Bounce Options](https://apps.avid.com/ProToolsHelp/versioncurrent/enu/Content/Pro%20Tools%20Reference%20Guide/Part9_Mixing/Bounce_Options.htm).

## Records and pure calls

**`table.function` is pure.** The native workbook owns argument evaluation, graph scheduling, dynamic references,
cycle policy, type conversion, date system, spill transaction, dirty propagation and writer status. `Argument` keeps
omitted, blank, empty string, Boolean, errors and finite dates/numbers distinct. Volatility is a deterministic
function of explicit recalc instant and seed, with no reuse across epochs. Pending is native scheduling of the same
bounded function. Solver trials can call the same binding as private native calculation. Data connectors, live feed
refresh, worksheet mutation, external execution and durable caches are separate from the function shape.

**Projection-only `doc.checker` can be pure.** W07 D4's argument for a paragraph applies to admitted snapshots
with known completeness. A general `doc.checker` today may walk additional projections through `ProviderCx`,
obtain image statistics or issue a multi-document check. Do not call that unrestricted workflow a pure single call.
A host can preproject supported fields, provide bounded batches, explicit exposed edges and closure, and cache
immutable preparation. If a rule genuinely needs adaptive traversal, declare a separate session profile or leave it
unoffered until the host can supply the complete bounded proof. The rule cannot certify its own input digest,
choose the required roster, issue new reads, apply a fix or mint cross-document anchors. Match findings and fixes
to the captured evidence and issued authority. An exhausted page or hidden record yields incomplete coverage.

**Old-reader workbook counterexample.** Save a dynamic array from `craft_fn(A1)` with two distinct values and a native
dependent formula. Open in a feature-aware reader with the plugin removed. Allow stale display from the saved cache.
On Recalculate, propagate an unavailable binding and its impact on the spill and dependents, without replacing the
formula or accepting the prior result as current. Repeat with a native same-name function and a delayed prior-generation
result. In the old reader, opening the feature-required native file for edit must refuse before it can strip the binding.
For legacy exchange, require tested read-only behavior or an explicit native Convert to Values using a complete
chosen snapshot, with source and freshness disclosed. A standard cached XLSX value alone provides neither identity
nor reliable refusal, so a writer that can only emit this representation cannot offer lossless editable exchange.
Reopen every produced file in both readers and compare its formula/binding, exact spill and downstream values. A
control that changes the writer to accept the stale cache must fail even if the workbook initially paints correctly.

**[source]** `crates/xlsx/src/sheet_write.rs:build_craft_cell@607466faeaf4` writes a formula and a scalar cached
value independently. `sheet_read.rs:read_craft_cell` interprets dynamic spill cells against the formula's range.
`sheet_read.rs:forget_dynamic` also shows a deliberate existing fallback where cached spill values can become plain
values for a Python cell without code. Use that behavior to test the real old-reader transformation before relying on
a new custom part to preserve a future Craft binding.

## Exact geometry and runtime lessons

**Exact geometry** uses a Processor for bounded parametric/sketch/body plans and Providers for projections,
snap candidates and import/export. Native CAD performs solving and evaluation; native placement commits and resolves
identity/cascades in a checked transaction. Assembly occurrence, configuration and model revision, feature history,
kernel tolerance, units and frame are part of a valid binding and writer receipt. A copied face ID, triangle list,
bounding box or stale feature cache cannot replace exact topology. Portable BOM row projection can share guest bytes,
while acquisition, grouping and publishing semantics remain host-specific. Exact reuse also depends on kernel
operation availability and measured tolerances. Import into a staged body, then validate manifold/orientation,
units, entity table and named associations. Plot or STEP export must traverse the same proven generations.

**SolidCraft component runtime [source].** Manifest `crates/craft-plugin-wasm/Cargo.toml:wasmtime@fbbba21c490a`
declares 48.0.8 with component, cache and call-hook features. At the same pin `src/native.rs:link_host_query`
gates WIT imports, `run_mode`/store setup uses fuel, limits, call hook and an epoch callback, and `publish_writes`
renames staged files individually. Existing typed worlds demonstrate cold commands, panels, bounded host queries and
codecs in a desktop host. The import path explicitly checks importer output before settings adoption. Reuse the
native validation, command staging, consent shapes and tests. Port alongside broker receipt and rollback tests,
including a failure after the first staged rename. A first rename can succeed before a later one fails. Runtime
imports are additional work that needs its own limits; wall/epoch/fuel guards do not qualify audio. Replace the
legacy engine under the single-kit rule after every native UI/CLI/writer route has replacement evidence.

**Craft Anything component runtime [source].** `crates/engines/Cargo.toml:wasmtime@b8be97a8ce47` declares 49
and `Cargo.lock:wasmtime@b8be97a8ce47` resolves 49.0.7.
`crates/engines/wit/plugin.wit:world checks-plugin` and `crates/engines/src/wasm_plugin.rs:from_bytes`, `instance`,
`call_export` and `run_check` show a small import-free cold-call profile. The linker is empty. Each call instantiates
again with a fuel budget and memory limiter, then checks a lifted string against the output cap. This models cold
check functions, not callback dispatch. An after-lift output limit does not bound preallocation at the crossing.
Check linked imports statically, bound both directions before conversion and persist observations under the host
roster/candidate. Keep the native build runner outside guest authority.

**ABI recommendation [paper, hypothesis].** Keep the core-module wire as the shared executable offer. The local
WIT runtimes contradict an absolute statement that components are unusable; they demonstrate tightly scoped cold
desktop calls. They do not rebut the hot bulk-copy, web/replay portability and trusted-runtime arguments in
[engine-perf §4.3](../../research/engine-perf.md#43-why-not-the-component-model-and-wit). Use existing WIT as
migration evidence or a descriptive schema, with one generated semantic source. An optional cold component route
needs independent proof of lower/lift cost, pre-lift bounds, cancellation, all target builds and semantic parity.
It cannot introduce a parallel package, consent or document model. Compare one pure check with one exact-geometry
command at matched payload sizes, then use representative large geometry to expose whether serialization dominates.

## What transfers across hosts

W07 X5 counts reused package bytes in proposed first proofs. Make that an entry/slot capability claim, distinct from
a host accepting the container. Processors ship transferable implementations when the adapter produces equivalent
declared inputs and bounds. Pure Providers ship transferable rules over a shared projection. The native UI, typed
commands, Jobs carrying session approvals and checkpoints, hook delivery and Elements with document fallback carry
per-app obligations. The same archive can bundle host-specific entries. A compare between Logic Pro and Pro Tools
selections or SOLIDWORKS and Fusion selections tests two models against one Craft adapter. It demonstrates no
two-host reuse by itself. The strongest prospective multi-host proofs here are basic instrument playback on
SoundCraft and LoopCraft and a pure record checker over supported text/structure windows. Compare worker and
callback modes separately. A shared `table.function` scalar implementation may register separately as
`expr.function`, while worksheet-only ranges, native error values and spill settlement cannot bind to an expression slot.

## Ten bottleneck traces

Each control is a proposed failure injection. Change one cause at a time, including the final sink where applicable.

| Source → case ID | SDK operation and app seam | Permission and refusal | Measurable check / failure control → decision |
|---|---|---|---|
| SC-04/05/06/08/09/10/16 → **SC060** wavetable instrument, with **SC006** as the out-of-sample stable-modulation control | `audio.instrument`, stable parameter lanes, bundle and native bounce | Declared audio inputs only. Missing state migration or entry preserves unresolved lanes and denies uncovered bounce. | Decode impulse and sustained sections at two automated values. Remove the plugin after renaming/reordering controls, reopen and save, then confirm exact unresolved lane and record bytes. Final destination hash is unchanged until exact coverage is established. Substitute tone or silence in the writer to demonstrate test failure. → A2.2, A2.8 |
| SC-01/02/03/07/14/16 → **PT118** keyed spectrum processing | `audio.effect` with admitted sidechain layout; strip and aux compensation | Bound key bus is explicit. Unapproved, retired or misaligned key rejects the arm or delivery. | Compare spectral attenuation at two sample-aligned key impulses, then run the late/open, closed-slot, spinner and double-subperiod controls. One delayed donor sample and a stale-slot swap each fail. → A2.3 |
| SC-02/04/05/08 → **PT136** internal arpeggio and cold bounce | `audio.instrument` transport reset and sample events | External patterns only through an admitted source. Missing pattern banks or replay origin prevent ready. | Compare onset order and voice ownership through tempo change on live and cold offline render. Remove pre-roll origin or one pattern and require refusal where nominal start still matches. → A2.1, A2.3 |
| Public LoopCraft model and SC instrument control → **LP073** | `audio.instrument` plus named bank/source; LoopCraft adapter seam pending | Pick bank off callback. Revoke during verify; refuse activation or unsupported slides. | Overlap equal notes in repeated pattern occurrences, slide one and release the other across a device split. Live and bounce must land at the same sample offsets. Keying by pitch or channel alone corrupts the result. → A2.1 |
| GC-01/02/04/05/06/07 → **GC027**, private trial plus formula-carrier control | `job`, `table.fork`/private trials, `table.function` | Selected closed graph read, sparse document edit only at commit. Volatile external or changed dependency, stale result, older writable reader refuse. | Recalculate identical candidate through native calc, then mutate the objective and exercise the two-reader spill fixture above. Count unchanged formula/report state for rejected trials. Cache-only promotion fails. → A2.4, A2.8 |
| MA-01/02/03/04/05/07 → **MA101** | Selected metadata `command` joined to reviewable native task/draft intent | Separately approve any attachment. Use local proposal only. No account sync, guest Send or remote task authority. | Switch accounts and replace one attachment after review, then attempt one reply twice. Expected one local accepted task identity and zero denied reads, Send or remote actions. Swapping the attachment key with a filename fails. → A2.6 |
| NC-01/02/03/04/05/08 → **NC128** | `job`, page tree/selected titles, reviewed index draft | Title-only reads. A private child or moved hierarchy invalidates prior order; body and attachment grants are absent. | Count projected page titles, zero attachment bytes and one accepted write across a refresh/rerun. Inject a private title and duplicate page title on a different occurrence. A copied display title or body read fails. → A2.5, A2.6 |
| CC-01/02/03/04/07/08/09 → **CC156** | `doc.checker` plus host proxy inspection and reviewed cleanup, then plot | Read approved opaque metadata and require separate covered native edit. New block reference refuses deletion. | Native equivalent plots plus decoded unaffected entities and retained proxy payload digest on reopen. Add a reference during review, then miss a required feature at final plot. Require no output replacement and zero deletions. → A2.7, A2.8 |
| SO-01/02/03/04/05/06/08/12 → **SO106 / SO027** | Typed BOM projection with `job`/staged writer. Same host, independent source models. | Configuration-scoped read and independent file destination. Suppressed occurrence or ambiguous face lineage cannot silently rebind. | One part used twice, one suppressed, then history rollback and same-label recreation. Compare exact row counts and identifiers and exercise the exact writer sentinel test below. Index-only reuse fails. → A2.7 |
| CA-01/02/03/04/05/06/08/09 → **CA009**, with the required-check roster control | Scoped project index gives a source span; pure `doc.checker` may join a separate saved comparison | Selected root/source read only. File replacement and process start are separate authority. | Duplicate definitions behind aliases, change bytes after lookup, drop a required rule after roster freeze. Record stale navigation rejection, full roster with unavailable status and zero writes or process launches. Reusing old finding without its input stamp fails. → A2.5 |

### Family-level final output controls

- **Audio.** The renamed-parameter/missing instrument test above must compare the decoded writer samples and original
  destination bytes. Wire the fixture with a synth that produces visibly different stems at two automated settings and
  another unrelated lane that plays throughout. With no matching freeze, recovery may audition silence with a diagnostic.
  A final bounce of the affected bus must refuse. An exact, source-matched frozen stem can be used under the explicit
  frozen-output route with coverage across returns, latency, events and tail. Compare same-engine PCM exactly and
  reject cross-engine differences above the proposed 10⁻⁶ full-scale bound. While the package is missing, neither a
  matching new control label nor the plugin's absence can justify migrating or dropping a key. On reinstall a presentation
  rename keeps its ID. A genuine semantic rename needs the known schema remap and validation with all lanes. No silent
  dry route, implicit silence or stale file passes the test.
- **Records.** The GridCraft two-reader test checks native open, formula dependency invalidation, final recalc and the
  spreadsheet writer independently. For a fixture where `f(x)` spills `[x, x+3]`, choose a saved input 4, change
  it to 9, and check the dependent SUM. The old display value is 11, the expected current result is 21 and a missing
  implementation has to report an unresolved result on recalc. The old reader has to reject the live carrier where it cannot preserve semantics or
  recognize a tested read-only/flattened derivative. When a legitimate native user changes the precedent in a reader
  without the function, an unresolved result plus propagated diagnostic is observable. The earlier values remain only
  an explicitly stale display. This can fail even when the row count and displayed first cell agree.
- **Exact geometry.** Save a part with a plugin-driven exact cut plus a native feature that uses one cut face.
  Positive control calculates and exports STEP; decode with an independent native reader and check topology,
  characteristic sections, orientation, units and analytic area/volume within declared tolerances. Then remove the
  plugin and alter the parent to split or recreate the face with the same label. Keep the earlier display mesh.
  Require no publish into a pre-existing sentinel file from UI, CLI or queue and no compliant receipt. Mutate the
  writer to emit the earlier exact body, then to trust the mesh bounds. A through-hole gauge should detect a displaced
  interior opening in bodies with the same external bounds. Both mutations must fail. A legitimately frozen exact
  derivative is eligible only for explicitly scoped export when its coverage matches the requested source.

## Ranked host changes

1. **SoundCraft.** Establish the lossless carrier and old-reader refusal on bare and archive paths, durable lane
   identity, and one actual offline writer route with decoded positive and missing-entry controls. Separate device
   and worker qualification from that slice. Run the audio gates before offering any live guest variant.
2. **SolidCraft.** Bind exact picks to revision/configuration/lineage, validate candidate rebuild on scratch, then
   prove coverage from native command and plugin import through STEP and the staged writer. Port the existing
   runtime's narrow behaviors with separate per-write receipts and recovery before replacement.
3. **GridCraft.** Add exact formula registration and generations to native calc first. Gate the native persistence
   profile and explicit materialization in the legacy format before Add-ins activation. Then complete private trials.
4. **CADCraft.** Establish retained opaque bytes and reference ownership through save/old formats. Add proxy
   impact and exact pick proposals and carry guard coverage to plot and command-line variants.
5. **Craft Anything.** Freeze required roster before discovery and seal observations with exact candidate/file digests.
   Port the smallest check to the core module and take one scoped navigation result through the alias/replacement control.
6. **MailCraft.** Implement privacy-stratified selection, attachment identity and local-only proposal/draft settlement.
   Verify cancel, reply deduplication, account switch and zero Send/sync calls.
7. **NoteCraft.** Add a notebook occurrence and structural generation in page drafts. Start with a title-only index,
   then page-body and ink fixes, export and multi-page recovery.
8. **LoopCraft.** Obtain pinned local source and lock inventory before approving adapter work. Verify occurrence/sample
   mapping, legacy reader refusal and bounce separately before attempting the slide offer.

## Pin and evidence limits

All seven requested local revisions matched `git --no-lazy-fetch rev-parse --short=12 HEAD`. The two study suffixes
share host pins. No credited seam or runtime blob was missing in the pinned file reads. ArtCraft's optional anchor
pin was `14fefebf386f`. LoopCraft has no local checkout and contributes no local seams. Does the public
manufacturing evidence map to all nominated exact native features? Does a plugin-dependent XLSX workflow survive
each old writer? Can callback entry/exit including trap and teardown meet the named machine budgets? These require
future native behavior proofs and are not implied by the validator.

The proposed audio cases in [audio workflows](../../needs/checks/audio-workflows.md) and the 266 grouped inventory IDs
in [coverage](../../needs/checks/coverage.md#inventory-join) are separate counts. A reused proof does not imply that an
unopened product manual was independently read or that an app could ship the implementation. NoteCraft's sample
concentration and Craft Anything's reference-only selection limit generalization, independent of row completion.

The joins follow the A2 brief's full row coverage for all source-pinned hosts. A shared seam means that the specified
host owner would have to participate. Row status `partial` is an authored design route with remaining work.
`blocked` includes excluded external dependencies. LoopCraft is `paper` throughout. No row is a runtime conformance
result, and W08's B6 implementation deferral still applies. The validators below check schema, sample coverage and
indexed source text. They do not exercise the operating-system callback, workbook, kernel or writer.

The evidence overlay includes all 30 selected excerpt rows plus 64 prior rows. For the prior pass 21 GridCraft,
21 MailCraft and 20 NoteCraft rows reached publisher content. Two inaccessible prior entries are retained as
unresolved. Across both passes 86 rows have opened product evidence and six retain first-party excerpts.
Publisher download claims are cumulative signals and do not indicate active installs.

[SoundCraft](A2-joins/soundcraft.tsv) · [SoundCraft / Pro Tools](A2-joins/soundcraft-protools.tsv) ·
[LoopCraft](A2-joins/loopcraft.tsv) · [GridCraft](A2-joins/gridcraft.tsv) · [MailCraft](A2-joins/mailcraft.tsv) ·
[NoteCraft](A2-joins/notecraft.tsv) · [CADCraft](A2-joins/cadcraft.tsv) · [SolidCraft](A2-joins/solidcraft.tsv) ·
[SolidCraft / Fusion](A2-joins/solidcraft-fusion.tsv) · [Craft Anything](A2-joins/craft-anything.tsv).

## Validator receipts

Run from `plugins-home` on 2026-12-13 using the available `tools/xtask/target/debug/xtask`.
Both commands exited 0. `pending` is the tool's output for studies assigned outside A2.
There are 1,000 joined cases across the ten files. The 921 unblocked rows have a do-nothing control.

```sh
tools/xtask/target/debug/xtask joins docs /home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/A2-joins
tools/xtask/target/debug/xtask seams /home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/A2-joins /home/ash/Projects/artCraft/work/plugin-system
```

```text
study	rows	paper	partial	blocked	host-only	verified	missing_operations	acceptance_without_null
anicraft	pending
cadcraft	100	0	94	6	0	0	6	0
craft-anything	100	0	99	1	0	0	34	0
deckcraft	pending
designcraft	pending
effectcraft	pending
figcraft	pending
filmcraft	pending
gridcraft	100	0	87	13	0	0	15	0
lightcraft	pending
loopcraft	100	100	0	0	0	0	8	0
mailcraft	100	0	64	36	0	0	38	0
materialcraft	pending
notecraft	100	0	99	1	0	0	21	0
pdfcraft	pending
photocraft	pending
solidcraft	100	0	92	8	0	0	23	0
solidcraft-fusion	100	0	93	7	0	0	10	0
soundcraft	100	0	99	1	0	0	10	0
soundcraft-protools	100	0	94	6	0	0	17	0
stencilcraft	pending
texturecraft	pending
vectorcraft	pending
wordcraft	pending
seam	cases
SO-03	200
SC-16	187
SO-06	172
SO-05	156
SO-02	155
SO-08	154
SC-03	146
SC-08	140
SC-02	127
SO-09	103
CA-01	100
CA-08	100
CC-01	100
GC-02	100
GC-09	100
MA-01	100
NC-03	100
CA-03	99
MA-08	98
CC-09	96
NC-01	96
SO-01	96
NC-04	91
CC-04	87
CA-02	84
NC-02	84
SC-07	78
MA-03	75
SC-01	74
CA-04	71
CC-05	69
CC-10	69
SC-12	68
SO-04	68
GC-07	65
GC-08	60
MA-04	59
CC-06	53
SC-09	51
SC-14	46
GC-05	44
SO-12	42
GC-04	41
MA-05	39
SC-05	38
SC-04	37
CA-06	36
CA-07	36
SO-11	36
SC-06	35
CC-07	31
MA-07	31
NC-08	30
CC-03	29
MA-02	27
SC-11	27
SO-13	26
CC-08	25
MA-06	25
GC-01	24
SC-15	24
GC-12	20
CA-05	18
SC-13	17
CC-02	16
GC-10	13
GC-14	10
GC-03	9
GC-06	9
GC-13	9
NC-05	9
SC-10	8
SO-07	7
SO-10	6
SO-14	6
NC-06	4
NC-07	4
CA-09	1
```

```text
seams	79	verified
```
