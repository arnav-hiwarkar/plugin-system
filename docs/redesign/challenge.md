# Independent architecture challenge

Written 2026-12-12 for the initial twelve hosts. The [suite audit](coverage.md) expands that scope. [ADR 0002](../decisions/0002-portable-plugin-kit.md) resolves the alternatives. One researcher, no child agents, no git changes, no cargo runs. This is a challenge to the
design, not a decision record: every position below is a proposal with a way to prove it wrong.

Evidence marks used throughout:

- **[V]** checked by me in this session (file read, grep, `git` query). Paths are relative to
  `~/Projects/artCraft/work/plugin-system/`.
- **[D]** taken from an earlier Craft document and not re-checked.
- **[W]** public web page, linked. End-user help, vendor product pages, open standards and public engineering
  blogs only. No proprietary SDK, no GPL source, no installs.
- **[I]** my inference or proposal.

## 0. Key findings

1. **There are two designs, and the fork's documents never mention the other one.** Upstream
   `craft-extensions` `main` carries a reviewed 747-line architecture dated 2026-11-10
   (`plugins-craft-extensions/docs/ARCHITECTURE.md`, 18 topics, six maintainer conflicts answered). A grep of
   `plugins-home` for it, its topic proposals or its threat model returns nothing [V]. The two designs disagree on
   the engine, the operation path, permissions, native code and rollout (§2.3). Reconciling them is worth more
   than any single technical spike, because every later contract inherits the answer.
2. **The workspace is already "from scratch".** Every repo's `plugin-system` branch now sits on upstream `main`
   (kit `7c9c70b`: two crates, about 2,500 non-test lines). The 11-crate, 45,646-line fork kit is preserved as
   `origin/plugins` [V]. Nothing has to be deleted; the question is what to carry over.
3. **The brief's "Wasmtime first" cannot serve the web, and every app has a web build.** Wasmtime does not run
   inside a browser. Three upstream apps (EffectCraft, PhotoCraft, AniCraft) already run **import-free** wasm
   modules on wasmi 2 [V]. The engine should be chosen per timing tier from measurements (§5.4), with the
   contract kept engine-neutral.
4. **A transform with zero host calls during render is the cheapest route to web, native, helper-process and
   audio-thread parity.** Upstream's three shipped ABIs already work that way (EffectCraft ABI 2 passes the
   neighbouring frames up front) [V]. The fork kit instead served host calls re-entrantly through a thread-local
   closure, which a page thread cannot do [D]. Proposal: declare needs in a pre-pass, then run a pure function.
5. **Prior work classified plugins by domain only. Three more axes decide the contract:** authority style,
   timing tier and what the document keeps (§4.1). Most "missing classes" fall out of the last two.
6. **Missing classes, by how much they matter:** plugin-owned document content with a saved fallback (fields,
   widgets, generated objects); annotation providers (spelling, grammar, preflight, lint, accessibility);
   propose-only edits that need no document-write grant; analysis jobs over media; real-time taps (scopes,
   meters); device and control-surface bridges; companion-app bridges over loopback; stateful simulation; and
   code-free data packs as a first-class, first-shipped class (§4.2).
7. **WordCraft already contains the seams.** 688 command rows behind one `CommandSpec`, MCP, CLI, a keyed
   control channel, a web build, a "Citations ▸ Provider" menu with one entry, preserved `ADDIN` fields,
   downloaded language packs, and recorded macros [V]. It also holds the hardest counter-example to "no
   loopback, no network": its built-in Zotero support talks to `127.0.0.1:23116`, and its own docs say the web
   build cannot [V].
8. **"One binary, many apps" is true only for transforms and data.** Upstream says so outright: session
   contributions are always per app [V]. The shared-kit premise should be judged on shared mechanics plus a few
   domain contracts, not on how many session plugins port.
9. **Real-time is three different contracts,** not one: the audio block (no allocation, no host calls, about
   3 ms on the web), the frame or keystroke deadline (pass through on a miss), and the deterministic replay
   (fuel only). Offline is two: batch rendering and no connection (§5.3, §5.7).
10. **Last time the failure was proof, not design:** 39 of 39 units "landed", 0 of 21 in-app proofs [V from
    `.projectash/notes.md`]. Every app has a command spine and a control channel, so one proof harness can
    serve all twelve apps. Proof gates in §6 are written as runnable relations with a kill condition each.

## 1. Method and limits

Read in full: `plugins-home/RULES.md`, `STATUS.md`, `docs/NEXT-WORK.md`, `docs/reference/designs/D-SUITE.md`,
`HISTORY.md`, `LESSONS.md`, `docs/run-1129/designs/PROOF-APP.md`, `docs/reference/studies/runtime.md`,
`.projectash/notes.md`, and upstream `ARCHITECTURE.md` §1-9 and §15-25 plus `DESIGN-DECISIONS.md`.
Surveyed by grep: WordCraft (`wordcraft/`, `286aa144`), the eleven app forks at their `plugin-system` heads, and
the legacy kit through `git ls-tree origin/plugins`.

Not done, so not claimed: no build, test or benchmark ran; the run-1129 retrospective artifact was read only
through `LESSONS.md` and the notes; upstream `TOPIC-PROPOSALS.md`, `THREAT-MODEL.md` and
`ARCHITECTURE-GAP-ANALYSIS.md` were not read; the per-app counts in §2.2 come from path listings, not from
reading each host; D-SUITE's line references into app code were not re-checked against today's heads.
Other lanes' files in this folder were not read, apart from `brief.md`, to keep this view independent.

## 2. Ground truth today

### 2.1 Repositories [V]

| Thing | State |
|---|---|
| Kit, branch `plugin-system` | `7c9c70b`, equal to upstream `main`. Crates `ext-core` (1,429 lines) and `ext-store` (1,083), excluding `tests/` folders. README: "provisional and early. No app or launcher ships it yet" |
| Kit, `origin/plugins` (legacy fork) | 11 crates, 45,646 lines excluding `tests/` folders: host 15,045, SDK 12,292, ui 3,650, ext-store 3,359, cli 2,898, ext-manager 2,200, ext-core 1,679, wgpu 1,603, adapter 1,106, helper 916, ext-market 898 |
| EffectCraft, `plugin-system` | `c365cc90a` (2026-12-11), contains `origin/main`. `crates/plugin` is upstream's 997-line wasmi loader, not the fork adapter |
| Apps depending on `craft-ext-*` | None of the twelve. Each "kit dependency" hit in a root `Cargo.toml` is the app's own plugin crate |
| Proven in a windowed app | Nothing, for any design |

### 2.2 The twelve apps at upstream heads [V unless marked]

| App | Own plugin code today | Engine | Web target | Automation surface |
|---|---|---|---|---|
| EffectCraft | `crates/plugin` (997 lines): effect ABI 1 and 2, **no imports**, pixels and params in one buffer, ABI 2 adds previous and next frames; `crates/script` | wasmi 2 | `apps/effectcraft-web` | CLI |
| PhotoCraft | `crates/plugins`: filter ABI, "**no host imports**: no WASI, file system, network, clock or randomness" (`src/lib.rs:6`) | wasmi 2.0.0 | `apps/photocraft-web`, `-web-boot` | CLI |
| FigCraft | `crates/plugin` | wasmi 2 | `apps/figcraft-web` | CLI, `crates/mcp` |
| VectorCraft | `crates/plugins`, `crates/js`, `crates/scriptcheck` | wasmi 2.0.0 | `apps/vectorcraft-web` | CLI, `crates/mcp` |
| AniCraft | `crates/plugins`, described as "AniCraft L0: sandboxed WebAssembly plug-ins" | wasmi 2.0.0 | built from root crates [D] | - |
| SoundCraft | `crates/clap-host`, `vst3-host`, `au-host` (in process [D]) | native | `apps/soundcraft-web` | CLI |
| FilmCraft, DesignCraft, LightCraft, MaterialCraft, TextureCraft | none | - | `apps/<app>-web` each | CLI; MCP crate in Design and Light |
| WordCraft | none | - | `apps/wordcraft-web` | CLI, `crates/mcp`, `crates/control-key` |

Two facts in this table change the design space. First, the plugin systems that ship today are import-free
transforms on an interpreter; the fork kit's host-call-rich, JIT-based model has never shipped. Second,
AniCraft already uses upstream's level word "L0", so upstream vocabulary is leaking into app code.

### 2.3 Upstream's reviewed design against the fork's rules

| Topic | Upstream `ARCHITECTURE.md` (2026-11-10) [V] | Fork (`RULES.md`, D-SUITE, legacy kit) [V, D] | Why it matters |
|---|---|---|---|
| Engine | wasmi 2 for all apps; one profile apps cannot loosen; host engine-neutral; a JIT only if a 4K reference effect is "several times slower than its built-in equivalent" (§9, §19) | Wasmtime in process; wasmi only as a later web backend; brief says "Wasmtime first" | Decides web parity, determinism and speed |
| Contract shape | Interaction styles Transform, Session, Data × layers common mechanics, shared domain, app contracts; "small core plus negotiated optional extensions" (§4, §6) | One flat wire, then `Call::{Core, Raster, …}` profiles, each all-or-nothing (D-SUITE §2.2, R2) | Granularity of capability negotiation |
| Document access | No shared document model. One `execute(invocation, op, args)` path; plugins call the app's own CLI/MCP operations; contracts generated from the app registry (§7) | DOC-CORE: a schema-driven node and property protocol with eight hand-written families (D-SUITE §2.4) | The largest design divergence |
| Permissions | Families Document, Files, Network, Clipboard (Account later); "picking is permission"; grants per package per app with a generation (§8) | Kit permission strings; no network at all (RULES 16) | Consent wording, revocation, later network |
| Native code | Out of process, labelled "Native: full access to your computer"; OS confinement optional later (§9) | Sandboxed helper (Landlock and seccomp on Linux, `sandbox-exec` on macOS, nothing on Windows) | Whether isolation is promised or labelled |
| Foreign formats | SoundCraft VST3, CLAP, AU and CADCraft AutoLISP kept as native full-access plugins (§9) | "foreign" backend inside the helper (D-SUITE §2.9) | Agree in substance |
| Audio | "Craft's own real-time audio contract waits for SoundCraft evidence" (§9) | `audio-rt` profile sketched (D-SUITE §2.10) | Both unproven |
| GPU | "Plugins call host GPU operations; plugin shaders come later" (§9) | Plugin WGSL passes, host kernels, fusion, a wgpu crate | Fork is far ahead and unproven |
| UI | Host draws everything; declarative tree plus a custom canvas; no webviews (§15) | Same idea (`plugin-ui`, 3,650 lines) | Agree |
| Saved state | Contribution id, exact version, parameters, versioned state; placeholder keeps data byte for byte; final export refuses; plugin object types store a fallback preview (§16) | `SavedRefs` placeholder (D-SUITE K8); no fallback preview | Upstream covers the owned-object class |
| Data packs | First level, "every app, early" (L0, §21) | Presets and themes inside core; not a class | Order of delivery |
| Rollout | L0 everywhere, then EffectCraft, FigCraft, PhotoCraft; FilmCraft "next" after | EffectCraft, then FilmCraft (owner's pick) | Which second app proves sharing |
| Where code lives | All shared crates in `craft-extensions` (§5) | Same repo, fork under `arnav-hiwarkar`, never pushed upstream (RULES 5) | Whether the result can ever merge |

[I] The fork's 2026-12-03 scope cut (local files, no catalogue, capabilities, small core) lands close to
upstream's P1-P5 plus L0 and L1. The cheapest coherent plan may be "upstream's architecture, cut to the local
core, with the fork's hard-won parts kept as evidence": the conformance idea, the placeholder with digest, the
default-deny command census, the guarded writer, and the list of holes in `STATUS.md`.

## 3. Old assumptions, inspected

| # | Assumption (source) | Evidence | Reading | What would settle it |
|---|---|---|---|---|
| A1 | "A second app's adapter should be about 2,000 lines" (RULES 3) | Never tested. EffectCraft's adapter was 4,357 lines plus about 4k of glue; FilmCraft was estimated at 2.5-3k plus 1.1k of host changes [D] | Unproven, probably optimistic for session plugins, plausible for transform-only | Build the transform-only adapter for a second app and count |
| A2 | A profile is all-or-nothing (D-SUITE R2) | FilmCraft immediately forced `motion` to split into "time reads" and "scene" (K13) [D]. CLAP delivers "most features" as extensions each side queries by id [W: [CLAP README](https://github.com/free-audio/clap)]. OpenFX fixes a small set of contexts (generator, filter, transition, paint, retimer, general) and negotiates the rest [W: [OpenFX contexts](https://openfx.readthedocs.io/en/main/Reference/ofxImageEffectContexts.html)] | All-or-nothing at profile size is the wrong grain. A small required core plus named optional facets, each facet all-or-nothing, matches both standards and upstream §6 | Count how many facets the first three apps answer differently; if under five, coarse profiles were fine |
| A3 | One universal document protocol (DOC-CORE) | No app ever answered it. All twelve apps already expose string-id commands to CLI or MCP [V]. Upstream chose the app's own operations instead | A second document model that every app must keep in step with its real one. High cost, no proof | §7 alternative 2: write three document plugins against commands only and list what could not be expressed |
| A4 | Host calls are synchronous and re-entrant during render (legacy kit) | D-SUITE F6: a page thread cannot serve them [D]. Three upstream ABIs need none [V] | Remove the need instead of making it resumable | Census of the 17 legacy plugins: how many reads cannot be declared from parameters and time alone |
| A5 | JSON wire plus a C ABI, hand-versioned ("API 3") | Three breaks in seven weeks [V from `HISTORY.md`]. Upstream generates guest crates from a checked-in inventory with breaking-change CI (§6) | Versioning needs a machine check from day one | A schema snapshot test that fails on any wire change |
| A6 | Wasmtime in process is the runtime | No browser support by construction; epochs are "non-deterministic", fuel is "completely deterministic" but slower [W: [Wasmtime, interrupting execution](https://docs.wasmtime.dev/examples-interrupting-wasm.html)] | Right for bulk desktop speed, wrong as the only engine | §5.4 measurements |
| A7 | Native plugins can be sandboxed on every OS | Windows has nothing [D]. The macOS tool's own manual page says "The sandbox-exec command is DEPRECATED" [W: [sandbox-exec(1)](https://leancrew.com/all-this/man/man1/sandbox-exec.html)] | Promise crash containment, label the rest honestly | Per-OS feasibility note before any confinement claim |
| A8 | No plugin network, ever for now (RULES 16) | Fine for the local core. But it also bans loopback, and WordCraft's own citation feature is a loopback client [V] | Keep the ban; design the grant record so a family can be added without a break | §5.6 |
| A9 | "Never lose a capability; full capability, no deferrals" (goals, owner 2026-11-18) | Produced 45k lines and no proof. Superseded in spirit by the 2026-12-03 cut | Capability growth must be gated by proof | §6 gate rule |
| A10 | Conformance in a fake app proves an adapter | The 7-case suite passed while 0 of 21 in-app proofs existed [V from notes] | Necessary, not sufficient | Proofs run against the real binary through its control channel |
| A11 | Consent is one sheet at install | Blender's extension manifest lists five resource kinds, each with a one-sentence reason [W: [Blender, creating extensions](https://docs.blender.org/manual/en/dev/advanced/extensions/getting_started.html)]. Upstream adds "picking is permission" | Fewer prompts through capability by construction | Count prompts a first-time user sees for the first ten plugins |
| A12 | Replayed code must run on one interpreter everywhere (D-SUITE K5) | Marked a guess by its author. Wasmtime fuel is deterministic too, but counted differently from wasmi | Sound goal; the mechanism is open | Same ease module stopped at the same step on native and web |
| A13 | EffectCraft first, FilmCraft second | FilmCraft has nothing to purge and no web plugins, so it tests neither replacement nor web. PhotoCraft tests both | FilmCraft proves "one binary, two hosts"; PhotoCraft proves more per unit of work | Owner's call; listed only so the trade is visible |
| A14 | Plugins are code | Krita shares brushes, gradients and patterns as a resource bundle [W: [Krita resource management](https://docs.krita.org/reference_manual/resource_management.html)]; Resolve users add looks by dropping LUT and DCTL files into a folder [W: [aescripts DCTL FAQ](https://aescripts.com/knowledgebase/index/view/faq/davinci-resolve-dctl-faq)]; WordCraft already installs language packs [V] | The largest, safest class has no code and was never a class in the fork | Ship it first (§6, G1) |

## 4. Classes of plugins

### 4.1 Four axes instead of one list

The brief's family list (action, panel, tool, observer, raster, timeline, audio, vector, text, graph, brush,
scene, codec, data, automation) and D-SUITE's profiles both sort by **domain**. Domain alone does not fix the
contract. Three other axes do, and each plugin class is a point in the product.

| Axis | Values | What it fixes |
|---|---|---|
| **Authority style** | Data (no code) · Transform (typed in, typed out, no host calls) · Proposal (reads a captured scope, returns edits for the host to apply) · Session (calls app operations in a host transaction) · Bridge (native, device or companion app) | Imports, grants, sandbox, whether it can run on the web |
| **Domain** | pixels, time, audio blocks, paths, text ranges, graphs, strokes, scenes, tables, bytes (codecs) | Data layout, units, conformance suite |
| **Timing tier** | Replay · Block (audio) · Frame · Interactive · Job | Engine, budget, failure behaviour, threading |
| **Persistence role** | Nothing saved · Saved reference (effect instance, node) · Owned content (object, field, widget) · Replayed function (ease, frame script) · Baked result | Determinism, placeholder, fallback, migration |

Upstream has the first axis with three values (Transform, Session, Data) [V]. Proposal and Bridge are my
additions, argued in §5.2 and §5.6. Timing and persistence appear in upstream only as scattered rules.

### 4.2 Classes the prior designs miss or under-weight

"Fork" = D-SUITE F2. "Upstream" = `ARCHITECTURE.md`. "List" = the brief's family list.

| # | Class | What users do with it (source) | Apps | Covered today | Contract it needs |
|---|---|---|---|---|---|
| M1 | **Plugin-owned document content with a saved fallback** | Zotero's word-processor plugins "create dynamic bibliographies" that update when the library changes [W: [Zotero](https://www.zotero.org/support/word_processor_integration)]. Figma widgets are "a custom object that lives on the canvas" and run "only on the specific client that initiated this interaction", others see the result through normal file sync [W: [How widgets run](https://developers.figma.com/docs/widgets/how-widgets-run)] | WordCraft (fields, equations, charts), FigCraft (widgets), DesignCraft (barcodes, data-merge frames), PhotoCraft (generators, smart filters), EffectCraft (layer types), VectorCraft (live objects) | Fork: FigCraft widget only (K6). Upstream: "plugin object types" with fallback preview (§16). List: no family | Host owns identity, selection, undo, save and sync. Plugin supplies state → rendition. The file stores state **and** the last rendition. Without the plugin the object shows the rendition, locked, data kept |
| M2 | **Annotation provider** | Grammar checkers attach to word processors; LibreOffice has had LanguageTool support built in since 7.4, and its older extension "runs on the local machine" [W: [LanguageTool for LibreOffice](https://extensions.libreoffice.org/en/extensions/show/languagetool)] | WordCraft (grammar, style, accessibility), DesignCraft (preflight), FigCraft (lint, contrast), PhotoCraft and LightCraft (gamut, clipping), SoundCraft and FilmCraft (loudness, clipping) | Fork: "linting" under document automation. List: "observer" is the nearest | Snapshot of a scope at a revision → list of `{anchor, severity, message, proposed edit?}`. Runs as a job, never on the input path; results for an old revision are rebased or dropped |
| M3 | **Propose-only edits** | Most "utility" plugins compute a change and apply it once: rename, reorder, data merge, style fixes | all | Upstream lists "edit proposals" under common mechanics but not as a style | Same as M2 without the listing step: the plugin returns a batch of edits against a revision; the host shows, applies as one undo step, or refuses. **No document-write grant** |
| M4 | **Analysis job over media** | Trackers, stabilisers, beat and scene detection, transcription, loudness normalisation | EffectCraft, FilmCraft, SoundCraft, LightCraft, PhotoCraft | Fork: background tasks exist; no media-read contract outside render | Declared media reads at arbitrary times, progress, cancel, result cached by input digest, commit with a revision check. Runs headless |
| M5 | **Real-time tap** | Scopes, histograms, spectrum and loudness meters that follow playback | FilmCraft, EffectCraft, SoundCraft, LightCraft, PhotoCraft | Fork: audio "analyser" role only | Read-only transform on a decimated viewer or bus feed → a small data frame → host-drawn canvas. May drop frames; may never delay the feed |
| M6 | **Device and control-surface bridge** | MIDI2LR is "an application and plugin to remotely control Lightroom with a MIDI controller" [W: [MIDI2LR](https://github.com/rsjaffe/MIDI2LR)] | LightCraft, SoundCraft, FilmCraft, EffectCraft, PhotoCraft | Nobody | Input-only first: device events mapped to command ids by a **data** pack (a keymap for knobs). Code only if mapping is not enough. Native only |
| M7 | **Companion-app bridge over loopback** | Zotero, reference managers, local grammar servers, render farms on the same machine | WordCraft first | Upstream forbids loopback to plugins (§8). Fork forbids all network. WordCraft ships one built in (`crates/zotero`, 2,513 lines, `peer.rs:25` refuses any peer not on this computer) [V] | A named-peer grant: one port, one protocol, peer verified local, off on the web. Or keep such bridges first-party. Either way the design must say which |
| M8 | **Stateful simulation** | Particles, physics, cloth, fluid: frame N needs frame N-1 | EffectCraft, AniCraft, TextureCraft | Fork: D-AE covers parts; not a class | Deterministic step function plus host-owned checkpoints and a bake cache. A random seek replays from the nearest checkpoint |
| M9 | **Code-free data pack** | §3 A14. WordCraft already downloads spelling and hyphenation packs through the font store, behind one consent setting (`crates/engine/src/packs.rs:1-13`) [V] | all twelve | Upstream L0. Fork: not a class. List: "data" | One bounded importer per kind; install runs nothing; works on the web and offline by construction |
| M10 | **Replayed function** | Custom eases, expression functions, frame scripts; custom spreadsheet functions in GridCraft | AniCraft, EffectCraft, GridCraft | Fork: `function` profile. Upstream: "functions" under GridCraft. List: no family | Pure, fuel-only, no clock or randomness imports, canonical NaN. The document replays it, so the stop point must be identical everywhere |
| M11 | **Colour and display transforms** | LUTs and DCTL-style pixel programs [W: [aescripts DCTL FAQ](https://aescripts.com/knowledgebase/index/view/faq/davinci-resolve-dctl-faq)] | FilmCraft, LightCraft, PhotoCraft, EffectCraft | Fork: raster with a working-space descriptor. Upstream: LUT as typed resource | Data for LUT and ICC; a pointwise transform facet for the rest. Pointwise is the easiest thing to make fast on every engine |
| M12 | **Local inference model** | Segmentation, upscaling, denoise, transcription | EffectCraft, PhotoCraft, LightCraft, FilmCraft, SoundCraft | Fork: `infer`. Upstream: "ML models" as data in `craft-ai-core` | A model is a data pack; the host runs it. A plugin asks the host to run a named model on a buffer. No plugin-supplied native inference |
| M13 | **Foreign native formats** | Users' existing VST3, CLAP and AU instruments; Logic validates Audio Units and offers "Reset & Rescan Selection" for failures [W: [Apple support](https://support.apple.com/122179)]; Bitwig lets users choose isolation from "Within Bitwig" to "Individually" [W: [Bitwig user guide](https://www.bitwig.com/userguide/latest/vst_plug-in_handling_and_options)] | SoundCraft; later FilmCraft, EffectCraft (OpenFX) | Both designs, as an exception | Scan out of process; user-visible failed list; isolation level as a user setting; crash never takes the app |
| M14 | **Network and account classes** (excluded) | Publish services, stock libraries, cloud review, licence checks, hosted AI. Microsoft's Excel and Word add-ins for one of its business products "are loaded from multiple Internet locations and only run when the Internet is available" [W: [Microsoft Learn, Office integration troubleshooting](https://learn.microsoft.com/en-us/dynamics365/fin-ops-core/dev-itpro/office-integration/office-integration-troubleshooting)] | all | Upstream: Network family, Account later. Fork: banned | Out of scope now. The only obligation today: grants are records with a family field, so a later family is additive |

Classes checked and found adequately covered by both designs: effects and filters, transitions, importers and
exporters, panels, commands, viewer tools, brushes, vector effects, node-graph nodes, hooks.

### 4.3 Does the taxonomy survive the rest of the suite? [I]

The suite is wider than twelve apps (`projectash repo ls` lists GridCraft, DeckCraft, PDFCraft, CADCraft,
NoteCraft, MailCraft and more) [V]. A quick fit test, not researched further: GridCraft custom functions are
M10; DeckCraft transitions are raster plus time; PDFCraft preflight and redaction checks are M2 and M3;
CADCraft's kept AutoLISP is M13. Nothing needed a fifth axis. That is weak evidence the axes are right, and a
cheap thing for a later lane to try to break.

## 5. Proposed contracts: what is common, what is specialised

All of §5 is [I] unless a mark says otherwise.

### 5.1 Common to every plugin in every app

| Piece | Rule | Carried from |
|---|---|---|
| Package | One `.craftplugin` archive, one id, one version, immutable, named by digest. Installing runs no code | Fork store lessons; upstream §3 |
| Contribution | `<package>/<contribution>`, each with a style, a domain contract and version, a timing tier and a persistence role | New: all four axes declared, checked at load |
| Negotiation | The plugin states required and optional facets; the app states what it answers; a missing required facet refuses at install with a reason | Upstream §6; CLAP [W] |
| Grant record | `{app, package, family, access, scope, generation}`; checked at every host call; never stored in documents | Upstream §8 |
| Failure contract | Trap, timeout, bad output, revoked: named message, document rolled back, preview passes through, final export fails | Upstream §9 table |
| Saved reference | Id, exact version, contract version, parameters, versioned state. A missing plugin becomes a placeholder that writes its data back byte for byte | Upstream §16; fork `SavedRefs` |
| Fallback rendition | Any owned content also saves its last rendition | Upstream §16; M1 |
| Parameters | Typed, with units and ranges; the host evaluates keyframes and draws controls | Both |
| UI | Declarative tree drawn by the host, plus a bounded canvas of draw lists | Both |
| Documents never carry code | A document names plugins; it never installs or runs one on open | Upstream §16; §5.6 |
| Headless parity | Every contribution that is not UI works from the CLI and MCP with the same result and error codes | Craft AGENTS rule 14 [V]; upstream §18 |

### 5.2 Specialised by authority style

| Style | Imports | Grants | Web | Shared across apps |
|---|---|---|---|---|
| Data | none; no code | none | yes | yes, per kind |
| Transform | none during the call; needs declared in a pre-pass | none | yes | yes, per domain contract |
| Proposal | read-only handles to a captured scope | Document read, scoped | yes | partly: the mechanism is shared, the edit vocabulary is the app's |
| Session | the app's exposed operations, inside a host transaction | Document edit, Files, Clipboard | yes if no call waits on the user synchronously | no, always per app |
| Bridge | process, device or socket | labelled full access, or a named-peer grant | no | no |

Why Proposal earns its own row: it turns the most common session plugin ("compute a change, apply it") into
something that needs no write authority, cannot leave a half-applied edit, runs unchanged in a Web Worker, and
gives collaboration and track changes one ordinary host edit to attribute. Falsifier: take ten document
plugins from the per-app catalogues; if fewer than half fit "read a scope, return edits", the style is not
worth a separate contract.

### 5.3 Specialised by timing tier

| Tier | Deadline | On a miss | Allowed inside the call | Engine constraint |
|---|---|---|---|---|
| Replay | none; a fuel ceiling | deterministic stop, same step everywhere | pure computation | fuel-metered, identical counting on every platform |
| Block (audio) | a fraction of the buffer period. On the web a block is 128 frames, about 3 ms at 44.1 kHz [W: [MDN AudioWorklet](https://developer.mozilla.org/docs/Web/API/Web_Audio_API/Using_AudioWorklet), [Chrome audio worklet pattern](https://developer.chrome.com/blog/audio-worklet-design-pattern)] | silence, mark failed, bypass until reset | no allocation, no host calls, no locks; memory fixed at `prepare` | compiled code; must run on the audio thread |
| Frame (viewer, playback, typing, brush) | one frame or one keystroke | pass input through with a badge; never block the UI thread | pure computation on declared inputs | fast enough for preview; cancel within a slice |
| Interactive (command, panel event, tool gesture) | about 100 ms to feel instant; hard stop at seconds | cancel, roll back | app operations in one transaction | any |
| Job (render, export, analysis, batch) | none | fail the job, name the plugin; partial output deleted | declared reads, progress, cancel | any; must run headless |

The same module may serve Frame and Job (preview and final). Block and Replay are different contracts, not
quality settings of the same one.

### 5.4 Engine and web: a matrix to measure, not to assume

Facts:

- Wasmtime: fuel is deterministic but slower; epochs cost "around a 10% slowdown" and are non-deterministic
  [W: [Wasmtime docs](https://docs.wasmtime.dev/examples-interrupting-wasm.html)]. No browser target.
- wasmi 1.0 has built-in fuel, resumable calls and opt-in SIMD, and its own announcement calls SIMD "a
  questionable use-case for an interpreter" [W: [Wasmi 1.0](https://wasmi-labs.github.io/blog/posts/wasmi-v1.0/)].
  Its benchmark suite compares it with Wasmtime's Cranelift, Winch and Pulley back ends and can be run locally
  [W: [wasmi-benchmarks](https://github.com/wasmi-labs/wasmi-benchmarks)]. A search summary said Wasmi's own
  documentation steers compute-heavy work to JIT runtimes; I did not find that passage myself. I found no
  trustworthy slowdown figure; treat every number you have heard as unmeasured.
- In a browser, wasmi itself is compiled to wasm32, so a plugin is interpreted inside a compiled interpreter
  [I]. PhotoCraft and FigCraft do this on the page thread today [D].
- Browsers run wasm natively. JSPI, which lets a synchronous-looking wasm call wait on a JavaScript promise,
  is at phase 4 and in Chrome 137; the V8 post also names Firefox 139, which a Mozilla bug search contradicts,
  so treat Firefox as unconfirmed [W: [V8, JSPI](https://v8.dev/blog/jspi)].
- VS Code runs web extensions "in a Browser WebWorker environment" with a separate `browser` entry point and
  no Node APIs [W: [VS Code web extensions](https://code.visualstudio.com/api/extension-guides/web-extensions)].
- Figma's plugin logic runs in a sandbox that it now builds by "compiling a JavaScript VM written in C to
  WebAssembly", with plugin UI in an iframe [W: [Figma engineering blog](https://www.figma.com/blog/how-we-built-the-figma-plugin-system/),
  [How plugins run](https://developers.figma.com/docs/plugins/how-plugins-run)].

Candidate backends, per tier:

| Tier | Desktop | Web |
|---|---|---|
| Replay | fuel interpreter (wasmi), same as web | fuel interpreter |
| Frame, Job (bulk pixels) | wasmi if within budget; else a compiling engine | wasmi-in-wasm if within budget; else the browser's engine in a Worker |
| Block (audio) | compiling engine, or wasmi if a measured block fits | the browser's engine inside the AudioWorklet; an interpreter inside wasm is unlikely to fit 3 ms |
| Interactive, Session | any; speed is not the limit | Worker; calls that wait on the user must be request and answer |

What keeps this affordable is the contract, not the engine: **import-free transforms, fixed memory layout, no
threads, no wall clock, a memory cap that fits wasm32.** A module written to that contract runs on all four
backends. A module that needs re-entrant host calls runs on one.

Kill conditions: if wasmi on desktop keeps a 4K reference effect within upstream's own trigger (§19), drop
Wasmtime from the first release and ship one engine. If it does not, Wasmtime is the desktop bulk engine and
wasmi stays for Replay and as the web fallback. If wasmi-in-wasm cannot hold a 1080p pointwise filter at
interactive speed in the browser, the web needs the browser-engine backend before any web claim.

### 5.5 Document access: operations first, a generic model only for reading

Proposal: plugins edit through the **app's existing operation registry** with a caller identity
(upstream §7), not through a second document model. Reasons: it exists in all twelve apps [V]; agents exercise
it daily through MCP; one undo step and rollback are already the app's job; it cannot drift from the app.

What the operation path does not give, and what should be added only when a plugin proves the need:

- **Bulk reads.** Walking 10,000 nodes through commands is slow. A read-only snapshot with typed handles and a
  revision is the smallest fix, and it is also what Proposal and annotation providers need.
- **Typed arguments.** WordCraft's `CommandSpec.params` is a human-written string such as `{"size": number}`
  (`crates/engine/src/lib.rs:104-117`) [V], not a schema. Generating SDK bindings from the registry needs real
  argument types first. That cost is per app and unmeasured.
- **Stability.** Command ids are not a versioned API today. Upstream's answer is an exported inventory with a
  CI check for breaking changes (§6).

DOC-CORE's typed wrappers remain a possible later layer over the snapshot. Its edit half duplicates the
operation path.

### 5.6 Privileges

1. **Families, access, scope** as in upstream §8, minus Network and Account for now.
2. **Capability by construction beats prompts.** A file chosen in the host's dialog is the grant. A transform
   needs nothing. A proposal needs read on its captured scope only.
3. **Documents never execute code.** Office blocks macros in files from the internet by default
   [W: [Microsoft Learn](https://learn.microsoft.com/en-us/microsoft-365-apps/security/internet-macros-blocked)].
   WordCraft already keeps `.docm` macros and never runs them (`docs/file-format-parity.md:82`) [V]. The rule
   for plugins: a document may name a plugin and carry its state; opening it runs installed, consented plugins
   only. Replayed functions (M10) are the one case where opening a file runs plugin code, which is why they
   get the strictest tier.
4. **All code ships in the package.** No fetch-and-run, as browser extension stores now require
   [W: [Chrome, remotely hosted code](https://developer.chrome.com/docs/extensions/develop/migrate/remote-hosted-code)].
   This is free under "no network" and should stay true when network arrives.
5. **Native is labelled, not promised.** Crash containment by process is real on every OS. File and network
   confinement is not (A7). Say "full access" until a per-OS test shows otherwise.
6. **Isolation level is a user-visible setting** for foreign audio plugins, as in Bitwig [W, §4.2 M13].
7. **Bridges are a separate family.** Device input (MIDI, HID) and one named local peer. Not grantable to
   wasm plugins without host brokering; absent on the web. If the owner prefers, the family stays empty and
   bridges remain first-party features. The design should record the choice instead of leaving it implicit.
8. **Automation file roots already exist** and have the right shape: WordCraft confines agent file access to a
   read root and a write root, resolved through links, compared by whole path components
   (`crates/engine/src/file_access.rs:1-25`) [V]. Plugin file scopes can reuse that code path rather than add one.

### 5.7 Offline, in both senses

- **No connection.** Local `.craftplugin` installs, data packs, placeholders and bake all work with no
  network; that falls out of the local core. Contrast: add-ins that load from a server stop working (M14).
  One gap to design now: a pack that references a large model or sample library by URL cannot install offline,
  so the first release should require large data inside the package or beside it on disk.
- **Batch rendering.** Final export is a Job: full quality, no prompts, fails loudly with the plugin and frame
  named, refuses to start with a missing plugin (upstream §16, §18). A real-time audio plugin must also render
  offline, and the proof is bit-identical output for the same blocks (§6, G5).
- **Web persistence.** None of the four apps that run plugins on the web keeps installs across a reload [D].
  A web install that vanishes is not an install; browser storage for packages belongs in the first web gate.

### 5.8 UI

- Host-drawn declarative UI is right, for a reason the fork under-used: Craft's own rules require every control
  to expose role, name and state, keyboard reachability and contrast (AGENTS rule 21) [V]. A plugin-drawn
  surface would fail them; a host-drawn tree gets them once.
- **Placements, not widgets, are the cross-app contract.** WordCraft is a ribbon app (commands carry a
  `location` such as `Home › Font`) [V]; EffectCraft is a dock app. A plugin asks for "a command in group X",
  "a panel", "an inspector section", "a settings page"; the adapter maps that to a ribbon group or a menu.
- **Provider slots.** WordCraft's Citations tab has a Provider menu with one checked item
  (`docs/zotero.md`) [V]. That is a ready-made extension point: a slot with exactly one active provider, chosen
  by the user. Proofing language, citation source, export format and colour management are all provider slots.
- **A plugin window** (named in the brief) is safe only if it is host-drawn and carries the plugin's name; a
  free-drawn window can imitate a consent prompt. Upstream bans webviews for the same reason (§15).
- **Canvas elements** take bounded draw lists; the real-time tap (M5) feeds them data frames.

### 5.9 WordCraft

Facts [V]: version 0.21.0; about 439,000 lines of Rust in `crates/`; 688 `CommandSpec::new(` rows; every
user-visible action is a command id run through `Session::run` (`docs/architecture.md:53`); MCP, CLI and a
keyed control port; a web build; no plugin crate and no `craft-ext` dependency; its own parity table rates
"Ecosystem and plugins" at 15 % and lists "no VBA execution, no Office add-ins, no cloud storage, no real-time
co-authoring" (`docs/gaps.md:142`, `docs/target-app-parity.md:208`).

| WordCraft need | Class | Seam that exists | Contract point |
|---|---|---|---|
| Citation managers | M1 + M7 | `crates/zotero`, Provider menu, `ADDIN` fields kept on save | Field = owned content; its visible text is the saved fallback, which is how Word files already store field results [V: `docs/zotero.md`, "Word compatibility"]. The bridge half is native only |
| Grammar, style, accessibility checks | M2 | proofing is a shared craft-libs crate (`craft-proof`) | Text-range annotations against a revision; never on the keystroke path |
| Mail merge sources, document assembly | M3, Data | Mailings commands | Proposal over a template; data sources as files the user picks |
| Templates, styles, dictionaries, autocorrect lists | M9 | language packs, Templates and Add-ins dialog | Data packs; nothing runs |
| Import and export converters | codec | `crates/formats`, `docx`, `pdf` | Job; bytes in, document or bytes out; built-in handler stays the default |
| Equations, diagrams, charts as objects | M1 | `InlineObject` variants, OLE objects kept | Owned content with fallback image |
| Macros | Data ("workflow") | recorded command lists | A list of operations, inspectable without running; never VBA |

Text needs two things no pixel contract has: **anchors that survive edits** (a range valid at revision R must
be rebased or dropped at R+1) and **edits that respect track changes** (a plugin's edit is a tracked revision
with the plugin as origin). Both argue for Proposal over Session in WordCraft.

## 6. Proof gates

Rule for all gates: a proof is a program that drives the **real app binary** through its control channel or
CLI and writes evidence (app SHA, kit SHA, package digests, transcript, result). A class is "supported in an
app" only where its gate has passed in that app, on each platform it claims. Checks are relations, not
timings, except where a deadline is the contract. PROOF-APP in `plugins-home` already has the right shape for
EffectCraft [V]; the gap is that it was never built and was written for one app.

| Gate | Opens | Passes when | Negative cases that must also pass | Design is wrong if |
|---|---|---|---|---|
| G0 Inventory | everything | each target app exports its operation list with a plugin marking per row; an unmarked row fails CI | a new command without a marking is caught | exporting typed arguments needs more than a few days per app (then §5.5 is too expensive) |
| G1 Data | Data packs | one preset or LUT pack installs from a local file in two apps, desktop and web; survives restart and page reload | oversized, path-escaping and malformed archives refused; install runs no code | web storage cannot hold a pack reliably |
| G2 Transform | Frame and Job transforms | one module digest gives the same output digest in two apps; preview and export agree; desktop and web agree | hostile suite (loop, memory bomb, deep recursion, unknown import, bad output); cancel inside one slice; export refuses with the plugin missing; placeholder round-trips byte for byte | two hosts need different modules, or web output differs |
| G3 Proposal and Session | document plugins | one edit is one undo step from GUI, CLI and MCP with the same result | denial happens before any side effect; revoke mid-run rolls back; a proposal against a stale revision is refused or rebased, never misapplied | most real plugins need calls the operation path cannot express |
| G4 Owned content | M1 | a document with a plugin object opens without the plugin, shows the fallback, saves unchanged, and exports only after bake | a FigCraft peer without the plugin sees the same object; tampered fallback is not trusted as live data | the fallback cannot be produced for a domain (for example a time-varying layer) at acceptable size |
| G5 Block audio | M13 and Craft audio plugins | a gain and a synth voice run with a counting allocator at zero; offline render equals the real-time result for the same blocks | overrun gives silence and a failed mark, not a glitch loop; NaN output is contained | no web backend can hold 128-frame blocks |
| G6 Bridge and native | native, foreign, device | a crashing native plugin, and a crashing binary at scan, leave the app running and listed as failed; revoke kills the process | the consent text says full access; nothing claims confinement that a test does not show | process isolation costs more latency than users accept at small buffers |
| G7 Second adapter | "shared" as a claim | the second app passes G1-G3 with an adapter under an agreed size and no copied shared logic | the conformance suite fails on a deliberately broken adapter for every case | the second adapter approaches the first one's size |

Order matters more than content: G0 and G1 touch every app and risk nothing; G2 proves the engine and the
two-host claim; G7 should be attempted **before** G4-G6, because it is the cheapest test of the whole premise.

## 7. Alternatives, and how to falsify each

1. **Engine.** (a) wasmi only, as upstream. (b) Wasmtime on desktop plus wasmi on web, as the fork planned.
   (c) Per-tier, as §5.4. Falsify (a) with the 4K reference effect and an audio block; falsify (b) with a
   determinism test across the two engines; (c) falls if maintaining two backends costs more than the speed
   buys, which the `backend_parity` suite size will show.
2. **Document API.** (a) Operations plus snapshot, §5.5. (b) DOC-CORE. (c) Per-app hand-written APIs.
   Test: implement the same three plugins (a renamer, a linter with fixes, a rig or data merge) under (a) in
   two apps. If more than a third of their needs fall outside commands plus snapshot, (b) regains its case.
3. **Interface definition.** (a) Rust types with serde and a schema snapshot test. (b) Generated guest crates
   from an exported inventory, as upstream. (c) WebAssembly component model and WIT. I could not confirm
   component-model support in wasmi (older feature tables list it as planned; unverified for 1.0 and 2.0), and
   upstream defers it (§24). Falsify (a) by counting hand-synchronised definitions after the second contract.
4. **Host calls in transforms.** (a) None, with a declared-needs pre-pass. (b) Request and answer, resumable.
   (c) Re-entrant, as the legacy kit. Falsify (a) with the census in A4: any reference plugin whose inputs
   depend on pixel content rather than parameters and time is a counter-example; count them.
5. **Capability grain.** (a) Coarse profiles. (b) Core plus facets. (c) Per-call feature queries. Falsify (b)
   if the facet list passes about twenty before the third app; that would mean the domains were cut wrongly.
6. **Native code.** (a) Labelled full access out of process. (b) Sandboxed helper per OS. (c) No native in the
   first release, wasm only, foreign audio formats kept in SoundCraft as they are. (c) is the smallest core and
   loses nothing users have today; it falls only if a first-wave plugin class cannot be built in wasm.
7. **UI.** (a) Declarative plus canvas, host-drawn. (b) Plugin-drawn pixels. (c) Web content. (b) and (c) fail
   Craft's accessibility and no-webview rules today; (a) fails if a real plugin UI (curve editor, node view)
   cannot be expressed, which three hard panels from the catalogues can test.
8. **Where shared code lives.** (a) The kit repo, free of craft-libs. (b) craft-libs. (c) Upstream
   `craft-extensions` by pull request. The fork may not push to `storytold/*` (RULES 5) [V], so (c) is not
   available to this project as ruled; that is the reason finding 1 is first.

What would falsify the shared-kit premise itself: G7 failing, or the per-app catalogues showing that under a
quarter of wanted plugins are Data or Transform. Then the honest product is "shared mechanics and store, per-app
plugin APIs", and domain contracts should stop at raster and audio.

## 8. Where deeper research should go

Ranked by decision value per unit of cost. "Spike" means run code and report numbers; "read" means a study.

| # | Question | Kind | Cost | Result that changes the plan |
|---|---|---|---|---|
| R1 | Row-by-row delta between upstream `ARCHITECTURE.md` (with its topic proposals and threat model) and the fork's rules and kit: keep, drop or open, each with evidence | read | 1 lane, 1 day | Any row where upstream already decided what the redesign is about to re-decide |
| R2 | Engine matrix: wasmi native, wasmi in wasm32 in a browser, browser engine in a Worker, Wasmtime. Workloads: 1080p and 4K pointwise, a 5×5 blur, a 3D LUT, a biquad and an 8-voice synth at 128 frames, 100,000 ease calls. Report time, memory, start-up | spike | 1 lane, 2-3 days | §5.4 kill conditions |
| R3 | Declared-needs census: for the 17 legacy EffectCraft plugins and the three upstream ABIs, list every host read made during render and whether parameters and time determine it | read | half a day | More than two counter-examples reopens host calls in transforms |
| R4 | Operation-path cost per app: number of operations, how many have machine-readable argument types, how many call sites bypass the single execute entry | read, grep | 1 lane | If typed arguments are rare, G0 becomes the first real unit of work |
| R5 | Web install and run: package persistence in browser storage, Worker split, what blocks on the page thread today in PhotoCraft and FigCraft, JSPI availability in the browsers Craft supports | spike in PhotoCraft web | 2 days | No reliable persistence means no web claim in the first release |
| R6 | Text-range contract for WordCraft: cost of a document snapshot at 500 pages, anchor stability under edits, how `craft-proof` attaches today, how a plugin edit appears in track changes | read + small spike | 1 lane | Snapshot cost decides whether annotation providers are jobs or incremental |
| R7 | Owned content across three apps: FigCraft widgets, WordCraft fields, PhotoCraft smart filters. Can one contract (state, rendition, fallback) describe all three | read | 1 lane | If not, M1 is three app features, not a kit class |
| R8 | Block audio: SoundCraft's processing seam, whether `soundcraft-web` processes on an audio worklet today, latency of one process hop at 64 and 128 frames | read + spike | 2 days | Whether Craft audio plugins are a first-release class at all |
| R9 | Native isolation per OS, stated as tests that pass or fail today | read + test | 1 day | Sets the wording of the consent label |
| R10 | Bridge demand: from the per-app catalogues, count rows that are control surfaces, tethering or companion apps | read | hours | Under five percent means "first-party only" and the family stays empty |
| R11 | Break the taxonomy on GridCraft, CADCraft, DeckCraft and PDFCraft | read | hours | A class that needs a fifth axis |

Guidance on allocation:

- Spend spikes on R2 and R5 first. Three plugin systems were designed on paper in seven weeks; none of the
  numbers those designs rest on has been measured on this hardware.
- R1, R3 and R4 are cheap reads that can cut whole branches of the design before a spike starts.
- Do not spend lanes yet on: catalogue, signing, manager UI, a second UI painter, OpenFX hosting, plugin
  shaders, the network family. Each is out of scope by owner decision or depends on answers above.
- The per-app catalogues (100 rows each) become most useful if every row is tagged on the four axes of §4.1.
  Then "which contracts first" is a count, not an argument: the first domain contract is the one with the most
  Transform rows across the most apps.
- One independent reviewer should try to falsify this document's own two strongest claims: zero host calls in
  transforms (R3) and operations-first document access (alternative 2).

## 9. What I am least sure of

- Whether the two designs share an author and intent. `DESIGN-DECISIONS.md` attributes choices to "the user"
  who led the sessions; I did not establish how that relates to the fork's owner decisions of 2026-11-28 and
  2026-12-03.
- The speed of wasmi relative to a JIT on Craft's workloads. I found claims, not numbers.
- Firefox's JSPI status.
- Whether component-model support exists in current wasmi releases.
- D-SUITE's statements about app internals at today's heads; several apps have moved two weeks since.
- The share of real plugin demand that fits Proposal. It is the load-bearing guess behind §5.2 and §5.9.

## 10. Sources

Craft files (paths under `~/Projects/artCraft/work/plugin-system/`):

- `plugins-home/RULES.md`, `STATUS.md`, `HISTORY.md`, `LESSONS.md`, `docs/NEXT-WORK.md`, `docs/goals.md`,
  `docs/architecture.md`, `docs/reference/designs/D-SUITE.md`, `docs/reference/studies/runtime.md`,
  `docs/run-1129/designs/PROOF-APP.md`; `.projectash/notes.md`
- `plugins-craft-extensions/README.md`, `docs/ARCHITECTURE.md`, `docs/DESIGN-DECISIONS.md` (upstream `main`,
  `7c9c70b`); legacy tree at `origin/plugins`
- `plugins-effectcraft/crates/plugin/src/lib.rs`; `plugins-photocraft/crates/plugins/src/lib.rs` and
  `Cargo.toml`; `plugins-anicraft/crates/plugins/Cargo.toml`
- `wordcraft/` at `286aa144`: `crates/engine/src/lib.rs`, `crates/engine/src/packs.rs`,
  `crates/engine/src/file_access.rs`, `crates/zotero/src/`, `crates/doc/src/para/inline_object.rs`,
  `docs/zotero.md`, `docs/gaps.md`, `docs/target-app-parity.md`, `docs/file-format-parity.md`,
  `docs/architecture.md`

Web:

- Figma: [How to build a plugin system on the web and also sleep well at night](https://www.figma.com/blog/how-we-built-the-figma-plugin-system/) ·
  [How plugins run](https://developers.figma.com/docs/plugins/how-plugins-run) ·
  [How widgets run](https://developers.figma.com/docs/widgets/how-widgets-run)
- Zotero: [Word processor plugins](https://www.zotero.org/support/word_processor_integration)
- LanguageTool: [LibreOffice extension page](https://extensions.libreoffice.org/en/extensions/show/languagetool)
- Microsoft: [Macros from the internet are blocked by default in Office](https://learn.microsoft.com/en-us/microsoft-365-apps/security/internet-macros-blocked) ·
  [Troubleshoot the Office integration](https://learn.microsoft.com/en-us/dynamics365/fin-ops-core/dev-itpro/office-integration/office-integration-troubleshooting)
- Bitwig: [Plug-in handling and options](https://www.bitwig.com/userguide/latest/vst_plug-in_handling_and_options)
- Apple: [If you can't find a recently installed plug-in for Logic Pro](https://support.apple.com/122179) ·
  [sandbox-exec(1) manual page, mirrored](https://leancrew.com/all-this/man/man1/sandbox-exec.html)
- MIDI2LR: [project page](https://github.com/rsjaffe/MIDI2LR)
- Blender manual: [How to create extensions](https://docs.blender.org/manual/en/dev/advanced/extensions/getting_started.html)
- Krita manual: [Resource management](https://docs.krita.org/reference_manual/resource_management.html)
- aescripts: [DaVinci Resolve DCTL FAQ](https://aescripts.com/knowledgebase/index/view/faq/davinci-resolve-dctl-faq)
- CLAP: [README](https://github.com/free-audio/clap) (open standard, MIT)
- OpenFX: [Image effect contexts](https://openfx.readthedocs.io/en/main/Reference/ofxImageEffectContexts.html) (open standard)
- Wasmtime: [Interrupting execution](https://docs.wasmtime.dev/examples-interrupting-wasm.html)
- Wasmi: [Wasmi 1.0](https://wasmi-labs.github.io/blog/posts/wasmi-v1.0/) ·
  [wasmi-benchmarks](https://github.com/wasmi-labs/wasmi-benchmarks)
- V8: [Introducing the WebAssembly JavaScript Promise Integration API](https://v8.dev/blog/jspi)
- MDN: [Background audio processing using AudioWorklet](https://developer.mozilla.org/docs/Web/API/Web_Audio_API/Using_AudioWorklet) ·
  Chrome: [Audio worklet design pattern](https://developer.chrome.com/blog/audio-worklet-design-pattern)
- VS Code: [Web extensions](https://code.visualstudio.com/api/extension-guides/web-extensions)
- Chrome: [Deal with remote hosted code violations](https://developer.chrome.com/docs/extensions/develop/migrate/remote-hosted-code)
