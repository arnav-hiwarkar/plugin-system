# R31c · Fresh review of text and type, revision 3

> **Integrator note (Fable, 15 December 2026).** Task R31c, file written 08:39 UTC. Review of [D31 revision
> 3](D31-text-type-r3.md), with a Unicode special-casing file read for the split-range case. Its proposed register
> text is recorded under L-056 in [LIMITS](LIMITS.md). **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R31c · pins confirmed by command: plugins-effectcraft 212e73e0a0af, plugins-filmcraft
9a5b06ca4b9f, plugins-photocraft f488dbacd4bb, plugins-craft-libs 51a9d4eea55d, wordcraft 26fd9123a6e3.
Opus Medium independent review; source reading only. Under review: `D31r3/D31-text-type-r3.md` (cited D31r3:n).
The Unicode file SpecialCasing.txt 17.0.0 (header `SpecialCasing-17.0.0.txt`, dated 2025-07-31) **was read** in
one public fetch. The fetch did not return line numbers, so the data lines below are quoted from the file but the
supervising reviewer's line range 239 to 250 is not reconfirmed by number. Condition definitions (After_I,
Not_Before_Dot, Final_Sigma) live in the core standard, chapter 3, which was not read: those are **to verify**.
All numbers below are counts unless they are identifiers, line numbers or code points. Nothing was run.

## 1 · Crossing-scope cases under revision 3 as written

Unicode data read in the standard file (quoted verbatim):
`0307; ; 0307; 0307; tr After_I;` · `0049; 0131; 0049; 0049; tr Not_Before_Dot;` (same lines for `az`) ·
`03A3; 03C2; 03A3; 03A3; Final_Sigma;` · `FB01; FB01; 0046 0069; 0046 0049;`. So in Turkish, I before U+0307
takes the default lowercase i (the dotless rule is negated by the dot), and the dot has an empty lowercase.
Two independent rules on two scalars, the second reading the first as context. Condition semantics: **to verify**.

### Case T · Turkish lowercase of `[I U+0307]A`, run language tr, key A with saved overrides

| Step | Revision 3 as written | Determined? |
|---|---|---|
| Split request, write range = I only | D31r3:62 requires write scope over complete source graphemes. I + U+0307 is one extended grapheme (U+0307 is Extend, **to verify**). D31r3:74 says it "fails the grapheme boundary check". | Yes, but the check is language-independent: the split also fails in root or en. |
| What `map` returns for the split | D31r3:13 allows `Refused`. Whether the scope check runs before `map` (no result computed) or `map` computes `[(i,{0})]` plus the out-of-scope deletion of index 1 and admission then refuses, is not said. D31r3:72 says denied context refuses "before reading it" but this is a write-scope, not a read, failure. | **No.** Missing sentence M1 below. |
| Refused whole? | D31r3:66-67 "fails the whole request. No substring fallback, silent widening". | Yes. |
| Dot scalar after refusal | D31r3:67 plus fixture C, D31r3:229 "unchanged bytes and history on refusal". | Yes (bytes). |
| Dot's style run | Only "no history or mutation" for Stale/Conflict (D31r3:50). Scope refusal has no normative non-mutation sentence; style is implied by "bytes" only for captions. | **No.** M2. |
| Animation keys and saved values | Reconciliation runs only in the owner gate on a committed result (D31r3:43-47). Not stated for refusal. | Implied, not stated. M2. |
| Undo history | Fixture C "history"; D31r3:51 closes PC typing coalescence "around a successful Change only". | Yes for history; revision counter and redo stack not named. M2. |
| Whole-cluster request | D31r3:75 "emit i from I, account for the removed dot, retain the cluster key". | Yes. |

`map` for the whole cluster, from D31r3:34: `[(i, {0})]`; index 1 is in no origin set, so the complement records
its rule-backed deletion (D31r3:17, :39). Index 1 is consulted context for I's decision and a material source of
nothing. Resegmentation: old grapheme A nominates its earliest descendant `[i]`, so the result is `[i]A`, saved
values follow A, the dot's style run disappears with the dot (only a protected dot blocks, D31r3:76). One undo
step. I accept this outcome.

What the chapter does not determine for the author: which component refuses, the reason code, and the text.

M1 (add after D31r3:74): "Scope admission runs before `map`: a write range that splits a source grapheme
returns `Refused(SplitsCharacter)` with no projected result, whatever the language."

M2 (add after D31r3:51): "Every refusal or Conflict, including scope and grapheme refusals, leaves the snapshot
scalars, style and language runs, key table, saved values, revision, selection generation, typing coalescence and
undo and redo stacks identical, and records no history entry."

Author sentence (add to D31r3:97 block): "Lowercase was not applied because the selection covers only part of
one character (I with a dot above), whose parts change together; select the whole character to change it."

**Locale exposure.** The whole-cluster result is Turkish only where a tr or az run tag reaches the service. In EC
and FC graphics no text language exists (§2), so D31r3:30-31 resolves to root: `[I U+0307]A` lowercases to
`[i U+0307]A` (dot kept, both singletons). The author sees a dotted i with an extra dot and no warning. The only
Turkic case code in the workspace, wordcraft/crates/engine/src/cmd/tools/typing.rs:231, maps I to U+0131 whenever
the run is Turkic and keeps the dot, ignoring Not_Before_Dot and After_I: a ready negative witness for fixture C.

### Case S · Greek final sigma at a range boundary

Text `ΑΣΑ` (keys A B C), run el, lowercase with write range = `ΑΣ` only, context read granted for the paragraph.

* D31r3:34 evaluates predicates on original context, so Final_Sigma sees the following Α outside the write range
  and Σ is not final: result `ασΑ`, keys A B C unchanged, origins singletons. Write scope is respected because
  Α is only read. Correct, and better than wordcraft/crates/engine/src/cmd/format.rs:674 and :861, which evaluate
  `prev`/`next` on the selected substring only and would emit ς here.
* Context read denied beyond the selection: D31r3:72 gives a generic refusal before reading. Determined.
* Next Α in a different language run (say en): D31r3:31 "Reject ... mixed effective languages within a case
  dependency". Final_Sigma is not language-tailored, so whether this refuses is undetermined: "case dependency" is
  not defined. M3: "A case dependency is the set of scalars read by a language-tailored rule; language-independent
  context such as Final_Sigma reads across language runs without refusal."
* Author sentence: none needed on success. Note for authors: case is a one-time edit; later typing after ς does
  not re-evaluate it. Final_Sigma's word-boundary definition is **to verify**.

### Case L · Uppercase only f of `[f]A [i]B` drawn as an fi ligature

* Write range `[f]` is a complete grapheme, so admission passes. `map` gives `[(F,{0}), (i,{1})]`, keys A B.
* D31r3:69-71: the neighbour i, outside the grant, changes glyph (ligature glyph → separate i). "Refuse if a
  neighbour outside the grant would change glyph, grouping ... unless that specific derived layout effect was
  captured", and "Never move a partly granted ligature". As written this **refuses** a one-letter case edit in
  any word the font ligates (fi, fl, ffi), and in Arabic every edit changes a neighbour's joining form, so it
  refuses nearly every Arabic edit whose grant is not the whole word. Determined, but the wrong rule.
* Contrast U+FB01 itself (one scalar, one grapheme): uppercase gives `0046 0049` from the data line, `[F]A [I]N1`
  by the ß rule (D31r3:91). Determined and consistent.
* M4 (replace D31r3:70-71 first clause): "Glyph, grouping and position changes of unchanged neighbour scalars
  caused by reshaping are admitted derived layout effects; refuse only when a scalar, style, language, key or
  saved value outside the grant would change." Keys follow scalars, not glyphs (the chapter's own row 5).
* Author sentence under M4: none. Under the current text: "Not applied: the change would alter how a neighbouring
  letter outside your selection is drawn; widen the selection to the whole word."

## 2 · Where the locale comes from

| Editor | Source at the pin | No tag | Mixed |
|---|---|---|---|
| EC | No text language in plugins-effectcraft/crates/keyframe/src/text_doc.rs or crates/text/src (search found none). Only the interface language, default "system" (plugins-effectcraft/crates/engine/src/settings/prefs/sections.rs:28), which D31r3:31 rightly bars. | Always root. Turkish, Azeri, Lithuanian unreachable. | Cannot arise. |
| FC graphics | No language field in plugins-filmcraft/crates/project/src/graphic.rs. | Always root. | Cannot arise. |
| FC captions | Track-level `language` (plugins-filmcraft/crates/project/src/caption.rs:161), default "en" (:187). Import uses argument, else TTML xml:lang, else "en" (plugins-filmcraft/crates/engine/src/captions.rs:299-301; the test at plugins-filmcraft/crates/engine/src/captions/tests.rs:524 confirms SRT gets "en"). | Never untagged: an untagged Turkish SRT is asserted "en", so root casing runs under a false tag. | One language per track; per-cue mixing impossible. |
| PC | Per-run `CharStyle.language: Option<String>` (plugins-photocraft/crates/doc/src/text.rs:126), set at plugins-photocraft/crates/engine-core/src/cmd/type_cmds.rs:488, used for shaping at plugins-photocraft/crates/text/src/layout/style.rs:174. No document language found. OS locale is read only for CJK fallback (plugins-photocraft/crates/text/src/cjk.rs:109). | Root. | Runs can split inside a grapheme (I tr, dot en): D31r3:31 refuses. Correct. |
| WordCraft (comparison) | Per-char resolved run lang, else session `editing_lang` (wordcraft/crates/engine/src/cmd/format.rs:677-681). | Session language, which D31r3 would call machine state. | Per char. |

Required: the chapter needs this table and one rule (M5): "The case operation names its language; the host uses
it only where the run is untagged, shows the resolved language in the preview, and treats FC's import default
'en' as untagged unless the user or the file set it."

## 3 · Who computes `map`

D31r3:15 assigns it to a "shared native text service". None exists. At the pins, the editors hold raw data and
display-only case paths, none of them authored, locale-aware or origin-producing:

* EC: authored text and runs plugins-effectcraft/crates/keyframe/src/text_doc.rs:418, edit ranges
  plugins-effectcraft/crates/engine/src/cmd/text_edit.rs:476. Display all-caps takes the first uppercase scalar
  only (plugins-effectcraft/crates/text/src/lib.rs:293), so ß draws as one S.
* FC: graphic runs plugins-filmcraft/crates/project/src/graphic.rs:275, cue lines
  plugins-filmcraft/crates/project/src/caption.rs:148; display caps `upper_single` keeps ß unchanged
  (plugins-filmcraft/crates/text/src/layout.rs:341-347).
* PC: splice plugins-photocraft/crates/engine-core/src/cmd/type_cmds.rs:666; display caps only when byte length
  is equal (plugins-photocraft/crates/text/src/layout/shaping.rs:164-170,
  plugins-photocraft/crates/text/src/fonts.rs:264).
  Normalisation appears only in find/replace
  (plugins-photocraft/crates/engine-core/src/cmd/edit_menu_cmds/find_replace.rs:58)
  and export names.
* No authored case or NFC/NFD command was found in any of the three editors.

So "refuse without verified origins" refuses **all** semantic case and normalisation requests in the first
release, in every editor, not most. The chapter should say so plainly. An animator can still: animate per
grapheme with keys that survive native typing, paste and literal replace; use native all-caps or small-caps
style flags (display only, keys untouched, and drawn differently per editor for ß); make literal edits through
the typed Change path (fresh keys on expansions).

## 4 · The eight worked strings

| Row | Animator expectation | Judgement |
|---|---|---|
| 1 marks keep A | Override stays on what is left | Keep. |
| 2 lone RI keeps A | Broken flag still animated | Keep; rare, scalar editors only. |
| 3 family split | Right family pops to defaults | Keep, but admit interior grapheme splices only where the native writer already allows them. |
| 4 Hangul NFD | Same unit | Keep. |
| 5 fi split | i gets its own delta back | Keep; expected. |
| 6 a→aa literal all fresh | Fixing a letter by find/replace should keep its animation | **Change.** Replace-all is a common animator act; losing every override on every match costs more than the rule saves, and r2 notes a plain rewrite to the same string keeps A and C. Rule: the first output grapheme of a literal replacement inherits the key of the first replaced grapheme; the rest are fresh. This matches row 7 and gives one author rule. |
| 7 ß→SS first inherits | Second S has defaults | Keep; documented. |
| 8 RTL logical reveal | Hebrew reader expects ALEF first | Keep. |

Collision witness (RI-D fresh though from B): keep; the author sentence at D31r3:97 covers it.

## 5 · Withheld outlines

D31r3:155 withholds guest outlines, distance fields, installed bytes and shape extraction. Crosswalk rows that
need glyph contours: AE020 (plugins-home/docs/system/plan/design/crosswalk/XAE.tsv:121 "current glyph points"),
AE028 (XAE.tsv:58 and :129 "live outline"), AE071 (XAE.tsv:172 "glyph compositions"), PR026 (XPR.tsv:61 and :127
"editable extrusion"), 4 cases (count). PC014 uses raster coverage and is unaffected; PC102 builds font data
from drawn artwork, so only its system-install step is touched.

Coverage at D31r3:198-208 counts all 4 as partial, which is consistent with withholding, but the "Missing" lists
name outline need for AE028 only. AE028 is also both counted partial and "reserved" (D31r3:201 and :208): pick
one. If reserved, the line reads 29 targets, 5 whole, 22 partial, 1 reserved, 1 gap (counts).

## 6 · Different pictures per sink

D31r3:122-132 states per-sink differences and "Refuse each unqualified sink independently" as design text. The
only author-facing sentence (D31r3:97) is about keys. Nothing tells an author that one body draws different
wrapping, mask edges and baseline in EC titles, FC graphics and FC captions, that PC shows a static pose, or that
in the first release every sink refuses. Status: **not stated to the author**. Add at bind (D31r3:111): "This
recipe runs nowhere yet; when a destination qualifies, it may wrap and anti-alias differently in titles,
graphics, captions and still type."

## 7 · Withheld findings

| ID | Withheld from users | Turkish case bearing |
|---|---|---|
| B1 | Any plugin per-character animator on any sink (0 qualified, count). | None. |
| B2 | Case and normalisation edits that keep keys; only literal edits remain. | The scope rule is now decided on paper (split refused, whole cluster `[i]A`). B2 **cannot close**: no service exists, EC and FC graphics have no language, FC captions mislabel untagged files "en", refusal non-mutation is unstated (M2), and the only Turkic code in the workspace gets this case wrong. At best "scope closed in words only". |
| C1 | Sync-critical positive-latency wet audio in EC beside picture. | None. |
| C6 | Text driven by retimed or mixed sound. | None. |

## 8 · Verdicts

| Section | Verdict and exact change |
|---|---|
| Host ownership of identity | Revise: add M2, M5 and "In the first release every semantic case and normalisation request is refused in EC, FC and PC." |
| Scope checked before and after | Revise: add M1, M3, M4 and the Turkish author sentence. |
| Eight worked edits | Revise row 6 to first-grapheme inheritance; keep the other 7 (count). |
| Animator and drawing contract | Revise: add the author-facing per-sink sentence (§6). |
| Rights and adoption | Accept. |
| Coverage | Revise: resolve AE028; name outline need in AE020, AE071, PR026 missing steps. |
| Falsifiers | Revise fixture C: untagged EC root result, FC "en" default, PC split-language run, sigma boundary, ligature neighbour, WordCraft typing.rs:231 as negative witness. |
| R31b disposition | Accept; B2 stays withheld. |

Three required changes: (1) M1 plus M2, a normative pre-`map` grapheme refusal with field-by-field non-mutation
and the author sentence; (2) M5 plus M3, a per-editor language source, explicit language on the operation, FC
"en" default treated as untagged, and "case dependency" defined; (3) M4, admit neighbour reshaping as a derived
layout effect so ligatures and Arabic joining do not refuse single-letter edits.

### Register text for the crossing-scope finding

Limit: A semantic case or normalisation request whose write range splits a grapheme, or whose result would change
a scalar, style, key or saved value outside the authorised graphemes (Turkish lowercase of I before U+0307), is
refused whole, and until a host text service with a per-editor language source exists every such request is
refused in EC, FC and PC.
Remedy: Check grapheme scope before `map`, leave text, style and language runs, keys, saved values, revision and
undo and redo stacks identical on refusal, tell the author the selection splits a character whose parts change
together and offer the whole cluster with consent, so that a whole-cluster request under a tr or az run yields
`[i]` with the cluster's original key in one undo step.
Deciding test: In PC with a tr run holding `I U+0307` under key A with a saved override, lowercase I alone and
then the whole cluster: the first must leave a byte-identical snapshot, key table and undo stack, the second must
give `[i]A` with the override and one undo step, and the same whole-cluster request on an untagged EC layer must
show root and yield `[i U+0307]A`.
