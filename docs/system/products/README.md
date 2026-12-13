# Which products should the plugin SDK support?

[Engineering plan](../README.md) · [One delivery test per source](proofs.md) · [Combining entries](composition.md) · [Editor changes](../apps/README.md) · [Scope of each task](../needs/README.md)

**Start with one package that produces the right exported frame in EffectCraft and FilmCraft.**
Then make the same package analyze a chosen shot, present a result in a Craft UI panel and
apply it once to the intended instance. That second test catches mistakes that a fast glow
alone would miss. A user can trim the clip during analysis, disable an entry while the review
panel has a cached thumbnail, or reopen an accepted edit without the analyzer installed.

This 13 December 2026 sample selects **100 cases in each of 24 source studies for 22 Craft apps**.
Two studies feed SoundCraft and two feed SolidCraft. The 2,400 rows span 1,426 entries classified
as plugins, 337 scripts, 238 integrations, 126 suites, 50 panels, 123 programmable graph products
and 100 VS Code references. A product can appear in several studies. The rows describe user
workflows and proposed operations. They do not establish installed compatibility or a global
download ranking. No editor has passed an API 4 delivery gate.

## Find an author requirement

Run from the root of this repository. The lookup reads the tables directly and produces TSV.
The export includes the original public source, task, proposed SDK need and access boundary
on every row. Use the study key for a source-specific list with reserves. An ID selects only
that record. Ordinary text searches the fields of every eligible record.

```sh
cargo build --offline --manifest-path tools/xtask/Cargo.toml -p xtask -j 3
tools/xtask/target/debug/xtask products docs
mkdir -p target/research
tools/xtask/target/debug/xtask products docs --sample > target/research/selected-products.tsv
tools/xtask/target/debug/xtask products docs filmcraft
tools/xtask/target/debug/xtask products docs "Mocha Pro"
tools/xtask/target/debug/xtask products docs WC003
tools/xtask/target/debug/xtask needs docs/system/video PR033
tools/xtask/target/debug/xtask needs docs/system/video SP109
```

The summary's `tools` includes non-graph cases, including the 100 references in Craft Anything.
In the export filter on `kind` for the precise distinction. IDs preserve provenance. They carry
no rank. The [proofs](proofs.md) pick one discriminating case for each study and specify the
host change, rejection condition and cost measurement. Read the app plan for bindings, UI,
persistence and known limits. Cases involving remote services may yield only a local subset
or an explicit refusal.

| Study key | Source and selection evidence | Host plan | First demanding case |
|---|---|---|---|
| effectcraft | [After Effects](../video/ae-evidence.md) | [EffectCraft](../apps/effectcraft.md) | AE004 planar patch and matte |
| filmcraft | [Premiere Pro](../video/pr-evidence.md) with the corrections below | [FilmCraft](../apps/filmcraft.md) | PR033 same analysis on a retimed occurrence |
| wordcraft | [Word](office.md) | [WordCraft](../apps/wordcraft.md) | WC003 stale writing suggestion |
| designcraft | [InDesign](publishing.md) | [DesignCraft](../apps/designcraft.md) | DC116 links after reflow |
| photocraft | [Photoshop](imaging.md) | [PhotoCraft](../apps/photocraft.md) | PC103 guide coordinates |
| vectorcraft | [Illustrator](illustration.md) | [VectorCraft](../apps/vectorcraft.md) | VC035 same guides in point units |
| anicraft | [Animate and Flash](illustration.md) | [AniCraft](../apps/anicraft.md) | AC144 editable in-betweens |
| lightcraft | [Lightroom Classic](imaging.md) | [LightCraft](../apps/lightcraft.md) | LC101 catalog analysis |
| figcraft | [Figma](imaging.md) | [FigCraft](../apps/figcraft.md) | FG104 mockups under concurrent editing |
| materialcraft | [Substance Designer tools](surface.md) and [nodes](nodes.md) | [MaterialCraft](../apps/materialcraft.md) | MC106 port rewrite |
| texturecraft | [Substance Painter tools](surface.md) and [generators](generators.md) | [TextureCraft](../apps/texturecraft.md) | TC102 multi-map packing |
| soundcraft | [Logic Pro](audio.md) | [SoundCraft](../apps/soundcraft.md) | SC060 instrument automation |
| soundcraft-protools | [Pro Tools](audio.md) | [SoundCraft](../apps/soundcraft.md) | PT136 offline instrument bounce |
| loopcraft | [FL Studio](audio.md) | [LoopCraft](../apps/loopcraft.md) | LP073 pattern note expression |
| gridcraft | [Excel](office.md) | [GridCraft](../apps/gridcraft.md) | GC027 private solver trials |
| deckcraft | [PowerPoint](publishing.md) | [DeckCraft](../apps/deckcraft.md) | DK101 interactive export |
| pdfcraft | [Acrobat](publishing.md) | [PdfCraft](../apps/pdfcraft.md) | PD143 redaction review |
| mailcraft | [Outlook](communication.md) | [MailCraft](../apps/mailcraft.md) | MA101 attachment access |
| notecraft | [OneNote and named macros](communication.md) | [NoteCraft](../apps/notecraft.md) | NC128 notebook traversal |
| cadcraft | [AutoCAD](geometry.md) | [CADCraft](../apps/cadcraft.md) | CC156 cleanup of unknown objects |
| solidcraft | [SOLIDWORKS](geometry.md) | [SolidCraft](../apps/solidcraft.md) | SO106 assembly occurrences |
| solidcraft-fusion | [Autodesk Fusion](fusion.md) | [SolidCraft](../apps/solidcraft.md) | SO027 component lineage |
| stencilcraft | [Cutting and prepress across several applications](production.md) | [StencilCraft](../apps/stencilcraft.md) | ST161 spot plates |
| craft-anything | [VS Code references](workbench.md) | [Craft Anything](../apps/craft-anything.md) | CA009 local definition lookup |

## What changes for the two video editors?

Keep the [original video evaluation](../video/README.md) reproducible. This selection uses all
100 AE cases. It omits PR053 because of disputed host support, PR088 because of bundling and
PR094 because of support status. The three replacements have the proposed tests below.
PR104 is a reserve. These are additional engineering cases outside the original 498 graded
workflows. They inherit no grade. The [298 Sapphire manual entries](../video/sapphire.md)
remain a separate feature census, with [per-editor constraints](../video/sapphire-hosts.md).
Counting the entries as separate products would obscure the work needed for other publishers.

| New evidence | [Shared requirements](../video/capabilities.md) | Proposed FilmCraft check |
|---|---|---|
| [PR101 DEFlicker](https://revisionfx.com/products/deflicker/premiere-pro/) | image, time, motion, color, analyze | Bind the occurrence before retiming. Inject moving brightness bands over a fixed stripe. Measure residual flicker and retained stripe contrast against a control. A missing temporal bracket must invalidate affected output. |
| [PR102 Anubis](https://help.battleaxe.co/anubis/export-preset-premiere.html) | batch, writer, codec, file | Authorize a private intermediate and a distinct final encode. Interrupt after the first finishes. The output list must say incomplete. Resume only with unchanged input, recipe and destination authority. No external executable. |
| [PR103 SubMachine](https://submachine.gitbook.io/submachine/what-is-submachine) | text, time, timeline, keys, selection | Create editable graphics from selected transcript spans in one undo step. Change a speaker segment between preview and commit. Reject stale placements and keep the other tracks unchanged. |
| [PR104 Dagger](https://knightsoftheeditingtable.com/dagger) | controls, command, selection | Resolve a shortcut through the host with a colliding display name, an editor receiving text and a locked track. Apply exactly once only when eligible. The action cannot approve its own target. |

## What belongs in the kit?

1. **Declare the task in an author test.** Use [typed entries](../sdk.md) and [known kinds](../kinds.md)
   to specify the cooperating parts. Derive the dependency check from existing declarations.
   A panel can explain a missing operation even when the corresponding renderer cannot run.
   Avoid a second manifest language. Show the unavailable step in the Plugins window.
2. **Share the host renderer and broker.** [Craft UI](../ui.md) owns controls, gestures, retained
   drawings, keyboard navigation and recovery of the original panel. An app explicitly offers
   replaceable slots. Keep trust controls outside plugin content. Apply [entry-specific authority](../permissions.md)
   to actual operations, including reads caused by another entry. Approval in one app does not
   authorize another app. No raw paths, ambient sockets or implicit companion process.
3. **Keep the expensive loops close to the data.** Prefer [bounded host operations](../compute.md)
   on resident data. Use a guarded Wasmtime kernel for custom CPU work on desktop. Qualify
   browser and [contained native](../native.md) implementations separately. Measure the complete
   guarded operation against the same native task, including copies and the actual delivered output.
   A fast plan, idle UI or skipped node cannot establish near-native performance.
4. **Keep edits native to each host.** The [adapter](../adapter.md) binds occurrence, time, unit,
   revision and writable scope. Review a private draft. Revalidate at adoption and commit once.
   Retain accepted work on reopen under the [saved-state rules](../persistence.md). The
   [combination tests](composition.md) distinguish revoking a live capability from deleting
   a user's earlier edit.
5. **Prove transfer before generalizing.** Follow the [first video proof](../video/README.md#first-vertical-slice)
   and [roadmap](../roadmap.md). Exercise the same checker in WordCraft and DesignCraft, then
   try a solver with changing dependencies. A reusable flow should survive all three without
   exposing a general editor command channel.

## Evidence and reproducibility

Start with the [earlier app workflows](../../redesign/README.md) and replace the two video inputs
with the [AE](../video/ae.tsv) and [Premiere](../video/pr.tsv) product studies. Retain eligible
plugins, suites, scripts and integrations. The VS Code study accepts marketplace references.
Separate Fusion from SOLIDWORKS. Merge the [additional cases](additions.tsv), remove the
[documented exclusions](exclusions.tsv), apply [checked corrections](corrections.tsv), then apply
[named reserves](reserves.tsv). A correction names one field (name, kind or source), the value it replaces
and its evidence. The tool refuses it when the table no longer holds that value. The 54 corrections of
13 December come from the identity, excerpt, office and host-coverage audits ([L1](../plan/work/L1-identity.md),
[W02](../plan/work/W02-excerpts.md), [E1](../plan/work/E1-office.md), [A1](../plan/work/A1-evidence.tsv), [A2](../plan/work/A2-evidence.tsv)). AC109 and AC110 are one package with two selected workflows; both rows stay (L1).
The resulting sample has 913 new rows and 1,487 carried forward. The 112 reserves remain
searchable. The three [identity questions](questions.tsv) apply to reserves only.

- **Prominence.** Prefer publisher directories, visible usage or rating counts, practitioner
  selections and documented adoption where available. Include specialist and historical
  products that expose different requirements. The source studies distinguish the signals.
  A download, marketplace rating, forum recommendation and page view are different measures.
  The evidence cannot order products consistently within every host.
- **Units.** Count a suite once when its modules are only distributed together. Preserve distinct
  scripts and separately offered tools. Keep the mixed preparation sources for StencilCraft visible.
  Designer has 27 tools plus 73 functional graph products. Painter has 50 plus 50. Those graphs
  run transformations over bound inputs. Presets and content libraries alone do not qualify.
- **Access to evidence.** The selected rows include 908 tagged `opened`, 202 `excerpt` and
  1,290 `prior` across 1,829 distinct source URLs. The first two labels describe access to
  public material. The last preserves the older inventory's evidence without inferring a fresh
  read. Some directories support several products. Some earlier cases received extra checks
  documented in the source studies. None of the labels means the tool was installed.
- **Checks.** The lookup validates IDs, names within a study, allowed kinds, source syntax,
  exclusions, questions and reserve assignments before returning even a single search result.
  Integration tests verify sample cardinality, the graph split and the selected case in every
  proof. These checks cannot detect every renamed tool, verify external URLs or demonstrate
  host performance. New evidence should change the selection explicitly and keep old IDs stable.
