# Gaps: what the checked research says the design cannot do yet

12 December 2026 · Synthesis of checked research, not a plan of record · Part of `docs/system/needs/`, under [the
spine](../00-spine.md)

This file merges the eleven research files in this folder with the eleven independent checks in [checks/](checks/).
Where a check and a research file differ, the check wins. Every row names the gap id it comes from. Ids look like
`G-AER-02`; the ae-session check renumbers its kept list `A01`–`A19` and the light check `L01`–`L22`, and both are used
here with the original number in brackets. All eleven files were checked, light included. Nothing here is built or
decided. The matching list of chapter conflicts is in [CONTRADICTIONS.md](CONTRADICTIONS.md).

## 1. Summary

### 1.1 Verdicts and trust per ecosystem

B is Buildable, L is Buildable with a named loss, X is Blocked. "Facts" counts product facts the checker opened a source
for. "Citations" counts design citations the checker re-read.

| Research file | Apps | Rows | Before B/L/X | After B/L/X | Moves made by the check | Facts wrong or unsupported / checked | Citations wrong, weak or missed / checked |
|---|---|---:|---|---|---|---|---|
| ae-render | EffectCraft (render) | 28 | 13/13/2 | 13/13/2 | None. Six losses widened | 4 / 25 (1 wrong, 3 unsupported) | 6 / 38 (1 wrong, 5 weak) |
| ae-session | EffectCraft (session) | 28 | 4/19/5 | 0/18/10 | B→L 4, L→X 5 | 22 / 65 (7 wrong, 15 unsupported) | 41 / 75 (14 wrong, 10 weak, 17 missed) |
| film | FilmCraft | 30 | 5/16/9 | 4/20/6 | X→L 3, B→L 1 | 2 / 23 (0 wrong, 2 unsupported) | 13 / 50 (0 wrong, 8 weak, 5 missed) |
| photo | PhotoCraft | 28 | 6/16/6 | 1/21/6 | B→L 5, L→X 1, X→L 1 | 9 / 35 (4 wrong, 5 unsupported) | 19 / 42 (5 wrong, 13 weak, 1 missed) |
| light | LightCraft | 28 | 4/16/8 | 1/18/9 | B→L 3, L→X 2, X→L 1 | 10 / 62 (4 wrong, 6 unsupported) | 31 / 74 (10 wrong, 14 weak, 7 missed) |
| vector-fig | VectorCraft, FigCraft | 35 | 5/20/10 | 3/23/9 | B→L 3, L→B 1, X→L 1 | 10 / 54 (7 wrong, 3 unsupported) | 23 / 68 (7 wrong, 10 weak, 6 missed) |
| design-deck-pdf | DesignCraft, DeckCraft, PdfCraft | 29 | 4/16/9 | 0/17/12 | B→L 4, L→X 3 | 7 / 55 (3 wrong, 4 unsupported) | 17 / 49 (6 wrong, 7 weak, 4 missed) |
| audio | SoundCraft, LoopCraft | 30 | 5/14/11 | 5/13/12 | L→B 1, B→L 1, L→X 1 | 3 / 32 (0 wrong, 3 unsupported) | 9 / 35 (1 wrong, 6 weak, 2 missed) |
| material-texture-ani | MaterialCraft, TextureCraft, AniCraft | 30 | 12/12/6 | 12/14/4 | X→L 2 | 5 / 26 (0 wrong, 5 unsupported) | 9 / 38 (2 wrong, 3 weak, 4 missed) |
| office-notes | WordCraft, GridCraft, MailCraft, NoteCraft, Craft Anything | 36 | 5/19/12 | 2/23/11 | L→X 1, X→L 2, B→L 3 | 1 / 22 (0 wrong, 1 unsupported) | 7 / 36 (0 wrong, 5 weak, 2 missed) |
| cad-fab | CADCraft, SolidCraft, StencilCraft | 30 | 5/13/12 | 5/17/8 | X→L 4 | 5 / 36 (2 wrong, 3 unsupported) | 15 / 39 (4 wrong, 11 weak) |
| **Total** | 22 apps | **332** | **68/174/90** | **46/197/89** | B −22, L +23, X −1 | 78 / 435 | 190 / 544 |

Notes on the table.

- Four checks did not print a "before" row (photo, vector-fig, design-deck-pdf, material-texture-ani). Their "before"
  numbers are derived from the after totals and the listed moves.
- The [office-notes check](checks/office-notes.md#43-corrected-verdict-table) originally printed 2/22/12.
  W4 moves to Blocked, G3 and G5 leave Blocked and W6, G4 and N4 leave Buildable. This file uses
  the resulting 2/23/11. Pass 20 aligned the check's summary with those rows.
- The material-texture-ani check gives two fact counts: "17 of 22" in its summary and "26 checked, 20 confirmed" under
  its table. The table count is used.
- Outdated facts are counted apart: 15 across the eleven files. The film check also lists 3 facts needing correction and
  3 it could not open.
- The ae-render check widened six losses without changing a verdict. Deep Glow and RSMB are Buildable only up to 4K.
- The ae-session check found the study's edit-count ranges are scenarios, not measurements. They cannot set a limit.
- The audio check found ten rows owe a performance proof. The only audio measurement is one stereo biquad on one laptop.

The checks removed 22 Buildable verdicts and added almost none. After checking, 14 % of the 332 rows are Buildable, 59 %
carry a named loss and 27 % are Blocked. EffectCraft session work, DesignCraft, DeckCraft and PdfCraft have no Buildable
row left.

### 1.2 Rows still Blocked after the checks

| Research file | Blocked rows |
|---|---|
| ae-render (2) | P21 Depth Scanner 2, P26 Neural Enhancement Suite |
| ae-session (10) | Duik, Joysticks 'n Sliders, Ray Dynamic Color, Template authoring, Automation Blocks, Expressionist and iExpressions, Overlord, BG Renderer, Frame.io, AI assistance |
| film (6) | P17 Frame.io, P18 BRAW Studio, P19 AfterCodecs, P24 PlumePack, P28 Influx, P30 Transcriber |
| photo (6) | Topaz Photo, Luminar Neo, Retouch4me, Higgsfield, local diffusion bridges, mock-up batchers |
| light (9) | SmugMug, Topaz, PureRAW, Excire, LrGeniusAI and AI Image Tagger, Imagen, TPG LR Backup, MIDI2LR, darktable scripts and Capture One plugins |
| vector-fig (9) | T09 Autosaviour, T15 Pantone Connect, T18 creold scripts, T20 Unsplash, T27 Visual Copilot, T31 Remove BG, T32 Lokalise, T34 Artboard Studio, T35 Magician |
| design-deck-pdf (12) | D3 IDImposer, D10 Redokun, D12 WoodWing, K3 Templafy, K4 Mentimeter, K5 Noun Project, K8 Plus AI, K9 ClassPoint, P4 OCR, P6 AutoBatch, P7 signing, P8 Quite Imposing |
| audio (12) | UAD-2 1176, Kontakt 8, Omnisphere, Keyscape, BBC Symphony Orchestra, Superior Drummer 3, Melodyne, Dolby Atmos Panner, FL Stem Separation, XO, FLkey 2 scripts, Komplete Kontrol |
| material-texture-ani (4) | M5 Assets service, M10 Unreal live link, T8 World Space Normal shader, T10 NVIDIA live sync |
| office-notes (11) | W1 Grammarly, W4 Mendeley Cite, W8 DeepL, W9 Docusign, W10 Copilot in Word, G6 Bloomberg, M1 HubSpot, M2 Calendly, M4 Virtru, M5 Zoom, M6 Copilot |
| cad-fab (8) | A08 CloudWorx, S06 PDM, S08 CETOL, S09 Datakit, T06 G-code save, T07 devices, T08 Print Then Cut, T09 Silhouette Connect |

## 2. Themes

Each theme merges the same need from several checks. The class is assigned here, by this rule:

- **L**: the lead can decide. The change finishes or extends a contract inside the standing rules and does not raise a
  cap.
- **O**: owner decision. It changes a cap, a consent or grant users see, network, devices, native code, licensing or
  scripts.
- **R**: rejected. It restates a decided deferral or is an app feature.

The checks flagged "owner" more widely than this. The ae-render, ae-session and light checks mark nearly every row as an
owner call because each adds a public operation. Where a theme is classed L against a check's flag, the theme says so.
Size is the largest size any check gave a merged gap. "Rows" are teardown rows the checks name against the theme's gaps.

### T-01 · Batched reads and edits inside one job or draft · L · medium

- **Need.** Session code that reads or edits many keys, rows, nodes or frames runs out of calls or steps long before it
  runs out of time. Authors need a read that counts once per page, edits that take a list, and one undo for one user
  action.
- **Sources.** A03 (G-AES-03), G-FLM-03, G-VEC-03, G-DDP-08, L06 (G-LGT-01, -04), G-AUD-15 (not retested).
- **Affected.** 5 ecosystems, 22 rows: Duik bake, Newton, subtitles, AEUX, project cleaners, Bodymovin (EC); P10,
  P12–P15, P29, P30 (FC); T08, T23, T25, T26, T32 (VC, FG); P1 (PD); duplicate finders, Excire, Aftershoot (LC).
- **Today.** Job: 4,096 host calls, 256 per unit (`permissions.md` §13:1041–1050). Draft: 1,000 steps and 8 MiB
  (`document-api.md` §14:1336–1338). Pages of 128 or 512 rows; `collect_all` stops at 4,096 (`document-api.md`
  §3:385–395). A fix alternative holds 32 edits (`document-api.md` §6:591–605). The worked example in `sdk.md` §11(h)
  stops near frame 1,365, 57 s at 24 fps.
- **Smallest change.** Count a paged frame or key read once per page. Add list-valued timeline, key and row edits,
  charged by expanded work. Add page-local leases so a scan holds no handle per row. State that Apply All is a reviewed
  union of alternatives. Chapters: document-api §§3, 5, 6, 14; sdk §§7, 11(h); permissions §13.
- **Conflicts.** None while caps stay. Three checks flag the caps as owner; a raised cap belongs to T-02.

### T-02 · Job continuation across budgets · O · large

- **Need.** Some work cannot fit one job budget however it is batched: solvers, library scans, long analysis. A job
  needs a defined way to stop at a checkpoint and continue in a later admission, with a stated undo rule and a
  best-so-far result.
- **Sources.** G-CAD-12, G-CAD-05, L01 (G-LGT-01), the cap part of G-FLM-03, A03.
- **Affected.** 4 ecosystems, 10 rows: S01 SolidCAM, S02 Simulation, S07, S08, T01, A09 (CAD); Excire, Aftershoot,
  Photomatix, LRTimelapse (LC). A 20-layer, 300-frame bake needs 6,000 reads against 4,096 (EC).
- **Today.** 10 minutes elapsed, 10 GiB output, 4,096 calls, two jobs per installation (`permissions.md` §13:1048–1050).
  `batch@1` promises "resume from checkpoint" (`kinds.md` §3.2:1873). `engine.md` §11.3:1338 calls a job one call;
  `sdk.md` §5.14:1570–1579 returns Done, DoneWith or Partial with no checkpoint token. `kinds.md`:2040 promises
  best-so-far on cancel; `kinds.md` §2.10 and `sdk.md`:1574 do not define it.
- **Smallest change.** A resumable job: a bounded cursor in the batch receipt, explicit user resume, fresh handles,
  per-chunk undo, and a defined `Partial` result blob. Each admission keeps today's budget. Chapters: engine §11, kinds
  §2.10, sdk §5.14, permissions §13.
- **Conflicts.** Opening a document runs nothing (D24): resume must be a user action. D26 and D48 still apply. The light
  check rejects unbounded time and one combined undo.

### T-03 · Placement data size and paging · O · large

- **Need.** Analysis results, tracking solves and painted masks are stored as placement data. The value is capped,
  rewritten whole on each change, and the per-document total is small.
- **Sources.** G-AER-06, G-PHO-09, L11 (G-LGT-01).
- **Affected.** 3 ecosystems, 9 rows: P13 Neat Video, P14 Mocha, P20 (EC); Exposure, ON1, Luminar, Optics (PC); Negative
  Lab Pro, Nik (LC).
- **Today.** 16 MiB per value (D32). Whole-value writes (`persistence.md`:994) charged to the 2 MiB tool and 8 MiB
  command limits (`persistence.md`:371; `permissions.md`:1040). 64 MiB and 16,384 placement records per artifact
  (`persistence.md`:369–378). The light check counts one catalogue as one artifact: 8,193 blobs of 8 KiB already pass
  the byte cap.
- **Smallest change.** Paged typed placement data, written by page. Use native mask references for painted masks before
  a private plane. Define artifact accounting across versions. Chapters: persistence §§2, 14; document-api §5; kinds
  §1.6.
- **Conflicts.** D32 sets the 16 MiB cap. The per-document total is a data cap. The photo check says its part fits
  "within approved caps".

### T-04 · Permission to write own placement data and read own frames · O · small

- **Need.** Chapters disagree on whether an entry needs a grant to write its own placement data and to read frames of
  its own layer. Authors and the consent screen need one answer.
- **Sources.** G-FLM-18, G-AUD-26, ae-render contradictions 5–7, light check "Placement writes".
- **Affected.** 4 ecosystems. No row is blocked by it; every analysis effect and every editor that stores a program
  depends on it.
- **Today.** `sdk.md` §5.14:1590 and §7.6:2047 say `common::OwnData` needs no permission, and `OwnFrames` likewise
  (`sdk.md`:1595). `permissions.md` §2:146–149, `persistence.md` §2:189–193 and `document-api.md` §5:536–539 require
  `document.edit`; `document-api.md`:1215 requires `media.read` for frames.
- **Smallest change.** Require `document.edit` to write. Reading a bound Processor input stays free. Pick one answer for
  own frames. Chapter: sdk §7.6 (or the three others, if the owner picks "none").
- **Conflicts.** One gate. Film and audio checks class it owner. It is small and sits in front of After Effects work.

### T-05 · Analysis data validity after edits · L · medium

- **Need.** Stored analysis must be known stale when its source changes: a clip is split, trimmed, slipped, retimed or
  relinked, or an upstream layer changes. A long job's result should still commit when its inputs did not change.
- **Sources.** G-FLM-01, G-FLM-20, G-AER-07.
- **Affected.** 2 ecosystems, 7 rows: P01, P02, P06, P10, P12 (FC); P14 Mocha, P20 (EC).
- **Today.** D32 makes committed placement data a Processor input. No rule says what happens to it on split, trim, slip,
  retime or relink. A rendition fingerprint exists (`persistence.md`:578–585). Any edit during a long job discards its
  result.
- **Smallest change.** A stated rule per timeline edit, plus a staleness stamp built from the rendition fingerprint.
  Admit a job commit when the placement fingerprint is unchanged. Chapters: persistence §§2, 5; kinds §2.10; filmcraft;
  effectcraft.
- **Conflicts.** None. The ae-render check flags owner; the film check does not.

### T-06 · Memory and device caps for large frames · O · medium

- **Need.** Whole-image operations at 8K, wide float spreads and large sessions exceed per-step device memory,
  per-instance memory or the app pool.
- **Sources.** G-AER-13, G-MTA-10, light row 24.
- **Affected.** 3 ecosystems, 5 rows: P10 Deep Glow, P12 RSMB (EC, "Buildable to 4K"); M2, M4 (MC); SmartAlbums (LC, a
  7,200 × 3,600 float spread needs about 396 MiB).
- **Today.** 256 MiB of new device allocations per placement step, 64 MiB per storage array (`compute.md`:619).
  268,435,456 input texels per step (`compute.md`:303). Instance 128 MiB (`engine.md`:1180). App total the smaller of 1
  GiB and one eighth of RAM (`engine.md`:1192; `compute.md`:1055).
- **Smallest change.** Tiled forms of the global operations first. Then a declared, admitted raise per entry with
  refusal stated in bytes (G-PHO-08). Chapters: compute §§3, 7; engine §10; permissions §13.
- **Conflicts.** Data caps. `permissions.md` §13:1068–1070 and `engine.md` §10.2:1188–1192 already state the instance
  cap differently.

### T-07 · File size caps, range reads and content roots · O · medium

- **Need.** Camera originals, point-cloud scans and sample libraries are larger than a picked file may be, and every
  picked file is copied whole and hashed.
- **Sources.** G-FLM-02, G-AUD-21, G-CAD-08, G-LGT-21.
- **Affected.** 4 ecosystems, 15 rows: P18, P19, P23, P24, P28 (FC); audio rows 09, 11–15, 27, 29; A08 CloudWorx, A06
  (CAD).
- **Today.** 512 MiB per picked file, 1 GiB per action, snapshot copy with hashing (`permissions.md`:625, 632). Output
  100 files, 2 GiB per file, 10 GiB per batch (`permissions.md`:643–655). 1,000 entries per listing, depth 8
  (`permissions.md`:633–636). `kinds.md`:1797, 1864 and 2043 already speak of "`files` range reads".
- **Smallest change.** A read-only content root on a picked folder: host reads by offset, no snapshot copy, identity
  from a manifest digest, paged listing. A host-streamed writer for outputs over 2 GiB. Chapters: permissions §6; kinds
  §2.6.
- **Conflicts.** Data caps. No new authority: the user still picks.

### T-08 · Stored grants for unattended and repeat runs · O · large

- **Need.** Recurring recipes, folder mirrors and hot folders need the same folder again after the document closes,
  without a new pick each time.
- **Sources.** G-DDP-05, G-FLM-12, L04 (G-LGT-09, -19), L19.
- **Affected.** 3 ecosystems, 8 rows: P6 AutoBatch, D2, D11 (DC, PD); P20, P23 (FC); Collection Publisher, Smart
  Shooter, TPG LR Backup (LC).
- **Today.** A folder grant ends with the document session (`permissions.md`:78, 575). `batch@1` runs with "grants given
  ahead" (`kinds.md`:1873). Overwrite needs a trusted preview (`permissions.md`:647–649). No unlink.
- **Smallest change.** Host-owned roots the user reconfirms; a reviewed relative tree; reconcile only files the plugin
  wrote. Never persist authority inside a document. Chapters: permissions §§5–6, 12; kinds §3.2.
- **Conflicts.** Opening a document runs nothing (D24). `permissions.md`:592–596 forbids saved authority.

### T-09 · Durable private store for plugin data · O · large

- **Need.** Library-wide indexes and simulation checkpoints need tens to hundreds of megabytes that survive sessions,
  can be cleared, and can be rebuilt.
- **Sources.** L05 (G-LGT-06), G-AER-14.
- **Affected.** 2 ecosystems, 4 rows: Excire (LC; the vendor budgets about 800 MB per 100,000 images); P01 Particular,
  P07, P18 (EC).
- **Today.** Settings: 1 MiB per value, 8 MiB per entry, 32 MiB per installation. Cache: evictable, 64 MiB per entry,
  256 MiB per installation (`permissions.md` §6:666–682). `sdk.md` §8.5:2168–2172 promises a 64 MiB store that no other
  chapter defines; `sdk.md`:3191–3192 leaves its quota to the owner. Replay keeps 32 interactive or 4,096 offline steps
  (`compute.md`:918).
- **Smallest change.** One measured, revocable, rebuildable store per library or project, with a quota the user can see.
  Chapters: permissions §§6, 10; sdk §8.5; compute §8.
- **Conflicts.** Data cap. The light check rejects access by package id alone and a default of 1 GiB.

### T-10 · Local machine-learning execution · O · large

- **Need.** Products built on a trained model need more operators, larger weights and more apps offering inference than
  the design allows.
- **Sources.** G-AER-01, G-PHO-01, G-FLM-06, G-VEC-14, G-DDP-11, G-AUD-08, G-MTA-05, G-OFN-14, L14 (G-LGT-03).
- **Affected.** 9 ecosystems, 15 rows: P06, P11, P14, P20, P21, P26 (EC); Topaz, Luminar, Retouch4me (PC); P30
  Transcriber (FC); audio rows 18, 19, 26; Topaz and AI tagging (LC).
- **Today.** One ONNX file, IR 8 opset 17, static f32 tensors of rank ≤ 4, eleven operators, 128 MiB weights, 512
  operators, 64 MiB per tensor, 8 billion multiply-adds (`compute.md` §9:1016–1027). First hosts are EC, FC, PC, LC, WC
  (`kinds.md`:1854). The helper has one CPU and no GPU (`native.md`:33–34).
- **Smallest change.** Add operators one fixture at a time: Softmax, Sigmoid, Exp, Div, Sub, normalisation, transposed
  convolution, depth-to-space. Qualify one real model per app before adding the offer. Chapters: compute §9; kinds §3.2;
  engine §3.1.
- **Conflicts.** No in-process native code. Model downloads must not become a second network path. The film check notes
  a small speech model is about 0.9 GiB.

### T-11 · Network access in the core · R

- **Need.** Many rows are online products. The research asks for network, local services or a standing GET exception.
- **Sources.** G-FLM-08, G-AUD-20, G-CAD-04, G-MTA-06, the standing-exception part of G-VEC-02, G-AES-21.
- **Why rejected.** `permissions.md` §9 and spine §8 defer network, local services and devices to a later phase. Each
  check rejected these as gaps. What the later phase would still miss is T-12.

### T-12 · What the later broker would still not serve · O · large

- **Need.** Even with the planned broker, uploads of real artifacts, streams and long sessions do not fit. The owner
  should know this before the phase is planned.
- **Sources.** A10 (G-AES-02, -10, -21), G-PHO-07, G-VEC-02, G-DDP-01, G-OFN-01, -03, -06, -07, -10, -16, L15 (G-LGT-02,
  -14).
- **Affected.** 6 ecosystems, about 31 rows: most Blocked rows in office-notes (11), design-deck-pdf (7), vector-fig
  (5), light (3), ae-session (3) and photo (2).
- **Today.** Broker limits: 256 KiB out, 2 MiB in, 15 s, 2 in flight, 10 per minute, review per request
  (`permissions.md` §9:846–887). O1 keeps continuous online proofing and live data streams off.
- **Smallest change.** For the later phase: a host-staged artifact upload with a receipt, reviewed once per operation;
  an OS-authenticated local peer for local model servers; host-owned mail send. Nothing in core. Chapter: permissions
  §9.
- **Conflicts.** No network until a later phase; O1. Per-request review cannot serve a stream.

### T-13 · Licensing and entitlement · O · medium

- **Need.** Paid ports need a way to show that a licence is held, offline and on a render node.
- **Sources.** A17 (G-AES-12), G-PHO-06, G-AUD-03, G-DDP-21, L22 (G-LGT-16).
- **Affected.** 5 ecosystems. The audio check counts 16 commercial rows. No row is blocked by this alone.
- **Today.** `kinds.md`:2174 lets a command start a host flow and read its state. No entitlement operation, expiry or
  meter exists. The helper has no licence server (`native.md`:892–899).
- **Smallest change.** A host-verified, offline, signed entitlement result. No dongle, account manager or activation
  daemon. Chapters: permissions §§6, 9, 10; kinds §7.
- **Conflicts.** Licensing is an owner call. The cad check treats it as a boundary, not a gap.

### T-14 · Devices · R for core

- **Need.** Control surfaces, hardware DSP, cutters, plotters and tethered cameras.
- **Sources.** G-AUD-12 (merges -11, -16), G-CAD-03, L20 (G-LGT-13), G-LGT-19.
- **Affected.** 3 ecosystems, 8 rows: audio rows 08, 28, 29; T07, T08, T09 (ST); MIDI2LR, Smart Shooter (LC).
- **Why rejected.** Devices are deferred with network (`permissions.md` §9; spine §8). The cad check rejects it as a
  boundary. If the phase opens, the checks ask for paired port leases, separate input and output grants, a finite
  gesture with one undo, and cameras kept host-owned.

### T-15 · Expressions · L · large

- **Need.** Rigging tools write, read back and sample live expressions. The plan type is named but not defined, and a
  draft cannot target a property it just created.
- **Sources.** A01 (G-AES-01, -09), A02.
- **Affected.** 1 ecosystem, 6 rows: Duik, Joysticks 'n Sliders, Ray Dynamic Color, Expressionist, limb controllers,
  Flow. Three of these moved to Blocked in the check.
- **Today.** `document-api.md` §7.1:653 names `ExpressionPlan` without a shape. No authored-versus-evaluated read,
  binding list, enable or clear, diagnostics or missing-function rule.
- **Smallest change.** Finish `ExpressionPlan` and add draft-relative targets for newly created keyed properties.
  Chapters: document-api §7.1; sdk §7; effectcraft §3.
- **Conflicts.** None. The check flags owner.

### T-16 · Motion document family · L · large

- **Need.** The `motion` family lacks ordered shape contents, timed path and text keys, ease units and key identity, a
  control group with no pixel pass, stored animation applied to existing layers, safe relink and graph copy, and
  deformation pins.
- **Sources.** A04 (G-AES-06, -09), A05 (-04), A07 (-11), A08 (-07, -14), A12 (-16), A14 (-17), A16.
- **Affected.** 1 ecosystem, 14 rows: RubberHose, Limber, Joysticks, Explode Shape Layers, Bodymovin, subtitles, Flow,
  EaseCopy, Rift, Motion, TypeMonkey, Animation Composer, AEJuice, Template authoring.
- **Today.** `document-api.md` §7.1:646–654 lists seven edits. `kinds.md`:1332, 1338 uses a `ShiftKeys` edit that is not
  among them. `anim@1` is required by D43 and missing from `kinds.md` §3.2.
- **Smallest change.** Extend the family in place: shape contents, path and text keys, ease in host units, stable key
  ids, a shift edit. Chapters: document-api §7.1; kinds §§2.7, 3.2; sdk §7.
- **Conflicts.** None. First ecosystem to ship.

### T-17 · Render queue and joined picture-and-sound output · L · large

- **Need.** Tools that drive renders need to bind queue rows, targets and presets to host jobs and get receipts.
  Exporters need picture and sound in one write, and stream identity on import.
- **Sources.** A06 (G-AES-05, -13), A13 (-24), G-FLM-05, G-MTA-15, G-AER-10.
- **Affected.** 4 ecosystems, 11 rows: Templater, GifGun, queue managers, BG Renderer, AfterCodecs (EC); P18, P19, P28
  (FC); A8, A10 (AC); P11 Twixtor (EC render).
- **Today.** `effectcraft.md`:568 says "host render per draft". `document-api.md` §12:1274–1275 has a separate host
  action. No contract joins them. Exporters return bytes or a typed plan (D21) with no audio-plus-video form.
- **Smallest change.** Immutable queue rows bound to host jobs with receipts; a host mux that takes frames and samples;
  stream identity on the importer. Chapters: document-api §§7.1, 12; kinds §2.6; sdk §5.11.
- **Conflicts.** D21 and D26 hold. G-AES-13 (a general worker kind) is rejected and folded in here.

### T-18 · The `catalog` family · L · medium

- **Need.** The nine catalogue operations exist but several argument types are only names. Presets, vocabularies and
  strength past 100 % have no contract.
- **Sources.** L07 (G-LGT-04), L16 (-17), L18 (-20).
- **Affected.** 1 ecosystem, 6 rows: duplicate finders, keyword tools, Imagen, LRTimelapse, RNI, The Fader.
- **Today.** `document-api.md` §7.12:998–1025: five reads and four edits. `ItemFilter`, `VersionInit` and
  `MembershipPatch` are undefined. `lightcraft.md` §3:119–154 lists more operations than D14 adopted. Amount is 0–1
  (`lightcraft.md`:124).
- **Smallest change.** Specify the nine operations and publish the metadata and recipe schemas. Resolve packaged
  resources by digest. Define a vocabulary profile with merge rules. Chapters: document-api §7.12; lightcraft §3;
  persistence §9.
- **Conflicts.** D31 keeps single-host contracts local. New operations are flagged owner by the check.

### T-19 · The `cad` family and exact geometry · L · large

- **Need.** The family has six methods while the app chapters rely on more. Geometry crosses the boundary as cubic paths
  only; CAM, translators and cutters need arcs, conics and rational splines in f64.
- **Sources.** G-CAD-02, G-CAD-11, G-CAD-07, G-CAD-14.
- **Affected.** 1 ecosystem, 12 rows: A04, A05, A07, A10, S01, S04, S08, S09, S10, S11, T02, T05.
- **Today.** `document-api.md` §7.11 against `cadcraft.md`:118–119 and `solidcraft.md`:101. Path buffers are f64 cubics
  (D22, D54); `engine.md`:922 still says f32. `entity@1` has no rule for stale snaps or joins. Two `cad.feature` traits
  exist.
- **Smallest change.** Align §7.11 with the two app chapters. Add one exact-geometry buffer. Give `entity@1` a contract.
  Chapters: document-api §7.11; engine §8.1; kinds §§2.4, 3.2; sdk §5.
- **Conflicts.** Extends D22 and D54. The check flags owner for the first two.

### T-20 · Typed exporter plans and export chains · L · large

- **Need.** D21 lets an exporter return a typed plan, but no plan type is defined for imposition, toolpaths or nesting.
  Export stages cannot be chained with a metadata policy, a delivery target and a ledger of what was delivered.
- **Sources.** G-DDP-06, -13, -17, -10; G-CAD-01; L02 (G-LGT-05, -11, -22); L03 (-05, -06, -09).
- **Affected.** 3 ecosystems, 11 rows: D3 IDImposer, P8 Quite Imposing, D2 (DC, PD); S01, T06, A03 (CAD); Metadata
  Wrangler, Mogrify, MarkMyPics, Collection Publisher, SmugMug (LC).
- **Today.** `kinds.md`:1201 and `adapter.md`:421 name `FamilyPlan` and `page::Imposition`. `document-api.md`:945–968
  has no such type and `sdk.md`:1409 returns `Staged` only. `kinds.md`:2041 says the host posts; `solidcraft.md`:202
  says the plugin does. No step feeds one exporter's output to the next.
- **Smallest change.** Define `FamilyPlan` in the SDK with imposition, placement and toolpath plans. Add a host metadata
  policy and delivery input to the existing export slots, a plan preview handle, and item receipts. Chapters: sdk §5.11;
  document-api §7.10; kinds §2.6; adapter §2.10.
- **Conflicts.** D21 and D26 hold. The light check flags owner for the ledger.

### T-21 · Group file publication and receipts · L · medium

- **Need.** An exporter that writes a set of files needs to know whether the set lands whole or file by file, and what a
  failure leaves behind.
- **Sources.** G-FLM-09, G-MTA-03, L08, and contradictions in ae-session (12), vector-fig (X8), design-deck-pdf (H),
  light.
- **Affected.** 6 ecosystems, 11 rows: P19, P24 (FC); M8, M9, T7, T9, A7, A8, A10 (MC, TC, AC); HDR and focus-stack
  derivatives (LC).
- **Today.** `kinds.md` §2.6:1210–1212 and `adapter.md` §2.10:430–433 require atomic groups. `permissions.md` §6:651–655
  makes one file the unit. `persistence.md`:705–708 allows partial publication. D26 only separates document edits from
  files.
- **Smallest change.** State the group boundary: one container is atomic; separate files report per-file outcomes. Back
  a derivative with verified managed bytes. Chapters: kinds §2.6; permissions §6; adapter §2.10.
- **Conflicts.** D26. The 100-file cap is in section 4.

### T-22 · Large pixel and media writes · L · medium

- **Need.** Commands and jobs that produce whole layers, masks or channels cannot hand them to a draft within the
  draft's byte limit.
- **Sources.** G-PHO-02, G-PHO-08, G-VEC-21.
- **Affected.** 2 ecosystems, 8 rows: TK9, Lumenzia, Portraiture, Topaz Automate, EXR tools, stackers, Flexify (PC); T06
  Texturino (VC).
- **Today.** Draft 8 MiB; tool output 2 MiB per call (`permissions.md`:1040, 1046). `document-api.md` §7.3:713–731 lists
  the image edits.
- **Smallest change.** One revision-scoped tiled raster source that the existing image edits can consume. Publish
  byte-level admission and refusal by route. Chapters: document-api §§5, 7.3; compute §§3, 7, 9.
- **Conflicts.** None. The photo check says "within approved caps".

### T-23 · Filter designer pages and live preview · L · medium

- **Need.** A filter with its own designer window needs a page that shares one draft with the canvas preview and commits
  once. Docked panels need a staged preview that lasts across turns. Authors need a preview with parameter overrides and
  a plugin-shaded 3D view.
- **Sources.** G-PHO-03, G-PHO-05, G-FLM-21, G-AER-15, L17 (G-LGT-15).
- **Affected.** 5 ecosystems, 20 rows: Nik, ON1, Exposure, Dehancer, ViewPoint, Luminar, TK9, Lumenzia, Raya Pro (PC);
  P01, P02, P04, P05, P20 (FC); P03, P17, P18 (EC); Aftershoot, Nik, Helicon (LC).
- **Today.** Dialogs are `ui.page` (D36). `preview@1` is for commands (`kinds.md` §3.2:1871). `ui.md`:473–481 feeds a
  preview from a placement, entry or stack. `view3d@1` is not offered by EffectCraft.
- **Smallest change.** Bind an opted-in sibling page to the command's draft. Let a preview token live with a panel. Add
  parameter overrides and an item source to Preview. Chapters: kinds §§2.2, 2.8, 3.2; ui §§3, 8; sdk §3.6.
- **Conflicts.** None. D36 and D42 hold.

### T-24 · Render on request of a node, item or region · L · medium

- **Need.** Session code needs evaluated pixels of a frame, layer group or library photo, with stated bounds, and
  reductions over many images.
- **Sources.** G-VEC-01, G-VEC-20, G-PHO-20, L12 (G-LGT-10, -12).
- **Affected.** 3 ecosystems, 10 rows: T11, T16, T24, T28, T32, T34 (VC, FG); layer exporters, Cutterman, LayerWebP
  (PC); LRTimelapse (LC).
- **Today.** `document-api.md` §10:1219–1223 gives region and scale reads in 4 MiB chunks under `media.read`. No
  isolation or trim rule for a group. Statistics exist only as a graph reduction (`compute.md`:403–404).
- **Smallest change.** One evaluated layer or group projection with dependency and trim rules; scoped frame delivery as
  a preview texture; paged region statistics over pinned versions. Chapters: document-api §10; compute §9; ui §3.
- **Conflicts.** None. The vector-fig check flags owner because pixels reach the plugin.

### T-25 · Selection, masks, source pixels and raw as inputs · L · medium

- **Need.** A Processor cannot take the active selection, an ID matte pick, the pre-effect source grid or a sensor
  mosaic as a declared input. Image-family selection and channel edits are thin.
- **Sources.** G-PHO-04, G-PHO-10, G-VEC-06, G-AER-08, G-AER-12, G-FLM-10, G-FLM-19, L10 (G-LGT-08).
- **Affected.** 5 ecosystems, 12 rows: Nik, AKVIS retouch, TK9, Lumenzia (PC); T03, T04 (VC); P22, P26 (EC); P18 (FC);
  PureRAW, Topaz, Negative Lab Pro (LC).
- **Today.** `photocraft.md` §4:236–250 describes a selection input that `kinds.md` does not define. `raw@1` lists three
  input points (`kinds.md`:1850); `compute.md` §2:63–70 has no mosaic layout. A selected item gives no original bytes
  (`permissions.md`:160–161).
- **Smallest change.** A declared coverage input with a selection epoch. Minimal shared selection and channel edits.
  Advertise only the raw points a host supports. A decoder resource profile for camera raw. Chapters: kinds §3.2;
  document-api §7.3; compute §2; app chapters.
- **Conflicts.** None. Never widen `media.read` to originals (light check).

### T-26 · Tools: hover, anchors, stroke scope and prompts · L · medium

- **Need.** Pointer tools need hover without a button, selection of anchor parts, strokes over named coverage with
  stationary ticks, a surface query for 3D brushes, and a keyword option on a geometric question.
- **Sources.** G-VEC-07, -08, -23; G-PHO-11, -14; G-MTA-04a, -04b; G-CAD-06.
- **Affected.** 4 ecosystems, 12 rows: T01, T05, T07, T10 (VC); Lazy Nezumi, MagicPicker, Coolorus, Mixer Bars (PC); T3
  (TC); A01, A06, S04 (CAD).
- **Today.** `tool.pointer` and `interact@1` (D42). Two-stage brushes (D17); `sdk.md` §5.6 differs. Questions: choice,
  node, text, number in core; point, distance, angle under `prompts@1` (D45, D52).
- **Smallest change.** Add hover and part ids to the pointer contract; named tool coverage and fixed-time ticks; a typed
  app-state topic for colours; a keyword list on geometric questions. Chapters: kinds §§2.3, 2.9; ui §5; sdk §§5.6,
  5.13.
- **Conflicts.** The keyword amends D45. Vector-fig, cad and the 3D surface query are flagged owner.

### T-27 · Temporal limits · L · large

- **Need.** Retiming, denoise, tracking and depth tools read frames further away and at more times than allowed, and
  read one layer at many times.
- **Sources.** G-AER-04, G-AER-16, G-AER-09.
- **Affected.** 1 ecosystem, 7 rows: P11 Twixtor, P13 Neat Video, P14 Mocha, P21 Depth Scanner 2, P01, P02, P17.
- **Today.** 32 samples within ±10 s (`compute.md`:302; `sdk.md`:741). `kinds.md`:1842 says 64; `compute.md`:297 says
  the tighter limit wins.
- **Smallest change.** Separate source-map anchors from local support, so a far frame is an anchor and not a sample. A
  host layer-to-atlas node for one layer at many times. Chapters: compute §§3, 5; kinds §3.2; sdk §5.
- **Conflicts.** None if the 32-sample cap stays. The check flags owner.

### T-28 · GPU simulation · L · large

- **Need.** Particle, cloth and 3D tools need neighbour search, ray queries and timed mesh sequences on the GPU.
- **Sources.** G-AER-02, G-AER-17, G-AER-03, G-AER-11.
- **Affected.** 1 ecosystem, 7 rows: P01 Particular, P02, P03 Element 3D, P07, P17, P18, P27.
- **Today.** `gpu-compute@1` and `draw@1`: 1,048,576 instances, 4,194,304 triangles (`compute.md`:617, 621). No sort,
  bin or prefix-count operation. `kinds.md`:1910 stores models in placement data.
- **Smallest change.** Host sort, bin and prefix-count operations; a timed mesh asset; ray queries later. Chapters:
  compute §§4, 5, 7; kinds §2.13.
- **Conflicts.** Volumes (G-AER-11) are deferred by D22.

### T-29 · Nesting and published inner parameters · L · large

- **Need.** `nest@1` is named in the registry but has no wire form, no plan operation and no rule for the identity of
  inner parameters.
- **Sources.** G-AER-05, G-FLM-14, G-MTA-09a, G-MTA-09b (deferred by the check).
- **Affected.** 3 ecosystems, 4 rows: P06 Sapphire, P17, P18 (EC); P02 (FC).
- **Today.** `kinds.md`:1855 lists the extension. `compute.md`:239 has no plan `Op` for it and `sdk.md` §3.6 no builder.
  `kinds.md`:562 and 580 offer it on vector kinds the row excludes.
- **Smallest change.** One plan operation (`Op::Entry`) and published per-placement parameters with stable ids.
  Chapters: compute §3; kinds §3.2; sdk §3.6.
- **Conflicts.** None.

### T-30 · Audio real-time contract · L · medium

- **Need.** Live audio has five different overrun and suspend rules, no proof of speed beyond one filter, differing
  event sets, and missing port builders.
- **Sources.** G-AUD-01(a), -23, -10, -25, -09, -07, -17, -14, -18.
- **Affected.** 1 ecosystem, 23 rows; G-AUD-01 touches every live placement.
- **Today.** Per processor, p99 ≤ 25 % of the block (`kinds.md`:214); the graph gets 50 % (`soundcraft.md`:569). Suspend
  at twice the budget, twice the graph or twice the deadline (`kinds.md`:214; `compute.md`:946; `engine.md`:1197–1198).
  `sdk.md`:1257–1258 has eight event bodies without modulation or ramps.
- **Smallest change.** One definition of budget, overrun, late block and trap. One generated event layout with ramps and
  a fixed control quantum. Two port builders in `AudioLayout`. Run the planned benchmarks; add `tanh`, `exp`, `sin` and
  a partitioned convolver to the shared maths. Chapters: engine §§8, 10–11; sdk §5.9; kinds §§1.7, 2.5.
- **Conflicts.** D9 holds. Measured admission at arm time (G-AUD-01(b)) and the instance link are owner.

### T-31 · Audio libraries, streaming, clip editors and native scaling · O · large

- **Need.** Sampled instruments stream from disk, hold gigabytes, ship preset banks and often need native code. Clip
  editors have two possible owners.
- **Sources.** G-AUD-05, -22, -02, -06, -04, -24, -19.
- **Affected.** 1 ecosystem, 19 rows, including Kontakt 8, Omnisphere, Keyscape, BBC Symphony Orchestra, Superior
  Drummer 3 and Melodyne.
- **Today.** `streaming@1` is a registry row; `sdk.md` §5.9 has no stream slots (`soundcraft.md`:193–194 defines them).
  Instance 128 MiB, helper 512 MiB, no 64-bit memory (`engine.md`:1180; `native.md`:892). One helper per plugin per
  document and one live worker (`native.md`:286, 299, 896).
- **Smallest change.** Stream slots with a per-block request list; a host page pool outside instance memory; a bank
  index; one owner for clip editing; helper CPU share scaled with armed placements. Chapters: sdk §5.9; engine §§10–11;
  native §§4, 8–9; persistence §9.
- **Conflicts.** No in-process native code. Memory caps. `soundcraft.md`:823 already assumes a 3 GiB native path that
  nothing allows.

### T-32 · Collaboration, widgets and shows · L · medium

- **Need.** Shared widgets need votes that survive concurrent edits. Presentation add-ins need visits, reveals and a
  pointer during a show.
- **Sources.** G-VEC-04, G-DDP-16.
- **Affected.** 2 ecosystems, 3 rows: T33 lil poll (FG); K4 Mentimeter, K9 ClassPoint (DK).
- **Today.** D25 covers records and collaboration. `kinds.md` §2.12:1735–1736 says pure event replay; `figcraft.md`
  §4:210 and `persistence.md` §13:990–996 differ. `show@1` binds to elements only (`kinds.md`:1881).
- **Smallest change.** A per-voter record type with a merge rule; show-scoped visit and reveal events. Chapters: kinds
  §§2.12, 3.2; persistence §13; ui §6.
- **Conflicts.** D25. The show part is flagged owner.

### T-33 · Text ranges, data links and fields · L · medium

- **Need.** Data-merge and translation tools need editable linked story ranges, refresh of a source range, folios and
  link targets, converted citation and equation fields, and computed list labels in the text projection.
- **Sources.** G-DDP-02, -04, -25; G-OFN-04, -05, -12; office A1.
- **Affected.** 2 ecosystems, 6 named rows: D1, D2, D5, D10 (DC); K1, K7 (DK); plus Word and note rows the office check
  does not list one by one.
- **Today.** A field is atomic (`document-api.md`:799). Connectors pull only (`kinds.md`:1149–1157). `kinds.md`:1758
  promises chart refresh through a transfer link that is consume-once (`permissions.md`:202–212).
- **Smallest change.** Expose the host's placeholder range machinery to plugins; a refreshable source range under a
  grant; labels in the projection. Chapters: document-api §§7.5, 7.9; kinds §2.12.
- **Conflicts.** Refresh after reopen needs a grant (T-08). Two parts are flagged owner.

### T-34 · Tables and workbooks · L · medium

- **Need.** Bulk table work needs a batched, job-only `table.fork` contract, sheet create, rename and reorder, and a row
  reorder that keeps formatting.
- **Sources.** G-OFN-02, G-OFN-15, G-DDP-20.
- **Affected.** 2 ecosystems, 4 rows: G3, G5 (GC); D6, D9 (DC).
- **Today.** `table.fork` is a registry row (`kinds.md`:1898) and hard case K80 is marked "Covered" (`kinds.md`:2031);
  `document-api.md` §7.6 does not define it and differs from `gridcraft.md` §3:99–103.
- **Smallest change.** Align §7.6 with the app chapter and define the fork. Chapters: document-api §7.6; gridcraft §3.
- **Conflicts.** None.

### T-35 · PDF print facts, structure and marks · L · large

- **Need.** Preflight, tagging, redaction, measuring and signing tools need print facts with repairs, tag-tree queries
  and edits, native redaction marks with a report, a measure scale, and the signing state.
- **Sources.** G-DDP-03, -09, -26, -23, -19, -24.
- **Affected.** 1 ecosystem, 7 rows: P1, P2, P3 Redax, P5, P7, D8, D11.
- **Today.** Fixes are staged transactions (D30). `kinds.md`:1073 uses `common::Structure` and `page::Contrast`, which
  no chapter declares. `kinds.md`:2174 lets a command start host signing; `document-api.md`:1034–1049 has no such
  operation.
- **Smallest change.** Extend the `page` family with print facts, structure reads and edits, coded marks and a
  signing-state read. Chapters: document-api §§6, 7.10; pdfcraft §3.
- **Conflicts.** None. Signing keys stay in the host.

### T-36 · Host services: OCR, math layout and fonts · L · medium

- **Need.** Some work should be a host service, not plugin code: OCR with an aligned text layer, math layout with
  metrics, font resolution, glyph matching and shape outlines.
- **Sources.** G-DDP-07, G-DDP-15, G-OFN-11, G-VEC-13, A18 (G-AES-22), G-PHO-18.
- **Affected.** 5 ecosystems, 4 named rows: P4 OCR (PD), D4 (DC), Font Manager (EC), Fontself (PC).
- **Today.** Host services cover text shaping, raster, encode and flow (`compute.md` §9:996–1009). Hard case K75 marks
  OCR "Covered" (`kinds.md`:2026) though PdfCraft offers no inference (`kinds.md`:1854).
- **Smallest change.** Add host OCR and a font resolver to the service list; a math layout service later. Chapters:
  compute §9; kinds §5; document-api §7.4.
- **Conflicts.** Package fonts and math metrics are flagged owner.

### T-37 · Handoff to other programs and round trips · O · large

- **Need.** Many workflows send a full-resolution file to another program and take the result back. Plugins cannot
  launch a program, watch for its return or pass more than 64 MiB to a sibling app.
- **Sources.** L09 (G-LGT-07, -21), G-OFN-09, G-FLM-17, the Overlord part of A10.
- **Affected.** 3 ecosystems, 5 named rows: Topaz, DxO PureRAW, Nik, Helicon, Capture One (LC); Overlord (EC); cross-app
  links (office).
- **Today.** Launching programs is refused (`kinds.md`:2176; `permissions.md`:498). Transfer is 64 MiB, consume once
  (`permissions.md`:202–212). Clipboard is plain text at first (`document-api.md`:1253–1255).
- **Smallest change.** A host-selected external edit with an explicit mode, a validated return and a separate import.
  File export and import for large sibling transfers. Chapters: permissions §§2, 6; app chapters.
- **Conflicts.** The check rejects guest-chosen executables, arguments and ambient watches.

### T-38 · Colour modes and inks · L · small

- **Need.** Prepress tools need CMYK, Lab and spot buffers negotiated at the kind level, and element paint that keeps
  separations.
- **Sources.** G-PHO-13, G-VEC-11, G-DDP-12.
- **Affected.** 3 ecosystems, 4 rows: T04 Phantasm, T11 Esko DeskPack, T15 (VC); D7 BarcodeMaker (DC).
- **Today.** `kinds.md` §2.1:297–303 gives `rgba32f`. `compute.md` §2:70, 101–104 and `photocraft.md` §4:230–233
  describe other layouts.
- **Smallest change.** Explicit ink and Lab layout matching with safe refusal. Chapters: kinds §§2.1, 3.2; compute §2.
- **Conflicts.** None.

### T-39 · Scripts · O · already O4

- **Need.** Script collections, action packs and automation tools assume a user-script tier.
- **Sources.** A11 (G-AES-08), G-OFN-08, G-PHO-16, L21; rejected for core: G-DDP-22, G-VEC-16.
- **Affected.** 4 ecosystems, 5 rows: Automation Blocks, KBar scripts (EC); action packs (PC); darktable scripts (LC);
  T18 creold scripts (VC).
- **Today.** `scripts@1` shows the source at consent (`kinds.md`:1874). O4 places the script tier after the core.
  `tooling.md`:1129–1134 treats a script as a macro, which `kinds.md`:1792–1793 does not.
- **Smallest change.** None in core. Typed macro stops and conditions (G-PHO-16) can go ahead as data. Chapters: kinds
  §§2.13, 3.2; sdk §12.
- **Conflicts.** O4 is already with the owner.

### T-40 · Offers and host lists that do not match · L · small

- **Need.** An app chapter and the registry often disagree on which app offers a kind or extension. Build sheets were
  written against the wrong list.
- **Sources.** G-CAD-09, office A2, G-VEC-24 (includes -17 to -19); see CONTRADICTIONS.md.
- **Affected.** 3 ecosystems as gaps; nine checks as contradictions. No row count is given.
- **Today.** D27: the offer is the truth. `kinds.md`:21–22: the app chapter wins. `workspace@1` is read-only in CADCraft
  and SolidCraft; NoteCraft has no per-page view slot.
- **Smallest change.** Regenerate the registry's host columns from the app chapters and test each offer. Chapters: kinds
  §§2, 3.2; app chapters.
- **Conflicts.** None. A new view slot is flagged owner.

### T-41 · Material graphs, sockets and surface shaders · L · medium

- **Need.** Material and texture tools need typed sockets that match between chapters, a `surface` shader interface,
  typed PBR outputs, tangent basis edits, camera attachment and curve sources.
- **Sources.** G-MTA-02, -07, -11, -12, -13, -14; G-PHO-21; material-texture-ani X1.
- **Affected.** 2 ecosystems, 2 named rows: T8 World Space Normal shader (TC); Filter Forge (PC).
- **Today.** `sdk.md` §5.5 and `kinds.md` §2.3 differ on sockets. `engine.md` §8.1 has no `r32uint`. D54 omits
  `surface`, which D23 names. `asset.model` means inference weights in `kinds.md`:1794 and a 3D model in two app
  chapters.
- **Smallest change.** Align the socket list; define the `surface` interface; rename one `asset.model`. Chapters: sdk
  §5.5; kinds §§2.3, 2.13; compute §4.
- **Conflicts.** D23 against D54.

### T-42 · Sensitive writes and derived data · O · medium

- **Need.** D15 scopes reads of sensitive fields. Writes of location or faces, and data derived from pixels such as face
  signatures, have no stated consent or retention rule.
- **Sources.** L13 (G-LGT-18).
- **Affected.** 1 ecosystem, 3 rows: Geoencoding, Aftershoot, Excire.
- **Today.** D15; `permissions.md` §2:112–116 extends the rule to derived field values and 137–141 scopes edits.
- **Smallest change.** Field-specific write review and use-bound retention for derived data, on every execution path.
  Chapters: permissions §§2, 6, 12.
- **Conflicts.** D15. Changes what users see at consent.

### T-43 · Small document and timeline operations · L · small each

A bundle of independent small items. It is not ranked.

- **Film timeline.** Transition progress on the last frame and the missing-side policy (G-FLM-04, -22); woven rows for
  interlaced sources (G-FLM-11); protected time ranges in templates (G-FLM-07). Rows: P14, P22, P25, P26.
- **EffectCraft.** A user button bound to a command and arguments (A09: KBar, Motion Tools, EaseCopy); large media
  library browse (A15); seek the main viewer from a panel (A19).
- **PhotoCraft.** Replace Contents (G-PHO-19, mock-up batchers); a new-document destination for a command or job
  (G-PHO-15); still-image metadata and auxiliary items (G-PHO-12).
- **VectorCraft and FigCraft.** Native child edits in a generated grid (G-VEC-25, T30); cross-entry paint, role and
  token data (G-VEC-09, -10, -12).
- **CADCraft.** Scene light and material reads and a render export slot (G-CAD-10).
- **MaterialCraft.** An exporter that publishes executable web content (G-MTA-08, A9) is an owner call, not a small one.

### Rejected gaps

| Gap | Check | Reason |
|---|---|---|
| G-AES-13 general worker kind | ae-session | Folded into the render queue (T-17) |
| G-AES-20, -21, -23 | ae-session | Existing work; blanket exclusion rejected; settled by D45 and D52 |
| G-FLM-08 | film | Restates the network rule |
| G-FLM-13, -15, -16 | film | A build item and two FilmCraft features |
| G-PHO-17 | photo | Not a product blocker |
| G-VEC-15, -16, -17, -22 | vector-fig | Wrong premise on autosave; two plugin systems (O4); a second layout; selection trigger |
| G-DDP-14, -18, -22 | design-deck-pdf | Connector push for local files; cap already present; scripts in core (O4) |
| G-AUD-13, -20 | audio | Foreign binaries in process; network rule |
| G-CAD-03, -04 | cad-fab | Devices and network are boundaries, not gaps |
| G-MTA-01, -06, -16 | material-texture-ani | Loss report exists; network rule; not a gap |
| G-OFN-13 | office-notes | Browser capture is outside the system |
| Parts of G-LGT-01, -06, -07 | light | Unbounded job time; store by package id with a 1 GiB default; guest-chosen executables |

## 3. Ranking

Method. For each theme: E is the number of research files with a kept gap in it, out of 11. P is the number of teardown
rows the checks name against it. AE is 1 if either EffectCraft file is among them. Score = P + 2 × E + 5 × AE. P is the
upper bound on rows that could move; the checks do not say which single change makes a row Buildable, so a lower bound
is given only in section 5.

### 3.1 L themes

| Rank | Theme | E | P | AE | Score |
|---:|---|---:|---:|---:|---:|
| 1 | T-01 Batched reads and edits | 5 | 22 | 1 | 37 |
| 2 | T-23 Filter designer pages and live preview | 5 | 20 | 1 | 35 |
| 3 | T-21 Group file publication and receipts | 6 | 11 | 1 | 28 |
| 4 | T-25 Selection, masks, source pixels and raw as inputs | 5 | 12 | 1 | 27 |
| 5 | T-30 Audio real-time contract | 1 | 23 | 0 | 25 |
| 6 | T-17 Render queue and joined output | 4 | 11 | 1 | 24 |
| 7 | T-16 Motion document family | 1 | 14 | 1 | 21 |
| 8 | T-26 Tools: hover, anchors, stroke scope, prompts | 4 | 12 | 0 | 20 |
| 9 | T-36 Host services: OCR, math layout, fonts | 5 | 4 | 1 | 19 |
| 10 | T-20 Typed exporter plans and export chains | 3 | 11 | 0 | 17 |
| 11 | T-05 Analysis data validity after edits | 2 | 7 | 1 | 16 |
| 11 | T-24 Render on request | 3 | 10 | 0 | 16 |
| 13 | T-29 Nesting and published inner parameters | 3 | 4 | 1 | 15 |
| 14 | T-19 The `cad` family and exact geometry | 1 | 12 | 0 | 14 |
| 14 | T-27 Temporal limits | 1 | 7 | 1 | 14 |
| 14 | T-28 GPU simulation | 1 | 7 | 1 | 14 |
| 17 | T-15 Expressions | 1 | 6 | 1 | 13 |
| 18 | T-22 Large pixel and media writes | 2 | 8 | 0 | 12 |
| 19 | T-33 Text ranges, data links and fields | 2 | 6 | 0 | 10 |
| 19 | T-38 Colour modes and inks | 3 | 4 | 0 | 10 |
| 21 | T-35 PDF print facts, structure and marks | 1 | 7 | 0 | 9 |
| 22 | T-18 The `catalog` family | 1 | 6 | 0 | 8 |
| 22 | T-34 Tables and workbooks | 2 | 4 | 0 | 8 |
| 24 | T-32 Collaboration, widgets and shows | 2 | 3 | 0 | 7 |
| 25 | T-40 Offers and host lists | 3 | 0 | 0 | 6 |
| 25 | T-41 Material graphs, sockets and surface shaders | 2 | 2 | 0 | 6 |

Two cautions. T-15 ranks low on breadth, yet it holds three of the five rows the ae-session check moved to Blocked. T-36
ranks ninth on breadth with only four named rows.

### 3.2 O themes

| Rank | Theme | E | P | AE | Score |
|---:|---|---:|---:|---:|---:|
| 1 | T-12 What the later broker would still not serve | 6 | 31 | 1 | 48 |
| 2 | T-10 Local machine-learning execution | 9 | 15 | 1 | 38 |
| 3 | T-13 Licensing and entitlement | 5 | 16 | 1 | 31 |
| 4 | T-02 Job continuation across budgets | 4 | 10 | 1 | 23 |
| 5 | T-07 File size caps, range reads and content roots | 4 | 15 | 0 | 23 |
| 6 | T-31 Audio libraries, streaming, clip editors, native scaling | 1 | 19 | 0 | 21 |
| 7 | T-03 Placement data size and paging | 3 | 9 | 1 | 20 |
| 8 | T-39 Scripts (O4) | 4 | 5 | 1 | 18 |
| 9 | T-06 Memory and device caps for large frames | 3 | 5 | 1 | 16 |
| 10 | T-08 Stored grants for unattended and repeat runs | 3 | 8 | 0 | 14 |
| 11 | T-04 Permission for own placement data and frames | 4 | 0 | 1 | 13 |
| 11 | T-09 Durable private store | 2 | 4 | 1 | 13 |
| 13 | T-37 Handoff to other programs | 3 | 5 | 0 | 11 |
| 14 | T-42 Sensitive writes and derived data | 1 | 3 | 0 | 5 |

T-04 scores low because no row names it. It is small, it affects every analysis effect, and After Effects ships first,
so it should be decided early.

## 4. Limits the checks found too small

"Differs" marks a limit that two chapters state differently.

| Limit | Where stated | Real need and product | Proposed value or mechanism | Differs |
|---|---|---|---|---|
| Job: 4,096 host calls, 256 per unit | `permissions.md` §13:1041–1050; `engine.md` §10.2:1184 | `sdk.md` §11(h) example stops at frame 1,365 (film). A 20 × 300 bake needs 6,000 reads (ae-session). Two calls per photo gives 2,048 photos per job; 100,000 photos need 49 job budgets (light) | Count a page once; list-valued edits (T-01). Resumable job (T-02). Keeps the cap and still bounds work | `engine.md` §11.3:1338 calls a job one call |
| Job: 10 minutes elapsed | `permissions.md` §13:1048–1050 | CAM, simulation and nesting solvers: S01, S02, S07, S08, T01 (cad) | Long-job class built from resumable admissions with checkpoints; user resumes | No |
| Draft: 1,000 steps and 8 MiB | `permissions.md` §13:1046; `document-api.md` §14:1336–1338 | 3,000 distinct recipe patches need three drafts (light). 50,000 rows (ae-session). T08, T23 cleanups (vector-fig) | Bounded ordered multi-target writes charged by expanded work; per-chunk undo group | No |
| Fix: 32 edits per alternative, 128 findings per page | `document-api.md` §6:591–605 | PDF preflight fix-all, P1 (design-deck-pdf) | State that Apply All is a reviewed union; no cap change | No |
| Query: 128 or 512 rows per page; `collect_all` 4,096; 65,536 handle issues | `document-api.md` §3:385–395; `permissions.md`:566–568 | 50,000 rows is 391 pages at 128 (ae-session). 100,000 photos is 196 to 782 pages and exhausts handles (light) | Page-local leases and key projections that issue no handle | No |
| Tool output 2 MiB per call; command 8 MiB | `permissions.md`:1040; `permissions.md`:1037–1051 | Placement data rewrites (ae-render); large mask changes, T06 (vector-fig); bulk raster producers (photo) | Revision-scoped tiled raster source; paged placement data | No |
| Placement data: 16 MiB per value, whole-value writes, 64 MiB and 16,384 records per artifact | D32; `persistence.md`:994, 369–378 | Neat Video profiles, Mocha solves (ae-render); painted masks (photo); one stage per photo across a catalogue (light) | Paged typed placement data; native mask references; an artifact partition rule | No |
| Plugin storage: settings 8 MiB per entry, 32 MiB per installation; cache 64 MiB per entry; data bag 64 KiB per value, 8 MiB per package | `permissions.md` §6:666–682; `persistence.md` §10:895–897 | Excire signatures: about 800 MB per 100,000 images (light) | A measured, revocable, rebuildable index store with a visible quota | `sdk.md` §8.5:2168–2172 promises a 64 MiB store no other chapter has |
| Instance 128 MiB; guest span 64 MiB; app total min(1 GiB, RAM ÷ 8); helper 512 MiB | `engine.md`:967, 1180, 1192; `permissions.md`:1036, 1051; `native.md`:892 | Sample libraries (audio). Five 45 MP images at 16 bytes per pixel need 55 spans per pass (light). SmartAlbums spread, about 396 MiB (light) | Host-owned page pool outside instance memory with its own ceiling | `permissions.md` §13:1068–1070 says "256 MiB instance cap"; `soundcraft.md`:823 assumes about 3 GiB |
| Device: 256 MiB new allocations per step; 64 MiB per storage array; 268,435,456 input texels | `compute.md`:303, 619 | 8K planes and global operations: Deep Glow, RSMB (ae-render); M2, M4 (material-texture-ani) | Tiled global operations first; then a declared raise with admission | No |
| Temporal: 32 samples within ±10 s | `compute.md`:302; `sdk.md`:741 | Twixtor, Neat Video, Mocha, Depth Scanner 2 (ae-render) | Source-map anchors apart from local support | `kinds.md`:1842 says 64; `compute.md`:297 says the tighter wins |
| Replay: 32 interactive, 4,096 offline steps; private disk cache 64 MiB per entry | `compute.md`:918, 1055–1058 | Simulation checkpoints: Particular, P07, P18 (ae-render) | A checkpoint disk quota the user can see | No |
| Inference: eleven operators, 128 MiB weights, 512 operators, 64 MiB per tensor, 8 billion multiply-adds; package member 256 MiB | `compute.md` §9:1016–1027; `engine.md` §3.1:200–201 | Depth, upscale, matting models (ae-render, photo). A small speech model is about 0.9 GiB (film) | Add operators by fixture; a local model asset outside the package | No |
| Picked file: 512 MiB, 1 GiB per action, whole snapshot copy | `permissions.md`:625, 632 | Camera originals (film), sample libraries (audio), point clouds, A08 (cad) | Read-only content root, read by offset | `kinds.md`:1797, 1864, 2043 say "range reads" |
| Listing: 1,000 entries, depth 8; folder grant ends with the session | `permissions.md`:633–636, 78, 575 | Media folders, P20, P23 (film); libraries (audio); mirrors (light) | Paged listing; a stored grant is an owner call (T-08) | No |
| Output: 100 files, 2 GiB per file, 10 GiB per batch | `permissions.md`:643–655 | A 1,000-file run is ten batches (ae-session); 2,000 files is twenty (light); long video over 2 GiB (film); texture sets (material-texture-ani) | One review covering a continued batch; host-streamed writer | No |
| Transfer: 64 MiB, consume once | `permissions.md`:202–212; `document-api.md` §11:1239–1255 | 64 MiB is 4,194,304 pixels at 16 bytes per pixel (light); chart refresh (vector-fig, design-deck-pdf, office-notes) | File export and import now; later a host-streamed immutable value | `kinds.md`:1758 promises refresh over a transfer |
| Broker (later): 256 KiB out, 2 MiB in, 15 s, 10 per minute | `permissions.md` §9:846–887 | Cannot upload a photo, a deck or a signed PDF (light, office-notes, design-deck-pdf) | Host-staged artifact upload with a receipt | No |
| Vector effect output: 1,000,000 segments | `kinds.md`:555–558 | A full A4 halftone is about 1,391,640 segments, T03, T04 (vector-fig) | Instanced output or live symbol copies | No |
| Audio: 25 % of the block per processor at p99 | `kinds.md`:214 | Three processors at the limit pass the graph budget (audio) | One definition; measured admission at arm time | `soundcraft.md`:569 gives the graph 50 %; three suspend rules |
| Helper: one logical CPU, no thread pool, one helper and one live worker per plugin per document | `native.md`:33–34, 286, 299, 896 | Sampled instruments (audio); solvers that `solidcraft.md`:179 sends to native (cad) | Scale CPU share and workers with armed placements; owner call | No |
| Hook: 50 ms work, 250 ms elapsed | `permissions.md` §13:1042; `engine.md` §10.2:1185 | Export and delete checks (light) | Say how many checks share the window | `kinds.md`:215, 1629 give checks two seconds |
| Provider: 1 s work, 5 s elapsed, 8 MiB | `permissions.md`:1038; `engine.md` §10.2:1176–1184 | Camera raw decode, P18 (film) | A decoder resource profile | `kinds.md`:1172, 1198 put importers and exporters in the job lane |

The five limits found too small most often: the job call and time budget (film, ae-session, light, cad-fab,
office-notes); the draft and fix edit caps (ae-session, vector-fig, design-deck-pdf, light, film); instance, device and
app memory (ae-render, material-texture-ani, audio, light, photo); the picked-file size cap with its whole-file copy
(film, audio, cad-fab, light); and the inference profile (ae-render, photo, film, light, with five more checks on which
apps offer it). Placement data size is sixth (ae-render, photo, light).

## 5. Estimate: closing the top ten L and top five O themes

This is an estimate. No check tested these moves. It is a best case: a row moves only where a check names one of the
closed themes as its main break, and it assumes no second break remains.

Closed: T-01, T-23, T-21, T-25, T-30, T-17, T-16, T-26, T-36, T-20 (L) and T-12, T-10, T-13, T-02, T-07 (O).

| Research file | After the check | Estimate | Rows assumed to move |
|---|---|---|---|
| ae-render | 13/13/2 | 13/14/1 | P26 off Blocked (T-10, T-25). P21 stays: it also needs T-27 |
| ae-session | 0/18/10 | 4/19/5 | Flow, EaseCopy, True Comp Duplicator, subtitles back to Buildable (T-16, T-01). Template authoring, BG Renderer, Frame.io, AI assistance, Overlord off Blocked (T-16, T-17, T-12) |
| film | 4/20/6 | 5/25/0 | P05 Looks to Buildable (T-23). P17, P18, P19, P24, P28, P30 off Blocked (T-12, T-07, T-17, T-21, T-10) |
| photo | 1/21/6 | 3/24/1 | Dehancer Photo, DxO ViewPoint to Buildable (T-23). Topaz Photo, Luminar Neo, Retouch4me, Higgsfield, diffusion bridges off Blocked (T-10, T-12) |
| light | 1/18/9 | 2/20/6 | Duplicate finders to Buildable (T-01). SmugMug, Imagen, LrGeniusAI off Blocked (T-12) |
| vector-fig | 3/23/9 | 4/29/2 | T05 to Buildable (T-26). T15, T20, T27, T31, T32, T34, T35 off Blocked (T-12, T-10) |
| design-deck-pdf | 0/17/12 | 0/27/2 | D3, P8 (T-20), P4 (T-36), D10, D12, K3, K4, K5, K8, K9 (T-12) off Blocked |
| audio | 5/13/12 | 6/15/9 | ShaperBox to Buildable (T-30). Dolby Atmos Panner (T-30), FL Stem Separation (T-10), XO (T-07) off Blocked |
| material-texture-ani | 12/14/4 | 12/16/2 | M5, M10 off Blocked (T-12) |
| office-notes | 2/23/11 | 2/32/2 | W4, W8, W9, W10, M1, M2, M4, M5, M6 off Blocked (T-12). W1 and G6 stay: O1 keeps streams off |
| cad-fab | 5/17/8 | 5/20/5 | A08 (T-07), S06 (T-12), T06 (T-20) off Blocked |
| **Total** | **46/197/89** | **56/241/35** | Buildable +10, Blocked −54 |

What the estimate says.

- The ten L themes alone give about 56/194/82: ten rows return to Buildable and seven leave Blocked. Most rows carry
  several losses, so one closed theme rarely makes a row Buildable.
- The five O themes move about 47 rows from Blocked to With loss. About 35 of those are T-12, and none of the 35
  happens in the core, because the network phase comes later.
- Before any network phase, the best-case gain from all fifteen themes is about ten Buildable rows and about nineteen
  rows off Blocked.
- After Effects gains most from the L list: four session rows return to Buildable. Expressions (T-15) is outside the top
  ten and keeps Duik, Joysticks 'n Sliders and Ray Dynamic Color Blocked.

## 6. Inventory additions

Products and cases the research or the checks say each app's inventory should add. Row ids are proposals from the
research files.

| App | Add | Change or flag |
|---|---|---|
| EffectCraft (render) | AutoFill 2; Trapcode 3D Stroke; Depth Scanner 2 plus a second temporal model fixture; a detail-preserving upscale row | Split EC031 (Particular, Form) and EC035 (colour picker, trained keyer); expand EC047 and EC048; keep EC057 as history and EC027 as the bundled baseline |
| EffectCraft (session) | EC101 Limber 2; EC102 Flow; EC103 AEUX; EC104 Explode Shape Layers 3; EC105 True Comp Duplicator; EC106 Rift; EC107 AfterCodecs; EC108 Font Manager; EC109 Motion Graphics Template authoring; EC110 project cleaners; EC111 Frame.io V4 panel; EC112 AI-assist panels; EC113 subtitle import and export; EC114 Ray Dynamic Color; EC115 AEJuice Pack Manager | Check: the EC075 split is unsupported; MoBar and Kease were not torn down |
| FilmCraft | Motion Bro; Motion Array; editable title packs; Tracking Callouts; Transcriber with a caption validation case; an OpenFX portability case; Color Finale LUT Manager; variable frame rate conform, proxy relink and multistream import tests; camera-original archive with proxies | Split FC080 (decode, source controls, proxy regeneration) |
| PhotoCraft | PC101 Fontself Maker; PC102 GuideGuide; PC103 Higgsfield; PC105 batch smart-object mock-ups; PC106 commercial action bundle; PC107 focus stacking; PC108 Dehancer Photo; PC109 stock asset panel | Check: PC104 remove.bg service has ended; PC082 is mislabelled; PC023 is manual, not inference; Nik is now version 9 |
| LightCraft | Aftershoot; Imagen; SmugMug publish; Pixieset or PhotoShelter; Immich publisher; control surfaces; vendor tether; Mastin Labs; RNI All Films 5; LrGeniusAI; Luminar Neo round trip; SmartAlbums; MarkMyPics; Controlled Vocabulary; Capture One plugin classes; darktable scripts | Check: build Keyword Master and TPG LR Backup as separate sheets; MarkMyPics could not be verified; LC028, LC072, LC078, LC079, LC088, LC097–LC100 are weak or host built-ins |
| VectorCraft | Pantone Connect; a script collection; a batch layer exporter; Hot Door Control; an AI vectoriser | VC051, VC090, VC095–VC097 doubtful; VC099 is built in |
| FigCraft | Lokalise; an AI design assistant; a codegen plugin; a text review plugin; Locofy; a perspective mock-up tool | FG006 and FG072 unverified; FG091 and FG092 overlap native voting |
| DesignCraft | XMPie uCreate Print; WoodWing Studio; Multi-Find/Change; built-in Math Expressions as a baseline | Rename DC053 to Connect Fonts; flag DC012, DC016, DC017, DC019, DC072–DC080 |
| DeckCraft | iSpring Suite; Lucidchart; draw.io | Split DK024 and DK041 (AI features); notes on DK017 and DK081 |
| PdfCraft | Acrobat Measure tools; Acrobat Sign request flow and cloud signatures; Compare Files (source unverified) | Flag PD005 and PD069; note PD100 (sandbox becomes mandatory) |
| SoundCraft, LoopCraft | Kickstart retrigger; ValhallaRoom; ZENOLOGY PRO bank recall; KORG collection updates; a lyric-to-note vocal editor; a layered separation tool; UAD-2 1176 apart from SC071; Renaissance Compressor; Trackspacer; Keyscape; BBC Professional; Plini X; Komplete Kontrol; a host scan failure and rescan row | Refresh SC054 for Omnisphere 3; rename SC072; expand LP039; keep LP020 as legacy; test the unified AutoTune |
| MaterialCraft | Reusable child graph; editable pixel function; single-photo material; tangent-provider bake; large graph stress; local library apart from the account service | Flag MC034; recheck MC066 |
| TextureCraft | A physical particle preset collection; a stylised material pack; Painterly Filter; a local preview connection; a stamp pack; the online Assets dock | Notes on TC019, TC048, TC049, TC097, TC098 |
| AniCraft | Automatic dialogue mapping; library conflicts at authoring time; camera attachment and parallax; atlas reconstruction in a game engine; video handoff; JavaScript event parity | AC066 and AC091 as history (the check could not confirm AC066's status) |
| WordCraft | HotDocs interactive assembly; ChemType; a Copilot row for file grounding | Tag the old Grammarly Office add-in as history |
| GridCraft | None | Split GC003, GC064 and the Bloomberg row; GC018 is retired |
| MailCraft | Event-based Send policy | Split MA015; prefer the web add-in for MA025 |
| NoteCraft, Craft Anything | The ten teardown workflows; native Bases; shared Notion databases and views; Sync and Publish; theme tokens against CSS; Excalidraw (the check finds it has more downloads than the three plugins the study led with) | Keep NC031 and CA033–CA035 as comparisons |
| CADCraft | JTB Batch Publish; 2D Quantity Takeoff; CAD Standards; PDFIMPORT; nXtRender as history; a CADprofi User Blocks case; Batch Standards Checker | Scope note on CC094 |
| SolidCraft | SOLIDWORKS Simulation; Toolbox and Smart Fasteners; the PDM CAD add-in; Fusion Nest Study; KeyShot Studio for Fusion; SOLIDWORKS Costing | Fix the scope of SO021; edition note on SO100 |
| StencilCraft | Boxes.py; Silhouette Studio Rhinestone; LightBurn Kerf Offset; LightBurn Save GCode; LightBurn Vendor Bundles | Update ST086 and ST089 sources; exception on ST009 |

## 7. Trust and open checks

Things no checker could verify, and that a decision would rest on.

1. **No performance evidence.** Every verdict is a judgment on paper. The only audio measurement is one stereo biquad on
   one laptop. No model, solver, simulation or library scan has been timed. Ten audio rows owe a proof; the light check
   says speed, private models and parity "remain unproved".
2. **No live offer was tested.** D27 makes the offer the truth, and no app offer exists yet. Every host-list finding in
   CONTRADICTIONS.md is a reading of two documents.
3. **Vendor model internals.** No check could open a vendor's model graph. Whether Topaz, Depth Scanner 2 or Retouch4me
   would fit a wider operator set is unknown. A hardware floor on a vendor page does not give an operator list. This
   sits under T-10.
4. **Pages that could not be opened.** Depth Scanner 2 and Neural Enhancement Suite requirement pages and the Newton 4
   guide (ae-render); three film facts read from search extracts only; think-cell and Acrobat Standard OCR pages
   (design-deck-pdf); the Cricut help page, the CETOL page and the rhinestone edition (cad-fab); MarkMyPics (light).
5. **Market share.** No ecosystem has an independent sales or install ranking. Inventories are samples. The ranking in
   section 3 counts rows, not users.
6. **Edit counts.** The ae-session ranges for edits per action are scenarios. They cannot justify a new cap; a measured
   fixture is needed first (T-01, T-02).
7. **Index sizes.** The light study estimated 200–400 MB for 100,000 photos; the vendor budgets about 800 MB. Neither
   measures this design. The store quota in T-09 rests on it.
8. **Checks that disagree.** ae-render calls the 64-against-32 sample count a contradiction; film says it is not,
   because the tighter limit wins. Three checks call the Opened hook a conflict with D24; light says the adapter already
   defers it. Pass 20 corrected the office-notes arithmetic. The material-texture-ani check prints two fact counts.
9. **Items a check did not retest.** G-AUD-15 (multi-clip edits), cad-fab R6, and G-MTA-14, whose evidence (F16) is
   unsupported.
10. **Owner flags.** The checks' owner flags are wider than the classes used here. If the owner wants every new public
    operation, then T-15 to T-29 move from L to O and the L list shrinks to contract alignment only.
