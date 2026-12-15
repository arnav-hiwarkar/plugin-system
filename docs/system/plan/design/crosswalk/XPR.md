# XPR · FilmCraft crosswalk

> **Integrator note (Fable, 15 December 2026).** Task XPR (Astra 6.3 Medium, Archbox), returned 08:00 UTC. D07 is
> still revision 1; R07 corrections applied. Row table: [XPR.tsv](XPR.tsv), 200 rows. A "gap" here means the editor
> chapter names no route for the row today; task GAP1 is sorting gaps into missing interfaces, missing native features
> and policy. **Delivered, not accepted.** Findings are tracked in the [register](../LIMITS.md); dispatch is in the
> [queue](../QUEUE.md).

15 December 2026 · task XPR · FilmCraft pin 9a5b06ca4b9f · Astra Medium, not reviewed; source reading only.
Design ref design/three-editor/medium-ed2af48 plus w4 drafts. Dates, pins, product names, IDs, phases, sections,
source lines and fixture labels identify evidence. Quantities below are counts unless marked arithmetic.
Test quantities in the TSV are fixture counts. No timing, execution, availability or parity is claimed.

## Reading the decision

XPR.tsv keeps ranked targets first in rank order, then cases in source order. Each block has 100 rows.
Use (block, id) as key. There are 78 shared IDs and 122 distinct IDs (arithmetic). The long tail adds no rows.
PR053, PR088 and PR094 are absent. PR101–PR103 belong. Cases use D28 hardest_tier. Target rungs are estimates
of the hardest requested author operation, including the edge. A rung does not establish host support.
A route is the closest D07 seam. For gaps it covers only part of the task. Blocker cites a needed correction
or dependency. A dash means no matching finding in the permitted references. Owner owns the first missing step.
Routed means ordinary adapter work suffices on paper. Routed-native-change also needs a named native change.
Gap needs an additional operation or qualification. Cannot means the specified path conflicts with policy.
For cannot, passing the negative test confirms exclusion. Unknown needs product evidence before choosing a route.
Phase is the D11 work bucket for the deciding test, never a delivery promise or a D07 patch number.
P5 tests ordinary raster delivery, P7 advanced media, P8 tools and graphics, P9 codecs, models and live sound.
R11 still requires independent route coverage and durable write gates. No broad support follows from a P2 replay.

| Block · counts | routed | routed-native-change | gap | cannot | unknown |
|---|---:|---:|---:|---:|---:|
| Targets | 7 | 11 | 55 | 23 | 4 |
| Cases | 11 | 13 | 62 | 14 | 0 |

The first needs word names the primary capability. Count once per row excluding routed and unknown.
Top ten by count, alphabetical on ties. Network 24, analysis 17, edits 16, placement 11, peers 9,
graphics 8, speech 8, temporal 8, cues 7, graphs 7. Models also scores 7 at the cutoff.
Analysis needs scoped jobs and valid results. Edits need atomic host proposals. Placement joins assets at a cut.
Peers need a staged binding. Graphics need native drawing paths. Speech needs model or live qualification.
Temporal needs exact indexed reads. Cues need projection and style data. Graphs need saved editable structure.

## Source spot checks at the pin

Confirmed means the observation holds. Wrong names the inference to replace. Each line checks a native seam.

| Route | Source | Result |
|---|---|---|
| PR071 stack | plugins-filmcraft/crates/render/src/lib.rs:648 | wrong C1, fetch only. Effects begin at 659 |
| PR071 dispatch | plugins-filmcraft/crates/engine/src/commands.rs:3857 | confirmed native name resolution |
| PR001 consent | plugins-filmcraft/crates/engine/src/lib.rs:1156 | confirmed command invokes run, no guest identity there |
| PR031 offers | plugins-filmcraft/crates/project/src/effect.rs:224 | confirmed static definition return |
| PR038 missing effect | plugins-filmcraft/crates/render/src/effects.rs:508 | confirmed silent default |
| PR036 GPU | plugins-filmcraft/crates/render/src/plan.rs:261 | confirmed separate chain planner |
| PR064 placement | plugins-filmcraft/crates/engine/src/commands.rs:5571 | confirmed apply function, correct C6 here |
| PR066 draw | plugins-filmcraft/crates/render/src/lib.rs:285 | confirmed timed mix of endpoint layers |
| PR063 peer | plugins-filmcraft/crates/render/src/vfx.rs:153 | confirmed separate indexed track reader |
| PR014 ramp | plugins-filmcraft/crates/project/src/track.rs:212 | wrong C10, uses item speed alone |
| PR046 reverse | plugins-filmcraft/crates/project/src/track.rs:213 | confirmed mirror belongs here, C8 |
| PR048 snap | plugins-filmcraft/crates/render/src/lib.rs:726 | confirmed separate reverse picture mapping |
| PR041 decode | plugins-filmcraft/crates/codecs/src/gop.rs:1099 | confirmed earlier picture candidate |
| PR084 source | plugins-filmcraft/crates/engine/src/media_pool.rs:728 | confirmed registered byte openers |
| PR084 identity | plugins-filmcraft/crates/frame/src/lib.rs:135 | confirmed informational timestamp, C4 |
| PR028 cache | plugins-filmcraft/crates/render/src/graphic_clip.rs:563 | confirmed layer raster cache |
| PR044 record | plugins-filmcraft/crates/project/src/effect.rs:146 | confirmed stabilizer-specific analysis, C3 |
| PR078 chain | plugins-filmcraft/crates/render/src/audio_fx.rs:399 | confirmed next-output state reuse |
| PR081 buffer | plugins-filmcraft/crates/engine/src/settings/prefs.rs:208 | confirmed default here, C5 |
| PR077 bake | plugins-filmcraft/crates/engine/src/aaf_omf.rs:176 | confirmed processed clip render |
| PR071 lag | plugins-filmcraft/crates/ui-egui/src/frames.rs:947 | confirmed lag-aware recent lookup |
| PR085 writer | plugins-filmcraft/crates/export/src/encoders.rs:452 | confirmed plane length filter before encode |
| PR086 codec | plugins-filmcraft/crates/export/src/registry.rs:109 | confirmed shared factory registration |
| PR102 pending | plugins-filmcraft/crates/export/src/run.rs:139 | confirmed pending returns desktop error |
| PR082 schema | plugins-filmcraft/crates/format/src/lib.rs:679 | confirmed newer-schema refusal test, C2 |
| PR021 EDL | plugins-filmcraft/crates/interchange/src/lib.rs:606 | wrong C9, per-track export. Import mapping in common.rs at 699 |
| PR087 loader | plugins-filmcraft/crates/platform/Cargo.toml:67 | confirmed libloading for VA-API, C7. No guest credit |

## Disagreements and scope

Count 0 direct four-way contradictions on identical tasks. D17 names 7 case IDs, covering 13 rows (counts).
All 7 need qualification when compared across documents. Both blocks apply unless marked case or target.
D17 silence on other IDs supplies no grade. D28 grades author effort. R07 corrects host premises across rows.

- PR041. FC1 adds a ramp. Base profiling already needs compute admission. R07 corrects D07 even for constant
  remap parameters. Only TrackItem.speed maps motion. PR014 case and PR046 also depend on C10, as does
  retimed expansion PR003. PR050 needs cadence ownership beyond a map.
- PR078 case and PR079. FC3 tests a small EQ. D28 program and D07 inserts omit live model qualification.
  D32 M allows offline work only. Same caution for PR077, PR081 and T-PR-003. PR080 case needs K after analysis.
- PR084 and PR086. FC4 stream reports cannot reopen and seek a demuxer. D07 output cannot supply input.
  PR086 also needs private mux selection. T-PR-015 adds companion identity.
- PR071. FC5 and D28 cover the formula. R07 U6 and U7 invalidate proof by rendered pixels alone.
- PR063. FC6 needs permission, track identity, stage and cycle refusal beyond D28 recipe and D07 FromTo.
- FC2 has no named case. PR023, T-PR-010 and T-PR-011 place sound assets. They do not prove linked endpoint DSP.
  PR021 requires overlap ownership. PR034 needs offset access beyond D07 same-time endpoints.
- D32 changes the implied work for PR011, PR016 case, PR017, PR019, PR024, PR025 case and PR103.
  Beat records, linked ripple, cue projection and broadcast positions need separate contracts even with reducers.

## D38 removal tests

D38 simplifies entry declarations for every non-blocked row via signature-derived kinds and access.
PR033 in both blocks loses the adaptive read route if pixels choose the next plate after resolution.
A bounded job could save plate choices before rendering. Test a distant choice beyond the admitted window.
No other row demonstrably loses an existing route with D38 replacements. Unmeasured cost can still exclude
PR041, PR051, PR084–PR086 and T-PR-015. Keep runner and codec admission open.
Simpler authoring applies to every recipe and node row via signatures and inferred requests. In particular
PR043, PR046–PR048 and PR101 can declare windows or value-selected reads. PR061 case needs a declared reduction.
Every reducer row with edits or placement as first need gains a single Change and capability parameters.
PR013, PR044–PR045 and PR056 gain owned Result data. PR027 and PR055 still need explicit carried state.
Removing checks before replacements would expose PR071, PR085 and PR102 to prepared output reuse.
Keep the census and revocation checks until differential bypass and poisoned-buffer tests pass.

## Required D07 revision 2 changes

- Apply C1–C10 above. Separate native precedents from offers. Per R07 I7/I8, old local writers were
  test-only, both pins used the shared adapter and the missing object no longer blocked comparison.
- Replace static lookup with digest-bound offers. Gate UI, CLI, automation and web resolution before commands.
  Refuse unloaded placements on CPU and GPU. Prove actual GPU dispatch and refuse unqualified export.
- Cover U1 lag, U2 processed AAF/OMF and DNxHR, U3 Normalize Mix, U4 consolidation, U5 automation,
  U6 prepared planes and U7 silent defaults. Poison matching index and lengths before encode and revoke in flight.
- Carry actual decoder ordinal, index, role and pin through proxy, fallback, direct bytes and final planes.
  Include NVDEC, VideoToolbox, non-MP4, GPU fallback and re-decode. Check decoded bytes after both
  H.264 prepare-ahead and DNxHR mixdown. Keep direct bytes closed until independently verified.
  Test reverse centre 155 versus required 205 ms (arithmetic), pending stepped work and desktop refusal separately.
- Adopt R24 sided composition, inverse sets and split integrals across trims, thumbnails, stretch, audio and handles.
  Version activation through autosave. Test fractional nests, held sound and unsupported prefix refusal.
- Bind chronological sides once, explicit overlap and backdrop, third-track grants and linked A/V publication.
  Reopen with a missing sound handle and disjoint impulses. Reject the pair before either side publishes.
- Define watched imports, activity, clipboard, undoable edits, linked ripple, multicam, analysis validity and panels.
  Bind projected cues, timed words, broadcast placement and editable title graphs. Invalidate warm graphic rasters.
- Separate K kernels, S worker inserts, H cached renders and M jobs. Key by implementation digest, test upgrade,
  underrun, seek, compensated tails, bounce and revocation. Add model assets, fractional sync and spectral selection.
- Fence flat and folder writes, recovery, paste attributes, subsequences and Project Manager. Check opaque closure.
  For PhotoCraft footage require D34 F1–F3 and reject stale composites. No row mandates that source format.
- Specify durable demux and stream identity, relink, bounded packet validation and atomic grouped output.
  Keep providers per job. Check native proxies and previews stay native. Retain local-only exclusions.

- Keep model-backed speech offline until measured, separate live gains from stem separation and require
  independent seek and bounce tests. PR018 also needs fractional delay and explicit multichannel binding.
- Add a graph and adaptive-read decision for PR031 and PR033, a whole-frame budget for PR041 and PR051,
  and qualified field-rate output for PR050. Document detached-window and control-surface exclusions.

## Undecided

T-PR-010 may only install presets. T-PR-021 and T-PR-022 lack a confirmed local inference path.
T-PR-024 lacks evidence that stock is local. Their rungs estimate local equivalents. Owner must settle scope.
PR032 target assumes actual external tracker UI. A hosted substitute changes the task. PR016 target includes
the cloud-dependent edge. Rights, runtime budgets, sidecar grants and live model feasibility remain unverified.
