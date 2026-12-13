# Check of api-evolution.md

13 December 2026 · Independent check of [api-evolution.md](../api-evolution.md) · Read-only, nothing built or run

This is a check of research, not a plan of record.

## 1 Verdict on the research file

1. Trust the product facts. Of 38 claims checked across all 19 cases, 31 are confirmed and none is wrong.
   Seven sit on pages that refused automated reads. Search excerpts of those same pages agree with the file.
2. Two cases are out of date, and they matter. Apple has announced that macOS 27 is the last release with
   Rosetta for ordinary Intel apps. Steinberg now says VST 2 is unsupported in Cubase 16. Cases 07, 11, 12 and
   13 call the translation route or the removal "unverified". The public record now dates both.
3. Trust the design audit with three corrections. Of 26 design statements checked, 22 hold and four are wrong:
   the native helper is already verified before its load barrier, and three section citations point at the
   wrong part of a chapter (§3 below).
4. The audit missed design text that already covers several rules. Persistence §3, kinds §8.1 and tooling §11
   already freeze retired IDs, choice tokens, defaults, version classes and proposal handling. Four rules restate
   them.
5. Rules: keep 5, amend 11, drop 2. The strongest are R03, R08, R09, R10, R11 and R14. Each closes a gap the
   design text really has. R04 and R05 add nothing the chapters do not already require.
6. The support windows are partly backed. The 24-month execution overlap matches Steinberg's forecast and Adobe's
   two-year minimum. The SDK window of two minors and 12 months comes from O2, and no case backs it.

## 2 Product facts checked

Method: each cited page opened on 13 December 2026. Where the site refused an automated read (HTTP 403), I ran a
site-restricted web search and read the publisher's own excerpt. Those rows stay Unreachable, with the excerpt
noted. No query named our project or people.

| # | Case | Claim in the file | Verdict | What the source says |
|---|---|---|---|---|
| 1 | 01 | Warnings on pre-release channels from June 2024 | Confirmed | Timeline: 3 June 2024 on Beta, Dev and Canary |
| 2 | 01 | By July 2025 users on 138 could not turn V2 back on | Confirmed | 24 July 2025, disabled everywhere; 138 users cannot re-enable |
| 3 | 01 | Policy could extend use through 138 | Confirmed | Policy key works through 138 and is removed in 139 |
| 4 | 01 | Store removal on 31 August 2026 | Confirmed | Remaining V2 items removed from the store that day |
| 5 | 01 | Transition paused after feedback; filter limits raised | Confirmed | Paused the previous December; more generous rule limits |
| 6 | 01 | Update disabled pending acceptance; combinations hide warnings | Confirmed | `tabs` warning hidden when `<all_urls>` is also requested |
| 7 | 02 | Early post said August 2018; later notice 5 September 2018 | Confirmed | 2017 post: "ends on August 2018"; 2018 post: 5 September |
| 8 | 02 | ESR 60 has no override; listings go in October | Confirmed | "There will be no override"; legacy versions disabled early October |
| 9 | 03 | February 2025 position keeps V2 and both filtering routes | Confirmed | Post of 25 February 2025 keeps blocking requests and declarations |
| 10 | 03 | Firefox 128 backported features to V2; Android permission UI | Confirmed | Backported "so developers can move gradually" |
| 11 | 04 | ExcelApiDesktop 1.1 is unavailable on the web | Confirmed | Office on the web: not supported |
| 12 | 04 | Mailbox plus Excel requirements exclude every client | Confirmed | "Won't be available on any version of Office"; move checks to features |
| 13 | 05 | Classic Outlook keeps COM and VSTO; new does not; reversal removes counterparts | Confirmed | Counterparts only for some add-ins; switching back removes them |
| 14 | 06 | August 2024 revision; tokens off across tenants; on-premises still works | Confirmed | Post of 14 August 2024; FAQ says both |
| 15 | 07 | Photoshop: submissions close March 2027, default off December 2027, updates allowed | Confirmed | Same dates; "existing plugins can be updated" |
| 16 | 07 | UXP since 2020; old dependencies cited | Confirmed | Unmaintained third-party parts and reliance on Rosetta cited |
| 17 | 07 | Native Apple silicon Photoshop does not load CEP | Unreachable | Search excerpt of the same help page agrees: CEP needs Rosetta |
| 18 | 08 | UXP out of beta in Premiere 25.6; security model and hybrid ports | Confirmed, cite fix | 25.6 is in the launch post. The other two points are in the September 2026 post |
| 19 | 08 | Premiere December 2027 and 2028 with override; removal December 2029; two-year minimum | Confirmed | "Guaranteed minimum of two years from its UXP public beta" |
| 20 | 08 | User guide warns a later app can lose the panel | Unreachable | Excerpt: CEP works in versions released before December 2029, and not where Rosetta is gone |
| 21 | 09 | July 2021 beta; export first; partners optimised during beta | Confirmed | Export since March; "many partners began their optimization" |
| 22 | 09 | Yellow warning, effect list, 2022 bundled effects, off switch | Unreachable | Excerpt of the same help page agrees on all four |
| 23 | 10 | FxPlug 3 with custom interfaces and dual GPU | Confirmed | Final Cut Pro 10.1 entry. Read from a summary of a truncated page |
| 24 | 10 | Apple silicon users directed to FxPlug 4; vendor list | Confirmed | Five vendors named |
| 25 | 11 | Intel Audio Units need Rosetta installed; whole-app Rosetta discouraged for Final Cut | Confirmed, stronger | Apple writes "Don't use Rosetta to run Final Cut Pro" |
| 26 | 12 | Stability rationale; 24-month transition | Unreachable | Excerpt confirms stability. The 24 months appear only in a forum quote |
| 27 | 12 | Off by default from 14; re-enable and rescan; no native route | Unreachable | Excerpt agrees. It does not show November 2024. A sibling article ends VST 2 in Cubase 16 |
| 28 | 13 | Background scan hides plugins; native VST builds needed; Intel AU via system | Unreachable | Excerpt agrees. It adds that Rosetta ends after macOS 26 or 27 |
| 29 | 13 | Collecting a project leaves plugins out; render tracks | Unreachable | No excerpt found |
| 30 | 14 | Version 10 AAX needed a 64-bit rebuild; RTAS and TDM dropped; version 10 licence included | Confirmed | All three, page updated May 2022 |
| 31 | 15 | Automatic migration from Kontakt 7, kept in 8; old plugin wins; avoid on active projects | Confirmed | "Do not perform auto-migration if you are still working on your project" |
| 32 | 16 | February 2024 update; April requirement for widgets and new plugins | Confirmed | 21 February 2024; "starting in April", no day |
| 33 | 16 | Old path loads every page first; lint rules with partial fixes | Confirmed | Rules "in many cases automatically fix" |
| 34 | 17 | Builds before 1.57 ignored the date part | Confirmed | "Earlier versions evaluate only the numeric portion" |
| 35 | 18 | 1.4 adds localised progress suite, removes analysis action | Confirmed | Progress suite V2; analysis pass removed |
| 36 | 18 | 1.5 GPU routes, overlays without OpenGL, stable choice order | Confirmed, caveat | Release date "TBD". These are draft notes, not a shipped standard |
| 37 | 19 | Rename in 1.78, warnings in 1.81, removal in 1.84; hindsight naming | Confirmed | Planned dates. The post gives 5 and 9 January 2025 in different places |
| 38 | 19 | WASI 0.2 target emits components directly from 1.82 | Confirmed | Tier 2 from 1.82 |

Totals: Confirmed 31, Wrong 0, Unsupported 0, Unreachable 7.

**Newer public facts the file lacks.** Apple's developer news says macOS 27 is the final release to support
Rosetta for ordinary Intel apps (search excerpt; secondary reports date macOS 28 to autumn 2027). Adobe's
transition page says CEP stops wherever macOS has no Rosetta. So the Photoshop CEP route on a Mac can end before
Adobe's own December 2027 default-off date. That is a cleaner example than any in the file of a route ending
for a reason the host does not control. See §5.

## 3 Design claims checked

| # | Statement in the file | Where checked | Verdict |
|---|---|---|---|
| D1 | Engine §2.3 lets a revision change `CraftSpan`; §7.7 allows appending only to `CraftCall` | engine.md:128, :1116 | Confirmed. A real contradiction |
| D2 | A component or a later Wasm feature fails validation | engine §5.2 | Confirmed |
| D3 | `craft_abi` mismatch suspends the entry | engine §7.7 step 2 | Confirmed |
| D4 | Manifests write `raster.effect@1.0`; `command` and `job` are single words | kinds §1.2, tooling.md:394 | Confirmed |
| D5 | Operations are keyed by name and major only | engine §2.1 | Confirmed |
| D6 | Unknown JSON keys fail outside `x-` keys | engine.md:301, tooling C7003 | Confirmed |
| D7 | `wire_min` includes optional references | engine §2.3, tooling §11, D179 | Confirmed |
| D8 | One eligible pair keeps `check --all-offers` green | tooling `check`, adapter §6.4 | Confirmed: "fail if the package binds nowhere" |
| D9 | A breaking offer needs a reason and an app version | adapter §6.3 | Confirmed (`offers/<app>.breaks.toml`) |
| D10 | Adapter §6.1 fields cannot reconstruct what a reader accepts | adapter §6.1 table | Confirmed. The table also omits `offer.apis`, which engine §2.4 reads |
| D11 | A2 and C7 check regeneration and real routes | adapter §6.3 | Confirmed |
| D12 | Only view trees, display lists, package descriptors and event unions are open; compute requests are fixed | engine §7.5 | Confirmed |
| D13 | Open bodies are padded to eight bytes and the length includes padding | engine §7.5 | Confirmed |
| D14 | Under D98, the last of four frames has progress 0.75 | decisions D98 | Confirmed |
| D15 | O2: two SDK minors and 12 months; 24 months for a kind | decisions O2, tooling §11 | Confirmed |
| D16 | C1005, C1300 and C1301 mean what the rules use them for | tooling §11 table | Confirmed |
| D17 | Licence: one file per installation, final UTC day counts, no union, failed replacement keeps prior | permissions §10 Licence files | Confirmed |
| D18 | Signed licence bytes carry no format version or purpose | permissions §10 | Confirmed by absence |
| D19 | A self-bundled preset may write a null digest | persistence.md:1102 | Confirmed |
| D20 | `package.manifest` bounds the source list | limits.md:381 (1 MiB) | Confirmed |
| D21 | Ready checks launch and revision after the load barrier; helper build unchecked before it | native §4 Supervisor steps 2, 6, 7 | **Wrong in part.** Step 2 checks helper digest, architecture, signature and policy revision before load. Only the protocol revision waits for Ready |
| D22 | Private data lives in permissions §§6 and 10 | permissions headings | **Wrong citation.** The store is §6 and persistence §12; §10 is identity and licences |
| D23 | Model packs: compute §§9–10 | compute headings | **Wrong citation.** Model admission is §9; §10 is caching |
| D24 | R10's owner includes permissions §10 | permissions headings | **Wrong citation.** Lifecycle changes are §8, "Changing profiles and removing installations" |
| D25 | D1 keeps D179's package-wide registry check; X42 is proposed | plan/README.md decision log | Confirmed |
| D26 | Scope is D1–D196 and O1–O18 | decisions.md | Confirmed |

Totals: Confirmed 22, Wrong 4.

**What the audit left out.** Persistence §3 already keeps a parameter ledger. It rejects reuse of a retired ID,
keeps stable choice tokens and never recycles a removed number. Engine §2.1 never reuses a layout or error code.
Kinds §8.1 already classes a changed default, a changed unit and a move into core as a major. The OpenFX choice
risk in case 18 is therefore already closed for parameters. R01 and R04 should say so.

**One contradiction the audit did not flag.** Kinds §8.1's first row makes a new defaulted request field a minor
change. Engine §7.5 says compute requests are fixed records, which can never grow. The two cannot both hold for
`raster.effect`. R03 should own the fix: a minor addition is allowed only in a record the registry marks open.

## 4 The 18 rules

"Needed" asks whether a case supports the rule. "Smallest" asks whether less would do. "Conflict" checks
decisions.md and plan/README.md. "Test" asks whether a careless build would fail it.

| Rule | Needed | Smallest | Conflict | Test | Verdict |
|---|---|---|---|---|---|
| R01 | Weakly. Case 09 is about speed, not behaviour | No: retired IDs and codes are already frozen | None | Yes | Amend |
| R02 | Yes, through the D1 contradiction. Cases 14 and 19 are analogies | No: most text restates engine §§5.2 and 7.7 | None | Yes | Amend |
| R03 | Yes, from engine §7.5's own wording. Cases 16 and 17 are weak | Yes | Fixes kinds §8.1 | Yes, sharp | Keep |
| R04 | No case adds anything kinds §8.1 lacks | Duplicate | None | Partly | Drop |
| R05 | Case 17 fits, but tooling §11 already does all of it | Duplicate | None | Yes | Drop |
| R06 | Yes, case 17: an old parser ignores a new constraint | No: archiving overlaps R18 | Agrees with D1 | Yes | Amend |
| R07 | Yes, cases 10–13 and D10 | Nearly | None | Yes | Amend |
| R08 | Yes, D8 is a real hole; cases 05 and 08 | Yes | None | Yes | Keep |
| R09 | Yes, cases 01, 07, 08, 12 | Yes, plus one missing clause | Widens O2; owner call | Yes | Amend |
| R10 | Yes, case 01 permission warnings on update | Yes | Consistent with D155 | Yes | Keep |
| R11 | Yes, case 06 | Yes | None; "no override" is an owner call | Yes | Keep |
| R12 | Design already strong (C9, P3) | Only the four-way test is new | None | Yes | Amend |
| R13 | Weakly (case 15) | Only the size budget is new | None | Yes | Amend |
| R14 | Yes, rollback in cases 13 and 15 | Yes | Consistent with D65, D158 | Yes | Keep |
| R15 | No case; analogies only | The format version is the cheap part | Consistent with D195 | Yes | Amend |
| R16 | Weakly | Mostly D123 and O11 already | None | Yes | Amend |
| R17 | Partly; D21 shows the premise overstated | Narrower than written | None | Yes | Amend |
| R18 | Yes, cases 04, 09, 17 | Absorbs R01's snapshot and R06's reader | None | Yes, with negative control | Amend |

Totals: Keep 5 (R03, R08, R10, R11, R14), Amend 11 (R01, R02, R06, R07, R09, R12, R13, R15, R16, R17, R18),
Drop 2 (R04, R05).

### Amended text

- **R01.** Owner engine §2.1 and persistence §3. Give each stable registry row and each released parameter one
  input with an expected result: default, unit, effect and failure. Retired IDs, codes and tokens are already
  frozen. Compare against the archived release snapshot under R18, never against a regenerated lock. Keep the test
  as written.
- **R02.** Owner engine §§2.3 and 7.7. Resolve D1: a change to `CraftSpan` needs API 5, and a revision may only
  append to `CraftCall`. Fix engine §2.3's table to match. Keep the test. Drop the restated profile text.
- **R06.** Owner engine §§2.3–2.4. When `check` computes `wire_min`, name the declaration that raised it. Reject a
  manifest whose `wire_min` is lower than its declarations need. Move "test the old verifier itself" into R18.
  Keep both tests.
- **R07.** Owner adapter §6.1. Add `apis`, descriptor revisions per API, `wire`, package `format` and Wasm and
  model profiles to the offer table. Engine §2.4 already reads `offer.apis`, so the table must carry it. Keep the
  rest and the test.
- **R09.** Add one clause: "A route that depends on an operating system or browser facility ends no later than
  that facility's announced end on that target. Show that date beside the app's own date. It can shorten a
  promise, and never lengthen one." Also list host services with ABI, profile, operation and slot. Keep the
  calendar test. Add a case where the facility ends inside the 24 months and require the shorter date to win.
- **R12.** No new rule text. Add the four-way open table and the same-version, different-digest case to adapter
  §7 as P3 variants.
- **R13.** Keep only two parts. Report the encoded source list against `package.manifest` (1 MiB) at `pack`.
  Sharing schema fixtures must never widen the admitted source digests. Keep the test.
- **R15.** Put a fixed purpose string and format version inside the signed bytes before the first release.
  Never reuse a feature name. Move the replacement preview to the owner call. Keep the test.
- **R16.** Owner compute §9 and limits §11. Keep only the removal report of known local consumers and the
  swapped-port test. Exact pins and no download are already D123 and O11.
- **R17.** Supervisor step 2 already verifies the helper image. Add one check there: the verified image's
  declared transport revision must match the host build before step 6 releases the barrier. Keep the
  constructor tripwire and delayed-Ready tests.
- **R18.** Owner adapter §7 and tooling §13. Absorb R01's snapshot and R06's archived reader. Keep the
  rest and the negative control: if the first effect's pixels are swapped in and the test still passes, the test
  is invalid.

### Dropped rules

- **R04.** Kinds §8.1 already maps each change to minor, extension or major, and engine §2.3 gives operations a
  new major for changed effects. Move its endpoint test (four frames, 0.75 against 1) into kinds §8.2.
- **R05.** Tooling §11 already derives the proposal list through optional and transitive uses, rejects it
  outside development with C1301, and needs both hosts for a shared name. Kinds §1.8 keeps the local ID. Move
  "second adapter accepts a denied input" into kinds §8.2 if it is not already a case there.

## 5 Failures in the cases that no rule covers

1. **A platform ends the route before the host does.** Cases 07, 11, 12 and 13 all rest on Rosetta, which now
   has a published end. The native helper, browser builds and GPU routes have the same exposure. The amended R09
   covers it.
2. **Temporary absence read as removal.** Case 13's background scan and case 12's rescan make a plugin look
   missing for a while. The mechanism table names this failure, but no rule covers it. The design should keep
   "store still loading" distinct from "missing" at open. While loading, it must not show fallback as final, offer
   repair or count the entry as lost. Test: delay the store index, open a project and require no state change and
   no missing-plugin prompt until it settles.
3. **Same contract, slower result.** Case 09 shows a plugin that loads fine yet loses the speed users expect
   under a new scheduler. No rule compares a candidate host's speed with the previous release on the same
   entry. BM1 measures against native, not against the last host. Owner call: add a per-entry regression bound to
   R18, or accept it as out of scope.
4. **A data pack raises its player floor.** Case 15's library update needed a newer player. R06 covers package
   floors, but model packs and preset banks are separate files. State that they carry their own floor and fail
   with a reason, not a parse error.
5. **Distribution identity.** Case 02's port under an old listing has no counterpart. That is correct under the
   current scope (no distribution, local install only), so no rule is needed.

## 6 Owner calls and the support windows

| Window | Backed by the cases? |
|---|---|
| 24 months of execution after a working successor, per target | Backed. Steinberg forecast 24 months (forum quote only). Adobe guarantees at least two years per app from public beta. Chrome took about 25 months from pre-release warnings to store removal. Adobe counts from beta, so this rule is stricter |
| Start the clock per target, from a usable successor | Backed. Adobe counts per app. Chrome and Firefox both moved dates after feedback |
| SDK: two minors and 12 months, removal only in a major | A guess carried from O2. No case measures source-level deprecation length |
| Data preservation with no sunset | Backed in spirit. Pro Tools kept an old host and Ableton recommends rendering, because old sessions must open. No vendor promises forever |
| Emergency withdrawal with no override | Partly. Case 06 withdrew without an override, but over months of notice. No case shows an instant withdrawal |

The file names the right first decisions: the support clock, withdrawal authority and data custody. Add one to
the clock question: who shows a platform's end date, and does it shorten the promise automatically?

## 7 Three corrections that matter most

1. Rosetta now has a published end (macOS 27). Update cases 07, 11, 12 and 13. Amend R09 so a platform's end
   date caps a promise.
2. The native helper is verified before the load barrier (supervisor step 2). Shrink R17 to the transport
   revision check.
3. Four rules restate chapter text the audit did not cite: persistence §3, kinds §8.1, tooling §11 and D123.
   Drop R04 and R05, and narrow R01 and R16. Fix the contradiction between kinds §8.1 and engine §7.5 under R03.
