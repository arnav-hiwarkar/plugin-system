# What the implementation must start from

Pass 22 · 12 December 2026 UTC · Input `bdf47e2` · [Delivery gates](../roadmap.md)

Three independent reviews covered the archive, the first four adapters and the other 18 hosts.
I compared the local refs, parsed the locked packages, recovered selected UI sources by blob ID
and exercised the old pin checker in isolation. The results below are source and component
evidence. No host ran and no target is qualified.

## Which tree is being tested

At all 14 [mirror rows](../../redesign/BASELINES.md), local `main` and `plugin-system` matched
the captured upstream commit. Both `archive/main-20261212` and `archive/pre-redesign-20261212`
matched their listed prefixes. WordCraft matched `286aa1442625` and remains read-only.
Do not merge an archive to recover behavior. The current kit has two upstream crates.
The archived kit has eleven. The proposed crate map is in [migration §2](../migration.md#2-crate-map).

| Archived project | Recorded consumer evidence | What that establishes |
|---|---|---|
| Kit `68bd8c3e27f5` | Compared with `85982bbafa479eb0733e019fcd71c276dabb961c`, only `.config/nextest.toml` and `.github/workflows/run-gate.yml` differ | The latter commit is the consumer pin. Keep the test configuration tied to its own tree. |
| EffectCraft `fd39adc29334` | 51 direct kit declarations in 24 manifests, 127 package records in 24 locks at that pin | The two sets of directories differ. The 17 guest roots alone account for 34 declarations and 97 lock rows. |
| Launcher `2be53f12b606` | One declaration and five lock rows at the same pin | Historical consumer only. The in-app Plugins window must work without it. |

Checked tracked Cargo manifests and locks in each clean counterpart. None refers to the
`arnav-hiwarkar/plugins-craft-extensions` fork. Installing an old example or copying its
lock would introduce an unrelated API.

## What the archived checker missed

At the EffectCraft archive the union has 25 directories. Count the app, 17 guests,
`plugins/{halo,retro}/check`, `crates/plugin/tests/fixtures/{doc-probe,native-lanes-probe}`,
`crates/ui-egui/tests/fixtures/{invoke-probe,modal-key-probe}` and `xtask/tests/check-fixture`.
Halo's check consumes the kit transitively through app paths. The modal key probe has its
own workspace and no tracked lock. An equal file count conceals both cases. The two nested
checks list egui `6d518fc79968` under `patch.unused`. Counting those rows as compiled UI
dependencies would invent a mismatch with the app's `b9770908e0f3`.

**Reproduction.** Read the archive files with lazy fetching disabled. In an isolated offline
Rust 2024 harness using the locked `toml_edit` 0.25.19, retain the read-only `pins` and
`check` functions and their helpers from kit `crates/cli/src/pin.rs`. Both archived consumer
trees returned the expected revision. Then supply minimal TOML files describing one direct
`craft-plugin` dependency and one lock package. Use the full consumer pin above for every
matching field. For the alternate revision use the kit archive head. Repeat with a second
unchanged root in the same call. These inputs exercise the parser and comparison only.

| Change to one root | Alone | With matching root | Required clean check |
|---|---|---|---|
| None | Pass | Pass | Continue to resolution |
| Change only the lock URL's `rev` query, retain its original fragment | Pass | Pass | Fail |
| Omit this workspace's lock | Pass | Pass | Fail |
| Substitute a path dependency and a source-free lock row | Fail | Pass | Fail |
| Change both query and fragment | Fail | Fail | Fail |
| Change lock repository | Fail | Fail | Fail |
| Shorten manifest revision to seven characters | Fail | Fail | Fail |

The archive pools the hits it finds, ignores path rows and checks only a query prefix before
comparing fragments (`pin.rs:71–97,225–263`). [API 4 pin checks](../tooling.md#pin) need a
consumer list independent of those hits. Test a missing consumer and an active override
against real Cargo metadata in addition to retaining the three false-positive cases.

## Host lock inventory

I parsed the 12 [local host](../apps/README.md#host-dependencies-and-proofs-still-owed)
root locks and the 12 [study locks](../apps/provenance.md#revision-ledger) for nine more
hosts, including both revisions of CADCraft, SolidCraft and MailCraft. Read `[[package]]`,
compare full Git query and fragment for craft-libs, group by package name and source,
and shorten only for display. A lock includes potential dependencies. Confirm target
reachability and features with the actual build. LoopCraft has no local source check.

The local twelve have **19 distinct craft-libs revisions**, **11 craft-ui revisions**
and **seven egui fork revisions**. FigCraft and TextureCraft share UI `6086036ba1ad`.
All twelve list egui 0.37.0 and wgpu 30.0.1. See the [per-host table](ui-audit.md#resolved-ui-dependencies).

| Local host | craft-ui / egui | Additional craft-libs evidence |
|---|---|---|
| EffectCraft | `842aedc3b7fd` / `b9770908e0f3` | Format follows UI. Timeline uses `33be35625e25`, direct EXR `241ed3863a4a`, nightly `1f6c3a21f85e`, linesweeper `98583a57b507`. EXR and XML each have two sources. |
| FilmCraft | `51ae85bca957` / `c4550042e06a` | Format, timeline and UI agree. |
| WordCraft | `823197fcff9e` / `c4550042e06a` | Sharing FilmCraft's egui commit does not share its document or UI implementation. |
| DesignCraft | `586aec6c0f36` / `6efc317490d9` | Check the native format and page layout at this pin. |
| LightCraft | `cbb530cb7ab9` / `07c20531f897` | Develop uses `b2d2a1e948c4`, naming `5f82a8131760`, nightly `8945bdb09b36`. Two sources each for craft-cms, craft-codepage, craft-docpath, craft-pdf, craft-update, craft-window and craft-xml. |
| MaterialCraft | `038a272f9c08` / `079906a4e03f` | GPU and GPU device use `b8c299587211`. Two revisions here do not repeat a package name. |

The other six local locks each have one craft-libs revision. Resolve duplicate sources
before the [adapter gate](../adapter.md#9-shared-changes-made-once-in-craft-libs).
A single `build.craft_libs` field cannot replace the lock and feature evidence.

| Study host | craft-ui / egui | Integration risk |
|---|---|---|
| CADCraft, both | `85856141f162` / `c81dc5608eb5` | Check drawing writers at the chosen implementation revision. |
| Craft Anything | `763a806e44bc` / `399fc6e0ea65` | Verify project and tool origins independently. |
| DeckCraft | `c7f3ca30aba6` / `07c20531f897` | Separate audience and presenter mounts. |
| GridCraft | `842aedc3b7fd` / `b9770908e0f3` | Also locks `1f6c3a21f85e`. Recheck the application command scope. |
| MailCraft, both, and NoteCraft | No craft-ui / registry 0.37.0 | Require a compatible shared bridge and verified activation. NoteCraft also locks three craft-libs revisions. |
| PdfCraft | `9888a585552d` / `f5025284445e` | Also locks `8945bdb09b36`. Preserve the native rail and prove measurement is inert. |
| SolidCraft, both | No craft-ui / path 0.37.0 | Check the vendored fork and wgpu 30.0.2 before UI or device claims. |
| StencilCraft | `351401b89f3a` / `14c39fed1817` | PDF and docpath also at `92d392cff132`. Nesting uses `d4f749b034fc`. |

### Which root supplies the patch

The EC manifest at `c365cc90aa69` declares craft-ui directly from Git at line 135 and
patches egui at 255–263. FC at `05825bc05f5a` does so at 106 and 162–178. The two
apps select different revisions of both libraries. Test the kit alone and under each app.

I checked seven resolutions with Cargo 1.99.1 offline, using an empty Cargo home and
empty Rust libraries outside the project. Two paths A and B contain the same synthetic
`proof-surface` package at 0.1.0 and 0.1.1 respectively. The kit requests version
`0.1`. Each patch below is a `[patch.crates-io]` entry at the **root** pointing at
one path. Generate each lock and inspect `cargo metadata --locked --offline --format-version 1`
under `resolve.nodes`. For the last two rows keep the kit's own patch to B.

| Root and dependencies | Root patch | Observed surface |
|---|---|---|
| Kit alone | None | Offline resolution failed |
| Kit alone | B | B |
| App depends on kit and directly on B | B | B once |
| App depends on kit and directly on A | B | A and B. Both versions satisfied the requests. |
| App depends only on A | B | A. B appears only under `patch.unused` in the lock. |
| App depends only on kit | None | Offline resolution failed despite the kit patch |
| App depends only on kit | A | A |

In the third and fifth cases `cargo tree -d` printed no duplicates. Only one of those
graphs actually used B. Require the expected package ID on each edge. This experiment
exercises root selection and explicit path dependencies. The real Git revisions,
features and target builds still need [per-consumer checks](../tooling.md#pin).

### Recovering the locked UI files

The missing commit in one clone and missing file in another can describe the same source.
Resolve the committed path with `git --no-lazy-fetch ls-tree` in the local craft-libs
study checkout. Read that **blob ID** with `git --no-lazy-fetch cat-file blob` in the local
Cargo Git database. Verify the bytes with `git hash-object`. This recovered eight files
per revision without substituting a newer tree. Under `crates/` they are
`ui-contract/src/runtime/{windows/host,egui/injected,egui/plugin}.rs`,
`ui-panels/src/docking/{spec,panels}.rs`, `ui-patterns/src/patterns/dock/area.rs`,
`ui-widgets/src/form/slider_field.rs` and `ui-widgets/src/layout_components/mod.rs`.

- LightCraft locks `cbb530cb7ab9`. The spec has `allow_float_resize` at 353 and
  `host_body` at 409. The listed spec, layout and slider files lack `command_scope`,
  `of_columns` and `edit_target` respectively. The display-part file is absent at the
  [surveyed path](ui-audit.md#resolved-ui-dependencies). Bind only verified features.
- PdfCraft locks `9888a585552d`. The previously unavailable `area.rs` (`592ca242925b`)
  has `DockArea::show` at 462 and measures groups at 1263. In `panels.rs` (`d3a007528e62`)
  see `DockPanels` at 68, `content` at 88 and the measurement contract at 94. Exercise
  the rail with and without a footer in `crates/ui-egui/src/panels/side_panels.rs:675–689`.
  A measurement followed by display must never issue two commands.
- The two hosts expose `inject_access` and construct accessibility events at 241/793
  and 232/720 respectively in the host and injected files. Neither runtime plugin file
  has `attach_accessibility_canvas`. Prove origin before merging events and test
  [trusted input](../ui.md#10-consent-sheets-and-trusted-ui) on each built frontend.

## What the second pair should report

I exercised the [DoubledWords](../sdk-examples.md#f-doubled-words-a-textchecker-with-a-fix)
scan in isolated Rust 2024. Pass the text directly. At the anchor calls collect
`(evidence start, deletion start, shared end)` in UTF-8 bytes. Replace the size error
with a failed result. Leave splitting, comparison, offsets and the 128 limit unchanged.
The following 16 controls matched. Each deletion begins with an ASCII space.

| Input | Expected triples |
|---|---|
| `the the` or `THE the` | (0, 3, 7) |
| `the the the` | (0, 3, 7) and (4, 7, 11) |
| `été été` | (0, 5, 11) |
| `🙂 the the` | (5, 8, 12) |
| Two lines of `the the` separated by one LF | (0, 3, 7) and (8, 11, 15) |
| `the` repeated with a tab, LF, two spaces or a nonbreaking space | None |
| `ÉTÉ été`, `the — the`, `the the.`, `a a`, `the`, empty input | None |

Also tested one through 130 copies of `été` separated by single spaces. For each
adjacent pair at zero-based index `i` expect `(6i, 6i + 5, 6i + 11)`. At 129 words
all 128 findings fit. At 130 the whole result fails. This is a scan of one supplied
string. A host need not project multiple lines into one paragraph. No SDK, projection,
protected range, anchor lifetime, tracked edit or undo ran. Keep these cases for the
[installed comparison](../roadmap.md#the-text-pair).

## Which old behavior needs a new test

**Current EffectCraft** at `c365cc90aa69` loads folders and installed library entries, starts
opted-in helpers and runs startup scripts before opening a project. Control mode skips recovery
(`apps/effectcraft/src/main.rs:579–601`). Test normal recovery separately. From the first
candidate install isolate startup and exercise menu, command, CLI and automation routes.
A second live loader invalidates the proof.

The current `crates/engine/src/system/library.rs:974–999` can download and execute a sample
before installation. It looks up a cached preview by ID and version. The test in
`crates/host/tests/it/library.rs:263–298` expects 24 frames with no install or registration.
Exercise two different digests with the same label. Require inert inspection and fresh
authorization for execution. A preview after enabling cannot establish pre-install preview
parity. [Cutover](../migration.md#7-effectcraft-adapter-and-cutover) stays open for that gap.

**Archived EffectCraft** at `fd39adc29334` loads both Lumen variants with `load_for_session`
(`crates/plugin/tests/it/lumen.rs:74–82`). In the archived kit, `crates/plugin-host/src/lifecycle.rs:844–857`
routes that to development and lines 378–388 supply the requested permissions. Retain
the pixel comparisons. Repeat with real installed consent, denial and revocation. The
multiscale port and the [paired coverage fixture](../roadmap.md#what-the-video-comparison-must-show)
require separate packages and reference results.
