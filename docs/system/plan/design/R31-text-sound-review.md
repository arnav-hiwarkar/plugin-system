# R31 · Review of the text and sound chapters

> **Integrator note (Fable, 15 December 2026).** Task R31, returned by 08:12 UTC. Independent review of
> [D31](D31-text-type.md) and [D32](D32-sound-timed-data.md), revision 1. All twelve break attempts found defects.
> Both chapters were revised; see [R31b](R31b-text-sound-r2-recheck.md). **Delivered, not accepted.** Findings are
> tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R31 · pins confirmed by command before reading: plugins-effectcraft `212e73e0a0af`,
plugins-filmcraft `9a5b06ca4b9f`, plugins-photocraft `f488dbacd4bb`, plugins-soundcraft `5497ed5a0b3b`, wordcraft
`26fd9123a6e3`; committed design docs from plugins-home `design/three-editor/medium-ed2af48` (`ed2af48d7617`:
D04-contract.md, D15-ui-session.md, cases.tsv); drafts D31, D32, D36a, D36b, R36, D37, D38, D13a, D24 from the w4
draft folder. Opus Medium independent review; source reading only. Nothing was built or run. Labels: **(count)**
counted here, **(arith)** computed here from printed inputs, **(est)** judged. The chapters cite design docs at
plugins-home `931edee`; this review read D04, D15 and cases.tsv at `ed2af48` instead and did not open `931edee`.

## 1. Citations

**Method.** Every full-form app citation (`plugins-<app>/<path>:<line>`, craft-libs included, plugins-home docs
excluded) was listed in reading order: D31 has 93 (count), D32 has 101 (count). D31: every 4th from the 1st
(1st, 5th, …, 77th); D32: every 5th from the 1st (1st, 6th, …, 96th). One duplicate in each sample was replaced by
the next new citation (D31 65th → 66th; D32 86th → 97th). Each line was opened at the pin; "exact" means the
cited line is the claimed item or the first line of its declaration, "moved" means the item is within 3 lines.

### 1.1 D31 (20 opened: 20 exact, 0 moved, 0 wrong)

| # | Citation | Result |
|---|---|---|
| 1 | `plugins-effectcraft/crates/text/Cargo.toml:15` | exact (font-table comment, skrifa follows) |
| 2 | `plugins-effectcraft/crates/text/src/layout.rs:1259` | exact (`char_forms`; `fallback_for` per char at :1265) |
| 3 | `plugins-effectcraft/crates/text/src/layout.rs:1` | exact |
| 4 | `plugins-effectcraft/crates/render/src/text.rs:520` | exact (`substitute`) |
| 5 | `plugins-effectcraft/crates/render/src/text.rs:1` | exact |
| 6 | `plugins-effectcraft/crates/engine/src/cmd/text_anim.rs:455` | exact (command list; name at :457) |
| 7 | `plugins-effectcraft/crates/engine/src/cmd/layer/contents.rs:296` | exact (`text/sourceText`) |
| 8 | `plugins-filmcraft/crates/text/src/layout.rs:364` | exact (direction, `vert`) |
| 9 | `plugins-filmcraft/crates/text/src/raster.rs:1` | exact |
| 10 | `plugins-filmcraft/crates/project/src/vtransition.rs:323` | exact (`text_animator`) |
| 11 | `plugins-filmcraft/crates/captions/src/burn.rs:116` | exact (`render_caption`) |
| 12 | `plugins-filmcraft/crates/engine/src/graphic_templates.rs:12` | exact (`graphics.setCharStyle`) |
| 13 | `plugins-photocraft/crates/text/src/color_glyphs.rs:1` | exact |
| 14 | `plugins-photocraft/crates/text/src/layout.rs:88` | exact (`PlacedGlyph`; byte ranges are `:143`, in the second range) |
| 15 | `plugins-photocraft/crates/text/src/lib.rs:184` | exact (`render_layer` replaces the cache) |
| 16 | `plugins-craft-libs/crates/font-catalog/src/embedding.rs:22` @a7dccb62 | exact (`subset_embedding`) |
| 17 | `plugins-photocraft/crates/io/src/pdf/text.rs:56` | exact (`outlines_permitted`) |
| 18 | `plugins-filmcraft/crates/text/src/layout.rs:240` | exact (`missing_font`) |
| 19 | `plugins-filmcraft/crates/project/src/graphic.rs:370` | exact (`eval_layer`) |
| 20 | `plugins-filmcraft/crates/project/src/graphic.rs:275` | exact (`TextProps`) |

The lines are right, but a claim drawn from 16 and 17 is not. D31 §4.1 says the `fonts.read` gate "reuses"
`subset_embedding` *and* the PhotoCraft PDF rule. These are two different implementations: skrifa with a
`glyf`/`loca`/`head` test, and `ttf_parser` permissions. `subset_embedding` returns `NotTrueType` for every CFF
OpenType face (`embedding.rs:23-25` @a7dccb62), so the gate has no answer for most `.otf` files.

### 1.2 D32 (20 opened: 17 exact, 3 moved, 0 wrong)

| # | Citation | Result |
|---|---|---|
| 1 | `plugins-filmcraft/apps/filmcraft/src/audio.rs:1` | exact |
| 2 | `plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:20` | exact (`LEAD_S`; `BLOCK_FRAMES` :22) |
| 3 | `plugins-filmcraft/crates/render/src/mixer.rs:31` | exact (2 or 6 channels) |
| 4 | `plugins-filmcraft/crates/render/src/mixer.rs:569` | moved: `filter_map` is at :571 (`build_state` at :569) |
| 5 | `plugins-filmcraft/crates/render/src/mixer.rs:62` | exact (`PARAM_BLOCK`) |
| 6 | `plugins-filmcraft/crates/render/src/audio_fx.rs:369` | exact (media time on the grid) |
| 7 | `plugins-filmcraft/crates/export/src/audio_out.rs:236` | exact |
| 8 | `plugins-filmcraft/crates/export/src/mix_store.rs:1` | exact |
| 9 | `plugins-filmcraft/crates/engine/src/remix.rs:1` | exact |
| 10 | `plugins-filmcraft/crates/engine/src/settings/schema.rs:528` | exact (`.cfa`/`.pek`) |
| 11 | `plugins-filmcraft/crates/project/src/caption.rs:3` | exact |
| 12 | `plugins-filmcraft/crates/export/src/format.rs:376` | exact (sidecar field at :377) |
| 13 | `plugins-filmcraft/crates/engine/src/transcript.rs:7` | moved: `Transcriber` text starts at :9 |
| 14 | `plugins-effectcraft/crates/effects/src/audio_fx.rs:214` | exact (`preroll`; compressor `.min(10.0)`) |
| 15 | `plugins-effectcraft/crates/effects/src/generate3/audio.rs:147` | exact (`marks_plan`) |
| 16 | `plugins-filmcraft/crates/render/src/mixer.rs:932` | exact (state found by `next_out`) |
| 17 | `plugins-filmcraft/crates/render/src/mixer.rs:19` | exact (content time) |
| 18 | `plugins-effectcraft/crates/ui-egui/src/audio.rs:195` | exact (`BLOCK = 1024`) |
| 19 | `plugins-filmcraft/crates/render/src/mixer.rs:673` | exact (`run_inserts`) |
| 20 | `plugins-effectcraft/crates/render/src/audio.rs:292` | moved: `layer_audio` is at :293 |

Arithmetic check. D32 §2.3 says EC's 10 s compressor costs "470.8" blocks of work per block. The correct value is
(480,000 + 1,024) / 1,024 = 469.75 (arith). The 4 s reverb value, 188.5, is right (arith). All of D32's
F1–F6 values and §2.1–2.2 figures recomputed within rounding. One exception: "about 2.4 Mflop" recomputes as
141 × 1,025 × 2 × 8 = 2,312,400 flop (arith), within the stated estimate. All of D31's §3 sizes and F1–F4 values
recomputed. This includes F3's overflow onset at t = 1.0333 / 1.6 = 0.6458 s and F2's four order rows (arith).

## 2. D31 · six break attempts

The base design is D31 §2.2's rules 1–6 plus the five kinds in §3. "Survives" means the unit key and its saved
per-unit data stay attached to the same visible grapheme.

**B1 · Per-character effect over "Ệ" (e + U+0323 + U+0302) and 👨🏽‍👩🏽‍👧🏽‍👦🏽.** Under rule 1 both
are one grapheme each, keyed by the first code point. **Identity survives.** Two parts break:
- **Drawing today.** EC picks a face per code point (`plugins-effectcraft/crates/text/src/layout.rs:1265`).
  Characters that are "blank by nature" count as covered by any face that maps them
  (`plugins-effectcraft/crates/text/src/fonts.rs:1018-1021`), so a ZWJ stays in the primary face. Items split when
  the face changes (`layout.rs:1289-1291`), so the ZWJ sequence is shaped as three or more separate emoji
  (inferred, not run). D31's grapheme-fallback change fixes this. Its deciding test names only the Devanagari ZWJ
  fixture; it needs an emoji ZWJ fixture as well.
- **Contract limits.** `substitute ≤ 8 code points` (§3.1) cannot hold this one grapheme, which is 4 people +
  4 modifiers + 3 ZWJ = 11 code points (count). Kind (d) `glyphs@1` offers "outlines or an SDF". A COLR or bitmap
  emoji has neither as a coloured whole. PC draws COLR v0/v1 paint graphs
  (`plugins-photocraft/crates/text/src/color_glyphs.rs:1`).
  A grep of EC `crates/text/src` and `crates/render/src/text.rs` and FC `crates/text/src` finds colour terms only in
  EC's coverage test (count: 2 lines). So a (d) bevel or glow over emoji has no defined input.

**Same plugin in three editors?** (a) on EC titles: yes. FC graphic text: only after FC gains per-glyph drawing
(§5.2). **FC captions: no.** Captions are laid out and rasterised whole by `render_caption`
(`plugins-filmcraft/crates/captions/src/burn.rs:116`). D31 binds (a) only to graphic text layers. Animated
captions are D32's styler, which is a `raster.generator` reading `cues@1` and drawing through `shape`. That is a
second code path. PC: (a) runs at t = 0 only. Result: **two code paths, three editors.**

**B2 · The user types while a plugin holds keys.**
- **Modifier, kind (a): survives.** Rule 3 keeps keys while the first code point survives.
- **Deleting a unit's first code point.** Example: "Hello" → "ello", or deleting क in "क्षि". Rule 3 covers
  splits and merges, not this case. The word unit's key changes from the id of "H" to the id of "e", and the saved
  override `{c(H): red}` matches nothing. F1's saved range "word with key c0" resolves to nothing. **Breaks.**
- **Paste.** D31 does not say whether pasted code points get fresh ids. If ids are copied, two units share one key:
  `Map<CharId, _>` collides and `cx.rng(key)` repeats.
- **Whole-text rewrite.** It keeps ids only for the common prefix and suffix (rule 3, citing
  `plugins-photocraft/crates/engine-core/src/cmd/type_cmds.rs:660`). An upper-case rewrite of "office" changes
  every code point, so no key survives (B6, §5).
- **Helper, kind (c).** It reads cluster boxes, then returns a transaction with no base revision, no conflict rule
  and no principal (§3.3). If the user types between the read and the commit, the soft breaks land at stale
  positions. **Breaks.** D36b §3.1 asks for exactly the ticket that is missing here.

Three editors: (a) is one path once all three store `CharId`. (c) binds to three different native command sets
behind `doc.text()` (§5.1). EC text is not yet behind `doc.text()` (D31 walk 2).

**B3 · A font is missing on reopen.**
- EC and FC substitute Inter and set `missing_font` (`plugins-filmcraft/crates/text/src/layout.rs:240`). Keys
  survive by rule 1, and drawn counts change (F4). **Identity survives.**
- **PC breaks.** Today PC keeps the file's pixels and `TySh` bytes until a re-render
  (`plugins-photocraft/crates/doc/src/lib.rs:497-503`). D31 binds (a) at `render_layer`, which "Re-renders
  `layer.cache` from its model" (`plugins-photocraft/crates/text/src/lib.rs:184-187`). So any modifier on a PC type
  layer with a missing font replaces the original pixels with the substituted font on open. D31 §4.3 does not say
  to hold the modifier until Resolve Missing Fonts.
- Separately, `fonts.read` on a substituted face would read the substitute's bytes. D31 does not say the grant
  names the requested family, not the actual face.

**B4 · Right-to-left and vertical text.**
- **RTL holds.** F2's four order rows recompute (arith). Lam-alef is never split (rule 2).
- **Vertical breaks.** Rule 5 defines `visual` as the "left-to-right index on its line", which has no meaning on a
  vertical line. EC has tate-chu-yoko and vertical layout (D31 §1.1). Tate-chu-yoko sets several graphemes as one
  horizontal group in a vertical line. It is not a shaping cluster, so rule 2 does not forbid giving its digits
  different deltas. FC uses graphemes only for vertical text
  (`plugins-filmcraft/crates/text/src/layout.rs:230-245`). PC has `GlyphOrient`
  (`plugins-photocraft/crates/text/src/layout.rs:97`). Keys survive, but order and grouping are undefined.

**B5 · Text converted to shapes or rasterised.** EC's "Create Shapes from Text" builds one group per glyph. It names
each group `chars.get(i)`, where `i` is the glyph index and `chars` holds the non-space code points
(`plugins-effectcraft/crates/engine/src/interchange/vector.rs:638`, `:659`). With an `ffi` ligature the "c" group is
named "f" (inferred from source). PC has `type.rasterize`
(`plugins-photocraft/crates/engine-core/src/cmd/type_cmds.rs:1442`)
and `type.convertToShape` (`plugins-photocraft/crates/engine-core/src/cmd/type_extra_cmds.rs:1267`). FC has none.
D31 does not mention conversion.
- The shapes carry no `CharId`, so **identity ends at conversion.**
- Whether the plugin's deltas at `time` are baked in depends on `text_geom`, which D31 §5.1 says is placed after
  `char_transforms`. If so, EC bakes them and PC bakes the t = 0 pose.
- The placement is left on a hidden source (EC) or deleted with the layer (PC). The user is not told which.

**B6 · Undo across a plugin edit.** All three hosts use whole-document snapshot undo:
`plugins-effectcraft/crates/engine/src/history.rs:25-28`, `plugins-filmcraft/crates/engine/src/lib.rs:395-400`,
`plugins-photocraft/crates/ops/src/lib.rs:32-33`.
- If `CharId` ranges and placement data live in the document, undo and redo restore them exactly. **Identity
  survives**, and rule 3's `absorbed` state is never needed.
- F1's "Undo E2" row is therefore wrong. It expects c2's derived copy to become `absorbed`, but a snapshot undo
  returns the base state exactly, where c2 has no data.
- **PC coalescing breaks.** A PC type editing session folds keystrokes into one history state
  (`plugins-photocraft/crates/engine-core/src/cmd/type_edit_steps.rs:1-7`). A kind (c) commit made while the
  session is open either joins that state, so undoing the typing removes the plugin edit, or splits it. D31 does not
  say which. This is the same failure as D36b's 6.4, in a primary editor.

| Attempt | Identity | Breaks found | EC / FC graphic / FC caption / PC |
|---|---|---|---|
| B1 marks, emoji | survives | drawing today (EC/FC); substitute cap; colour glyphs in (d) | one / native change / separate path / t = 0 |
| B2 edit while held | partly | first-code-point delete; paste ids; (c) no ticket | (c) needs 3 native bindings |
| B3 missing font | survives | PC loses file pixels on open | PC only |
| B4 RTL, vertical | survives | `visual` undefined vertically; tate-chu-yoko | EC, FC, PC differ |
| B5 convert | ends | undefined; EC names groups wrong today | EC, PC |
| B6 undo | survives | F1 undo row wrong; PC session coalescing | PC |

Successful breaks (count): 6 of 6 found a defect. Identity itself failed in 2 (B2 first-code-point delete, B5).

## 3. D32 · six break attempts

The tiers are D32 §2.4: K (host-kernel graph), S (live insert on the mix-ahead worker), H (pre-rendered),
M (offline job).

**C1 · Look-ahead limiter, 5 ms = 240 frames at 48 kHz (arith).**
- **Tier.** A host limiter node puts it in K; a guest limiter with latency under 0.1 s puts it in S.
- **FC.** Reported latency delays the strip and the graph reads ahead
  (`plugins-filmcraft/crates/render/src/mixer.rs:16-19`).
  Playback stays in sync and the latency costs only start-up pre-roll.
- **EC breaks.** A grep of `plugins-effectcraft/crates/render/src/audio.rs` and `crates/effects/src/audio_fx.rs`
  finds no latency or look-ahead term (count: 0 lines). D32's EC changes are continuation chains, tails and record
  readers (§6). None compensates latency. A guest limiter on an EC layer plays 240 frames (5 ms) late against
  picture and other layers, and no one reports it (arith; inferred from source).
- **Tier edge.** The same limiter at 4,801 frames (just over 0.1 s, arith) moves to H and loses live response.

**C2 · Carried state across a seek and a loop.** FC rebuilds state when the start is not a cached `next_out`
(`mixer.rs:932`). It pre-rolls the largest `i.map.preroll` (`mixer.rs:505-507`), capped at 3 s (`mixer.rs:64`).
Loop restarts and seeks are taken as jumps (`plugins-filmcraft/crates/ui-egui/src/app/playback.rs:246`).
- **No pre-roll field.** `Prepared { latency, tail }` has nothing for how much history a guest needs, so the host
  has no value for a guest. F1's "with pre-roll ≥ 20 frames" says nothing about where that number comes from.
- **Seek cost.** At S's own ceiling (2 % of 21.333 ms = 0.427 ms per block), a 3 s pre-roll is
  140.6 × 0.427 = 60 ms per placement; 20 placements need 1.2 s of work (arith). Each loop wrap then needs 1.2 s of
  work against a 168 ms margin. **An underrun at every wrap** (arith), and the catch-up rule applies only to skips
  up to the 200 ms lead.
- **F3 against F4.** F3 declares a 5 s tail. FC caps pre-roll at 3 s, so F4's "equal from 3.5 s on" fails whenever
  an echo source lies more than 3 s before the start point (arith).
- **Worst case:** about 1.2 s of start delay or a cascade of underruns.

**C3 · Sample-rate change mid-timeline.**
- **FC rebuilds.** The graph key includes the rate (`plugins-filmcraft/crates/render/src/mixer.rs:929`,
  `structure_hash(sr)`), so a rate change discards every S instance. D32 pins one instance per placement and
  consumer, arms it "off the UI thread" and never says who re-arms it at the new rate. Until then the placement
  plays the delayed dry signal or silence.
- **Export may differ.** Export re-runs the graph at the output rate
  (`plugins-filmcraft/crates/export/src/audio_out.rs:66`). D32 says so and limits playback-equals-bounce to equal
  rates. The H cache key ("D20-style recorded observations") does not name the rate, so a cached 48 kHz render
  could be offered to a 44.1 kHz export.
- **High rates.** FC accepts 1 kHz to 768 kHz (`plugins-filmcraft/crates/render/src/audio.rs:394-395`). At 384 kHz
  a 1,024-frame block lasts 2.667 ms, and S's 2 % share is 53 µs (arith). That is below the runner's 20–100 µs wake
  (D32 §2.2, est), so S on a runner fails by design at 384 kHz and above. D32 tabulates 48 kHz only.
- **Time grid.** FC's tick, 254,016,000,000 per second (`plugins-filmcraft/crates/time/src/lib.rs:17`), divides
  384,000 (661,500) and 768,000 (330,750) (arith). D13a's 705,600,000 grid does not (1,837.5). D32 uses rational
  time and sample counts, so it is not exposed, but it never says so.

**C4 · Sidechain input.** D32 contains no sidechain or key-input term (count: 0). Its only multi-input audio
entry is the transition's FROM/TO (§5). FC has internal detector filters only
(`plugins-filmcraft/crates/audio-dsp/src/effects/essential.rs:30`); ducking is computed offline
(`plugins-filmcraft/crates/audio-dsp/src/ducking.rs:1`).
- **Tier:** none. It is refused by omission, in K (the compressor node has no key port), in S and in H.
- **Worst case:** cannot be done.
- **What is needed:** a key port on `audio.effect`, host key routing with a cycle rule, and the stems rule in
  D36a's F5.

**C5 · Captions edited while a caption plugin runs.** Captions carry a stable `ClipId`
(`plugins-filmcraft/crates/project/src/caption.rs:122-124`).
- **Styler: fine.** A `raster.generator` reading `cues@1` sees each new snapshot, one frame later.
- **Generator and translator jobs break.** They write document edits under C17 with no ticket, conflict rule or
  principal. A user split during translation gives the second half a new id, and the translator's result for the
  old id covers only the first half.
- **Undo.** FC's snapshot undo interleaves the job's adoption with the user's steps. D15 §2.5 adopts as one step
  but does not cover edits the user made in the meantime.
- **Markup.** Caption text holds inline tags (`caption.rs:128`, `plain_lines` strips them), and neither chapter
  says whether D31's grapheme units count markup.
- **Worst case:** a silently partial translation. Tier: M.

**C6 · Audio-driven visual through a retime.**
- **EC.** Reads a window at `comp_time` (`plugins-effectcraft/crates/effects/src/generate3/audio.rs:56-57`), with
  no latency term.
- **FC: live is refused.** D32 offers `sound@1` "for layer-local driving within one plan" (EC) and otherwise
  `craft.beats@1` or `craft.features@1` as a derived record in source time, mapped through the clip map (§3.5).
  So in FC the effect lands in M. The worst delay is a full analysis job before the first preview.
- **Under a 50 % retime.** The record follows the source, but which sample a varispeed side reads is D24's open
  item 3, and pitch-kept versus varispeed is undecided.
- **The record describes the source, not the mix.** Ducking or a limiter on the track never reaches the picture.
  D32 does not say this.

**Can the tier model be told to an author in two sentences?** Yes, in this form: "Write `process` for one block;
the editor runs it live when it fits and otherwise renders it ahead and plays the render. If you only combine
standard filters, return a graph of host nodes instead and it runs live everywhere at no cost."
The text as written does not support that sentence, for three reasons:
1. The S/H boundary mixes a declared value (latency over 0.1 s) with a measured one (2 % of a block), so the same
   package can be live on one machine and "not rendered" on another.
2. K is a different entry with a different body (a node list), not a tier of the same code.
3. M is a job, not an audio tier.

| Attempt | Tier | Worst delay or refusal | Break succeeded |
|---|---|---|---|
| C1 limiter | K or S | EC: 5 ms unreported offset | yes (EC) |
| C2 seek, loop | S | ~1.2 s start; underrun per wrap at 20 placements (arith) | yes |
| C3 rate change | S, H | dry until re-armed; S impossible ≥ 384 kHz on runner | yes |
| C4 sidechain | none | refused by omission | yes |
| C5 captions | M | silent partial result | yes |
| C6 audio to picture | M (FC) | job before first preview; mix not seen | partly |

Successful breaks (count): 5 full, 1 partial.

## 4. Against the probes and R36

D36a's demands are §9 1–3 and §7.2 1–9. D36b's are §9 1–3 and §7.2 1–8. Overlaps are merged.

| Demand | Source | D31 | D32 |
|---|---|---|---|
| Stream request class (arm once, run per block) | D36a 9.1, 7.2.1 | n/a | **in part**: S "pre-armed, resident"; D04 §1 not amended |
| Name live runtime placement; stop under a period | D36a 9.2 | n/a | **contradicts**: keeps "longer of two periods and 20 ms" |
| Audio rows in the census; substitute disposition | D36a 9.3, 7.2.6–7 | n/a | **meets** for FC/EC (consumer key, delayed dry); SoundCraft ignored |
| Output independent of how blocks are cut | D36a 7.2.2 | n/a | **meets** (grid blocking, rule 3) |
| Content-time parameters under latency | D36a 7.2.3 | n/a | **meets** (§2.4) |
| Identity independent of slot position | D36a 7.2.5 | meets for text (`CharId`) | **ignores** (inserts by slot) |
| Grid dividing every accepted rate | D36a 7.2.8 | n/a | **ignores** (48 kHz only; safe by rational time) |
| Instance state under undo | D36a 7.2.9 | n/a | **ignores** |
| Reset on loop wrap | D36a 4.3 | n/a | **ignores** |
| Never on the callback | D36a 4.2 | n/a | **meets** for FC/EC; leaves SoundCraft no live path |
| Change ticket: base revision, conflict, check by diff | D36b 9.1 | **ignores** ((c) has no base) | **ignores** (caption jobs) |
| Principal on every change | D36b 9.3, 7.2.2 | **ignores** | **ignores** |
| Host anchors as placement owners | D36b 9.2, 7.2.3 | **meets in substance** (`CharId`), not linked to D19 | partial: `ClipId` cues, `Derived` origin |
| Job undo on snapshot hosts | D36b 7.2.6 | **ignores** (PC session coalescing, B6) | **ignores** |
| Automation replay keeps consent | D36b 7.2.7 | ignores | ignores |
| Ownership of hand-edited derived output | D36b 7.2.8 | **ignores** ((b) overwrites user edits) | **meets** for cues (adopt + out of date) |
| Text read scopes | D36b §4 | **ignores** (font permissions only) | n/a |

Counts over these 17 rows (count): D31 meets 1, meets in substance 1, ignores 7, n/a 8. D32 meets 5, in part 2,
contradicts 1, ignores 8, n/a 1.

**Do K, S, H, M survive "one life cycle, a schedule, a result, data profiles" (R36 §3)?** As the author's
contract, no. As host policy, yes. Mapped onto the four parts:
- **K** is (Once, Evaluation) whose result is a data profile, an audio node graph.
- **S** is (Armed, Evaluation, audio stream).
- **H** is the same entry run (Once, Evaluation) over a span, with the result cached and played by the host.
- **M** is a job: (Once, Change) or a derived record.

So S and H are one entry under two schedules the host chooses, K is a result profile, and M is the job. The
contract needs three author shapes (graph profile, block function, job); "tier" becomes the host's scheduling
decision. Under D38's six ideas, K fits "function" only if a returned graph counts as a typed result, and S needs
D38's "live audio (carried state)" column, which D38 already draws. D37's amended clauses (freeze at arming,
bound without waiting, atomic hand-off) cover S. D32's catch-up rule is a host rule under "bound". Nothing in the
tiers needs a fifth concept.

## 5. Simplicity

**Target cases checked (count 20 text, 12 sound).** Text: AE020, AE028, AE069, AE070, AE071, AE072, AE074,
AE075, AE097, PR019, PR020, PR024, PR025, PR026, PR027, PR029, PR030, PR103, PC014, PC102. Sound: AE017, AE090,
PR011, PR015, PR016, PR017, PR018, PR076, PR077, PR078, PR079, PR080.

**D31: can go without losing a case (est, by task text).**
- `split_discretionary`: no case asks for broken ligatures.
- `absorbed`: snapshot undo makes it dead (B6).
- `pieces` and hyphenated word units: no case.
- Per-unit variable `axes` deltas, and FC's native "variable axes: new": no case; F3 is a fixture, not a case.
- `fonts.read`, with its licence investigation: PC102 needs `fonts.session` and a file write, not reading installed
  bytes, and AE071 builds a typeface from compositions.
- `substitute` in (a): no case substitutes characters.

**D31: must stay.**
- `time_offset`: AE072.
- (b): PR030, AE097.
- (c): AE070, AE069, AE075.
- (d): AE028, PR027, PC014, AE020.
- (e): PC102.
- Grapheme keys: AE072 "must survive edits" via T-AE-007.

**D32: can go.**
- **Class S** for the first release. None of the 12 sound cases and none of D32's own 8 walks needs a live guest
  block: PR078 is routed M + K by D32 itself, PR077 and PR079 are offline, and PR080 is K. Removing S drops L-012,
  the catch-up rule, grid blocking and I-1. H keeps the same `process` entry for authors.
- **§5's transition group:** no cases.tsv row, only D17 FC2.
- **§3.3 sub-sample alignment:** PR015 and PR018 ask for sync, not sub-sample.

**D32: must stay.** K (PR080, PR078's faders), M (PR011, PR016, PR017, PR076, PR077, PR079), timed text §4
(AE074, AE075, PR019, PR024, PR025, PR103) and tails (F3).

**What a first author meets.**
- **Audio gain under D32.** A gain is K, so the first audio author writes a `prepare` that returns a node list with
  parameter bindings, not a function over samples. D38's guide promises "a pure function … an audio block". The
  author must learn tiers before writing four lines. Proposal: let `process` be the first-use path, and let the
  host lower a recognised gain or biquad body to K (est) or accept an explicit graph only as an expert route.
- **Text-case command under D31.** A `command` over `doc.text()` returns `rewrite`. In EC it does not run until the
  EC projection exists (walk 2). On a layer with a modifier, an upper-case rewrite of the whole text destroys every
  key, because rule 3 diffs only prefix and suffix (B2). In FC captions the rewrite upper-cases markup tags. The
  author also needs language for Turkish i and length changes ("ß" → "SS"), and D31 never mentions either. Fix:
  replacing one grapheme with one grapheme keeps its key, and markup is outside the text window.

## 6. Verdicts

### 6.1 D31

| Section | Verdict | Exact change or what is missing |
|---|---|---|
| §1 today | accept | Fix §4.1's "reuses" claim (two implementations; CFF faces unhandled) |
| §2.1 units | accept | — |
| §2.2 rules | revise | Rule 3: one-for-one grapheme replacement keeps the key; deleting the first code point moves the key to the next surviving code point; pasted text gets fresh ids. Remove `absorbed`. Rule 5: define `visual` for vertical lines and tate-chu-yoko groups |
| §2.3 scripts | accept | — |
| §3.1 (a) | revise | `substitute` bounded by one grapheme (≤ 32 code points), not 8 code points; state PC holds the modifier until fonts resolve |
| §3.2 (b) | revise | Say what happens to user edits of committed output: mark it "edited", stop regenerating, and show it |
| §3.3 (c) | block | Missing a change ticket: base revision, conflict-or-remap through `CharId`, principal, behaviour inside an open PC type session |
| §3.4 (d) | revise | Define colour glyphs in `glyphs@1` (COLR layers or a rendered tile) or refuse them by name |
| §3.5 (e) | accept | — |
| §4 fonts | revise | Drop `fonts.read` from the first release; the gate must handle CFF faces |
| §5 seams | revise | Add conversion (EC Create Shapes from Text, PC `type.rasterize`, `type.convertToShape`): placement fate and key end; add caption text and markup |
| §6 walks | accept | — |
| §7 fixtures | revise | F1 "Undo E2" expects the exact base state; add an emoji ZWJ fixture and a first-code-point delete |
| §8 checkpoint | accept | — |

**Three required changes, D31.**
1. Make rule 3 complete: a one-for-one replacement keeps the key, deleting a first code point moves it, paste gets
   fresh ids, and `absorbed` is removed. Test with F1 plus "Hello" → "ello" → undo, and upper-casing "office".
2. Give kind (c) D36b's change ticket (base revision, `CharId` remap or `Conflict`, principal, one step even inside
   an open PC type session).
3. Name conversion and colour glyphs: conversion ends keys and says where the placement goes; `glyphs@1` carries
   or refuses colour glyphs; add the emoji ZWJ fallback fixture.

### 6.2 D32

| Section | Verdict | Exact change or what is missing |
|---|---|---|
| §0 decisions | revise | Replace "four tiers" with three author shapes (graph, block function, job); tier is host policy |
| §1 today | accept | Fix three moved lines (`mixer.rs:571`, `transcript.rs:9`, `audio.rs:293`) |
| §2.1–2.2 budgets | revise | 469.75 not 470.8; add 384 and 768 kHz rows (FC accepts up to 768 kHz) |
| §2.3 rules | block for S | Missing a declared guest pre-roll, re-arming on a rate change, and a loop-wrap rule; I-1 not run |
| §2.4 classes | revise | Make S/H choice deterministic from declared values; add EC latency compensation; defer S to after K, H, M |
| §3 offline | accept | §3.3 may wait (no case) |
| §4 timed text | revise | Caption jobs take the change ticket; split and merge rules for cue ids; markup outside grapheme units |
| §5 transition group | revise | Mark it outside the first release (no cases.tsv row) |
| §6 seams | revise | Add "EC: latency compensation" and a row for key input (refused or planned) |
| §7 walks | accept | — |
| §8 fixtures | revise | F1: say where pre-roll comes from; F4: a tail beyond 3 s against FC's pre-roll cap; add a loop-wrap fixture |
| §9 D24, register | accept | Add register rows for C2 and C4 |

**Three required changes, D32.**
1. Ship K, H and M first; hold S until a declared pre-roll, rate re-arming, a loop rule and I-1 exist. State the
   tier choice as host policy from declared latency, tail and pre-roll, never from a per-machine meter alone.
2. Add EC latency compensation to the native change list. An uncompensated look-ahead plugin in EC drifts from
   picture.
3. Put sidechain in or out by name. Either add a key port with routing, a cycle rule and a stems rule, or list it
   under "cannot be hosted" with its deciding test.
