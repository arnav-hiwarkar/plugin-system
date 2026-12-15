# Rolling SDK architecture and roadmap

15 December 2026 · written 13:05 UTC by the lead · pins: kit `7c9c70be34e1`, EffectCraft (EC) `212e73e0a0af`,
FilmCraft (FC) `9a5b06ca4b9f`, PhotoCraft (PC) `f488dbacd4bb`. Developers start at [START](START.md); this page is
the map above it: how the SDK stays small, how it grows in releases, and what the product lists need from it.

**How to read the labels.** Every statement here is one of four kinds, and the kind is named.

| Label | Meaning | How much exists |
|---|---|---|
| **Signed** | Both leads voted on the same text | The first private picture only: [START](START.md) section 2 |
| **Proposed** | A design chapter or this page; not voted, some under open review | Most of this page |
| **Coded locally** | The owner allowed local kit coding (13:00 UTC); committed on the kit's `plugin-system` branch, not pushed | SDK facade with the separate-crate compile test, and the pure Core rules for the fixed Glow (kit `963e59c`, three commits over the design pin). Its crate tests are reported passing by the supervisor; the lead checked only that the commits exist and that the test fixture equals the signed 343 bytes. No package bytes, CLI, picture or editor code |
| **Measured** | Run and timed on a real build | **Nothing yet.** No speed, memory or parity number in this folder is a measurement |

## 1. The shape: a small core, optional families, thin adapters

Proposed, from [D35](D35-common-foundation.md) and [D38](D38-simple-base.md). Four layers, each with a test for
what belongs in it.

| Layer | Belongs here only if | Holds | Changes how |
|---|---|---|---|
| **Core** | Every Craft app needs it to host any plugin, and it names no medium, clock, coordinate system or output route | Package and its identity, declaration and binder, the permission gate and grants, the life cycle (import Off, Match, Enable, run, revoke), limits and admission, diagnostics | Rarely. A core change is a major version |
| **Capability family** | At least two apps share it unchanged and at least one app cannot offer it. It fixes meaning that changes results | Typed, versioned, optional: pictures, time, sound, text, paths, edits, panels, jobs (section 3) | By appending. A new family never edits the core |
| **Adapter** | It only maps the app's own objects to core and family types, and holds no policy | One thin crate per app; budget 2,500 handwritten lines (a target, not a measurement) | When two adapters repeat a mapping, it moves into the kit |
| **Native change** | It changes the app's saved bytes, evaluation order, cache key or an output route, or cannot be made from outside the engine | Selection revision, stable identity, route and cache fixes, unknown-record preservation | In the app's own repo, by its owner, tested without any plugin |

Three rules keep the core small. A plugin never names an app: it states what it needs, and each app publishes what
it offers. The app always owns history, scheduling, colour conversion and final publication; a plugin proposes and
the app commits. And nothing optional is assumed: a family an app does not offer is refused by name, at bind time,
before any plugin code runs.

## 2. What the author works with

**Signed for the first picture:** one 13-line file, five commands (`new`, `build`, `test`, `pack`, `inspect`), one
pasted test line per editor, explicit Enable per editor ([START](START.md) section 1; the owner confirmed at 13:00
that test, Match, explicit Enable and installed qualification stay in the plan).

**Proposed growth, same project and same five commands** ([D28 revision 2](D28-authoring-ladder-r2.md)). An author
climbs only as far as the plugin needs; each rung adds one idea and the host keeps the rest safe.

| Rung | The author writes | The host guarantees | First offered |
|---|---|---|---|
| Declared | Controls, handles, assets, shortcuts | Schema checked, assets pinned | T0 |
| Recipe | A closed graph of host operations (the Glow) | Whole graph sealed and costed before it runs; no pixel code to get wrong | T0 |
| Node | One sandboxed function over a tile or point, with a declared footprint | Checked views only; no read outside the footprint; no ambient access | T2 |
| Reducer | One bounded turn over a snapshot, returning marks, private data or a proposed edit | Grants and target version checked; adoption is atomic and one undo step | T4 |
| Program | A bounded planner or a prepared stream instance | Reads sealed before use; all rounds metered together | T3 and T6 |

**Workflow from first file to recovery (proposed beyond the signed steps).**

1. `new` scaffolds; the author edits one file.
2. `build` seals; `test` runs the sealed build against independent expected data and prints one line. The
   author copies that line before packing (signed, E01).
3. `pack` replays the frozen inputs, publishes exactly the tested bytes and prints the package path (signed,
   VB2 D1).
4. `inspect <path pack printed>` shows what the package is and needs before anything is enabled (signed, r5c
   lines 241 to 253). *Corrected by 13:29 UTC: this page first listed inspect before pack, which a first-time
   author cannot do because no package path exists yet.*
5. In each editor: import Off, Match, Enable, Try. Later tranches add Apply, undo, save and reopen.
6. **Debug:** every refusal is a named reason with a repair, never wrong pixels; an error stops export.
7. **Update:** a new build is a new digest. Nothing retargets silently; the user reviews and migrates live
   placements, and that migration is one undo step.
8. **Recover:** if a build is missing or disabled, its placements stay in the document, inert and byte-exact,
   until the exact build is approved again.

## 3. Releases: staged, each one backward compatible

Proposed. A tranche is a release of capability, not a date. Each ends at a gate; none starts on a promise. The
family numbers are the sixteen packages of [GAP1](GAP1-capability-packages.md).

| Tranche | An author can now | Families (GAP1) | Kit adds | Each editor must supply | Gate to release |
|---|---|---|---|---|---|
| **T0** Closed recipe, private preview | Ship the Glow and see it | none new | SDK facade, Core rules, package reader, CLI, Glow host | Selection revision, Off import, Match, Enable, one private recipient | Signed path, steps 1 to 5, proven in each installed editor |
| **T1** Keep and deliver | Apply, undo, save, reopen, disable, update, export on qualified routes | none new | Guard, writer helper, placement record | Atomic adoption, durable carrier, qualified writers | Steps 6 to 9 per editor; revoke leaves no stale pixels |
| **T2** Author pixels | Write a custom effect on the current picture | 2 raster fidelity | Wasmtime guest runtime, tile views, limits, the Node rung | Exact pin, scale and extent per tile; proxy kept apart from final | Speed and copy gate ([CP1](CP1-copy-map-and-gate-r3.md)) against the built-in effect; outside author follows the guide cold |
| **T3** More inputs and time | Read other layers, mattes and other frames | 3 peers, 6 time and state | Port shapes, temporal accessors, carried state as an opt-in | Paired stacks, stage of each peer read, clock of each frame read | Scrubbed frame equals exported frame; reverse and hold cases |
| **T4** Edits | Change the document: keys, clips, layers, paths | 1 structured edits, 9 paths, 11 expressions, 13 placement | Typed diffs, the Reducer rung, geometry result | Grouped rollback, anchors and revisions, one undo per change | A stale edit is refused whole; undo restores exactly |
| **T5** Panels and tools | Panels, gestures, actions, text and graphics | 4 panels, 7 text | Scoped event turn, view state, declared attributes | UI mounts, gesture cancel, per-unit drawing transforms | Press, drag and release with the guest stopped; no ambient command dispatch |
| **T6** Jobs and media | Local models, reusable analysis, formats, sound | 5 inference, 8 formats, 10 analysis, 14 audio | Job profile, result channel, stream instance | Job scheduling, pinned weights, atomic sinks, prepared audio blocks | Fails closed when a model pack is absent; live audio qualified separately |
| **T7** Scene | Camera, lights, particles | 12 scene | Scene snapshot family | EC only today | EC occurrence snapshot matches a cold replay |
| **X** Excluded | — | 15 network, 16 external integration | Nothing | Explicit refusals | Owner policy; no design proposes an exception |

**Version rules (proposed, [D35](D35-common-foundation.md) section 3).**

- The core, each family, each entry kind and each feature carry their own major and minor version. A core minor
  cannot change a family's meaning. A new family is an append.
- Minors only add. A change of meaning is a new major, and an app may offer two majors side by side.
- **Negotiation is a pure function of the package's declaration and the app's offer; it never runs plugin code.**
  A package lists what it needs (absent means refuse) and what it uses (absent means off, with the author's own
  stated effect). The app never invents a fallback the author did not declare.
- **Fallback is inert, not approximate.** What was chosen at bind time is saved with the placement. An app that
  cannot offer the same thing later keeps the placement byte-exact and shows "needs X, not offered here".
- **Migration is explicit.** The exact build is pinned. Moving a placement to a new build or a new family version
  is a reviewed user action and one undo step.
- Older app, newer package: refused with the missing thing named. Newer app, older package: binds for as long
  as the app still offers that major.

## 4. Permissions

Signed for the first picture: no file, network, edit or conversion grant; Enable is per exact build and per
editor, including in development; Preview grants nothing; denial comes before any pixel is read.

Proposed for later tranches ([D13b revision 3](D13b-runtime-permissions-r3.md), reviewed as not ready: dispatch
and revocation are still blocked, and raw paths still run in all three editors, [L-058](LIMITS.md)):

- Default is nothing. A family brings its own named, scoped grant; asking for a family is asking for its grant.
- Grants are shown in `inspect` before Enable and never travel in a document or on the clipboard.
- One proof-taking boundary per editor: plugin-reachable work passes through it or does not run.
- Revoke wins over everything in flight: pending work reports Revoked and nothing stale is shown or written.
- **No plugin network access** until the owner decides otherwise (owner rule). Service-backed products stay out.

## 5. Performance gates

Nothing is measured. These are the gates a tranche must pass before any speed wording appears.

| Gate | Rule | Tranche |
|---|---|---|
| Admission first | All work is priced against the host's limits before any fetch or allocation; one byte short refuses | T0 |
| No hidden copies | Every full-frame copy, conversion and sync is listed per editor and compared with the built-in effect ([CP1](CP1-copy-map-and-gate-r3.md)) | T0 to T2 |
| Paired timing | Same recipe, source, finish and display on a built-in control, on installed builds, by independent QA; a run with any mismatch in what was actually computed is void | T2 |
| Guest call cost | A plugin body call measured on signed builds before the in-process route is promised (proposed target in [D38](D38-simple-base.md), unmeasured) | T2 |
| Preview equals final | Half-size or cached preview must be labelled and must not differ silently from export | T2 to T3 |
| Jobs off the playhead | Long work never blocks playback; cancel leaves nothing behind | T6 |

## 6. What each editor owns

Proposed, except where a row says signed. The adapter is thin because the editor keeps its own truths.

| Always the editor's | Why it cannot move to the kit |
|---|---|
| History and undo; one change is one undo step | Only the editor knows what a step is |
| Scheduling, playback and the render order | A plugin must never stall the playhead |
| Selection and what an Enable is bound to (signed, VB3 B1) | All three need a native selection revision first ([START](START.md) section 4a) |
| Colour, alpha and profile conversion | The same recipe must mean the same picture in a float timeline and an 8-bit document |
| Caches and their keys | A revoked or replaced build must never be served from a cache ([L-004](LIMITS.md)) |
| Final publication: display, save, export | A preview never authorises an export; each route qualifies on its own |

Per editor, the native work already named for T0 and T1 is in [FP1](FP1-first-working-path-r3.md) ("Native changes
by editor owner") and the [adapter handoff](packets/DEV/PK-HANDOFF-ADAPTERS-r3.md). The editor chapters for later
tranches are [EffectCraft](D06-effectcraft-r3.md), [FilmCraft](D07-filmcraft-r3.md) and
[PhotoCraft](D08-photocraft-r3.md): delivered, reviewed with open findings, not accepted.

## 7. Scaling to the other Craft apps

Proposed ([D35](D35-common-foundation.md); five apps read at their pins, the other 17 taken from earlier chapters
and unverified). A new app joins by publishing an offer, not by changing the core.

- A family is added only when two apps' seams have been read, it needs zero core changes, it ships a conformance
  suite whose every test names the wrong adapter it rejects, and one plugin exists whose source names no app.
  Until then it lives as an app-private family and cannot be saved in a portable placement.
- The first release needs five family members, which are today's three-editor design renamed: pictures, still
  and timeline keys, and the two colour signals. Sound, stream and text members must exist as paper fixtures
  before any durable format freezes, to prove the core takes a non-picture family with no core edit.
- Worked examples on paper: one grain effect bound in EC, FC and PC and refused by name in SoundCraft; one
  equaliser bound in FilmCraft and SoundCraft; a text checker in WordCraft ([D35](D35-common-foundation.md)
  sections 4 and 6, [D37](D37-common-life-cycle.md)).
- **Known risk, kept open:** the current contract wrote picture and video terms into four places that become
  durable (the saved placement's profile, the time key, the need type, texel pricing). D35 proposes moving them
  into families before the first durable write. That is cheap now and expensive after T1.

## 8. The package: data only, one byte form, room to grow

Lead design default, not built and not a two-lead vote ([LD1-CARRIER](packets/DEV/LD1-CARRIER.md); details in
[START](START.md) section 5, LD1). A `.craftplugin` file for the first picture is a ZIP with exactly one stored
member, `craft.v1`, holding the whole declaration. There is one legal byte form per package, a hard size cap, and
no extraction or install path in the reader, so a package cannot carry or point at anything executable.

How it grows without breaking what exists:

- A later format (author code as a Wasmtime guest, typed assets) is a new first member name with its own reader
  and an explicit, ordered member table. Old readers refuse it by name; new readers keep reading v1 unchanged.
- The package identity that Match compares (whole-file SHA-256 plus schema ID) is separate from negotiation
  (section 3). A new capability never changes how identity is checked.
- A changed meaning of an input is a new schema ID suffix; a changed meaning of an operation is a new operation
  version. Neither is ever inferred or rounded to the nearest known one.
- Kept private to the kit, so it can change freely: storage layout, Rust types, how Build captures its inputs.

## 9. Product coverage

Proposed, not delivered and not measured. One checked index ([coverage](coverage/coverage.tsv), written by
13:17 UTC by an Astra High contributor, integrated by the lead) maps the 100 current ranked targets for each of
After Effects, Premiere Pro and Photoshop to the artist's task, what the author would write, what the SDK and kit
need, what the editor needs, the earliest tranche, and a deciding check. Readable tables:
[After Effects → EffectCraft](coverage/coverage-ae.md), [Premiere Pro → FilmCraft](coverage/coverage-pr.md),
[Photoshop → PhotoCraft](coverage/coverage-ps.md); method, join check and gaps: [summary](coverage/coverage-summary.md).

**Read these numbers carefully.** A rank is the position in a mixed source list with undisclosed weighting; it
is not popularity. "Reachable at a tranche" means the product's *basic* task has a proposed route once every
named prerequisite exists; it is not a promise of the whole product, and none of it has run.

The join: 300 unique targets keyed by app and ID from the current (pass 3) lists. 249 reuse an earlier crosswalk
target row, 5 a design-case row, and 46 had no crosswalk row and use the pass 3 product reports. The older
crosswalk counts described the pass 2 lists and are not current.

| Basic task first reachable at | T0 | T1 | T2 | T3 | T4 | T5 | T6 | T7 | Excluded | Unplaced | Total |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| After Effects | 0 | 0 | 21 | 7 | 29 | 15 | 8 | 9 | 9 | 2 | 100 |
| Premiere Pro | 0 | 0 | 10 | 2 | 4 | 13 | 33 | 0 | 38 | 0 | 100 |
| Photoshop | 0 | 0 | 30 | 2 | 15 | 9 | 27 | 0 | 17 | 0 | 100 |
| All, cumulative | 0 | 0 | 61 | 72 | 120 | 157 | 225 | 234 | 64 | 2 | 300 |

What this says about the design:

- **T0 and T1 reach no ranked product.** They prove the base (package, Match, Enable, preview, Apply, undo, save)
  on one Glow. That is their job; the first product value arrives with author code at T2.
- **T2 is the first real release: 61 basic tasks**, all through family 2 (raster fidelity), 50 as a single
  sandboxed function and 11 as a bounded program. Ten of the 61 need whole-image statistics or non-local repair;
  without those T2 is 51. Family 2 is involved in 120 basic tasks overall, more than any other.
- **The order after T2 should follow the editor, not the number.** T3 (other layers, other frames) is the first
  tranche for only 11 products but the next step for 24 more. For After Effects, edits (T4) are the largest
  group (29). For Premiere Pro, jobs and media (T6) are (33), and edits and time add little. For Photoshop,
  T2 (30) and T6 (27, mostly local models and formats) dominate. So after T2 the tranches are best opened per
  family and per editor, in parallel, not as one line. Section 3's version rules already allow that: each family
  versions on its own.
- **Most products need the Reducer or Node rung:** 130 reducer, 59 node, 45 program, 2 recipe, 64 blocked.
  The closed recipe is the right first step for safety and almost never enough for a product.
- **Exclusions are large and concentrated: 64**, of which 35 are network services and 29 external integration
  (devices, other processes, native bridges). Premiere Pro carries 38 of them. Another 22 products keep a local
  basic task but lose an online extra. These stay out under the owner's no-network rule (open choice O6).
- **Shared capabilities worth building once:** local image inference (16 products across all three), atomic media
  output (13), stencil filters (11), procedural pixels (10), panel actions (9), path geometry (9), editable type
  and graphics (8), whole-image statistics (8).
- **Evidence status on the current lists:** 9 routed, 30 routed with a named native change, 187 gaps, 65 policy
  refusals, 9 unknown. A proposed tranche does not close a gap; it names where the gap would be worked.

Three examples traced end to end (all proposed):

| Example | Artist task | Author writes | Path | Deciding check | Stays out |
|---|---|---|---|---|---|
| Effect suite, Sapphire class (AE001) | Key and transition two clips with reusable effects | A key-and-mix recipe or node over two inputs | T2 for single-input effects, T3 for two inputs, T6 for tracked mattes. The [Sapphire audit](../../video/README.md) counts 241 of that suite's 298 effect tests as shared on paper | Two float stacks with distinct transforms; swapping the inputs must change the result | Suite-wide parity and vendor tracking |
| Editorial (PR010) | Move sequence markers onto clips | A reducer that splits a note at clip boundaries and proposes a guarded move | T4, FilmCraft | A marker over a cut lands on both clips and the whole move undoes as one step; a stale trim is refused before anything is deleted | Speech recognition and caption layout |
| Local fill (PC035) | Fill scratches on a scanned print | A bounded program that searches donor tiles and writes only damaged pixels | T2 on one scan, T3 with a selection, T6 for local model weights | A scratch across a tile seam is repaired from a distant donor and intact pixels are untouched | Any service-backed fill (PC097) |

## 10. Decisions

**Owner decisions actually made** (each quoted or recorded in the home repo; nothing here is assumed).

| When | Decision | Recorded in |
|---|---|---|
| 18 November 2026 | Full capability is the goal; security as good as reasonably possible with permissions enforced, then function and ease of use | `docs/goals.md` |
| 3 December 2026 | No distribution or management work for now. Plugins install from local `.craftplugin` files. Get a simple, small, powerful core right first, shared by every app, then release in phases | `STATUS.md` |
| Standing rule 16 | Plugins have no network access until the owner decides otherwise | `RULES.md` |
| 15 December, 09:17 UTC | Get a simple, fast base, then branch out | [README](README.md) |
| 15 December, 12:43 UTC | Design team is one Fable High lead and two Astra High contributors | [QUEUE](QUEUE.md) |
| 15 December, 13:00 UTC | Start initial local kit development in parallel with design. Keep testing, explicit Enable and installed qualification in the plan. Design for a simple, strong base that releases new capabilities in versions and scales to the other apps, with the analysis of about 100 plugins each for After Effects, Premiere Pro and Photoshop | [START](START.md) O0 |

**Open owner choices** (none assumed; detail in [START](START.md) section 5 and the
[owner sheet](packets/DEV/PK-OWNER-SHEET-CONSOLIDATED.md)).

| # | Choice | Needed by |
|---|---|---|
| O1 | Match by pasting the test line, or a one-step handoff of a tested build | Any time; changes author steps only |
| O2 | Allow scoped checks in installed editors | Before T0 can be proven in an editor |
| O3 | Interim interpreter, signing authority and hardened build | Before T2 runs author code |
| O4 | Items on owner sheets R6 and R7 | Per sheet |
| O5 | Widen local development beyond the SDK and Core: package reader, CLI, Glow host, then the editors' native selection revision | Now, if development should keep rolling |
| O6 | Whether service-backed and network products ever get a route (family 15). Today they are excluded | Before T6 at the latest |
| O7 | Local model packs: which licences are acceptable and whether size and memory caps may be raised | Before T6 |
| O8 | Where author code runs on macOS: a separately signed runner, an entitlement in each editor, or an interpreter in process. Needs a measurement on signed builds, which is its own permission | Before T2 |
| O9 | PhotoCraft's web build: a browser tier, a reduced offer, or no plugins on the web | Before any web promise |

**Lead decisions made in this pass:** the package format (section 8); the corrected unit order
([START](START.md) section 7). **Still proposed and unvoted:** everything in sections 1, 3 after T1, 4 beyond the
first picture, 6 and 7. They become binding only when the tranche that needs them is opened and its chapter is
reviewed and signed.
