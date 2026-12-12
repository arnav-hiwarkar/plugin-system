# Contradictions and missing contracts between design chapters

12 December 2026 · Synthesis of checked research, not a plan of record · Part of `docs/system/needs/`, under [the
spine](../00-spine.md)

This file lists every conflict between design chapters that the eleven independent checks in [checks/](checks/)
confirmed. A conflict a check refuted is in section 12, with the reason. Items are deduplicated across checks and
grouped by the chapter that should change. The matching list of gaps is in [GAPS.md](GAPS.md).

How to read a row.

- **Places** gives each file with its section or lines, and what it says. Line numbers are the ones the checks quote.
- **Checks** names the check and its own item number, so every row can be traced.
- **Settled** names a decision in [decisions.md](../decisions.md) that already answers it. "Pending" means the
  decision's "Pending small fixes" table lists the edit. "No" means nothing decides it yet.
- **Fix** is one line, with the chapter that must change.
- "Missing contract" marks a row where one chapter names something no chapter defines.

Two standing rules settle many rows. D51 makes `sdk.md` the single author-facing API, so where `kinds.md` and `sdk.md`
spell a trait differently the SDK wins. D27 makes an app's offer the truth, and `kinds.md`:21–22 says the app chapter
wins on host lists.

## 1. Confirmed by three or more checks

| Id | Conflict | Checks | Settled |
|---|---|---:|---|
| X-001 | Core shader compute still assumed after D39 | 6 | D39, pending |
| X-003 | Command question types | 6 | D45 and D52, pending |
| X-020 | Group file publication: atomic or per file | 6 | No |
| X-002 | `anim@1` missing from the registry | 5 | D43, pending |
| X-070 | Permission to write own placement data | 4 | No |
| X-004 | `nest@1` has no wire form and conflicting scope | 4 | No |
| X-060 | Apps that claim inference but are not inference hosts | 4 | D27 |
| X-102 | App chapters carry requests that decisions already answered | 4 | Each by its decision |
| X-011 | An Opened hook against "opening runs nothing" | 3 | D24 |
| X-091 | Path buffers still f32 in the engine | 3 | D22 and D54; pending table wrongly says done |
| X-036 | Chart refresh through a consume-once transfer | 3 | No |
| X-038 | One display list or separate screen and plot lists | 3 | D20 and D51 |
| X-103 | Passive overlay used for interaction | 3 | D42 |

The five most serious, in order: X-070 and X-071 (the gate's answer differs between the SDK and three other chapters);
X-020 (what a failed export leaves on disk is undefined); X-079 (resume from a checkpoint is promised but a job has no
way to yield); X-004 (three kinds rely on an extension with no wire form); X-065 to X-067 with X-060 (the hard-case
table marks cases "Covered" that no contract backs).

### Counts

There are 108 items, X-001 to X-108. Thirteen were confirmed by three or more checks. Ten are already in the "Pending
small fixes" table. Another 41 are answered, in whole or in part, by a decision or a standing rule; only the chapter
text is wrong. 57 have no answer yet. Nine are missing contracts. X-064 and X-108 are weaker than the rest: conditional
offers and a tension.

| Section | Chapter that should change | Items |
|---|---|---:|
| 2 | `kinds.md` registry and extensions | 9 |
| 3 | `kinds.md` kind contracts | 42 |
| 4 | `kinds.md` host lists | 13 |
| 5 | `kinds.md` hard-case tables | 5 |
| 6 | `sdk.md` | 13 |
| 7 | `document-api.md` | 7 |
| 8 | `engine.md` and `compute.md` | 5 |
| 9 | `permissions.md`, `persistence.md`, `native.md`, decisions | 7 |
| 10 | App chapters | 7 |

Section 3 is large because `kinds.md` repeats author-facing signatures that D51 moved to `sdk.md`. Many of its rows name
a second chapter in the Fix column; they are listed under `kinds.md` because the first statement is there.

## 2. `kinds.md`: registry and extensions (§3.2)

| Id | Places and what each says | Checks | Settled | Fix |
|---|---|---|---|---|
| X-001 | `kinds.md` §2.1:291 and §3.2:1852, `sdk.md`:656–657 and :1793 assume compute passes in the core shader. D39, spine §5:239–242 and `native.md` §6:552 make the core fragment-only and put compute under `gpu-compute@1` | ae-render 1; ae-session 19; film X11; photo 10; material-texture-ani C4; light 11 | D39, pending | Apply D39 in kinds §§2.1, 3.2 and sdk §5 |
| X-002 | D43 and `ui.md`:253 require `anim@1`. `kinds.md` §3.2:1837–1881 calls its 40 rows the "single complete list" and has no such row | ae-render 2; ae-session 5; film X11; audio 11; office-notes X5 | D43, pending | Add the row to kinds §3.2 |
| X-003 | `kinds.md`:1320–1324 and :1872 say two question types are core. `document-api.md` §8:1079–1083 and `sdk.md` §5.10:1353–1356 are incomplete. D45 and D52 put choice, node, text and number in core and point, distance and angle under `prompts@1` | ae-session 4; photo 13; vector-fig X6; design-deck-pdf F; cad-fab R1; office-notes X4 | D45, D52, pending | Apply the split in kinds §§2.7, 3.2, document-api §8 and sdk §5.10 |
| X-004 | `kinds.md`:1855 lists `nest@1`. `kinds.md`:562 and :580 offer it on both vector kinds, which that row excludes. `compute.md`:239 has no plan operation for it and `sdk.md` §3.6 no builder. Missing contract | ae-render 12; ae-session 20; vector-fig 7; material-texture-ani G-MTA-09a | No | Add one plan operation in compute §3 and fix the row's kind list in kinds §3.2 |
| X-005 | `kinds.md`:1873 offers `batch@1` on "io.*". `kinds.md`:1244 and :1261 give codec and preview no extensions; line 1816 names only importer and exporter | ae-session 21 | No | List the eligible kinds in kinds §3.2 |
| X-006 | `sdk.md` §3.6:325 binds `preview@1` to a command or a page. `kinds.md` §3.2:1871 says commands only; `kinds.md` §2.8:1451 gives pages taps only | photo 11; light | No | Say "command" in sdk §3.6; a page hosts the UI |
| X-007 | `kinds.md`:1940 has a baker job use `gpu-compute@1`. The row at `kinds.md`:1852 does not apply to jobs | material-texture-ani C5 | No | Fix the case or the row in kinds §§3.2, 4 |
| X-008 | `kinds.md` §5:1990 (K39) has a command with `geometry@1`. `kinds.md`:1845 does not apply it to commands | vector-fig X11 | No | Fix K39 in kinds §5 |
| X-009 | `kinds.md`:1881 binds `show@1` to element kinds only. `deckcraft.md`:68 offers show ink through `tool.pointer`; `ui.md`:763–764 and :814–829 define no show gesture | design-deck-pdf E | No | Define a show-scoped tool admission in kinds §3.2 or drop it from deckcraft |

## 3. `kinds.md`: kind contracts (§§1–2)

| Id | Places and what each says | Checks | Settled | Fix |
|---|---|---|---|---|
| X-010 | `kinds.md`:1584 registers two events on one hook. `sdk.md`:1624–1626 says one entry listens to one event | ae-session 22 | D51 | Separate entries in kinds §2.11 |
| X-011 | `kinds.md`:1560–1565, :1584 and :1594–1596 and `sdk.md`:1624 advertise an Opened event, delivered on reload. D24, spine §9:327–329 and `persistence.md`:623–625 forbid any entry call caused by open | ae-session 11; photo 9; design-deck-pdf G. Light says `adapter.md` §4.1:755–756 already defers it | D24 | State in kinds §2.11 and sdk §5.15 that the event waits for the next admitted demand |
| X-012 | `kinds.md`:215 and :1629 give checks two seconds. `permissions.md` §13:1042 and `engine.md` §10.2:1185 give a hook 50 ms of work and 250 ms elapsed | light | No | Say in kinds §§1.7, 2.11 how many checks share the window |
| X-013 | `kinds.md` §2.1:400–402 says a Processor entry has no session code. D42 and spine Appendix A:441–442 allow its `interact@1` part | vector-fig X10; light | D42 | Add the exception to kinds §2.1 |
| X-014 | `ui.md` §5.4:693–695 says a command "can drive a tool". `kinds.md` §2.9:1507–1508 says it is not a plugin tool | ae-session 6; cad-fab X09 | No | Reword ui §5.4 as a host pick (`adapter.md`:328–334) |
| X-015 | `kinds.md`:1170–1173 requires an importer `sniff` method. `sdk.md`:1394–1402 and :1459–1461 choose by manifest magic without running the entry | ae-session 23; film X6 | D51 | Drop `sniff` from kinds §2.6; allow an explicit file-type choice |
| X-016 | `kinds.md`:1226–1228, :1249 and :1259 put codec and preview work in compute. `sdk.md`:561 and :1477–1491 give both a session context | ae-session 18; film X5 | No | Split session setup from pure buffer work in sdk §5.11 |
| X-017 | `kinds.md`:1172 and :1198 run importers and exporters in the job lane. `permissions.md`:1038 gives them the Provider budget | film X15 | No | State one lane in permissions §13 |
| X-018 | `kinds.md`:1149–1153 requires connector `schema` and streamed `pull`. `sdk.md`:184, :560 and :1484 register it as a Library with `search` and `fetch` | ae-session 24 | D51 names the trait | Say in sdk §5.11 how rows, revision and cancel are delivered |
| X-019 | `designcraft.md`:366 pairs write-back and editable placeholders with a pull-only connector (`kinds.md`:1149–1157) and an atomic field (`document-api.md`:799) | design-deck-pdf 7 | No | Remove write-back from designcraft §8 or see GAPS T-33 |
| X-020 | `kinds.md` §2.6:1195 and :1210–1212 and `adapter.md` §2.10:430–433 require atomic exporter groups. `permissions.md` §6:643–655 makes one file the publication unit. `persistence.md`:705–708 permits partial publication. `lightcraft.md` §7:283 allows partial batches | ae-session 12; film X7; vector-fig X8; design-deck-pdf H; material-texture-ani C6; light | No. D26 only separates edits from files | Define the group boundary in kinds §2.6 and permissions §6: one container is atomic, separate files report per file |
| X-021 | `kinds.md`:1201 and `adapter.md`:421 name `FamilyPlan` and `page::Imposition`. `sdk.md`:1409 returns `Staged` only; `document-api.md`:945–968 has no `Imposition` type. Missing contract | cad-fab X04; design-deck-pdf 5 | D21 gives the model | Define the plan types in sdk §5.11 and document-api §7.10 |
| X-022 | `kinds.md`:1942 promises imposition with Preview. `ui.md`:473 and :479–481 feed a preview from a placement, entry or stack, not a typed plan | design-deck-pdf 6 | No | Add a plan preview source in ui §3 |
| X-023 | `kinds.md`:2041 says the host posts toolpaths. `solidcraft.md`:202 says the plugin is the post | cad-fab X05 | No | Pick one; change the other chapter |
| X-024 | `kinds.md`:1797, :1864 and :2043 speak of "`files` range reads". `permissions.md`:625 and :632 copy and hash the whole picked file | cad-fab X07 | No | See GAPS T-07; until then remove "range reads" from kinds |
| X-025 | `kinds.md`:2040 promises best-so-far on cancel. `kinds.md` §2.10 and `sdk.md`:1574 do not define it | cad-fab X08 | No | Define `Partial` in sdk §5.14 |
| X-026 | `kinds.md` §2.10:1526–1528 and `engine.md` §6.3 give a job its own instance. Spine §4 and D47 give one session instance per package | photo 15 | D47 | Align kinds §2.10 and engine §6.3 |
| X-027 | `kinds.md` §2.2:496–497 puts progress 1 on the last frame. `filmcraft.md`:275 and :285–292 differ | film X1 | No | Fix kinds §2.2 |
| X-028 | `kinds.md`:486–488 and :498 freeze the last frame for a missing side. `filmcraft.md`:269–270 and `compute.md`:164 differ | film X2 | No | State one policy in kinds §2.2 |
| X-029 | `kinds.md` §2.1:297–303 gives `rgba32f`. `compute.md` §2:70 and :101–104 and `photocraft.md` §4:230–233 describe CMYK and Lab layouts | photo 2 | No | Add layout negotiation to kinds §2.1 |
| X-030 | `kinds.md` §2.3:705–722, `compute.md` §8:960 and D17 run the stroke stage in compute. `photocraft.md` §4:288–290 runs it in session code. `sdk.md` §5.6 differs from both | photo 1; material-texture-ani C2 | D17 | Fix photocraft §4 and sdk §5.6 |
| X-031 | `kinds.md`:702 states a wrap seam test. `compute.md`:967–968 states a different one | material-texture-ani C13 | No | Align kinds §2.3 with compute §8 |
| X-032 | `kinds.md`:742–749 defines `Sample`. `texturecraft.md`:212 uses a different shape | material-texture-ani C14 | No | Fix texturecraft §4 |
| X-033 | `kinds.md` §2.12:1735–1736 says widgets are pure event replay. `figcraft.md` §4:210 and `persistence.md` §13:990–996, :1137–1138 store state | vector-fig 2 | D25 partly | State one model in kinds §2.12 |
| X-034 | `kinds.md`:1731 says everyone who opens the document can use a widget. `kinds.md`:1740 and :1745, `persistence.md`:551 and D24 say it needs the package and runs nothing on open | vector-fig 4 | D24 | Reword kinds §2.12 |
| X-035 | `kinds.md`:1663–1668 and :1682 promise saved ascent and descent for inline elements. `persistence.md`:286 `MeasuredFallback` stores size, baseline and text only | design-deck-pdf C | No | Add the metrics to persistence §2 |
| X-036 | `kinds.md`:1758 promises chart refresh through a transfer link. `document-api.md` §11:1239–1255 and `permissions.md` §2:202–212 deliver a confirmed value once. `deckcraft.md`:184 asks for fresh consent | vector-fig X9; design-deck-pdf 4; office-notes X3 | No | Remove refresh from kinds §2.12 or define a grant (GAPS T-33) |
| X-037 | `kinds.md`:1073 uses `common::Structure` and `page::Contrast`. `document-api.md`:618–627 and :945–968 declare neither. Missing contract | design-deck-pdf 9 | No | Declare them in document-api §7 or drop them |
| X-038 | `kinds.md`:1652–1656 and :1674–1682 have separate screen and plot lists. `sdk.md`:1677 says one list serves screen, print and plot | vector-fig X5; design-deck-pdf B; cad-fab X02 | D20, D51 | Express the plot path in sdk §5.16 |
| X-039 | `kinds.md`:2174 and `pdfcraft.md`:174–182 let a command start host signing. `document-api.md`:1034–1049 has no such operation. Missing contract | design-deck-pdf 8 | No | Add the operation to document-api §8 |
| X-040 | `kinds.md`:1792–1793 makes macros typed recorded steps. `tooling.md` §12:1129–1134 treats a script program as a macro | ae-session 17 | O4 defers scripts | Keep scripts apart in tooling §12 |
| X-041 | `kinds.md`:1794 makes `asset.model` inference weights. `effectcraft.md`:549, `materialcraft.md`:49 and `texturecraft.md`:48 use it for 3D models. `kinds.md`:1910 stores models in placement data | ae-render 9; material-texture-ani C8 | No | Rename one meaning in kinds §2.13 |
| X-042 | `kinds.md`:1781 lists three `asset.lut` formats. `sdk.md`:1715 lists one | film X10 | D51 | Align the list |
| X-043 | `kinds.md` §2.8:1478 allows overlay hit regions for tooltips. `ui.md` §5.3:689 says no hits | light | No | Define passive host hover in ui §5.3 |
| X-044 | `kinds.md`:884–892 names `activate`, `Tail::Samples` and an error status. `sdk.md`:1164–1179 and :1273 name `prepare`, `Tail::Frames` and no error status. `soundcraft.md` §3.3 has three traits | audio 1 | D51 | Rewrite kinds §2.5 and soundcraft §3.3 from the SDK |
| X-045 | `kinds.md`:972–973 and :922–923 allow note inputs on effects and analysis inputs on note effects. `sdk.md`:1194 and :1196 allow neither | audio 2 | D51 | Add the two builders (GAPS T-30) or fix kinds |
| X-046 | Tool signatures: `kinds.md` §2.9:1502–1505 and `ui.md` §5.4:698–710 against `sdk.md` §5.13:1545–1558 | vector-fig X2 | D51, pending | Follow the SDK |
| X-047 | Vector author plan: `kinds.md`:559–561 against `sdk.md` §5.4:915–920 | vector-fig X3 | D51, pending | Follow the SDK |
| X-048 | `element.widget`: `kinds.md`:1643–1650 against `sdk.md` §5.16:1664–1673 and :1703 | vector-fig X4 | D51, pending | Follow the SDK |
| X-049 | `Decoder` in `kinds.md`:1232–1241 against `Codec` in `sdk.md`:1486; plan signatures `kinds.md`:338 and :397 against `sdk.md`:825 and :2805 | film X16, X17 | D51, pending | Follow the SDK |
| X-050 | Two `cad.feature` traits in kinds and sdk | cad-fab X03 | D51, pending | Follow the SDK |
| X-051 | Placement data is written through a placement method in `kinds.md`:196–199 and `document-api.md`:541–545, and through `tx.set_placement_data` in `sdk.md`:1590 | vector-fig X7; light | D51, pending | Follow the SDK |

## 4. `kinds.md`: host lists against app chapters

D27 and `kinds.md`:21–22 settle who wins: the app chapter. Each row still needs the registry edited, and the offer
tested.

| Id | Places and what each says | Checks | Fix |
|---|---|---|---|
| X-052 | `kinds.md`:142 and :1846–1847 say FilmCraft offers depth, motion and `scene@1`. `filmcraft.md`:323–325 does not | film X13 | Fix the kinds host column |
| X-053 | `kinds.md`:1692 and :1878 make StencilCraft an Element host with `entity@1`. `stencilcraft.md`:53, :119 and :236 do not; it also uses `io.preview` as a live proof viewer | cad-fab R5 | Fix kinds; define the proof viewer |
| X-054 | `kinds.md`:1875 offers `reactor@1` in CADCraft. `cadcraft.md`:253 does not | cad-fab X06 | Fix one |
| X-055 | `kinds.md`:828 names NoteCraft tables as a `table.function` host. `notecraft.md`:54–56 does not | office-notes X1 | Fix kinds §2.4 |
| X-056 | `kinds.md` §2.6:1129 and `adapter.md` §11:1284 host `asset.source` in every app but one. `lightcraft.md` §2:87, `soundcraft.md`:74 and `loopcraft.md`:70–71 drop it | light 6; audio 9 | Fix kinds; local sources need no network |
| X-057 | `lightcraft.md` §2:74 and :79 host `element.field` and `asset.dictionary`. `kinds.md`:1713–1715 and :1791 omit LightCraft | light 5 | Fix kinds; define the metadata and vocabulary schemas |
| X-058 | `kinds.md`:1790 omits LightCraft for shaders; :1792–1793 give every app snippets and macros. `lightcraft.md` §2:81 and :90 say the reverse | light | Fix kinds §2.13 |
| X-059 | `pdfcraft.md`:38 and :63–69 list a host OCR-model seam, omit `text.completion` and close `asset.source`. `kinds.md`:1043, :1129, :1791 and :1794 say the reverse | design-deck-pdf D | List the intended offers in one place |
| X-060 | `kinds.md`:1854 lists inference hosts as EC, FC, PC, LC, WC. `designcraft.md`:400, `deckcraft.md`:237 and :257 and `loopcraft.md`:302 build on local models. `photocraft.md` §8:439–449 counts rows buildable on inference that the profile does not admit | design-deck-pdf 3; audio 10; photo 8; with X-065 and X-066 | Remove the claims or add the offers (GAPS T-10) |
| X-061 | Clip editing is an effect with `clip@1` in `kinds.md`:1809 and :1937 and `ui.md`:769, and an element in `soundcraft.md`:70 and :817 and `loopcraft.md`:67 | audio 8 | Choose one owner (GAPS T-31) |
| X-062 | `effectcraft.md`:92 allows `ui.page` only for preferences and render settings. `ui.md`:781 and :809 and `kinds.md`:1448 give it a workspace | ae-render 8 | Fix effectcraft §2 |
| X-063 | `effectcraft.md` §4 lists a "Sound" plan input. No registry extension provides it | ae-render 13 | Add an extension or drop the input |
| X-064 | Offers the checks call conditional or unresolved: `temporal@1` for LightCraft (`kinds.md`:1842 against `lightcraft.md` §2:88–89); `live@1` for VectorCraft; `workspace@1` for FigCraft | light 2; vector-fig 6, 8 | Decide each offer in the app chapter |

## 5. `kinds.md`: the hard-case tables (§§4–5)

| Id | Places and what each says | Checks | Fix |
|---|---|---|---|
| X-065 | K24 at `kinds.md`:1975 promises speech recognition. `compute.md`:1020–1022 admits no such model | film X9 | Mark K24 not covered |
| X-066 | K75 at `kinds.md`:2026 marks OCR and handwriting "Covered". `kinds.md`:1854 excludes PdfCraft from inference; `compute.md`:996–1027 has no OCR service | design-deck-pdf 2 | Mark K75 not covered, or add host OCR (GAPS T-36) |
| X-067 | K80 at `kinds.md`:2031 marks `table.fork` (`kinds.md`:1898) "Covered". `document-api.md` §7.6 does not define it | office-notes X2 | Define the fork in document-api §7.6 |
| X-068 | Case 30 at `kinds.md`:1937 gives permissions "None". `sdk.md`:2053 needs `media.read` for samples; `permissions.md`:146 needs `document.edit` to store the result | audio A2, 8 | Fix the case row |
| X-069 | K21 at `kinds.md`:1916 and :1972 is "Covered in hosts with an expression evaluator". `document-api.md`:653 and :665–667 name `ExpressionPlan` without a shape. Missing contract | ae-session 2 (an overclaim, not a direct conflict), A01 | Define the plan in document-api §7.1 |

## 6. `sdk.md`

| Id | Places and what each says | Checks | Settled | Fix |
|---|---|---|---|---|
| X-070 | `sdk.md` §5.14:1590 and §7.6:2047 say writing own placement data (`common::OwnData`) needs no permission. `permissions.md` §2:146–149, `persistence.md` §2:189–193 and `document-api.md` §5:536–539 require `document.edit` | ae-render 5; film X3; audio A1; light | No. D51 settles spelling only | Require the grant in sdk §7.6. Film and audio class this as an owner call |
| X-071 | `sdk.md`:1595 and :2047 say reading own frames needs no permission. `document-api.md`:1215 requires `media.read`. `kinds.md`:1914 and the EC059 row in `effectcraft.md` and `filmcraft.md`:596 give a third reading | ae-render 6, 7; film X4 | No | One answer in sdk §7.6 and the case rows |
| X-072 | `sdk.md`:735–746 gives Feedback the previous output only. `compute.md`:1317 has a `history_array` | ae-render 4 | No | Align sdk §5.1 with compute |
| X-073 | `sdk.md` §5.1.8 describes overlay data. `ui.md` §2.9 and D42 use `interact@1` handles | ae-render 10 | D42 | Rename and remodel in sdk §5.1.8 |
| X-074 | `sdk.md` §4.6:508–511 says a preset holds parameters only and merges. `persistence.md` §9:856–871 stores opaque state and supports Replace. `ui.md`:261–263 uses packaged JSON paths. `lightcraft.md` §4:201–204 carries stages | ae-session 13; light | D54 fixes file format only | One payload and two modes, in sdk §4.6 |
| X-075 | `document-api.md`:298–299 limits the static catalogue to four classes. `sdk.md`:1466 asks for `CatalogueKind::Swatch` | ae-session 14 | No | Agree the classes |
| X-076 | `document-api.md`:470–472 takes `CopyMode` on duplicate and a parent and slot on move. `sdk.md`:1957–1959 has `duplicate(id, place)` and `move_to(id, place)` | ae-session 15 | D51 picks the spelling | Say in sdk §7.3 how `place` carries copy policy |
| X-077 | `sdk.md`:2086 offers clipboard text, image or data. `document-api.md`:1253–1255 allows plain text at first. `filmcraft.md`:554 and :634–635 assume image clipboard and reveal, which `permissions.md`:170 and :178 refuse | ae-session 16; film X12 | No | Gate other formats in sdk §7.8; fix filmcraft |
| X-078 | `sdk.md` §8.5:2168–2172 gives per-user package settings and a 64 MiB store with no permission. `permissions.md` §§1, 6:26 and :666–682 give per-entry settings and a disposable cache, with no such store | light | No; `sdk.md`:3191–3192 leaves the quota to the owner | Align sdk §8.5 with permissions §6 (GAPS T-09) |
| X-079 | `engine.md` §11.3:1338 calls a job one call. `permissions.md` §13:1041, :1048–1050 and `engine.md` §10.2:1184 budget finite units. `sdk.md` §5.14:1570–1579 has no yield token, though `kinds.md` §3.2:1873 promises resume from a checkpoint. Missing contract | light | No | Define the unit-to-call mapping in engine §11 and sdk §5.14 (GAPS T-02) |
| X-080 | `kinds.md`:798–799 lists vector 2 and 3 value types; `sdk.md`:1145–1146 has no 3-vector. `sdk.md` §5.5 sockets differ from `kinds.md` §2.3 and D22. `materialcraft.md`:199 and `texturecraft.md`:198 withhold sockets that `kinds.md`:686–690 grants | ae-session 9; material-texture-ani C1, C7 | D22, D51 | Align sdk §§5.5, 5.8 |
| X-081 | `soundcraft.md` §§3.5–3.6 has `Modulation`, `Midi2` and ramped `Param` events. `sdk.md`:1257–1258 has eight event bodies and none of those. `loopcraft.md`:107–108 has a `Tuning` ramp. `engine.md`:920 has "sorted 24-byte records" with no layout | audio 3 | No | One generated event layout in sdk §5.9.2 |
| X-082 | `soundcraft.md`:193–194 and :249 define stream slots and `streams()`. `sdk.md` §5.9 has neither. Missing contract | audio A5 | D51 | Add to sdk §5.9 or remove from soundcraft |

## 7. `document-api.md`

| Id | Places and what each says | Checks | Settled | Fix |
|---|---|---|---|---|
| X-083 | `kinds.md`:1332 and :1338 use a `ShiftKeys` edit. `document-api.md` §7.1:646–654 lists seven edits and no shift | ae-session 1 | No | Add the edit or change the example |
| X-084 | `photocraft.md` §3:132–136 uses `create_adjustment`, `replace_selection`, `write_mask` and `create_channel`. `document-api.md` §7.3:713–731 does not list them | photo 4 | No | Align §7.3 with the app chapter |
| X-085 | `photocraft.md` §4:236–250 binds the active selection as a Processor input. `kinds.md` defines no such input. Missing contract | photo 3 | No | See GAPS T-25 |
| X-086 | `document-api.md` §7.6 and `gridcraft.md` §3:99–103 list different workbook operations | office-notes X6 | No | Align §7.6 |
| X-087 | `document-api.md` §7.11 gives the `cad` family six methods. `cadcraft.md`:118–119 and `solidcraft.md`:101 rely on more | cad-fab X10 | No | Align §7.11 (GAPS T-19) |
| X-088 | `document-api.md` §7.12:998–1025 has nine catalogue operations. `lightcraft.md` §3:119–154 and :96–98 still ask for the wider set | light | D14 | Trim lightcraft or extend §7.12 (GAPS T-18) |
| X-089 | Saved snaps have no validity rule after the geometry changes. Missing contract | cad-fab R3 | No | Add the rule to document-api §7.11 |

## 8. `engine.md` and `compute.md`

| Id | Places and what each says | Checks | Settled | Fix |
|---|---|---|---|---|
| X-090 | Overrun rules: per processor 25 % of the block (`kinds.md`:214); the graph 50 % (`soundcraft.md`:569); `soundcraft.md`:585 counts a call over "its share" and defines no share. Three suspend thresholds (`kinds.md`:214; `compute.md`:946 and `soundcraft.md`:585; `engine.md`:1197–1198). Late output kept (`engine.md`:1335) or discarded (`soundcraft.md`:601–602). A trap ends the session (`soundcraft.md`:584) or counts to three (`engine.md`:1285) | audio 5, A4 | No | One definition in engine §§10–11; the others cite it |
| X-091 | `engine.md` §8.1:922 lists f32 point pairs and no `r32uint`. `kinds.md`:554–555, D22 and D54 require f64 cubic contours | ae-session 10; cad-fab X01; material-texture-ani C3 | D22, D54. The pending-fixes table marks engine.md "Done" | Fix engine §8.1 and the pending table |
| X-092 | Flush-to-zero is set by the host (`kinds.md`:860; `engine.md`:1334; `sdk.md`:1271) and cleared on entry (`compute.md`:941; `soundcraft.md`:458–459). Web output is within −120 dBFS (`engine.md`:1432) or bit-identical (`soundcraft.md`:734) | audio 4 | No | State one rule in engine §11 |
| X-093 | `compute.md`:478 puts `craft_surface` under `draw@1`. `compute.md`:809 and `texturecraft.md`:47 do not | material-texture-ani C10 | No | Fix compute §4 |
| X-094 | `kinds.md`:1842 allows up to 64 temporal samples. `compute.md`:302 and `sdk.md`:741 allow 32 within ±10 s; `compute.md`:297 says the tighter limit wins | ae-render 3 confirms; film says it is not a conflict | No | Print 32 in kinds §3.2 |

## 9. `permissions.md`, `persistence.md`, `native.md` and the decisions

| Id | Places and what each says | Checks | Settled | Fix |
|---|---|---|---|---|
| X-095 | `permissions.md` §13:1068–1070 speaks of a "256 MiB instance cap" for larger offline work. `engine.md` §10.2:1188–1192 states the instance limits differently | photo 12 | No | One table, in engine §10.2 |
| X-096 | `persistence.md`:563 gives `asset.shader` one fallback. The `surface` shader has none | material-texture-ani C9 | No | Add the row to persistence §4 |
| X-097 | `lightcraft.md` §6:253 offers "export without missing stages". `persistence.md` §4:499–507, §5:657–659 and §6:697–698, :727–728 forbid waiving a block | light | No | Fix lightcraft §6: a matching rendition or an authored bypass |
| X-098 | `soundcraft.md`:823 and :826 send libraries over about 3 GiB to native and assume 64-bit memory. `engine.md`:1180 and :1192, `native.md`:892 and D3 allow neither. `solidcraft.md`:179 sends solvers to native against the helper's limits | audio A3; cad-fab X11 | D3 | Fix both app chapters |
| X-099 | `soundcraft.md` §4.9 and `loopcraft.md` §4 keep foreign plugin formats in process. RULES rule 1, spine:160 and `persistence.md`:1092 forbid it | audio 12 | RULES 1 | Remove from both app chapters |
| X-100 | D9 and `engine.md`:1407, :1412 run web audio in the worklet. `soundcraft.md`:614–618 renders on the main thread; `loopcraft.md`:161–163 leaves it open | audio 6 | D9 | Fix both app chapters |
| X-101 | D54 lists shader source forms and omits `surface`, which D23 names | material-texture-ani C11 | No | Amend D54 in decisions.md |

## 10. App chapters

| Id | Places and what each says | Checks | Settled | Fix |
|---|---|---|---|---|
| X-102 | Stale requests. `lightcraft.md`:384–398 asks for what D12, D14, D15 and D16 decided, and :96–98 counts eleven families against spine §6:263–268. CAD app chapters carry requests that D21 and D46 answered. `pdfcraft.md`:360–361 says fixes cannot express a tag-tree edit, against D30. `photocraft.md`:493–495 keeps dialog slots that D36 replaced | light 12; cad-fab R4, X12; design-deck-pdf A; photo 6 | Yes, each by its decision | Delete the stale text in each app chapter |
| X-103 | A passive overlay is used for interaction. `photocraft.md` §8:401 and :429, `lightcraft.md` §8:313 and `anicraft.md`:257 put editable points on `ui.overlay`. `ui.md` §5.3:683–689 gives it no hits, capture or keys; D42 puts handles in `interact@1` | photo 5 (in part); light 4; material-texture-ani C12 | D42 | Move the points to a tool or `interact@1` in each app chapter |
| X-104 | `lightcraft.md` §2:72 puts grid badges on `ui.overlay`. D33, `kinds.md` §2.6:1276–1280 and `ui.md` §6.1:771 give item badges to `ui.decorations` | light 3 | D33 | Fix lightcraft §2 |
| X-105 | `filmcraft.md`:614 (FC088) uses a "graph FFT" for a live `audio.effect`. D9 pins live audio to a guest instance with no graph | film X8 | D9 | Fix the row |
| X-106 | `photocraft.md` §4:216 and §6:333 describe the final raster rendition differently; `persistence.md` §4 holds the rule | photo 14 | No | Fix photocraft §§4, 6 |
| X-107 | `vectorcraft.md` §10:384–385 runs a snap provider on every move; `kinds.md` §2.6:1091–1103 does not. `cadcraft.md`:265 and :487 stage bytes where kinds §2.6 does not | vector-fig X1; cad-fab R2 | No | Fix the app chapters |
| X-108 | Budget tension: the kinds chapter gives 20 ms where `wordcraft.md` assumes 50 ms | office-notes (a tension, not a conflict) | No | State one figure |

## 11. Where checks disagree, and conditional findings

- **Temporal sample count (X-094).** `kinds.md`:1842 says up to 64 samples; `compute.md`:302 and `sdk.md`:741 say 32
  within ±10 s. The ae-render check (3) confirms a contradiction. The film check says it is not one, because
  `compute.md`:297 says the tighter limit wins. The light check quotes the 64 without ruling. Either way `kinds.md`
  should print 32.
- **Opened hook (X-011).** Three checks confirm a conflict with D24. The light check says `adapter.md` §4.1:755–756
  already defers the event to the next admitted evaluation. The reword in X-011 satisfies both.
- **Saved file references.** `sdk.md`:2090–2091 keeps a `FileRef` across sessions; `permissions.md`:78 and :575 end
  grants with the session. The film check calls it possible, not confirmed. The light check says the SDK makes the
  reference conditional on a live grant, so there is no conflict.
- **Originals.** `lightcraft.md` §8:322 says a row reads "originals" under `media.read`; `permissions.md` §2:160–161
  denies original file bytes. The light check (7) says it conflicts only if the row means file bytes.
- **Raw input points.** `kinds.md` §3.2:1850 lists three; `lightcraft.md` §4 supplies one; `compute.md` §2 has no mosaic
  layout. The light check (1) rules it a missing profile, not a conflict.

## 12. Refuted

These were reported by a research file and rejected by its check. They are not open.

| Reported conflict | Check | Reason |
|---|---|---|
| A 64 KiB GPU result against "no readback" | ae-render 11 | D38 allows the small result; no conflict |
| Follow-through on ordinary layers | ae-session 3 | `kinds.md`:1916 does not say ordinary layers; the chapters agree on units |
| Templater render handoff | ae-session 7 | A missing handoff, kept as gap A06, not a conflict |
| Location of the hard cases in the requirements file | ae-session 8; design-deck-pdf 1 | Already corrected in the brief |
| Whole-footprint pixel cap | photo 7 | A missing contract (G-PHO-08), not two conflicting statements |
| Audio instance checkpointing | audio 7 | `engine.md`:598, :606 and `kinds.md`:192 agree: never checkpointed |
| Local transforms against document space | vector-fig 1 | The chapters agree |
| Data bag conflict policy | vector-fig 3 | Missing precision, not a conflict |
| VectorCraft command points | vector-fig 5 | Settled by D45 and D52 (see X-003) |
| FigCraft inline elements and layers | vector-fig 9, 10 | The offers agree |
| Two script systems | vector-fig 11 | O4 defers the script tier; no second system is designed |
| One undo against the draft ceiling | vector-fig 12 | A limit (GAPS T-01), not a conflict |
| Extra UI slots in DeckCraft and PdfCraft | design-deck-pdf 10 | `ui.md`:803–806 lets app plans own the final row |
| Carrier for unsigned documents | design-deck-pdf 11 | `persistence.md`:353, :361–363 and the app chapters settle it |
| Transfer size for full-resolution handoff | light 8 | Overstated: the app chapter promises no size |
| Enrolled folder events against session-only grants | light 9 | `permissions.md` §5:575 permits a watch in the current session |
| Rows counted buildable at adapter level 2 | light 10 | An unproved estimate, not a conflict |
| Storage maps keyed by digest against shared session state | light 13 | `engine.md` §6.2:541–543, `permissions.md` §§6, 10 and `persistence.md` §10 are consistent |
| D15 covers reads only | light 14 | Incomplete coverage (GAPS T-42), not a conflict |
| Hard case H33 | office-notes | Not a contradiction |
| AniCraft §8 against §4; hook state against player bindings | material-texture-ani | Not confirmed |

Not checked by any reviewer: cad-fab R6.
