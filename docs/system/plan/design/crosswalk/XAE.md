# XAE · EffectCraft crosswalk

> **Integrator note (Fable, 15 December 2026).** Task XAE (Sol 6.2 Medium, Archbox), returned 08:02 UTC. Routes re-
> derived from D06 revision 2. Row table: [XAE.tsv](XAE.tsv), 200 rows. A "gap" here means the editor chapter names no
> route for the row today; task GAP1 is sorting gaps into missing interfaces, missing native features and policy.
> **Delivered, not accepted.** Findings are tracked in the [register](../LIMITS.md); dispatch is in the
> [queue](../QUEUE.md).

15 December 2026 · task XAE · EffectCraft pin 212e73e0a0af · Sol Medium, not reviewed; source reading only.
Dates, product names, pins, IDs, phase labels and source locations identify evidence. Quantities are labelled.

| Status | Ranked targets (count) | Cases (count) |
|---|---:|---:|
| routed | 5 | 7 |
| routed-native-change | 20 | 17 |
| gap | 62 | 67 |
| cannot | 8 | 8 |
| unknown | 5 | 1 |
| Total | 100 | 100 |

Every row has a proposed route or explicit gap, an owner and a deciding fixture. Both routed statuses are proposals.
Routed uses the proposed basic seam. Routed-native-change needs the planned native
stage, temporal or transaction boundary. Gap means missing host or contract scope. Cannot means policy refusal.
Unknown means missing behavior or measurement evidence. A route in a gap row names the nearest seam or refusal
path. A dash in blocker means D06/R06 has no matching ID. D28 supplies each case's hardest rung independently.
Ranked targets come first in rank order, followed by cases. Shared IDs recur across the blocks.
Target tests include documented advanced and edge dependencies where they affect the route. They test behavior
with original guests. Native code, a refusal, or the existing vendor binary supplies no positive capability credit.
Each experiment is a proposed test. Numeric language in fixtures describes a sample, ordinal or count.

### Primary blockers

Each gap, cannot or unknown row contributes its first capability once. The rest stay visible in the TSV.

| Primary capability | Targets (count) | Cases (count) | Total (count) |
|---|---:|---:|---:|
| Structured document edits | 9 | 10 | 19 |
| 3D camera and lights | 8 | 10 | 18 |
| Live vector paths | 11 | 7 | 18 |
| Expressions and live links | 6 | 6 | 12 |
| Text animators and live layout | 6 | 4 | 10 |
| Local model custody and execution | 3 | 6 | 9 |
| Tracking data | 5 | 3 | 8 |
| Network-only workflow | 2 | 4 | 6 |
| Guest automation or native script access | 3 | 3 | 6 |
| Temporal reads and budgets | 4 | 2 | 6 |

Across those same rows, capabilities can overlap. Mattes appear on 34 rows, particles on
9 and time remap on 15 (counts).

### Source spot checks

Confirmed identifies the pinned implementation at the cited location. The proposed guest path remains untested.

| D06 reference | Verdict and observation at the pin | Source |
|---|---|---|
| R1 | confirmed · thumbnail key entry | plugins-effectcraft/crates/engine/src/session/render.rs:162 |
| R3 | confirmed · snapshot stores image and capture fields | plugins-effectcraft/crates/engine/src/cmd/viewer_cmds.rs:169 |
| R5 | confirmed · viewer asks disk first | plugins-effectcraft/crates/ui-egui/src/frames.rs:2156 |
| R7 | confirmed · missing render answers transparent black | plugins-effectcraft/crates/expr/src/sample.rs:128 |
| R8 | confirmed · absent auto-trace frame gives empty contours | plugins-effectcraft/crates/engine/src/cmd/autotrace.rs:119 |
| R9 | confirmed · native tracking reads a rendered prefix | plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:196 |
| R11 | confirmed · post-action attaches proxy without comparing snapshots | plugins-effectcraft/crates/engine/src/render_queue.rs:953 |
| R12 | confirmed · direct planes checked by byte length at hand-off | plugins-effectcraft/crates/export/src/pipeline.rs:911 |
| R13 | confirmed · overflow skip checks existing names | plugins-effectcraft/crates/export/src/pipeline.rs:1040 |
| R14 | confirmed · solo extraction neutralizes blend and opacity | plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:71 |
| R15 | confirmed · native structural Lottie export | plugins-effectcraft/crates/engine/src/cmd/lottie.rs:15 |
| R16 | confirmed · template thumbnail makes default session | plugins-effectcraft/crates/engine/src/home/templates.rs:499 |
| R19 | confirmed · idle path calls persist_missing | plugins-effectcraft/crates/ui-egui/src/app/prefetch.rs:620 |
| R20 | confirmed · viewer carries disk keys | plugins-effectcraft/crates/ui-egui/src/frames.rs:1480 |
| R21 | confirmed · comp proxy can replace nested render | plugins-effectcraft/crates/render/src/pipeline.rs:1012 |
| R22 | confirmed · screenshot and frame are distinct commands | plugins-effectcraft/crates/ui-egui/src/control.rs:341 |
| R23 | confirmed · separate queue offload branch | plugins-effectcraft/crates/engine/src/render_queue.rs:751 |
| R24 | confirmed · session renderer attaches shared layer cache | plugins-effectcraft/crates/engine/src/session/render.rs:18 |
| R25 | confirmed · shared render cache allocated outside module loop | plugins-effectcraft/crates/engine/src/render_queue.rs:435 |
| R26 | confirmed · MCP renders and encodes PNG | plugins-effectcraft/crates/automation/src/backend.rs:338 |
| R27 | confirmed · work-area movie command outside queue | plugins-effectcraft/crates/engine/src/cmd/render_queue.rs:1009 |
| R28 | confirmed · saved analysis key incorporates authored prefix | plugins-effectcraft/crates/engine/src/analysis/frames_key.rs:110 |
| R29 | confirmed · native AEP loss refusal precedes write | plugins-effectcraft/crates/engine/src/cmd/aep.rs:127 |
| §4 legacy | confirmed · source/mask Boolean collapse and layer delta | plugins-effectcraft/crates/effects/src/plugin.rs:673 |
| §4 guest | confirmed · legacy Wasm rejects layer parameters | plugins-effectcraft/crates/plugin/src/wasm.rs:141 |
| §4 Anchor | wrong as public clock mapping · this internal helper takes layer time | plugins-effectcraft/crates/render/src/fx_host.rs:112 |
| §5 | confirmed · decoder can return a fallback picture without the selection outcome | plugins-effectcraft/crates/media/src/craft_source.rs:2060 |
| §12 scene omission | confirmed · native EffectHost has scene input | plugins-effectcraft/crates/render/src/fx_host.rs:166 |
| §10 refusal | confirmed · current unresolved IDs are dropped | plugins-effectcraft/crates/render/src/pipeline.rs:914 |

### D06, D28 and D17 cross-check

D17 supplies EffectCraft grades only for its named workflows. C means case and T means ranked target.
Count disagreements as scope, rung or route differences that change the test or prevent asserting coverage.

| Affected row | Difference |
|---|---|
| C/T AE001 | D28 program covers the builder. D17 EC6's editable placed pair is unavailable. D06 R14 conditions recomposition on certification or refusal, while U5 defers placed endpoints. |
| C AE003 | D28 reducer treats the transition as a recipe. Browser mounts under P7, but the keyed transition with two placed stacks hits U5. D17 is silent. |
| C/T AE004 | D28 program needs data-dependent reads, D17 EC4 has a partial raw anchor, and D06 U4 leaves the held picture's animated presentation matte ambiguous. The target also needs local ML custody. |
| C AE010 | D28 program calls for parameter-dependent reads. D17 EC1 is a partial peer cutout. D06 refuses the adjustment/backdrop reads required by the full private stack (U6). |
| C AE017 | D28 node treats the effect as custom maths. D17 EC5 needs timed live scene and audio. D06 offers no guest scene port or particle replay guarantee. |
| C AE039 | D28 recipe assumes shutter samples are available. D06's temporal seam has to resolve them at the authored clock. D17 is silent. |
| C AE049 | D28 program cites feedback. The stated seeded block corruption fits a stateless node given seed and time. Feedback variants have a separate replay gate. D17 is silent. |
| T AE077 | D28's case reducer and D17 EC3's staged expression agree with D06 P7 as proposals. The ranked target also runs user scripts, outside that route. |
| C AE081 | D28 reducer covers editing. D17 EC2 needs offset expression values as a workflow extension. D06 R7 qualifies sampleImage consumers, while exact guest parameter look-behind needs its own offer. |
| C/T AE085 | D28 reducer places presets. D06 U5 leaves both placed endpoints unavailable as one processing slot. A layer-bound flat offer needs its own test. D17 is silent. |
| C/T AE093, AE094 | D28 reducer ranks file I/O. D06 R15 refuses guest placements and U10 lacks editable interchange. T AE094 additionally needs online account access. D17 is silent. |

Disagreements (count) = 17 rows, comprising 11 cases and 6 ranked targets. This includes granularity and variant
differences. D17's limited grades still apply to its own fixtures. The C AE077 staged-edit comparison agrees.

### D38 removal impact

Breakage means loss of a candidate route or guarantee if the mechanism vanished as stated. D38 keeps keyed
declaration, carried state, exact pin, stage and sink tags. Existing host gates still apply.

| Impact | Case rows | Ranked target rows | Falsifier or reduced work |
|---|---|---|---|
| Cut probe rounds; genuine pixel-selected next reads may break or exceed reserve | AE004 AE005 | T-AE-031 | Put clean plate information beyond a pixel-selected bound. A keyed raw anchor alone needs no second round. |
| Cut Chain/Causal; partial rerun lost, full replay eligible | AE002 AE005 AE013 AE016 AE017 AE021 | AE002 AE021 T-AE-020 T-AE-048 T-AE-080 | Correct a mid-span input and require cold parity; measure whole-span cost. |
| Cut journal without native replacement; atomic publication lost | AE094 AE097 AE099 | AE094 | Interrupt between members; restart must recover the prior set or the complete new set. |
| Delay runner; real-time tier at risk until measured | AE037 AE038 | AE037 AE038 T-AE-003 T-AE-021 | Signed interpreter timing and peak decide availability independently of correctness. |
| Native lanes and stub simplify pure raster authoring | AE029 AE030 AE034 AE043 AE048 AE049 | AE048 T-AE-002 T-AE-004 T-AE-016 T-AE-026 T-AE-087 T-AE-098 | Exercise animated lane plus pin round trip without a second key representation. |
| One Change simplifies editor actions | AE057 AE058 AE059 AE060 AE076 AE077 AE079 AE081 AE084 AE087 | AE057 AE058 AE060 AE076 AE079 AE084 T-AE-005 T-AE-017 | One atomic commit after target and grant checks. Operation coverage remains a gate. |
| Typed ports and sink tags simplify temporal and peer wrappers | AE001 AE004 AE010 AE031 AE036 AE037 AE038 AE039 AE041 AE047 | AE001 AE004 AE031 AE037 AE038 AE039 T-AE-003 T-AE-010 T-AE-015 T-AE-021 T-AE-090 T-AE-094 T-AE-102 | Fixed stage and edge survive seek. Poisoned planes fail at sink; port policy preserves clock. |

The reserved bridge family keeps C/T AE088 and T-AE-088/T-AE-096 blocked for direct cross-app scope.
Tag replacement for the receipt graph stays conditional for every rendered row. Exercise bypasses R6, R12,
R21–R27 and R29. Inject a same-size obsolete output and revoke between production and publication. A sink that
bypasses binding can miss a correct tag. A conservative input digest can lose reuse after unrelated edits.

### Open decisions

- D06 must distinguish layer-time At from public source-clock Anchor. D13a defines exact, authorized source-only
  anchors and comp-clock Local. D24's bridge fix leaves remapped picture/audio coupling refused.
- Add D06 rows for occurrence-bound scene/particles, typed tracking results and live vector/text lanes, with
  the tested scope of each operation. Assign the missing offers to contract or adapter owners in the TSV.
- D06 P8 depends on P4–P7. D11 P6 cuts over before D11 P7/P8 temporal, GPU and editor extensions.
  D11 EC-P5 also omits EC-P4 as a dependency for the base sinks. Define a unary-only cutover and preflight
  refusal for deferred features, or move cutover. D06/D11 native fix IDs also differ. The TSV uses D06 blocker
  identifiers and D11 phase labels. Phases on gaps name the relevant release area, never a commitment to ship.
- Signed runtime speed, UHD reservations, GPU parity and complete consumer coverage need installed evidence.
  Captioneer model custody and Signal ghosting behavior could not be resolved from the target records.
- Local-model licences, codec registration, and the full typed editor-operation surface remain unresolved.
