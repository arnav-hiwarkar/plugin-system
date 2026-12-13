# What the real plugins need

13 December 2026 · Research for the design, not a plan of record · Part of `docs/system/`, under
[the spine](../00-spine.md)

For the [current product sample](../products/README.md), search by study, name or ID.
Use [one end-to-end case per source](../products/proofs.md) to connect requirements to the
adapter and the actual output. This directory retains the earlier workflow analyses.

Each file in this folder tests the design against one source ecosystem: it tears down the plugins people rely on
there, writes a build sheet for each on our kinds, and ranks what is missing. Nothing in the design is built.

Use the [workflow checklist](workflows.md) to check every inventory entry and identify the API and
host changes needed to recreate it. The [coverage audit](checks/coverage.md) separates product grades,
editor operations and the earlier inventory. Use the app plans for current product verdicts.

| File | Ecosystem | Craft apps |
|---|---|---|
| [ae-render.md](ae-render.md) | After Effects: effects, generators, 3D, particles, trackers, keyers, retimers | EffectCraft |
| [ae-session.md](ae-session.md) | After Effects: scripts, panels, rigging, expressions, workflow, import and export | EffectCraft |
| [ae-ops.md](ae-ops.md) | 234 After Effects script and panel operations with an [independent recount](checks/motion-recount.md) and [current contracts](checks/motion-contract.md) | EffectCraft |
| [film.md](film.md) | Premiere Pro, DaVinci Resolve, Final Cut | FilmCraft |
| [photo.md](photo.md) | Photoshop | PhotoCraft |
| [photo-ops.md](photo-ops.md) | 361 Photoshop operations, including working copies and editable content | PhotoCraft |
| [light.md](light.md) | Lightroom, raw developers, photo libraries | LightCraft |
| [vector-fig.md](vector-fig.md) | Illustrator, Figma | VectorCraft, FigCraft |
| [figma-ops.md](figma-ops.md) | 311 Figma and FigJam user operations from 92 help articles, with [baseline checks](figma-ops.md#what-to-challenge-first) and [current recount](checks/design-contract.md) | FigCraft |
| [design-deck-pdf.md](design-deck-pdf.md) | InDesign, PowerPoint, Acrobat and [100 DesignCraft workflow checks](checks/designcraft-workflows.md) | DesignCraft, DeckCraft, PdfCraft |
| [audio.md](audio.md) | Logic Pro, Pro Tools, FL Studio | SoundCraft, LoopCraft |
| [EffectCraft workflows](checks/effectcraft-workflows.md) | 100 checks, sampled scene and geometry gaps, draft scopes and output authority | EffectCraft |
| [Publishing and local tools](checks/publishing-contract.md) | Public playback, booklet order, OCR, draft isolation, notebook ownership and project checks | DeckCraft, PdfCraft, DesignCraft, MailCraft, NoteCraft, Craft Anything |
| [Current audio check](checks/audio-contract.md) | 30 product workflows, 300 inventory IDs, required author and host operations and bounded checks | SoundCraft, LoopCraft |
| [Individual audio checks](checks/audio-workflows.md) | 300 proposed tests across the SC, PT and LP inventories, including separate carrier, trigger and spatial cases | SoundCraft, LoopCraft |
| [audio-proof.md](audio-proof.md) | Real-time audio hosts and samplers: what the audio contract must prove | SoundCraft, LoopCraft |
| [models.md](models.md) | Sixteen model classes, [evidence checks and qualification tests](checks/model-contract.md) | every app that offers inference |
| [material-texture-ani.md](material-texture-ani.md) | Substance 3D Designer and Painter, Animate | MaterialCraft, TextureCraft, AniCraft |
| [office-notes.md](office-notes.md) | Word, Excel, Outlook, note apps | WordCraft, GridCraft, MailCraft, NoteCraft, Craft Anything |
| [office-ops.md](office-ops.md) | 131 spreadsheet and 112 word processing operations, including formula trials and anchored edits | GridCraft, WordCraft |
| [cad-fab.md](cad-fab.md) | AutoCAD, SolidWorks and Fusion, cutting and laser tools | CADCraft, SolidCraft, StencilCraft |

[Independent reviews](checks/README.md) cover the original product studies. The operation tables have their
own denominators. The 604 Office and Photoshop rows have been checked for unique IDs, grade totals and local
reference keys. The [photo review](checks/photo-contract.md) traces all 361 Photoshop grades.
The [Office review](checks/office-contract.md) checks all 243 grades and 856 required class
memberships. Its primary source sample touches 70 operations. Some rows cite developer reference
material. Use those rows as research leads only. Derive our design from observed outcomes, public user guides
and the Craft source, under [the clean-room rule](../../../RULES.md).

## Original researcher brief

This template records the earlier study method. Paths are relative to `plugins-home`.
Use the [current workflow checks](workflows.md) for the final evidence requirements.

Each researcher is given a scope, an output file, its app plans, its inventories and a gap-id prefix, which fill
the `{{...}}` fields below.

```text
You are one of eleven researchers answering one question for a plugin-system design: "What do the real plugins people rely on in this source ecosystem actually entail and need, and can each be built on our design?" You do deep research (web and local), write ONE Markdown file, and change nothing else.

CONTEXT. The Craft suite is 22 creative apps, each measured against a commercial product's plugin ecosystem. We are designing one plugin system for all of them (SDK, engine, kinds, permissions, UI, document API). The design lives in docs/system/. Nothing in it is built. Your job is to test it against reality for your ecosystem and say exactly what is missing.

YOUR SCOPE: {{SCOPE}}

YOUR OUTPUT FILE: docs/system/needs/{{FILE}} (target 900–1,400 lines).

READ FIRST (local, under docs/):
- system/decisions.md (lead decisions; wins over every chapter), system/00-spine.md (complete; Appendix A fixes kind names), system/kinds.md (complete: every kind's contract and the extension list in section 3.2; other agents are editing it now, so re-read the sections you cite just before you finish).
- system/compute.md, system/ui.md, system/document-api.md, system/permissions.md sections 1–4, system/persistence.md (skim; read in full the parts your plugins touch). system/sdk.md and system/engine.md are being written; use them if they exist when you need them, and do not wait for them.
- Your app plan(s): {{APPPLANS}} and the existing inventories: {{INVENTORIES}} (TSV columns: id, name, kind, family, workflow, needs, access, source; the "needs" column uses an older vocabulary, treat it as hints). Also system/research/requirements.md Part 4 (the 40 hardest plugins).

METHOD.
1. Check the inventory against the market. Use web search to find which plugins, extensions, scripts and add-ins are most used and most sold in your ecosystem today (vendor sites, marketplaces, "best of" lists, community surveys, forums). List important products or whole classes the inventory misses, and rows that are obsolete. Give sources.
2. Pick the 25 to 30 products that matter most or are hardest (cover every class: do not pick thirty of one type). For each, do a teardown from public material (product pages, manuals, tutorials, release notes, reviews, forum threads): what the user does step by step; every input it reads (pixels, other layers, time, camera, masks, text, selection, files, the whole document); what it writes; its UI surfaces (parameters, custom controls, on-canvas handles, own windows, panels, menus, dialogs); its compute (CPU, GPU, 3D rendering, simulation, machine learning models, real-time limits, typical resolutions and sizes); its saved state; files and formats; network, accounts and licensing; interplay with other plugins or apps; what happens when it is missing. Be concrete and quantitative where the source is.
3. For each of those products write a build sheet on OUR design: the entries it becomes (kind names exactly as spine Appendix A, extensions exactly as kinds.md section 3.2), permissions, compute path (Graph, Shader, Kernel, Native), document API level, UI kinds and slots, saved state and fallback, and a verdict: Buildable / Buildable with a named loss / Blocked. Cite the chapter and section that provides each capability. Where nothing provides it, that is a gap: name the missing capability precisely and propose the smallest change (prefer an extension of an existing kind over a new kind; prefer a host service or host widget over new plugin power). Do not be generous: if a chapter only gestures at a capability without a contract, call it a gap.
4. For the rest of the inventory, classify by class in a table (class, row ids, kinds and extensions, verdict, gap ids) so that every row is accounted for.
5. Build the capability matrix: one row per distinct need across your products, with which products need it, where our design provides it (chapter and section) or the gap id.
6. Rank the gaps: by how many products they block and how important those products are. For each: what breaks without it, the proposed change, which chapter owns it, rough size (small, medium, large), and whether it needs an owner decision (anything changing what users or authors see, network access, native code for third parties).
7. Author experience: for the five most complex products, say what porting them would cost an experienced plugin vendor: what is easy, what is awkward, what they would refuse to do without. Be blunt.

FILE STRUCTURE (use these headings): 1 Summary (ten lines, with counts) · 2 Inventory check · 3 Teardowns (one subsection per product: Anatomy, Needs, Build sheet, Verdict) · 4 The rest of the inventory · 5 Capability matrix · 6 Ranked gaps (ids G-{{PREFIX}}-01…) · 7 Author experience · 8 What we should build first to prove this ecosystem (five plugins and why) · 9 Sources (every URL with the date you read it) · 10 Unverified (every claim you could not confirm).

RULES.
- Clean room. Describe every product in your own words from public product pages, manuals, tutorials, reviews and general knowledge. Do not read, quote or copy another product's SDK headers, sample code or GPL source, and never name anything of ours after another product's API. You may say in plain words what a host lets plugins do.
- Privacy. Web queries are only about public third-party products and technologies. Never put our project, repository, app or people names, paths or any personal data in a query or URL.
- Honesty. Mark anything you could not confirm as unverified. Never invent a number, a feature or a URL. Product facts come with a source; if search fails for a product, say so and rely on what you can support.
- No marketing language. Plain words, short sentences. GitHub-flavoured Markdown, prose wrapped at 120 characters (tables and URLs exempt), no trailing whitespace, one newline at end of file. Any Rust or code block has no comments.
- Header line: "12 December 2026 · Research for the design, not a plan of record · Part of `docs/system/needs/`, under [the spine](../00-spine.md)". State once that nothing in the design is built.
- Write only your one file. Do not edit any other file, do not commit, push, build or run apps, and do not start subagents.

FINAL REPLY (short): line count; counts of Buildable / With loss / Blocked among your teardowns; the top eight gaps, one line each with the products they block; inventory rows you recommend adding; anything in the design you found wrong or contradictory, with file and section.
```
