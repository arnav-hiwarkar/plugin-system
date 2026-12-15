# D35 · Common foundation: shared, profile, adapter, native

> **Integrator note (Fable, 15 December 2026).** Task D35, earlier called SU1 (fresh Fable 5.2 High, Mac), written
> 07:37 UTC. The common contract across the suite: four layers with a membership test each, a 330-cell matrix over 22
> hosts, offer and version negotiation, two plugins written once, WordCraft as the worked fourth host. Five columns
> are verified at the pins; the other 17 come from the earlier host chapters and are unverified. Checked on receipt:
> no private paths, line lengths, links. Written without sight of the five independent probes
> ([D36a](D36a-soundcraft.md) to [D36d](D36d-vectorcraft.md)) or the life-cycle test ([D37](D37-common-life-
> cycle.md)), by design. A reviewer of the profile and version rules and a probe-against-foundation comparison are
> being dispatched. Neither lead has voted. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D35 (was SU1) · architecture draft, not reviewed; source reading and arithmetic only.
Pins confirmed by command at 07:21 UTC, all checkouts clean: EffectCraft `212e73e0a0af`, FilmCraft
`9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`, SoundCraft `5497ed5a0b3b`, VectorCraft `c1f389a794fb`, WordCraft
`26fd9123a6e3`, AniCraft `3466648aa806`, DesignCraft `90f445eefa6a`, FigCraft `8d48f538bf07`, LightCraft
`b752b5f0501d`, MaterialCraft `589e1e10fc4d`, TextureCraft `8d5f47c70996`, launcher `4d971971cc66`, kit
`7c9c70be34e1` (older kit `68bd8c3e27f5` not read). Design docs read at plugins-home `931edee`: D04 r2, D19,
D13a, D22, R03, the apps index, spine, kinds and adapter chapters, plus the private A6 draft D25. Nothing was
built or run. No cargo, rustc or guest code was invoked. Every number is marked arithmetic or estimate.

**Reading rules.** EC, FC, PC = EffectCraft, FilmCraft, PhotoCraft; they stay primary and nothing below asks
them to weaken a design for a later host. Host codes follow `docs/system/kinds.md` §6: VC VectorCraft, FG
FigCraft, AC AniCraft, LC LightCraft, MC MaterialCraft, TC TextureCraft, SC SoundCraft, LP LoopCraft, WC
WordCraft, DC DesignCraft, GC GridCraft, DK DeckCraft, PD PdfCraft, CC CADCraft, SO SolidCraft, ST StencilCraft,
MA MailCraft, NC NoteCraft, CA Craft Anything. **Observed** means I read the line at the pin. **Chapter** means
the earlier host chapter says so and I did not check it. **Proposed** is design. A native-only feature is never
counted as plugin capability, and nothing here has run.

**One-paragraph finding.** The earlier suite design (spine, kinds, adapter) was already medium-neutral: one
`Medium` trait, about 60 kinds, offers per build target. The current run (D04 r2, D13a, D19, D22) rebuilt the
contract from three raster editors and wrote raster and video terms into four places that become durable or
ABI: the saved placement's single `semantic_profile`, the record key range in rational time, the `Need` type
with pictures and planes, and admission priced in texels. The fix is small if made before the first durable
write: keep one core that names no medium, clock or coordinate system, and move every such term into a named,
versioned **profile** that a host offers and a package requires. The three primary editors lose nothing: their
terms move, unchanged, into the first five profiles.

## 1. Layers

| Layer | Membership test (all clauses must hold) | Holds |
|---|---|---|
| **Core** | Every one of the 22 hosts needs it to host any entry at all. Its definition names no medium, clock, coordinate system, native object or output route. Adding a host or a profile changes none of its bytes | Wire and canonical encoding; package, digest domain and pin; manifest and binder; permission gate and grant generation; request life cycle; admission ledger; failure and placement states; placement frame; derived-record frame; receipt frame; version rules; conformance harness |
| **Profile** | At least two hosts share it unchanged and at least one host cannot offer it. It fixes result-affecting meaning (what a unit is, how it is addressed, on what key, in what encoding, what an edge means). A package must be able to require it by name without naming a host | The 14 names in the table below |
| **Adapter** | Maps native objects to core and profile types. Holds no policy. Could be deleted and rewritten from the host source plus the profile text. If two adapters contain the same mapping, it moves to the kit | `crates/plugin-adapter` per host: projection, slot registration, sink hooks, UI mounts |
| **Native change** | Changes the host's saved bytes, evaluation order, cache key or an output route even when no plugin is installed, or cannot be made from outside the engine | Tagged carrier variant, stable identity, route and cache fixes, resolver seam, unknown-record preservation |

**What a profile is, as a type (Proposed).**

```text
ProfileRef { id: Name, major: V, minor: u32 }
Axis       = Medium | Key | Signal
ProfileDef { ref: ProfileRef, axis: Axis,
             unit: UnitDef,                    // one element, and what an Extent or KeyRange addresses
             stages: Set<StageName>, edges: Set<EdgeName>,       // Medium only
             price: Map<Resource, PriceRule>,  // admission cost per unit, per resource class
             identity: Vec<FieldName>,         // fields every evaluation digest must include
             suite: SuiteId }                  // conformance suite; passing it is what "offers" means
Shape      { medium: ProfileRef?, key: ProfileRef, signal: ProfileRef? }   // one per port
```

A profile is immutable once a durable write references it; a change of meaning is a new major. A kind stays what
the spine says (the role an entry plays); a slot constraint stays host-owned; a **Shape** is the new saved fact
that says what flowed through a port. Kind = role, profile = data, constraint = place.

| Axis | Name | Unit and address | Hosts that would offer it (Chapter unless marked) |
|---|---|---|---|
| Medium | `raster@1` | Sample grid; extent = rectangle at a document scale; tiles | EC, FC, PC (Observed); LC, TC, DK, AC, VC, FG, DC, MC |
| Medium | `audio@1` | Planar sample block; extent = frame span × channel set | SC, FC, EC (Observed seams); LP, AC |
| Medium | `text@1` | Logical ranges of a story with attributes; extent = range set | WC (Observed); DC, MA, NC, DK, FG, EC, FC |
| Medium | `path@1` | Resolution-free paths and paints; extent = bounds + tolerance | VC, EC shape layers (Observed seams); FG, DC, CC, ST |
| Medium | `table@1` | Typed cells; extent = range | GC, DC |
| Medium | `mesh@1` | Geometry with named topology | SO, MC, TC |
| Medium | `value@1` | Typed scalars and curves (ease, expression, graph node value) | EC, AC, MC, FG |
| Key | `key.still@1` | No independent axis | PC, LC, VC, FG, TC, MC, DK, CC, SO, ST |
| Key | `key.timeline@1` | Exact rational time on named clocks; random access; D13a's five bases | EC, FC, AC |
| Key | `key.stream@1` | Monotonic sample index at a declared rate; causal state; latency, tail | SC, LP, FC and EC audio |
| Key | `key.flow@1` | Anchored position in story order; no clock; edits remap | WC, DC, MA, NC |
| Signal | `signal.scene-rgba@1` | Float, premultiplied, tagged working space | EC, FC, LC, MC |
| Signal | `signal.doc-colour@1` | Document mode and depth, declared alpha association, ICC | PC, VC, FG, DC, DK, TC, AC |
| Signal | `signal.pcm@1` | 32-bit float planar, declared rate and layout | SC, LP, FC, EC |

**How many the first release needs: five (arithmetic).** `raster@1`, `key.still@1`, `key.timeline@1`,
`signal.scene-rgba@1`, `signal.doc-colour@1`. That is exactly today's three-editor design, renamed. **Five more
must exist as paper fixtures before the freeze** (`audio@1`, `key.stream@1`, `signal.pcm@1`, `text@1`,
`key.flow@1`), because sections 4 and 6 use them to prove the core types take a non-raster profile with zero
core edits. The other four are reserved names with no definition. Reserved names carry no promise.

**Rule for adding a profile.** (1) Two hosts' seams are read and cited, or it starts as `app.<app>.*` in one
adapter and cannot be saved in a portable placement (the spine's existing promotion rule). (2) It needs zero
core changes; a request that needs one is a core major and is refused as a profile. (3) It ships a conformance
suite in which every test names the cheapest wrong adapter it rejects. (4) One plugin exists whose source names
no host. (5) Its admission prices are registered. (6) Registry append only; it raises the wire minor.

**Adapter budget.** Keep `adapter.lines` at 2,500 handwritten lines per host (existing rule, a target, not a
measurement). Proposed sub-budget, estimate: 400 lines per medium projection, 250 per key, 150 per signal, and
the rest for slots, sinks and UI mounts. A host over budget moves a repeated mapping into the kit.

## 2. The matrix

**Cell meaning.** The core is present in every cell by definition. The cell names the class of the *dominant
work the host still owes* for that area. `S` shared (nothing beyond calling the core); `P:x` profile (the
variation is fully named by profile x and the adapter work is the standard projection for it); `A` adapter
(host glue no profile captures); `N<k>` native change; `–` not applicable; `X:cause` cannot host. Profile codes:
r raster, a audio, t text, v path, b table, m mesh, n value; st, tl, sm, fl the four keys; sc, dc, pcm signals.

Native changes: **N1** tagged carrier variant in a saved type, with a format gate. **N2** stable identity
where the native one is positional or absent, plus N1. **N3** output routes and cache keys that bypass or
predate the effect seam. **N4** resolver seam: late resolution, prefix re-evaluation, decode identity, time-map
completion. **N5** unknown-record preservation through save, autosave, recovery and pruning. **N6** own UI
shell (dock, pane host, fixed panels, vendored UI). **N7** real-time prepared-instance seam on the audio
thread. **N8** foreign container: the durable file is a third-party or synced format. **N9** host recompute
graph (reflow, recalculation, regeneration, cook). **N10** collaboration merge without the plugin on a peer.
**N11** receipt at a writer hand-off the driver does not see. **N12** atomic multi-operation transaction.
**N13** legacy in-process loader to retire.

Columns EC, FC, PC, SC, WC are **verified at the pin** (evidence table below). Every other column is **from the
earlier chapter, unverified at the pin** (apps index, kinds §6, adapter §11); VC has one seam verified only.

| Area | EC | FC | PC | SC | WC | AC | LC | VC | FG | MC | TC | LP | DC | DK | PD | GC | MA | NC | CA | CC | SO | ST |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Entry kinds | P:r,a,v,n | P:r,a | P:r | P:a | P:t | P:r,v,n | P:r | P:v,r | P:v,r | P:n,m | P:r,m | P:a | P:t,v,r | P:r,t | S | P:b | P:t | P:t | S | P:v | P:m | P:v |
| 2 Reads | N4 | N4 | P:r | P:a | P:t | P:r | P:r | P:v | P:v | P:n | P:r | P:a | P:t | P:r | S | N9 | P:t | P:t | S | P:v | N9 | P:v |
| 3 Results | P:r | P:r | P:r | P:a | P:t | P:r | P:r | P:v | N10 | P:n | P:r | P:a | P:t | P:r | S | P:b | P:t | P:t | S | P:v | P:m | P:v |
| 4 Time | P:tl | N4 | P:st | P:sm | P:fl | P:tl | P:st | P:st | P:st | P:st | P:st | P:sm | P:fl | P:st | – | – | P:fl | P:fl | – | P:st | P:st | P:st |
| 5 Colour, sample format | P:sc | P:sc | P:dc | P:pcm | – | P:dc | P:sc | P:dc | P:dc | P:sc | P:dc | P:pcm | P:dc | P:dc | – | – | – | – | – | – | – | – |
| 6 Placement, identity | N1 | N2 | N2 | N2 | N2 | N1 | N1 | N1 | N1 | N1 | N1 | N1 | N1 | N1 | N8 | N1 | X:policy | N8 | N8 | N1 | N2 | N1 |
| 7 Undo | A | A | A | A | A | A | N12 | A | N10 | A | A | A | N9 | A | A | A | A | N8 | N8 | A | A | A |
| 8 Save, recovery | N5 | N5 | N5 | N5 | N8 | N5 | N5 | N5 | N5 | N5 | N5 | N5 | N5 | N5 | N8 | N5 | X:policy | N8 | N8 | N5 | N5 | N5 |
| 9 Consumers, writers | N3 | N3 | N3 | N3 | A | A | A | N3 | A | N3 | N3 | N3 | A | N3 | A | A | A | A | A | A | N9 | A |
| 10 UI, tools | A | A | A | A | N6 | N6 | A | A | A | A | A | A | A | A | A | A | N6 | N6 | A | A | N6 | A |
| 11 Jobs | A | A | A | A | A | A | A | A | A | A | A | A | A | A | A | A | A | A | A | A | A | A |
| 12 Permissions | S | S | S | S | S | S | S | S | S | S | S | S | S | S | S | S | S | S | A | S | S | S |
| 13 Runtime placement | N13 | S | N13 | N7 | S | N13 | S | N13 | S | S | S | N7 | S | S | S | S | S | S | S | S | N13 | S |
| 14 Memory, admission | P:r | P:r | P:r | P:a | S | P:r | P:r | P:v | P:v | P:n | P:r | P:a | P:r | P:r | S | P:b | S | S | S | P:v | P:m | P:v |
| 15 Receipts | N11 | N11 | A | A | A | A | A | A | A | A | A | A | A | A | A | A | – | A | A | A | A | A |

**Counts (arithmetic over the 330 cells = 15 × 22, recounted by script from the table).** Shared 47. Profile
103. Adapter 88. Native change 77. Not applicable 13. Cannot host 2 (MailCraft durable placements, policy). In
the five verified columns (75 cells): shared 8, profile 25, adapter 18, native 23, not applicable 1.

**The ten least shared areas** (ranked by native-plus-cannot cells, then by fewest shared cells; arithmetic):

| Rank | Area | Native + cannot | Shared | What varies |
|---:|---|---:|---:|---|
| 1 | Placement and identity | 22 | 0 | Every host needs its own carrier; four of the five verified hosts have no stable id on the owner |
| 2 | Save and recovery | 22 | 0 | Every format, autosave and recovery root must preserve what it cannot read |
| 3 | Consumers and writers | 10 | 0 | Routes that skip the seam are engine facts, not profile facts |
| 4 | Runtime placement | 7 | 15 | Legacy loaders and the audio thread |
| 5 | UI and tools | 5 | 0 | Five hosts do not use the shared dock |
| 6 | Undo | 5 | 0 | Snapshot undo is common; atomic batches, reflow and peers are not |
| 7 | Reads | 4 | 2 | Profile for most; the two video editors and two recompute hosts need an engine seam |
| 8 | Receipts | 2 | 0 | Writer hand-offs |
| 9 | Time | 1 | 0 | Four keys; one host has a native gap |
| 10 | Results | 1 | 2 | Almost entirely profile |

Entry kinds, colour, memory and jobs follow with no native cells. Only permissions (21 of 22) and runtime
placement (15 of 22) are mostly shared. Ranks 5 and 6 tie.

**Evidence for the five verified columns** (one or two seams per cell; all paths are relative to the repository
named in the header cell; "none found" means my targeted search found no seam, not that none exists).

| Area | `plugins-effectcraft/` | `plugins-filmcraft/` | `plugins-photocraft/` | `plugins-soundcraft/` | `wordcraft/` |
|---|---|---|---|---|---|
| 1 Entry kinds | crates/project/src/props.rs:192 (effect string) · crates/effects/src/lib.rs:679 | crates/project/src/effect.rs:130 · crates/project/src/effect.rs:23 | crates/doc/src/lib.rs:702 (command string) | crates/dsp/src/lib.rs:195 · crates/mix/src/instances.rs:114 | crates/layout/src/para/proof.rs:21 · crates/doc/src/control.rs:224 |
| 2 Reads | crates/render/src/fx_host.rs:170 · crates/effects/src/plugin.rs:665 | crates/render/src/vfx.rs:122 | crates/doc/src/lib.rs:882 · crates/compose/src/content.rs:286 | crates/dsp/src/lib.rs:208 | crates/layout/src/para/proof.rs:104 · crates/doc/src/position.rs:60 |
| 3 Results | crates/effects/src/lib.rs:285 | crates/render/src/lib.rs:878 · crates/audio-dsp/src/lib.rs:123 | crates/raster/src/lib.rs:379 | crates/mix/src/lib.rs:436 | crates/engine/src/cmd.rs:181 · crates/doc/src/review.rs:36 |
| 4 Time | crates/project/src/layer.rs:715 · crates/render/src/eval.rs:144 | crates/project/src/track.rs:194 · crates/project/src/effect.rs:409 | crates/doc/src/video.rs:26 | crates/dsp/src/lib.rs:174 · crates/dsp/src/lib.rs:210 | crates/layout/src/lib.rs:351 (flow, no clock) |
| 5 Colour, sample | crates/project/src/settings.rs:98 · crates/project/src/settings.rs:209 | crates/project/src/sequence.rs:29 · crates/color/src/spaces.rs:323 | crates/color/src/lib.rs:68 · crates/doc/src/lib.rs:1057 | crates/dsp/src/lib.rs:197 | crates/render/src/media.rs:153 (pictures only) |
| 6 Identity | crates/project/src/props.rs:60 · crates/project/src/props.rs:258 (UIDs exist) | crates/project/src/track.rs:64 · crates/project/src/effect.rs:130 (no id) | crates/doc/src/lib.rs:758 · crates/doc/src/lib.rs:624 (filter has no id) | crates/mix/src/instances.rs:5 (slot index) | crates/doc/src/position.rs:15 (index path) · crates/doc/src/para.rs:43 |
| 7 Undo | crates/engine/src/history.rs:27 · crates/engine/src/session/edit.rs:164 | crates/engine/src/lib.rs:400 · crates/engine/src/lib.rs:1542 | crates/engine-core/src/session/history.rs:6 | crates/engine/src/lib.rs:533 | crates/engine/src/session/history.rs:9 · crates/engine/src/doc_state.rs:291 |
| 8 Save, recovery | crates/engine/src/cmd/file.rs:107 · crates/engine/src/settings/autosave.rs:192 | crates/engine/src/commands.rs:5821 · crates/format/src/project_folder/checkpoint.rs:121 | crates/format/src/store.rs:1140 | crates/engine/src/io/session.rs:15 · crates/engine/src/autosave.rs:350 · Cargo.toml:79 | crates/engine/src/io_ext.rs:85 · crates/docx/src/model_bridge.rs:470 · crates/engine/src/recovery.rs:64 |
| 9 Consumers | crates/ui-egui/src/frames.rs:2152 · crates/expr/src/sample.rs:65 | crates/export/src/pipeline.rs:288 · crates/render/src/mixer.rs:673 | crates/compose/src/content.rs:286 | crates/mix/src/strip.rs:445 · crates/mix/src/strip.rs:310 · crates/mix/src/offline.rs:13 | crates/render/src/media.rs:153 · crates/pdf/src/picture.rs:248 · crates/engine/src/print.rs:204 |
| 10 UI, tools | crates/ui-egui/src/state.rs:11 | crates/ui-egui/src/state.rs:9 | crates/engine-core/src/session/execute.rs:14 | crates/engine/src/lib.rs:628 | Chapter (pane host); not verified |
| 11 Jobs | crates/engine/src/render_queue.rs:756 | crates/project/src/lib.rs:114 | crates/engine-core/src/jobs.rs:260 · crates/engine-core/src/jobs.rs:2401 | crates/engine/src/cmd/file.rs:397 | crates/engine/src/recovery.rs:64 (only worker lane seen) |
| 12 Permissions | crates/engine/src/session/dispatch.rs:10 | crates/engine/src/lib.rs:1098 | crates/engine-core/src/cmd/plugin_cmds.rs:181 | crates/mix/src/instances.rs:9 (native hosts) | crates/engine/src/session/run.rs:82 · crates/engine/src/session/run.rs:148 |
| 13 Runtime | crates/plugin/src/wasm.rs:1 (wasmi, in process) | packaging/macos/entitlements.plist:10 | crates/plugins/src/runtime.rs:1 (wasmi) | crates/playback/src/callback.rs:62 | none found |
| 14 Memory | crates/effects/src/lib.rs:285 (whole image) | crates/render/src/lib.rs:878 (whole image) | crates/raster/src/lib.rs:379 | crates/mix/src/instances.rs:70 (prepare) | crates/engine/src/session/history.rs:9 |
| 15 Receipts | none found | none found | none found | none found | none found |

Three observations the matrix rests on. (a) FC `EffectInstance` has `effect`, `enabled`, `params` and no
identifier; PC `SmartFilter` likewise; SC inserts are addressed by slot index; WC positions are index paths. Only
EC has UIDs on the owner. (b) EC and PC already ship in-process `wasmi` loaders; they are legacy, not credit.
(c) SC hosts third-party native plugin formats (`plugins-soundcraft/crates/mix/src/instances.rs:9`); that is a
separate trust system and is never Craft plugin capability.

## 3. Offer and version negotiation

**Types (Proposed).** They extend `kinds.md` §1.5; nothing in that binder is removed.

```text
CoreVersion { major: V, minor: u32 }                  // wire, frames, life cycle, gate
Requirement { kind: KindRef, core_min: CoreVersion, wire_min: (u16, u16),
              ports: Map<PortId, PortReq>,
              needs: Vec<Feature>,                    // absent => refuse
              uses:  Vec<(Feature, DegradeNote)>,     // absent => off, with the author's stated effect
              limits: Map<LimitName, u64>, permissions: Vec<Family> }
PortReq     { role: In | Out | InOut | Aux, shapes: Vec<Shape>,   // author's order of preference
              stages: Set<StageName>, edges: Set<EdgeName>, schedule: Pull | Stream | Either }
Feature     { id: ExtensionId, major: V, min_minor: u32, affects_result: bool }
Offer       { app, build, target, core: CoreVersion, wire, profiles: Vec<ProfileRef>,
              slots: Vec<SlotOffer>, families, sinks, limits }          // one file per build target
SlotOffer   { slot: SlotId, constraint: ConstraintRef, kind: KindRef, schedule: Pull | Stream,
              ports: Map<PortId, PortOffer>, features: Map<ExtensionId, (V, u32)>,
              carrier_floor: V, on_final: Stop | BakeOffered, fallback: MarkedSource | None }
PortOffer   { shapes: Vec<Shape>, stages, edges, convert: Vec<Conversion> }
Conversion  { from: ProfileRef, to: ProfileRef, class: Exact | RoundTripExact, when: DocPredicate }
BoundShape  { chosen: Map<PortId, (Shape, Conversion?)>, features_on: Set<ExtensionId> }  // saved
Verdict     = Bound(BoundShape, off: Vec<(ExtensionId, DegradeNote)>) | Refused(Vec<Reason>)
```

**Match rule (pure function of manifest and offer; never runs guest code).**

1. Core major equal and `core_min.minor` ≤ host minor; `wire_min` ≤ host wire. Else `Refused(Core)`.
2. Kind major equal, slot minor ≥ entry minor (existing step 1).
3. For each required port, take the first Shape in the author's order that the slot port offers, with equal
   major and slot minor ≥ required minor on all three axes. A host conversion applies only if it is listed in
   `convert` with class `Exact` or `RoundTripExact`. No listed Shape matches: `Refused(Shape(port))`.
4. Every `needs` feature offered at the same major and sufficient minor, else `Refused(Feature(name))`.
5. Each `uses` feature is on if offered, otherwise off and reported with the author's degrade note.
6. Schedule, limits, permissions and compute paths as today's steps 3 to 6.

**Partial offers.** Matching is per entry and per slot, so a package can bind one entry and refuse another, and
one entry can bind in a host's clip slot and be refused in its transition slot. That is the only kind of
"partial". **Degrade against refuse:** anything that changes the result for the same authored values is a
`needs` feature or a chosen Shape and is saved in `BoundShape`; only loss of convenience (on-canvas handles,
extra outputs, faster preview) may be a `uses`. A `uses` feature with `affects_result` is legal only because
`features_on` is saved, so a host with a different offer shows *needs review* instead of a different picture.
The host never invents a degrade the author did not declare.

**Listing.** One package digest. Each host's Plugins window lists every entry with the slot label from that
host's offer and the verdict in plain words: "Grain · Layer effect" (EC), "Grain · Clip effect" (FC), "Grain ·
Smart filter, RGB documents" (PC), "Grain · not hosted here: needs pictures" (SC). An entry no slot binds still
installs and is listed, off, with its reasons. No package names an app: today's kit manifest does
(`plugins-craft-extensions/crates/ext-core/src/manifest.rs:90`, `compat` keyed by app id) and that field must not
survive into the pin.

**Independent versions.** Core, each profile, each kind and each extension carry their own major and minor. A
core minor cannot change a profile's meaning. A new profile is a registry append and raises the wire minor only
for packages that reference it, since `wire_min` is computed over a package's own transitive declarations
(D19 §6 rule 3). The pin stores majors; exact minors are recovered from the verified package.

| Case | Result |
|---|---|
| Older host, package with higher core major | Install refused with the required core named. Saved frames stay inert and byte-exact |
| Older host, same core major, package `wire_min` above host wire | Package refused; the manifest cannot be validated. No guest call |
| Older host, entry requires an unknown profile | That entry `Refused(Shape)`; other entries bind |
| Older host, unknown profile only in a later alternative Shape or a `uses` | Ignored; binds on the known alternative |
| Newer host, older package | Binds while the host still offers that profile major. Two majors may be offered side by side. When a major is dropped the placement is preserved, inert |

**What is saved so a different offer opens it correctly.** In the core frame, beside the pin: the kind, the
constraint reference, `BoundShape` (chosen Shape and conversion per port, result-affecting features on) and the
core major. On open the host recomputes the match against its own offer. Equal `BoundShape` available: live.
Otherwise the frame is preserved byte-exact and shown as "needs <profile or feature>, not offered here". A host
never re-binds to another Shape on its own; a rebind is an explicit, reviewed change and one undo step, like a
D19 upgrade. Paste is the same match run against the destination slot.

**Worked match, five hosts.** Entries: Grain and Tilt EQ from section 4; *Frame Echo*, a `raster.effect` that
needs `temporal@1`; *House Style*, a `text.checker` on `text@1 × key.flow@1` that uses `review@1`.

| Entry | EC layer stack | FC clip and track slots | PC smart filters | SC inserts | WC |
|---|---|---|---|---|---|
| Grain | Bound: raster × timeline × scene-rgba; `anim@1` on | Bound: same Shape; `anim@1` on | Bound on RGB documents: raster × still × scene-rgba via `doc-colour→scene-rgba` (RoundTripExact); `anim@1` off, "static parameters". CMYK, Lab, indexed: Refused(Shape) | Refused(Shape): no raster port | Refused today. Bound only if a picture slot is added (raster × still, conversion from 8-bit sRGB) |
| Tilt EQ | Bound in the audio effect slot: audio × stream × pcm | Bound in the clip slot. Track and master inserts stay closed (D19 H2) | Refused(Shape): no audio port | Bound: audio × stream × pcm, Stream schedule | Refused(Shape) |
| Frame Echo | Bound; `temporal@1` offered | Bound; `temporal@1` offered with FC limits | Refused(Feature `temporal@1`): "PhotoCraft filters have no other frames" | Refused(Shape) | Refused(Shape) |
| House Style | Bound if EC adds a text-layer slot (Chapter); `review@1` off | Bound on captions if offered (Chapter); `review@1` off | Refused(Kind): PC lists no `text.checker` | Refused(Kind) | Bound: text × flow; `review@1` on |

Read across: one package, four verdict shapes, no host-specific build. Read down: each host's column is its
offer file, and a Refused cell costs the host nothing.

## 4. Two plugins written once

Author notation follows the SDK chapters loosely; attribute names were not checked against `sdk.md` and are
Proposed. Neither source names a host.

### 4.1 Grain: `raster.effect`, same bytes in EC, FC, PC and one very different host

```rust
use craft_plugin::prelude::*;

#[derive(Params)]
struct P {
    #[param(range = 0.0..=1.0, default = 0.25)] amount: f32,
    #[param(unit = "doc-px", range = 0.25..=8.0, default = 1.0)] size: f32,
    #[param(default = 0)] seed: u32,
}

#[entry(id = "grain", role = effect)]
#[port(src: In, out: Out, stage = BeforePlacement, edge = Transparent, reach = 0,
       shape = [raster@1 * (key.timeline@1 | key.still@1) * signal.scene-rgba@1])]
#[uses(anim@1, degrade = "static parameters")]
fn grain(cx: &Cx, p: &P, src: Tile<Rgba32f>, out: &mut Tile<Rgba32f>) {
    let frame = cx.key().ordinal().unwrap_or(0);        // None under key.still
    for (x, y, px) in src.iter() {
        let (u, v) = cx.to_document(x, y);              // independent of tile origin and of scale
        let n = hash3((u / p.size).floor(), (v / p.size).floor(), frame ^ p.seed) - 0.5;
        out.put(x, y, px.add_rgb(n * p.amount * px.luma().sqrt() * px.a));   // premultiplied
    }
}
```

| Host | Offer for this slot | Binding | The artist sees | First step that fails today |
|---|---|---|---|---|
| EC | `layer.effects`: raster × timeline × scene-rgba, Pull, `anim@1`, `temporal@1` | `src` = layer input, key = layer time (`plugins-effectcraft/crates/project/src/layer.rs:715`) | Grain in the effect list, keyable, a state badge on the layer | **Install.** The only loader is the legacy one (`plugins-effectcraft/crates/plugin/src/wasm.rs:1`). With a new kit: **save**. The effect group stores a native effect string (`plugins-effectcraft/crates/project/src/props.rs:192`) and has no plugin variant |
| FC | `clip.effects`: same Shape, Pull | key = clip effect clock; proxies stay source scope | Grain in Effect Controls; the export stops and names it if the package is missing | **Capture.** `EffectInstance` has no id (`plugins-filmcraft/crates/project/src/effect.rs:130`), so a ticket cannot name the occurrence; then the direct GPU byte route (`plugins-filmcraft/crates/export/src/pipeline.rs:288`) |
| PC | `smart.filters`: raster × still × doc-colour, conversion to scene-rgba on RGB | static parameters; `frame` = 0 | Filter ▸ Grain as a smart filter; unavailable with a reason on a CMYK document | **Declare.** A smart filter is a command string with JSON (`plugins-photocraft/crates/doc/src/lib.rs:702`); then **consume**: the canvas reads the cached surface (`plugins-photocraft/crates/doc/src/lib.rs:882`) |
| VC (very different: resolution-free paths) | `appearance.effects`, raster segment: raster × still × doc-colour at document `raster_effects_ppi` | the object is rasterised at the document's effect resolution, then Grain, then composited | Effect ▸ Grain on any object; the same grain on screen, in PDF and in SVG | **Declare.** A live effect is a closed native id (`plugins-vectorcraft/crates/doc/src/appearance/layers.rs:7`) resolved by a native table (`plugins-vectorcraft/crates/effects/src/raster.rs:396`); then two routes ask for different resolutions (`plugins-vectorcraft/crates/render/src/fx/renderer.rs:499`, `plugins-vectorcraft/crates/svg/src/export/paint.rs:801`) |
| WC (stretch, not in the earlier chapter) | would be `picture.effects`: raster × still, 8-bit sRGB | saved as a baked picture plus an inert frame | Picture Format ▸ Grain | **Bind.** No slot exists: a picture has one native correction struct (`wordcraft/crates/doc/src/para/inline_object.rs:24`) applied separately on screen and in PDF (`wordcraft/crates/render/src/media.rs:153`, `wordcraft/crates/pdf/src/picture.rs:248`) |

What must be equal across the four: for the same document-space rectangle, scale and signal, the same pixels.
What may differ, by declaration: animation (off in PC, VC), and amplitude under a different signal, which is why
the Shape is saved and a cross-host paste re-runs the match.

### 4.2 Tilt EQ: `audio.effect`, same bytes in FilmCraft and SoundCraft

```rust
#[derive(Params)]
struct T {
    #[param(unit = "dB", range = -6.0..=6.0, default = 0.0, smooth)] tilt: f32,
    #[param(unit = "Hz", range = 200.0..=4000.0, default = 650.0)] pivot: f32,
}
#[derive(StreamState, Default)]
struct S { z: [[f32; 2]; 8] }                           // host-owned; reset at each stream epoch

#[entry(id = "tilt-eq", role = effect)]
#[port(io: InOut, shape = [audio@1 * key.stream@1 * signal.pcm@1], channels = 1..=8)]
#[stream(latency = 0, tail = "50 ms", preroll = "50 ms")]
fn tilt(cx: &Cx, t: &T, st: &mut S, io: &mut Block<f32>) {
    let c = shelf_pair(t.tilt, t.pivot, cx.rate());      // rate comes from the slot, never assumed
    for (ch, buf) in io.channels_mut().enumerate() {
        for s in buf.iter_mut() { *s = c.tick(&mut st.z[ch], *s); }
    }
}
```

| Host | Offer | Binding | The artist sees | First step that fails today |
|---|---|---|---|---|
| FC | `clip.audio.effects`: audio × stream × pcm; blocks pulled for preview and export; latency compensated only where `run_inserts` does it | native seam: an effect built per clip at a sample rate (`plugins-filmcraft/crates/render/src/audio_fx.rs:276`), in-place planar blocks (`plugins-filmcraft/crates/audio-dsp/src/lib.rs:123`) | Audio Effects ▸ Tilt EQ on a clip, with the same badges as a video effect | **Declare.** D13a's `Need` has `region` and `planes` and no sample span, and D04 publishes once per request. Natively, effects come from a static table of constructors (`plugins-filmcraft/crates/audio-dsp/src/effects.rs:60`) |
| SC | `track.inserts`: audio × stream × pcm, Stream schedule, latency reported to compensation, offline flag | prepared off the audio thread (`plugins-soundcraft/crates/mix/src/instances.rs:70`), processed in the strip (`plugins-soundcraft/crates/mix/src/strip.rs:445`), bounced offline (`plugins-soundcraft/crates/mix/src/offline.rs:13`) | An insert on the strip with generated controls; identical bounce and playback | **Admit and run.** D04 §4's runner has no deadline rule and no per-block recheck that avoids the gate. Natively, built-ins come from a static constructor (`plugins-soundcraft/crates/dsp/src/lib.rs:359`) and inserts are identified by index (`plugins-soundcraft/crates/mix/src/instances.rs:5`) |

The native traits already agree on the profile: in-place planar `f32`, a prepare call with rate and channels,
latency in samples (`plugins-soundcraft/crates/dsp/src/lib.rs:197`, `:208`, `:210`;
`plugins-filmcraft/crates/audio-dsp/src/lib.rs:123`). SC adds tail, transport and an offline flag. That overlap
is the evidence that `audio@1 × key.stream@1` is a profile and not adapter work.

## 5. Combined-feature failures

Each case: two features that work alone, the sequence, the wrong result, and the rule that prevents it.

1. **Time remap with per-sample state.** Tilt EQ on an FC clip; reverse the clip or scrub backwards. Filter
   memory from block *n* is applied to block *n−1*; scrub and export differ. **Rule:** stream state belongs to
   (occurrence, stream epoch). Any discontinuity in the source-to-stream map opens a new epoch: the host resets
   and feeds the declared preroll before the first published block. An entry with stream state cannot bind a
   `key.timeline` port unless the slot offers `replay@1`.
2. **Editable vectors with a raster effect mid-stack.** VC appearance: Offset Path, Grain, Roughen. The later
   path effect receives pixels, or is dropped, and screen and SVG differ in resolution
   (`plugins-vectorcraft/crates/doc/src/lib.rs:263`). **Rule:** a medium change inside a stack is explicit. The
   constraint lists legal transitions (`path→raster` once, never back); the binder refuses a path entry after a
   raster one; the raster segment's document scale is in the evaluation identity on every route.
3. **Tracked changes with plugin edits.** WC with tracking forced by protection
   (`wordcraft/crates/engine/src/session/run.rs:151`). A checker fix applied as a plain replace bypasses review,
   and a second pending finding now points at shifted offsets. **Rule:** a proposal is host operations executed
   through the host's own command entry (`wordcraft/crates/engine/src/session/run.rs:82`), so protection and
   tracking apply unchanged; findings carry anchors and a base revision and are dropped when either moved.
4. **Linked footage between editors with different offers.** A PC document with a live plugin filter is
   placed in FC, whose build cannot bind it. FC reads the saved composite, made while the filter was stale.
   **Rule:** a consuming host never evaluates another document's placement it cannot bind, and uses a saved
   rendition for final output only if the rendition's input digest and quality verify (A6-O1 stays open).
5. **A shared derived record read by a host without that record type.** A project with a `craft.transcript@1`
   record opens in a build without the schema; the reader reports missing, offers re-analysis and the save
   prunes the unknown table. **Rule:** the record table is a core frame. Unknown types are preserved byte-exact
   and report `Unsupported(schema)`, never `Missing`; pruning needs a known type; readers list schemas in `needs`.
6. **Colour-managed raster inside a non-managed host.** Grain authored on scene-linear float runs on a WC
   picture, corrected natively on encoded 8-bit values (`wordcraft/crates/doc/src/picfx.rs:1`), or in EC with
   no working space (`plugins-effectcraft/crates/project/src/settings.rs:209`). Same values, visibly different
   grain. **Rule:** the signal is part of the saved Shape. A host with no managed pipeline offers `doc-colour`
   with its transfer marked *assumed*; conversion applies only if listed; the receipt records the assumption.
7. **Proxy scale with spatial parameters.** A radius authored in pixels, previewed at half scale, exported at
   full. The effect is half as wide on export. **Rule:** `raster@1` defines spatial values in document units
   and gives the scale in the demand; scale is in the identity; a proxy never satisfies an original request.
8. **Snapshot undo with a record installed outside undo.** WC and SC undo by swapping the whole document
   (`wordcraft/crates/engine/src/session/history.rs:9`, `plugins-soundcraft/crates/engine/src/lib.rs:533`). A
   record stored inside the root rewinds with it; stored outside, it survives and may no longer match.
   **Rule:** records are selected by stamp, never by history position; a snapshot-undo host keeps the record
   table outside the snapshot root and revalidates stamps after every undo and redo.
9. **Text reflow with a plugin element's fallback size.** A field made by a plugin opens on a host without it;
   layout uses a recomputed size, pagination shifts, and page references change with no edit recorded.
   **Rule:** the measured fallback is saved result data, changed only by a change request. Layout
   (`wordcraft/crates/layout/src/lib.rs:351`) is a consumer with disposition *frozen* and never calls a guest.
10. **Stream latency with picture sync.** A look-ahead effect with 512 samples of latency binds an FC clip
    slot that does not compensate; sound trails picture by 10.67 ms at 48 kHz (512 / 48,000, arithmetic).
    **Rule:** a Stream slot declares `latency: Compensated | MaxZero`; the binder refuses a non-zero entry in a
    `MaxZero` slot; conformance uses an impulse.
11. **Per-document narrowing with paste.** Grain copied from an RGB PC document into a CMYK one, or from an
    animated EC layer into PC. The lane collapses to one value or the signal changes silently. **Rule:** paste
    re-runs the match with the saved `BoundShape`; a mismatch is a refused live paste with accepted pixels
    offered as a separate choice (D19 §5, restated for every profile).
12. **Real-time audio with revocation.** The package is disabled during playback. A publish-time recheck needs
    a gate call on the audio thread (a dropout) or is skipped (output after revocation). **Rule:** under the
    Stream schedule the recheck is one atomic generation compare per block; on mismatch the block passes dry,
    the declared tail policy applies, and the placement shows *off*. No lock or allocation on that thread.

## 6. A worked fourth host: WordCraft

**Why this one.** No pixels as the primary medium, no clock, no effect stack, no Processor level (Chapter:
L0, L2, L3), positions that are index paths, and a durable file that is usually someone else's format. Each
raster-shaped assumption in D04 r2, D13a, D19 and D22 meets its opposite here. WordCraft's origin is the
upstream repository; under the workspace rules nothing below is pushed there, and the sequence assumes a fork.

**Seams (Observed).**

| Seam | Where |
|---|---|
| Where a placement could bind | Inline object anchors (`wordcraft/crates/doc/src/para/inline_object.rs:8`); content controls with an optional id and a program tag (`wordcraft/crates/doc/src/control.rs:224`, `:229`); range fields (`wordcraft/crates/doc/src/fields.rs:18`); proofing runs per paragraph (`wordcraft/crates/layout/src/para/proof.rs:21`) |
| Where results are consumed | Tracked or plain edits (`wordcraft/crates/engine/src/cmd.rs:181`); layout (`wordcraft/crates/layout/src/lib.rs:351`); PDF, print and PNG (`wordcraft/crates/engine/src/print.rs:204`, `wordcraft/crates/engine/src/io_ext.rs:169`) |
| How documents are saved | By extension (`wordcraft/crates/engine/src/io.rs:555`): the app's own JSON (`:563`), Word packages (`wordcraft/crates/engine/src/io_ext.rs:85`), others. Unknown parts pass through (`wordcraft/crates/doc/src/lib.rs:133`); unknown markup survives only while its paragraph is unedited (`wordcraft/crates/doc/src/kept.rs:1`). One native precedent stores app state in a custom XML part (`wordcraft/crates/docx/src/model_bridge.rs:470`). Replacement is atomic (`wordcraft/crates/engine/src/io/safe_save.rs:17`) |
| How they are recovered | A worker keeps a copy per open document (`wordcraft/crates/engine/src/recovery.rs:64`, `:158`) |
| How undo is taken | One whole-document snapshot per step, at most 500 (`wordcraft/crates/engine/src/session/history.rs:9`, `wordcraft/crates/engine/src/doc_state.rs:291`) |
| How flow is defined | A position is story, index path and byte offset (`wordcraft/crates/doc/src/position.rs:60`, `:15`); runs are byte lengths (`wordcraft/crates/doc/src/para/run.rs:33`); a paragraph has no saved id, only a cache counter (`wordcraft/crates/doc/src/para.rs:43`) |
| How automation runs | One entry for UI, CLI and MCP (`wordcraft/crates/engine/src/session/run.rs:82`, `wordcraft/crates/mcp/src/lib.rs:86`), with protection checked before a mutating command (`wordcraft/crates/engine/src/session/run.rs:148`) |

**Ordered patch sequence.** N = native change, A = adapter. Each step names the check that fails without it.
Paths in this table are relative to `wordcraft/`.

| # | Kind | Change and files | Failing check that the step must turn green |
|---|---|---|---|
| W0 | N | Durable anchors: a paired inline marker carrying a frame id, beside the bookmark pair (`crates/doc/src/para/inline_object.rs:136`), plus an allocator high-water mark on `Document` | Insert a paragraph above a placement, split and merge its paragraph, move it, undo: the frame id still addresses the same text. A position-based anchor fails on the first insert |
| W1 | N | Carrier: a frame table on `Document`; written to the JSON form and to one custom XML part on the model of `crates/docx/src/model_bridge.rs:470`; anchors encoded as content controls tagged with the frame id (`crates/doc/src/control.rs:229`) so other word processors keep them | Save as a Word package, edit the anchored paragraph in a build without the change, save, reopen: the frame is attached, or shown *detached*. It never binds by position. Export to text, RTF or HTML names the loss first |
| W2 | N | Gate before repair; recovery copies carry the table (`crates/engine/src/recovery.rs:64`) | Crash with an unsaved frame, restore, and compare the frame bytes; an older recovery reader refuses the copy |
| W3 | A | L0: Plugins window in the pane host, install from file, entries off | Open a document with frames and no package: zero guest calls, a badge per frame |
| W4 | A | Text projection: paragraphs to logical ranges with language and review flags (`crates/layout/src/para/proof.rs:21`, `:104`); byte offsets mapped to profile units both ways | Combining marks, a non-BMP character, a tracked deletion: the returned range selects the same clusters, and deleted text is never offered as live |
| W5 | A | Proposals as host operations through `Session::run`, one `checkpoint` per accepted proposal (`crates/engine/src/session/history.rs:9`) | Accept one correction under forced tracking and undo it: the document, its revision list included, equals the original; under read-only protection, zero edits and a named refusal |
| W6 | A | Provider driver for `text.checker`: demand by changed paragraph, replies keyed to anchor and paragraph fingerprint | Type while a check is pending: the stale reply is discarded. The clipped selection of "the theater" offers no deletion |
| W7 | N | Layout treats plugin elements as frozen measured content | Remove the package and reflow: same page count and line breaks |
| W8 | A | Export routes: findings never leave the session; elements export their saved fallback; a receipt per write | PDF, print and PNG of a document with a missing element show the fallback and record it |
| W9 | N, later | One picture pipeline in place of the two call sites (`crates/render/src/media.rs:153`, `crates/pdf/src/picture.rs:248`), then a `picture.effects` slot | Screen and PDF pixels of one corrected picture are equal before any plugin binds |

**Native changes, in one line each.** Durable anchors and their allocator. A frame table in two container
grammars. Recovery membership. Frozen measured elements in layout. Later, one picture pipeline. Pane-host mounts.

**Size (estimate, not a count).** The adapter chapter's hypothesis is 170 lines at L0, 1,540 at L2 and 1,770 at
L3. With the text projection sized by this section (offset mapping about 250, anchors 200, proposals 300,
provider driver 150, sinks and receipts 150, window and mounts 250, slots and offer 200) the adapter is about
1,500, inside the 2,500 budget. Native changes add an estimated 600 to 900 lines across `crates/doc`,
`crates/docx`, `crates/formats`, `crates/layout` and `crates/engine`, outside the adapter count.

**What the core must not absorb from WordCraft.**

| Not in the core | Reason | Where it lives instead |
|---|---|---|
| Word package and OpenDocument part names, relationship types, content-control and bookmark encodings | A third-party grammar that moves with another vendor's compatibility | WordCraft's carrier mapping; the core frame stays opaque bytes |
| Story, index path and byte offset positions | Internal and unstable under every edit | The adapter projection; the core sees an opaque anchor id, the profile sees logical ranges |
| The tracked-change model: kinds, moves, author, date, accept and reject | Review is a host feature and differs in DesignCraft and MailCraft | The host's command path; `text@1` exposes a per-range review flag, and `review@1` is an extension |
| Lines, pages and glyph positions | Depend on fonts and the layout engine; would make every evaluation digest font-dependent | A read-only, non-identity extension `layout-facts@1`, computed by the host |
| Styles, numbering, sections, themes, comments, notes, bibliography | Document meaning | Document API families and kinds such as `cite.source` |
| Protection, restricted editing, passwords | Host policy enforced where commands run | The host command path; the core rule is only "a proposal passes the host's own authority" |
| Snapshot undo, typing joins, input-method joins | One host's undo mechanics | The host; the core rule is "one proposal, one transaction, one undo step" |
| Kept-markup fingerprints as a way to preserve unknown content | A mechanism, and one that fails on an edited paragraph | The host; the core states the outcome and conformance tests it |
| Language packs and proofing options | Shared library data | Asset kinds; `text@1` carries a language tag only |

## 7. What is raster-editor-shaped today: amendments before the freeze

Ranked by the cost of changing it after the first durable write (1 = most expensive). Items 1 to 7 are saved
bytes; 8 is registry names that offers publish; 9 is ABI; 10 to 12 are contract text and fixtures.

| # | Where | Replace this | With that |
|---:|---|---|---|
| 1 | D19 §2 `PlacementV1.semantic_profile: ProfileVersion`; "One common raster contract, proposed `raster.node@1`" | One identifier that fixes layout, time basis and edge rules together, under a raster contract called common | `shape: BoundShape` (medium, key and signal per port, conversion, features on). `raster.node@1` becomes the profile `raster@1`. The four-field frame and the pin stay as they are |
| 2 | D22 §4.1 `KeyClock = Source \| Placement \| Still`; `KeyRange { start, end: RationalTime }`; `StaleReason` with `Relinked`, `Retimed` | A record keyed only in rational time on a footage clock | `key: KeySpace = Still \| Time(ClockRef) \| Stream(ClockRef) \| Flow(StoryRef)`; `KeyRange { space, start, end: KeyPoint }`; reasons `InputChanged`, `MapChanged`, `RangeChanged`, `InputsEdited`, `ProducerChanged` with a profile sub-reason |
| 3 | D19 §2 and D22 `SourceStampInput { rendition, source_range, time_map }` | A stamp that assumes a decoded rendition and a time map | `InputStamp { content: Hash, extent: KeyRange, map: Hash? }`; each profile defines `content` (rendition digest, story content digest, path-set digest) |
| 4 | D19 §2 `Binding = StackInput \| From \| To \| Progress \| Direction \| Ref \| Lane` | Transition and stack words in the carrier grammar ("unknown binding grammar needs a new native envelope") | Grammar holds `Ref` and `Lane` only. `from`, `to`, `progress`, `direction` and `stack_input` are port names of versioned constraints, as the A6 draft already proposes. A crossfade and a slide transition then reuse `from_to@1` |
| 5 | D19 §2 `Fallback { rendition: SavedRendition?, measured: MeasuredFallback? }` | Two hard-coded fallback kinds, one raster and one text | `fallback: Map<Shape, SavedResult>`, the result typed by its profile (rendition, bounced audio reference, outlined path, text with measure) |
| 6 | D19 §2 `Animation { clock, keys: Vec<StoredKey> }` with spatial tangents in the payload | A cross-host video key model inside every placement | Authored values in native lanes (already adopted in the A6 draft). Where a payload must hold keyed values, `KeyPoint` is typed by the key profile |
| 7 | D19 §2 `Slot.constraint: ProfileVersion` | The word *profile* for a host-owned slot rule | `constraint: ConstraintRef`; the field keeps its meaning and loses the name collision |
| 8 | D04 §3 limits `device.texels`, tiles, UHD planes as the admission model | Admission defined by picture arithmetic | A core ledger over resource classes (host bytes, device bytes, device work, guest memory, deadline). The UHD tables move unchanged to the `raster@1` annex. `key.stream@1` adds the deadline class |
| 9 | D13a `Need { port, sample, stage, edge, region, planes }`, `Sample`, `Stage`, `Support::{Still, Exact(Picture), Bracket, Mix}`, `Clocks`, `TemporalHost` | A read type that can only ask for pictures at times | `Need<P> { port, at: P::KeyAddr, stage, edge, extent: P::Extent, parts: P::Parts }` and `ResolverHost<P>`. D13a's text becomes the definition of `key.timeline@1` over `raster@1`, five bases included; `Picture` generalises to a decoded-unit identity |
| 10 | D04 §1 "A render request asks a pure node for pixels or samples"; "publish once"; ticket demand "(region, scale, quality, layout)" | One schedule and one result type | An *evaluation request* returns a result in the port's Shape for a profile-typed demand, on schedule `Pull` (publish once) or `Stream` (one prepared lease, one publish per block, recheck by generation compare). Findings are an evaluation result with a consumer and no undo |
| 11 | D04 §2 "Every consumer of pixels, per editor" | A census with no audio rows, although FC and EC run audio effects natively (`plugins-filmcraft/crates/render/src/mixer.rs:673`, `plugins-effectcraft/crates/render/src/audio.rs:85`) | "Every consumer of a result", with a medium column; add the FC mix, insert and export-audio rows and the EC audio row before any audio slot opens |
| 12 | D13a "705,600,000 ticks/s" projection and exact rational seconds, stated as contract | A timeline unit in the common text | Part of `key.timeline@1`. `key.stream@1` uses an integer sample index at a declared rate |

Unchanged and already neutral: D04's seven states, the four recheck points, placement states per occurrence,
generation and route; D19's identity rule, digest domain, upgrade rule and commit protocol; D22's owner, stamp
and validity model. The A6 votes (native lanes, optional plan, derived records, five bases) all survive: the
five bases become the address vocabulary of one key profile instead of the vocabulary of the core.

## 8. Conformance

A host offers a profile only by passing its suite on the shipping build and target. Each test names the cheapest
wrong adapter it rejects. All are designs; none has run.

| Suite | Test | Cheapest wrong adapter it rejects |
|---|---|---|
| Core | K1 Open, save, autosave and recover with frames present and the package absent: zero guest calls | One that asks an entry to describe itself at load |
| Core | K2 An unknown frame survives an unrelated edit, save and recovery byte for byte | One that serialises from a typed model and drops what it cannot type |
| Core | K3 Two identical placements with different private sentinels, reordered, duplicated, pasted, undone | One that joins records to owners by position or name |
| Core | K4 A failed proposal leaves the document byte-equal; an accepted one is exactly one undo step | One that checkpoints per operation |
| Core | K5 Edit between capture and publish: the reply is discarded | One that publishes by placement id alone |
| Core | K6 Revoke between run and publish: nothing is published on any sink | One that checks the grant only at start |
| Core | K7 Fixture package against the offer file gives the expected verdict table, with zero guest calls on refusal | A hand-written offer that claims more than the build registers |
| Core | K8 Corrupt one unit: every registered sink shows failure, none shows the input | One wired to the viewer only |
| Core | K9 Open under a narrower offer: frame inert with the reason; saved `BoundShape` unchanged | One that re-binds to the nearest Shape |
| `raster@1` | R1 Ask for a sub-rectangle of labelled pixels: equals the crop of the full result | One that ignores tile origin |
| `raster@1` | R2 Same document-space result at scale 1 and 0.5 within tolerance | One that passes pixel units as document units |
| `raster@1` | R3 Half-transparent red round trip under declared association | One that mislabels straight alpha as premultiplied |
| `raster@1` | R4 A reach-8 kernel across a tile edge | One that clamps at the tile instead of supplying the halo |
| `key.still@1` | S1 A read at another time is refused as unsupported | One that answers every read with the current image |
| `key.timeline@1` | T1 D13a's FC vector under reverse 2×: local offsets and source ordinals differ as specified | One that maps local frames to source frames |
| `key.timeline@1` | T2 One nested composition used twice with different overrides | A cache keyed without the occurrence path |
| `key.timeline@1` | T3 Held frame with an animated parameter | One clock for source and parameter |
| `signal.scene-rgba@1` | G1 A value of 2.0 survives; a tagged wide-gamut patch round-trips | One that clamps to 1.0 or ignores the tag |
| `signal.doc-colour@1` | G2 CMYK document: refused with the reason, not converted | One that converts silently to RGB |
| `key.stream@1` | U1 Same input in blocks of 64, 480 and 4,096 frames: equal output | One that resets state per block |
| `key.stream@1` | U2 Seek: reset and preroll before the first published block | One that carries state across a discontinuity |
| `key.stream@1` | U3 Impulse through a declared-latency entry lands on the compensated sample | A slot that reports no latency |
| `key.stream@1` | U4 Bounce includes the declared tail; offline equals real-time output | One that truncates at clip end or smooths parameters differently offline |
| `key.stream@1` | U5 Revoke during playback: dry within one block, no gate call or allocation on the audio thread | One that rechecks through the gate per block |
| `text@1` | X1 Combining marks, a non-BMP character, mixed line ends: the range selects the same clusters | One that leaks byte or UTF-16 offsets |
| `key.flow@1` | X2 Insert text above a pending finding: remapped by anchor or discarded | One that stores positions |
| `key.flow@1` | X3 Anchor survives split, merge, move, and a round trip through the foreign format | One that derives identity from the index path |
| `text@1` | X4 Proposal under tracking and under protection | One that writes the document model directly |

## 9. What cannot be common

| What | Cause class | Plainly | Owner decision needed |
|---|---|---|---|
| The native carrier and identity allocation | Host change | Twenty-two formats; five of five verified hosts need new saved fields. The core supplies the frame, never the envelope | None. It is per-host work, sequenced by the plan |
| One key for all hosts | SDK operation | Random-access time, causal streams, document order and no key are four different contracts. A single "time" in the core would be wrong for three of them | Accept four key profiles |
| Guest code on a real-time audio thread | Hardware, missing information | No measurement exists of a runner crossing or an interpreter under a callback deadline | Whether SoundCraft and LoopCraft may ship offline-only processing first |
| Hosts whose file is someone else's format (WC, PD, NC, MA) | External dependency, policy | Durable placements are limited by what the foreign format and its other readers preserve. MailCraft cannot change a synced payload at all | Whether a WordCraft file may carry a non-standard part; whether MailCraft is session-only |
| CMYK, spot and data channels in raster effects | SDK operation | No signal profile covers them; today the honest answer is refusal on those documents | Whether a print signal profile is in scope |
| Collaboration without the plugin on a peer | Host change, policy | FigCraft peers must merge host diffs and cannot run guest code for each other | Whether results are always materialised there |
| Third-party native audio plugins in SoundCraft | Policy, licensing | A different trust system that the gate does not cover | How the two appear side by side, and that neither is credited as the other |
| Device access (cutters, controllers, audio input) | Policy | The core refuses the devices family | Unchanged unless the owner reopens it |
| UI shells | Host change | Five hosts do not use the shared dock | None |
| WordCraft as a push target | Policy | Its origin is upstream and the workspace forbids pushing there | Whether a fork is created |
| Seventeen matrix columns | Missing information | Read from chapters, not from source at the pins; LoopCraft was never verified | Whether to fund the readings before those hosts are scheduled |
| SoundCraft's session format | Missing information | It lives in the shared library at the pinned revision (`plugins-soundcraft/Cargo.toml:79`), not read here | None yet |

## Exit test

Membership test per layer: section 1. Matrix: 22 columns, five verified with file and line, counts stated.
Negotiation: types, rule and a five-host table in section 3. Two plugins written once: Grain bound in EC, FC,
PC and VC with a WC stretch, Tilt EQ in FC and SC, each with its first failing step. Twelve combined failures.
WordCraft patch sequence W0 to W9 with nine must-not-absorb rows. Twelve ranked amendments. Open to the four
parallel probes: the matrix cells outside the five verified columns, and whether `key.stream@1` and
`key.flow@1` are the right two keys for sound and text.
