# S13 · Are the NoteCraft, StencilCraft and Craft Anything samples representative? (objection X13)

**Answer.** Not fully. None of the three reaches the 8-of-10 bar. Out-of-ecosystem cases that map to an existing join row:
**NoteCraft 7/10, StencilCraft 6/10, Craft Anything 5/10.** NoteCraft and StencilCraft fall in the middle band, so
they keep their rows and add the named missing operations. Craft Anything falls below 6, so it needs replacement rows.
There are two hard counterexamples, one each for NoteCraft and Craft Anything. Cases and URLs are in
[S13-samples.tsv](S13-samples.tsv).

Inputs: the installed joins at plugins-home `a642d9a` (`joins/{notecraft,stencilcraft,craft-anything}.tsv`, 100 rows
each), `joins/seams.tsv`, [W2](W2-notes-anything.md) §6–7 and [AP3](AP3-notes-files/summary.md). All web pages were
accessed 2026-12-13, 15:40–15:50 UTC. I had no app checkouts. Seam facts come from `seams.tsv` and are not re-read at
the app pins.

## 1. Existing rows by source ecosystem

| Host | Rows | Source split (from the `evidence` column) |
|---|---:|---|
| NoteCraft | 100 | 86 Onetastic macro pages, 10 OneNote Gem add-ins (8 onenotegem.com, 1 en.onenotegem.com, 1 addictivetips), 1 OneMore, 1 Microsoft Class Notebook, 1 OneNote Tagging Kit wiki, 1 with no URL (NC119). **All 100 rows describe OneNote add-ons.** X13 says the sample comes from one macro ecosystem. The fuller statement is one host: OneNote. |
| StencilCraft | 100 | My classification by domain: cutting, plotting, laser and nesting 47; prepress (preflight, imposition, separations, VDP, barcodes, colour proof) 23; folding, packaging and unfolding 15; general vector editing 15. The host software is Illustrator, CorelDRAW, Inkscape, Acrobat, Photoshop, InDesign, Rhino, SketchUp, Blender, Onshape and Fusion. |
| Craft Anything | 100 | 100 marketplace.visualstudio.com. W2 found that this host is a study-and-rebuild app with no source editor (W2 §0). |

**StencilCraft mixes cutting and prepress.** That mix is intended. The host's own seams cover both: ST-06/ST-07
proof sheets and ST-08 `CutJob`. The sample covers the host's areas, but it was drawn from only one kind of source:
desktop vector and CAD add-ins.

## 2. Out-of-ecosystem cases (10 per host)

| Host | Ecosystems used | Mapped | `new` cases, with the missing operation |
|---|---|---:|---|
| NoteCraft | Joplin directory, top 4 "Most popular" + 1 Recommended (excerpt read); Zim plugin manual, 5 plugins (full read) | **7** | Quick Links `missing:note-caret-completion`; editor settings `missing:editor-view-options`; Zim Version Control `missing:git-repository-transaction`, `missing:process-launch` |
| StencilCraft | Vectric Aspire preinstalled gadgets, 5 (full read); Scribus bundled scripts, 5 (full manual page) | **6** | Keyhole Toolpath `missing:depth-toolpath`; Job Setup Sheet `missing:job-sheet-report`; Autoquote `missing:text-run-rewrite`; csv2color `missing:swatch-library` |
| Craft Anything | Sublime Package Control popular, 4 (excerpt); awesome-neovim, 3 (excerpt); web visual and accessibility check tools, 3 | **5** | SideBarEnhancements `missing:project-file-move-delete`; WakaTime `missing:activity-telemetry`; Playwright screenshots and BackstopJS `missing:visual-evidence-projection` (BackstopJS also `missing:capture-tree-projection`); pa11y `missing:capture-tree-projection` |

How I chose cases. For Joplin I took the 4 "Most popular" plugins in order, then the first Recommended plugin that
added a distinct operation. For Sublime I took popular ranks 2, 3, 5 and 6. I skipped Package Control because package
installation is out of scope under the local-core decision. For Zim, Vectric, Scribus and Neovim I picked distinct
operations from public lists. They are not ranked samples. **[public]**

**Mapping quality.** 8 of the 18 mapped cases map *with loss*: NC097, NC094, NC008, ST013, ST130, CA003, CA084 and
NC100. In each the row's operation shape fits, but the source tool also does something the host refuses or lacks,
such as an external process or CMYK values. One mapped StencilCraft case, Drag Knife, rests on `cad::toolpath` (ST112). That name
is **not** a backticked term in the eight API chapters (grep at `a642d9a`), so the operation the row names is itself
unverified. **[hypothesis]** for every mapping. These are paper matches of operation shape, not tests.

## 3. Hard counterexamples

1. **NoteCraft · Zim Version Control.** Its core operation commits the notebook to a local VCS by running Git, Bazaar,
   Mercurial or Fossil. That needs process launch (family `native`) or a repository-transaction operation. No NoteCraft
   row uses either. AP3 NF006 already grades Obsidian Git as blocked. Two independent ecosystems now show the same
   workflow. **[public]**
2. **Craft Anything · WakaTime.** Its core operation sends activity to a remote service, so it needs the `network`
   family. No CA row uses it, and RULES 16 blocks it. This is a refusal by design, not a coverage gap. The join should
   record it as a blocked boundary row with its null outcome (no outbound request, no stored heartbeat). **[public]**

Not counterexamples: Playwright, BackstopJS and pa11y need no new family. Their seams already exist (CA-13
`WebVisualCheck` and CA-15 `floor_claim` in `seams.tsv`), but no join row uses them. The gap is in the sample, not in
the permission families.

## 4. Verdict per host

- **NoteCraft: supports coverage for page-content macros. Add rows.** 7/10. The OneNote-only sample misses
  completion at the caret, editor view state, and local version history. Add those 3 rows plus W2 §6's five
  (ink-to-text, alt text from OCR, transcript anchors, import with loss report, notebook checker). Together with
  AP3's 40 file-notes cases, no wholesale replacement is needed.
- **StencilCraft: the mix is fine. Add operations.** 6/10, the lowest passing band. Two gaps sit at the edge of the
  host's scope: job paperwork from `CutJob` and depth toolpaths. Two are prepress gaps: editing text runs and a
  CMYK swatch library. The colour gap matches ST-06, where `PrintItem` stores only RGB hex. Decide whether depth
  routing is in scope. If not, record Keyhole as a refused row, which brings the count to 7/10.
- **Craft Anything: needs replacement rows.** 5/10. Editor registries map 5 of 7, so the VS Code sample does
  represent *editors*. But all 3 cases from the host's real job (visual and accessibility checks of a rebuilt site)
  are `new`. The sample measures the wrong host. Replace at least the 28 `workspace@1,ui.panel` viewer rows (W2 §1)
  with rows built on CA-13, CA-14, CA-15, CA-17, CA-23 and CA-12/CA-01. Start with W2 §6's five.

## 5. Falsifiable test

The test is the per-host mapped count in the TSV: `awk -F'\t' 'NR>1{n[$1]++; if($7!="new")m[$1]++} END{for(h in n)print h, m[h]"/"n[h]}' S13-samples.tsv`.
On 2026-12-13 it printed notecraft 7/10, stencilcraft 6/10 and craft-anything 5/10. The verdict for a host changes
only when a reviewer re-maps its cases. A reviewer who re-maps a `new` case to a row must name that row's operation
that performs the case's core step. A do-nothing plugin must leave the step undone: for example, no commit for
Version Control, no diff region for Playwright and no CMYK swatch for csv2color. If a row cannot produce that
outcome, the mapping is wrong.

Not verified: the Joplin and Sublime pages were read as excerpts, and the blurbs only. Gadget availability in current
Vectric releases was not checked against the community gadget library. The Scribus script set is from the 1.5.6.1
manual. No mapping was checked against an app checkout.

## 6. Proposed X13 ledger text

> X13 · W01 · S13 tested 10 out-of-ecosystem public cases per host (S13-samples.tsv): NoteCraft 7/10 map (Joplin, Zim),
> StencilCraft 6/10 (Vectric gadgets, Scribus scripts), Craft Anything 5/10 (Sublime, Neovim, web check tools). NoteCraft
> rows are 100/100 OneNote add-ons, not only Onetastic. Hard counterexamples: Zim Version Control (process launch,
> `native`) and WakaTime (`network`, blocked by RULES 16). Decision: NoteCraft and StencilCraft keep their samples
> and add rows for the named missing operations (3 + W2 §6 five; 4). Craft Anything needs replacement rows on
> CA-13/14/15/17/23. Status: resolved for NoteCraft and StencilCraft pending row installs; open for Craft Anything
> until the replacement rows land.
