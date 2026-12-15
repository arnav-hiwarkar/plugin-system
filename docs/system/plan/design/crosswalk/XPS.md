# XPS · PhotoCraft crosswalk

> **Integrator note (Fable, 15 December 2026).** Task XPS-b (Sol 6.2 Medium, Archbox), returned 08:03 UTC. Routes re-
> derived from D08 revision 2 and R08b. Row table: [XPS.tsv](XPS.tsv), 200 rows. A "gap" here means the editor chapter
> names no route for the row today; task GAP1 is sorting gaps into missing interfaces, missing native features and
> policy. **Delivered, not accepted.** Findings are tracked in the [register](../LIMITS.md); dispatch is in the
> [queue](../QUEUE.md).

15 December 2026 · task XPS-b · PhotoCraft pin `f488dbacd4bb` · Sol Medium, not reviewed; source reading only.
Dates, pins, phases, case IDs, source lines and document labels are identifiers. Figures for rows are counts.

## Coverage

| Status | Targets (count) | Cases (count) |
|---|---:|---:|
| routed | 0 | 0 |
| routed-native-change | 3 | 19 |
| gap | 88 | 72 |
| cannot | 7 | 5 |
| unknown | 2 | 4 |

Every row names an owner and a deciding experiment. Unresolved workflows stay open. No new plugin capability
was demonstrated. `routed-native-change` records a bounded destructive design path through D08 §8 or §10
requiring the adapter. A missing guest offer, missing design step, or wrong-picture path is a gap. `cannot`
means excluded by current policy. `unknown` means the deciding evidence is missing. Target scope uses the
advertised workflow, including meaningful advanced behavior. Case scope uses the written task and D28's hardest
rung. A D11 phase locates the relevant work and may cover only part of the row. A dash in blocker means D08 and
R08b have no matching finding ID. Gaps can cite an incomplete D08 seam.

The TSV starts with the ranked targets in rank order, followed by the PC cases in source order. Product IDs
overlap on 77 rows (count of shared IDs), and both scopes keep their original ID. T and C below mean target and
case. Long-tail entries are outside the target count. The PC ID endpoints and both expected row counts matched.

## Primary blocking capabilities

| Capability | Affected rows (count across both groups) |
|---|---:|
| Structured edits | 34 |
| Offline models | 24 |
| Exact-pin freshness | 15 |
| Bounded global input | 14 |
| Gesture transactions | 9 |
| Action authority | 7 |
| Format registration | 7 |
| Device access | 6 |
| Nested input proof | 6 |
| Network access | 6 |

Each unresolved row contributes its first deciding capability once. Ties sort alphabetically. Workflow evidence
also has 6 rows (count) and describes missing evidence. It does not name a capability.

## Source spot checks

“Confirmed” describes native control flow. “Wrong” describes the D08 r2 claim or omission at the cited seam.
Each locator is `repo/path:line`. No finding here is a runtime result.

| D08 route | Verdict | Anchor and observed behavior |
|---|---|---|
| §8 destructive | confirmed | plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:128 · channel target precedes raster |
| W01 canvas | confirmed | plugins-photocraft/crates/compose/src/content.rs:82 · reads layer surface |
| W05 native save | confirmed | plugins-photocraft/crates/format/src/convert.rs:187 · saves stack and cache together |
| W06 previews | confirmed | plugins-photocraft/crates/io/src/lib.rs:1439 · renders from the saved document copy |
| W09 PSD | confirmed | plugins-photocraft/crates/io/src/smart_map/export.rs:369 · omitted filter generates a warning |
| W11 ORA | confirmed | plugins-photocraft/crates/io/src/ora.rs:602 · per-layer render; merged and thumbnail at :684 |
| W13 Batch | confirmed | plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:487 · per-item scratch session |
| W14 Image Processor Fit | confirmed | plugins-photocraft/crates/engine-core/src/cmd/file_cmds/processing.rs:48 · runs Image Size |
| W15 Data Sets replace | confirmed | plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:275 · replacement refreshes |
| W16 Layers to Files | confirmed | plugins-photocraft/crates/engine-core/src/cmd/file_cmds/export.rs:134 · clears clipping on isolation |
| W18 Artboards to PDF | confirmed | plugins-photocraft/crates/engine-core/src/cmd/artboard_cmds.rs:1477 · flattens the isolated page |
| W19 Quick Export | confirmed | plugins-photocraft/crates/engine-core/src/cmd/web_cmds/quick.rs:224 · flattens prepared copy |
| W20 Save for Web | confirmed | plugins-photocraft/crates/engine-core/src/cmd/web_cmds/save_web.rs:280 · composite before slice writes |
| W25 print | confirmed | plugins-photocraft/crates/engine-core/src/cmd/print_cmds.rs:896 · fresh scratch session |
| W26 Contact Sheet | wrong | plugins-photocraft/crates/engine-core/src/cmd/automate_cmds.rs:1100 · resizes then flattens each import |
| W27 LUT | confirmed | plugins-photocraft/crates/engine-core/src/cmd/file_cmds/export.rs:516 · whole RGB stack renders over lattice |
| W28 Copy Merged | confirmed | plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:464 · reads composite inside the job |
| W29 Copy layer | wrong | plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:773 · layer paste duplicates the live record |
| W36 Flatten | confirmed | plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:354 · writes a raster composite |
| W37 Rasterize | confirmed | plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1080 · refreshes only if cache absent |
| W40 derived edit | confirmed | plugins-photocraft/crates/engine-core/src/cmd/channel_cmds/calc.rs:47 · resolves source before write |
| W41 nesting | wrong | plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:315 · outer render consumes child pixels |
| W44 linked refresh | wrong | plugins-photocraft/crates/engine-core/src/link_watch.rs:209 · first stamp after open triggers no refresh |
| W45 refresh/receipt | wrong | plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:54 · hashes all params |
| File Export As | wrong | plugins-photocraft/crates/ui-egui/src/dialogs/export_dialog.rs:764 · flatten before service export |
| Layer Export As | wrong | plugins-photocraft/crates/engine-core/src/cmd/layer_menu_cmds.rs:1214 · direct encoder and write |
| Convert to Layers | wrong | plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/unpack.rs:284 · bake or unpack |
| Filter dialog preview | wrong | plugins-photocraft/crates/ui-egui/src/dialogs/filter_dialog.rs:2085 · separate proxy session |
| Autosave | wrong | plugins-photocraft/crates/format/src/autosave.rs:154 · queues snapshot outside ordinary export |
| Recovery | wrong | plugins-photocraft/crates/format/src/autosave.rs:446 · loads via the recovery manifest |

W18 stays a cache consumer and needs preflight on each isolated page before flattening. W26 is refresh plus bake,
with a per-input decision before placing a cell. W27 splits by scope. The whole RGB stack uses smart-layer cache
pixels over a synthetic backdrop. Selected and non-RGB paths use adjustment-only evaluation at
`plugins-photocraft/crates/engine-core/src/cmd/file_cmds/export.rs:611`. Test the whole-stack branch with a
backdrop-sensitive effect. Require lattice-specific evaluation or a named refusal before any LUT bytes.

## D08, D28 and D17 joins

Six (count) distinct case IDs have an explicit D17 PhotoCraft reference. Each scope difference is below.
D28 assigns an authoring rung. D17 and D08 discuss feasibility on different scopes. An equal rung is no proof.

| Case | D08 r2 and XPS decision | D28 hardest | D17 distinction |
|---|---|---|---|
| PC003 | §3/W05 stores appearance; R08b T-R downgrades live eligibility to gap | reducer | PC1 only scopes editable missing-package recovery; control-point gestures also need PC-G5 |
| PC036 | §11/PC-G5 leaves tool binding open | reducer | PC2's paper stroke edits an existing mask; full cutout also needs extraction and hair refinement |
| PC062 | W13/W20 and §8 cover preparation in principle; framing, gain-map output and exact-pin replay remain open | reducer | PC5's typed command replay is partial; it does not prove the full web/HDR deliverable |
| PC097 | PC-G10 groups cloud with this integration; its stated backend is local but still a service and is denied | blocked | PC3 separates service denial from the partial in-process candidate path; D28's basic reducer covers only the latter |
| PC113 | §10 requires a bounded reduce/map or explicit exception; ordinary bands cannot supply global gain | program | PC4 credits a whole-frame call on paper under extra budget; native bands do not implement it |
| PC118 | §8 records filter steps; §11/PC-G7 leaves discovery and replay authority open | reducer | PC5 has partial evidence for recording and batch replay, without action search or a safe replay contract |

Shared-scope variants without their own row. PC3's in-process candidate job in §9 remains a PC-G4 model gap.
PC6 is an off-playhead neighbour read, distinct from PC075/PC076 cel authoring. D08 §8/PC-G9 and D17 both
withhold the temporal offer. D28's reducer rung for those cel rows describes edits, without a temporal port.
D30's proposed reads for PC083/PC084 do not settle native clipping parity or the plugin's multiscale writer.

## D38 removal effects

Rows below are affected on the requested path. Conditions name the replacement needed to preserve the workflow.

| Cut or merge | Rows and consequence |
|---|---|
| Remove a global declaration along with probes or frame calls | T/C PC113 and PC025; T T-PS-009 and C PC016 need stable document statistics. Declared reduction makes these simpler; use a distant sole maximum or asymmetric patch. |
| Remove explicit adaptive reads altogether | T/C PC026, PC028, PC035 and PC110 need bounded gather, wrap or donor access. No confirmed need for a second probe round. An over-request above reservation would break these variants. |
| Keep layout implicit or discard physical resolution | T T-PS-008, PC109, PC017 and C PC040, PC111, PC113 risk wrong sample semantics. D38 keeps named profiles; include physical units in input identity where observed. |
| Replace receipt graph and route checks with a tag alone | T/C PC003, PC062, PC079, PC083 and PC101, plus T T-PS-019, T-PS-022, T-PS-023, T-PS-024 and PC084, and C PC114. A typed tag simplifies hand-off only if bound to input closure, output and trust with sink-specific checks. |
| Drop set records without native atomic publication | T PC101, T-PS-023, PC083, PC084, PC062; C PC101, PC083, PC084, PC062. Inject failure after staging a member. |
| Collapse gesture declaration and private records | T PC034, PC036, PC063, PC074, T-PS-016; C PC033, PC034, PC036, PC074. In-pass host answers and owned State/Result simplify these if capture and undo survive a stalled guest. |
| Merge command staging and job custody into Change | T T-PS-018, T-PS-021, PC023, PC053, PC118, PC121; C PC023, PC029, PC053, PC118, PC121. One transaction simplifies authoring; preserve per-item grants and one-shot candidate adoption. |
| Reserve device families and defer runner | T PC094, PC095, T-PS-007; C PC093–PC095 stay excluded. T/C PC026 and PC113 may miss latency budgets with an interpreter. Source alone cannot settle speed. |

## Changes and open decisions

- Use a kit-defined semantic input digest. Exclude receipt, display metadata and placement bookkeeping from
  stage identity. Compare resolved profile, resolution, native host/kernel and font identities when relevant.
- Bind Ready to an exact package and a non-reused generation. Require a miss when the pin is absent. Preserve
  per-route state. Recheck at final hand-off. Test same-id replacement before refresh, resident and purged.
- Bind the outer nested/linked cache and final mixed pixels to trust. A forged internally consistent receipt
  must refuse. Keep the session's placement counter monotonic across undo. Allocate on every landing,
  including New Document and unpack, and prevent colliding records from borrowing Ready state.
- Register actual UI, engine and format hand-offs. Split W29's live paste from its OS pixel mirror. Add
  Export As, Convert to Layers, proxy preview, cross-document landing, autosave and recovery to the census.
- Saved-result output policy, the manifest carrier, and the grant/enable generation terminology still conflict
  with D11 and the shared contract. Follow D11 refusal before X6 and require an owner decision after it.
- Still unknown by this evidence are PC068's scoped stylus path, PC082's local versus service encoder, PC084's
  exact multiscale writer, and PC107's editable matching workflow. T versions of PC068 and PC107 are also open.
  The corresponding TSV fixtures identify the missing evidence. Model qualification, web runtime parity,
  cold/warm behavior, throughput, and the D38 adaptive-read and revoke barriers need execution later.
