# T3b · DeckCraft and PdfCraft join repair

The two tables are ready for independent sample review. I checked **200 of 200 rows** against the selected workflows, the R5 worksheet and the API 4 contracts. Both tables now have zero repeated nulls. The checks below distinguish the proposed passing observations from a do-nothing result. The independent wrong-row rate and live host behavior remain unmeasured. [R5 review](R5-text-rereview.md) · [R5 worksheet](R5-text-rereview.tsv) · [Join schema](../joins/README.md)

**Move both hosts later for their full workflows.** Even after setting aside service-only requests, standalone qualification questions and optional extensions, **91 of 200 rows** require a local operation or output binding the chapters do not supply for that case. The count is **34 of 100 DeckCraft** and **57 of 100 PdfCraft**. These rows can have correct join descriptions and narrower checks now. A local preview, native control or explicit refusal leaves full workflow qualification open. The complete tables contain a missing-operation marker on **67 DeckCraft** and **68 PdfCraft** rows, including limits excluded from the conservative count. [DeckCraft check inputs](../../needs/checks/deckcraft-workflows.md#individual-checks) · [PdfCraft check inputs](../../needs/checks/pdfcraft-workflows.md#individual-checks) · [DeckCraft host offer](../../apps/deckcraft.md#3-document-api) · [PdfCraft host offer](../../apps/pdfcraft.md#3-document-api)

## Local gaps counted

A row counts once if its selected workflow requires an absent local domain operation or a missing binding to an exact native output. Cases where the missing feature applies solely to an external account, a qualification-only issue or an optional extension are outside this count. The operation and the supported scope or refusal are in the joined row.

- **DeckCraft (34)** DK005, DK006, DK010, DK029, DK038, DK043, DK044, DK046, DK047, DK055, DK056, DK057,
  DK061, DK062, DK063, DK067, DK068, DK070, DK072, DK073, DK074, DK075, DK077, DK078, DK079, DK082, DK092,
  DK093, DK094, DK095, DK099, DK100, DK101, DK102
- **PdfCraft (57)** PD004, PD006, PD007, PD010, PD011, PD014, PD016, PD019, PD021, PD022, PD026, PD027,
  PD029, PD035, PD036, PD039, PD050, PD052, PD059, PD063, PD066, PD076, PD101, PD103, PD104, PD105, PD106,
  PD110, PD112, PD113, PD115, PD116, PD118, PD119, PD120, PD121, PD124, PD129, PD130, PD131, PD132, PD133,
  PD134, PD137, PD138, PD139, PD140, PD141, PD142, PD144, PD145, PD146, PD147, PD148, PD149, PD157, PD158

## Pinned writers

I read each added seam's source blob at DeckCraft `720c81d951b5e74f4c3d547334a27fc89d952405` or PdfCraft `80acbd07015bf99c396e170c260bbf323f1605fe`. The full seam table includes source controls for ordinary writers and gaps where their inputs cannot carry the approved result. Eleven selected cases have a specific writer or output-binding limit at those pins.

| Host | Rows | Source evidence and effect |
|---|---|---|
| DeckCraft | DK061 | `crates/engine/src/cmd/insert/chart.rs:90–135` mutates native chart values and retains series formatting by array position. `crates/engine/src/cmd/file.rs:394–404` encodes the provided presentation. The inspected route supplies no operation that detaches every approved live binding into an independent deck. Ordinary Save a Copy is a native control. |
| DeckCraft | DK079 | `crates/pdf/src/lib.rs:134–143,161–175` lays out an ordered static slide list, and `:517–531` renders slide parts. It has no selected nonfinal-build input. An explicit slide list bypasses the branch that filters hidden slides, so the approved subset must be checked before this writer is called. Metadata can inherit title and author. |
| DeckCraft | DK098, DK101 | `crates/engine/src/cmd/file.rs:394–404,711–770` exposes static slide formats and a rendered GIF. `crates/ui-egui/src/ribbon/slide_show.rs:47–52,76–94` disables narration capture and camera and offers rehearsal. The inspected routes supply neither a screen and microphone capture writer nor a course writer that consumes visit-keyed cues, narration and a manifest. |
| PdfCraft | PD035, PD110, PD112, PD113 | `crates/engine/src/session/files.rs:250–252,283–316` passes native print settings. `crates/print/src/imposition.rs:402–405,413–450` builds sheet layout from those settings. Native booklet settings include per-sheet creep at `crates/print/src/settings.rs:76–99`. The writer has no input for the guest's already resolved slot list, and the inspected settings do not model web-press lanes and stacked sections. |
| PdfCraft | PD039, PD120 | `crates/print/src/imposition.rs:478–493` recreates the catalog with a page tree and optional layer configuration, without an output intent. The writer draws existing source-page forms at `:416–449`. It has no parameter for generating a new named plate from reviewed paths. Native controls use separately checked sheet geometry and existing inks. |
| PdfCraft | PD101 | `crates/engine/src/catalog.rs:437` lists geospatial location as planned. `crates/engine/src/session/files.rs:385–399` combines source PDFs and selected ranges. The inspected route has no input for binding geographic frames and control points to approved map-book pages. |

PdfCraft's extractor remaps retained outline entries into each new PDF (`crates/organize/src/import/combine.rs:8–39`), so PD002 and PD127 inspect actual range outputs. Its native form-template spawn can allocate independent field namespaces (`crates/organize/src/templates.rs:35–65`), so PD130 checks a saved native control while withholding the guest binding. The ordinary PdfCraft full rewrite refuses a signed document (`crates/engine/src/session/save.rs:43–51`), so PD032 tests a writable fixture and a separate refusal on a signed counterpart. DeckCraft's existing picture replacement resets crop (`crates/engine/src/cmd/shape/picture.rs:61–69`), so DK038 and DK102 check the new image and approved geometry independently. [Pinned seam table](T3b-joins/seams.tsv)

## Deterministic sample

These are the ten changed IDs with the lowest ascending hex SHA-256 of the UTF-8 string `T3b:<id>`. They show the expected decoded observations of a proposed test. Actual host runs and independent sample review remain open.

| ID | SHA-256 prefix | Passing artifact or observation | Byte-identical or empty-object observation |
|---|---|---|---|
| DK057 | `019a6b603f8e` | Group report initially shows G1=8 and G2=13, then G2=10 after only its input changes. Collapsing G1 retains its value. | No report, empty groups, or the cached G2=13 on the updated input. |
| DK078 | `04f499f1cf2a` | Review identifies A and B separately and proposes the V2 digest for A only. The separate native picture decodes the V2 green tower. | Both references stay unresolved with no A-only review, or an empty picture has no green tower. |
| PD066 | `07942c1ceb9a` | P1 report identifies the cyan occurrence at (72,144)–(144,168) pt and distinguishes its other use by bounds. | Empty report, or one resource-level entry conflates the two occurrences. |
| PD149 | `083f2d7509f8` | The new review lists Overview→P3 and nested Evidence→P7 and flags the dangling branch. It reports linked contents page insertion unavailable. | No keyed review. Existing bookmarks alone leave the contents result empty. |
| PD115 | `08da1c920087` | Reopened native M1 shows 0.10, 0.20 and 0.30 at its original quad. The lookalike remains unchanged. | M1 keeps its old text, or a new or updated text box shows only the sum. |
| DK054 | `0ccd47ca010a` | Reopened A has P=19, B has P=21, and the old A grid is refused after switching to B. | A remains at 14, or B gets A's value and its existing 21 is lost. |
| PD001 | `0d295350743e` | The reopened tree contains Accounts→P2, its child Reconciliation→P4 and Appendix→P7. | The tree is empty, or an empty parent has no child or destination. |
| DK033 | `0ecce1d44298` | A newly inserted Finance slide reopens with Revenue 29, and the picker omits Headcount 17. | The deck is still blank or an empty inserted slide lacks Revenue 29. |
| DK029 | `0f9827b7ac93` | Keyed preview reports Apr→May and the independent footer conflict Reviewed versus Published. | No new differences, or a comparison using the wrong baseline misses the local Reviewed footer. |
| PD034 | `1220b9b8250c` | Reopened pages both show REVIEW-17, at (18,24) and (54,72) pt respectively. | Stamps are absent, their appearances are empty, or both anchors use one absolute position. |

## Validation and change record

Classes below follow the R5 review checks. **a** covers an acceptance or ignored-input counterexample. **b** covers the operation, authority or pinned native path. **c** covers verification of a persisted or separately written artifact. Counts overlap. A row can receive a stronger control or better evidence even if its old positive already rejected a no-op.

| Study | Checked | a | b | c |
|---|---:|---:|---:|---:|
| DeckCraft | 100 | 100 | 99 | 16 |
| PdfCraft | 100 | 100 | 100 | 48 |
| **Total** | **200** | **200** | **199** | **64** |

Both validators exited 0 on a scratch copy of the installed joins with these two replacements.

```sh
join_check_dir="$HOME/.cache/t3b-1213/merged"
cargo build --offline --manifest-path tools/xtask/Cargo.toml -j 3
tools/xtask/target/debug/xtask joins docs "$join_check_dir"
tools/xtask/target/debug/xtask seams "$join_check_dir" ..
```

| Study | Rows | Missing operation tokens | Nulls absent | Repeated nulls, before → after | Distinct shapes, before → after | Rows with selected seams |
|---|---:|---:|---:|---:|---:|---:|
| DeckCraft | 100 | 77 | 0 | 99 → 0 | 22 → 88 | 91 |
| PdfCraft | 100 | 71 | 0 | 95 → 0 | 23 → 90 | 78 |

The seam checker resolved **778 symbols**, including **40 new IDs**. The installed seam prefix in this snapshot has SHA-256 `98c1cc6f6c918ccc8939b1224dc1a42b20995f38d03354fd670165db73d3a662`. The new IDs cover source evidence for the reviewed operations and outputs at the two pins. The review ran from 13:50:01 UTC to 14:11:28 UTC on 13 December 2026. All rows were checked before the deadline.

| ID | Cells changed | Classes fixed |
|---|---|---|
| DK001 | seams, acceptance, evidence | a, b |
| DK002 | saved, comparison, acceptance | a |
| DK003 | seams, acceptance, evidence | a, b |
| DK004 | seams, acceptance, evidence | a, b |
| DK005 | operations, scopes, compute, refusal, saved, acceptance | a, b |
| DK006 | operations, seams, refusal, saved, comparison, acceptance, evidence | a, b |
| DK007 | scopes, seams, saved, acceptance, evidence | a, b |
| DK008 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b |
| DK009 | scopes, seams, acceptance, evidence | a, b |
| DK010 | operations, scopes, compute, refusal, saved, acceptance | a, b |
| DK011 | seams, acceptance, evidence | a, b |
| DK012 | operations, scopes, seams, compute, saved, acceptance, evidence | a, b |
| DK013 | operations, scopes, compute, refusal, saved, acceptance | a, b |
| DK014 | operations, scopes, ui, refusal, saved, comparison, acceptance | a, b |
| DK015 | operations, scopes, seams, acceptance, evidence | a, b |
| DK016 | operations, scopes, seams, comparison, acceptance, evidence | a, b |
| DK017 | operations, scopes, seams, saved, acceptance, evidence | a, b |
| DK018 | operations, seams, saved, acceptance, evidence | a, b |
| DK019 | operations, seams, saved, acceptance, evidence | a, b |
| DK020 | operations, seams, saved, acceptance, evidence | a, b |
| DK021 | scopes, seams, comparison, acceptance, evidence | a, b |
| DK022 | operations, seams, acceptance, evidence | a, b |
| DK023 | seams, acceptance, evidence | a, b |
| DK024 | operations, seams, acceptance, evidence | a, b, c |
| DK025 | scopes, seams, comparison, acceptance, evidence | a, b |
| DK026 | operations, seams, acceptance, evidence | a, b |
| DK027 | operations, scopes, seams, comparison, acceptance, evidence | a, b |
| DK028 | scopes, seams, comparison, acceptance, evidence | a, b |
| DK029 | operations, scopes, ui, seams, compute, saved, comparison, acceptance, evidence | a, b |
| DK030 | seams, acceptance, evidence | a, b |
| DK031 | operations, scopes, seams, comparison, acceptance, evidence | a, b |
| DK032 | scopes, seams, comparison, acceptance, evidence | a, b |
| DK033 | operations, scopes, seams, comparison, acceptance, evidence | a, b |
| DK034 | seams, comparison, acceptance, evidence | a, b, c |
| DK035 | operations, scopes, seams, acceptance, evidence | a, b |
| DK036 | operations, scopes, seams, acceptance, evidence | a, b |
| DK037 | operations, seams, acceptance, evidence | a, b |
| DK038 | operations, seams, comparison, acceptance, evidence | a, b |
| DK039 | operations, seams, acceptance, evidence | a, b, c |
| DK040 | seams, acceptance, evidence | a, b |
| DK041 | seams, acceptance, evidence | a, b |
| DK043 | operations, seams, acceptance, evidence | a, b |
| DK044 | operations, scopes, seams, compute, saved, comparison, acceptance, evidence | a, b |
| DK045 | seams, acceptance, evidence | a, b |
| DK046 | operations, scopes, compute, saved, comparison, acceptance | a, b |
| DK047 | operations, seams, acceptance, evidence | a, b |
| DK048 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b |
| DK049 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b |
| DK050 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b |
| DK051 | operations, seams, acceptance, evidence | a, b |
| DK052 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b, c |
| DK053 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b |
| DK054 | operations, scopes, seams, comparison, acceptance, evidence | a, b |
| DK055 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b, c |
| DK056 | operations, scopes, seams, compute, saved, comparison, acceptance, evidence | a, b |
| DK057 | operations, scopes, compute, saved, comparison, acceptance | a, b |
| DK058 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b |
| DK059 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b |
| DK060 | seams, acceptance, evidence | a, b |
| DK061 | operations, scopes, ui, seams, saved, comparison, acceptance, evidence | a, b, c |
| DK062 | operations, scopes, ui, seams, compute, saved, comparison, acceptance, evidence | a, b, c |
| DK063 | operations, seams, saved, acceptance, evidence | a, b |
| DK064 | operations, scopes, seams, refusal, saved, comparison, acceptance, evidence | a, b |
| DK065 | operations, scopes, seams, saved, acceptance, evidence | a, b |
| DK066 | operations, scopes, seams, acceptance, evidence | a, b |
| DK067 | operations, seams, saved, acceptance, evidence | a, b |
| DK068 | operations, seams, saved, comparison, acceptance, evidence | a, b |
| DK069 | operations, scopes, ui, seams, saved, comparison, acceptance, evidence | a, b |
| DK070 | operations, scopes, ui, seams, saved, comparison, acceptance, evidence | a, b, c |
| DK071 | operations, seams, saved, acceptance, evidence | a, b |
| DK072 | operations, scopes, ui, refusal, saved, comparison, acceptance | a, b |
| DK073 | operations, scopes, saved, comparison, acceptance | a, b |
| DK074 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b, c |
| DK075 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b, c |
| DK076 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b |
| DK077 | operations, seams, acceptance, evidence | a, b |
| DK078 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b |
| DK079 | operations, scopes, ui, seams, saved, comparison, acceptance, evidence | a, b, c |
| DK080 | scopes, ui, seams, comparison, acceptance, evidence | a, b, c |
| DK081 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b |
| DK082 | operations, scopes, seams, comparison, acceptance, evidence | a, b |
| DK083 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b |
| DK084 | scopes, seams, saved, comparison, acceptance, evidence | a, b |
| DK085 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b |
| DK086 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b, c |
| DK087 | operations, scopes, seams, comparison, acceptance, evidence | a, b |
| DK088 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b |
| DK091 | scopes, seams, saved, comparison, acceptance, evidence | a, b |
| DK092 | operations, scopes, ui, seams, saved, comparison, acceptance, status, evidence | a, b |
| DK093 | operations, scopes, ui, seams, saved, comparison, acceptance, status, evidence | a, b |
| DK094 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b |
| DK095 | operations, scopes, seams, saved, comparison, acceptance, status, evidence | a, b |
| DK096 | operations, scopes, seams, compute, saved, acceptance, evidence | a, b |
| DK097 | operations, scopes, seams, saved, acceptance, evidence | a, b, c |
| DK098 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b, c |
| DK099 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b |
| DK100 | operations, scopes, seams, saved, acceptance, evidence | a, b |
| DK101 | seams, saved, acceptance, evidence | a, b, c |
| DK102 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b |
| DK103 | scopes, seams, saved, comparison, acceptance, evidence | a, b |
| PD001 | seams, acceptance, evidence | a, b |
| PD002 | scopes, seams, saved, comparison, acceptance, evidence | a, b, c |
| PD003 | scopes, seams, saved, acceptance, evidence | a, b, c |
| PD004 | operations, seams, saved, acceptance, evidence | a, b |
| PD005 | operations, scopes, seams, refusal, saved, comparison, acceptance, evidence | a, b, c |
| PD006 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b, c |
| PD007 | operations, scopes, seams, compute, saved, comparison, acceptance, status, evidence | a, b, c |
| PD008 | operations, scopes, saved, acceptance | a, b, c |
| PD009 | operations, scopes, ui, seams, acceptance, evidence | a, b |
| PD010 | operations, scopes, saved, acceptance | a, b, c |
| PD011 | operations, scopes, compute, saved, comparison, acceptance | a, b, c |
| PD012 | scopes, saved, acceptance | a, b, c |
| PD013 | operations, seams, acceptance, evidence | a, b |
| PD014 | operations, scopes, seams, compute, saved, comparison, acceptance, evidence | a, b, c |
| PD015 | operations, scopes, seams, refusal, saved, comparison, acceptance, evidence | a, b, c |
| PD016 | operations, seams, saved, acceptance, evidence | a, b |
| PD018 | operations, scopes, seams, saved, acceptance, evidence | a, b, c |
| PD019 | operations, scopes, seams, saved, acceptance, evidence | a, b, c |
| PD020 | seams, acceptance, evidence | a, b |
| PD021 | operations, seams, saved, comparison, acceptance, evidence | a, b, c |
| PD022 | operations, acceptance | a, b, c |
| PD023 | operations, scopes, seams, compute, saved, acceptance, evidence | a, b |
| PD024 | operations, scopes, seams, acceptance, evidence | a, b |
| PD025 | operations, scopes, seams, saved, comparison, acceptance, status, evidence | a, b, c |
| PD026 | operations, seams, saved, acceptance, evidence | a, b |
| PD027 | operations, seams, refusal, saved, acceptance, evidence | a, b |
| PD028 | operations, scopes, seams, compute, saved, comparison, acceptance, evidence | a, b |
| PD029 | operations, scopes, seams, saved, acceptance, evidence | a, b, c |
| PD030 | operations, scopes, acceptance | a, b, c |
| PD031 | operations, scopes, compute, saved, acceptance | a, b |
| PD032 | operations, scopes, seams, refusal, saved, comparison, acceptance, evidence | a, b, c |
| PD034 | seams, acceptance, evidence | a, b |
| PD035 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b, c |
| PD036 | operations, seams, saved, acceptance, evidence | a, b, c |
| PD037 | operations, scopes, seams, compute, saved, acceptance, evidence | a, b |
| PD039 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b, c |
| PD050 | operations, scopes, seams, compute, saved, acceptance, evidence | a, b |
| PD051 | operations, scopes, ui, seams, acceptance, evidence | a, b |
| PD052 | operations, scopes, seams, saved, acceptance, evidence | a, b |
| PD055 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b |
| PD058 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b |
| PD059 | operations, seams, saved, comparison, acceptance, evidence | a, b, c |
| PD060 | operations, scopes, compute, saved, acceptance | a, b |
| PD063 | operations, scopes, seams, saved, acceptance, evidence | a, b |
| PD064 | operations, scopes, compute, saved, acceptance | a, b |
| PD065 | operations, scopes, seams, saved, acceptance, status, evidence | a, b, c |
| PD066 | operations, scopes, seams, compute, saved, acceptance, evidence | a, b |
| PD076 | operations, scopes, compute, saved, acceptance | a, b |
| PD101 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b, c |
| PD102 | operations, scopes, seams, saved, acceptance, status, evidence | a, b, c |
| PD103 | operations, seams, saved, acceptance, evidence | a, b |
| PD104 | operations, scopes, seams, compute, saved, acceptance, evidence | a, b |
| PD105 | operations, scopes, saved, acceptance | a, b, c |
| PD106 | operations, scopes, saved, acceptance | a, b, c |
| PD107 | scopes, saved, comparison, acceptance | a, b, c |
| PD108 | operations, scopes, seams, comparison, acceptance, evidence | a, b |
| PD109 | operations, scopes, seams, saved, acceptance, evidence | a, b, c |
| PD110 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b, c |
| PD111 | compute, saved, acceptance, status | a, b |
| PD112 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b, c |
| PD113 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b, c |
| PD114 | seams, acceptance, evidence | a, b |
| PD115 | operations, scopes, seams, saved, acceptance, evidence | a, b |
| PD116 | operations, scopes, ui, seams, compute, refusal, saved, comparison, acceptance, evidence | a, b, c |
| PD117 | operations, scopes, seams, acceptance, evidence | a, b |
| PD118 | scopes, seams, saved, acceptance, evidence | a, b, c |
| PD119 | operations, scopes, saved, acceptance | a, b |
| PD120 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b, c |
| PD121 | operations, seams, saved, acceptance, evidence | a, b |
| PD122 | operations, scopes, saved, acceptance | a, b |
| PD123 | operations, scopes, ui, seams, acceptance, evidence | a, b |
| PD124 | operations, scopes, seams, saved, acceptance, evidence | a, b, c |
| PD125 | seams, acceptance, evidence | a, b, c |
| PD126 | scopes, saved, acceptance | a, b |
| PD127 | scopes, seams, saved, comparison, acceptance, evidence | a, b, c |
| PD128 | operations, scopes, seams, saved, acceptance, evidence | a, b |
| PD129 | operations, scopes, seams, saved, acceptance, evidence | a, b, c |
| PD130 | operations, seams, saved, acceptance, evidence | a, b |
| PD131 | operations, saved, acceptance | a, b |
| PD132 | operations, scopes, seams, saved, acceptance, evidence | a, b |
| PD133 | operations, scopes, compute, saved, acceptance | a, b |
| PD134 | operations, scopes, compute, saved, acceptance | a, b |
| PD135 | seams, acceptance, evidence | a, b |
| PD136 | scopes, compute, saved, acceptance | a, b |
| PD137 | operations, scopes, seams, saved, acceptance, evidence | a, b, c |
| PD138 | operations, scopes, seams, comparison, acceptance, evidence | a, b |
| PD139 | operations, seams, saved, acceptance, evidence | a, b |
| PD140 | operations, seams, saved, acceptance, evidence | a, b |
| PD141 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b, c |
| PD142 | operations, scopes, seams, acceptance, evidence | a, b, c |
| PD143 | seams, refusal, saved, comparison, acceptance, evidence | a, b, c |
| PD144 | operations, seams, acceptance, evidence | a, b |
| PD145 | operations, scopes, saved, acceptance | a, b |
| PD146 | operations, seams, saved, acceptance, evidence | a, b |
| PD147 | operations, seams, saved, comparison, acceptance, evidence | a, b, c |
| PD148 | operations, scopes, seams, saved, comparison, acceptance, evidence | a, b, c |
| PD149 | operations, scopes, seams, compute, saved, comparison, acceptance, evidence | a, b, c |
| PD150 | seams, acceptance, evidence | a, b |
| PD157 | operations, scopes, seams, saved, acceptance, evidence | a, b, c |
| PD158 | operations, scopes, seams, saved, acceptance, evidence | a, b |
