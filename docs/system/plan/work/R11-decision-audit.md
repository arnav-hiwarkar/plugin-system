# R11 · Decision audit of the entry point

Reviewer R11 (Claude Opus 5.5, high), 2026-12-13, 14:47–14:58 UTC (`date -u`). Read-only. No builds, no commits.

**Basis.** plugins-home `230966f`. The README decision rows (lines 22–50) are unchanged from `eae346b`, where this
review started. Chapter line numbers are at `230966f`. K3's edits landed as `1a27711` and `395fa8a` while this review
ran. Every chapter finding below was rechecked at `230966f`. Kit evidence is at `plugins-craft-extensions` `7c9c70be34e1`
(`git --no-lazy-fetch show`). The serde_json evidence comes from the local Cargo registry copy of serde_json 1.0.157.
Tags: `source`, `paper`, `measured`, `hypothesis`.

**Answer.** Most rows hold together, and their numbers match the work files. Three problems change decisions:

- X61's SafeRust rule, as the engine chapter states it, rules out the JSON reader every first-kit install needs.
- X57's E2 test cannot fail at E2.
- X57's promise that "licence expiry withdraws only named features" contradicts the licence section's own stop rule.

X60's chapters already answer owner question 6 ("no undo") before the owner has. X58, X55 and Q17 reach no gate.
X46's Kit check is missing from the Kit gate. The adapter chapter still prints the FilmCraft size that X7 replaced.

## Row-by-row check

| Row | Chapters carry it? | Numbers in cited work | Conflicts found | Verdict |
|---|---|---|---|---|
| X3 | Yes: engine.md:663, :769, :2418 | W09-runtime.md:53–54: 7.01% on demand, 3.59% pool. Match | none | holds |
| X4 | Yes: engine.md:2074, :2205, :2444 | W09-runtime.md:97–98: 14.793× and 7.088× (README "7–15×"). Match | none | holds |
| X5 | Not in chapters; LEDGER:256 sends it to P5 wording | O1 not reopened | none | pending P5 (low) |
| X9 | compute.md:316 (host-native topology; `Plan` is the request) | — | Q17 has no gate (F5) | partly carried |
| X10 | compute.md:455, engine.md:656, :2177 | B2-runtime.md:11: +126.6%. Match | engine.md:2177 promises more than B2 measured (F12) | holds, evidence gap |
| X12 | adapter.md:1842, roadmap.md:6 (4 + 18 = 22) | W01-census.md:15: 22 IDs | none | holds |
| X23 | compute.md:157, :865, :1533; roadmap E4 | S2:41: 1.707× tiled, 1.094× fused; B2:80: 1,039 px. Match | none | holds |
| X33 | ui.md consent sheet; roadmap Trust row (roadmap.md:71) | — | none | holds |
| X40 | joins validator (not rerun) | — | none | not rerun |
| X43 | ui.md:2319–2324, as an open item | — | missing from the blocked capabilities (F8); "Finder query" in README vs "host Filter" in ui.md (F11) | carried as open |
| X42 | Proposed only; sdk.md:716–721 still unconstrained, as expected | — | none | proposed |
| D1 | roadmap.md:3–6 order; decisions.md:198 keeps D179 | D1-core.md:598–599: 20 tests; S2:63: one failing added test | LEDGER:122 still lists the D179 amendment (F11); conflicts with X61 (F1) and X57 (F2) | holds with F1, F2 |
| X7 | No: adapter.md:1864–1865 still prints FC L2 = 2,170 | S2:34: 2,260 / 2,515. Match | F7 | not carried |
| X46 | Install off: permissions.md:14. The Kit check is absent from roadmap.md:68 | 7c9c70be34e1 store.rs:200–202. Match | F6 | not carried |
| X47 | document-api.md:81–84; persistence.md:546–582 | — | none | holds |
| X48 | rejected; nothing to carry | — | none | holds |
| X49 | §11 is now permissions.md:1536–1560; the cited 1493–1518 is the licence section | — | stale lines (F11) | holds, wording |
| X54 | joins/README; README:129–135 | R6 58/100, R7 6/30, R8a 8/44, R8b 13/40, R9 6/30, R10 14/20 and κ 0.45. All match | README:43 vs :131; counts at :71–75 (F10) | holds, wording |
| X55 | No roadmap or app-plan step | — | F5 | not carried |
| X57 | permissions.md:1521–1525; roadmap.md:73, :144–149 | Kit: index.rs:123 is `expires_at <= now`. Match | F2, F3, F4 | conflicts |
| X58 | No: roadmap.md:298 and apps/materialcraft.md have no save, reopen and rewire test | C4:19: 1,373/2,604 and 73/100. Match | F5 | not carried |
| X60 | permissions.md:1335–1352; engine.md:466, :507, :518, :529; ui.md:1421, :1439; roadmap.md:127–149 | — | F4; README text "without a mechanism" is now stale | conflicts with Q6 |
| X61 | engine.md:422–436; compute.md (`decode_image`, `cx.fonts`); roadmap.md:112–125 | M2-runtime.md:6: 1.393× and 2.142×. Match | F1, F8 | conflicts |
| X62 | apps/anicraft.md:208–210 | S6:49–51: two tools by two authors, not six by five | wording (F11) | holds, wording |
| Q16 | persistence.md:5, :541, :1644–1668 | Q1A:5: the design is a hypothesis; only the isolated experiment is measured | RULES 3 (F9) | holds, owner call |

## Decision-changing observation: X61 against D1's first kit

**Both cannot hold as written.**

- X61 as carried (engine.md:431) allows a `SafeRust` reader only with "No unsafe code in the decoder or its
  transitive decoding dependencies". Engine.md:433–434 withholds every other reader.
- D1's first kit must read `plugin.json` at every install (engine.md:443, "parse it strictly") and must decode
  `asset.preset` (D1; roadmap.md:73 "Enable only the preset").
- The clean kit parses with serde_json (`7c9c70be34e1` `crates/ext-core/Cargo.toml:15`).
- serde_json 1.0.157 has `unsafe` on its decode path: `src/read.rs:500`, `:779` (`from_utf8_unchecked`) and `:1072`.
  Its dependency memchr 2.8.4 has 340 lines containing `unsafe` (`measured`, grep of the local registry).
- So every install in the first kit would need one of two things: a new hand-written JSON parser with no unsafe
  code, or a host-shipped Wasm (`Confined`) reader on every install and inspect.

The three statements of X61 disagree with each other:

- README:48 says "safe Rust under fuzzing".
- engine.md:431 says no unsafe code anywhere in the transitive dependencies.
- roadmap.md:118–119 fails a build only if "its dependency closure reintroduces an unsafe byte cast".

**X61's engine wording should yield to the roadmap's narrower test.** X61's evidence (N3, and M2 at 1.39–2.14×) is
about native image, font and model decoders reached by package bytes. It is not about a reviewed pure-Rust JSON
parser. A bespoke parser would be a new and untested decoder, which is the risk X61 exists to reduce. The roadmap
form is enforceable today with `#![forbid(unsafe_code)]` plus an allowlist check. See R1.

## Findings, ranked

| # | Rating | Finding | Side A | Side B |
|---|---|---|---|---|
| F1 | conflict | X61's SafeRust rule excludes the first kit's JSON readers. The three statements of the rule differ (see above) | engine.md:431, :433–434 | engine.md:443; roadmap.md:118–119; README:48; 7c9c70be34e1 ext-core/Cargo.toml:15; serde_json 1.0.157 read.rs:500, :779, :1072 |
| F2 | evidence gap | X57's E2 test cannot fail at E2 (detail below) | README:45 "Tested at E2"; roadmap.md:73 | roadmap.md:73 "Enable only the preset at L0"; permissions.md:1512; roadmap.md:414; 00-spine.md:76–77; tooling.md:1861; decisions.md:247, :250; roadmap.md:394 |
| F3 | conflict | "Licence expiry withdraws only named features", but at expiry the licence section stops unadmitted output and requires an explicit retry, even for runs that use no licensed feature (detail below) | README:45; permissions.md:1523–1524 | permissions.md:1513–1518; roadmap.md:144–145 |
| F4 | conflict | Owner question 6 (may a user undo Block this build) is open, but every chapter already answers no. The state line also implies a block can end, and nothing says what a lifted block would restore (detail below) | README:99 | permissions.md:1275, :1349–1350; engine.md:507, :518; ui.md:1439; roadmap.md:132–133; permissions.md:1237, :1333 |
| F5 | not carried | X58's save, reopen and rewire test, X55's Mosaic fixes and the Q17 runtime test (which decides X9's Recipe) appear in no gate or app plan. TextureCraft is told to "reuse MaterialCraft's node after its proof" with no identity test | README:29, :44, :46; C4:35; LEDGER:247 | roadmap.md:298–299; apps/materialcraft.md; apps/texturecraft.md (grep: no hit for rewire, port binding, ID-based fill, Q17 or X58) |
| F6 | not carried | The Kit gate has no X46 check. X46's evidence sits in `ext-store`, a crate API 4 drops, so the check must target the new host store. The ledger's "no test harness can activate" clashes with the chapter's test-host synthetic decisions (detail below) | README:39; LEDGER:297 | roadmap.md:68; 00-spine.md:76–77; permissions.md:1246 |
| F7 | not carried | adapter.md still prints D1's FC L2 of 2,170, which S2 replaced with 2,515. The prose claims both video hosts exceed the cap at L2, and the table shows neither doing so. S2's sizing predates X60's four check sites, X61 adapter routing (roadmap.md:113–116) and X35's new `Plugin(PlaceId)` | README:38; S2:34, :37 | adapter.md:1855–1858, :1864–1865; README:84; BM1:12 |
| F8 | not carried | The blocked-capabilities table lists the no-network loss only. Rule K withholds direct typing in more than ten controls, and S3 says a host filter "cannot cover arbitrary guest-computed rows or custom search". X61 withholds every unregistered decoder, including native and hardware fallbacks. BM1 says a lost capability blocks retirement | README:52–60 | ui.md:2319–2324; S3:186–187; engine.md:433–434; BM1:12; RULES.md:2 |
| F9 | conflict (RULES) | Q16 puts the shared codec in craft-libs with no kit dependency. RULES 3 puts everything not specific to one app in the kit. No owner record exists in decisions.md | README:50; persistence.md:1644–1668; roadmap.md:14 | RULES.md:3 |
| F10 | evidence gap | The entry point quotes buildable counts (41, 42 and 35 of 100) from acceptance cells that X54 calls drafts. R10 measured 35–65% of sampled cells wrong, and class b (a passing check that relies on a missing feature) inflates "buildable". The X54 row says only VectorCraft passed, while README:131 says VectorCraft and DeckCraft | README:43, :71–75 | README:131; R10:1–5; R9:1 |
| F11 | wording | Six wording issues (listed below) | README:42, :47, :49, :45, :35; LEDGER:122 | permissions.md:1536; S6:8–9; kinds.md:252; ui.md:2321 |
| F12 | evidence gap (low) | engine.md promises finite bit equality "across qualified machines, OSes". B2 measured one machine and says cross-target replay still needs a run on another architecture. kinds.md:415's two-machine test is the right gate | engine.md:2177 | B2-runtime.md:12 |

**F2 detail.** At E2 only a code-free preset is enabled (roadmap.md:73), and `cx.entitlement` reaches only
`SessionCx`, `PlanCx` and `PrepareCx` (permissions.md:1512). Catalogue and signing are outside the rollout
(roadmap.md:414, 00-spine.md:76–77, tooling.md:1861). The chapters give the author key no expiry, and platform
certificates apply to native code only (native.md:715). A host that ignores licences entirely passes. Licensing
itself is still owner item O13, and O17 routes licensing to the owner (decisions.md:247, :250; roadmap.md:394 "If O13
is adopted"). Yet X57 is marked "decided by the lead" (LEDGER:308).

**F3 detail.** An export of free output that crosses midnight UTC on the expiry date stops, and the user must retry
it. Roadmap.md:144–145 tests only warm results across expiry, not a run in flight.

**F4 detail.** permissions.md:1275 reads "Blocked while the content digest is withdrawn", which implies the block can
end. If it can, nothing says whether the decisions the block left in place come back (permissions.md:1237, :1333).

**F6 detail.** The check would also pass on a store that can never activate anything. The ledger's X46 text says "no
… test harness … can make an entry active". The chapter says "Only a test host can provision synthetic decisions"
(permissions.md:1246).

**F11 detail.**

1. X49 cites permissions.md:1493–1518. §11 now starts at :1536.
2. The X60 row says the chapters have no mechanism. They now do, at permissions.md:1335–1352.
3. The X62 row says "not SDK surface". S6:8–9 makes the bake an `app.anicraft` operation that a plugin command may
   call, which is single-host offer surface (kinds.md:252). The ledger's "six tools from five authors" is two by two
   (S6:49–51).
4. X57 says an out-of-date catalogue "blocks" refresh, which collides with X60's Blocked state.
5. LEDGER:122 keeps "D179 amendment" in Decision C, while README:37 keeps D179 unamended.
6. The X43 row says "host-owned Finder query". ui.md:2321 says "host Filter".

## Hard counterexample: one build through install, block, expiry, unblock and reinstall

Build B has digest d and package id p. It is installed from file slot S into EffectCraft profile P. Licence L names
feature `hq`, expires 2026-12-31 and is bound to installation code C1.

| Step | What the chapters say happens | Source | Problem |
|---|---|---|---|
| 1 Install | Installed (off). Grant key (d, entry, ec, P) is empty | permissions.md:14, :30; engine.md:507–529 | The clean kit enables it for every named app (7c9c70be34e1 store.rs:200–202). F6 |
| 2 Enable and add L | Active with `Licensed{hq}`. L is selected for this installation | permissions.md:1500, :1508–1513 | none |
| 3 Block d | Blocked across installations, slots and profiles. Retire contexts. Decisions are not deleted | permissions.md:1335–1347; engine.md:466, :518 | Standing choices remain stored (permissions.md:1237) |
| 4 Expiry passes | The generation changes. Dependent state is retired. The block is unchanged | permissions.md:1513–1518, :1521–1525; roadmap.md:149 | Consistent. Had the entry not been blocked, a free export in flight would stop (F3) |
| 5 Unblock | **Undefined.** Nothing clears the block. The state diagrams have no exit | permissions.md:1349–1350; engine.md:518; ui.md:1439; roadmap.md:132–133 | Owner question 6 is open (F4). If an unblock is added, the stored decision from step 2 would revive the entry with no consent sheet. No rule forbids that |
| 6 Remove | Removal works. The block is kept. Uninstall deletes the installation's decisions and private data | engine.md:529; permissions.md:1238–1239 | none |
| 7 Reinstall the same file | Blocked again ("including a prior block at reinstall"). A new installation identity; prior grants cannot reappear | engine.md:518; permissions.md:1333 | If the block were lifted: the entry is Installed (off) and must be approved again. L is no longer selected (selection is per installation, :1500). Even an unexpired L would fail, because C1 belongs to the removed installation (:1508–1509). No rule tells the user. Expiry did not cause this, so X57 itself holds, but X60's "remove and reinstall" path silently costs the licence |

The X57 promise survives the walk. Two gaps remain: an unblock that is undefined and would revive old consent
(step 5), and licence loss on reinstall that nothing reports (step 7).

## Replacement texts (10)

**R1 · engine.md:431 (SafeRust row).** "`SafeRust`: the decoder crate is `#![forbid(unsafe_code)]`, no unsafe byte
cast is reachable from input bytes, and every transitive decoding dependency is on the kit's pinned, reviewed
allowlist. Run its bounded fuzz target in CI." Then add to README:48: "SafeRust means the decoder forbids unsafe and
its dependencies are on a reviewed allowlist (engine §3.4)."

**R2 · README:45, X57 row, last sentence.** "The first kit has no catalogue, signing or expiring key on the activation
path (00-spine.md:76–77). Prove that at Kit by a dependency-closure check. Test licence expiry at the first gate where
a guest reads `cx.entitlement`, and only if the owner adopts O13. The lead decided the expiry rule; licensing itself
stays an owner question (O13, O17)."

**R3 · permissions.md:1517–1518.** Replace "A final run cannot mix states. Stop unadmitted output and restart under the
new state on explicit retry." with "A final run keeps the entitlement pinned at its admission until it ends. The new
state applies from the next admission. A run never mixes states."

**R4 · permissions.md:1349–1350, after "cannot clear the decision".** "Until the owner answers whether a block can be
undone (plan README, question 6), there is no unblock. If one is added, it returns the entry to Installed (off) with
no prior decision, exactly as a reinstall would. Stored choices never revive." Also change permissions.md:1275 to
"Any installed state → Blocked (this digest is blocked locally)".

**R5 · roadmap.md:298, MaterialCraft gate column.** Add: "Run the Q17 Mosaic test. Then save one code-free graph asset,
close, reopen and rewire one compatible input; require the same node and port IDs and a changed output (X58). Retain
the MaterialCraft worker across linked requests and bind TextureCraft fills by ID (X55)." Add to roadmap.md:299:
"Require the same output identity across a linked fill."

**R6 · roadmap.md:68, Kit row, append.** "X46: in the new host store, a file install is Off in every app it names.
Only an approval through the activation boundary, or synthetic decisions built by the test-host crate, can make an
entry Active. Production builds cannot construct those decisions. A store that cannot activate an approved entry
fails." Change LEDGER:297's "test harness" to "test harness outside the test-host crate".

**R7 · adapter.md:1855–1858.** "S2's recount (plan/work/S2-core-challenge.md:34) sizes desktop L2 with shared helpers
and a 200-line allowance at about 2,260 lines for EffectCraft and 2,515 for FilmCraft, 15 over `adapter.lines`.
These are hypotheses. FilmCraft's counted adapter is a proof requirement at F5. Put X60's block checks and X61's
decoder routing in kit helpers so that they add no handwritten adapter lines." Update the FilmCraft L2 cell at :1865
to "2,170 (D1) / 2,515 (S2)".

**R8 · README:52–60, new row.** "Direct key, text and IME input in plugin panels; unregistered decoders | X43 Rule K
(ui.md:2319–2324) and X61 (engine §3.4) withhold them; a host filter cannot express guest-computed search (S3).
Count the affected rows in each host's join before its retirement, as for X36 | Owner (Q5) and each host package."

**R9 · README owner questions, new item 8.** "Q16 and adapter §9: the shared preservation codec goes in craft-libs with
no kit dependency, while RULES 3 puts everything not specific to one app in the kit. Approve the exception, or move
the codec into the kit."

**R10 · permissions.md, after :1509.** "A licence selection and an installation code belong to one installation.
Remove and reinstall drop the selection, and a bound licence needs a new file. The Plugins window says so before
removal, including the removal of a blocked build."

## What I could not verify

- Whether the kit will keep serde_json. Only the clean pin's `ext-core/Cargo.toml:15` was read. memchr's count of 340
  lines containing `unsafe` is a plain grep, not an audit.
- I did not rerun `xtask joins` or `seams` (X40), and did not rerun the D1 stub. I did not check whether S2's failing
  `required_sibling_off_blocks_dependent_output` was later fixed.
- I did not reopen the N3, O1 or W01 primary sources beyond the lines cited. I did not reread the Mozilla 2019
  account (I read ecosystem-failures.md:278–283 only).
- I recounted none of the join counts behind README:71–75 (41, 42, 35).
- The adapter line figures are paper arithmetic from S2. Nothing measures them.
- At 14:58 UTC README.md had an uncommitted edit to the second-track "More apps" row only, and apps/soundcraft.md had
  an uncommitted edit. Neither touches a decision row or a cited chapter line.
