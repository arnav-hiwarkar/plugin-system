# OD2 · Check of the owner decision sheet

> **Integrator note (Fable, 15 December 2026).** Task OD2, file written 08:28 UTC. Independent check of the draft
> [owner decision sheet](OD1-owner-decisions.md): keep 17 rows, reword 12, merge 1, add six; a 35-row sheet is
> proposed. Nothing has been sent to the owner. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task OD2 · Opus Medium independent review; document reading only. Under review: OD1
(`w5/OD1/OD1-owner-decisions.md`). Read: the 21 new w5 drafts and reviews named in the brief, and at plugins-home
commit 1ee6f19 `RULES.md`, `STATUS.md`, `docs/system/decisions.md`, `D16-discovery.md` and `QUALITY.md`. Not read:
QUEUE, LIMITS, D11, D38 and the design README; lines from them are quoted only as OD1 or REC1 quote them. Nothing
ran. All counts are mine unless a file is named. "Supported" means a newer draft repeats the default.

**Result.** 30 decisions: keep 17, reword 12, merge 1, drop 0. Thirteen topics added: six become new rows (OD-31
to OD-36) and seven fold into reworded rows. Proposed sheet: 35 rows. OD-5 and OD-17 move up to "Now".

## 1. The 30 decisions

Cost column: "yes" means every option names what the user gains and loses; "partly" names the gap.

| ID | Verdict | Default still supported? | Cost stated? | Change or reason |
|---|---|---|---|---|
| OD-1 | Keep | Nothing newer touches it | yes | — |
| OD-2 | Keep | Yes; D40 plans P4 for PhotoCraft | partly: (a) has no cost | Add: "(a) costs PhotoCraft design time now, before any proof" |
| OD-3 | Reword | Yes for the version bump | partly: wording and support windows have none | "Approve file versions, old-build refusal, support windows and how long pinned host-operation revisions stay available?" R41 §8 blocks D41 "until retention period for revisions and new-placement binding rule are stated" |
| OD-4 | Keep | Nothing newer | partly: (a) has no cost | Add: "(a) names a destination; no push follows" |
| OD-5 | Reword | Contested; see §3.1 | yes | "For P1 to P6, does guest code run in an interpreter, a compiled engine in a signed runner, or compiled in the editor?" REC1 row 21 marks it "Conflict"; committed D115 says compiled Wasmtime |
| OD-6 | Reword | Yes (NET1 "standing rule applies") | yes | RULES 16 already decides; the question is whether to reopen. NET1 counts 24 ranked targets waiting (AE 2, PR 16, PS 6), not OD1's 21; GAP1 counts 37 of 600 rows. Options from NET1: (a) keep, 0 rows; (b) easier manual file hand-off, about 31 rows; (c) host-brokered requests to approved destinations, about 38 rows |
| OD-7 | Keep | Yes, but the tier name conflicts; see §3.2 | yes | — |
| OD-8 | Reword | Yes (defer to P9) | partly: no custody cost | "Which model licences may plugins use, and how do weights reach the machine?" Custody is new: decisions.md O11 proposes a separate user-installed weights file; GAP1 next assignment 7 asks "a qualified offline offer or defer it"; D18 r2 lists offline model custody as unowned |
| OD-9 | Keep | Yes; every review still says "nothing ran" | yes | — |
| OD-10 | Keep | Yes; D45 defers "shared-tap exemptions" in the first release | yes | — |
| OD-11 | Keep | Yes | yes | Fix the urgency note: D11 lists it at P0 entry but says it blocks nothing |
| OD-12 | Reword | Yes | yes | Update numbers from GAP1: 30 of 600 rows have an ordinary paper route (EC 12, FC 18, PC 0), 83 need native change, 406 gaps; the first five packages could reach 229 (estimate) |
| OD-13 | Keep | Still no default | partly: (c) has no cost | T3PR asks for "a ranked decision row for VST3/AU hosting"; this is it |
| OD-14 | Keep | Yes; matches O13 | yes | — |
| OD-15 | Reword | Yes (reserved) | yes | "May plugins drive control hardware or send live picture and sound to output devices?" RT1 §6 item 3 and T3PR add NDI, SDI and HDMI output; GAP1 counts 11 controller rows as "cannot" (FC 5, PC 6) |
| OD-16 | Reword | Partly | yes | D44 replaces D18 §3: typed host edits (create, delete, move, set, set keys, rename, group, select), and D18 r2 G3 withholds guest-dependent recorded Actions in the first release. New default: "(a) plus typed host edits; recorded guest actions withheld" |
| OD-17 | Reword | Yes | yes | "When a plugin is missing, unapproved or fails, does export stop by name, and may the user choose an explicit bypass?" R13e §3 finds a colleague's document with an unapproved plugin has no stated view, bypass or PhotoCraft composite. SINK1 counts 272 output routes, 80 unbound; today 68 pass an earlier buffer and 49 pass unfiltered |
| OD-18 | Reword | Yes; R40 §7 agrees "block it initially" | yes | Add R40's two facts: the choice is "moot until change 1 lands", because PhotoCraft Rasterize already exports a saved result with no build; any later exception must exclude builds removed by revocation. See OD-35 |
| OD-19 | Keep | Nothing newer | yes | Scope of what is purged moves to OD-34 |
| OD-20 | Keep | Still no default | partly: (a) has no cost | Add: "(a) farm and command-line renders fail on machines without a consent record". NET1: network "cannot … provide headless grants on remote render nodes" |
| OD-21 | Keep | Nothing newer | yes | — |
| OD-22 | Keep | Nothing newer | yes | — |
| OD-23 | Keep | Nothing newer | yes | — |
| OD-24 | Keep | Nothing newer | yes | Maps O8 |
| OD-25 | Keep | Yes; D40 "P4 needs PC manifest v2 and refusing prior readers" | yes | — |
| OD-26 | Reword | No. D18 r2 no longer defaults to "author bears licences" | yes | "For each codec, platform and direction: a qualified host codec, a vetted vendor or local implementation, or withhold?" D18 r2 "Codec statements and owner question" also asks who holds licences and patent cover, and whether vendor binaries may be bundled. Absorbs OD-27 and exporter plugins (RT1 §6 item 4) |
| OD-27 | Merge into OD-26 | — | — | D18 r2 puts vendor SDKs (BRAW, Daniel2) inside the same per-codec question and keeps the native helper tier "undecided" |
| OD-28 | Keep | Yes; REC1 §4 item 1: no proposal answers it | yes | Wording conflict in §3.2 |
| OD-29 | Reword | Yes for (a) | yes | The Premiere third pass exists (T3PR: T4 rows 37 to 28, partner-only rows 40 to 29), still "a prioritised shortlist". New question: "Accept the After Effects corrections, the Premiere third pass, a Photoshop third pass and the missing categories?" |
| OD-30 | Reword | Yes | partly: (a) and (c) lack user cost | "Does the first release include live guest audio, and if so where does it run?" REC1 rows 3 and 20 mark both as "Conflict"; R13e §5: live audio "is policy only"; R31b keeps "deferred live blocks gated on signed runner". Default: offline audio only until P9 |

## 2. Decisions the new material raises

Each item: question; options; draft default; what waits; source.

**OD-31 · Integer and unmanaged documents (new row).** On an 8-bit, 16-bit or unmanaged document, does a float
plugin refuse, or finish with a declared rounding recipe? Options: (a) refuse before work; (b) the author allows
and the artist picks a registered integer finish once per placement; (c) convert silently. Default: (a), with (b)
offered when the author allows it (D42 §5 "Optional declared finish"; D41 "Refuse a lossy or unknown transform …
integer sink"). Cost: R41 §5 finds the first Glow "refuses on an EC default project, an 8-bit or untagged PC
document"; users must change a project setting. Waits: D41, D42, D45 write-back, R41 Glow recount, first-plugin
honesty. Sources: D42 §5, D41 "Admission and return", R41 §§4–5, D45 "Write-back and precision".

**OD-32 · Generated media (new row).** Where do plugin-made clips and stills live, in which formats, and under
what disk limits? Options: (a) project-adjacent media folder with a user volume override; (b) application cache;
(c) embed small assets in the package file. Default: (a); start with WAV, a lossless still and one qualified
editing movie per editor, H.264 only as explicit delivery; a 4 GiB shared work ceiling with per-job raise and
explicit cleanup, no orphan collector. Cost: raw UHD is 19.91 GB per 10 s (D43 §6); a cache default "would erode
transfer and make eviction dangerous". Waits: D04 r3 Job outcome, D13c, D22, P9 model jobs. Source: D43 §8.

**OD-33 · A refused whole edit (new row).** When a plugin edit is refused because the document changed, may it
be retried, or applied to a narrower scope? Options: (a) refuse whole, offer the user a fresh run; (b) automatic
retry on the new revision; (c) apply the parts still valid. Default: (a), "Never remap or retry implicitly";
"A narrower grant cannot silently shrink a batch" (D44). Cost: (a) loses the run's work on any unrelated edit
or undo; (b) and (c) can apply edits the user never reviewed. Waits: D04 §1 r3, D18 §3, D15. Source: D44
"Decision for revision 3", "Reading and approval", amendment to D04 §1.

**OD-34 · Cutover scope (new row).** Which existing in-editor paths count as plugin systems to purge, and which
stay as host features gated while a plugin is placed? Options: (a) purge loaders and the legacy effect helper;
keep automation, MCP, command-line and Blender routes as host features that refuse while an affected placement
exists; (b) purge every script and automation route; (c) keep all until P6. Default by my reading: (a), from
RULES 1 ("its script/ScriptUI plugin paths where they act as a plugin system") and R07b required change 2.
Waits: P2 entry (R07b), SINK1's 80 unbound routes, GAP1's 9 EC script and bridge exclusions. Not reversible
once code is purged. Sources: SINK1 "Uncovered routes", R07b §8, GAP1 "What stays excluded", RULES.md:8–13.

**OD-35 · Baking a saved result into pixels (new row).** May Rasterize, Convert to Layers or similar turn a
plugin's saved result into ordinary pixels? Options: (a) only through a checked read while the exact build is
present and allowed; (b) always, as today; (c) never. Default: (a), R40 change 1 ("Checked access as the only
access") and its "way out … an explicit adopt as pixels made while A is present and authorized". Cost: (a)
blocks baking after the plugin is gone; (b) exports stale or swapped results with no label. Waits: PC-P2, the
OD-18 exception, D20 and D22 text. Source: R40 §§0, 7.

**OD-36 · The download path (new row).** See §3.3.

**Folded into reworded rows.** Exporting saved renditions: OD-18 plus OD-35. Codec and licence responsibility
per codec: OD-26. Live guest audio in the first release: OD-30. Model licences and custody: OD-8. Target list
corrections: OD-29. Live output devices: OD-15. A colleague's document without the plugin: OD-17 (also
D16 §4 question 5 and REC1 §4 item 7).

**Lead questions, not owner rows** (listed so they are not lost): editor updates refuse valid guest results
(R40 §0, split the tuple); suspension "per digest per editor session" lets one foreign document disable a plugin
(R13e §5); a panel extension surface or an explicit refusal (R07b §6); revoke order for committed jobs (R13e §4);
D41's 26 operations are added under O17's default, "The lead adds operations inside the standing rules".

## 3. Stale or conflicting statements

### 3.1 Runner against an open runtime choice

- decisions.md:134 (D115, review passes up to 13 December): "All ordinary desktop Wasm uses guarded Wasmtime with
  epochs, including pixel kernels, offline audio and author tools."
- STATUS.md:328 (12 December): "propose a dedicated kit, Wasmtime for desktop, wasmi for browser workers and strict
  replay, and isolated native helpers only after platform qualification."
- Not in my read set, quoted by OD1 and REC1 row 21: QUEUE item 5 "Both leads recommend the runner"; LIMITS L-007
  "the runtime choice stays open"; D38 amendment 10 "the interpreter in process for bodies and session functions,
  the runner as the kernel speed tier".
- Newer: the 15 December drafts (D38, D11 OD5, QUEUE). Both committed lines are older and name a compiled engine.
- **Question.** For P1 to P6, should guest code run in an interpreter inside the editor, compiled in a separately
  signed runner, or compiled inside the editor as D115 says, and which of these lines is retired?

### 3.2 Browser tier wording

- STATUS.md:328 (12 December): "wasmi for browser workers and strict replay".
- decisions.md:179 (D160, pass 15, by 13 December): "No ordinary wasmi fallback or live worklet offer."
- STATUS.md:242–243 (pass 15): "Withhold live web DSP and native helpers pending independent evidence."
- OD1's OD-7 default is "a browser-engine Worker per package"; D11 (quoted by OD1) says "a web interpreter tier if
  WB1 shows parity".
- Newer: D160 over STATUS.md:328; the 15 December drafts over both.
- **Question.** In PhotoCraft's web build, do plugins run on the browser's own engine in a Worker, in a bundled
  interpreter, or not at all, and does D160's "no ordinary wasmi fallback" still stand?

### 3.3 Download path against local only

- STATUS.md:327 (12 December): "The owner restored the in-app Plugins window and a download path to the design.
  Start with local files, then allow explicit host downloads through the same verifier."
- decisions.md:180 (D161, by 13 December): "A host download requests a copy only."
- STATUS.md:14 (15 December): "Local packages only." STATUS.md:17: "No implementation, distribution work,
  publication or approval of ADR 0003 is implied."
- OD1 quotes the 15 December design README: "There is no store, catalogue, marketplace, launcher, account,
  distribution or fleet management project here."
- Newer: 15 December. Neither line says the download path is withdrawn.
- **Question.** Is the host download path withdrawn, or only out of this design run, and does the in-app Plugins
  window stay in scope?

## 4. The older 18 owner choices (decisions.md "Left for the owner", lines 227–252)

STATUS.md:297 says they "remain provisional". Two parts are settled for now by committed owner text.

| Old | Topic | Result |
|---|---|---|
| O1 | Online proofing in WordCraft, live data in GridCraft | Settled for now: RULES.md:46 "Plugins have no network access until the owner decides otherwise." Outside the three editors; reopen only through OD-6 |
| O2 | SDK and kind support windows | OD-3 |
| O3 | Publishing SDK crates to crates.io | Settled for now: STATUS.md:334 "No distribution or management work for now" |
| O4 | Script tier language | OD-16 |
| O5 | Debug symbols in packages | Orphaned. Packaging detail; a lead call |
| O6 | No lifetime cap for checkpointing Jobs | Orphaned. Nearest is OD-32 limits; no row |
| O7 | Own data and frames without a consent family | Orphaned. Consent policy; nearest OD-20 |
| O8 | Larger memory, device, blob and store defaults | OD-24 (pool); OD-23 (packs) |
| O9 | Uncapped picked file size | Orphaned. Nearest OD-32 disk limits |
| O10 | Saved folder locations | Orphaned. Nearest OD-32 location |
| O11 | Model weights as a separate file | OD-8 (custody) |
| O12 | Network, local-service and device phases | Network part settled (RULES.md:46); devices OD-15; local services OD-6 |
| O13 | Offline licence files | OD-14 |
| O14 | Native helpers with more memory and workers | OD-26 (helper tier) and OD-5 |
| O15 | "Edit in" external programs | OD-16 option (a) |
| O16 | Consent wording for people-derived data | OD-8 "Also open"; wording in OD-3 |
| O17 | Does every new public operation need the owner | Orphaned. D41 relies on its default; add one line to §11 of the sheet |
| O18 | Auto-bypass of late live audio | OD-30 |

Totals: 10 mapped (O12 partly settled), 2 settled for now (O1, O3), 6 orphaned (O5, O6, O7, O9, O10, O17; D41
relies on O17's default). Proposed: list the six orphans under "The leads will decide these unless you object".

## 5. Priority: the five that unblock the most

Counts are of chapters, drafts or queue rows that cite the decision as a gate, by my reading.

1. **OD-9, measurement authority.** Blocks P0 exit and experiments X1a to X8 (9 named in OD1), and therefore every
   "expressible on paper" grade in all 21 new files. Silent: the design assumes yes for P0 to P2 without pushes;
   safe to reverse.
2. **OD-17, missing or failing plugin at export.** Blocks X7, R06b's public S1, R13e change 2, SINK1's 80 unbound
   routes, D40's "earliest blocked exit … P0" (5). Silent: refuse by name; safe to reverse before any public build,
   costly after users rely on either behaviour.
3. **OD-31, integer and unmanaged documents.** Blocks D41, D42 §5, D45 write-back, R41's Glow recount and the
   first-plugin walk in D04 r3 (5). Silent: refuse, finish only when author and artist opt in; safe to reverse,
   since adding a finish later breaks no saved file.
4. **OD-5, where guest code runs.** REC1 row 21 lists D04 §4, D13b §§1, 2, 7, 9 and L-007; R13e and R31b add the
   runner worker count and live blocks (7). Silent: interpreter for P1 to P6; safe to reverse until P7, but the
   committed D115 says otherwise, so silence leaves two answers in force.
5. **OD-29, target lists.** Blocks XAE, XPR, XPS, GAP1, NET1 counts and OD-12 (6). Silent: the lists stay as they
   are and every count rests on rows RT1 calls weak; safe to reverse, but each later change reruns six counts.

Next in line: OD-21 (every durable write; four P0 patches) and OD-3 (P0 locks, P3 data). Both are hard to reverse
once files ship.

## 6. Proposed final sheet (35 rows)

| ID | Question | Default | Blocks | Reversible later |
|---|---|---|---|---|
| OD-9 | May the team run installed editors and make signed measurement builds? | Yes for P0–P2, no pushes | All evidence; P0 exit; X1a–X8 | yes |
| OD-36 | Is the host download path withdrawn, and does the Plugins window stay in scope? | Local files only this run | Scope of D04 r3, UI chapters | yes |
| OD-29 | Accept AE corrections, the PR third pass, a PS third pass and missing categories? | Accept (RT1) | Crosswalks, GAP1, NET1, OD-12 | yes |
| OD-28 | Other apps' web builds: browser tier or plugins refused by name? | Refuse by name per host | D04 r3, D35 runtime | yes |
| OD-31 | On 8-bit or unmanaged documents, refuse or finish with a declared rounding? | Refuse; opt-in finish per placement | D41, D42, D45, first plugin | yes |
| OD-5 | Guest code for P1–P6: interpreter, signed runner, or compiled in the editor? | Interpreter; decide after X1 | D04 §4, D13b, L-007, P7 | yes |
| OD-17 | Missing, unapproved or failing plugin: stop export by name; allow explicit bypass? | Refuse by name; bypass is a native edit | X7, public S1, SINK1 routes | yes |
| OD-1 | Does the API 4 proof replace old API 3 steps 1, 3, 4, 5? | Yes, keep retirement tests | P1, K-01 | yes |
| OD-3 | Approve file versions, old-build refusal, support windows and operation revision retention? | Conditional bump; mixed versions locked | P0 locks, P3, D41 pins | no |
| OD-4 | Name the shared-code destination now; reserve format numbers later? | Name craft-libs destination now | P1, SL-1 | yes |
| OD-11 | Forward native fixes upstream yourself, or keep them in our forks? | You forward P0 fixes | P0 entry | yes |
| OD-21 | After a crash or rollback, where does plugin recovery live? | New folders old builds ignore | Durable writes; 4 P0 patches | no |
| OD-33 | May a refused whole edit be retried or applied to a narrower scope? | No; offer a fresh run | D04 §1, D18 §3, D15 | yes |
| OD-34 | Which existing in-editor paths are purged at cutover, which stay gated? | Purge loaders and helper; gate automation | P2 entry, P6 | no |
| OD-35 | May Rasterize and similar bake a saved plugin result into pixels? | Only checked, exact build present | PC-P2, OD-18 | yes |
| OD-2 | Design PhotoCraft fully now, qualify it separately in P4? | Yes | P4 | yes |
| OD-6 | Reopen the no-network rule: manual hand-off, brokered requests, or keep? | Keep (RULES 16) | 24 ranked targets; P9 | yes |
| OD-7 | PhotoCraft web plug-ins: Worker tier, interpreter, or stated loss? | Worker if test passes, else loss | PC-P8, P6 | yes |
| OD-8 | Which model licences, and how do weights reach the machine? | Defer to P9; separate weights file | P9 model jobs | yes |
| OD-10 | Do repeated GPU shared-memory reads count against the visit cap? | Count every read | P7 temporal | yes |
| OD-12 | What may the first release promise while most rows lack a route? | Hold until P5 passes in all three | P6 | no |
| OD-13 | Host VST3, AU and CLAP plugins, or exclude them in writing? | None; gap by omission | Audio rows, L-012 | yes |
| OD-14 | Licence checks online, or only offline licence files? | Offline files only | Commercial authors | yes |
| OD-15 | May plugins use control hardware or live output devices? | Reserved, refused | 11 cannot rows; P8 | yes |
| OD-16 | May plugins run scripts or link to other apps? | No; typed host edits; manual round trip | P8; AE077–AE088 | yes |
| OD-18 | Export a labelled saved result when the exact build is gone? | Block; never after revocation | P5, P7 exceptions | yes |
| OD-19 | At cutover, may an old plugin block rendering until the user acts? | Yes (R06b walk) | P6 | no |
| OD-20 | With no window, which plugins run and who consented? | None recorded | Public S1; farm rows | yes |
| OD-22 | Should plugin audio follow time remapping in EffectCraft? | No; uncoupled like native | P7 sound | yes |
| OD-23 | May code-free content packs exceed 512 MiB? | Up to 4 GiB | P8 | yes |
| OD-24 | May the model pack and memory pool grow for large models? | Defer to P9 | P9 | yes |
| OD-25 | Move PhotoCraft to manifest 2 when a file first holds a plugin? | Yes, keep a legacy original | P4 | no |
| OD-26 | Per codec: host codec, vetted vendor code, or withhold; who holds licences? | Withhold until qualified (my reading) | P9 decode; PR083, PR087 | yes |
| OD-30 | Live guest audio in the first release, and where does it run? | Offline audio only until P9 | P9; SoundCraft cells | yes |
| OD-32 | Where do generated clips live, which formats, what disk limits? | Project folder; WAV, lossless, one movie; 4 GiB | D04 r3 Job, D13c, P9 | yes |

Order: the first seven are "Now", rows 8 to 15 block the first build, the rest can wait. OD-26's default is my
reading: D18 r2 states no pick and keeps vendor and helper routes "undecided".

## 7. Limits of this check

- I did not read QUEUE, LIMITS, D11, D38, D04 r3 or the design README; their lines appear only as OD1, REC1 or
  the drafts quote them. A recheck should confirm §3.1's QUEUE and LIMITS quotes at their source.
- The committed D16 has no "Q05" to "Q08" labels; OD1's D16-Q citations match §4 questions 5 to 8.
- Chapter counts in §5 are my tally of gates named in the read files, not a dependency graph.
