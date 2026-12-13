# W6 · FilmCraft acceptance review

**Keep the EffectCraft → FilmCraft writer proof first.** All 100 selected cases can carry a concrete check. Only 86 have a proposed plugin success case. Another 13 test refusal alone. PR007 tests a host action. These are paper fixtures. None establishes a working adapter, a qualified model or a shipped format.

[Replacement table](W6-filmcraft.tsv) · [Installed input](../joins/filmcraft.tsv) · [Join rules](../joins/README.md) · [R8a worksheet](R8a-review.tsv) · [Writer gates](N2-writer-path.md)

## Decision and evidence

- **Measured, 13 December 2026.** Compared all 100 IDs and statuses in order. Rewrote 100 acceptance cells, kept 0 unchanged and changed 0 statuses. The [source sample](../../products/README.md) skips PR053, PR088 and PR094. PR101–103 come from [additions](../../products/additions.tsv#L654). Each row points to its original workflow and URL. The paper tag covers the capability proposal. All test inputs, numerical thresholds and suggested native controls are hypotheses. I used the recorded sources without fetching the public pages again.
- **Measured.** 42 paper, 44 partial, 13 blocked, 1 host-only and 0 verified. The 13 blocks cover two unavailable codec routes and 11 network workflows. No new block reaches the brief’s threshold of more than 30 cases. A reduced local result counts only for its stated scope. A mic report cannot switch cameras. A manually keyed mask cannot identify a person.
- **Source.** The first proof remains F0–F5 in [FilmCraft §9](../../apps/filmcraft.md#9-first-work-packages). Independently decode a closed movie from the EffectCraft handoff, then exercise the unchanged package live on a FilmCraft clip. A baked pass can hide a dropped effect. A later approval of PR085’s alpha-preserving profile cannot be inferred from that writer.
- **Source.** Each `F-nn#line` in the evidence column resolves via [seams.tsv](../joins/seams.tsv) to a path and symbol in `plugins-filmcraft@05825bc05f5a`. The number after `#` is the line in that pinned file. I located all 46 FilmCraft symbols with local `git --no-lazy-fetch show` reads. The selected rows use 42 distinct seams. Native symbols identify integration points only. R8a called out `draw@1` on PR032. The installed input already carried `missing:draw@1`. The replacement specifies FilmCraft and removes every drawing dependency from the pass.
- **Excerpt, inherited.** The [AP4 second source](AP4-second-sources/filmcraft.tsv) supplies OF003 for PR037, OF005 for PR042 and OF006 for PR041. These support separate tests for camera profiles, manual selection and a fitted temporal filter. They add no IDs or rights. The [AP4 study](AP4-second-sources/summary.md) distinguishes scene and display stages. Compare at the tagged effect boundary before display conversion.

## How to falsify a row

Use independent fixtures for successful and refused actions. Run each from a fresh baseline, then repeat with an inert entry or identity output. Keep the same host input, user actions and grants. Substitute a wrong implementation that ignores the changed input too. A passing result must disappear under both controls. For a refused action require a visible reason and zero prohibited effects. Silence fails the refusal test. For PR007 compare the native image paste against skipping that action. No guest owns it.

Use half-open ranges and zero-based frame indices unless explicitly labelled otherwise. A test with no special timing uses identity mapping, no hold, zero source In and matched rates. Numeric picture samples refer to linear unit values at the specified stage. For exact synthetic colours use float buffers with absolute error at most 0.001 per channel. Use a lossless fixture for decoded numeric checks unless the row supplies another tolerance. Compare unchanged IDs, counts and ticks exactly. Test the written artifact with an independent decoder wherever a delivery is required. A preview alone cannot satisfy that check. These conventions are proposed fixture settings.

[FilmCraft §§2–3](../../apps/filmcraft.md#2-kinds-hosted-and-slots) and [kinds §3.2](../../kinds.md#L1738) limit the routes. The operations column uses the validator’s lower-case spelling. A missing operation belongs only to a refusal. Listed native app commands alone supply no shared operation. The host supplies prepared assets and independent graphic sources for title insertion. A test never silently promotes a template to a new document API. Use [mapped fragments](../../document-api.md#L1200), [timeline edits](../../document-api.md#L1330) and [approved file operations](../../document-api.md#L2662) separately. In PR005 count delivered notifications within one active hook, since change events can coalesce. In PR017 the command owns the preview. A Job can prepare inputs. In PR079 only the Job runs inference. In PR055–056 the synthetic passing cases require no people data. [People declarations](../../permissions.md#L1115) grant no retention or release.

## R8a counterexamples

| Row | Supported observation | Why the inert or wrong implementation fails |
|---|---|---|
| PR004 · b | [Insert](../../document-api.md#L1342) on an empty video track. Starts 33 and 37 put the clap on sequence frame 40 for offsets 7 and 3 frames. Refuse linked replacement regardless of lock. | A no-op leaves frame 40 empty. Placing at 40 misses both claps. Starting with an empty track avoids assuming an overwrite or preserved links. See F-06, `crates/edit/src/lib.rs:416` and F-08, `crates/engine/src/multicam.rs:363`. |
| PR032 · b,c | A [source-keyed placement](../../sdk.md#L2955) drives one raster flare. At source frames 12, 16 and 20 the added ring must move with the point. With fixed start, increasing In by 10 frames moves those observations to sequence frames 2, 6 and 10. | A pass-through never creates the ring. A stationary flare misses the 12 px moves. A sequence-keyed flare misses the shifted checks. Refuse external binding and the [EC-only draw](../../kinds.md#L1749). See F-03, `crates/project/src/track.rs:194–218` and F-15, `crates/render/src/vfx.rs:85`. |
| PR057 · b | [Read](../../sdk.md#L1059) a granted, co-timed greyscale clip at Source. Encode 1 m and 4 m by two agreed grey levels. Use focus keys on the effect clock. Swap depth values alone. | Identity retains 100% contrast on both planes. Uniform blur cannot meet the simultaneous 90% minimum and 40% maximum. A fixed side fails the swap. Refuse held or retimed peers. See [explicit depth](../../apps/filmcraft.md#L488) and `crates/project/src/track.rs:202–208`. |
| PR063 · b | On the two chronological cut ports, add a separate [Source layer read](../../kinds.md#L1740) with `media.read`. Replace the graphic at cut frame 4 of 8. Require recomputation and yellow changing to cyan only at the edge. | An ordinary wipe has no graphic dependency. A cache miss alone cannot change the required pixels. Refuse an unresolved layer or a third cut port. F-14, `crates/render/src/lib.rs:232` and F-15, `crates/render/src/vfx.rs:50–51` expose native boundaries. The indexed track read supplies no proof of an authorized Source layer. |

PR041 and PR046 were doubtful in R8a. PR041 now compares a noisy and clean fit on one test patch as well as variance, edge contrast and position. A profile-blind blur gives the same result twice. PR046 uses [exact source brackets](../../compute.md#L286) with weight (103 − 100) / (112 − 100) = 0.25. A dot moves from 20 to 32 px, so the expected position is 23 px. A fixed midpoint gives 26 px. The reverse offset is in `crates/project/src/track.rs:210–218`. Use the request before the native picture snap at `crates/render/src/lib.rs:708–714`. No remap curve is assumed.

## Ten weakest rows for the independent sample

Add ten random distinct IDs from the other 90. These are hypotheses about where a reviewer could break the case.

| ID | Try to break this condition |
|---|---|
| PR003 | Verify a mapped fragment can target the newly inserted B without routing or nested edits. |
| PR005 | Coalesce raw selection changes. Check counts against delivered notifications under one sequence scope at a time. |
| PR019 | Require independent editable graphic sources before insertion. A shared master could leak the override. |
| PR024 | Verify that existing cue anchors accept plain replacements and survive native burn at a nonzero display origin. |
| PR031 | Test active-child preview after reorder. A graph-wide preview with the flare hidden can look plausible. |
| PR046 | Distinguish exact reverse requests from already snapped decoder timestamps on irregular media. |
| PR057 | Confirm the proposed Source offer preserves the agreed greyscale values without a display transform. |
| PR063 | Inspect the third dependency separately from the two transition ports and ordinary track compositing. |
| PR079 | Compare the prepared synthetic harmonic across window boundaries. This says nothing about recovered speech quality. |
| PR085 | Require an independently decoded alpha-bearing software profile with program sound. The first writer may flatten alpha. |

## Validation

**Measured at 14:30 UTC on 13 December 2026.** Copied `docs/system` under `~/.cache/w6-1213/docs` and swapped only the FilmCraft join there. The first run also needed the sibling `docs/redesign/apps` inventory read by [products.rs:63](../../../../tools/xtask/src/products.rs#L63). Copied the redesign tree into scratch and reran both checks. No installed join changed.

| Check | Result |
|---|---|
| `cargo run -q -j 3 --manifest-path plugins-home/tools/xtask/Cargo.toml -- joins ~/.cache/w6-1213/docs` | Exit 0. 100 FilmCraft rows, 94 distinct operation and seam combinations, 0 repeated nulls. 60 missing operation occurrences across 55 rows, up from 53 across 49. |
| Same invocation with `-- seams ~/.cache/w6-1213/docs/system/plan/joins /home/ash/Projects/artCraft/work/plugin-system` | Exit 0. All 778 symbols verified across studies. |
| Independent comparison with installed TSV | 100 identical ordered IDs, 100 distinct null texts, 100 changed acceptance cells and no status changes. Input SHA-256 prefix `ca752e642b35`. Replacement `8e8b674c2df5`. |

**Unverified.** No guest, editor, writer, decoder, benchmark or hardware route ran. The structural checks cannot prove the fixture is executable or distinguish a plausible wrong render. No authoring or delivery grade advances here.

## Decisions by row

Every row is a rewrite. The class records the risk addressed, including preventive hardening of previously passing cells. It does not score all 100 inputs as defects. Following [R8a](R8a-review.md) and [R7](R7-records-review.md), **a** tests inert or input-ignoring behavior, **b** separates missing features from success, **c** checks operation and host eligibility, **d** checks native seams, clocks or authority, and **e** tests whether a blocked workflow can really be satisfied locally.

| ID | Class | Status | Reason |
|---|---|---|---|
| PR001 | a | partial | Check the chosen placement and both preset values, including undo. |
| PR002 | b | partial | A reviewed folder page supports import without an autonomous watcher. |
| PR003 | b | partial | Isolate flat reconstruction from inverse nesting and audio routing. |
| PR004 | b | partial | Place an unlinked take into clear space with a cue offset. Never invoke synchronized replacement. |
| PR005 | b | partial | Count admitted document events without assuming a clock for global idle time. |
| PR006 | b | partial | Restrict compensation to sampled frames and measure the rotated midpoint. |
| PR007 | d | host-only | Separate native still and paste actions from guest taps and image access. |
| PR008 | a | partial | Observe the action result and reject a disabled command with the same label. |
| PR009 | b | partial | Distinguish individual queue rows from changes to global output defaults. |
| PR010 | b | partial | Report the mapped note without claiming a new marker or deleting the original. |
| PR011 | b | partial | Score beat positions in a report without marker writes. |
| PR012 | a | paper | Check both scale and offset against two mirrored drags. |
| PR013 | c | paper | Read authored mask geometry. A contour constructor alone cannot read the tracked owner. |
| PR014 | a | partial | Measure a rescaled bounce and a separate same-span time map. |
| PR015 | b | partial | Test a microphone-based report without invoking camera switches. |
| PR016 | b | partial | Test the pause edit and zoom independently of chapter creation. |
| PR017 | c | paper | Bind preview to a command. Make the original cue end a failing value too. |
| PR018 | b | partial | Measure signed residuals without placing or stretching either take. |
| PR019 | b | partial | Generate once from distinct cues and reject refresh over an override. |
| PR020 | a | paper | Make the test distinguish a fitted template from an insertion at default timing. |
| PR021 | b | partial | Use a fresh transition on a known cut after trimming. Withhold arbitrary repair. |
| PR022 | a | paper | Reverse direction on asymmetric footage to expose a fixed pan. |
| PR023 | a | paper | Check the visual and sound edits together after preview, lock and undo. |
| PR024 | b | partial | Fill existing aligned cues and inspect host burn without assuming a cue constructor. |
| PR025 | b | partial | Inspect existing cue timing without inserting captions or claiming final ink bounds. |
| PR026 | b | partial | Flat title edits and protected ranges require no depth draw. |
| PR027 | b | partial | Select a whole text unit for motion alone. Its isolated ink is unavailable. |
| PR028 | a | paper | Calculate roll and crawl positions on cold seeks. |
| PR029 | b | partial | Use a manually rebaked path without promising live text attachment. |
| PR030 | b | partial | Change an authored end explicitly and reveal existing digit groups by opacity. |
| PR031 | a | paper | An isolated child must differ from the graph while retaining the published target. |
| PR032 | b,c | partial | Use one source-keyed track and a raster flare. Reject external binding and depth draws explicitly. |
| PR033 | b | partial | Separate four remote anchors plus one local read from a fifth remote anchor. |
| PR034 | a | paper | Perturb each side and the offset while holding the seed fixed. |
| PR035 | a | paper | Noncommuting arithmetic detects fixed order and leaked previews. |
| PR036 | a | paper | Separate a pointwise profile from the spatial grain pass and check the seed. |
| PR037 | a | paper | Compare two intensities and bypass so a constant neutral fill cannot pass. |
| PR038 | a | paper | Isolate spatial halation from grain and pointwise warmth. |
| PR039 | a | paper | Anchor the curve numerically above white in the selected space. |
| PR040 | a | paper | Check the actual knot and the untouched channel values after reopen. |
| PR041 | a | paper | Measure variance and edge retention. Change only the fitted noise profile too. |
| PR042 | b | partial | Keep manual colour selection separate from automatic skin identification. |
| PR043 | a | paper | Check motion and the first frame of the next shot against blanket exposure flattening. |
| PR044 | b | partial | Limit the solve to measured rows and fixed coverage. Withhold revised crop certification. |
| PR045 | a | paper | Pin rotation error and retain a moving seam marker to reject a static panorama. |
| PR046 | a,d | partial | Use the exact source request before picture snapping. Keep audio and span out of the picture map. |
| PR047 | a | paper | Require the correct pole mapping and shutter response against an ordinary blur. |
| PR048 | a | paper | Test true motion against isolated dirt and a persistent control mark. |
| PR049 | b | partial | Bound the partner to a same-clock Source layer without a stereo synchronizer. |
| PR050 | b | partial | Check single-cadence reconstruction before refusing double cadence. |
| PR051 | a | paper | A fill must inherit its surrounding colour without modifying valid pixels. |
| PR052 | a | paper | Quantify smoothing and protect the step on both sides. |
| PR054 | a | paper | Reference a known coverage and two backgrounds rather than any fractional alpha. |
| PR055 | b,d | partial | Use an admitted synthetic foreground model. Keep people data and unqualified models outside the pass. |
| PR056 | b,d | partial | Avoid transmitting face tracks to a raster plan. Keep a manual object-redaction subset. |
| PR057 | b | partial | Use an aligned depth image, declared units and effect keys. Swap only the depth donor. |
| PR058 | a | paper | Constrain streak orientation and energy through a tile seam. |
| PR059 | a | paper | Separate held source pixels from generator time and half-open cut progress. |
| PR060 | b | partial | Use explicit framing and dwell times without subject inference. |
| PR061 | a | paper | Prevent a solid neutral fill or tile-local balance from passing. |
| PR062 | a | paper | Measure moving spill on alpha and recomposite on two backgrounds. |
| PR063 | b | partial | Bind a static Source layer on the cut clock instead of a third transition port. |
| PR064 | a | paper | A uniform crossfade fails the directional edge and reverse check. |
| PR065 | d | paper | Make alignment and a single audio stream host fixtures. Vary the effect’s matte. |
| PR066 | a | paper | Check mirror order, a moving fold and actual incoming content. |
| PR067 | a | paper | Change the picked colour while positions remain fixed. |
| PR068 | a | paper | A plain cut can expose a changed grade. Check an independent keyed light term. |
| PR069 | a | paper | Distinguish edge synthesis from simply blending the two stripe images. |
| PR070 | a | paper | Use private projected labels and a depth swap without a host scene. |
| PR071 | a | paper | Vary spread and gain independently to reject a mere brightness change. |
| PR072 | d | paper | Keep the reference host-displayed and the pick on the bound image. |
| PR073 | a | paper | Separate the preview mask from protected writer pixels. |
| PR074 | a | paper | Test editable and fixed variants separately after reopening. |
| PR075 | b | partial | Use a bounded visual search on synthetic shots without a dual-modal index. |
| PR076 | b | partial | Use existing words on a separately supplied copy without automatic duplication. |
| PR077 | a | partial | Measure selective suppression across a split against an uninterrupted render. |
| PR078 | b | partial | Use known disjoint sample windows. No model must separate overlapping sound. |
| PR079 | b | partial | Use a bounded test graph and a reference signal. No speech-quality claim. |
| PR080 | a | paper | A fixed compressor fails the spectral change at equal level. |
| PR081 | a | partial | Specify dry impulse preservation, wet decay and the offline boundary. |
| PR082 | b | partial | Prove whole-file collection and relink on an existing copy. Withhold packet trimming. |
| PR083 | e | blocked | Keep the named decoder blocked. A generic RAW control cannot establish this format. |
| PR084 | b | partial | Use an admitted host-demuxed file and identity-bound relink. Exclude guest packet refill. |
| PR085 | b | partial | Use one approved program mix and an alpha-capable software slot. Reject arbitrary stems. |
| PR086 | b | partial | Validate one supported mux path independently of the named broadcast input and route. |
| PR087 | e | blocked | A graphics device offers no dedicated encoder. Require a visible refusal. |
| PR089 | e | blocked | A cached item cannot stand in for a new subscription result. |
| PR090 | e | blocked | Keep authenticated audition distinct from local preview playback. |
| PR091 | e | blocked | A thumbnail provides no authority to acquire the master. |
| PR092 | e | blocked | Changing sequences must never redirect an unavailable stem request. |
| PR093 | e | blocked | Check both trim identities on a refused licence request. |
| PR095 | e | blocked | Separate local proxy access from remote restoration and check-in. |
| PR096 | e | blocked | Reject managed subclip identity before a whole-master fallback. |
| PR097 | e | blocked | A local range report cannot certify remote cache or pin state. |
| PR098 | e | blocked | A cached derivative must not simulate a new remote result. |
| PR099 | e | blocked | Distinguish local drawing from remote submission. |
| PR100 | e | blocked | Keep the chosen edit distinct from a source-monitor fallback. |
| PR101 | a | paper | Constrain band suppression and stripe retention on decoded output after reverse. |
| PR102 | a | paper | A readable intermediate cannot prove final encoding. Verify a distinct deliverable and the last packet. |
| PR103 | a | paper | Require distinct source-word starts and inspect the corrected instance in written frames. |
