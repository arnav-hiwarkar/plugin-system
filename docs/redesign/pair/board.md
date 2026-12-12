# Planning board · EffectCraft and FilmCraft pair, round two

> Independent challenge to the earlier plan. The [decisions](README.md) and [work queue](queue.md) resolve it. The descriptor lifetime, ID encoding, schedule and performance assumptions below are proposals under review.

12 December 2026 · Independent technical planning board · Verdict: **ISSUES** (five fixable design gaps, one sequence change, nothing blocked)

**The current plan proves the wrong thing first.** It freezes an entry in EffectCraft, then asks FilmCraft to run "the same bytes". The two hosts hand an effect different numbers, different room to draw in, and no way to say a frame failed. A glow can pass in both and still be a different picture, a clipped picture, or a cached wrong picture. Five choices decide this, and none is settled in [ADR 0002](../../decisions/0002-portable-plugin-kit.md), [SDK](../SDK.md) or [DELIVERY](../DELIVERY.md). All five can be tested with a fake Rust entry before any guest runtime exists.

## Method and revisions

| Thing | Revision | How read |
|---|---|---|
| plugins-home | `c3437947312d5ae13837ce10f7590c4c69a64649` | RULES, STATUS opening, NEXT-WORK opening, ADR 0002, redesign README, SDK, DELIVERY, performance, challenge §0–4, apps/effectcraft.md, apps/filmcraft.md |
| EffectCraft (EC) | `c365cc90aa69966e73eee78e0e95263078dd5b40` | File reads and grep in `plugins-effectcraft`. Links resolve at `https://github.com/storytold/effectcraft/blob/c365cc90aa69966e73eee78e0e95263078dd5b40/<path>` |
| FilmCraft (FC) | `05825bc05f5a007b2925fc7d830aa86eacabacdc` | Same, in `plugins-filmcraft`. `https://github.com/storytold/filmcraft/blob/05825bc05f5a007b2925fc7d830aa86eacabacdc/<path>` |
| Kit checkout | `7c9c70be34e13d9c14508b7bc746feee00eecd9f` | Not re-read. Not needed for these findings |

One researcher. No agents, builds, tests, app launches or git writes. Churn figures are `git log --since` on the local clones on 2026-12-12. Call-site counts are grep counts. Web evidence is first-party help or an open standard; limits are in the last section. Before writing, I grepped the redesign notes for each finding: none mentions the render bar, preview files, per-effect quantisation, the 8-bpc default, upstream commit rate, or EC's dependency on FC crates.

## Ranked findings

### 1. No frame can fail (highest leverage: wrong output today looks like success)

| | Evidence |
|---|---|
| Plan assumes | "Final render must either complete exactly or fail visibly" and "revoke mid-render" ([DELIVERY](../DELIVERY.md) case 1 step 5, slice 2) |
| EC | The effect seam is infallible: `RenderFn = fn(&EffectCtx, Buf) -> Buf` (`crates/effects/src/lib.rs:677`). A failed plug-in returns its **input** (`return before`, `crates/effects/src/plugin.rs:725-728`). The error is stored per effect id, not per instance (`plugin.rs:436-455`), and read only by Effect Controls and one command (`crates/ui-egui/src/panels/effect_controls/panel.rs:229`, `crates/engine/src/cmd/effect.rs:27`). Cache and export never see it. The fallback clones the whole buffer on every call (`plugin.rs:713`): 126.6 MiB per call for a UHD float frame |
| FC | `apply(img: &mut Image, e, cx)` returns nothing (`crates/render/src/effects.rs:118`). An unknown effect id is filtered out with no report (`crates/render/src/lib.rs:655`, `effects.rs:508`). Cancel is a thread-local poll between effects (`lib.rs:656`). The render-bar hash is the serde JSON of the track item (`crates/render/src/preview.rs:10-23`): effect id and params, nothing about which module bytes or grant made the pixels, and it names a preview file on disk |
| Manual | A green bar means a section "already has rendered preview files"; red and yellow sections "should be rendered before you export them" ([Premiere, render sequence sections](https://helpx.adobe.com/premiere/desktop/render-and-export/render-sequences-for-playback/render-a-section-of-a-sequence.html)). Export can reuse them ([Premiere, export settings](https://helpx.adobe.com/premiere/desktop/render-and-export/export-files/overview-of-export-settings.html)). A stale green bar is a user-visible wrong state |

**Decision.** Add one small host type per app, carried on the context that already exists, so hot signatures stay unchanged.
- **Outcome sink.** The adapter records `{instance, Missing | Disabled | Denied | Trapped | TimedOut | Cancelled | InvalidOutput}`. The renderer's callers check it. A frame with any entry is `Degraded`: never written to a persistent cache or preview file, shown with a badge, and fatal to export unless the user chose bypass.
- **Plugin epoch.** A digest of every bound entry's content digest and grant generation in the stack, mixed into EC's layer and input keys (`crates/render/src/cache.rs:761-784`) and FC's `Segment::hash`.

Negative tests:
- **N1a (both).** The entry traps on frame 5 of 10. Export returns an error naming instance and frame, and the staged file is gone. With bypass chosen, export completes and the receipt lists frame 5.
- **N1b (EC).** After N1a in preview, install a corrected digest. Frame 5 renders correctly with no cache purge.
- **N1c (FC).** Render previews for a segment with the entry (green). Disable the entry. The bar leaves green in this session and after reopen. Re-enable the same digest: the hash returns to its old value.
- **N1d (FC).** Seek while the guest is inside a 200 ms kernel. `item_layer_ex` returns `None` within the interruption bound. No partial or transparent layer reaches `seq_canvas`.
- **N1e (EC).** Two instances of one entry on two layers, one with a trapping parameter. Only that instance shows the error.

### 2. The hosts hand the guest different numbers

| | Evidence |
|---|---|
| Plan assumes | "Scene-linear RGB … RGBA32F is the reference CPU contract" ([performance](../performance.md) §3). Slice 3 passes on "same package and module digest" |
| EC | A new project is 8 bpc, unmanaged and not linearised (`crates/project/src/settings.rs:254-260`). Effects get working-space pixels with flags (`EffectEnv.working_space`, `working_linear`, `float_depth`, `crates/effects/src/lib.rs:621-629`). Every CPU effect's output is clamped and quantised to the project depth (`crates/render/src/pipeline.rs:961-965`, `color.rs:177`). The unmanaged curve is sRGB or a pure 2.4 power (`color.rs:42-43`) |
| FC | The working image is always "premultiplied linear-light RGBA f32" (`crates/render/src/image.rs:1`), with HDR working spaces flagged on `FxCtx.working` (`effects.rs:37-39`) |
| Manual | A linear working space is a project option that "is not recommended for 8-bpc color" ([After Effects, managing color](https://helpx.adobe.com/after-effects/using/color-management.html)). Values above 1.0 exist only at 32 bpc, and each effect shows an 8, 16 or 32 mark ([After Effects, color basics](https://helpx.adobe.com/after-effects/using/color-basics.html)). The editor has its own "Composite in Linear Color" and bit-depth settings ([Premiere, sequence settings](https://helpx.adobe.com/id_en/premiere/desktop/edit-projects/change-clip-sequence/sequence-settings-reference.html)) |

Same clip, default projects: EC feeds gamma-encoded values clamped to 0–1 and rounds the result to 256 levels. FC feeds unbounded linear values. A 0.7 highlight threshold selects different pixels. Both hosts are behaving as documented. Alpha agrees: both are premultiplied (`plugin.rs:15`, `image.rs:1`).

**Decision.** The adapter **tags** and never converts. Every surface carries a mandatory encoding tag: transfer (linear, or a named curve), range (0–1 or extended) and depth class (8, 16, float). Each entry declares its maths: `linear` (the template default) or `as-given`. For `linear` on an encoded surface the kit decodes and re-encodes inside the copy it already makes. The host's own quantisation stays the host's and is named in the tag. This replaces the adapter obligation in performance §3.

Negative tests:
- **N2a (EC default project).** An identity kernel with `linear` maths returns all 256 codes unchanged.
- **N2b.** A surface with no tag fails binding with a reason. It never defaults to sRGB.
- **N2c.** The glow on one linear test card: EC at 32 bpc linearised against FC SDR agree within the declared tolerance. The same comparison in EC's default project **fails** equality and passes only the quantised relation. This proves the oracle can tell the difference.
- **N2d.** An entry without extended-range support shows a depth warning in a 32-bpc EC project and in FC before it is applied.

### 3. The hosts give the effect different room

| | Evidence |
|---|---|
| Plan assumes | The SDK glow has no extent concept. The FC study says "place a grown surface using its signed origin" ([FilmCraft study](../apps/filmcraft.md), shared ABI section) |
| EC | `Buf { img, offset, scale }` can grow (`lib.rs:282-289`). Upstream plug-ins ask for padding, silently capped at 4,096 px a side (`plugin.rs:55`, `:712`). The buffer may span only painted content, not the layer rectangle (`pipeline.rs:844-866`). 2D shape layers run effects in composition space (`crates/render/src/eval.rs:294-298`, `pipeline.rs:868-874`). Adjustment layers never grow (`lib.rs:488-491`) |
| FC | `Image { w, h, px }` is fixed size and effects run in place on the decoded clip before Motion (`image.rs:7-11`, `lib.rs:641-663`). A halo cannot leave the clip rectangle. Decode resolution follows Motion scale times output scale (`want`, `lib.rs:598-599`), so scaling a clip changes the grid the effect runs on. Effect sizes scale by `px_scale`, capped at 16 (`lib.rs:68`, `:640`). The built-in blur has "Repeat Edge Pixels" (`crates/project/src/effect.rs:572-578`) |
| Manual | Use the Transform effect "if you want to render clip anchor point, position, scale, or opacity settings before other Standard effects" ([Premiere, effects](https://helpx.adobe.com/premiere/desktop/add-video-effects/types-of-effects/effects.html)). Raster layers render masks, effects, then transformations; continuously rasterised layers render transformations before effects ([After Effects, precomposing and render order](https://helpx.adobe.com/after-effects/using/precomposing-nesting-pre-rendering.html)). Some effects are "constrained within the bounds of the layer", with a utility effect to enlarge the buffer ([After Effects, utility effects](https://helpx.adobe.com/after-effects/using/utility-effects.html)) |
| Standard | Region of definition and a per-axis render scale are first-class host facts ([OpenFX, image processing architectures](https://openfx.readthedocs.io/en/main/Reference/ofxProcessingArch.html)) |

**Decision.** Three host-declared facts per attachment go in the offer: `extent` (fixed, or growable with a maximum), `grid` (source or canvas, with the affine to canvas either way) and whether resolution follows placement. The entry declares its halo in **full-resolution attachment pixels** and `overflow: clip | needs-room`. `needs-room` on a fixed attachment binds with a host-worded notice, because that is what the host's own effects do. FilmCraft does **not** grow the clip canvas in the pair slices. `Length::pixels` in [SDK](../SDK.md) is defined as this unit; the kit applies the host scale.

Negative tests:
- **N3a.** A white square touching the clip's right edge, glow radius 40. In FC, pixels outside the clip rectangle equal the no-effect frame and the notice is shown. In EC the same package lights pixels outside the layer rectangle.
- **N3b (FC).** Keyframe Motion scale from 100% to 50%. The measured blur width in sequence pixels never jumps by more than 1 px at the frame where decimation changes.
- **N3c (EC).** The same entry on a shape layer and on footage scaled 200%. The `grid` the guest is told matches the halo measured in composition pixels (1× and 2×).
- **N3d.** A halo above the host maximum is a typed refusal, never a silent clamp.

### 4. The adapter shape ignores how fast upstream moves

| | Evidence |
|---|---|
| Plan assumes | "Replace fixed effect slots" in EC ([DELIVERY](../DELIVERY.md) host table; [EffectCraft study](../apps/effectcraft.md) §3.1). Move FC consumers to snapshot or `Arc` descriptors and stop leaking definitions ([FilmCraft study](../apps/filmcraft.md) source table and revisions) |
| Upstream rate | EC 829 commits in 14 days. FC 1,903 in 14 days |
| EC files, commits in 14 days | `effects/src/lib.rs` 30, `render/src/pipeline.rs` 14, `gpu/src/effects.rs` 12. The existing plug-in seam: `effects/src/plugin.rs` 3, `plugin/src/wasm.rs` 0 |
| FC files, commits in 14 days | `render/src/lib.rs` 2, `effects.rs` 1, `plan.rs` 3, `project/src/effect.rs` 2. `engine/src/commands.rs` 85 |
| Registry reach | FC: 184 `.def()` or `find_effect(` sites in 91 files, all returning `&'static EffectDef` (`effect.rs:962-969`). EC: 121 `effects::find(` sites in 67 files, all `&'static EffectSpec` |
| Existing seam | EC already has a maintained trait: `EffectPlugin` (`plugin.rs:395-422`) and `register_plugin` (`plugin.rs:504`), with whole-buffer frames, padding, other-time reads and an instance key. FC has nothing |
| Shared code | EC already depends on eight FC crates at `e7345f6`, including frame, color, time and project (EC `Cargo.toml:116-124`). Both use 254,016,000,000 ticks per second (EC `crates/time/src/lib.rs:17`) |

The archived adapter was 4,400 lines plus about 4,000 of glue on a base now 874 commits behind. Replacing a registry reached from 121 and 184 sites repeats that.

**Decision.**
1. **EC rides the upstream seam.** A new crate implements `EffectPlugin` and calls `register_plugin`. Upstream's loader is disconnected at its entry points (`crates/plugin/src/lib.rs`: `load_wasm`, `loader`, `preview`). Hot files change only for the outcome sink and epoch lines. Accepted debts for the proof: 1,024 slots, no unregister, `gpu: false`, whole buffer.
2. **Descriptors are immortal.** The registered host id is `<package>/<entry>#<state>`. The parameter schema is a pure function of that id. Changing parameters or reordering choices requires a new `state`, and `craft-ext check` enforces it against the prior artifact. The registered object is a router that finds the active binding at render time. Upgrade, disable and revoke change binding state, never the descriptor. `&'static` becomes correct, and ordinal choices (EC `Value::Enum`, FC `ParamValue::Choice(u32)`, `crates/project/src/keyframe.rs:21`) stay valid.
3. **FC gets the mirror seam in its quiet files.** One fallback table behind `find_effect` (`effect.rs:967`) and one arm ahead of the match in `effects::apply` (`effects.rs:118-131`).
4. **A hot-file budget replaces the line-count target.** An adapter change may touch at most 40 lines in files with more than 10 upstream commits in the last 14 days.

Negative tests:
- **N4a.** Merge the adapter branch forward onto the newest upstream head. Conflicts are allowed only in a declared list of three files or fewer per app.
- **N4b.** Register 1,025 entries. The last is a typed "restart to free slots" state in the Plugins window. No panic. Existing instances render.
- **N4c.** Version 2 with the same `state` and different parameters is refused at inspect.
- **N4d.** Disable an entry. The instance keeps its parameters and reports `Disabled`. Re-enable, save: the project is byte-identical to before.

### 5. FilmCraft plays to a deadline, EffectCraft fills a cache

| | Evidence |
|---|---|
| Plan assumes | Timing targets (1.2× median, 1 ms p95) with nothing the host can read before it plans ([performance](../performance.md) §7) |
| FC | A clip with no enabled standard effect takes the direct path (`plain_media`, `lib.rs:610-626`). Only effects with a GPU op stay in the GPU plan; anything else sends the layer or the whole frame to the CPU (`crates/render/src/plan.rs:6-12`, `:141-142`). The render bar estimates yellow or red per segment (`preview.rs:25-30`). Definitions carry `accelerated`, `float32` and `yuv` marks (`effect.rs:79-84`) |
| EC | Plug-in specs are `gpu: false`, so one between two GPU effects splits the run and forces a readback (`pipeline.rs:919-966`) |
| Manual | Accelerated effects "allow immediate playback without rendering" and carry a badge ([Premiere, FX badges](https://helpx.adobe.com/hk_en/premiere/desktop/add-video-effects/apply-video-effects/use-fx-badges.html)). A red bar "probably must be rendered to play back in real time" (render sections page above) |
| Standard | An effect may declare it is a pass-through for given parameters, "blur size set to '0'", so the host skips the render ([OpenFX, rendering](https://openfx.readthedocs.io/en/main/Reference/ofxRendering.html)) |

**Decision.** Two static declarations.
- **Identity predicate.** A closed conjunction of `param == constant` in the manifest. The host evaluates it with evaluated parameters before planning and drops the instance for that frame. FC keeps the direct path. EC keeps the GPU run whole. `craft-ext test` checks output equals input under the predicate.
- **Cost class.** `guest-cpu` or `host-kernel` in the binding. FC's cost model gets a term and the entry shows as not accelerated. No real-time promise for `guest-cpu` in the pair slices. Acceptance uses the host's own terms: the bar goes red, a preview render makes it green, playback then holds rate.

Negative tests:
- **N5a (FC).** At strength 0 the frame plan equals the plan with no effect. At 0.01 the layer goes to the CPU and a UHD segment estimates red.
- **N5b.** An entry that declares identity at 0 but returns input plus ε fails `craft-ext test` and fails binding in the dev profile.
- **N5c (EC).** The stack GPU blur, identity plugin, GPU glow runs as one GPU run.
- **N5d.** Strength keyframed through 0. Frames at exactly 0 equal the no-effect frame bit for bit. Neighbours differ.

## Sequence change

1. **Insert a paired attachment slice before any guest runs in an app.** Both adapters publish their offer (encoding, extent, grid, outcome sink, epoch, cost class) from real code. A fake Rust entry drives N1 to N5 headless in each app repo. It needs no guest runtime and yields the kit's conformance fixtures.
2. **Freeze the entry only after both hosts pass.** EC and FC adapters are built in the same slice. Only the windowed proofs run one after the other.
3. **The first glow is a custom Wasm kernel.** With the host-operation graph in [SDK](../SDK.md) the guest runs no pixel code, so "same module digest" would compare two hosts' blurs, and each host has its own. Add the graph later, when a paired measurement shows guest copies are the limit. Then the kit owns CPU reference kernels and ships shader text; apps own devices. Both apps lock wgpu 30.0.1 today but pin it and their egui forks separately.
4. **Spend this pair's budget where the hosts differ.** They already share tick base and frame, color and time crates, so they cannot falsify the clock or frame descriptors. AniCraft and SoundCraft can.

## Briefs, in order

| # | Kind | Brief | Done when | Depends on |
|---|---|---|---|---|
| 1 | Research | **Attachment ledger.** For every attachment (EC: footage, shape, collapsed nested comp, adjustment, 3D layer. FC: clip, graphic clip, adjustment, nested sequence, transition sides) record encoding, depth, extent, grid, resolution rule, mask stage, cache key and failure path with `path:line` at the two SHAs. Output `pair/attachments.md` and a TSV. Half a day, read-only | No cell says unknown | none |
| 2 | Builder | **Two seams.** EC router crate on `EffectPlugin`. FC fallback table and apply arm. Immortal descriptors, `#state` ids | N4b, N4c, N4d pass with a fake Rust entry in each repo | 1 |
| 3 | Builder | **Frame truth.** Outcome sink and plugin epoch in both apps | N1a to N1e pass. At most 40 hot-file lines per app | 2 |
| 4 | Builder | **Tagged surface and room.** Encoding tag, maths mode, extent, grid and halo unit in the protocol and both offers | N2a to N2d and N3a to N3d pass | 2 |
| 5 | Builder | **Identity and cost class** | N5a to N5d pass | 3, 4 |
| 6 | Checker | **Merge-forward drill and hot-file budget.** A Rust xtask reads `git log`, reports touched hot lines, and merges forward onto the newest upstream heads weekly. Independent of the builders | N4a passes twice, a week apart | 2 |
| 7 | Checker | **Vacuity audit.** For every paired test, a deliberately broken adapter must fail it: wrong encoding tag, dropped halo, input returned on trap, stale digest, identity ignored | Each mutant is caught. Any survivor reopens its builder brief | 3, 4, 5 |

Briefs 3 and 4 can run side by side. Three builders and two checkers at most.

## Cut from previous work

| Cut or defer | Where | Why |
|---|---|---|
| Host-operation glow as the first proof, and `image.highlights`, `image.blur`, `image.add` in the minimum manifest | [SDK](../SDK.md) "shortest useful path" and manifest example | Proves no guest execution. Three blur implementations to reconcile. Move to the media slice |
| "Replace fixed effect slots" and "replace with the adapter's own registry" | [DELIVERY](../DELIVERY.md) host table, [EffectCraft study](../apps/effectcraft.md) §3.1 | Finding 4 |
| Snapshot or `Arc` descriptor migration, and "drop … leak plugin definitions" | [FilmCraft study](../apps/filmcraft.md) source table and revisions | 184 sites in 91 files. Immortal descriptors remove the need |
| Growing the FC clip surface | [FilmCraft study](../apps/filmcraft.md) shared ABI section | Finding 3 |
| "Same package and module digest" as the pass relation | [DELIVERY](../DELIVERY.md) slice 3 | Replaced by N2c and N3a |
| Scene-linear float as an adapter obligation | [performance](../performance.md) §3 | Replaced by the tag and maths mode |
| 256² tiles, halo scheduler, graph controller, checkpoints, author shader profile, 16 GiB ledger, for the pair slices | [performance](../performance.md) §2–§6 | Neither host renders effects in tiles: EC passes a whole `Buf`, FC a whole `Image`. First data plane is whole surface in and out with kit-internal bands. Keep the rest as hypotheses for the media slice |
| The 2,500-line adapter signal | [ADR 0002](../../decisions/0002-portable-plugin-kit.md) code ownership | Replaced by the hot-file budget |
| Scheduling the EffectCraft study's P3 to P11 and its new seams (ordered state, storage buffers, depth output, chains, plugin window, render queue) | [EffectCraft study](../apps/effectcraft.md) §5, §8 | Nothing starts before briefs 2 to 5 pass in both hosts |
| More workflow inventory rows for these two hosts | [README](../README.md) inventories | 200 rows changed none of the five findings. The seam facts came from the code and the manuals |

## Evidence limits

- **Adobe help pages refuse direct fetch.** Four `helpx.adobe.com` URLs returned HTTP 403 on 2026-12-12. Quotes come from search-engine excerpts of those pages. A person with a browser should confirm the seven Adobe links. One drop-shadow statement came from a different product's help and was not used.
- **OpenFX is an open standard**, fetched directly (HTTP 200). It was read for concepts only. No code was read or copied, and its names are not used in any proposal.
- **Nothing was run.** Every app claim is a source reading at the SHAs above. The N tests are proposals.
- **Counts are approximate.** The FC call-site count excludes test files; the EC count does not. Commit counts depend on the local clones' history.
- **Not found, so not claimed.** A grep for an export-from-previews option in FC found nothing, so stale previews affect playback today, not export.
- **Engine choice, isolation, the Plugins window, WordCraft and the native helper were not re-examined.**
