# Owner decision sheet

> **Integrator note (Fable, 15 December 2026).** Task OD1, returned by 08:20 UTC. A draft sheet of 30 owner decisions.
> It has not been sent to the owner. An independent check against the newest drafts (task OD2) is running; several
> drafts of this checkpoint add questions it does not hold yet. **Delivered, not accepted.** Findings are tracked in
> the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task OD1 · Opus Medium draft for the two lead architects to check; compiled from the design
documents; nothing built or run. Every capability here is "on paper" at best; no number is a measurement. Files
are relative to `plugins-home/docs/system/plan/design/` unless named otherwise; D40 (ELIG1) and RT1 are w5 drafts.

**How to answer.** One line each, for example "OD-9: yes, P0 to P2, no pushes". Silence means the default is a
working assumption, not your decision. **IDs.** OD-1 to OD-12 keep the release plan's ids
([D11](D11-release-plan.md) §8); "queue N" is item N of [QUEUE](QUEUE.md) "Owner decisions to prepare". D11's
OD8 is split: licences stay OD-8, pack and pool move to OD-24. OD-13 onward are new. **Urgency.** *Now*: design
work waits today. *First build*: blocks P0 or P1, the first code. *Can wait*: a later phase only.

## 1. Summary

| ID | Question | Default if you say nothing | What waits on it | Urgency |
|---|---|---|---|---|
| OD-9 | May the team run installed editors and make signed measurement builds? | Yes for P0–P2 (D11) | All evidence; P0 exit; L-049 | Now |
| OD-28 | Do the other apps' web builds get a browser tier or a named refusal? | Named refusal per host until decided (R36) | D04 r3 and D35 runtime section | Now |
| OD-29 | Accept the target-list corrections and run a third pass? | No lead default; RT1 says accept | Crosswalk counts, GAP1, OD-12 | Now |
| OD-1 | Does the API 4 proof replace old API 3 milestone steps 1, 3, 4, 5? | Yes, keep retirement tests (D11) | P1, kit wire work | First build |
| OD-3 | Approve wording, file size, data compatibility, support windows, old builds versus new files? | Conditional version bump; mixed versions locked (D11) | P0 locks, P3 data, P6 | First build |
| OD-4 | Name where shared code goes and when format numbers are reserved? | Name craft-libs destination now (D11) | P1 pushes, P3 SL-1 | First build |
| OD-11 | Keep native fixes in our forks, or will you forward them upstream? | Owner forwards P0 fixes (D11) | P0 entry | First build |
| OD-17 | Should export stop with a named error when a plugin is missing or fails? | Yes, refuse by name (D11, R06b) | P0 exit test; public S1 | First build |
| OD-21 | After a crash or rollback, what should users see of plugin work? | Separate recovery folders old builds ignore (D11) | Every durable write | First build |
| OD-2 | Design PhotoCraft fully now and qualify it separately later? | Design now, qualify in P4 (D11) | P4 | Can wait |
| OD-5 | On signed macOS, run plugins in a runner, an entitlement or an interpreter? | Interpreter first, decide after X1 (D11) | P7 custom kernels | Can wait |
| OD-6 | Do plugins stay off the network, including local services? | Keep the rule (D11) | P9; 21 targets "cannot" | Can wait |
| OD-7 | Keep plug-ins in PhotoCraft's web build, reduce them, or drop them? | Worker tier if the test passes, else stated loss | PC-P8, P6 cutover | Can wait |
| OD-8 | Which model licences may plugins use? | Defer to P9 (D11) | P9 model jobs; L-018 | Can wait |
| OD-10 | Do repeated GPU reads from shared memory count against the visit cap? | Count every tap (D11, Astra) | P7 GPU temporal work | Can wait |
| OD-12 | What may the first release promise while most targets have no route? | Hold until P5 passes in all three (D11) | P6 | Can wait |
| OD-13 | Host existing audio plugin formats (VST3, AU, CLAP), or exclude them in writing? | None recorded; stays out by omission | Audio rows; L-012 | Can wait |
| OD-14 | May licence checks go online, or only offline licence files? | Offline licence files only (D18) | Commercial authors, later | Can wait |
| OD-15 | May plugins use dials, keypads and other devices? | `devices` stays reserved | 7 targets; P8 | Can wait |
| OD-16 | May plugins run scripts or link directly to other running apps? | Forbidden; manual file round trip instead | P8; 7 AE/PR targets | Can wait |
| OD-18 | May export use a labelled saved result when the exact build is gone? | Block for now (D40, Astra) | P5 exception, P7 | Can wait |
| OD-19 | At cutover, may an old plugin block rendering until the user acts? | Yes, as in R06b's cutover walk | P6 cutover | Can wait |
| OD-20 | With no window (batch, command line, farm), which plugins run and who consents? | None recorded | Public S1; batch cases | Can wait |
| OD-22 | Should plugin audio follow time remapping in EffectCraft? | No; keep native uncoupled sound (D13a) | P7 sound reads | Can wait |
| OD-23 | May code-free content packs exceed 512 MiB? | Up to 4 GiB for code-free packs (D18) | P8 content libraries | Can wait |
| OD-24 | May the 4 GiB model pack and quarter-of-RAM pool grow? | Defer to P9 (D11) | P9 large models | Can wait |
| OD-25 | Move PhotoCraft to manifest 2 the first time a file holds a plugin? | Yes, keep a legacy original (D19 r2) | P4 | Can wait |
| OD-26 | May plugins ship AVC, HEVC or ProRes codecs, the author holding the licence? | Allow; author bears licences (D18) | P9 decode | Can wait |
| OD-27 | Revisit "no native plugins for third parties" for vendor formats like BRAW? | Keep excluded (standing non-goal) | PR083, PR087 | Can wait |
| OD-30 | Design live plugin audio now, and where does it run? | None; two options on paper (D36a) | P9 live audio | Can wait |

Totals: 30 decisions. Now 3, first build 6, can wait 21.

## 2. Policy

### OD-6 · Network access (D11 OD6, queue 6; L-017)
- **Question.** Do plugins stay off the network, local services included?
- **Why now.** RULES 16 and the run README forbid guest networking; the crosswalks now show the cost in rows.
- **Options.** (a) Keep the rule. Users get no online features; 21 of 300 ranked targets and 18 of 300 cases stay
  "cannot" with network as the need (my count of `cannot` rows naming network, service or catalog in the XAE, XPR
  and XPS tables: Premiere 15, Photoshop 4, After Effects 2). (b) Plan a later narrow exception. It must cover the
  nine points in D18 §4 "What a future owner decision must specify"; risk: data and credentials leave the machine.
  (c) Host file hand-off only (G4-H, D18 §4): the user exports, edits elsewhere, imports; no new plugin privilege.
- **Default.** Keep (D11 OD6; L-017 "Owner rule stands"). D18 offers (c) as a host feature, not an exception.
- **Blocked.** Nothing before P9 (D11); 17 more policy gaps in the long tail (L-017). **Evidence.** R4 (D18 §8).

### OD-13 · Third-party audio plugin formats: VST3, AU, CLAP (new)
- **Question.** Should our editors host existing audio plugin formats, or exclude them in writing?
- **Why now.** RT1 §1c: Premiere's top missing row; "host it or exclude it on purpose". SoundCraft already hosts
  `clap:`, `vst3:` and `au:` plugins in process (D36a §1), and RULES 1 purges every other plugin system.
- **Options.** (a) Written exclusion for the three editors. Clear answer, no cost; audio users lose a common
  workflow. (b) Host-owned native hosting outside the kit (D36a §6 puts foreign formats "Host-owned or outside the
  kit"). Users keep their plugins; costs unsigned-memory and library-validation entitlements (D36a §7.2); risks
  unsandboxed third-party code and a RULES 1 exception. (c) Decide with live audio (OD-30).
- **Default.** None from the leads; if silent, rows stay gaps. SoundCraft's chapter §4.9 removes its hosts (D36a).
- **Blocked.** RT1's Premiere decision row; L-012, L-038 scope. **Evidence.** Row count after OD-29's third pass.

### OD-14 · Licence servers, seats and render licences (new)
- **Question.** May a plugin check its licence online (activation, floating seats), or only use offline files?
- **Why now.** RT1 §3 found licence servers, seats or render licences in 4 of the 6 products it read. D18 §4 G4-c
  blocks online activation and floating seats under the network rule and keeps offline `.craftlicence` files.
- **Options.** (a) Offline files only: trials and feature unlocks work; no seat counting or transfer; some sellers
  may stay away. (b) A host-run licence check under a future network decision (OD-6 b): seats work; needs accounts
  and network; offline users can be locked out. (c) No licensing in the kit; authors handle it themselves.
- **Default.** (a), the current design (D18 G4-c). No lead vote recorded.
- **Blocked.** Nothing in this phase (no distribution). **Evidence.** Which targets need seats, not just a key
  (RT1 §6 item 1 names five).

### OD-15 · Hardware control surfaces and devices (new)
- **Question.** May plugins drive dials, keypads and other control hardware, or does `devices` stay reserved?
- **Why now.** The `devices` permission is reserved and binding refuses it (D18 §4; D36a §6). 7 of 300 ranked
  targets (Premiere 4, Photoshop 3) and 4 cases are "cannot" for this (my count); RT1 adds Logi and Stream Deck.
- **Options.** (a) Keep reserved: no device rows. (b) The host owns the device and maps it to plugin commands and
  parameters, with no raw access: most dial workflows; host work per editor; unplug mid-gesture needs care (XPS
  PC095 fixture). (c) A device permission, covering what D33-OUT-V lists: class, exclusivity, drivers, latency,
  hot swap, operator stop.
- **Default.** (a), as designed. No lead recommendation for (b) or (c) found.
- **Blocked.** Nothing before P8. **Evidence.** One hot-unplug fixture per editor (the crosswalk rows name them).

### OD-16 · Scripts and direct links to other apps (new)
- **Question.** May plugins run scripts or talk directly to other running apps (Blender, Figma, Cinema 4D)?
- **Why now.** Native script runtimes are forbidden to plugins, which "bears on the RULES 1 scripting disposition";
  the findings table asks for an owner ruling (D18-G3j). Direct links are refused (D33-OUT-X). After Effects loses
  3 ranked targets to scripts and 3 to app links, Premiere 1 to an app link (my count).
- **Options.** (a) Keep both forbidden; offer the host's manual file round trip (G4-H, D18 §4), one undo step.
  (b) Plugins call only generated host operation ids, never a script runtime (GR1-O3): toolbar and macro rows
  partly return. (c) A process permission later, covering D33-OUT-X: host action, peer identity, direction, clock,
  isolation, late returns.
- **Default.** (a) plus (b) for the first twenty operations, "closed by design" for that slice (D18 G3).
- **Blocked.** P8; rows AE077, AE078, AE080, AE088. **Evidence.** The R3 recheck of the twenty operations (D18 §8).

## 3. Permission to gather evidence

### OD-9 · Standing authorisation to measure (D11 OD9; L-049)
- **Question.** May the team run installed editors on the target Mac, make signed measurement builds and push
  project branches of our own forks?
- **Why now.** Nothing has run, so every grade stays "expressible on paper" (L-049). P0's exit test (X7, a test-only
  failing effect driven through every output route) needs installed builds.
- **Options.** (a) Yes for P0–P2: evidence starts; costs machine and signing time; a test build could be mistaken
  for a release. (b) Per phase: slower; each phase waits on a reply. (c) Not in this phase: matches "nothing
  implemented or published"; the design stays on paper and no phase can exit.
- **Default.** (a) (D11 §8). Pushing to our forks is publishing of a kind; you may grant (a) without pushes.
- **Blocked.** P0 exit and everything after; experiments X1a to X8 (D11 §5); D38 §9 question 3; L-007, L-014.

### OD-5 · Where plugins run on signed macOS (D11 OD5, queue 5; L-007)
- **Question.** In a separately signed runner, under a new entitlement in each editor, or in an interpreter?
- **Why now.** Compiled plugin code likely needs `allow-unsigned-executable-memory`, broader than first assumed
  (D13b). Deciding needs a signed four-arm experiment (X1), which is its own authorisation.
- **Options.** (a) Runner: editors keep their entitlements; a new signed binary and copies; maybe slower.
  (b) Entitlement per editor: fastest; weakens the whole editor's hardening. (c) Interpreter in process: no new
  entitlement; may be too slow for heavy kernels.
- **Default.** Interpreter for P1–P6, then runner or entitlement after X1 (D11 OD5). D38 amendment 10 agrees.
- **Leads.** Queue 5: "Both leads recommend the runner"; L-007: "the runtime choice stays open". Reconcile first.
- **Blocked.** Only the P7 custom-kernel tier (D11). **Evidence.** X1, starting with its two-day stand-in V0–V4.

### OD-11 · Route for native fixes (D11 OD11)
- **Question.** Fixes that help even without plugins: keep them in our forks, or will you forward them upstream?
- **Why now.** 13 of the 78 planned patches are fully useful with no plugin system (D11 §0). We never push to the
  upstream organisation, so forwarding is your own act.
- **Options.** (a) You forward P0 fixes: forks stay close to upstream; costs your time. (b) Keep them in the forks:
  no cost now; the forks drift at every merge (D11 §9 risk 12).
- **Default.** (a) (D11). **Blocked.** Listed in P0 entry (D11 §2), though D11 §8 says it blocks nothing.

## 4. Product behaviour

### OD-17 · A missing or failing plugin at export (new; L-033)
- **Question.** When a plugin is missing or fails, should export stop with a named error instead of skipping it?
- **Why now.** Today all three editors can pass on the earlier picture without the effect (R38 §0: EffectCraft
  `run_slot`, PhotoCraft `apply_to_surface`, FilmCraft GPU fallback). P0 proposes "Missing plug-in" or "Failed",
  viewer unavailable, and export refused (D11 P0; R06b "S1 release decision").
- **Options.** (a) Refuse by name; the user bypasses or deletes the effect to go on. No wrong pictures; existing
  users with a missing plugin cannot export until they act. (b) Skip with a visible warning: nothing blocked;
  wrong pictures can ship. (c) Refuse at export, warn in preview.
- **Default.** (a) (D11; R06b calls it "acceptable in a private qualification build").
- **Blocked.** R06b holds public S1 "until the owner accepts the behavior". **Evidence.** X7 route sweep (D11 §5).

### OD-18 · Exporting a saved result when the exact build is gone (new; L-031)
- **Question.** If the exact plugin build is missing, may export use its saved result, clearly labelled?
- **Why now.** A saved result is trustworthy only if every value the plugin saw was recorded (L-031); R20 found
  21 of 38 observation channels missed. D08 exported from saved results; D11 §11 followed D20 and stops export.
- **Options.** (a) Block for now: no stale pictures; the user must reinstall the build. (b) Allow a labelled saved
  rendition after X6, trusted capture, matching inputs and a separate permission to deliver saved content (D40):
  export keeps working; each route needs qualifying; a missed input gives a wrong picture. (c) Also accept GPU or
  model results within a tolerance (R20-08, still open): convenient; results can differ by machine.
- **Default.** (a), "Recommend blocking initially" (D40, Astra lead draft). Fable's vote is owed (L-031).
- **Blocked.** A P5 or P7 exception; XPS "require an owner decision after it"; D20 r2. **Evidence.** X6 replay.

### OD-19 · What users see at cutover from the old plugin systems (new)
- **Question.** After cutover, may an enabled old plugin block rendering until the user bypasses, deletes or
  replaces it?
- **Why now.** RULES 1 allows no compatibility layer, and old binaries are excluded after cutover (R06b row U13).
  R06b's cutover walk (builds S1 to S4) defines the refusals and asks for your decision.
- **Options.** (a) R06b's walk: files keep both records, dependent rendering and export stop on an enabled retired
  plugin until the user acts, full rollback needs a pre-cutover snapshot. No silent change; a visible break in old
  projects. (b) Auto-bypass old plugins with a notice: work goes on; pictures change silently (against OD-17 a).
  (c) A bridge for old binaries: needs "a new decision" (R06b U13) and a RULES 1 exception.
- **Default.** (a) (R06b; D11 P6: "legacy records open with notices and their saved looks").
- **Blocked.** P6. **Evidence.** R06b's mixed-file and profile matrix, run against old builds (X8).

### OD-12 · The first release while most targets have no route (D11 OD12)
- **Question.** What may the first supported release promise, when most ranked targets still have no route?
- **Why now.** The crosswalks propose a route for 25 of 100 After Effects targets, 18 of 100 Premiere and 3 of
  100 Photoshop; 205 of 300 are gaps, 38 "cannot", 11 unknown (XAE, XPR, XPS tables). P6 offers one kind of
  plugin: a portable single-input raster effect (D11 P6).
- **Options.** (a) Hold until P5 passes in all three editors, then promise only the tested subset and publish what
  is not covered. (b) Release per editor as each passes: EffectCraft users sooner; three different promises.
  (c) Hold until a set share of targets has a route: a stronger promise; months later.
- **Default.** (a), "hold until P5 passes in all three" (D11 OD12).
- **Blocked.** P6; R11 finds P6 "has no feasible path" as written. **Evidence.** GAP1 sorting the gaps.

### OD-20 · Rendering with no window: batch, command line, farms (new)
- **Question.** When a project renders with no interface, which plugins may run, and who has consented?
- **Why now.** Consent is a prompt per profile, so a headless render has no consent sheet (D16-Q07). R06b holds
  public S1 until "the headless loading policy is decided"; RT1 adds render-farm submission (§1a).
- **Options.** (a) Run only plugins already enabled and consented on that machine and profile; refuse others by
  name. (b) Refuse all plugins without a window: safe; batch work lost. (c) A declared plugin bundle per job
  (RT1 §6 item 2): farm-ready; a new manifest and checks.
- **Default.** None recorded. R06b row U19 calls headless "Hostable with a shared qualified host resolver".
- **Blocked.** Public S1; droplet and command-line cases C25, C28. **Evidence.** One headless render with a
  consented and an unconsented fixture.

### OD-21 · Recovery after a crash or a rollback (queue 10; L-002)
- **Question.** After a crash, or after going back to an older build, what should users see of their plugin work?
- **Why now.** Old shipped builds delete or overwrite newer autosaves and recovery folders by file name (D11 §6,
  PS1). New builds must write where old builds never look, which changes where recovery appears.
- **Options.** (a) New recovery folders old builds ignore (for example FilmCraft `Recovery-v2`, D19 r2): nothing
  lost; an older build does not offer the newer recovery. (b) Shared folders with header checks: one list; R06b:
  headers "cannot protect a file still matched by a deployed old one". (c) Ask at launch when both exist.
- **Default.** (a) (D11 §6; D19 r2). Task PS2 is comparing what the artist sees.
- **Leads.** Astra votes for lanes plus stub and withholds durable writes; Fable's vote is owed (L-002).
- **Blocked.** Every durable write; P0 patches EC-N2, FC-N2, FC-N3, PC-N2. **Evidence.** PS1 T1–T3 (X8).

### OD-22 · Plugin sound under time remapping in EffectCraft (new)
- **Question.** When picture is retimed, should plugin audio follow the remap or stay uncoupled as native sound is?
- **Why now.** At 0.48 s with a doubled remap, picture lands on frame 24 but native and coupled audio differ:
  23,040 versus 46,080 samples. D13a r2 refuses coupling "pending owner choice" ("Beyond pictures").
- **Options.** (a) Keep native uncoupled sound; refuse coupling. (b) Couple audio to the remap: matches the
  picture; changes what users hear today.
- **Default.** (a) (D13a r2). **Blocked.** P7 sound reads. **Evidence.** One bounce of the cited case.

## 5. Limits

### OD-10 · The shared-tap counting rule (D11 OD10, queue 9; L-014)
- **Question.** When a GPU filter reads the same nearby pixels several times from fast shared memory, does each
  read count against the visit cap?
- **Why now.** Cap: 268,435,456 visits per step. Counting every read, a five-frame UHD 3 × 3 filter needs 373,248,000
  and search plus gather 1,907,712,000 (D13a r2). Not counting shared reads, the tiled shader fits at 144,428,400.
- **Options.** (a) Count every read, as written: simple and safe; that filter is refused or must do cheaper work.
  (b) Don't count shared reads, with "a separate bound on local computation" (D13a): fits on paper; risk of long
  GPU stalls. (c) Raise the cap: fits; other work on the GPU suffers.
- **Default.** (a), "Taps, as limits.md says"; qualify by measurement (D11; Astra D25 V8).
- **Blocked.** P7 GPU temporal profiles (K-13). **Evidence.** Time a 45-read and a 49-read shader (D38 §9 item 8).

### OD-23 · Size of code-free content packs (new)
- **Question.** May packs with no code (templates, sounds, brushes, LUTs) be larger than 512 MiB?
- **Why now.** Packages are capped at 512 MiB, a size chosen for code, so larger libraries cannot ship (D18 §5 L1).
  Sizes read on vendor pages: LUT packs and effect installers 225 MB or less; sample libraries and model tools
  28–630 GB installed; none read in between (R13c §5).
- **Options.** (a) Keep 512 MiB for everything. (b) Code-free packs up to 4 GiB with streamed checks; code
  packages stay at 512 MiB (D18 L1): most content libraries fit. (c) No cap for code-free packs: sample libraries
  fit; long installs and checks.
- **Default.** (b), proposed in D18 L1. D18 says no stream owns this limit; no lead vote found.
- **Blocked.** P8. **Evidence.** A synthetic 3 GiB pack verifies under a fixed memory ceiling (D18 L1).

### OD-24 · Model pack and memory pool for large models (D11 OD8, size part; L-018)
- **Question.** May the 4 GiB model pack and the memory pool (a quarter of RAM, 1 to 16 GiB) grow for big models?
- **Why now.** On a 16 GB Mac the pool is 4 GiB. SD 1.5 inpainting is the only generative fill model that fits on
  paper; SDXL inpainting's main network alone is 5.14 GB (D29 §1; R13c §6).
- **Options.** (a) Keep both: local fill with small models only. (b) Split packs and one model budget across
  editors (D29 change 6): larger models on larger Macs; medium kit work. (c) Raise the pool share: bigger models;
  the editor itself gets less memory.
- **Default.** Defer to P9 (D11 OD8). **Blocked.** P9 model jobs. **Evidence.** Test F-J1 on a 16 GB Mac (D29).

## 6. Formats and compatibility

### OD-1 · API 4 replaces older API 3 steps (D11 OD1, queue 1)
- **Question.** Does the new API 4 proof replace old API 3 milestone steps 1, 3, 4 and 5?
- **Why now.** The goals page still lists "Freeze and publish API 3"; the new design is built on API 4.
- **Options.** (a) Yes for the private proof, keeping every retirement test: one line of work. (b) API 3 first:
  finishes the old plan; delays the new contract.
- **Default.** (a) (queue 1; D11). **Blocked.** P1; kit wire work K-01 (P0 can start without it).

### OD-3 · Promises about files, versions and wording (D11 OD3, queue 3)
- **Question.** Approve the permission wording, file size limit, UI input policy, data compatibility, support
  windows, and how old builds treat new files?
- **Why now.** Old builds can damage newer work, and P3 cannot freeze its saved-data rows without a policy.
  Proposed versions: FilmCraft schema 23, EffectCraft schema 3, PhotoCraft manifest 2 (D11 §6).
- **Options.** (a) Conditional bump: a file's version rises only when it holds a plugin, so plugin-free files stay
  readable by old builds and other Craft apps; editing one file in two versions at once is unsupported, with a lock
  and a tested refusal. (b) Always bump: simpler; old builds can no longer open any new file. (c) Allow mixed
  versions at once: convenient; PS1 and R06b show old builds overwrite newer files.
- **Default.** (a) (D11 OD3). Wording and support windows: no recommendation yet; queue 3 asks what is unmeasured.
- **Blocked.** P0 locks (FC-N4, PC-N4), P3 data, P6 wording. **Evidence.** X8 against pinned old builds.

### OD-4 · Where shared code lives and when format numbers are reserved (D11 OD4, queue 4)
- **Question.** ADR 0003, targeted CI, a writable craft-libs destination and format number reservation: now or
  later, item by item?
- **Why now.** The critical path starts with shared code (SL-1) that needs a home. Queue 4: "An architecture choice
  grants no authority to implement or push."
- **Options.** (a) Name the craft-libs fork and codec destination now; keep the rest as later decisions. (b) Defer
  all: no pushes; the critical path waits.
- **Default.** (a) (D11). Numbers are reserved only after old-reader tests pass (D11 §6).
- **Blocked.** P1 pushes, P3 SL-1.

### OD-25 · PhotoCraft file version for plugin layers (new)
- **Question.** Move PhotoCraft to manifest 2 the first time a file holds a plugin, even a bypassed one?
- **Why now.** With manifest 1 plus an extension, an old PhotoCraft can drop fields and regenerate previews without
  noticing (D19 r2, "PC as footage"). Manifest 2 is safe, but older PhotoCraft loses editing of upgraded files and
  pinned EffectCraft loses whole and layered footage from them.
- **Options.** (a) Manifest 2 on first need; keep a separate legacy original; offer an explicit flat export for
  old apps. (b) Manifest 1 plus `$ext`: old builds still open the file; plugin data can be lost silently.
  (c) An epoch marker: finds some damage, only afterwards (D19 r2).
- **Default.** (a) (D19 r2, Astra lead pass; D40: "P4 needs PC manifest v2 and refusing prior readers").
- **Blocked.** P4; R11 wants a reader-only build first. **Evidence.** X8 with old PhotoCraft and pinned EffectCraft.

## 7. Models and licences

### OD-8 · Which model licences are acceptable (D11 OD8, licence part; queue 8; L-018)
- **Question.** Which model licences may plugins we build, test or recommend use?
- **Why now.** Read on publisher pages, eight models clearly allow commercial redistribution of weights (SAM 2.1,
  SAM 1, Whisper, RIFE, Depth Anything V2 Small, Kokoro, MI-GAN, MODNet; R13c §3). SD 1.5 inpainting passes use
  restrictions on and its card says "research purposes only"; many quality tiers are non-commercial (D29 §1).
- **Options.** (a) Only weights the publisher states are commercially usable. (b) Also "weights not stated" after a
  per-pack licence review (LaMa, Real-ESRGAN, BiRefNet and others). (c) Also research-only or non-commercial
  models for personal use: best quality; risk for users who sell their work.
- **Also open.** Face, skin and person models are "policy (people data)" (D29 T1, T3; D05a-AE014b); no rule yet.
- **Default.** Defer to P9 (D11). Astra (D33 vote 4): withhold distribution decisions.
- **Blocked.** P9; L-018. **Evidence.** R29 page check (queued); legal advice (R13c is "not legal advice").

## 8. Codecs

### OD-26 · Patent-licensed codecs inside plugins (new)
- **Question.** May plugins ship AVC, HEVC or ProRes encoders or decoders, with the author holding the licence?
- **Why now.** D18 G2: "Patents and licences fall on the author"; a plugin codec makes its author the distributor,
  and the host's licence does not pass through. AVC and HEVC are free for the first 100,000 units "to one legal
  entity in an affiliated group", then paid; Apple certifies ProRes implementations (R13c F6–F8).
- **Options.** (a) Allow, documented: authors carry the licence. (b) Only royalty-free and open formats in plugins
  (AV1, EXR, PNG and the like); patent codecs stay host-only. (c) Allow decoding only.
- **Default.** (a), D18's position. No lead vote recorded.
- **Blocked.** P9 playback decode. **Evidence.** The container hijack test (D18 G2); legal advice.

### OD-27 · Vendor format SDKs that ship as native code (new)
- **Question.** Revisit "no native plugins for third parties" so vendor formats such as Blackmagic RAW can come in?
- **Why now.** Vendor SDKs ship as native binaries, so Premiere rows PR083 (BRAW) and PR087 (Daniel2) need the
  native helper tier (D18 G2). The goals page lists third-party native plugins as a non-goal; R38 leaves the helper
  tier "undecided".
- **Options.** (a) Keep excluded: those rows stay blocked. (b) A native helper tier after native hardening (goals
  step 7): RAW formats arrive; native third-party code runs. (c) The host adds such formats itself, not as plugins.
- **Default.** (a), the standing non-goal. BRAW's redistribution terms are unverified (R13c F4); Daniel2 needs a
  licence from its vendor (R13c F5).
- **Blocked.** PR083, PR087, T-PR-006. **Evidence.** The BRAW SDK terms (recheck R2, D18 §8).

## 9. Browser builds

### OD-7 · Plug-ins in PhotoCraft's web build (D11 OD7, queue 7; L-024)
- **Question.** PhotoCraft on the web runs plug-ins today. Keep them with a browser tier, offer less, or drop them?
- **Why now.** Today's web path runs on the page thread with no cancel, and installs vanish on reload (D26 §1). No
  runtime option in the contract covers a browser.
- **Options.** (a) A browser-engine Worker per package for filters; saved results shown and marked for the rest
  (D26 §6.1). Filters stay; panels and commands (2 of 8 kinds) are lost; 4–6 weeks (estimate). (b) Keep the
  interpreter inside the app: keeps fuel; memory never shrinks; page thread. (c) Shaders only: drops today's only
  example plug-in. (d) None on the web, marked saved results: simple; breaks a documented web promise (D26-11).
- **Default.** (a) if the two-to-three-day experiment meets its rule, else (d) with the loss recorded (D26 §6.3).
- **Leads.** Astra recommends the Worker experiment and blocks removing today's path (D33 V1, D25 V10). D11 says
  "a web interpreter tier if WB1 shows parity, else a stated loss". Fable's vote is not recorded. Cross-origin
  isolation, which would bring panels back, also needs you (D26 §6.4 item 5).
- **Blocked.** PC-P8 and P6 cutover; R11 finds only 1.5 ew of slack before OD7. **Evidence.** D26 §6.3.

### OD-28 · Plugins in the other apps' browser builds (new)
- **Question.** For EffectCraft, FilmCraft and the other apps' web builds: a browser tier, or plugins refused by
  name?
- **Why now.** Every app checked ships a browser build, 12 hosts, and neither the contract (D04 §4) nor the common
  foundation (D35) mentions one (R36 §7 item 1). EffectCraft web compiles plug-ins out; FilmCraft web has none
  (D26-12).
- **Options.** (a) Refuse by name per host, marked until decided (R36 amendment 1). (b) The OD-7 tier for every
  web build: same plugins everywhere; work per host; an ABI choice before the freeze. (c) Leave it unsaid: the
  runtime section could freeze without a browser option.
- **Default.** (a) (R36; "Opposed by: None").
- **Blocked.** D04 r3 and D35 runtime placement. **Evidence.** OD-7's experiment.

## 10. Scope beyond the three editors

### OD-2 · PhotoCraft's place (D11 OD2, queue 2)
- **Question.** Design PhotoCraft fully now, then qualify it separately before any public three-editor promise?
- **Why now.** An older plan put a pure text proof second; this run designs all three editors.
- **Options.** (a) Design now, qualify in P4. (b) Later: video editors first; PhotoCraft slips, with slack until
  OD-7.
- **Default.** (a) (queue 2; D11). **Blocked.** P4.

### OD-29 · Which target lists count (new; L-023)
- **Question.** Accept RT1's corrections to the After Effects, Premiere and Photoshop lists, and run a third pass?
- **Why now.** RT1 found a sponsored source (15 AE rows drop to the weakest tier), company-level evidence behind 40
  Premiere rows, two of Photoshop's top four out of date, and missing categories: farms, live output, exporters,
  audio plugin hosting, review, hardware, colour. XPR asks you to settle scope for T-PR-010, 021, 022 and 024.
- **Options.** (a) Accept: correct AE, third pass for PS and PR, add the missing categories. Honest lists; adds
  ten capabilities (RT1 §6), several blocked by policy. (b) Correct only, no new categories. (c) Keep as is;
  coverage stays counted on weak rows.
- **Default.** No lead default yet; RT1 recommends (a). Both leads already cap any one source at 40 of 100 slots.
- **Blocked.** Crosswalk counts, GAP1, OD-12. **Evidence.** Breakers RT2 and RT3 (queued, L-023).

### OD-30 · Live plugin audio (new; L-012, L-038)
- **Question.** Should live, real-time plugin audio be designed now, and where should it run?
- **Why now.** 192 plugin calls at 128 frames and 48 kHz leave 13.9 µs each; today's 1 ms tick and 20 ms stop do
  not fit (L-038). The common foundation "leaves the choice to the owner" (D35 §9, per R36 §1).
- **Options.** (a) Guarded, in process on the audio callback: lowest latency; SoundCraft already holds the
  entitlement. (b) A helper with one declared block of latency: safer; adds latency. (c) Offline audio only.
- **Default.** None. D36a §9 asks for (a) or (b) before a freeze; L-012: "Two drafts disagree on how far live audio
  can go".
- **Blocked.** P9; SoundCraft cells 9 and 13 stay "cannot" (R36). **Evidence.** A 64-sample trace with no
  allocations (D38 §9 item 7).

## 11. The leads will decide these unless you object

- **LD1, LD2** (D11 §8): life-cycle and read cuts before K-02; saved-record cut and keys before K-09 and P3.
- **Contract revision 3**, meeting your 07:27 request for "a very simple and robust SDK": D38 proposes six ideas,
  R38 requires three changes, Astra signs the direction (D39), Fable's text is owed. Authors pay with
  over-requested pixels instead of probe rounds, narrower saved-result reuse and rewritten examples (D38).
- **Slow previews** show "Degraded" instead of switching off (D18 L2). **Working memory** per call defaults to one
  frame at the slot's layout, not 64 MiB (D18 L3). **Hardware encoding** stays a host preset (D18 G2).
- **Raw-clip sidecars**: one pick opens declared same-name siblings read-only (D18 G2; GR1-O5). **Unadopted
  generated variations** are discarded on close (D16-Q08). **Evidence standard** (D10) and votes (D25).

## 12. Already decided by you (not asked again)

Paths below are relative to `plugins-home/`.
- Undated, RULES.md 16: "Plugins have no network access until the owner decides otherwise." RULES.md 1: "No
  compatibility layer, no migration of old plugins, no "keep both"."
- 18 November 2026 (docs/goals.md): "full capability, no deferrals"; "past that, functionality and ease of use win
  over extra restriction, with third-party risk handled by warnings". Non-goals "until the owner says otherwise"
  include "Plugin network access. Native plugins for third parties." (undated).
- 3 December 2026 (STATUS.md, "Decision (owner)"): "No distribution or management work for now: no catalogue,
  store browsing, signing, manager or launcher tab. The focus is plugins installed from local `.craftplugin` files".
- 12 December 2026 (STATUS.md): "The owner restored the in-app Plugins window and a download path to the design."
  The 15 December narrowing below seems to supersede the download path; the leads should confirm.
- 15 December 2026 (docs/system/plan/design/README.md): "The owner narrowed this run to local authoring and use.
  There is no store, catalogue, marketplace, launcher, account, distribution or fleet management project here."
  "No guest networking, including local services." "Implementation, approval and publishing are separate
  decisions." "The owner wants authors to be able to build original equivalents of the workflows people use in
  After Effects, Premiere Pro and Photoshop."
- 15 December 2026, 07:27 UTC (LIMITS L-046): "The owner asked … for a very simple and robust SDK".

## 13. Raised in the documents, owned by nobody yet

- Package size, preview overruns, default span: "Three limits … that no stream owns" (D18 §5). A colleague opening
  a project without the package; bit-identical renders across machines (D16-Q05, Q06; owner column empty).
- 47 of 81 stored PhotoCraft SDK rows are native-only: "No owner yet" (LIMITS §D, D30). Version negotiation with a
  real older reader, and collaboration (R36 §7 items 3, 4).
- The older 18 owner choices (docs/system/decisions.md, "Left for the owner") are still "provisional" (STATUS.md)
  and are not reconciled with this sheet.
