# S6 · X62 check: bake evaluated rig poses into editable keys or drawings

Reviewer S6, 2026-12-13T14:42Z (date -u). Pins: plugins-anicraft `3466648aa806` (seam-table pin; `../main/anicraft`
HEAD is the same commit, read once). Chapters read at this workspace's plugins-home branch.

## Verdict

**Adopt into the AniCraft plan at L2, as two host-owned `app.anicraft` operations. Do not add an SDK kind or
extension.** X62 is an AniCraft plan and seam question, not an SDK one. The values a bake needs are computed only
inside the host. No offered read gives them to a guest. The decision-changing observation holds: this is a host
feature that a plugin `command` may call.

- `rig.bake` · Job. Armature layer occurrence, bone ids, half-open frame span, cadence 1. Writes the shown
  (spring-evaluated) pose as authored pose keys. Turns those bones' springs off in the same publication. Returns a
  bake record id. Mirrors EffectCraft's `animation.bake` and `animation.restore` (document-api.md:2450–2451).
  Covers MH003.
- `rig.capture-drawing` · Edit. Armature layer occurrence, skinned shape id, one frame, destination layer and frame.
  Writes the deformed outline as a new static shape with no skin binding. Covers MH006 and the single-frame case of
  MH005.
- **Adopt later:** a guest-visible `rig.sample` Query (keyed and shown pose per bone, deformed outlines). Add it only
  when a plugin needs the values for something other than writing them back. The host Job already does the bake.
- **Reject for AniCraft:** MH001, MH002 and MH004. AniCraft has no live drivers, no independent-angle mode and no live
  IK at the pin (see Source), so there is nothing to bake for these three.
- **Order of work:** `rig.bake` waits on the new Job host (apps/anicraft.md:540 says there is no general background
  runner at the pin). `rig.capture-drawing` does not; it is one bounded Edit.

## 1. The six tools and their authors

All six pages opened on 2026-12-13 through a fetch agent; each page was read in full. Every description is a public
claim by its author. Not installed, not run.

| Row | Tool | Author | Read | What the page says (public) | AniCraft analogue at pin |
|---|---|---|---|---|---|
| MH001 | Bake Control Bones | Marisol Petretto | full | Keys controlled bones in the controller's channels at its key times, then disconnects them. "Bone dynamics will be ignored if active." | None: no controller drive |
| MH002 | Bake Independent Angle | Marisol Petretto | full | Keys independent-angle bones at selected keyframes, then turns independent angle off | None: no such mode |
| MH003 | MR Bake Bone Dynamics | eugenebabich | full | "bake the movement of the bones created by bone dynamics". Two editions (Moho 13.5, 14) | Yes: bone springs |
| MH004 | IK to FK bone angles fix | Danfield | full | "key the current angle values of the selected bones" when switching IK to FK | None: IK already writes keys |
| MH005 | Bake Bones Script (forum post p173676) | dkwroot | full thread, post found | "bake the point motion from a bone layer onto a mesh". Post says "DOWNLOAD: n/a" | Partly: skinned shapes |
| MH006 | hs_bake (forum post p177511) | hayasidist | full thread, post found | "(my) bake = create a copy with no keyframes and with all the motion captured in a frame 0 design" | Yes: skinned shapes |

URLs: mohoscripts.com/script/{mp-bakecontrolbones, mp-bakeindependentangle, mr-bake-bone-dynamics, am-ikfk};
lostmarble.net/forum/viewtopic.php?t=30520 (one page, 14 posts).

**Independence.** AP7's count of five authors is correct as names. Two corrections:

1. MH006 is a reply in MH005's thread that defines what the author means by "bake". It names no separate download.
   Treat it as a second author's stated workflow, not as an independent shipped tool (public; hypothesis that a
   separate script exists).
2. Only three rows have an AniCraft analogue: MH003, MH005 and MH006. These come from three authors. Two of them are
   in one thread, and one of those two has no available download. The firm independent evidence for AniCraft is
   therefore two tools (MH003, MH005) by two authors plus one stated workflow (MH006). This is enough for a bounded
   host operation. It is not enough for a new SDK surface.

## 2. What the chapters already define

| Need | Where | Finding |
|---|---|---|
| Write keys | document-api.md:576, 883 (`tx.keys_set`); kinds.md:1220 | Defined. Writes admitted keys. Takes values; does not evaluate |
| Bake evaluated values into keys | document-api.md:2450–2451 (`animation.bake` Job, `animation.restore` Edit); bake record at document-api.md:1090, 1124–1125 | Defined for EffectCraft expression properties only. The pattern fits a rig bake |
| AniCraft pose write | apps/anicraft.md:207 (`bone.pose`), :236 | Defined. Edits authored angles. The invariant says "Never key a spring's evaluated lag as its authored pose". That rule is for normal posing. A bake is the explicit opposite, so it needs its own operation |
| Read the evaluated rig | apps/anicraft.md:542 (`common::OwnData` uses `evaluate_shown`) | Only for the plugin's own placement. Not for an arbitrary armature layer |
| Read deformed geometry | kinds.md:1741 (`geometry@1` withheld); apps/anicraft.md:559 (refused at binding) | Withheld |
| Modifier pose in and out | apps/anicraft.md:54; kinds.md:688 (`motion.modifier@1`) | Processor values only. No session readback, no document write |
| AniCraft §3 operation list | apps/anicraft.md:190–211, 230–241 | No rig sample, rig bake or drawing capture |

So the SDK already has every part: `job`, `command`, `document.edit`, bake records, and the typed app-binding route
(document-api.md:2301, `OpKind::{Query, Edit, Job}`). What is missing is two rows in AniCraft §3 and their seams.

## 3. AniCraft source at `3466648aa806`

| Symbol | File:line | What it does |
|---|---|---|
| `sprung_pose` | crates/doc/src/spring.rs:104 | Shown pose: keyed pose plus spring swing. Re-runs motion from a fixed start each call, at most `SPRING_SECONDS` = 6 s and `MAX_SPRING_FRAMES` = 720 back (spring.rs:36, 38) |
| `seeking_equals_playing_bit_for_bit` | crates/doc/src/spring_tests.rs:76–86 | Test: any order of frame queries gives the same bits |
| `pose_at` | crates/doc/src/armature.rs:653 | Authored (keyed, tweened) pose |
| `evaluate_shown` | crates/doc/src/eval.rs:358, calls `sprung_pose` at :361 | Shown elements |
| `skin::deform` | crates/doc/src/skin.rs:250 | Deformed outline (`Arc<Path>`) for a pose |
| `skin::apply`, `armature::apply` | skin.rs:284; armature.rs:627 | Write deformed paths and bone transforms into elements |
| `edit_pose` | crates/engine/src/cmds_bone.rs:547 | Keyframe write path for poses (inserts a key past the end with `insert_keyframe_at`, cmds_timeline.rs:434) |
| `bone.info` | spec cmds_bone.rs:50; body `info` at :644, shown pose at :658 | Native command that already returns keyed angle and spring `swing` per bone, and shown skin points. Not in §3's offered list |
| `bone.solve` | cmds_bone.rs:49, `solve` at :624 | IK drag that writes solved angles straight into the keyframe pose. There is no live IK target, so MH004 has no AniCraft gap |
| `set_spring`, `enable_springs` | cmds_bone.rs:492, 516 | Spring off per bone (strength 0) or per armature (`springs_off`) |
| Bone commands | cmds_bone.rs:22–51 | No controller, driver or independent-angle command. A search of armature.rs and skin.rs for independent, controller, driver and constraint finds nothing |

There is a rig evaluator and a keyframe write path, so a host bake is a small seam: sample `sprung_pose` for every
requested frame, then write through `edit_pose` and `set_spring` in one transaction. There is no per-point key track,
so MH005's point-motion bake becomes one drawing per frame or is refused (stated loss).

## 4. Hard counterexample: frame-order dependence

**Sampling order is safe.** `sprung_pose` is a pure function of layer, frame and fps (source and the test at
spring_tests.rs:76–86).

**Writing order is not.** `sprung_pose` reads keyed poses for every frame from `warm` to `frame` (spring.rs:117–119).
A bake that writes the key for frame f and then samples f+1 on the edited document feeds the baked swing back in as
keyed motion. With springs still on, the swing is counted twice. This breaks a naive guest loop of read, write, read.

**Rule for `rig.bake`:** sample every requested frame on one pinned revision first. Then write all keys and turn off
those bones' springs in one publication. Refuse if the layer changed in between. A sparse cadence loses swing between
samples, because `pose_at` interpolates between keys (armature.rs:653–666). Report that as an explicit loss, or
require cadence 1.

**Cost (source, not measured).** A budget test asserts under 250 ms per frame for 16 sprung bones at 24 fps
(spring_tests.rs:195–208). At that ceiling, a 240-frame bake takes up to 60 s. That is why `rig.bake` is a Job and not
an Edit. I did not run the test.

## 5. Trace

| Source evidence | User workflow | SDK operation | App seam (`plugins-anicraft@3466648aa806`) | Permission |
|---|---|---|---|---|
| MH003 (public, full) | Turn spring swing into editable keys | `command` or `job` → `missing:app.anicraft.rig.bake` (Job), `missing:app.anicraft.rig.restore` (Edit) | spring.rs:104 `sprung_pose`; cmds_bone.rs:547 `edit_pose`, :492 `set_spring`; E/lib.rs:819 `execute_command` (AC-03) | document.read, document.edit (chosen armature layer) |
| MH006, MH005 single frame (public, full) | Freeze a bent shape as a fresh drawing | `command` → `missing:app.anicraft.rig.capture-drawing` (Edit) | skin.rs:250 `deform`; eval.rs:358 `evaluate_shown`; cmds_timeline.rs:434 `insert_keyframe_at` | document.read, document.edit (source and destination layers) |
| MH005 interval (public, full) | Point motion as keys over a span | `missing:app.anicraft.point-track` | None: no per-point key track at pin | Stated loss |
| MH001, MH002, MH004 | Drive, independent angle, IK release | Not applicable | cmds_bone.rs:22–51, :624 | Rejected for AniCraft |

## 6. Falsifiable tests

**T1 · `rig.bake` (spring).** A two-bone armature. The child bone has a spring (strength 60, damping 20). Parent keys
at frame 0 (0°) and frame 10 (90°) with a tween. Springs on, 24 fps. Before baking, record shown angles S(f) for
f in 0..=60 with `sprung_pose`. Run `rig.bake` over [0, 61) at cadence 1. Require:

1. `pose_at(f)` equals S(f) for every f, within 1e-5 rad. This includes the frame of largest swing.
2. Those bones' springs are off, and `sprung_pose(f)` equals `pose_at(f)` bit for bit.
3. One undo restores the original keys and spring settings bit for bit. Reopen gives the same document.
4. An edit to the parent key between sampling and publishing makes the Job refuse and write nothing.
5. A deliberately incremental bake (write f, then sample f+1, springs on) must differ from S. This proves the test
   detects the order bug.

**Null outcomes.** The cheapest wrong plugin copies the rest pose to every key: every angle is 0°, so (1) fails at
frame 1 and the parent never reaches 90° at frame 10. A plugin that copies authored keys keeps `pose_at` unchanged,
so (1) fails at the swing-peak frame and the overshoot is lost. A plugin that writes keys but leaves springs on fails
(2), because the swing is doubled.

**T2 · `rig.capture-drawing`.** A shape skinned to two bones. At frame 7 the second bone is bent 45°. A second shape
sits above it in depth order. Capture frame 7 to a new layer at frame 0. Require: the new shape's path commands equal
`skin::deform(arm, skin, sprung_pose(7))` exactly; it has no skin binding; fill, stroke and depth order match the
source; the source layer is unchanged; one undo removes the new layer. **Null:** a rest-path copy (`skin.rest`)
differs at every anchor bound to the bent bone.

**Current-state test (no offer).** A plugin `command` that asks for `app.anicraft.rig.bake` gets an explicit refusal
that names the missing operation. The document and history are unchanged. **Null:** a do-nothing plugin also leaves
the document unchanged, so this test must also check that the refusal names the operation.

## 7. Plan changes proposed (for the lead)

1. apps/anicraft.md §3: add `rig.bake` (Job), `rig.restore` (Edit) and `rig.capture-drawing` (Edit) to the
   operation table, with the refusals above. Add their seams to joins/seams.tsv as new AC rows.
2. AP7 anicraft.tsv: change MH001, MH002 and MH004 to "no host analogue"; mark MH006 as a stated workflow in MH005's
   thread; change MH005 to `missing:app.anicraft.point-track` for intervals.
3. Do not edit kinds.md or sdk.md for X62.

## Could not verify

- Whether the Moho scripts work in current Moho versions. Not installed, not run (clean room).
- Whether hayasidist's hs_bake exists as a separate script. The post defines a workflow only.
- The bake's runtime cost. The 60 s figure is the test's assertion ceiling, not a measurement.
- T1 and T2 are paper tests. No code was written or run.
