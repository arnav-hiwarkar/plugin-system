# W01 · Which Craft apps should inform plugin authoring?

13 December 2026 · [Census](W01-census.tsv) · Planning evidence only

## Decision for the integrator

- **[hypothesis] Keep the 22 plans and 24 studies as the launcher baseline.** Every listed app has a matching plan. Keep community adoption optional. Do not infer readiness from a listing. [C, H, P]
- **[hypothesis] Add ArtCraft to the wider research register as one candidate. Defer an adapter.** Its desktop and browser editors share scene state but save through different paths. Start with a camera edit. Do not add two hosts or another hundred products. [artcraft, artcraft-services, B1]
- **[hypothesis] Reframe Craft Anything around project evidence.** Grade a saved comparison before extending the VS Code sample. [craft-anything, W, S1]
- **[hypothesis] Split NoteCraft's evidence by authoring mechanism.** Add a small file-based study beside OneNote. Most of the current rows depend on one macro ecosystem. [notecraft, E, N1–N2]
- **[hypothesis] Reorder SoundCraft and narrow StencilCraft.** Lead with Pro Tools for session editing. Separate cutting extensions from prepress and native device controls. [soundcraft, stencilcraft, P, A, T]

## What was counted

- **[source C]** `work/main/craft-launcher-assets@a73e15063f95ab46170a789dfc8d665514695771/catalog.toml`. Parsed the top-level TOML `apps` array. Its 22 elements have 22 distinct IDs and repository names. Exact-line counts of `[[apps]]` also gave 22. Nested features, shots and former names contribute zero. There are 19 official and three community entries. SolidCraft, MailCraft and NoteCraft are community entries.
- **[source]** Enumerated all direct children of `work/main` with a Git file or directory. Included dependencies and forks regardless of spelling. There were 65 repositories. Joined catalog entries by exact owner/repo from the origin, with the repository suffix checked against the folder. There were 21 matches, 44 other repositories and one catalog-only row. The union is **66 rows**. The sibling named `plugins-home` is separate from the planning checkout.
- **[source]** Used local `git --no-lazy-fetch -C <repo> log -1 --format=%H` for each checkout. Compared the cited files' Git blob hashes with their trees at the recorded commits. No cited local file was missing. Heads moved during the survey. Each row freezes its own snapshot. It makes no assertion about a common release or latest head.
- **[paper H]** The 22 distinct plan links in [apps/README.md](../../apps/README.md) match C in both directions. Only AniCraft and DeckCraft among the 21 matching local repositories have a head equal to a listed plan revision here. This comparison uses the sibling heads. The [plugin workspace baselines](../../../redesign/BASELINES.md) are separate. Preserve the original pins. [Scope](../../../redesign/coverage.md) leaves adoption with community owners.
- **[public L1–L3]** LoopCraft lacks a sibling checkout. The public README, manifest and project module opened at the exact study revision. The pattern map uses channel IDs. A channel can change position without changing its ID. This narrows the uncertainty in [provenance](../../apps/provenance.md). It establishes neither a local lock graph nor a working audio path.
- **[paper P]** Parsed [products/README.md](../../products/README.md) and grouped the supplied `target/research/selected-products.tsv` by study. All 24 keys have 100 rows each. SoundCraft takes Logic Pro and Pro Tools. SolidCraft takes SOLIDWORKS and Fusion. StencilCraft already combines applications. Craft Anything takes editor references. One study can span several source applications.
- **[paper]** H, P and other local design references below use `plugin-system/plugins-home@9142d80`. [System status](../../README.md) records no API 4 delivery gate passed. No build, app or third-party tool was run for this census.

### How to read the TSV

**[source]** `id`, `name`, `kind` and `repo` on catalog rows come from C. Elsewhere the ID is the checkout folder, the name is descriptive and `unlisted` means C supplied no kind. Paths are relative to `work/main/<checkout>`. L1–L3 supply the three LoopCraft paths. A dash means absent. `revision_read` is independent of `plan_revision`.

**[paper]** `in_22=yes` identifies a planned identity once. `mirror` refers to the matching plan through `host_id`. It adds no plan. `plan_revision` reproduces the revision prefixes in H, including both observations where present. `evidence_tag` covers the model or purpose. In source rows, anchors indicate model symbols or manifest entries. Feature descriptions also use that row's README. In paper rows, the README or another named document is the evidence. Public rows use opened pages. Classification and grouping are judgments.

**[hypothesis]** Count a host when people intentionally revise a creative or working document and an extension could operate on those edits. A draft, project folder or song qualifies. A job request, application preference, operator setting or release listing alone does not. Classify the product surface, even if part of the repository runs a service. Count a reusable implementation as a library and operational infrastructure or fixtures as utilities. External consumer denotes an adjacent client or service that could exchange results. It implies no installed integration.

| [hypothesis] Class | Rows | How to interpret them |
|---|---:|---|
| AUTHORING HOST | 35 | 22 catalog identities, 11 editor forks, two ArtCraft surfaces. Group by distinct `host_id` for 23 including the candidate. |
| UTILITY | 17 | Includes launcher, automation, CI, corpora, publishing infrastructure and the merge placeholder. |
| LIBRARY | 12 | Includes fonts, translation data, shared UI, kit, converters and platform dependencies. |
| EXTERNAL CONSUMER | 2 | ArtCraft-X and TokenCraft. See the boundary cases below. |

**[source]** Two models moved behind shared crates. SoundCraft's `crates/model/src/lib.rs` re-exports the format crate. Its Cargo manifest names `craft-libs@33da5638d0064983fb747f023e9b7e7e5aec3ada`, where `crates/scraft-format/src/session.rs` defines `Session::tracks`. StencilCraft's `crates/doc/src/lib.rs` re-exports the document from `craft-libs@351401b89f3a58c33535abc50f73f15c8c8181d6`. Its `crates/stencilcraft-document/src/lib.rs` defines `Document::kerf` and `layers`. Both pinned blobs were available offline. The separate craft-libs row records the sibling head.

## Beyond the launcher

**[source]** In this report a bracketed checkout name cites that TSV row's exact commit, files and anchors. In tables the host name selects the same evidence by ID. The recommendations in each row use that local evidence, with public references added where useful.

### ArtCraft desktop and browser

- **[source artcraft]** In `frontend/apps/artcraft/app/src/pages/MainApp.tsx` the tabs mount the drawing, scene and video editors. The drawing store has transformable line nodes. The scene store holds object identity and camera state. `PageScene/useTauriPageSceneAdapter.tsx` implements `saveScene`. `PageVideoEditor/index.tsx` constructs a project containing scenes. These observations apply to the desktop webview. The separate `artcraft-native/src/pages` modules show generation surfaces. Native scene parity remains unverified.
- **[source artcraft-services]** Browser routes include image editing, 3D scenes and video projects. `pages/pagescene/web-adapter.tsx` uses `saveSceneViaApi` with project create/update operations. The HTTP service and generation workers have no separate authoring identity in this count.
- **[source artcraft, artcraft-services]** Both trees have blob `17d0840deab7726e690eb190c1f3bed60334c876` at `frontend/libs/components/pagescene/src/lib/PageSceneStore.ts`. Shared state definitions support one comparison. They cannot establish save compatibility.
- **[hypothesis]** Add one candidate with independent desktop and browser checks. Defer host admission until a local edit can be reviewed and undone independently of an account action. Blender add-ons are the nearest extension comparison for reference images, cameras and scene objects. iClone provides a commercial timeline control. Firefly Boards provides a reference-collection control. [B1–B4]
- **[hypothesis]** Start with two named Blender tools. Use the fSpy importer for a camera and optional background, then FaceBuilder for image-to-mesh alignment. Compare one host-native keyframe edit and one host-native reference collection separately. Reuse FilmCraft for timeline cases. Four workflows suffice to ask whether a stale camera proposal can be rejected after an object changes and whether acceptance leaves remote save and generation untouched. Expand only if further tasks require independent author operations. [artcraft, artcraft-services, B1–B4]

### Boundary cases

| Candidate | Evidence | [hypothesis] Disposition and study size |
|---|---|---|
| ArtCraft-X | [source artcraftx] The tab switch offers generation and settings. The prompt editor supports mentions and undo. `CharactersModal.handleSave` calls `EditCharacter` for name and description. The persistence hook records selection and options. | Defer. Treat it as a consumer for now. A reusable character record is the strongest objection. Test one offline mention substitution and one proposed description edit alongside ArtCraft. Compare Canva's AI apps and Firefly Boards for reference selection. No 100-case study unless a separately revisable creative project emerges. [B4, C1] |
| TokenCraft | [paper tokencraft] README describes a provider gateway, operator routes, pricing and compute plugins. Read only README and license heading. | Reject as an editing host. Provider configuration belongs to a service. Zero authoring cases. |
| AutoCraft | [paper autocraft] Its queue tracks repository work, maintenance decisions and reviews. | Reject. A maintenance task and its code changes do not supply an in-app creative document. Zero cases. |
| CraftHub | [source crafthub] Root tree contains only README and two instruction files. README describes a merge placeholder. | Reject at this commit. Reconsider only if a real editor appears. Zero cases. |
| Launcher, kit and theme UI | [paper craft-launcher] Installs and opens apps. [source craft-extensions, craft-libs] Shared store, manifests and embedded theme panels. | Reject as extra authoring hosts. Test management and themes in their owning apps. No independent study. |
| Wiki and conversion tools | [paper craft-wiki, indd-utils] Authors use an external CMS or GitHub. The converter consumes documents via a crate or CLI. | Reject. Test content exchange under the actual notebook or publishing editor. Zero additional hosts. |

## Fit of all 22 plans

**[paper P]** The second column gives the current source and one or two selected IDs. **[source]** The third uses the corresponding TSV files at the recorded SHA, except for LoopCraft [public L1–L3]. **[hypothesis]** The last column names the best comparison and any useful secondary check. Additional comparisons are targeted tests outside the 2,400. A product appearing twice can test portability.

| Host | Study and example | Editing evidence | Recommendation |
|---|---|---|---|
| EffectCraft | After Effects · AE004 | Layer properties, expressions, keyed compositions and render queue | Keep. Contrast the same Sapphire operation in Nuke for how an effect receives its inputs. [V1] |
| FilmCraft | Premiere Pro · PR033 | Bin items become occurrences on tracks. Trim, grading and audio workspaces act on a sequence. | Keep. Add Resolve/OFX for grade placement, retiming and temporal denoise. Compare Sapphire and Neat Video across hosts. [V1–V2] |
| AniCraft | Animate/Flash · AC144 | Symbols have timelines. Keyframes and shape tweens drive the stage. | Keep Animate first. Separate historical Flash scripts from current tools. Verify editable exposures before sampling more animation products. |
| PhotoCraft | Photoshop · PC103 | Layered PSD editing, masks, adjustments and type | Keep. Compare Affinity Photo 2 filter eligibility and GIMP's last-dialog behavior as native controls. [I1–I2] |
| LightCraft | Lightroom Classic · LC101 | Catalog operations, raw development and local masks | Keep Classic. Compare Capture One's Helicon Focus round trip and JPEGmini export on the same selection. [I3] |
| VectorCraft | Illustrator · VC035 | Artboards, paths, live appearances and clipping | Keep. Reuse the same GuideGuide case in PhotoCraft to test units. Use cutting tools from StencilCraft only when the path becomes a production contour. [T] |
| FigCraft | Figma · FG104 | Frames, component instances, variants, auto layout and prototypes | Keep. Sample Canva placement only for authored assets. It would leave component identity and collaborative edits untested. [C1] |
| MaterialCraft | Substance 3D Designer · MC106 | Editable nested graph vocabulary, connections and exposed parameters | Keep. Separate graph rewrites from packaged transforms. Try a Blender material handoff only if it adds a port or color interpretation problem. [G] |
| TextureCraft | Substance 3D Painter · TC102 | Mesh textures, UVs, masks, layer stacks and map export | Keep. Use a Blender mesh and texture handoff to test changed UVs after preview. One Blender add-on can inform two hosts. [B2] |
| SoundCraft | Logic Pro · SC060 and Pro Tools · PT136 | Separate Edit and Mix windows, playlists, memory locations, AudioSuite processing, MIDI and score | Lead with Pro Tools for editing and bounce. Retain Logic for instruments and automation. Add REAPER SWS for compound actions, then Max for Live only for authored devices. [A, D1–D2] |
| LoopCraft | FL Studio · LP073 | Channel rack, pattern notes, step sequence, playlist and mixer | Keep FL Studio. Test a pattern shared across playlist occurrences before adding another synth. Live devices can supply secondary note transformations. [L4, D2] |
| DesignCraft | InDesign · DC116 | Threaded stories, spreads, parent pages and paragraph composition | Keep. Compare an index update across reflow with the selected WordCraft checker. Use Acrobat preflight at PDF output. [I4] |
| WordCraft | Word · WC003 | DOCX stories, tables, tracked edits and mail merge | Keep. Add Google Docs Doc Tools for a selection crossing style runs. Keep merge delivery outside the text edit. [O1] |
| DeckCraft | PowerPoint · DK101 | Slide masters, inherited placeholders, paragraph builds and presenter view | Keep. Compare Canva content placement on a layout override. Preserve PowerPoint as the test of timed playback and notes privacy. [C1] |
| PdfCraft | Acrobat · PD143 | PDF pages, annotations and distinct redaction marks and reports | Keep. Use PitStop Pro for object preflight. Distinguish a proposed correction from destructive publication. [I4] |
| GridCraft | Excel · GC027 | Workbook names, sheets, typed cells and dependency recalculation with spills | Keep. Add Google Sheets Power Tools for duplicate removal and range merges across formula dependencies. [O2] |
| MailCraft | Outlook · MA101 | Mailbox drafts, quoted replies, attachments, tasks and appointments | Keep Outlook for scope. Prefer a compose-only pilot over a remote task integration. Check Thunderbird Quicktext as a lead only. [Q1, E] |
| NoteCraft | OneNote and macros · NC128 | Notebook hierarchy over ordinary files with HTML or Markdown pages and checked writes | Keep OneNote for navigation. Add Obsidian as the stronger comparison for file-backed queries across pages. Limit Dataview comparisons to authorized Markdown data. [N1–N2] |
| Craft Anything | VS Code · CA009 | Projects retain request history, captures, generated files and checks. The workbench displays evidence. | Weak proxy for the core workflow. Keep VS Code for project files. Use CA082 and Storybook accessibility reports for saved check results. Never infer permission to execute a test. [W, S1] |
| CADCraft | AutoCAD · CC156 | Command prompts, snaps, DXF blocks, model space and paper layouts | Keep. Separate command scripts from binary tools. A suspended pick on an inserted block is a stronger discriminator than another format importer. |
| SolidCraft | SOLIDWORKS · SO106 and Fusion · SO027 | Constrained sketches, parametric history, sheet metal, assemblies and drawings | Keep both. Use SOLIDWORKS for assembly and bill of materials, Fusion for component lineage. The `solid.cam` generator makes a mechanical cam. It cannot substantiate a machining toolpath claim. [F] |
| StencilCraft | Mixed cutting and prepress · ST001, ST161 | Editable shapes, kerf, tiling, cut preview and file export | Retain a workflow study. Lead with design-host cutter extensions. Keep PDF/ink checks downstream and native cutter functions as controls. [T] |

## Evidence that changes priorities

- **[paper P]** Counted 1,424 `plugin`, 338 `script`, 245 `integration`, 122 `suite`, 48 `panel`, 123 `graph` and 100 `reference` rows. Access labels are 908 `opened`, 202 `excerpt` and 1,290 `prior`. These are inherited labels. They do not describe W01 page visits. A kind does not identify a publisher or imply present availability.
- **[paper P, A, T]** Mocha Pro AE004 and PR033 test two hosts. One suite such as Sapphire does not gain a product per included effect. Avid-supplied PT009 and the built-in LP013 script processor are outside the selected set. So are native cutter commands ST086–100. A preset alone supplies data. It earns no executable case.
- **[paper P, E]** NoteCraft has 86 script rows. All 86 cite `getonetastic.com` after removing `www.`. Onetastic NC001 is a suite. TOC in Current Notebook NC128 is a script. Their installation and review boundaries differ. [public N1] Macroland describes its listings as macros.
- **[paper P, G]** MaterialCraft has 73 graph cases and 27 other cases. TextureCraft has 50 of each. Compare MN101 with MC106 and TG101 with TC102. A reusable transform, an editor command, and a preset expose different author needs. A compiled graph listing alone leaves source editability unknown.
- **[paper P, W]** Craft Anything's 100 references are all VS Code products. Its [plan](../../apps/craft-anything.md) describes read-only code in the earlier study. H gives it no graded rows in the separate 332-row review. [source craft-anything] README describes asking for revisions in a chosen project directory. That is the basis for retaining it as a project authoring host.
- **[hypothesis]** Keep a separate field for publisher relationship, distribution unit, authoring mechanism and required external action. Count the same tool under two hosts for portability. Deduplicate it for product breadth. Record first-party features, bundled devices, macros, presets and graphs separately. Stop a secondary study once the remaining cases repeat an already tested operation and failure mode. [P, T, E, G]

## Weakest evidence and the next question

**[hypothesis]** The priority is uncertainty about what an author can do. Each row asks for one decision-changing result. The counts below come from P or the separately graded cases in H. No counts are combined across those sets.

| Host | Evidence gap | Single next question |
|---|---|---|
| Craft Anything | [paper W, H] Only references and no earlier graded product | Can an extension identify a failed saved check and propose one revision-bound correction without invoking the builder? |
| LoopCraft | [public L1–L3, paper H] Project model visible, processing parity unverified | Does a slide note retain its target and timing in both playback and bounce after channel reordering and pattern reuse? |
| NoteCraft | [paper E, P] 86 scripts from one macro ecosystem | Can a multi-page index survive one externally changed page without overwriting that version or revealing a locked neighbor? |
| StencilCraft | [paper T, P] 60 excerpt rows across multiple source hosts | Which named extension produces a verifiable contour and marks file without requiring device control? |
| MailCraft | [paper H] Five of six earlier workflows blocked | Can one draft template remain useful when recipients, attachment hydration, synchronization and sending are withheld? |
| DeckCraft | [paper H, P] Five of nine earlier rows blocked and 97 inherited selections | Can an interactive slide retain the same visible build state through presenter replay and exported playback without exposing notes? |
| MaterialCraft | [paper P, G] 73 graph cases can obscure authoring limits | Which surveyed graph requires changing the caller's ports rather than evaluating existing inputs? |
| TextureCraft | [paper P, G] 50 graphs and 24 excerpt rows, potentially overlapping | Can a multi-map output be discarded as a unit after the mesh UVs change during a bake? |
| AniCraft | [paper P] 55 scripts and 39 excerpt rows, potentially overlapping | Which distributed timeline tool leaves independently editable symbol exposures after its removal? |
| VectorCraft | [paper P] 30 excerpt rows and 70 inherited rows | Which vendor documents live path output that remains editable after a change to the source path? |
| SolidCraft | [source solidcraft, paper F] Ambiguous CAM vocabulary | Which Fusion manufacturing example has a corresponding editable SolidCraft operation beyond mechanical geometry or file export? |

## Source key

**[paper]** Local shorthand supplements the TSV.

- H — [Host plans and earlier grades](../../apps/README.md). P — [Selected studies](../../products/README.md) and the supplied export above.
- A — [Audio exclusions](../../products/audio.md). T — [Production source mix](../../products/production.md).
- E — [Outlook and OneNote](../../products/communication.md). W — [Workbench references](../../products/workbench.md).
- G — [Surface tools](../../products/surface.md), [nodes](../../products/nodes.md) and [generators](../../products/generators.md).
- F — [SOLIDWORKS and AutoCAD](../../products/geometry.md) and [Fusion](../../products/fusion.md).

**[public]** Opened on 2026-12-13. The table records the claim used. A product page supplies advertised behavior only. Redirected summaries are marked. The public source check was confined to the Craft host. External comparisons use product and help pages.

| Key | Opened page | Evidence used |
|---|---|---|
| L1 | [LoopCraft README at ecb7062](https://github.com/storytold/loopcraft/blob/ecb7062f08eaf81a3342d738ec7a806f8eb5dfba/README.md) | Rack, piano roll, playlist, mixer, saved projects and hosted instruments |
| L2 | [LoopCraft Cargo manifest](https://github.com/storytold/loopcraft/blob/ecb7062f08eaf81a3342d738ec7a806f8eb5dfba/Cargo.toml) | Workspace path for loopcraft-project |
| L3 | [LoopCraft project model](https://github.com/storytold/loopcraft/blob/ecb7062f08eaf81a3342d738ec7a806f8eb5dfba/crates/project/src/lib.rs) | Project channels and patterns, stable channel identity, `Pattern::notes` and `Note::slide` |
| L4 | [FL Studio channel rack](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/channelrack.htm) | Native pattern, channel and mixer relationship |
| B1 | [fSpy](https://fspy.io/) | Importer add-on sets Blender camera and optional background |
| B2 | [KeenTools FaceBuilder for Blender](https://keentools.io/products/facebuilder-for-blender) | Photo reference points, mesh alignment and texture transfer |
| B3 | [iClone animation](https://www.reallusion.com/iclone/3d-animation.html) | Native clips and keys for actors, props and cameras |
| B4 | [Adobe Firefly Boards](https://www.adobe.com/products/firefly/features/boards.html) | Native shared canvas for references and creative ideas |
| C1 | [Canva Apps Marketplace](https://www.canva.com/apps/) | Directory including AI generation. No individual distribution established by this link |
| V1 | [Boris FX Sapphire](https://www.borisfx.com/products/sapphire/) | Redirected summary. Suite names After Effects, Premiere, Nuke and Resolve OFX |
| V2 | [Neat Video editions](https://www.neatvideo.com/purchase) | Resolve and OFX host options. Edition listing supplies no processing parity claim |
| D1 | [SWS / S&M](https://www.sws-extension.org/) | Redirected summary. REAPER extension with compound cycle actions |
| D2 | [Max for Live](https://www.ableton.com/en/live/max-for-live/) | First-party environment with both included and community devices |
| I1 | [Affinity Photo 2 help](https://affinity.help/photo2/en-US.lproj/pages/Filters/plugins.html) | Eligible Photoshop-compatible filters and host setup |
| I2 | [GIMP user manual](https://docs.gimp.org/3.0/en/gimp-filter-reshow.html) | Native repeat versus reopening a dialog. Manual only |
| I3 | [Capture One plug-ins](https://www.captureone.com/en/partnerships/plug-ins) | Helicon Focus and JPEGmini |
| I4 | [Enfocus PitStop Pro](https://www.enfocus.com/en/pitstop-pro) | Acrobat preflight and PDF editing |
| O1 | [Doc Tools](https://workspace.google.com/marketplace/app/doc_tools/871708524981) | Google Docs case changes, styling and merges |
| O2 | [Power Tools](https://workspace.google.com/marketplace/app/power_tools/1058867473888) | Google Sheets duplicate removal, comparison and merges |
| N1 | [Onetastic Macroland](https://www.getonetastic.com/macroland/all) | Named macro catalog |
| N2 | [Obsidian Dataview](https://obsidian.md/plugins?id=dataview) | Redirected summary. Community plugin queries metadata in Markdown files |
| S1 | [Storybook Accessibility](https://storybook.js.org/addons/@storybook/addon-a11y) | Redirected summary. Storybook add-on tests stories for accessibility. Use as a workflow control |

**[excerpt Q1]** 2026-12-13 · [Thunderbird Quicktext](https://services.addons.thunderbird.net/En-us/thunderbird/addon/quicktext/). Search excerpt only. Direct open failed. It describes inserting templates into mail. Verify release, client edition and actual field access before counting it.
