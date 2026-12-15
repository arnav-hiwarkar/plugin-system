# R18b · Recheck of gap resolutions, revision 2

> **Integrator note (Fable, 15 December 2026).** Task R18b, returned by 08:27 UTC. Independent recheck of [D18
> revision 2](D18-gap-resolutions-r2.md). All 31 registration points exist. The crosswalk counts section is blocked;
> no gap has a single deciding test with numbers. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R18b · pins confirmed before reading: EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`,
PhotoCraft `f488dbacd4bb`, craft-libs mirror `51a9d4eea55d`; craft-libs objects read at `a7dccb62`, `33be3562` and
`9ed0b22e`; plugins-home `ed2af48` for revision 1 and `cases.tsv` (300 unique IDs, count). Opus Medium independent
review; source reading and arithmetic only. Nothing was built, run or fetched. Chapter under review: D18 revision 2
(420 lines, count). All figures below are counts unless marked (arith).

Verdict in one line: G4 accept; G1, G2 and G3 revise. The registration inventory holds. The crosswalk attribution
cannot be reproduced from the TSVs. No deciding test has a numeric pass line. The G3 exclusion withdraws a
recording path that PhotoCraft ships today, and the chapter does not say so.

## 1. Registration points (31)

All 31 locations exist at the pins. Exact: 29. Off by one line inside the right item: 2. Wrong: 0.

| # | Result | Note |
|---:|---|---|
| 1 | exact | `STILL_EXTENSIONS` at :104, `is_importable` at :135–141 |
| 2 | exact | `open_reader` sniff chain |
| 3 | exact | `supports_video_codec` |
| 4 | exact | :182 calls FC's global `reader_openers()`/`openers()`; EC registers nothing. "Fn" describes FC's lists |
| 5, 6 | exact | `still_format`; `decode_still` EXR planes branch (:1801 `is_exr`) |
| 7 | moved 1 | `OutputFormat` enum at render_queue.rs:517 exact; the encoder `match fmt` is encode.rs:377, :378 is its first arm |
| 8, 9, 10, 11, 12 | exact | `importAs` router; FC `is_importable`; `Opener` + `open_bytes(extra)`; `register_opener` :410; registry + `register_reader_opener` :187 |
| 13 | moved 1 | `openers()` is codecs/lib.rs:159–161; :158 is its doc comment |
| 14 | exact | `VideoDecoderFactory` video.rs:184; `register_video_decoder` lib.rs:113; `make_video_decoder` :126–134 |
| 15–24 | exact | MKV audio match; `still::sniff`; encoder registries; probes :259/:295/:315; `StillFormat`; interchange `Format`; caption gate; `CaptionFormat`; PC `Route` |
| 25, 26 | exact | craft-libs `Format`/`detect`, `Format`/`decode_with` at `a7dccb62` (row 26 blob absent from the plugins-craft-libs mirror; read from another local clone by the tree's blob ID) |
| 27–30 | exact | PC export if-chain; `Opener`/`ReaderOpener` at both pins; `open_reader_within` :309 |
| 31 | exact | the definition of FC's own `open_reader_within`; consumers are `plugins-filmcraft/crates/engine/src/media_pool.rs:768`, `:1034` and `plugins-filmcraft/crates/engine/src/previews.rs:575` |

Does each register what the chapter says?
- Decoder factory: yes. Row 14 is a real codec-level registration taking the sample entry, tried in order before
  rejection (`plugins-filmcraft/crates/codecs/src/lib.rs:126–133`). The chapter's correction of R18 holds: :144
  belongs to `software_video_decoder` (`plugins-filmcraft/crates/codecs/src/lib.rs:138–145`).
- Exporter: partly. Rows 17–18 register sample **encoder** factories
  (`plugins-filmcraft/crates/export/src/registry.rs:109`, `:245`), not container writers or export targets.
  Row 19's `Format` enum stays closed, so no exporter can be registered.
  The chapter states this correctly ("Closed includes consumers that cannot add targets").
- Edit group: `Session::edit_group` (`plugins-filmcraft/crates/engine/src/lib.rs:1374`) is an engine method, not a
  registration. The chapter treats it as a change boundary, which is accurate.
- Class inconsistency: row 30 (craft-libs `open_reader_within`, caller-supplied slices) is Fn, while row 31 (FC's own
  function of the same shape) is Closed. Align them: 11 Fn / 20 closed, or 10 / 21 with row 30 also Closed.
  No other count changes.

## 2. R18's earlier findings

| Finding | Status | Evidence in revision 2 |
|---|---|---|
| G1 open, (g)–(l) from decoded bytes | closed | R1 lists hidden solo, Multiply precomp (i), reversed depth (j), expression opacity (l). R2 lists encoded vs linear PSD (h), EXR semi-alpha (g), super-white (k). Rule line 37 decodes "as the named reader would". No tolerance number and no reader named (§4, §6) |
| G2 open, four test changes | closed | R3: unlinkable keyed entry ("linked fn" rejected), previous-version save, relink/consolidation, healthy proxy with guest removed. Landing moved to FC row 14 |
| G3 open, extended table plus FC gate | closed in words only | AE060 shift and PR010 marker read/delete appear only as prose (lines 286–289). The 20-row table is unchanged. No start-time op site is named; `layer.sequence` (`plugins-effectcraft/crates/engine/src/cmd/layer_menu.rs:1203`) is a fixed native stagger |
| G4 blocked, policy | closed | README item 1 at line 9 holds at `ed2af48` |
| C1 Preserve Transparency | closed | `plugins-effectcraft/crates/render/src/layers.rs:729–735` confirmed. Only the disposition table cites it, which is enough |
| C2 sample-entry rejection | closed, R18 corrected | :133 rejects; :144 is the software fallback |
| C3, C4 kinds.md | closed | 1082 and 1148–1149 hold at `ed2af48` |
| C5 Nothing silent | closed, R18 corrected | Principle 5 starts at 00-spine.md:36 at both `919f517` and `ed2af48`; R18's :35 is the end of principle 4 |
| C6, C7, C9, C10 | closed | 2488–2490; README :9; prop.rs:1634; distinct pins and FC cancellation-only use |
| C8 BRIEF increments | closed in words only | Only the disposition table mentions it. The body no longer cites BRIEF, so nothing was corrected in the text |

All 49 case IDs the chapter cites (ranges expanded) are in `cases.tsv`.

## 3. Attribution recount

**Rule.** Unit is a TSV row: (block, id), 200 rows per crosswalk. A row is unresolved if its status is gap, cannot
or unknown. Its primary blocker is its **first `needs` token**. XAE and XPR both state this rule. XPS states "first
deciding capability", which is not a TSV column. Token map:
G1 `layered-output`;
G2 `formats media-identity demux vendor codec output mux exr png dds ktx webp svg`;
G3 `document-edits script-runtime edits actions batch gesture gestures rename transaction replay commands command`;
G4 `network service`.

| Crosswalk | Unresolved | G1 | G2 | G3 | G4 | None |
|---|---:|---:|---:|---:|---:|---:|
| XAE | 151 | 0 | 4 | 25 (19 edits, 6 script) | 6 | 116 |
| XPR | 158 | 0 | 16 | 16 | 26 (24 network, 2 service) | 100 |
| XPS | 178 | 0 | 10 | 8 | 4 | 156 |
| Total | 487 | **0** | **30** | **49** | **36** | **372** |
| D18 r2 | – | 2 | ≥15 | 85 | 36 | not stated |

Sensitivity (first gap token anywhere in `needs`): G1 1, G2 36, G3 121, G4 39, none 290.

Differences:
- **G1, 2 vs 0.** Both AE001 rows lead with `endpoint-pair` (U5, placed pairs). `layered-output` occurs once, in
  fifth place on C AE001. PC077, PC078 and PC083, which the chapter's own header table puts under G1, lead with
  `exr`, `exr` and `layers`. G1 is real but never primary.
- **G2, ≥15 vs 30.** The XAE cell names "T/C AE093 and AE094", but those lead with `vector-interchange`. The
  chapter's own boundary paragraph says editable interchange is outside all four gaps. The format-first XAE rows are
  AE042, AE092, AE095 and AE096. XPR adds vendor, output and demux rows: PR082, PR083, PR085, PR087, PR102,
  T-PR-006 and T-PR-015 besides PR084/PR086. XPS adds PC079 and PC082. "≥" hid a count that was available.
- **G3, 85 vs 49.** 50 of the 85 come from XPS's capability table (34 + 9 + 7). That table is a judgment not
  recorded in the TSV. By first token XPS has 8: PC019, PC036 ×2, PC062, PC118 ×2, PC121 ×2. The chapter says it
  read "only the permitted crosswalk Markdown", so its figures come from the Markdown summaries, not from the rows.
- **G4, 36 vs 36.** The totals match by coincidence. Composition: XPR 26 (incl. LucidLink `service`) against
  D18's 24; XPS 4 against 6. PC082 TinyPNG leads with `png`. XPS's 6 again comes from its capability table.
  All 36 rows are status cannot.
- **NET1, 46 vs 36.** Same 600-row scope. NET1 classes each row by its defining dependency in any position:
  AE +1 (AE098 leads with `external-bridge`), PR +1 (FxFactory licensing), PS +8 (PC001, PC002, PC066 and PC122
  as targets, plus case rows such as PC082). 46 − 36 = 10 (arith).
- **Gap rows in none of the four:** 372 of 487 unresolved rows (count), 76% (arith). Restricted to status gap:
  338 of 406. The chapter's boundary list (3D, text, vector, tracking and others) names these categories but no count.

## 4. Deciding tests

The chapter maps G1→R1–R2, G2→R3–R5, G3→R6–R7, G4→R8. No gap has one deciding test.

| Fixture | One experiment? | Pass line a reviewer can apply? | Numbers |
|---|---|---|---|
| R1 | no, 8 scenes | "compare independently decoded layers" | tolerance "bounded to qualified quantization", no figure. G1/20's 1/255 appears only in the disposition table |
| R2 | no, 6 writer cases over 3 editors | binary for refusal; equality undefined | none |
| R3 | no, ~9 checks | binary per check | none needed |
| R4 | one | binary: no partial set | none needed |
| R5 | one | **missing**: "enough headroom", "product-approved seek and memory caps" | none |
| R6 | one, three walks | yes: step-7 failure leaves no effects or history; one Undo per edit | adequate |
| R7 | no, stroke plus Job | binary checks; cap value unstated | cap missing |
| R8 | one | yes: refusal | adequate |

**G2 UHD long-GOP (R5).** The chapter gives assumptions (UHD, 8-bit 4:2:0, 2 s look-ahead, 60-frame GOP) and a list
of things to report: misses, p95/p99, peak memory, first picture, worst seek. It gives **no thresholds**: no
allowed miss count, no p99 limit, no seek or memory cap, no headroom figure, no run length. Budget (arith, from
12,441,600 B/frame):

| fps | Frame budget | Raw video | 2 s look-ahead | Cold 60-frame GOP at cadence-rate decode |
|---:|---:|---:|---:|---:|
| 24 | 41.667 ms | 298,598,400 B/s | 597,196,800 B (569.53 MiB) | 2.5 s |
| 30 | 33.333 ms | 373,248,000 B/s | 746,496,000 B (711.91 MiB) | 2.0 s |
| 60 | 16.667 ms | 746,496,000 B/s | 1,492,992,000 B (1,423.83 MiB) | 1.0 s |

The chapter's own figures check out: 768,000 B/s audio and the 10 s drain at 24 decodes/s against 30 fps. The
required end-to-end time per frame must include broker read, demux, decode, validation, copy and upload, so the
decode share is below the budget by an amount the chapter does not set.

## 5. G3 exclusion: what it withholds

Cases whose stated task needs a guest-dependent step inside a native recorded action or Batch:

| Case | Task (`cases.tsv`) | Why withheld |
|---|---|---|
| PC019 | Perfectly Clear: correction "for batches" | XPS tests a batch replay of the guest correction |
| PC053 | TK9: masks "plus actions" | XPS tests "replay a channel-mask action on two documents" |
| PC062 | Web Sharp Pro: export "in batch" | batch of guest resize/sharpen; D17 PC5 is partial |
| PC118 | ActionBrowser 2: launch a saved action by name | a guest launching native action playback is generic dispatch, kept out of the offer |

Not withheld by this rule: PC101 (guest-driven loop over typed ops, R6), PC083 (guest-run export), PC036 and PC068
(live gestures, not recording), PC121 (one transaction).

What the user is told: **nothing is specified.** The chapter says "refuse to record or replay". It gives no
message, no point of refusal (record time, playback time or Batch start) and no named-unavailable state like G2's.
It also does not mention that PhotoCraft records Wasm plug-in runs today. `plugin.run` runs the sandboxed
WebAssembly filter (`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:1–5`, `:118–129`) and is
`journal: true` (`:317`). `replayable` admits journaled commands
(`plugins-photocraft/crates/engine-core/src/actions_record.rs:268–280`), and Batch executes recorded IDs
(`plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:1377–1378`). The first release therefore
removes a working recording path. The chapter should say so and describe the user-visible behaviour.

## 6. G1: who is the named reader?

The chapter never names one. "Named reader" appears in the rule and in R1–R2 without an identity. Today in this
workspace:

| Format | Readers in the workspace today | Can recompose layers? |
|---|---|---|
| PSD | PC `import_psd` (`plugins-photocraft/crates/io/src/lib.rs:1192`); EC `import_psd_comp` (`plugins-effectcraft/crates/engine/src/cmd/file.rs:693`) | yes, by each app's own blend model, which is not specified as the reader model |
| PSD | FC `still::sniff` → `psd::sniff` (`plugins-filmcraft/crates/media/src/still.rs:34`) | no, flattened still |
| Layered EXR | PC `exr_parts` (`plugins-photocraft/crates/io/src/exr_parts.rs:1`, parts and channel groups as layers) | yes as layers; compositing model unstated |
| Layered EXR | EC `exr_planes` (`plugins-effectcraft/crates/media/src/pool.rs:1801`); FC `still::exr` (`plugins-filmcraft/crates/media/src/lib.rs:357`) | no, picture or channels of one footage item |
| FC interchange | FC `interchange::import` (`plugins-filmcraft/crates/interchange/src/lib.rs:327`), formats `:96–112` | editorial structure only; no pixel recomposition |

External readers (Photoshop, Nuke, Resolve, Premiere) cannot be run under the rules, so in practice the reader can
only be one of these. The chapter must pick one per format, with its blend and transfer model, or say none
qualifies. If none qualifies, separate-layer delivery is refused everywhere in the first release.

Bake on the same screen: **not specified.** The rule says "offer a separately approved bake ... use a fresh output
demand". That reads as a second approval, possibly on a second screen. R1 checks that refusal preserves the
prior file but not that a bake is offered.

## 7. Disposition sample (every third: rows 1, 4, … 58; 20 rows)

| Row | Finding | In text? |
|---:|---|---|
| 1 | C1 | yes (coupling, line 35) |
| 4 | C4 | yes, line 82 |
| 7 | C7 | yes, line 296 |
| 10 | C10 | yes, lines 94–98 |
| 13 | G1/2 B hidden | text general (lines 20–22); **R1 omits video-off B** |
| 16 | G1/5 adjustment | yes, line 35 and R1 |
| 19 | G1/8 linear PSD | yes, R2 |
| 22 | G1/11 Preserve Transparency | yes, line 35 and R1 |
| 25 | G1/14 motion blur | **no**: absent from the text and from R1, which the row names |
| 28 | G1/17 remap on B | **no**: absent from the text and from R1 |
| 31 | G1/20 8/16 bpc | partial: no 1/255 or depth case in R2 |
| 34 | G1/23 premultiplication | partial: R2 tests semi-alpha, not zero alpha |
| 37 | G2 registration | yes, table and R3 |
| 40 | G2 unavailable source | yes, line 84 and R3 |
| 43 | G2 encode | yes, R4, R5 |
| 46 | G3 operations | yes: table row 1, absences, queries at line 284 |
| 49 | L3 call memory | yes: R2 pressure, D04 r3 bullet |
| 52 | GR1-O1 | yes, rule |
| 55 | GR1-O4 | yes, D04 r3 bullet |
| 58 | R18 factory site | yes, lines 87–88; confirmed at source |

Reflected 15, partial 2, missing 3 (counts). Every miss is a G1 row whose named fixture does not contain the case.

## 8. What D38 makes unnecessary

D38 is delivered, not accepted, and it did not read D18. If its base is adopted:
- G1 lines 39–41 (bind member identities to the ticket, publish the set once) and R4's partial-set check: D38 cuts
  set records (H22) to native export work and replaces receipts with a sink tag (H21). Reduce to one pointer.
- G3 lines 228–243 (Jobs; gesture replay): D38 merge 7 folds command edit, proposal, staging, gesture result and Job
  commit into one Change, and H35 keeps the Job lane. Replace with a pointer to D15 and D38 §2.
- Playback table row "Native helper tier": deletable only if the owner upholds D38 H43. The chapter cites R38 against
  that cut, so keep it until the owner decides.
Not D38-driven, but deletable from a gap chapter: the "Codec statements" section repeats R13c and decides nothing
here. The L2/L3 disposition rows belong to D04 revision 3.

## 9. Verdicts

| Gap or section | Verdict | Exact change |
|---|---|---|
| G1 | revise | Name the reader per format (§6) and the tolerance per format and depth; add motion blur, remap, video-off B, zero alpha to R1/R2; state where the bake offer appears |
| G2 | revise | Give R5 numbers (§4); fix row 7 to encode.rs:377 and row 13 to :159; align row 30/31 class |
| G3 | revise | Add the shift-time and marker read/delete ops as table rows with sites or "absent"; state the refusal message and point; record the PC `plugin.run` withdrawal and list PC019, PC053, PC062, PC118 |
| G4 | accept | – |
| Header table | revise | Move AE093/AE094 out of G2 (interchange); match G4 IDs to the recount |
| G1 section | revise | as G1 |
| G2 prose, registration inventory | accept | nits above |
| Playback arithmetic | revise | thresholds missing |
| Codec statements | accept or move out | – |
| G3 section, 20-op table | revise | as G3 |
| G4 section | accept | – |
| Crosswalk counts | block | Missing: a rule applied to the TSV rows, with the row IDs per gap. Present figures are not reproducible |
| Disposition | revise | carry G1/2, G1/14, G1/17 into R1; G1/20, G1/23 into R2 |
| Fixtures | revise | numeric pass line in R1, R2, R5, R7 |
| Downstream edits | accept | add the PC recording withdrawal to D11 |

**Three required changes.**
1. Replace the crosswalk table with a count from the TSV rows under a stated rule, with row IDs. This recount gives
   G1 0, G2 30, G3 49 and G4 36 primary rows, and 372 of 487 unresolved rows in none of the four. Reconcile with
   NET1's 46 (§3).
2. Give R1, R2 and R5 numeric pass lines. For R1/R2: the named reader per format and an error bound per channel
   and depth. For R5: the frame budget per cadence (41.667, 33.333 or 16.667 ms), allowed deadline misses over a
   stated run length, a p99 bound, and seek and memory caps. "Product-approved" is not a threshold.
3. In G3, state the user-facing refusal: the message, and whether it fires at record time, playback time or Batch
   start. Record that PhotoCraft's journaled `plugin.run` loses Actions and Batch recording in the first release.
   Name the withheld cases PC019, PC053, PC062 and PC118, and add the refusal to R7.
