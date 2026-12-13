# RV1 · Revision 2 alignment

13 December 2026 · Source review and measured text checks · Starting tree `5407c90`

**The four chapters can align without reopening a decision.** All 16 Q1A passages matched.
I applied 14. The other two belong to files outside the write list. The live join inputs and validator changed
during the pass. With either set of inputs held fixed, these edits change zero output bytes.

This is a paper design. No SDK implementation, live profile, app, writer or delivery gate was qualified.
References below use the edited chapter lines unless marked original. No headings or operation names changed.

## 1. Chapter results

I compared [§8](../../revision-2.md#8-alignment-pass) and the four chapters' handoff entries with
[decisions](../../decisions.md), the [decision log](../README.md#decision-log), [limits](../../limits.md),
[SDK](../../sdk.md) and [AM2](AM2-applied.md). Existing work below distinguishes the earlier chapter
pass from AM2. I did not reapply either.

### [Engine](../../engine.md)

- **Changed** §§1, 6.6, 10.1–2, 11.4, 11.6 and 17. D109 keeps valid output for an open destination.
  Test equality at the CPU stop as well as either side. Name the cycle meter. Keep live web audio withheld
  under D160. The host reads ahead and copies scheduled intervals, with separate charging for onset and
  random pages. Show disk misses apart from CPU overload. Clarify desktop and web pool accounting and
  keep free capacity in trusted UI. §10.6 now states both helper thresholds at the recovery rule.
- **Changed** §§11.5, 14 and 17. D101 captures one numbered file per unit. D194 makes `--from-unit` a
  reporting choice. An uninterrupted loop cannot restart at a cursor in the middle of that loop.
  Test divergence before the selected unit. A recorded resume starts a fresh segment.
- **Changed** §3.2. Trace author layouts to the entry field and apply the index warning by scope.
  The manifest already had per-entry needs, layouts, models, model and pack, stream sets with slots,
  preload and fade, plus package licence and store (lines 314–350). §§7.1, 15 and 17 already assign
  descriptor execution to build, traps to C0123 and length to C0124. The descriptor gets
  `describe.elapsed` (1 s) and `describe.memory` (64 MiB).
- **Already present before AM2**. §6.6 names PCM or float WAV and AIFF variants and native FLAC,
  with frame-based pages, preload, requests, fills and active cursor limits. §8.1 carries all 12 SDK
  event variants including note end, choke, MIDI and ramp lengths. §17 now names the directional event
  cap at the split-block check. §§11.5–6 already give checkpoint outcomes, retirement, fresh resume,
  denormal reporting, software flushing, residency and helper substitution. Open 7, 8 and 10 are absent.
  §14 already uses `craft-ext run --capture`. §16 already limits automatic retry to an eligible preview.
- **AM2 preserved, 29 rows**. X41 covers the advisory device period, offline-first evidence and qualification.
  X4 covers the recorded Wasmtime replay configuration and capture contents. X10 covers finite-sample
  comparisons. X3, X23 and X30 retain their authority, reach and cache rules.
- **Left**. The handoff's D107 fault rule conflicts with D109 and X41. Do not restore it or promise a hard
  deadline. Web clocks, metering, page delivery, callback cost and residency still need target evidence.
  D120–121 and D162 retain the distinctions between a closed slot, retirement, overflow and lateness.
  No new decoder or live offer.

### [UI](../../ui.md)

- **Changed** §§1, 3.9, 4.6, 5.4–6, 8 and 9.7. Use explicit text conversion, page leases, typed viewer
  and bus taps, the SDK viewport accessor, snapped endpoints and the full surface hit. Distinguish
  `pick3d@1` from viewport mapping. An `io.preview` provider implements `FilePreview`. The host displays
  `Preview`. A command returns its page request as its last act. A later host call fails with `Busy`.
  Include clip-bound effects in the editor list. Show the peak and 99th percentile of cycle load.
  Only a trap or CPU stop causes a bypass notice. Count a stop at equality. Show disk misses separately.
- **Already present before AM2**. §8.1 has `cx.bound()`, `Bound::Draft`, `Bound::Placement` and
  `Bound::None`, separate page arguments and host-owned OK and Cancel. §§9 and 12.1 already cite
  `activity.age` (30 days) and `activity.records` (1,000 records per entry). T39 covers the meters.
  The §14.4 constructor, cursor, samples and snap modifiers agree with SDK §§3.1 and 5.13.
- **AM2 preserved, 10 rows**. X32 binds the displayed edit and its independent invalidation to commit.
  X33 protects trusted input and the host decision surface. Neither supplies the meter or retention rules.
- **Left**. No missing `ViewCx` or `ToolCx` method or tool registration spelling found. Checked all 33
  distinct `cx.` names across the chapter, including other contexts, then compared tool and view calls
  against SDK §§5.10, 5.12–13 and 7.4. The widget reference still describes preview controls
  `.compare`, `.linked`, `.tools`, `.orbit`, `Compare` and `Link::Viewer` without corresponding SDK
  declarations. Canvas `Feed`, `Interest` and mark styles are UI vocabulary. SDK §5.12 delegates drawing
  and layout to this chapter. I did not invent context methods for them. G-PHO-14 has no interactive
  page at the pointer. §5.6 records the docked panel route. X43 remains a proposal.

### [Persistence](../../persistence.md)

- **Changed** §§2–4, 9–10, 13–14 and 16. Q16 puts position in the native walk and identity in the frame.
  Count retained deletion keys, meter decoded author values and the full encoded map, name all three
  private conversion limits per changed channel and apply bag totals per document. Distinguish an open
  late result from a missed helper slot. Checked all 27 distinct limit names from limits §14.
- **Already present before AM2**. §4 lines 677, 697, 729 and 733–734 cover stale exact CAD and blocked
  rebuild, native decorations, applied bank programs, copied versus linked meshes and missing fonts.
  §14 lines 1584 and 1588 qualify the new DeckCraft package and PdfCraft sidecar and portable envelope.
- **AM2 preserved, one row**. X4 covers replay in §7. None of the fallback or carrier rows came from AM2.
- **Left**. D147 requires a distinct DeckCraft container. Adding a section to the old format would leave
  a legacy write path. Keep its refusal test. Actual native reader qualification remains outstanding.

### [SDK examples](../../sdk-examples.md)

- **Changed** (e)–(h), (k) and (l). Name the generated event fields and test two short calls that together
  overload one cycle. Bind the styled rewrite to evidence. Separate a distance from the Even keyword and
  test refusal of an oversized projection. Distinguish missing data from a gap in fresh data. Check an
  uninterrupted replay against a real pause and a bad cursor. Put the model substitution in Rust.
  Exercise non-placement bindings on the designer. Read the stream's output progress at unit rate.
- **Already present before AM2**. All twelve examples existed. (a)–(d) use the graph, shader, tile and
  temporal paths. (e) implements one `Audio` with inherited track channels. Only a fixed bus such as
  (l) takes explicit `Channels`. (f) respects the selected slice. (g) uses D45 and D81 questions,
  `#[derive(Projection)]` and `project::<Extent>()` for values. (g) and (j) pin editable handles before
  advancing. (j) writes names via `tx.set_many`. (h) already uses `JobEnd`, `common::OwnFrames`,
  `cx.data_state()`, a checkpoint loop and explicit non-ready failures before appending drift.
  (i) already uses `HitShape::rect`. (k) has the bound page, borrowed host preview and preset grid.
  (l) has the bank, stream slots, protected fade and separate instrument completion events.
- **AM2 preserved, three rows**. X23 leaves the halo to the host in (a). X32 protects delayed OK in (k).
- **Left**. X42's preset and file authority changes are pending. Do not infer approval from these examples.
  SDK syntax and names can be checked on paper. The proposed SDK is unavailable for type-checking.

## 2. Q1A and decisions

[AM1](AM1-amendments.md) exact matches after entity and line-break decoding, applied bottom-up by file.
Each applied replacement occurs once and its old text is absent. No text or decision conflicts.

| File | Applied | Held | Original AM1 targets |
|---|---:|---:|---|
| [Adapter](../../adapter.md) | 6 | 0 | 55, 543, 746, 779, 1628, 1774 |
| [Decisions](../../decisions.md) | 1 | 0 | 33, D25 |
| [Migration](../../migration.md) | 2 | 0 | 508, 944 |
| [Persistence](../../persistence.md) | 5 | 0 | 63, 107–109, 1450–1452, 1622–1625, 1698–1700 |
| [Spine](../../00-spine.md) | 0 | 1 | 396–397, AM1 line 36. Exact match, outside RV1 write list |
| [Roadmap](../../roadmap.md) | 0 | 1 | 69, AM1 line 249. Exact match, outside RV1 write list |
| **Total** | **14** | **2** | **16 matched, 0 conflicts** |

The six exact prose replacements over 120 columns retain AM1's supplied line breaks.
Outside the four chapters, only the nine authorized Q1A replacements were made.
All 146 AM2 replacements still occur once, including 70 across the seven edited files.
The seven files retain all 12 pending X42 passages and all three pending D1/S2 passages.

## 3. Names and limits

No new SDK operation, type, permission or limit. No join row affected by an operation rename.

### Literal SDK comparison

I extracted every single-backtick span outside fences, including non-identifiers. For each occurrence
I ran fixed-string grep against the entire SDK, including code and tables. Before editing, 20 of 74 spans
had no literal match. After editing, 12 of 80 spans (78 distinct spans total) have no literal match.
No remaining miss names an SDK operation or type.

| Original line | Original miss addressed | Matching definition or change |
|---|---|---|
| 420–421 | `Timed { offset, event }`, `Event::Param`, `Event::ParamRamp` | SDK §5.9.2 declares the fields and variants separately. Use their individual names in prose. |
| 492 | `para.text() == "teh cat"` | Separate the literal from the SDK call in §5.11. |
| 791–792 | `cx.services().flow(last, &frame)?.mean(region)?`, `displacement(cx, last, &frame)?` | SDK §7.8 uses different argument names. Show the local substitution as code beside the helper. |
| 792 | `Track::Ext`, `(Req<Inference>,)` | Use the declared associated type and requirement in SDK §§3.3 and 3.6. |
| 794 | `FrameSize::Longest(960)` | Cite the SDK §7.8 parameterized form. The fixture still requests 960 pixels. |

**All remaining literal misses** in the edited examples follow. Line numbers are one-based.

| Line | Span | Why retained |
|---:|---|---|
| 11 | `locales/en.toml` | Concrete locale file for SDK §8.3 |
| 76 | `soften` | Local entry ID |
| 796 | `--from-unit` | [Tooling §7](../../tooling.md#7-debugging), D194 |
| 831 | `MatMul` | [Compute §9](../../compute.md#inference-service) model operator |
| 832 | `[i mod 960, floor(i/960)]` | Fixture coordinates |
| 1094 | `shaders/vignette.wgsl` | Local shader path |
| 1113 | `vignette` | Local entry ID |
| 1116 | `number-items` | Local entry ID |
| 1234 | `ui.preview.thumb` | [Limits §17](../../limits.md#17-views-canvas-and-parameters), 256 lp |
| 1260 | `assets/bells.toml` | Local bank path |
| 1288 | `presets/bells/glass.toml` | Local preset path |
| 1288 | `presets/bells/brass.toml` | Local preset path |

### Fenced Rust cross-check

The inline comparison does not inspect the Rust inside fences. I also checked all 205 distinct method
spellings and qualified paths in those fences. The 23 method names absent as SDK words are standard
Rust. The 59 paths below lack a contiguous literal match in the SDK. These include declarations that
the SDK splits across a type and its members, generated parameter constants, example-local code and
Rust library calls. None requires a new SDK spelling.

| Kind | Name and every line in the example |
|---|---|
| Qualified paths | `math::hash2` · 203 |
| Qualified paths | `F32x4::new` · 218, 233 |
| Qualified paths | `I32x4::new` · 219 |
| Qualified paths | `I32x4::splat` · 221, 226 |
| Qualified paths | `simd::pixels_mut` · 223 |
| Qualified paths | `i64::from` · 225 |
| Qualified paths | `F32x4::splat` · 227, 228, 233 |
| Qualified paths | `simd::hash2` · 228 |
| Qualified paths | `Blend::Mix` · 260 |
| Qualified paths | `Blend::Nearest` · 299 |
| Qualified paths | `Blend::Flow` · 305 |
| Qualified paths | `TimeMap::Speed` · 315 |
| Qualified paths | `RetimeParams::SPEED` · 315 |
| Qualified paths | `Unit::Db` · 337, 345 |
| Qualified paths | `Unit::Seconds` · 341, 343 |
| Qualified paths | `Tail::None` · 382, 1429 |
| Qualified paths | `dsp::gain_to_db` · 396 |
| Qualified paths | `dsp::smoothing_coefficient` · 399 |
| Qualified paths | `Status::Continue` · 407, 1490 |
| Qualified paths | `Compressor::default` · 416 |
| Qualified paths | `char::is_whitespace` · 453 |
| Qualified paths | `char::is_alphanumeric` · 471 |
| Qualified paths | `DoubledWords::default` · 480 |
| Qualified paths | `text::RewritePiece::Replace` · 505 |
| Qualified paths | `text::RewritePiece::Keep` · 506 |
| Qualified paths | `Axis::Horizontal` · 525, 546, 616 |
| Qualified paths | `Axis::Vertical` · 547, 617 |
| Qualified paths | `Answer::Given` · 565, 580 |
| Qualified paths | `Answer::Cancelled` · 582 |
| Qualified paths | `DataState::Missing` · 687 |
| Qualified paths | `DataState::Stale` · 687 |
| Qualified paths | `DataState::Fresh` · 688 |
| Qualified paths | `Track::default` · 776 |
| Qualified paths | `TensorInput::frame` · 843, 844 |
| Qualified paths | `Phase::Begin` · 899 |
| Qualified paths | `Phase::Update` · 899 |
| Qualified paths | `Phase::Cancel` · 900 |
| Qualified paths | `Phase::Commit` · 901 |
| Qualified paths | `Space::Document` · 917 |
| Qualified paths | `f64::max` · 958 |
| Qualified paths | `Rect::new` · 962, 965 |
| Qualified paths | `Point2::new` · 964 |
| Qualified paths | `Ruler::default` · 992 |
| Qualified paths | `MeasurePanel::default` · 996 |
| Qualified paths | `DiffusionParams::RADIUS` · 1181, 1199, 1214 |
| Qualified paths | `PreviewSource::Placement` · 1183, 1201 |
| Qualified paths | `Overrides::none` · 1184, 1198 |
| Qualified paths | `Designer::default` · 1226 |
| Qualified paths | `FolderItem::File` · 1324 |
| Qualified paths | `Event::NoteEnd` · 1377, 1457, 1466 |
| Qualified paths | `u64::from` · 1383 |
| Qualified paths | `AudioLayout::instrument` · 1413 |
| Qualified paths | `Channels::Stereo` · 1413 |
| Qualified paths | `Event::NoteOff` · 1449 |
| Qualified paths | `Event::Choke` · 1449 |
| Qualified paths | `Event::NoteOn` · 1453 |
| Qualified paths | `u32::from` · 1455 |
| Qualified paths | `u16::from` · 1494 |
| Qualified paths | `Bells::default` · 1505 |
| Rust methods | `chunks_mut` · 224 |
| Rust methods | `iter_mut` · 395, 1486 |
| Rust methods | `split_inclusive` · 453 |
| Rust methods | `trim_end` · 454 |
| Rust methods | `chars` · 459, 471 |
| Rust methods | `eq_ignore_ascii_case` · 459 |
| Rust methods | `ends_with` · 471 |
| Rust methods | `then_some` · 472 |
| Rust methods | `into_iter` · 570, 1194 |
| Rust methods | `sort_by` · 605 |
| Rust methods | `total_cmp` · 605 |
| Rust methods | `unwrap_or_else` · 607 |
| Rust methods | `binary_search_by_key` · 695 |
| Rust methods | `ok` · 696 |
| Rust methods | `and_then` · 696 |
| Rust methods | `get_or_insert_with` · 726 |
| Rust methods | `saturating_sub` · 733 |
| Rust methods | `as_ref` · 749, 1450 |
| Rust methods | `checked_add` · 906 |
| Rust methods | `is_err` · 944, 1214, 1372, 1377, 1457, 1466 |
| Rust methods | `fold` · 958 |
| Rust methods | `is_none` · 1385 |
| Rust methods | `is_some_and` · 1450 |

A second word-level scan of all Rust fences, excluding strings, found 68 distinct identifier tokens
absent as whole words from the SDK. The 23 methods above plus the 45 below account for all of them.
`SPEED` is generated from the local speed parameter (SDK §4.1). The three `char` path components are
standard Rust. The other names belong to the examples.

| Token | Lines |
|---|---|
| `Axis` | 525, 526, 530, 544, 546, 547, 616, 617 |
| `BindBells` | 1309, 1311, 1317, 1506 |
| `CompressorParams` | 336, 361 |
| `DiffusionParams` | 1134, 1142, 1177, 1181, 1199, 1214 |
| `DistributeArgs` | 524, 554, 560 |
| `DoubledWords` | 439, 441, 447, 480 |
| `FADE` | 1361, 1386, 1394, 1414 |
| `GrainParams` | 174, 188 |
| `Horizontal` | 525, 533, 546, 616 |
| `MeasurePanel` | 930, 934, 940, 996 |
| `Mix` | 260, 269 |
| `Nearest` | 267, 299 |
| `NumberItems` | 1051, 1053, 1059, 1089 |
| `RetimeParams` | 257, 277, 315 |
| `SPEED` | 315 |
| `Soften` | 99, 101, 107, 120 |
| `StabiliseParams` | 664, 676, 720 |
| `Vertical` | 535, 547, 617 |
| `Vignette` | 1029, 1031, 1037, 1084 |
| `VignetteParams` | 1016, 1032 |
| `Voice` | 1345, 1356, 1469 |
| `animate` | 180, 202 |
| `article` | 501, 505 |
| `blended` | 304, 308 |
| `brass` | 1322, 1327, 1332 |
| `bright` | 52, 56 |
| `cell_x` | 227, 228 |
| `cell_y` | 221, 228 |
| `char` | 453, 471 |
| `detector` | 394, 396 |
| `dx` | 699, 701 |
| `dy` | 699, 701 |
| `glass` | 1321, 1326, 1332 |
| `intensity` | 28, 49, 59 |
| `is_alphanumeric` | 471 |
| `is_whitespace` | 453 |
| `last_id` | 870, 906, 908 |
| `last_start` | 456, 457, 463, 464 |
| `lengths` | 952, 954, 958, 959, 960 |
| `makeup` | 346, 392 |
| `near` | 291, 299, 300, 302, 303, 305, 306 |
| `outer` | 1022 |
| `quad_in` | 224, 229 |
| `quad_out` | 224, 229 |
| `reduction` | 352, 375, 398, 399, 400, 406, 411 |

## 4. Integration

- [Spine](../../00-spine.md) still needs the Q1A preservation bullet at original lines 396–397.
- [Roadmap](../../roadmap.md) still needs the Q1A Preserve row at original line 69.
- [SDK](../../sdk.md) delegates widget syntax to UI. Confirm preview modifiers there if the SDK reference
  is to list the widget methods too. No new context or pointer-page API assumed.

## 5. Checks and validator transcripts

- Measured the exact AM1 matches, protected AM2 replacements and pending texts. Compared headings to the
  originals and checked for withdrawn limit names, the obsolete replay command, `JobOutcome` and `Hit::rect`.
  No matches for those stale spellings. `git diff --check` passed on the seven edited chapters.
- Parsed 15 Rust fences with rustfmt, wrapping the two statement fragments in a function for parsing.
  Parsed seven TOML fences. Generated the specified 65,580-byte PCM files in memory. Both SHA-256 digests
  matched both bank programs in order. No guest execution, WGSL validation or Rust type check.
- Ran both required commands before and after. All four commands exited 0 with empty validator stderr.

```sh
cargo build --offline --manifest-path tools/xtask/Cargo.toml -j 3
tools/xtask/target/debug/xtask joins docs
```

**The live transcripts differ.** Concurrent commits `6b3904e`, `5335e49` and `54c81f6` installed join
rewrites and nine pending studies. Commit `c93d956` changed the validator and removed the
`acceptance_without_null` output column. Commit `101c614` checked host extensions and updated seven
studies. I changed no installed join or validator. No operation was renamed, so the set of affected
join rows due to renaming is empty.

I reproduced both runs with the same chapter edits as the only variable. I exported each committed
docs tree into scratch, ran its matching validator, overlaid just the seven chapters and ran it again.
For the original tree I built the original validator offline from its archived sources.
Each pair compared byte-for-byte equal with `cmp` and matched its corresponding live transcript below.

| Join and validator revision | Lines before and after RV1 | Bytes each | SHA-256 of both outputs |
|---|---:|---:|---|
| `5407c90` | 390 | 3,926 | `1f9422794b37865bca8f98ad36415edc6902170b80354c7867551e08699b5d07` |
| `101c614` | 777 | 7,265 | `b119c5c2a341ba5a0102c779ca76cec27b7219cea87d06c439a68088dfcbd182` |

### Before · `5407c90`

Build output

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.01s
```

Validator stdout

```text
study	rows	paper	partial	blocked	host-only	verified	missing_operations	acceptance_without_null	distinct_shapes	repeated_nulls
anicraft	pending
cadcraft	100	25	69	1	5	0	105	0	98	0
craft-anything	100	23	77	0	0	0	25	0	50	0
deckcraft	100	100	0	0	0	0	9	0	22	99
designcraft	100	0	98	2	0	0	57	0	97	0
effectcraft	100	41	54	5	0	0	74	0	93	0
figcraft	pending
filmcraft	pending
gridcraft	100	0	87	13	0	0	15	0	12	86
lightcraft	pending
loopcraft	100	97	0	3	0	0	9	0	16	0
mailcraft	100	0	64	36	0	0	38	0	6	64
materialcraft	pending
notecraft	100	9	89	1	1	0	45	0	93	0
pdfcraft	100	100	0	0	0	0	13	0	23	95
photocraft	pending
solidcraft	100	48	52	0	0	0	106	0	100	0
solidcraft-fusion	100	20	80	0	0	0	65	0	100	0
soundcraft	100	0	95	5	0	0	12	0	18	0
soundcraft-protools	100	0	94	6	0	0	18	0	17	0
stencilcraft	pending
texturecraft	pending
vectorcraft	pending
wordcraft	100	0	95	0	5	0	31	0	85	0
seam	cases
SC-16	187
SC-03	146
SC-08	140
SC-02	127
E-01	100
E-02	100
GC-02	100
GC-09	100
MA-01	100
MA-08	98
E-04	96
E-05	96
CC-04	89
E-06	87
DC-02	79
SC-07	78
MA-03	75
WC-01	75
E-15	74
SC-01	74
SO-06	71
SC-12	68
GC-07	65
WC-03	65
CA-24	62
E-03	61
GC-08	60
MA-04	59
E-09	54
SO-02	54
SO-117	54
E-08	53
E-13	53
E-14	53
DC-01	52
E-11	52
DC-06	51
E-18	51
E-23	51
SC-09	51
E-10	49
E-12	49
SC-14	46
GC-05	44
SO-05	43
GC-04	41
NC-02	41
NC-17	41
MA-05	39
SC-05	38
SO-08	38
DC-03	37
SC-04	37
SC-06	35
WC-09	34
E-16	33
DC-04	31
MA-07	31
SO-28	30
WC-02	30
WC-04	30
SO-01	29
SO-04	29
E-32	28
E-07	27
MA-02	27
SC-11	27
DC-05	25
MA-06	25
CA-29	24
CC-14	24
DC-17	24
E-20	24
GC-01	24
SC-15	24
WC-07	24
NC-25	23
DC-14	22
WC-08	22
CA-11	21
CA-20	21
DC-07	20
E-19	20
GC-12	20
CA-25	19
DC-13	19
E-21	19
E-25	19
SO-31	19
SO-34	19
CA-05	18
E-37	18
SO-32	18
DC-20	17
NC-16	17
SC-13	17
SO-112	17
WC-24	17
CC-25	16
SO-30	16
WC-06	16
DC-11	15
DC-16	15
NC-10	15
SO-17	15
WC-10	15
CA-10	14
CC-42	14
DC-15	14
DC-18	14
E-24	14
E-33	14
NC-37	14
WC-15	14
WC-16	14
CC-43	13
DC-12	13
DC-21	13
GC-10	13
NC-03	13
SO-22	13
CC-01	12
CC-15	12
CC-22	12
CC-27	12
CC-34	12
DC-10	12
E-22	12
E-34	12
E-38	12
SO-27	12
SO-46	12
SO-85	12
DC-09	11
SO-33	11
WC-05	11
WC-14	11
WC-17	11
WC-21	11
CC-35	10
E-17	10
E-27	10
GC-14	10
SO-11	10
SO-38	10
SO-42	10
SO-73	10
CA-21	9
CC-06	9
CC-18	9
E-35	9
E-36	9
GC-03	9
GC-06	9
GC-13	9
CA-19	8
CC-33	8
NC-04	8
NC-18	8
SC-10	8
SO-07	8
SO-29	8
SO-84	8
CA-08	7
DC-22	7
E-30	7
SO-45	7
SO-47	7
SO-52	7
SO-62	7
WC-18	7
CC-23	6
DC-24	6
DC-26	6
E-39	6
E-40	6
NC-11	6
NC-23	6
NC-24	6
SO-51	6
SO-59	6
WC-11	6
WC-23	6
CA-18	5
CC-21	5
DC-19	5
DC-25	5
DC-27	5
DC-31	5
E-28	5
E-31	5
NC-01	5
NC-19	5
SO-101	5
SO-102	5
SO-104	5
SO-105	5
SO-21	5
SO-23	5
SO-25	5
SO-39	5
SO-53	5
SO-56	5
SO-64	5
SO-80	5
CA-12	4
CC-05	4
CC-12	4
CC-17	4
CC-19	4
CC-29	4
CC-30	4
CC-36	4
CC-38	4
DC-30	4
NC-22	4
NC-29	4
NC-31	4
NC-34	4
SO-118	4
SO-58	4
SO-65	4
SO-77	4
SO-89	4
WC-12	4
CA-02	3
CC-02	3
CC-03	3
CC-08	3
CC-11	3
CC-26	3
CC-31	3
CC-37	3
DC-29	3
E-26	3
E-29	3
NC-09	3
NC-13	3
NC-14	3
NC-21	3
SO-103	3
SO-106	3
SO-19	3
SO-26	3
SO-37	3
SO-41	3
SO-43	3
SO-48	3
SO-54	3
SO-55	3
SO-57	3
SO-81	3
SO-90	3
WC-13	3
WC-19	3
WC-20	3
WC-22	3
CC-07	2
CC-09	2
CC-13	2
CC-20	2
CC-28	2
CC-39	2
CC-40	2
CC-41	2
DC-23	2
DC-28	2
DC-32	2
DC-33	2
E-41	2
NC-05	2
NC-12	2
NC-15	2
NC-26	2
NC-38	2
NC-39	2
SO-03	2
SO-111	2
SO-113	2
SO-116	2
SO-120	2
SO-121	2
SO-18	2
SO-20	2
SO-49	2
SO-50	2
SO-60	2
SO-61	2
SO-68	2
SO-70	2
SO-76	2
SO-88	2
SO-92	2
SO-95	2
SO-96	2
SO-97	2
SO-99	2
CA-03	1
CA-22	1
CA-27	1
CA-28	1
CA-30	1
CA-31	1
CC-16	1
CC-24	1
CC-32	1
CC-44	1
DC-08	1
DC-34	1
DC-35	1
DK-01	1
DK-02	1
DK-03	1
E-42	1
NC-07	1
NC-20	1
NC-32	1
NC-33	1
NC-35	1
NC-36	1
NC-40	1
NC-41	1
PD-01	1
PD-02	1
PD-03	1
PD-04	1
PD-05	1
SO-09	1
SO-100	1
SO-107	1
SO-108	1
SO-109	1
SO-110	1
SO-114	1
SO-115	1
SO-119	1
SO-12	1
SO-122	1
SO-15	1
SO-16	1
SO-24	1
SO-35	1
SO-36	1
SO-40	1
SO-44	1
SO-63	1
SO-66	1
SO-67	1
SO-69	1
SO-71	1
SO-72	1
SO-74	1
SO-75	1
SO-78	1
SO-79	1
SO-82	1
SO-83	1
SO-86	1
SO-87	1
SO-91	1
SO-93	1
SO-94	1
SO-98	1
WC-25	1
```

### After · `101c614`

Build output

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.00s
```

Validator stdout

```text
study	rows	paper	partial	blocked	host-only	verified	missing_operations	distinct_shapes	repeated_nulls
anicraft	100	35	63	2	0	0	51	79	0
cadcraft	100	25	69	1	5	0	110	98	0
craft-anything	100	23	77	0	0	0	25	50	0
deckcraft	100	97	0	0	3	0	77	88	0
designcraft	100	0	98	2	0	0	57	97	0
effectcraft	100	41	54	5	0	0	74	93	0
figcraft	100	50	50	0	0	0	21	92	0
filmcraft	100	42	44	13	1	0	53	94	0
gridcraft	100	0	76	24	0	0	104	100	0
lightcraft	100	55	38	3	4	0	43	91	0
loopcraft	100	97	0	3	0	0	9	16	0
mailcraft	100	0	47	53	0	0	126	100	0
materialcraft	100	76	18	5	1	0	20	83	0
notecraft	100	9	89	1	1	0	45	93	0
pdfcraft	100	95	0	0	5	0	71	90	0
photocraft	100	53	42	2	3	0	27	88	0
solidcraft	100	48	52	0	0	0	106	100	0
solidcraft-fusion	100	20	80	0	0	0	65	100	0
soundcraft	100	0	95	5	0	0	12	18	0
soundcraft-protools	100	0	94	6	0	0	19	18	0
stencilcraft	100	44	56	0	0	0	53	80	0
texturecraft	100	62	27	11	0	0	41	86	0
vectorcraft	100	55	43	2	0	0	32	82	0
wordcraft	100	0	95	0	5	0	31	85	0
seam	cases
SC-16	187
SC-03	145
SC-08	141
SC-02	127
E-01	100
E-02	100
E-04	96
E-05	96
LC-01	90
CC-04	89
TC-01	89
E-06	87
MC-04	84
GC-04	83
MC-01	83
MC-09	83
MC-06	81
MC-03	80
MC-05	80
DC-02	79
TC-02	79
FG-01	78
MC-15	77
MC-16	77
SC-07	77
MC-10	76
ST-01	76
WC-01	75
AC-03	74
E-15	74
SC-01	73
SO-06	71
TC-03	71
TC-06	71
FG-04	68
TC-05	68
PC-05	67
SC-12	67
VC-15	66
AC-01	65
FG-03	65
WC-03	65
AC-06	64
MC-02	63
TC-07	63
CA-24	62
E-03	61
FG-02	61
PC-13	61
VC-03	60
F-27	57
GC-15	57
PC-06	57
E-09	54
SO-02	54
SO-117	54
E-08	53
E-13	53
E-14	53
PD-01	53
AC-02	52
DC-01	52
E-11	52
ST-07	52
DC-06	51
E-18	51
E-23	51
PC-02	51
SC-09	51
TC-04	51
LC-03	50
PC-01	50
E-10	49
E-12	49
F-03	49
GC-43	47
LC-02	47
LC-04	47
SC-14	45
GC-08	43
MA-01	43
PC-04	43
PD-06	43
SO-05	43
NC-02	41
NC-17	41
ST-06	41
ST-09	41
FG-07	40
VC-08	40
AC-07	39
ST-03	39
F-02	38
F-11	38
LC-10	38
SC-05	38
SO-08	38
AC-08	37
DC-03	37
SC-04	37
LC-09	36
ST-10	36
LC-13	35
MC-14	35
SC-06	35
F-25	34
WC-09	34
E-16	33
PC-03	32
ST-02	32
DC-04	31
SO-28	30
WC-02	30
WC-04	30
DK-04	29
MC-29	29
SO-01	29
SO-04	29
VC-02	29
AC-09	28
E-32	28
GC-07	28
LC-14	28
MC-17	28
AC-15	27
AC-19	27
E-07	27
F-05	27
F-12	27
PC-20	27
SC-11	27
ST-05	27
FG-06	26
MA-05	26
TC-23	26
DC-05	25
F-16	25
GC-24	25
MC-18	25
PC-15	25
SC-15	25
TC-08	25
CA-29	24
CC-14	24
DC-17	24
E-20	24
GC-02	24
MA-06	24
WC-07	24
AC-05	23
LC-18	23
MC-24	23
NC-25	23
VC-01	23
DC-14	22
F-35	22
FG-21	22
GC-01	22
LC-07	22
MA-26	22
WC-08	22
AC-23	21
CA-11	21
CA-20	21
FG-29	21
GC-16	21
MC-12	21
MC-30	21
DC-07	20
E-19	20
F-10	20
F-34	20
FG-18	20
LC-22	20
ST-11	20
ST-22	20
CA-25	19
DC-13	19
DK-09	19
E-21	19
E-25	19
FG-09	19
FG-14	19
LC-06	19
MC-33	19
SO-31	19
SO-34	19
ST-23	19
VC-09	19
VC-16	19
AC-21	18
CA-05	18
E-37	18
F-15	18
F-21	18
FG-08	18
LC-08	18
MA-29	18
PC-19	18
SO-32	18
TC-12	18
VC-06	18
DC-20	17
FG-05	17
GC-23	17
LC-15	17
LC-21	17
MA-02	17
MA-04	17
NC-16	17
SC-13	17
SO-112	17
ST-04	17
WC-24	17
CC-25	16
DK-01	16
DK-05	16
F-04	16
FG-15	16
FG-25	16
GC-03	16
LC-05	16
MA-09	16
MC-20	16
SO-30	16
ST-08	16
ST-24	16
VC-07	16
VC-10	16
WC-06	16
DC-11	15
DC-16	15
DK-12	15
F-36	15
FG-24	15
FG-28	15
GC-06	15
MA-08	15
MA-10	15
MA-12	15
NC-10	15
PC-23	15
PC-27	15
SO-17	15
WC-10	15
AC-14	14
AC-20	14
AC-26	14
CA-10	14
CC-42	14
DC-15	14
DC-18	14
DK-08	14
E-24	14
E-33	14
FG-23	14
GC-13	14
GC-14	14
GC-19	14
LC-19	14
LC-24	14
MA-32	14
NC-37	14
PC-17	14
PC-18	14
TC-09	14
VC-04	14
WC-15	14
WC-16	14
CC-43	13
DC-12	13
DC-21	13
F-18	13
F-44	13
FG-19	13
GC-29	13
MC-25	13
NC-03	13
PD-16	13
SO-22	13
CC-01	12
CC-15	12
CC-22	12
CC-27	12
CC-34	12
DC-10	12
DK-06	12
E-22	12
E-34	12
E-38	12
FG-27	12
GC-28	12
GC-53	12
LC-23	12
MC-08	12
PD-24	12
SO-27	12
SO-46	12
SO-85	12
TC-11	12
TC-19	12
TC-21	12
TC-22	12
TC-25	12
VC-20	12
AC-18	11
AC-25	11
DC-09	11
F-13	11
FG-11	11
MC-11	11
MC-19	11
MC-26	11
PD-13	11
SO-33	11
ST-26	11
VC-23	11
WC-05	11
WC-14	11
WC-17	11
WC-21	11
CC-35	10
E-17	10
E-27	10
F-14	10
F-37	10
FG-26	10
GC-27	10
MA-13	10
MA-14	10
MC-27	10
MC-31	10
PD-07	10
SO-11	10
SO-38	10
SO-42	10
SO-73	10
ST-18	10
ST-25	10
TC-20	10
TC-24	10
VC-18	10
VC-19	10
AC-04	9
AC-17	9
AC-22	9
CA-21	9
CC-06	9
CC-18	9
E-35	9
E-36	9
F-23	9
F-29	9
FG-10	9
FG-12	9
FG-17	9
GC-09	9
GC-18	9
LC-11	9
LC-25	9
ST-20	9
ST-27	9
CA-19	8
CC-33	8
F-22	8
F-45	8
FG-22	8
GC-31	8
LC-20	8
MA-37	8
MA-40	8
NC-04	8
NC-18	8
PC-10	8
PC-22	8
SC-10	8
SO-07	8
SO-29	8
SO-84	8
ST-14	8
VC-17	8
VC-21	8
AC-13	7
AC-27	7
CA-08	7
DC-22	7
E-30	7
F-06	7
F-26	7
F-38	7
GC-05	7
GC-25	7
GC-39	7
GC-51	7
GC-54	7
LC-12	7
MA-03	7
MA-07	7
MA-17	7
MA-18	7
MA-25	7
PC-16	7
PC-28	7
SO-45	7
SO-47	7
SO-52	7
SO-62	7
ST-12	7
VC-13	7
VC-14	7
VC-24	7
WC-18	7
AC-28	6
CC-23	6
DC-24	6
DC-26	6
DK-10	6
DK-15	6
E-39	6
E-40	6
FG-20	6
GC-12	6
GC-32	6
GC-46	6
MA-15	6
NC-11	6
NC-23	6
NC-24	6
PD-08	6
PD-09	6
PD-27	6
SO-51	6
SO-59	6
ST-17	6
ST-19	6
TC-17	6
VC-12	6
WC-11	6
WC-23	6
CA-18	5
CC-21	5
DC-19	5
DC-25	5
DC-27	5
DC-31	5
DK-07	5
DK-16	5
E-28	5
E-31	5
F-46	5
FG-13	5
FG-16	5
GC-36	5
LC-16	5
MA-23	5
MA-27	5
MA-33	5
MA-34	5
MA-35	5
MA-44	5
MC-23	5
MC-28	5
NC-01	5
NC-19	5
PC-11	5
PC-21	5
PC-24	5
PD-26	5
SO-101	5
SO-102	5
SO-104	5
SO-105	5
SO-21	5
SO-23	5
SO-25	5
SO-39	5
SO-53	5
SO-56	5
SO-64	5
SO-80	5
ST-21	5
ST-28	5
ST-29	5
TC-18	5
AC-24	4
CA-12	4
CC-05	4
CC-12	4
CC-17	4
CC-19	4
CC-29	4
CC-30	4
CC-36	4
CC-38	4
DC-30	4
F-09	4
F-19	4
F-20	4
F-28	4
GC-22	4
GC-30	4
GC-47	4
GC-48	4
LC-17	4
LC-26	4
MA-11	4
MA-19	4
MA-20	4
MA-38	4
MA-39	4
MC-07	4
MC-21	4
MC-32	4
MC-34	4
NC-22	4
NC-29	4
NC-31	4
NC-34	4
PC-09	4
PD-02	4
PD-03	4
PD-04	4
PD-05	4
PD-25	4
SO-118	4
SO-58	4
SO-65	4
SO-77	4
SO-89	4
TC-26	4
VC-11	4
VC-25	4
WC-12	4
CA-02	3
CC-02	3
CC-03	3
CC-08	3
CC-11	3
CC-26	3
CC-31	3
CC-37	3
DC-29	3
DK-11	3
DK-14	3
E-26	3
E-29	3
F-07	3
F-08	3
F-30	3
F-33	3
F-39	3
GC-33	3
GC-35	3
GC-38	3
GC-45	3
MA-24	3
MA-30	3
MA-42	3
MC-22	3
NC-09	3
NC-13	3
NC-14	3
NC-21	3
PC-08	3
PC-12	3
PC-14	3
PC-25	3
PD-10	3
PD-11	3
PD-21	3
SO-103	3
SO-106	3
SO-19	3
SO-26	3
SO-37	3
SO-41	3
SO-43	3
SO-48	3
SO-54	3
SO-55	3
SO-57	3
SO-81	3
SO-90	3
ST-13	3
TC-10	3
TC-13	3
TC-15	3
WC-13	3
WC-19	3
WC-20	3
WC-22	3
AC-10	2
AC-11	2
AC-16	2
CC-07	2
CC-09	2
CC-13	2
CC-20	2
CC-28	2
CC-39	2
CC-40	2
CC-41	2
DC-23	2
DC-28	2
DC-32	2
DC-33	2
E-41	2
F-17	2
F-31	2
GC-11	2
GC-20	2
GC-21	2
GC-34	2
GC-40	2
GC-42	2
GC-50	2
MA-22	2
MA-36	2
MC-13	2
NC-05	2
NC-12	2
NC-15	2
NC-26	2
NC-38	2
NC-39	2
PC-07	2
PC-26	2
PD-12	2
PD-14	2
PD-15	2
PD-19	2
PD-20	2
SO-03	2
SO-111	2
SO-113	2
SO-116	2
SO-120	2
SO-121	2
SO-18	2
SO-20	2
SO-49	2
SO-50	2
SO-60	2
SO-61	2
SO-68	2
SO-70	2
SO-76	2
SO-88	2
SO-92	2
SO-95	2
SO-96	2
SO-97	2
SO-99	2
ST-16	2
TC-16	2
AC-12	1
CA-03	1
CA-22	1
CA-27	1
CA-28	1
CA-30	1
CA-31	1
CC-16	1
CC-24	1
CC-32	1
CC-44	1
DC-08	1
DC-34	1
DC-35	1
DK-02	1
DK-03	1
DK-13	1
E-42	1
F-40	1
F-41	1
F-43	1
GC-17	1
GC-26	1
GC-37	1
GC-41	1
GC-44	1
GC-49	1
GC-52	1
LC-27	1
MA-16	1
MA-21	1
MA-28	1
MA-31	1
MA-41	1
MA-43	1
NC-07	1
NC-20	1
NC-32	1
NC-33	1
NC-35	1
NC-36	1
NC-40	1
NC-41	1
PD-17	1
PD-18	1
PD-22	1
PD-23	1
PD-28	1
PD-29	1
PD-30	1
PD-31	1
PD-32	1
SC-17	1
SC-18	1
SC-19	1
SO-09	1
SO-100	1
SO-107	1
SO-108	1
SO-109	1
SO-110	1
SO-114	1
SO-115	1
SO-119	1
SO-12	1
SO-122	1
SO-15	1
SO-16	1
SO-24	1
SO-35	1
SO-36	1
SO-40	1
SO-44	1
SO-63	1
SO-66	1
SO-67	1
SO-69	1
SO-71	1
SO-72	1
SO-74	1
SO-75	1
SO-78	1
SO-79	1
SO-82	1
SO-83	1
SO-86	1
SO-87	1
SO-91	1
SO-93	1
SO-94	1
SO-98	1
ST-15	1
TC-14	1
VC-05	1
VC-22	1
WC-25	1
```
