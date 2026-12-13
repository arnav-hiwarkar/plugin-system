# RN1r · Review of RN1 and X69

13 December 2026 UTC, 19:19–19:40 · claude-opus-5-5, medium effort · Second model on X69 · Home HEAD `1c46d71db322`

**Question.** Is each of RN1's eight observables really recorded on the runner's side at the pinned hosts? Are its 27 closures real? Does its build order unblock gating rows soonest?

**Short answer.** One observable is runner-side as written: `obs.file_fields`, through a closed-file parse. The other seven are recorded by code that runs inside the host process. RN1 says so in its trust paragraph ([RN1:13–15](RN1-runner-observables.md)). X69 does not. X69 says each observable is "recorded runner-side and never taken from a host or guest report". That sentence is false for seven of the eight observables at every pin. Several of RN1's own anchors are host-made labels, not operands. The closures mostly hold once the capture point is moved from host labels to operands. The build order unblocks no current row clause until its last stage. Both "unprovable" findings can be proved for Wasm guests with an observable RN1 did not consider. **Adopt with changes** (§6).

Method: I used read-only `git --no-lazy-fetch show` at the pins and read RN1, X67–X69, and the SC038 gate file. Nothing ran: no app, guest, GPU or runner. Line numbers below are at the stated pin.

## 1. Where each observable is recorded

**The common gap.** RN1 line 13 says native seams supply operands through "pinned, audited instrumentation on the normal path". RN1's host table marks a hook as still owed at all nine hosts ([RN1:36–44](RN1-runner-observables.md)). At the clean kit `7c9c70be34e1` there is no runtime. `crates/` holds only `ext-core` and `ext-store`. The archive `68bd8c3e27f5` has 11 crates. So every live observable depends on a call that does not exist yet. That call will be written into app or adapter code. The code under test is the guest plus the adapter. A seam in that same diff is a host report.

For each observable I checked the weakest seam RN1 cites.

| Observable | Weakest seam at the pin | Who controls the recorded fact | What makes it runner-side |
|---|---|---|---|
| `obs.first_delivery` | EffectCraft `crates/ui-egui/src/panels/viewer.rs:410` calls `get_for_viewer`. `frames.rs:1123–1147` returns the newest *older* revision of the same frame when the wanted one is missing. `viewer.rs:420` then sets `s.revision = k.revision`. `FrameKey` equality ignores `revision` (`frames.rs:206–208,216–219`). FilmCraft `panels/monitor.rs:117–127` falls back through `nearest_plan`, `asked`, `playing_recent` and then the last GPU texture. `:138` stores `program_shown` from that choice. | Host. The "which frame is on screen" key is the host's label. For a stand-in that label is an older revision or an unrelated asked key. | Derive identity from the operand bound at paint, not from `viewer_shown` or `program_shown`. Compare the bytes with the reference for the *requested* state. A host key is diagnostic only. |
| `obs.delivered_plane` | EffectCraft `panels/viewer/frame.rs:167–173` stores `viewer_f16`. `viewer_tools.rs:533–538` passes `Source::F16(f)` to `draw_through_pass`. `frames/f16.rs:42–51` `from_image` packs. | Host. Both points are app functions. The adapter diff could call `from_image` on one image and store another, and both captures would agree if the hook sits in app code. | Capture at the GPU upload of the display pass (`display_gpu`) through a runner-owned wrapper of the wgpu queue. Capture the pack operand at `from_image`, which is upstream code that the diff must not change (§6, change 2). |
| `obs.compositor_branch` | FilmCraft `app/gpu.rs:52–55` returns the cached texture when `last_key == key`. `:63` `composite_prepared`, `:73–78` register or update the egui texture, `:81` sets `last_key`. `apps/filmcraft/src/main.rs:658–662` uses an environment switch. | Host. `last_key` is a host label. A cached texture labelled with the current key passes as "GPU composited now". | Record the compositor pass and its output texture through a runner-owned wgpu wrapper. Bind the texture id that egui samples in the paint to that pass's output generation. |
| `obs.route_trace` | MaterialCraft `crates/eval/src/node_execution.rs:480–486`: `accept` records `BlurExecution` into `device_work` from the executor's own return value. `crates/eval/src/gpu_work.rs:16–19` keys by node *definition* (`"blur"`), not by node id. `crates/nodes/src/atomic/blur_execution.rs:5–17` says "Host-observed work". `adapter` is a `String` and `dispatches` is a `u32`, both filled in by the host. | Host. Two blur nodes in one cook share one counter, so N's work and another node's work cannot be told apart. The adapter name is a string the executor returns. | Wrap the device queue submit and its completion callback in runner code. Key each record by node id, output resource and write generation. RN1's §2 row for MaterialCraft already says no such witness exists at the pin. X69 should say that the existing `GpuWork` record cannot stand in for it. |
| `obs.presented_frame` | AniCraft `src/stage.rs:81–84` `PresentedFrame { frame, keys }`. Keys come from the host's own `make_job_for` (`:1228`). | Host for both the index and the keys. A recomputed key uses the host's key function. | Compare the painted tile bytes with the reference picture of m−1 or m. RN1 says "prove each key and picture" (row 6). X69 should make the picture comparison the deciding check and the key only diagnostic. |
| `obs.file_fields` | SoundCraft `crates/engine/src/io.rs:513–518` `finish` → `Out::complete` syncs and renames the part file (`:552–556`). The runner reads the destination after the command returns. | **Runner.** The runner opens, hashes and parses the closed file itself. | Already runner-side for format and field claims. For a claimed *reimport*, what the reader adopted (`decode_import`) is host state, like `obs.native_state`. A "fresh process" also needs a runner-owned empty profile. WordCraft has `file.recover` and `file.autosave` (`crates/engine/src/catalog.rs:31,39`), so a stale recovery copy could otherwise feed the reopen. |
| `obs.handoff` | WordCraft `crates/ui-egui/src/proofing_pane.rs:98–103` `current()` reruns `review.suggestions` and compares it with the form's stored issue. `:112–124` `act` sends `self.replacement` from the form. | Host. The "painted" finding is form state. The acceptance operand is a string the pane stores. | Record what was painted at the egui output (shapes or the AccessKit tree, both in the pinned egui fork). Record what was accepted at the engine command dispatcher (`session.run`), pinned upstream code outside the diff. |
| `obs.native_state` | PhotoCraft `crates/engine-core/src/session/execute.rs:289–291` `edit_with(label, record, f)`. An unrecorded edit "still marks the document modified and leaves the redo states alone". | Host, read through engine read paths. A history-only read misses a `record=false` publication. | This observable is always a host read. It is trustworthy only because the read path is pinned upstream code that the diff does not change. RN1 requires reading the document and the history together. Keep that, and say which part is trusted. |

**Forgeable cases with file:line (falsifiable test).**
1. EffectCraft stand-in relabel: `viewer.rs:410,420` with `frames.rs:1123–1147,206–208`.
2. FilmCraft Program label after fallback: `monitor.rs:127,138`.
3. FilmCraft cached GPU texture with the current key: `gpu.rs:52–55,81`.
4. MaterialCraft per-definition GPU counter and host-reported adapter: `gpu_work.rs:16–19`, `blur_execution.rs:5–17`, `node_execution.rs:480–486`.
5. AniCraft presented index and keys: `stage.rs:81–84,1228`.
6. WordCraft painted and accepted finding from form state: `proofing_pane.rs:98–103,112–124`.
7. PhotoCraft unrecorded publication: `execute.rs:289–291`.

None of these is a bug in the host. Each is a fact the host labels for itself. A gate that reads the label instead of the operand repeats the failure class X69 is meant to end.

## 2. The hard counterexample

*A host runs the runner's capture hook in its own process and returns a fabricated plane to it.*

**X69 as written does not exclude this at any host.** RN1 line 15 handles it for a "wholly malicious native app": require an isolated recorder or withhold credit. X69 drops that sentence. Its words "never taken from a host report" claim more than RN1 does. Neither text covers the realistic case. The realistic case is an adapter diff that calls the recorder or feeds it a copy. That needs no malice and no memory access: one `recorder.capture(&snapshot)` on the wrong buffer is enough.

Exposure per host. All nine are the same because every hook is still owed:

- **SoundCraft offline sinks:** the runner drives `render_in_memory` and the bounce, and parses the WAV itself. The file claim is safe. The insert capture at `strip.rs:440` (`slot.plugin.process(&mut strip.buf, frames)`) is safe only if that line stays upstream and the hook is outside the diff.
- **EffectCraft, FilmCraft, PhotoCraft, AniCraft:** plane and presentation captures are exposed until they sit at a wgpu wrapper the runner owns or at unchanged upstream lines.
- **MaterialCraft:** device route is exposed. The only existing record is host-reported (item 4 above).
- **VectorCraft, DesignCraft, WordCraft:** painted geometry, text and acceptance are exposed until captured at the egui output and the command dispatcher.

**Minimal change.** Make "runner-side" a property the runner checks, not a claim:

1. The instrumentation (recorder crate plus each seam call site) is a separately reviewed, frozen set. Its digest is bound in the hashed case.
2. Before credit, the runner verifies that the tested build contains exactly those seam bytes.
3. The code under test must not depend on the recorder crate, and must not add `unsafe` outside an audited list. The clean-room kit history already has eight files that allow `unsafe` (see the repo learning).
4. GPU facts come only through a runner-owned wrapper of the device and queue. Otherwise the GPU claim is withheld.

Wasm guests are already outside the host's memory. A native guest in the helper process is out-of-process. So the boundary to police is the adapter diff.

## 3. Closure sample (10 of 27, across 7 hosts)

| # | Host | Holds? | Note |
|---:|---|---|---|
| 1 | FilmCraft | **Holds once moved** | The CPU-receipt/GPU-picture split fails only if the Program paint texture is bound to the `composite_prepared` output (`gpu.rs:63–81`). RN1's anchor `monitor.rs:116–138` is the host's selection, which is case 2 and case 3 of §1. Move the anchor to texture registration and the sampled id. |
| 2 | EffectCraft | Holds | 0.95 → binary16 is 973/1024 = 0.9501953125. The pack-input and pack-output link at `f16.rs:42–51` decides it. The capture must name the stand-in path (`frames.rs:1123–1147`) as a stand-in, or a correct older revision passes as the requested one. |
| 4 | MaterialCraft | Holds as a **blocked** item, not a closure | RN1 admits no executor or device witness exists at the pin. The existing `GpuWork` cannot tell N from another blur node (`gpu_work.rs:16–19`). Count it as a requirement until the executor exists. |
| 6 | AniCraft | Holds if the picture decides | The barrier plus "two presentations of m−1" rejects the fault. It does so only if the runner compares painted tile bytes. `PresentedFrame` (`stage.rs:81–84`) is updated only on complete sets, which is the label the fault forges. |
| 7 | SoundCraft | Holds | The two offline sinks are runner-driven. D greater than the block size catches first-block-only alignment. |
| 9 | SoundCraft | Holds, fully runner-side | A closed-file walk through EOF with RIFF size = bytes − 8 is independent of the host. |
| 10 | SoundCraft | Holds for the field; **conditional** for coverage | BWF bext body: 256 + 32 + 32 + 10 + 8 = 338, so TimeReference is bytes 338–345 (correct). 172,800,000 = 3,600 s × 48,000 Hz and 158,760,000 = 3,600 s × 44,100 Hz (correct). As RN1 says, SC038 r6 issues only zero-start bounces (RB49), so the nonzero-start half needs row text, not an observable. |
| 12 | PhotoCraft | Holds, fully runner-side | The writer emits ResolutionUnit Inch and X/Y as `round(dpi×1000)/1000` only when `tags.dpi` is set (`plugins-craft-libs@fe49a1892664` `crates/image-codecs/src/codecs/tiff/encode.rs:311–314`). A raw-tag parse rejects 1 px/in directly. |
| 20 | WordCraft | **Partly** | "Fresh process" does not by itself rule out recovery or autosave (`catalog.rs:31,39`). Add a runner-owned empty profile and state directory. Then the only input is the frozen artifact. |
| 22 | WordCraft | Holds once moved | The swap must be injected between paint and the `act` dispatch (`proofing_pane.rs:112–124`), and observed at `session.run`, not at the form's `current()` check. |

Result: 6 hold as written, 3 hold only after the anchor moves from a host label to an operand (#1, #20, #22), and 1 is a blocked requirement rather than a closure (#4). So the closure count is overstated at the pins. On this sample, 27 is "27 decidable once the named seams are runner-owned". It is not 27 closures with today's anchors. I did not check the other 17.

## 4. The two "unprovable" findings

Both are about guest-private behaviour. If the checker is a **Wasm** guest (unverified at these pins, because the clean kit has no runtime), the runner owns the engine that executes it. Two runner-side facts are then available that RN1 did not list:

- **#27, private memo.** Instantiate the guest fresh per request, with no linear memory carried over. Record every host storage call, which the runner already mediates. A private memo across requests is then impossible by construction, not unprovable. Within one instance, use deterministic **fuel** consumption: a memo hit uses far less fuel than a cold compute on the same input.
- **#28, stop at finding 129.** Use two fixtures that are identical through finding 129 and differ only in a long tail after it. A checker that stops uses the same fuel on both, give or take a small constant. One that keeps scanning uses more. This is a deterministic metered count, not a timing.

Limits: the kit plans **epoch** limits, which are time-based, not fuel (architecture.md "Isolation"). Fuel metering is a new runner requirement. For a native guest in the helper process, both findings stay unprovable as RN1 says. Proposed name: `obs.guest_work@1` (fresh-instance flag, fuel used, host storage calls).

## 5. Build order

Row clauses from RN1:99–108. Every current row clause names `obs.route_trace`. That is all nine rows: PR071, AE029, SC038, PC035, MN112, AC116, VC010, DC063 and WC002. RN1 builds `obs.route_trace` in stage 4, the last stage. **Under RN1's order, no current row can replace its inline text with versioned names before stage 4.** Stages 1–3 help, but they complete no row.

Required observables by row (from the clauses), and the stage in which RN1 finishes them:

| Row | Status | Needs GPU route or compositor | Needs `presented_frame` | Last RN1 stage needed |
|---|---|---|---|---|
| SC038 | gating (`gates/soundcraft.tsv`, hash `ad79817586c4d2b6`) | no | no | 4 (CPU route only) |
| AC116 | one accept (RB47) | no | **yes** | 4 |
| PR071, AE029 | round 12 | yes | no | 4 (GPU) |
| MN112 | revision | yes (blocked: no executor) | no | 4 (GPU) |
| PC035 | revision | unverified, canvas may be GPU | no | 4 |
| VC010, DC063, WC002 | revision | no | no | 4 (CPU/Wasm route only) |

**Better order (same work, regrouped):**

1. Stage 1 as RN1 has it: admission, replay, typed files, RIFF first. This is right, because SC038 gates and the file parse needs no adapter.
2. Stage 2: consumer custody **plus CPU/Wasm `obs.route_trace`**. Both attach to the same first kit dispatch seam, and RN1 already says route recording goes "alongside the first actual kit invocation". EffectCraft goes first, as RULES §1 and the goals' non-goal ("a second app's adapter before step 5") require.
3. Stage 3: native guard and publication.
4. Stage 4: AniCraft's `obs.presented_frame` barrier, because AC116 is the nearest row to gating after SC038.
5. Stage 5: GPU completion and resource binding for PR071, AE029 and MN112.

After stage 3 of this order, the non-GPU rows SC038, VC010, DC063 and WC002 (4, plus PC035 if its canvas claim is CPU) have every observable built. AC116 follows at stage 4 and the three GPU rows at stage 5. RN1's order completes the same rows only at its last stage. The real limit is policy, not order: each non-EffectCraft row also needs its own app adapter, which the goals hold until step 5. I did not re-derive that from STATUS.md.

## 6. Changes to X69 (paste-ready)

1. Replace "each recorded runner-side and never taken from a host or guest report" with: "Each is recorded by runner-owned instrumentation at an operand on the normal path. A host label (a frame key, a shown or last key, a counter, a history entry alone, or form state) is diagnostic only and never decides."
2. Add: "The instrumentation is a frozen, separately reviewed set (recorder crate and each seam call site) whose digest is bound in the hashed case. The runner refuses credit if the tested build's seam bytes differ, if the code under test depends on the recorder crate, or if it adds `unsafe` outside an audited list."
3. Add: "GPU facts (`obs.compositor_branch`, GPU `obs.route_trace` and GPU `obs.delivered_plane`) come only through a runner-owned wrapper of the device and queue that binds pass, output resource, write generation and the texture the paint samples. Without it the GPU claim is withheld. MaterialCraft's `GpuWork` and `BlurExecution` and FilmCraft's `last_key` are not witnesses."
4. Add: "`obs.native_state` and reimport under `obs.file_fields` read host state through pinned upstream read paths that the diff under test does not change. A fresh process runs with a runner-owned empty profile and state directory."
5. Add: "A stand-in (an older revision, a nearest plan or a fallback texture) is recorded as a stand-in by comparing the delivered bytes with the reference for the requested state, never by the host's key."
6. Replace the build order with: "Admission, replay and typed files (RIFF first). Then consumer custody with CPU/Wasm route recording at the first kit dispatch seam. Then native guard and publication. Then AniCraft's presented-frame barrier. Then GPU completion and compositor binding."
7. Replace "two cannot be proven at the public boundary … and stay uncredited" with: "Two stay uncredited until `obs.guest_work@1` exists (a fresh Wasm instance per request, metered fuel, and mediated storage calls). For native guests they stay unprovable."
8. In the evidence, change "27 close at a named observable" to "27 are decidable at a named observable once its seam is runner-owned. RN1r sampled 10: 6 hold as written, 3 need the anchor moved from a host label to an operand, and 1 (MaterialCraft route) is a blocked requirement."

## Summary

- Observables: 1 of 8 is runner-side as written (`obs.file_fields`, closed-file parse). 7 of 8 rely on in-host seams that do not exist yet. 7 forgeable host-label cases are cited with file:line at the pins.
- The hard counterexample is not excluded by X69 at any of the 9 hosts. The fix is a frozen instrumentation set with a seam-integrity check, no recorder dependency or new `unsafe` in the diff, and a runner-owned wgpu wrapper for GPU facts.
- Closures: of the 10 sampled, 6 hold, 3 hold after moving the anchor, and 1 is a blocked requirement. The other 17 were not checked.
- Unprovables: both can be proved for Wasm guests with a fresh instance and fuel metering (new `obs.guest_work`). Native guests stay unprovable. Whether the text checker is a Wasm guest is not verified.
- Build order: every row clause needs `obs.route_trace`, which RN1 builds last. Moving CPU/Wasm route recording into stage 2 lets 4–5 non-GPU rows complete after stage 3.
- Not verified: no code ran. Hook behaviour, fuel determinism in the future runtime, PC035's GPU claim, and the other 17 closures are unchecked.

Verdict X69: adopt with changes
