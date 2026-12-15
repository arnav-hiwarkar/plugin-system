# D31 · Text and type plugins

> **Integrator note (Fable, 15 December 2026).** Task D31 (Opus 5.5 High, Mac), written 07:34 UTC. Text and type
> plugins in the three editors: an identity rule by grapheme cluster and five entry kinds. One Unicode rule and one
> font-licence page are marked unread by the author. Checked on receipt: no private paths, line lengths, links. No
> reviewer is assigned yet. The Indic-ligature and joiner fixtures it asks for need an engine run and have not run.
> **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

**15 December 2026 · task D31 (domain architect, text and type) · draft, not reviewed; source reading, public pages
and arithmetic only.** Pins confirmed by command before reading: EffectCraft `212e73e0a0af`, FilmCraft
`9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`, all clean; design docs at plugins-home `931edee`. One input path in the
brief differs: the frozen sample is `docs/system/plan/design/cases.tsv`, not `docs/system/plan/cases.tsv`; same file,
read there. Shared libraries read at the pins through the local `plugins-craft-libs` mirror with
`git --no-lazy-fetch` (PhotoCraft pins craft-libs `a7dccb62`, FilmCraft `9ed0b22e`; both commits present, the blobs
cited below present). Third-party crate sources (harfrust 0.12.0, unicode-segmentation 1.13.3) were read from the
local Cargo cache at the versions in the apps' `Cargo.lock`. Nothing was built or run. Public pages: UAX #29
(revision 49, Unicode 18.0.0) opened **partially**: first 40 % verbatim, GB9c only through a summary, so GB9c claims
are "excerpt only" unless backed by crate source; the OS/2 page partially, its `fsType` section verbatim; OFL 1.1 in
full; the Adobe Fonts licensing page refused (HTTP 403) and is **unread**. All read 15 December 2026.

Answer to the recovery question **"What identifies a cluster?"**: the host's stable id of the cluster's first code
point in logical order, where a cluster is an extended grapheme cluster (UAX #29). Counting and saved identity use
grapheme clusters, which do not depend on the font; drawing uses shaping clusters, which may merge several graphemes
and are reported, never keyed. Section 2 states the rule; section 7 F1 is the exit test.

## 1. What each editor has today

### 1.1 EffectCraft: full text engine, per-character animators, code-point units
- **Libraries**. skrifa (tables, outlines), harfrust (OpenType shaping), unicode-bidi (UAX #9), unicode-linebreak (UAX
  #14). No grapheme segmentation crate. `plugins-effectcraft/crates/text/Cargo.toml:15` to `:22`.
- **Text model**. `TextDoc { text: String, … }` with `StyleRun { len, style }`; `len` counts **characters** (code
  points). `plugins-effectcraft/crates/keyframe/src/text_doc.rs:418`, `:384` to `:389`.
- **Char style**. font, style, size, fill, stroke, tracking, leading, baseline shift, scales, tsume, caps, kerning,
  ligatures, tate-chu-yoko, OpenType set, variable axes. `plugins-effectcraft/crates/keyframe/src/text_doc.rs:332` to
  `:369`, `:235` to `:255`.
- **Shaping**. one harfrust buffer per item; cluster value = byte offset; direction set, script and language guessed (no
  language from the style); features `vert`, `kern`, `liga`/`clig`, user features, `case`, `smcp`/`c2sc`, `subs`/`sups`;
  variation instance per style. `plugins-effectcraft/crates/text/src/layout.rs:480` to `:529`.
- **Fallback**. **per code point**: each character asks `fallback_for(ch, primary)`; items split when the face changes;
  format characters count as covered by any mapping. `plugins-effectcraft/crates/text/src/layout.rs:1259` to `:1265`,
  `:1288`; `plugins-effectcraft/crates/text/src/fonts.rs:278` to `:283`, `:1075`.
- **Fonts**. bundled OFL faces plus system folders scanned in the background; `resolve(family, style)`; unknown families
  fall back to Inter; fonts can be added from data. `plugins-effectcraft/crates/text/src/fonts.rs:1` to `:10`, `:398`,
  `:415`, `:430`, `:637`.
- **Variable**. axes per face, outlines and advances at a design-space point, per-character axis deltas.
  `plugins-effectcraft/crates/text/src/variable.rs:78`, `:104`, `:134`, `:162`.
- **Layout**. bidi, greedy or every-line breaking, justification, indents, hanging punctuation, vertical.
  `plugins-effectcraft/crates/text/src/layout.rs:1` to `:6`, `:839`, `:975`.
- **Units**. `CharGlyph` per glyph with `char_index`, `char_index_no_space`, `word_index`, `line_index`; a glyph's char
  is the **first code point of its cluster**; words split on `char::is_whitespace`.
  `plugins-effectcraft/crates/text/src/lib.rs:93` to `:117`, `:225`, `:262`, `:290`, `:349`.
- **Animators**. Range, Wiggly and Expression selectors combined by mode; Based On characters, characters without
  spaces, words, lines; Expression Selector runs **per character**, capped at 32,768 evaluations per layer.
  `plugins-effectcraft/crates/text/src/selectors.rs:1` to `:12`, `:95` to `:100`;
  `plugins-effectcraft/crates/render/src/text.rs:142`, `:273` to `:303`, `:333` to `:336`.
- **Substitution**. Character Offset and Value change code points; with Adjust Kerning the layer is laid out again.
  `plugins-effectcraft/crates/render/src/text.rs:520`, `:783` to `:801`.
- **Axis animation**. per-character axis deltas change outline and advance; later characters on the line move.
  `plugins-effectcraft/crates/render/src/text.rs:77`, `:806` to `:815`.
- **Text on path**. mask path, arc-length placement, reverse, perpendicular, force alignment, margins.
  `plugins-effectcraft/crates/text/src/path_text.rs:1`, `:112`, `:123`;
  `plugins-effectcraft/crates/render/src/text.rs:659`.
- **Raster**. CPU coverage per glyph pass (fill, stroke, blur); per-character 3D planes to the compositor.
  `plugins-effectcraft/crates/render/src/text.rs:1` to `:5`, `:559`, `:1054`.
- **Effects**. Numbers and Timecode use a small built-in stroke font, not the engine.
  `plugins-effectcraft/crates/effects/src/textfx.rs:1` to `:6`; `plugins-effectcraft/crates/gpu/src/fx_text.rs:1`.
- **Automation**. `layer.newText`, `layer.setText` (range in characters, every style field, `variations`),
  `layer.addTextAnimator`, `text.removeAllAnimators`, `text.fonts` (also an automation tool).
  `plugins-effectcraft/crates/engine/src/cmd/layer.rs:225`;
  `plugins-effectcraft/crates/engine/src/cmd/text_anim.rs:455`;
  `plugins-effectcraft/crates/engine/src/cmd/animation.rs:833`;
  `plugins-effectcraft/crates/engine/src/cmd/text_edit.rs:939`;
  `plugins-effectcraft/crates/automation/src/tools.rs:240`.
- **Stored**. Source Text value (keyed `TextDoc`) and animator property groups in the project; requested family names,
  not files. `plugins-effectcraft/crates/engine/src/cmd/layer/contents.rs:296`.

Consequences for plugins: (1) a ligature, an Arabic lam-alef or a Devanagari conjunct is one glyph cluster keyed to
its first code point; the other code points are **empty slots** in the unit count, so a stagger over "characters"
has gaps (F1, F2). (2) Word units fail for scripts without spaces. (3) Insertion before a unit shifts every index and
changes `n`, which reshuffles Randomize Order (`plugins-effectcraft/crates/text/src/selectors.rs:228`). (4) Per code
point fallback can split one grapheme across faces; a zero-width joiner may stay in the primary face while its
neighbours fall back, which would break a requested half form or joining across it. This is a **risk to test**, not
an observed failure.

### 1.2 FilmCraft: same engine design, no per-unit animation, captions as their own track
- **Libraries**. skrifa, harfrust, unicode-bidi, unicode-linebreak, unicode-segmentation 1.13.3 (Unicode 17 tables with
  Indic conjunct rule, per crate source). `plugins-filmcraft/crates/text/Cargo.toml:18` to `:26`;
  `plugins-filmcraft/Cargo.lock:10094`.
- **Shaping, fallback**. as EffectCraft: per code point fallback, `kern`, `liga`/`clig`, `vert`; **no variable axes**,
  no OpenType feature set; a callback when no face covers a character.
  `plugins-filmcraft/crates/text/src/layout.rs:364` to `:375`, `:490`; `plugins-filmcraft/crates/text/src/fonts.rs:444`
  to `:452`, `:709`.
- **Layout**. bidi, UAX #14, alignment, leading, overflow flag; graphemes only for vertical text.
  `plugins-filmcraft/crates/text/src/layout.rs:230` to `:245`, `:463`, `:554`, `:882` to `:900`.
- **Raster**. own rasteriser, glyph-mask cache, a **whole layout under one affine**; strokes by distance transform.
  `plugins-filmcraft/crates/text/src/render.rs:1` to `:11`; `plugins-filmcraft/crates/text/src/raster.rs:1` to `:7`;
  `plugins-filmcraft/crates/text/src/lib.rs:13`.
- **Graphic text**. text layers are hidden effect instances in a graphic clip; Source Text holds; `TextProps` with style
  runs stored as **byte** ranges, expanded per character. `plugins-filmcraft/crates/project/src/graphic.rs:1` to `:12`,
  `:275` to `:301`; `plugins-filmcraft/crates/project/src/graphic_design.rs:148`.
- **Animation**. none per character. "Text Animator" and "Typewriter" are raster grid transitions over content bounds.
  `plugins-filmcraft/crates/project/src/vtransition.rs:323` to `:326`;
  `plugins-filmcraft/crates/render/src/transitions/special.rs:175`.
- **Captions**. caption tracks (Subtitle, 608, 708, Teletext), track style, caption blocks with text, speaker, cue id
  and WebVTT settings kept verbatim; files from craft-libs `craft-captions`; burn-in through the text engine.
  `plugins-filmcraft/crates/project/src/caption.rs:1` to `:9`, `:76` to `:98`, `:122` to `:137`;
  `plugins-filmcraft/crates/captions/src/lib.rs:1` to `:10`; `plugins-filmcraft/crates/captions/src/burn.rs:116`.
- **Transcript**. words with media start and end, speaker, confidence; `transcript.createCaptions`.
  `plugins-filmcraft/crates/project/src/transcript.rs:14` to `:30`;
  `plugins-filmcraft/crates/engine/src/transcript.rs:1842`.
- **Automation**. `captions.*` (track, style, add, split, merge, setText, setTimes, …), `graphics.setCharStyle`, Upgrade
  Caption to Graphic. `plugins-filmcraft/crates/engine/src/captions.rs:492` to `:869`;
  `plugins-filmcraft/crates/engine/src/graphic_templates.rs:12`, `:935`.

### 1.3 PhotoCraft: parley layout, grapheme clusters, PSD fidelity, no time
- **Libraries**. parley 0.11 (harfrust shaping, bidi, line breaking), skrifa; dictionary breaking for Thai, Lao, Khmer,
  Burmese and Japanese **native only**; web uses generic rules. `plugins-photocraft/crates/text/Cargo.toml:23` to `:38`.
- **Fonts**. craft-libs font catalogue (platform scan, store, app folders), bundled faces, PostScript names, colour
  (COLR, CPAL) and bitmap glyphs; script fallback lists from installed file names.
  `plugins-photocraft/crates/text/src/lib.rs:1` to `:15`; `plugins-photocraft/crates/text/src/scripts.rs:1` to `:9`;
  `plugins-photocraft/crates/text/src/color_glyphs.rs:1`.
- **Text model**. runs by UTF-8 byte length; char style with family, PostScript name, weight, features, **variations**,
  **language**; paragraph direction, hyphenation. `plugins-photocraft/crates/doc/src/text.rs:1` to `:10`, `:70` to
  `:137`, `:216` to `:229`.
- **Shaping input**. family stack with fallback, features, variations, locale per run.
  `plugins-photocraft/crates/text/src/layout/style.rs:164` to `:174`;
  `plugins-photocraft/crates/text/src/layout/shaping.rs:280`.
- **Layout output**. glyphs with a **byte range per glyph**; `ClusterInfo` per grapheme cluster with line and direction.
  `plugins-photocraft/crates/text/src/layout.rs:88` to `:99`, `:128` to `:156`.
- **Path, warp**. type on a path from PSD frames; fifteen warp styles on outlines.
  `plugins-photocraft/crates/text/src/psd_path.rs:1` to `:22`; `plugins-photocraft/crates/text/src/warp.rs:1`.
- **Stored**. `TextLayer` keeps the model, the cached raster and the PSD `TySh` bytes; a re-render replaces the cache.
  `plugins-photocraft/crates/doc/src/lib.rs:490` to `:503`; `plugins-photocraft/crates/text/src/lib.rs:184`.
- **Missing fonts**. Resolve and Replace All Missing Fonts; fonts can be registered from bytes (PDF import).
  `plugins-photocraft/crates/engine-core/src/cmd/type_extra_cmds.rs:1297` to `:1309`;
  `plugins-photocraft/crates/text/src/lib.rs:192`.
- **Embedding**. PDF export embeds outlines only for installable, preview-and-print or editable faces that allow
  subsetting; craft-libs classifies `fsType`. `plugins-photocraft/crates/io/src/pdf/text.rs:56` to `:61`;
  `plugins-craft-libs/crates/font-catalog/src/embedding.rs:22` to `:41` (rev `a7dccb62`).
- **Automation**. `type.create`, `type.edit` (character indices, never split UTF-8), `type.setStyle`, `type.fonts`,
  OpenType toggles, warp, path placement. `plugins-photocraft/crates/engine-core/src/cmd/type_cmds.rs:1` to `:7`,
  `:1203`, `:1253`, `:1480`.

### 1.4 The SDK today
`motion.modifier` gives `Units` (index, count, bounds, centre, base transform, opacity, colour; `line` and `word` for
text) and takes one `Delta` per unit (offset, rotation, scale, opacity, colour mix); randomness is keyed by **unit
index** (`plugins-home/docs/system/sdk.md:1681` to `:1713`). Processors make no host calls
(`plugins-home/docs/system/limits.md:51` to `:56`). `geometry@1` (glyph projection for processors) is withheld
(`plugins-home/docs/system/sdk.md:420`). Session code has `cx.fonts()` (installed, resolve, metrics, outline,
`register(asset)`) with no permission (`plugins-home/docs/system/sdk.md:3511` to `:3527`). The text family has
anchors, rewrite, style patch and `layout()` with lines only (`plugins-home/docs/system/document-api.md:1574` to
`:1662`); EffectCraft text is a mapping target, FilmCraft "can project caption text"
(`plugins-home/docs/system/document-api.md:1576` to `:1578`). None of this has run.

## 2. Units and identity

### 2.1 What a plugin may address

| Unit | Identified by | Deltas? |
|---|---|---|
| Code point | byte position in a `TextRange` at one revision; no key | No; readable in text operations |
| Grapheme ("character") | UAX #29 cluster with the conjunct rule; key = `CharId` of first code point | Yes: counts |
| Shaping cluster | span the shaper keeps whole, at this layout; key of first grapheme, `members` | Drawn only |
| Glyph | glyph id in a face, valid for one layout revision; no key | No; kind (d) input |
| Word | UAX #29 span; dictionary where offered, else `approximate`; key of first grapheme | Yes |
| Line | composed fragment; ordinal per layout revision; no key | Yes, per evaluation |
| Paragraph | paragraph span; key of first grapheme | Yes |
| Run | style run; key of first grapheme | Read only |

### 2.2 The identity rule
1. **Count and key by grapheme.** The host stores a `CharId` (u64) for every code point, as run-length id ranges beside
   the text (typed text gets consecutive ids, so a typical layer holds one range). A unit's key is the id of its first
   code point in logical order. Ids never move when text is inserted or deleted elsewhere, and do not depend on the
   font, fallback, shaping, line breaks or axis values. Ordinals (`0..n`) are recomputed per evaluation; keys are what
   the host saves and what seeds randomness (`cx.rng(unit.key)`).
2. **Draw by shaping cluster.** When a shaping cluster spans several graphemes (ligature, required lam-alef, conjunct
   glyph), the host applies the delta of its **first grapheme in logical order** to all its glyphs and reports the
   others as `merged_into`. Glyphs of one cluster never receive different transforms. An entry may declare
   `split_discretionary: true`: if deltas inside a merged cluster differ, the host reshapes that run with `liga`, `clig`
   and `dlig` off. Required forms (`rlig`, conjuncts, reordered marks, joining forms) are never broken.
3. **Edits.** A key survives while its first code point survives. A split (deleting a virama, inserting a space) creates
   clusters keyed by their own first ids; they inherit the parent's saved per-unit data marked `derived`. A merge keeps
   the logical-first key; absorbed keys keep their saved data as `absorbed` so undo restores it. Replacing the whole
   text diffs prefix and suffix (PhotoCraft does this today,
   `plugins-photocraft/crates/engine-core/src/cmd/type_cmds.rs:660` to `:669`) and keeps their ids.
4. **Two counts.** Each unit carries `ordinal`/`count` (graphemes, font-independent) and `drawn_ordinal`/ `drawn_count`
   (shaping clusters, layout-dependent). Even staggers without gaps use drawn ordinals; timing that must not jump when a
   font changes uses grapheme ordinals. F4 shows the difference.
5. **Order.** Ordinals are logical. Each unit also carries `visual` (left-to-right index on its line) and `level` (bidi
   embedding level). Reverse and visual orders are host-computed options, not guest guesses.
6. **Lines and breaks.** Per-unit deltas apply after line breaking at base values; they never reflow. A word split
   across lines (hyphenation) is one unit with several `pieces`; the delta applies to each piece about its own anchor.

**Host guarantees**: grapheme and shaping boundaries computed by the host with one pinned Unicode version per
release; logical order; keys stable as above; deterministic evaluation (pure in params, time, seed, units).
**Host refuses**: a delta per code point or per glyph; a transform that splits a shaping cluster; disabling
required shaping; saving a glyph id or byte offset as identity; reflow driven by a per-unit delta; a word unit that
claims dictionary accuracy where the host has no dictionary (PhotoCraft web, EffectCraft, FilmCraft).

### 2.3 Three worked scripts
**Latin ligature, "office"** (6 code points, 6 bytes `6F 66 66 69 63 65`). Graphemes: o, f, f, i, c, e (n = 6),
keys c0…c5. With a face that has an `ffi` ligature, shaping clusters: o, ffi, c, e (drawn n = 4); the `ffi` glyph is
cluster byte 1 and takes the delta of grapheme 1 (key c1); graphemes 2 and 3 report `merged_into: c1`. Font change to
a face without the ligature: drawn n = 6, keys unchanged. Inserting "p" before (`poffice`) gives a new key in front;
c0…c5 keep their saved data and random streams. EffectCraft today: n = 6 characters; the ligature glyph gets
`char_index` 1, characters 2 and 3 are empty slots (`plugins-effectcraft/crates/text/src/lib.rs:290`).

**Arabic with joining, "سلام"** (U+0633 U+0644 U+0627 U+0645; UTF-8 `D8 B3 D9 84 D8 A7 D9 85`). Graphemes: 4
(keys c0…c3). Shaping in a typical Arabic face: seen in initial form, lam + alef as a **required** ligature (alef does
not join to the left), meem isolated. Shaping clusters: س [0,2), لا [2,6), م [6,8): drawn n = 3. Logical order runs
right to left on screen: `visual` = 2, 1, 0 for drawn units 0, 1, 2. Offsetting seen away from lam-alef keeps the
initial form (deltas do not reshape); substituting a letter reshapes the word. The lam-alef cluster can never be
split, even with `split_discretionary`.

**Devanagari conjunct with reordered vowel sign, "क्षिति"** (क U+0915, ् U+094D, ष U+0937, ि U+093F, त U+0924,
ि U+093F; 18 bytes). Graphemes under UAX #29 with the conjunct rule: क्षि [0,12) and ति [12,18): n = 2, keys c0 and
c4. The pinned unicode-segmentation 1.13.3 implements that rule (Unicode 17 tables, `InCB` states; crate source
`src/tables.rs:17`, `src/grapheme.rs:169` to `:173`); the annex text for GB9c was read only through a summary
(excerpt only). Older rules give three clusters (क्, षि, ति): the host must pin one version and record it in the
placement's semantic profile. Shaping: the vowel sign I is drawn **left** of the conjunct but stays in the same
cluster. Neither EffectCraft nor FilmCraft sets a cluster level; the pinned harfrust 0.12.0 lists the merging level
first and maps unknown values to it (`src/lib.rs:85`, `:95`, `:99`) — confirm default and merge by fixture. Glyphs:
[i-sign][kṣa] and
[i-sign][ta], drawn n = 2. A delta to unit c0 moves both its glyphs together; moving the vowel sign alone is refused.
EffectCraft today: 6 characters, glyphs at char 0 and 4, characters 1, 2, 3 and 5 empty.

## 3. Entry kinds for this family

Arithmetic basis for all five: a **2,000-glyph title**, Latin, 2,000 graphemes, 300 words, 12 lines, 30 fps, 10 s
(300 frames). Record sizes are proposals: a unit record of 18 four-byte fields = 72 B; a delta of 15 four-byte fields
= 60 B.

### 3.1 (a) `text.modifier@1`: per-unit deltas, host-evaluated, no guest raster
Extends `motion.modifier` for text rather than adding a shape.
- **Guest sees** `TextUnits`: per unit `key`, `ordinal`/`count`, `drawn_ordinal`/`drawn_count`, `visual`, `level`,
  `word`, `line`, `paragraph`, `pieces` (bounds, baseline, centre per line piece), `merged_into`, base style summary
  (size, axis values), `is_space`; plus params, time, seed. No text, no glyph ids, no outlines.
- **Guest returns** one `TextDelta` per unit or none: offset, rotation, scale, skew, opacity, fill and stroke colour
  mix, blur radius, tracking, `axes: [(tag, delta)]` (≤ 4), `time_offset` (evaluate the layer's other animators for this
  unit at `t + time_offset`), and `substitute: Option<GraphemeText>` (≤ 8 code points). Substitution makes the host
  reshape the word; everything else is applied after layout.
- **Calls per frame**: one per placement per frame, never per unit. 300 calls over the title. Data per call 2,000 × 72 B
  = 144,000 B in, 2,000 × 60 B = 120,000 B out; 264,000 B × 30 = 7.9 MB/s across the boundary. The preview work limit of
  100 ms per call (`plugins-home/docs/system/limits.md:55`) leaves 50 µs per unit. Compare EffectCraft's own Expression
  Selector: up to 2,000 evaluations per selector per frame.
- **Saved**: params and animation in the placement (D19 `PlacementV1`), per-unit overrides as `Map<CharId, value>` in
  placement data, the semantic profile naming the Unicode version and the unit rule. Not saved: deltas.
- **Preview and export**: the same pure call on both routes; the host caches by (layout revision, params, time). A
  substitution forces a reshape of that word only; at most 64 reshaped words per frame, else `OverBudget`.
- **Missing plugin**: the text draws with zero deltas (static, fully legible), state `missing`; a saved rendition (D19
  `Fallback.rendition`) is used only for export if the user accepted it. Text stays editable.

### 3.2 (b) `text.source@1`: styled text from data
- **Guest sees** params (strings, numbers, a `Table` snapshot or a sealed source snapshot,
  `plugins-home/docs/system/sdk.md:4043` to `:4050`), time, the base `Fragment` the user typed, and the language of the
  base text.
- **Guest returns** a `text::Fragment` (UTF-8, paragraphs, runs by byte range at legal carets, FontId, size, tracking,
  fill, stroke; `plugins-home/docs/system/document-api.md:1644` to `:1655`) ≤ `param.string` 64 KiB.
- **Calls**: one per frame only if it declares `time_varying`; otherwise one per parameter change. A 2,000-grapheme
  Latin result is ≈ 2 KB; Devanagari at ≈ 3 code points per grapheme and 3 B per code point ≈ 18 KB: both fit.
- **Saved**: params; the **last committed output** as the layer's ordinary Source Text with a provenance mark, so the
  document opens readable. Keys of unchanged prefix and suffix survive (rule 3), so a modifier on the same layer keeps
  its per-unit data when a counter changes its last digit.
- **Preview and export**: host shapes the fragment; same route both ways.
- **Missing plugin**: the last committed text is shown and frozen; state `missing`.

### 3.3 (c) layout or typesetting helper: a `command` or `text.checker` over `doc.text()`
- **Guest sees** windows, runs, anchors and `layout(owner, at)` with, new here, **word and cluster boxes** and the
  `CharId` key of each cluster (`TextLayoutRead.clusters: Page<ClusterBox>`).
- **Guest returns** a transaction: `rewrite`, `style`, new paragraph setters (alignment, leading, hyphenation,
  direction, language), soft-break insertion, `link_range` for data fields.
- **Calls**: zero per frame. A balance-lines helper on the title: 1 layout read (12 lines, 1 page), cluster reads
  (2,000 boxes in 8 pages of 256 = 8 host calls, batchable to 1 crossing under `query.batch` 64), 1 transaction of 11
  soft breaks = about 10 host calls per run.
- **Saved**: ordinary text edits, one undo step. **Missing plugin**: nothing to degrade.

### 3.4 (d) text effect needing outlines or a distance field: `raster.effect` with a `glyphs@1` input
- **Guest sees** a plan input of the text layer's placed glyphs: per drawn cluster its key, transform after (a), and
  either outlines (quadratic or cubic paths in layer space) or a host-built signed-distance atlas.
- **Guest returns** a raster through the normal graph, shader or kernel path. No host calls (Processor).
- **Calls**: one per frame. Outline input ≈ 2,000 glyphs × 40 points × 8 B = 640,000 B. SDF atlas at 48 × 48 u8 per
  glyph = 4,608,000 B; the host caches per (face, glyph, size, axis point), so only axis-animated glyphs rebuild. Both
  fit the 128 MiB preview memory row.
- **Saved**: params. **Missing plugin**: the plain text without the effect, plus a saved rendition if accepted.
- PhotoCraft can already run a pixel-based effect on a text layer's raster; Eye Candy-style bevels (PC014) are better
  from outlines, which is what `glyphs@1` adds.

### 3.5 (e) font tool: `ui.panel` plus `command`, session only
- **Guest sees** `cx.fonts()`: installed descriptors (family, style, axes, named instances, script coverage, fsType
  class), metrics, outlines, and with a grant the bytes of one face (section 4).
- **Guest returns** document edits (replace a face with `text.replace-face`,
  `plugins-home/docs/system/document-api.md:2455`), a file written to a user-picked destination, or a session font
  from bytes.
- **Calls**: zero per frame. Listing 2,000 installed faces = 8 pages of 256; a glyph grid of 2,000 outlines in batches
  of 64 = 32 crossings.
- **Saved**: nothing of the font itself unless the user saves it; documents keep requested FontIds.
- **Missing plugin**: nothing; any session font from it disappears and the document falls back (section 4.3).

## 4. Fonts and permissions

### 4.1 Permission table

| Ask | Answer | Permission |
|---|---|---|
| List installed faces (names, styles, axes, coverage) | Allowed in session code; not in Processors | none |
| Ask for a font by name | Allowed: exact, missing or substituted; never downloads | none |
| Metrics and outlines of an installed face | Session code; Processors only through `glyphs@1` | none |
| Read the file bytes of an installed face | Per face; refused for fsType 0x0002 or 0x0200 | `fonts.read` |
| Ship fonts in the package (`asset.font`) | With licence file, installable/editable fsType; session | none |
| Register a font from bytes the guest built | Allowed, session only, marked unsigned | `fonts.session` |
| Install a font system-wide | Refused (policy: no writes outside granted files) | — |
| Download or activate a font | Refused (policy: no network) | — |
| Embed a font in an exported file | Host exporters by fsType; plugin exporters via `fonts.read` | `fonts.read` |

Prompts. `fonts.read`: "Let ‹plugin› read the font file of ‹family style›. Fonts are licensed; this plugin may copy
it into files you save." `fonts.session`: "Use a font this plugin made, until you close ‹app›." Listing needs no
prompt because nothing can leave without a network except through files the user picks. The fsType check reuses
craft-libs `subset_embedding` (`plugins-craft-libs/crates/font-catalog/src/embedding.rs:22`, rev `a7dccb62`) and the
PDF rule already in PhotoCraft (`plugins-photocraft/crates/io/src/pdf/text.rs:56`). Package fonts are checked by
`craft-ext check` and shown on the package page.

### 4.2 What licences say (public primary pages, read 15 December 2026)
- **OpenType OS/2 `fsType`** (Microsoft Learn, OpenType 1.9.1, page updated 2025-03-20; section read verbatim):
  installable (0x0000) "may be embedded, and may be permanently installed for use on a remote systems"; restricted
  (0x0002) "must not be modified, embedded or exchanged in any manner without first obtaining explicit permission";
  preview and print (0x0004) "may be temporarily loaded on other systems for purposes of viewing or printing"; editable
  (0x0008) "may be temporarily loaded on other systems"; 0x0100 "must not be subsetted prior to embedding"; 0x0200 "only
  bitmaps contained in the font may be embedded". These are flags the font declares; the governing text is the font's
  licence.
- **SIL Open Font License 1.1** (official text, version 26 February 2007; full page read): the fonts "can be bundled,
  embedded, redistributed and/or sold with any software"; they may not be "sold by itself"; a modified version may not
  use a Reserved Font Name without written permission. This covers the bundled Inter, JetBrains Mono, Noto Serif and
  Noto Sans Symbols 2 (`plugins-effectcraft/assets/fonts/OFL-Inter.txt` and siblings).
- **Commercial desktop and subscription licences**: **unread**. The Adobe Fonts licensing page returned 403. No claim is
  made about what commercial EULAs permit for video output, embedding or project packaging; the design therefore treats
  installed non-OFL faces as "outlines yes, bytes only with grant and fsType".

### 4.3 When the font is absent
Today EffectCraft and FilmCraft resolve unknown families to Inter and flag `missing_font`
(`plugins-effectcraft/crates/text/src/fonts.rs:8`, `plugins-effectcraft/crates/text/src/layout.rs:274`,
`plugins-filmcraft/crates/text/src/layout.rs:240`); PhotoCraft keeps the model, PSD bytes and file pixels until
re-render and offers Resolve Missing Fonts (`plugins-photocraft/crates/doc/src/lib.rs:497` to `:503`). Design: the
document keeps the requested FontId; the plugin sees `Substituted { actual }`; units and keys are unchanged
(rule 1); drawn counts may change (F4); the placement shows "font substituted" and export preflight names the family.
A package font whose package is missing is just a missing font.

## 5. Per editor: seams, native changes, what cannot be hosted

### 5.1 Where each kind binds
- **(a) modifier**. EffectCraft: a plugin animator folded with native ones in `char_transforms`
  (`plugins-effectcraft/crates/render/src/text.rs:336`); units from `layout_doc`
  (`plugins-effectcraft/crates/text/src/lib.rs:225`); FilmCraft: graphic text layer evaluation
  (`plugins-filmcraft/crates/project/src/graphic.rs:370`, `plugins-filmcraft/crates/render/src/graphic_clip.rs:78`);
  PhotoCraft: type layer render (`plugins-photocraft/crates/text/src/lib.rs:184`), time fixed at 0.
- **(b) source**. EffectCraft: Source Text value (`plugins-effectcraft/crates/render/src/text.rs:549`); FilmCraft:
  `TextProps.text` holds (`plugins-filmcraft/crates/project/src/graphic.rs:275`); captions via `captions.setText`;
  PhotoCraft: `type.edit` (`plugins-photocraft/crates/engine-core/src/cmd/type_cmds.rs:1253`).
- **(c) helper**. EffectCraft: `layer.setText` (`plugins-effectcraft/crates/engine/src/cmd/layer/contents.rs:250`)
  behind `doc.text()`; FilmCraft: `graphics.setCharStyle`, `captions.*` behind `doc.text()`; PhotoCraft: `type.edit`,
  `type.setStyle` behind `doc.text()`.
- **(d) effect**. EffectCraft: `text_geom` placed glyphs (`plugins-effectcraft/crates/render/src/text.rs:575`, `:771`);
  FilmCraft: layout glyphs before `render::rasterize`; PhotoCraft: `TextLayout.glyphs` and `glyph_ranges`
  (`plugins-photocraft/crates/text/src/layout.rs:140` to `:144`).
- **(e) font tool**. EffectCraft: `fonts::add_font_data`, `text.fonts`
  (`plugins-effectcraft/crates/text/src/fonts.rs:415`); FilmCraft: `fonts::fallback_for`, family list; PhotoCraft:
  `register_font_data`, `type.fonts`, font library (`plugins-photocraft/crates/text/src/lib.rs:192`).

### 5.2 Native changes needed
- **Stored `CharId` ranges beside text, kept by every edit path and file round trip**. EC: yes; FC: yes; PC: yes (not in
  PSD; regenerated on import); Cause class: host change; Owner: each app's document owner; Deciding test: F1 edits keep
  keys through save and reopen.
- **Grapheme counting (UAX #29 + conjunct rule) and grapheme carets**. EC: add segmentation; FC: has crate, use it
  beyond vertical; PC: has clusters; Cause class: host change; Owner: text engine owners; Deciding test: F1 counts 2 for
  "क्षिति".
- **Fallback by grapheme, not code point**. EC: `plugins-effectcraft/crates/text/src/layout.rs:1265`; FC:
  `plugins-filmcraft/crates/text/src/layout.rs:490`; PC: parley; Cause class: host change; Owner: text engine owners;
  Deciding test: ZWJ fixture: क्‍ष keeps half form with fallback.
- **Pass run language to the shaper**. EC: yes; FC: yes; PC: done; Cause class: host change; Owner: text engine owners;
  Deciding test: Marathi vs Hindi `locl` fixture.
- **Per-unit time evaluation of native animators (`time_offset`)**. EC:
  `plugins-effectcraft/crates/render/src/text.rs:336`; FC: n/a; PC: n/a; Cause class: host change; Owner: EC render;
  Deciding test: walk 1.
- **Per-glyph transforms when drawing text**. EC: exists; FC: **new**: one affine per layout today; PC: **new**, and not
  representable in PSD `TySh`; Cause class: host change; Owner: FC graphics, PC type; Deciding test: a 2,000-unit delta
  set draws within budget.
- **Variable axes**. EC: exists; FC: **new** (no axes in FC); PC: stored, not animated; Cause class: host change; Owner:
  FC text; Deciding test: F3.
- **Word and cluster boxes in `TextLayoutRead`**. EC: yes; FC: yes; PC: yes; Cause class: SDK operation; Owner: doc API
  owner; Deciding test: walks 2, 3.
- **`glyphs@1` plan input (lift the `geometry@1` withholding for text)**. EC: yes; FC: yes; PC: yes; Cause class: SDK
  operation; Owner: compute owner; Deciding test: (d) outline fixture.
- **Timed caption cue input for Processors and exporters**. EC: n/a; FC: yes; PC: n/a; Cause class: SDK operation;
  Owner: C17 owner; Deciding test: walk 5.
- **Transcript word read op**. EC: n/a; FC: yes; PC: n/a; Cause class: SDK operation; Owner: doc API owner; Deciding
  test: walk 6.

### 5.3 What cannot be hosted
- **Installing fonts system-wide (font makers, managers that activate)**. Cause class: policy; Owner: permissions owner;
  Deciding test: install call refused with "save the file and install it yourself".
- **Activating or downloading fonts by name; cloud font services**. Cause class: policy, external dependency; Owner:
  permissions owner; Deciding test: `resolve` of an uninstalled family returns `NotFound`, no request leaves.
- **Cloud transcription or translation (Captioneer, SubMachine options)**. Cause class: policy, external dependency;
  Owner: C10/C17 owners; Deciding test: only local model service routes bind.
- **Copying commercial font bytes into documents or packages**. Cause class: licensing; Owner: legal review; Deciding
  test: `fonts.read` refused on restricted faces; unread EULAs block a general rule.
- **Per-glyph animation in exported PSD as live text**. Cause class: host change, external format; Owner: PC type;
  Deciding test: PSD export writes a frozen rendition and keeps the plugin record.
- **Dictionary word units on the web (Thai, Lao, Khmer, Japanese)**. Cause class: external dependency (dictionary size
  vs web file cap); Owner: PC text; Deciding test: web units report `approximate`
  (`plugins-photocraft/crates/text/Cargo.toml:28` to `:33`).
- **Embedded 608/708 captions in the delivered container**. Cause class: host change, SDK operation; Owner: C17 owner;
  Deciding test: outside this family; see D16 C17.
- **Seeing IME preedit**. Cause class: policy; Owner: doc API; Deciding test: already refused
  (`plugins-home/docs/system/document-api.md:1636`).
- **Extruded 3D titles in FilmCraft**. Cause class: host change (no 3D compositor in FC); Owner: FC; Deciding test: EC
  has extrusion colours (`plugins-effectcraft/crates/engine/src/menus.rs:1112` to `:1118`); FC none.

## 6. Eight walks

Each walk lists the operation sequence; ✔ means a route exists on paper in the SDK at `931edee`, ✗ marks the first
missing step. Nothing has run.

1. **AE072 TextDelay** (EC; also T-AE-007 TextEvo 2). Bind `motion.modifier` to a text layer ✔; read units with word and
   line ✔ (`plugins-home/docs/system/sdk.md:1693`); return per-unit **time offset** so inherited animation replays later
   per unit ✗ — `Delta` has no time field and EC evaluates all animators at one time
   (`plugins-effectcraft/crates/render/src/text.rs:336`). Next: keys that survive text edits (T-AE-007's edge column:
   "must survive edits to the text") ✗, index-seeded today.
2. **AE070 TypeMonkey** (EC). Command reads Source Text through `doc.text()` ✗ first: EC text is only a mapping target
   with no grapheme caret map; then word boxes in composition space ✗ (`layout()` gives lines only); then create layers,
   camera and marker-keyed moves through `tx.motion()` ✔ on paper.
3. **AE069 Pins & Boxes / T-AE-043 TextBox 2** (EC). A shape generator needs the live bounds of another text layer per
   frame ✗ first: Processors cannot read another node's geometry (`geometry@1` withheld,
   `plugins-home/docs/system/sdk.md:420`), though EC computes bounds and line boxes
   (`plugins-effectcraft/crates/text/src/lib.rs:128` to `:130`). Fix: `glyphs@1` with a bounds-only variant.
4. **AE097 Dataclay Templater** (EC, data-driven text). Job picks a sealed TSV snapshot ✔
   (`plugins-home/docs/system/sdk.md:4045`); per row `rewrite` or `link_range` on text layers ✗ first (same EC
   projection gap as walk 2); overflow check from `layout().overflow` ✔ once projected; render queue with row names ✔ on
   paper. The partial audit (D05a) found no missing operation here; it assumed `doc.text()` over EC layers.
5. **PR024 FxFactory Caption Burner** (FC). Bind `raster.effect` on an adjustment ✔; declare the caption cues at time t
   as an input ✗ first (no timed-text port; FC burns captions natively,
   `plugins-filmcraft/crates/captions/src/burn.rs:116`); shape through the host `shape` service as a plan node ✔
   (`plugins-home/docs/system/sdk.md:3461`); composite ✔.
6. **PR103 SubMachine / PR019 Captioneer** (FC). Command reads transcript words with times ✗ first (no transcript op in
   the doc API; FC has `Word { text, start, end }`, `plugins-filmcraft/crates/project/src/transcript.rs:17`); creates a
   graphic clip and text layer ✔ via `graphics.*` mapped to `tx`; per-word reveal needs (a) in FC ✗ (no per-glyph
   drawing).
7. **PR030 FxFactory Easy Counter** (FC). Bind `text.source` to a graphic text layer ✗ first (no such kind; Source Text
   holds only, `plugins-filmcraft/crates/project/src/graphic.rs:7`); today's workaround, a `raster.generator` drawing
   digits through `shape`, loses editable styling and is not counted.
8. **PC102 Fontself Maker** (PC). Panel maps selected shapes to code points ✔ (`doc.vector`); guest compiles a font ✔
   (guest code); saves `.otf` to a picked destination ✔ (§7.8); uses it in the document ✗ first: `fonts().register`
   takes package assets only (`plugins-home/docs/system/sdk.md:3527`); install system-wide is refused by policy.

## 7. Fixtures with expected results

All fixtures use host-pinned Unicode 17 segmentation and fixture fonts whose relevant features are part of the
fixture definition (named below), not claims about any shipping font.

### F1 · Edit an Indic ligature, follow the logical range (exit test)
Text "क्षिति जल" (9 code points, 25 bytes): क ् ष ि त ि ␠ ज ल at bytes 0, 3, 6, 9, 12, 15, 18, 19, 22. Keys c0…c8
by code point. Fixture face: has the क्ष conjunct and the क्त conjunct. A modifier placement saves a range "word with
key c0" and an override `{c0: colour red}`; randomize on.

- **Base**. Graphemes (key: span): c0 [0,12) क्षि · c4 [12,18) ति · c6 ␠ · c7 ज · c8 ल; n: 5; Range follows: c0, c4;
  Saved data: c0 red.
- **E1: replace ष (bytes 6–9) with त**. Graphemes (key: span): c0 [0,12) क्ति · c4 · c6 · c7 · c8; n: 5; Range follows:
  c0, c4; Saved data: c0 red; new id c9 is a member of c0.
- **E2 (from base): delete ् (bytes 3–6)**. Graphemes (key: span): c0 क · c2 षि · c4 ति · c6 · c7 · c8; n: 6; Range
  follows: c0, c2, c4; Saved data: c0 red; c2 red `derived`.
- **E3 (from base): insert "नई " at 0**. Graphemes (key: span): n0 न · n1 ई · n2 ␠ · then base keys; n: 8; Range
  follows: c0, c4; Saved data: unchanged; ordinals +3.
- **Undo E2**. Graphemes (key: span): as base; n: 5; Range follows: c0, c4; Saved data: c2's derived copy becomes
  `absorbed`, c0 red.

Expected: the range always resolves to the logical word starting at c0; random streams of c4, c7, c8 are identical
before and after E2 and E3 (keys unchanged). EffectCraft today, for contrast: 9 character slots, glyphs at 0 and 4
only; E3 changes n from 9 to 12, so `random_order(n, seed)` reorders every unit.

### F2 · Reverse the animation order of a right-to-left line
Text "سلام 2026" in a right-to-left paragraph (9 code points, 13 bytes). By UAX #9 the digits resolve to Arabic
numbers at level 2 and draw left to right; the space between joins the Arabic run. Graphemes 9; drawn units 8
(lam-alef merged, fixture face has it as a required ligature). Stagger 0.1 s per drawn unit, spaces excluded (7
units). Logical: س 0, لا 1, م 2, 2 3, 0 4, 2 5, 6 6.

| Order option | Start time (s): س · لا · م · "2" · "0" · "2" · "6" | First to move |
|---|---|---|
| Logical (default) | 0.0 · 0.1 · 0.2 · 0.3 · 0.4 · 0.5 · 0.6 | س, right edge |
| Reverse (logical reversed) | 0.6 · 0.5 · 0.4 · 0.3 · 0.2 · 0.1 · 0.0 | "6", last digit |
| Visual left to right | 0.6 · 0.5 · 0.4 · 0.0 · 0.1 · 0.2 · 0.3 | first "2", left edge |
| Visual right to left | 0.0 · 0.1 · 0.2 · 0.6 · 0.5 · 0.4 · 0.3 | س |

Expected: Reverse and visual left-to-right differ only inside the number; on the pure Arabic line "سلام عليكم" they
coincide. Alef never receives its own delta. EffectCraft today can reverse only by animating Offset the other way,
which equals "Reverse" over 9 code-point slots with an empty slot for alef; it has no visual order.

### F3 · Animate a variable axis per word across a line break
Fixture face "Fixture Var", `wght` 100–900, default 400; advances in em at 400 / 900 (fixture data, linear in
between): Type 2.10 / 2.45, moves 2.90 / 3.40, with 2.00 / 2.30, weight 3.05 / 3.55, space 0.25. Text "Type moves
with weight", 48 px, left-aligned box 400 px wide. Base layout at 400: line 1 "Type moves with" = 7.50 em = 360 px;
adding " weight" needs 3.30 em = 158.4 px → 518.4 px > 400, so "weight" is on line 2 (146.4 px). Modifier: word i
gets `wght` 400 + 500 · sᵢ, sᵢ = clamp((t − 0.25 i) / 0.5, 0, 1), by word ordinal.

| t (s) | s₀ s₁ s₂ s₃ | Line 1 width | Line 2 width | Break |
|---|---|---|---|---|
| 0.00 | 0 0 0 0 | 360.0 px | 146.4 px | before "weight" |
| 0.75 | 1 1 0.5 0 | 8.50 em = 408.0 px (8.0 over) | 146.4 px | unchanged |
| 1.25 | 1 1 1 1 | 8.65 em = 415.2 px (15.2 over) | 170.4 px | unchanged |

Expected: word ordinals run 0–3 across the break (line 2's word is 3, not 0); later words on line 1 shift right as
earlier words widen; the break never moves; line 1 overflows from t ≈ 0.646 s (for 0.5 ≤ t ≤ 0.75 its width is
7.85 + (t − 0.25) + 0.6 (t − 0.5) em, which reaches 400 / 48 = 8.333 em there) and the host reports `overflow`.
FilmCraft fails this fixture today (no axes); EffectCraft has the axis per character, not per word.

### F4 · Replace a font with a fallback mid-animation
Text "office", Source Text hold key at frame 120 (24 fps, t = 5.000 s) changes the family from "Fixture Liga" (has an
`ffi` ligature) to "Fixture Missing" (not installed; resolves to a substituted face without that ligature). Stagger:
start = 4.8 s + 0.1 s × ordinal, ramp 0.3 s, so at frame 119 (4.9583 s) and 120 (5.0 s):

| Unit | grapheme ordinal | s at 119 | s at 120 | drawn ordinal 119 → 120 | s at 120 by drawn ordinal |
|---|---|---|---|---|---|
| o | 0 | 0.528 | 0.667 | 0 → 0 | 0.667 |
| f (first) | 1 | 0.194 | 0.333 | 1 → 1 | 0.333 |
| f (second) | 2 | merged into ffi | 0.000 | — → 2 | 0.000 |
| i | 3 | merged into ffi | 0.000 | — → 3 | 0.000 |
| c | 4 | 0.000 | 0.000 | 2 → 4 | 0.000 (start 5.0 → 5.2 s) |
| e | 5 | 0.000 | 0.000 | 3 → 5 | 0.000 (start 5.1 → 5.3 s) |

Expected: with grapheme ordinals no unit's timing changes; the ffi glyph (drawn at s = 0.194 by key c1) becomes three
glyphs, two of them at their own value 0.000 — an unavoidable visual change. With drawn ordinals c and e start
0.2 s later than they would have, a timing pop the author chose. Keys c0…c5 are unchanged; the placement shows "font
substituted: Fixture Missing"; the document still names Fixture Missing; export preflight lists it.

## 8. Checkpoint

- **Editors must change**: all three store `CharId` ranges and count by grapheme; EC and FC fall back by grapheme; EC
  evaluates native animators per unit time; FC gains per-glyph drawing and axes; PC gains per-glyph drawing and a frozen
  PSD rendition.
- **What can still go wrong**: harfrust cluster merging assumed from source defaults, not run; GB9c behaviour backed by
  crate source but the annex text was excerpt only; commercial font licences unread; record sizes are proposals.
- **Requested investigations**: (1) run F1 and the ZWJ half-form fixture against the EC and FC engines at the pins to
  confirm cluster merging and the per-code-point fallback risk; (2) decide where `CharId` ranges live in each file
  format (EC project, `.fcproj`, PhotoCraft native and PSD) and their migration; (3) a licence review of the common
  commercial font EULAs before `fonts.read` ships.
