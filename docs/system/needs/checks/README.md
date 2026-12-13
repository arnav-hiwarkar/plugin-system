# Checks of the needs research

12 December 2026 · Review of research, not a plan of record · Part of `docs/system/needs/`, under
[the spine](../../00-spine.md)

Use the [pass 20 audit](coverage.md) for the current counts, corrected claims and source limits.
It joins all eleven product studies to their reviews and the 22 app plans. It reconstructs each
operation census separately. The [inventory recheck](coverage.md#inventory-join) includes
[300 individual audio tests](audio-workflows.md) across both SoundCraft inventories and
LoopCraft. The original study grouped 266 of them. Manual verification is still partial.
[The original motion pass](ae-ops.md) was a self-check. [The independent motion recount](motion-recount.md)
checks both document operations and public SDK routes. The [motion review](motion-contract.md)
retests the 53 disagreements and partial routes, then exercises key edits, retry stamps, a builder
and history. The [EffectCraft checks](effectcraft-workflows.md) cover all 100 inventory IDs.
The [video checks](video-contract.md) compare three pinned hosts and test the paired roadmap.
See [FilmCraft](filmcraft-workflows.md) and [AniCraft](anicraft-workflows.md) for 200 more cases.
The [FigCraft checks](figcraft-workflows.md) trace 100 inventory tasks. The separate
[Figma and FigJam census](../figma-ops.md) has an [independent recount](design-contract.md).
It covers the 311 editor operations and revisits 47 product grades. See the separate
[VectorCraft](vector-workflows.md) and [DesignCraft](designcraft-workflows.md) checks.
The [photo review](photo-contract.md) traces 361 operation grades and 56 product rows.
The [PhotoCraft](photocraft-workflows.md) and [LightCraft](lightcraft-workflows.md) inventories
have 100 proposed checks each. Every verdict describes a design. No app has passed it.

The [Office review](office-contract.md) reconciles 243 operations and 20 product rows.
The [GridCraft](gridcraft-workflows.md) and [WordCraft](wordcraft-workflows.md) tables
trace 200 inventory tasks separately.

The [geometry review](geometry-contract.md) reconciles 68 product rows with D111–113 and D124–126.
It links individual checks for 600 workflows and the limits of the arithmetic and topology tests.

The [model review](model-contract.md) traces D123 to the retained graph observations and targeted
workflow checks. Each graph and execution target still needs qualification.

The [publishing and local tools review](publishing-contract.md) traces 33 further product
rows, revisits the 12 DesignCraft cases and adds 500 proposed workflow tests. It separates
the two Craft Anything comparisons from the original product counts.

## The brief every checker follows

Each checker is given the file to check and an output file, which fill the `{{...}}` fields below.

```text
You are the independent checker of one research file in a plugin-system design. The researcher tore down the real plugins of one source ecosystem and judged whether each can be built on our design. Your job is to find where that file is wrong. You write ONE Markdown file and change nothing else.

FILE TO CHECK: /home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/needs/{{FILE}}
YOUR OUTPUT: /home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/needs/checks/{{FILE}} (300–600 lines)

READ: the file to check, completely. Then, under /home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/: decisions.md (lead decisions; wins over every chapter), 00-spine.md, kinds.md (section 3.2 is the single list of extensions), and whichever of compute.md, ui.md, document-api.md, permissions.md, persistence.md, engine.md, native.md, sdk.md, adapter.md and apps/*.md the file cites. Read the cited sections themselves; do not trust the file's summary of them.

DO FOUR CHECKS.
1. Product facts. Pick at least 15 factual claims about real products spread across the teardowns (what the product does, what it reads, sizes, GPU or network needs, licensing), favouring the ones a verdict or a gap depends on. Check each on the web against the vendor's own pages, manuals or other primary sources. Record: claim, where in the file, verdict (confirmed, wrong, unsupported, outdated), the source URL and the date read. Never put our project, repository, app or people names in a query or URL.
2. Design citations. For every gap and for at least 25 "our design provides this" claims, open the cited chapter and section and say whether it really provides the capability as a contract (confirmed), only mentions it (weak), does not (wrong citation), or whether another section provides it that the researcher missed (missed: then the gap may not be a gap). Quote the file and line you relied on.
3. Verdicts. Try to break every Buildable and Buildable-with-loss verdict among the teardowns: name a concrete thing the real product does that the build sheet cannot do, or say you could not break it. Try to rescue every Blocked verdict: is there a way to build it with what the design has? Give a corrected verdict table with the count of verdicts you changed in each direction.
4. Gaps. For each ranked gap: is it real, is it stated precisely enough to act on, is the proposed change the smallest one that works, does it conflict with a decision in decisions.md or with a rule in the spine (no network until a later phase, no in-process native code, one gate, opening a document runs nothing), and does it need an owner decision? Add gaps the researcher missed. Merge duplicates. End with the gap list you would stand behind, ranked, each with: id, one-line statement, products blocked, proposed change, owning chapter, size, owner decision yes or no.

Also list every contradiction between design chapters that you can confirm (file, section, what each says), including ones the researcher reported.

FILE STRUCTURE: 1 Verdict on the research file (ten lines: how far to trust it) · 2 Product facts checked · 3 Design citations checked · 4 Verdicts retested · 5 Gaps: confirmed, corrected, rejected, added · 6 Confirmed contradictions between chapters · 7 Sources.

RULES. Clean room: public product pages, manuals, tutorials and reviews only; no SDK headers, sample code or GPL source. Honesty: mark what you could not check; never invent a source. Plain words, short sentences, GitHub-flavoured Markdown, prose wrapped at 120 characters (tables and URLs exempt), no trailing whitespace, one newline at end of file. Write only your one file: no other edits, no commits, no builds, no subagents.

FINAL REPLY (short): how many product facts were wrong or unsupported out of how many checked; how many design citations were wrong or weak; verdicts changed in each direction; the gap list you stand behind, one line each; contradictions confirmed.
```
