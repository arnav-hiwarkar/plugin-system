# N3 · Which API-evolution rules and ecosystem fixes enter the plan

13 December 2026, 14:29 UTC · Reviewer N3 (Opus High) · Read-only. Nothing built or run. Every row is also in
[N3-needs-integration.tsv](N3-needs-integration.tsv), which adds one row for the C06 counterexample.

**Source snapshot.** Chapter paths are relative to `docs/system/` at plugins-home `29a5f48`. The working tree
adds two lines to `ui.md` after line 2301; no line cited here moves. Read a line with
`git --no-lazy-fetch show 29a5f48:docs/system/<file> | nl -ba`. Inputs: [api-evolution.md](../../needs/api-evolution.md)
and its check (commit `c222b4e`), [ecosystem-failures.md](../../needs/ecosystem-failures.md) and its check
(commit `b7770f8`). Kit seam: clean baseline `plugins-craft-extensions` `7c9c70be34e1`. App seam: EffectCraft
`c365cc90aa69`.

## Verdicts in one page

44 items, each with a verdict. The 26 API-evolution items are the three gaps, R01–R18 and the five failures the
check found uncovered. Its two chapter contradictions are folded into R02 and R03. The 18 ecosystem items are the
15 ranked fixes, the missing "shared verification outage" class and two grades (C04, C11).

| Verdict | API evolution | Ecosystem | Total |
|---|---|---|---|
| Adopt as chapter change | 10 | 5 | 15 |
| Adopt as gate test (no new chapter rule) | 4 | 0 | 4 |
| Owner question | 3 | 2 | 5 |
| Already covered | 6 | 10 | 16 |
| Reject | 3 | 1 | 4 |

Two judgments differ from the checks:

- **R10 drops from Keep to test only.** Operation effects are frozen per major in the registry lock.
- **C08's fix cannot test "existing host policy".** That policy does not exist (next section).

## Decision-changing observation · withdrawal is claimed, never defined

The chapters, both studies and both checks treat local withdrawal of a bad build as an existing mechanism.
`permissions.md:1454–1455` says "The old digest remains usable for old placements under its own policy until
explicitly withdrawn." The ecosystem check's fix 2 says "First test exact-digest withdrawal through existing host
policy." R11's test "withdraws between cache hit and delivery". No chapter defines who withdraws, what state results,
or what stops the same file from coming back:

- The entry state machine has no withdrawn or blocked state (`engine.md:493–505`).
- The store explicitly drops revocation lists (`engine.md:457`).
- Remove deletes one digest. Reinstalling that file creates a fresh installation that lands Off, and the user
  can enable it again after a normal sheet (`permissions.md:1324–1330`).
- Off is per entry, app and profile (`permissions.md:1232–1235`). A digest used in three apps and two profiles
  needs six separate actions, and each can be undone.
- The clean kit has no block check on install. `install_staged` replaces by package id and enables the id in every
  app it names (`crates/ext-store/src/store.rs:161–205@7c9c70be34e1`, enable at `:200–202`).

So C08's first acceptance test, and R11's, would test a mechanism nobody has specified. The smallest fix is a
chapter change before any test: one host-owned local decision, specified in the ranked list below (item 1).
Whether the user can undo it, and whether an app build may embed a deny list, are owner questions. This needs no
distribution work and no network.

## Hard counterexample · C06 holds for package updates

**The mechanism exists.** C06 "silent permission widening on update" is Prevented for package updates. The chain:

1. A verified update is the install of a second digest with the same package id (`engine.md:511–519`).
2. Continuity needs the recorded source slot or the same signer, with a pinned key enforced
   (`permissions.md:1430–1436`).
3. The comparison covers operation versions, scope ceilings, variant, host policy and offer by subset over
   normalized scopes, never by rank or text. It is bound to one exact predecessor and decision generation and
   rechecked at commit (`permissions.md:1438–1443`).
4. An update asking for the same or less writes only the intersection. Broadening, a new entry, an ambiguous
   comparison or lost continuity needs review before Active (`permissions.md:1444–1452`).
5. The update sheet lists added and broadened scopes (`permissions.md:1239–1240`).
6. CI negative relations 4 and 125 already require the refusals (`permissions.md:1696`, `:1896`). K1's T02
   includes the update path (`plan/work/K1-permissions.md:127`).

**Test that fails if an update widens without consent.** Gate E3, with the install path from E2.
Permission family `media.read`.

- **Fixtures.** Use two digests of package `fx.widen`, both signed by one pinned key, from one source slot.
  - d1: a `raster.effect` entry with no families that stamps marker M1 into its output.
  - d2: the same entry, which also declares `Layers` under `media.read` (`permissions.md:155`). It copies a secret
    pattern S from layer B into its output.
- **Steps.** Install d1 from file, enable it, place it on layer A and render. Then install d2 from the same slot.
- **Expected.** d2 is not Active, and its review sheet names the broadened read. Rendering a new d2 placement shows
  the kind's fallback. No pixel of S appears in any sink. `touched` shows zero media reads of layer B
  (`adapter.md:1604`). The d1 placement still renders M1.
- **Approval control.** Approve on the Trust surface. S then appears. This proves the widened path works.
- **Variants.**
  - A union attack: an older d0 once had `Layers`, then narrower d1, then wider d2. No union is allowed
    (`permissions.md:1442`).
  - Revoke d1 between comparison and update commit (`permissions.md:1440–1441`).
  - A changed signer under a key pin needs a fresh trust decision (`permissions.md:1435–1436`).
- **Null outcome.** A host that never activates any update passes the refusal. It fails the paired control: d2′
  with d1's exact scope must render M1 under the intersection without a prompt (`permissions.md:1444–1446`).
- **A broken host fails.** A store that carries enablement by package id, like the clean kit's `store.rs:198–202`,
  renders S and fails.

**What C06 does not cover.** A host update can change what a stable name exposes. API-evolution gap 2 claims the
chapters lack this, and the claim is mostly wrong:

- Operation effects are part of `OpSpec`, frozen per major (`engine.md:85`).
- `registry_is_frozen` fails a changed stable row (`engine.md:120–122`).
- A changed effect needs a new operation major (`engine.md:133`).
- Document replies are fixed records, because only view trees, display lists, descriptors and event unions are
  open (`engine.md:1063`).
- The gate checks the exact declaration (`permissions.md:98`).

The residual is that `registry_is_frozen` compares against a lock regenerated in the same change. R01 and R18 fix
that.

## The three Open classes

**C04 · Live audio. Is Open right?** Yes for the property, wrongly labeled for the design. The chapters already
decline the promise and withhold the route:

- "A non-real-time desktop offers no hard deadline or glitch-free guarantee" (`engine.md:1891`).
- "Keep the first qualification offline. Require real-time target measurement" (`engine.md:1932`).
- D109 says the same (`decisions.md:128`).
- "An offline processor alone cannot advertise live playback" (`adapter.md:1500–1501`).
- The U4 handoff case exists (`adapter.md:1645`).

Relabel C04 "Withheld until a real-time target qualifies". The smallest change adds no chapter text. Add one A2
case at E0/Kit: an EffectCraft or SoundCraft build with no live qualification record advertises no live route, and
an audio entry binds offline only. Null: a do-nothing binder that refuses every audio entry fails the offline
positive. That positive is a bounce with the entry's expected samples.

- Trace. Evidence: AU05 and B2 G3 (`plan/LEDGER.md:267`) → workflow: monitor a plugin instrument while recording
  → SDK operation `Stream::process` (`engine.md:1879`) → seam unverified (no live route at the pins) → family
  `common::OwnFrames` → the test above.

**C08 · Compromised publisher. Is Open right?** Overstated for the local scope, and right for fleet withdrawal.

- **No automatic updates exist.** Store updates and origins are dropped (`engine.md:457`). An update is a
  deliberate file install from the recorded slot. Nothing watches to auto-enable (`permissions.md:1430–1433`).
  So the BR05 Cyberhaven route, a pushed malicious update reaching installs automatically, cannot happen. The
  remaining routes are two: a user installs a harmful file from a genuine signer, or the user cannot stop a known
  bad build everywhere.
- **Smallest change.** The local Block decision in the ranked list below (item 1), plus a "Stop trusting this
  key" decision. Distrusting a key blocks continuity for that key and suspends active entries it signed, pending
  review.
- **Out of scope.** A signed fleet notice is distribution work. It stays an owner question.
- **Trace.** Evidence: BR05, ED06, the C08 check → workflow: stop a build after its publisher reports a key theft
  → SDK operation `missing:plugins.block_build` (a host action, not guest-callable) → kit seam `install_staged`
  (`crates/ext-store/src/store.rs:161–205@7c9c70be34e1`) → family none (host decision) → test at E2:
  - Install a blocked digest in two apps and two profiles. Expect zero instances and zero renders of its marker,
    a visible reason, and a placement that keeps its bytes.
  - Remove and reinstall the same file. It stays blocked.
  - Positive control: a clean sibling digest from the same key, when not distrusted, renders its marker.
  - Null: a host that blocks everything fails the positive. A host that only turns entries Off fails the
    reinstall case.

**C11 · Untrusted input parsers. Is Open right?** Right, but mis-scoped. The study points at host-owned legacy
document parsers, which are app hardening and outside the plugin system.

The plugin system itself opens paths where untrusted package or guest bytes reach host decoders with no consent at
all:

- A package's `asset.font` is registered through the host font resolver (`compute.md:1071`, `kinds.md:1681`).
- Preset and bank payloads are host-decoded (`persistence.md:1161`).
- Package resources use "a bounded decoder for the resource kind" (`permissions.md:1068`). The bounds are stated;
  the containment is not.
- Model packs are checked "by reading" (`engine.md:466`).
- Guest-named files go to `decode_image(file)` and its siblings on "codec workers" (`compute.md:1062–1064`). The
  chapters never say whether a codec worker is a thread or a process.
- At the clean kit, install already parses a package member in process: `ThemeFile::parse`
  (`crates/ext-store/src/store.rs:164–167`, `crates/ext-core/src/palette.rs:186@7c9c70be34e1`). The baseline's
  crates contain no `unsafe` (grep of `7c9c70be34e1:crates`).

Smallest change: one rule in engine §3.4 and compute §9. Every host decoder reachable from a package member, a
guest reply or a guest-named file is registered with one class:

- `SafeRust`: no `unsafe` in its closure, declared bounds, and a fuzz target run in CI.
- `Confined`: a host-shipped Wasm decoder under the existing guarded runtime of engine §5.4, returning an inert
  typed result.

Any other decoder is withheld for package-supplied bytes. No new process machinery.

- Trace. Evidence: DO02, DO04 and the C11 check → workflow: a title template pack adds four fonts
  (`kinds.md:1821`) → SDK operation `cx.fonts()` (`sdk.md:3521`) → seams `ThemeFile::parse` (above). EffectCraft
  lists `skrifa`, `image` and `exr` in `Cargo.lock@c365cc90aa69`; their closures' `unsafe` was not checked → family
  none (an asset needs no grant) → tests:
  - Kit: fuzz `plugin.json`, the descriptor and the preset codec. Zero panics; each refusal has its own code.
  - E1: a code-free package with a faulting font, an oversized image resource and a malformed preset. Each is
    refused before activation. The editor stays responsive and the document revision is unchanged.
  - Positive control: a valid sibling font resolves through `cx.fonts()` with its expected advance.
  - Null: a host that decodes nothing passes the refusals and fails the positive.

## Ranked list · the eight changes to make first

1. **Define local withdrawal** (C08, R11). Add a host-owned **Block this build** decision. Store it per OS user
   beside `store.json`. Apply it under the §8 coordinator at bind, admission, cache fill and sink handoff. It
   survives remove and reinstall. Placements stay preserved and shown as blocked. Edit `permissions.md:1314–1330`,
   `:1454`, `engine.md:493–505`, ui §9. Gate E2.
2. **Register every host decoder with an execution class** (C11). Edit engine §3.4, compute §9,
   `permissions.md:1068`. Gates Kit and E1.
3. **Remove two contradictions the Kit will generate code from.**
   - `engine.md:129` lets a revision touch `CraftSpan`. `engine.md:1117` and `tooling.md:1669` allow only an
     appended `CraftCall` (R02).
   - `kinds.md:2102` makes a defaulted request field a minor. `engine.md:1063` makes compute requests fixed (R03).
     Restrict minors to open records. Start a suffix after the padded body.
   - Gate Kit.
4. **Freeze against a snapshot, not a regeneration** (R01, R18, G1). At the Kit gate, archive `registry.lock`,
   offers, fixtures, expected decoded outputs and the inspecting binary's digest by content. Later checks compare
   with that archive.
   - Negative control: change a stable default and regenerate the lock in the same change. Then swap the first
     effect's pixels in after the second succeeds. Both must fail.
   - Edit `engine.md:120–122`, adapter §7, tooling §13. Gates Kit → E8/F5.
5. **Make the offer carry what binding reads** (R07). Add `apis`, descriptor revisions per API, `wire`, package
   `format`, and Wasm and model profiles to `adapter.md:1519–1528`. `engine.md:184` already reads `offer.apis`.
   Gate Kit/A2.
6. **Version the licence grammar before the first file exists** (R15). Put a fixed purpose string and format
   version in the signed bytes (`permissions.md:1465–1467`). Never reuse a feature name. A later change cannot
   re-sign files already issued. Gate: when licences ship.
7. **Fail a release that loses a promised pair** (R08). `check --previous` reports withdrawn support
   (`tooling.md:598–603`) but fails only when a package binds nowhere (`tooling.md:534`). Fail on each lost
   (entry, app, target, slot) pair unless it is named in `offers/<app>.breaks.toml` (`adapter.md:1552`). Gate Kit
   (step 33 tools).
8. **Version retained store data** (R14, gap 3). Store partitions are per installation, not per digest
   (`permissions.md:1096–1098`), and rollback to an approved digest is allowed (`permissions.md:1456`). Bind each
   `.index()` to a declared schema id and version. A reader with an older declared version gets `Unsupported` and
   never writes. Gate: the first slot that offers `cx.store` (not in the first kit).

The owner questions are separate (table rows R09, E1, E3, F2, F6, F9):

- the support clock and a platform's end date;
- whether a user may undo a block, and whether an app build may embed a deny list;
- X42;
- one performance bound covering native, the previous release and cold start.

## API evolution · 26 items

Gate names follow `roadmap.md:61–85`. "Later" means a gate after F5, because the item is outside the D1 first kit
(`plan/README.md:37`).

| Id | Verdict | Covers or conflicts | Gate | Test · null outcome |
|---|---|---|---|---|
| G1 regenerated offer ≠ released reader | Gate test | `adapter.md:1558–1564` A2/C7 check regeneration only | Kit → F5 | As ranked item 4. Null: a pass where today's binary checks yesterday's offer |
| G2 stable name hides wider effect | Already covered | `engine.md:85,120–122,133,1063`; `permissions.md:98,1438–1443` | Trust | R10 test. Null: a host refusing every operation fails the unchanged selection read |
| G3 indexes and licence rollover | Chapter change | No rule: `permissions.md:1096–1104,1465–1473` | Later | R14 and R15 tests |
| R01 freeze behavior | Chapter change (small) | IDs already frozen: `engine.md:86–87`, `persistence.md:546–550,579–589`. Lock compared to its own regeneration: `engine.md:120–122` | Kit | Mutate a default and regenerate the lock in the same change. CI fails against the Kit snapshot. Null: comparing with the committed lock passes |
| R02 ABI and revision | Chapter change | Conflict `engine.md:129` vs `:1117`, `tooling.md:1669` | Kit | Module with revision 2 refused before execution (`engine.md:1109–1111`). Null: a `CraftSpan` stride change under revision 1 decodes |
| R03 byte boundary | Chapter change | Conflict `kinds.md:2102` vs `engine.md:1063`. Padding `engine.md:1051,1058` | Kit | Body of 1 byte + 7 padding. Append bool default true. Old bytes decode true; explicit false round-trips. Null: a reader taking the bool from padding reads false |
| R04 smallest contract | Reject | `kinds.md:2104–2105,2112`, `engine.md:131–133` | — | — |
| R05 experiments | Reject | `tooling.md:1676–1691`, `kinds.md:251–264` | — | — |
| R06 oldest reader | Already covered | `engine.md:130,180–182`, `tooling.md:1670,1704`. Naming the raising declaration is a C1005 message tweak | Kit | Forged low `wire_min` refused at bind. Null: an install that skips the floor check binds |
| R07 publish reader facts | Chapter change | Offer table lacks `apis`, revisions, `wire`, format and profiles: `adapter.md:1519–1528` vs `engine.md:184` | Kit/A2 | Offer missing api 4 → `NotHosted::Api`. Null: a binder ignoring `apis` binds |
| R08 lost promised pairs | Chapter change | `tooling.md:534,598–603`, `adapter.md:1552,1578` | Kit | Drop a web slot while desktop stays green. `check --previous` fails naming the pair. Null: `--all-offers` passes |
| R09 support clocks | Owner question | O2 is "proposed" (`kinds.md:2110`, `decisions.md:236`) | — | Fixture calendar, as in the check. Platform end date caps a promise |
| R10 authority across host updates | Gate test | Covered by construction (G2). Decisions do not record the effect-schema digest (`permissions.md:1253–1254`); optional | Trust | Fixed package. Host B splits selection from whole text as a new major. Prior grant delivers nothing outside the selection. Null: the unchanged selection read still works |
| R11 withdraw unsafe behavior | Chapter change + owner | No mechanism (observation above). Removing an operation from an offer is already a breaking change (`adapter.md:1552`) | E2 | As C08 trace. Override is an owner call |
| R12 placement before execution | Gate test | Table exists, `persistence.md:1006–1013`. P3 tests only removal (`adapter.md:1631`) | Preserve, E5 | Run P3 for each row: none, older only, newer only, both, same version with a different digest. Zero guest calls at open. Null: a host that never opens fails the reopen compare |
| R13 direct conversion | Chapter change (low) | `persistence.md:591–600`. Size cap `limits.md:381` | Later | `pack` reports encoded source list against 1 MiB. Shared fixtures never widen admitted digests |
| R14 store versioning | Chapter change + owner (quota) | `permissions.md:1096–1104,1456` | Later | Interrupt the switch, reopen the old digest, race the old writer. Old reader writes nothing. Null: a store refusing every read fails the same-version read |
| R15 licence grammar | Chapter change + owner (O13 preview) | `permissions.md:1465–1467` | Later | Changed version byte or purpose grants nothing. Null: a valid file still yields `Licensed` |
| R16 model identities | Already covered | D123, O11 (`decisions.md:142,245`), `persistence.md:1000–1002`, `compute.md:1169`, `tooling.md:544–560` | Later | Swapped output ports fail `check` |
| R17 helper pairing | Already covered | `native.md:316–317,327,572–575` bind digest and transport revision before load | — | Native is a non-goal now |
| R18 retain both ends | Gate test | `roadmap.md:85` repeats with an unchanged guest. Nothing retains across releases | Kit → E8/F5 | Ranked item 4 |
| E1 platform ends a route first | Owner question | Runtime part covered: `adapter.md:1491–1494` | — | With R09 |
| E2 temporary absence read as removal | Already covered | No scan exists: `engine.md:228–231,466`. Missing placements survive: `adapter.md:1631` | Preserve | Lock the store at open. No state change and no repair prompt |
| E3 same contract, slower | Owner question | BM1 bound is against native only (`plan/README.md:89`) | E8 | Add per-entry regression against the previous host release |
| E4 data pack floor | Already covered (unsure) | `.craftmodel` uses the package verifier and `package.manifest` (`engine.md:279–284`) | Later | Pack declaring a newer floor fails with a reason |
| E5 distribution identity | Reject | Non-goal for this run: no distribution or marketplace work. `permissions.md:1460–1461` | — | — |

## Ecosystem failures · 18 items

| Id | Verdict | Covers or conflicts | Gate | Test · null outcome |
|---|---|---|---|---|
| F1 C15 durable recovery | Already covered | `adapter.md:1618,1620,1622`, `persistence.md:1443`, `roadmap.md:78,84` | E7, F4 | The check's blind-rollback control. Null: a writer that never publishes fails the complete new file set |
| F2 C08 withdrawal | Chapter change + owner | Observation above | E2 | C08 trace |
| F3 C11 decoders | Chapter change | `permissions.md:1068`, `compute.md:1062–1071`, `engine.md:466` | Kit, E1 | C11 trace |
| F4 C07 carry restrictions | Chapter change (narrow) | Store, records, people: `permissions.md:1092–1104,1115–1122,1136–1139`. File, clipboard and transfer from sensitive scratch unstated | Later | Marker through a delayed hit, file, clipboard and transfer. Only the approved recipient gets it. Null: a clean export still succeeds |
| F5 C10 consumed coverage | Already covered | D191, `adapter.md:1629,1342`, `persistence.md:1037–1044`, `roadmap.md:75,78` | E4, E7 | Existing P1 and halo controls |
| F6 C03 cold fleet | Owner question + test | Engine §5 schedules startup. No bound set | E8 | Hold a mount reply. Commit a native edit first. Bound from owner |
| F7 C13 shared reservation | Already covered | D166 (`decisions.md:185`), `roadmap.md:68` "recover capacity" | Kit | Add a variant with several installations and one held retirement |
| F8 C09 no-plugin round trip | Already covered | `adapter.md:1618,1631`, `roadmap.md:69`, `persistence.md:1545–1551,1634–1637` | Preserve | Add detached asset digest and old-reader refusal |
| F9 C05 typed SDK from registry | Owner question | X42 owner-pending (`plan/README.md:36`) | Kit | Compile-fail examples. Null: well-typed calls must still work |
| F10 C04 live | Already covered (withheld) | C04 section | E0/Kit A2 | C04 test |
| F11 C12 device loss | Already covered | `adapter.md:1639`, compute §5, §13 | E4, E6 | Save and cancel after injected loss |
| F12 C02 stalled domain | Already covered | Engine §§10.4–10.6, `engine.md:499–501`, `ui.md:1167` | Kit, E3 | — |
| F13 C14 licence preflight | Chapter change (small) | Farm dry run omits entitlement: `persistence.md:1039–1040`. Retry rule exists: `permissions.md:1484–1489` | Later | Expire a trial after enqueue. Blocked item, zero new files |
| F14 C17 misleading copy | Already covered | `permissions.md:1153,1163–1169,1202–1210`, `adapter.md:1651` | Trust | Add a fixture whose reason contradicts its scope |
| F15 C16 delayed UI edits | Reject as rule | `ui.md:172`, Draft row `roadmap.md:71`. X43 is owner Q5 | Draft | — |
| M1 shared verification outage | Already covered | No expiring trust root: `permissions.md:1422–1424,1460–1461` | E2 | Advance the clock past any key date and reopen offline. Entries keep running |
| C04 grade | Already covered (relabel) | C04 section | — | — |
| C11 grade | Chapter change | Split plugin decoders from app importers | — | — |

## Five verdicts I am least sure of

1. **G2 and R10 "covered by construction".** This assumes adapters cannot widen what a frozen operation projects.
   If the projection of `selection` can drift between app builds, that is a conformance gap at C7 and D1
   (`adapter.md:1616,1649`), and R10 needs its decision record after all.
2. **Scoping C11.** I treat app document importers as app hardening outside the plugin system. An owner may count
   them as plugin scope wherever a plugin triggers an import.
3. **E4, data pack floor.** I read only `engine.md:279–284`. Whether `model.json` carries `format` or `wire_min`
   is unverified.
4. **F7, C13 already covered.** The Kit row says "recover capacity" (`roadmap.md:68`) but not across several
   installations.
5. **C01 Prevented against the C01 check's test.** `ui.md:164` mounts a visible panel on restore, which calls an
   already enabled guest. The check wants zero guest calls "through open and restore". I keep C01 Prevented,
   because nothing not already enabled runs. Narrow that test to entries not already Active.

## Not verified

- No web page was opened. Every public claim comes from the two studies and their checks.
- No `unsafe` count for `skrifa`, `image` or `exr` at EffectCraft `c365cc90aa69`. I read only lock entries.
- No app seam symbol for the C04 or C06 tests. The C06 test names a kit seam only.
- The K1 T02 contents beyond its one-line summary (`plan/work/K1-permissions.md:127`).
- Chapter text outside the cited ranges. A rule elsewhere could already define withdrawal under another name. I
  searched `permissions`, `engine`, `ui` and `tooling` for withdraw, block, deny and distrust, and found none.
