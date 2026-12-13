# G3 · The author loop for two authors

13 December 2026, 13:51–14:30 UTC · Design sub-agent G3. Planning only. No code, build or app run.

**Evidence tags.** `source` is a pinned file and line. `paper` is a plan chapter line. `measured` is a run
recorded elsewhere and named. `hypothesis` is a proposed fix or an unrun test. `K` is
`plugins-craft-extensions` at **`7c9c70be34e1`**, the pin. `Ka` is the same repo at the archive commit
**`68bd8c3e27f5`** (W10 table, [W10-base.md:21–22](W10-base.md)). `Ka` is history to read, never a base
(RULES 4, [D1:69–70](D1-core.md)). Plan chapter paths are relative to `docs/system/` at plugins-home
`923a2a2`. Other pins: EffectCraft `c365cc90aa69`, FilmCraft `05825bc05f5a`.

## Decision

1. **Correct the inherited evidence first.** The kit pin has no `craft-ext`. `K` holds two crates,
   `craft-ext-core` and `craft-ext-store` (`source` K `Cargo.toml:1–3` with `members = ["crates/*"]`, and
   K `README.md:34–35`). There is no `crates/cli`, no SDK, no host and no test crate at the pin. The
   `craft-ext` with `new` (6 templates), `build`, `pack`, `check`, `render --compare`, `bench`, `dev`, `pin` and
   `store` exists only at `Ka` (`Ka crates/cli/src/main.rs:20–28`). Every row below therefore splits
   "exists at the pin" from "archive reference".
2. **At the pin, a Rust author has no route through 10 of the 12 steps.** Only packing input checks and
   local install exist, and those use the old `craft-extension.json` format. A no-code author can install
   a `resource` package, but no app reads it (K `README.md:7`, "No app or launcher ships it yet").
3. **The decision-changing observation holds. Add a gate requirement to the first kit.** Three current
   routes skip approval or consent. None of them lets an author see what the user will see.
   - At the pin, `Store::install_zip` turns a package **on** for every app it names
     (`source` K `crates/ext-store/src/store.rs:200–202`). A test asserts it
     (K `crates/ext-store/src/store/tests.rs:112–118`). The state file has no approval record at all
     (K `crates/ext-store/src/state.rs:35–44`). The only install route bypasses approval.
   - At the pin, any non-empty permission list is refused at parse
     (K `crates/ext-core/src/manifest.rs:174–176`). The permission prompt cannot be exercised.
   - In `Ka`, the dev path grants every permission the manifest asks for
     (`Ka crates/plugin-host/src/lifecycle.rs:378–388`, reached from `load_for_session` at `:844–855`).
     The test harness does the same (`Ka crates/plugin-host/src/testing.rs:765–772`). The CLI approves a
     digest with no sheet (`Ka crates/cli/src/store.rs:108–118`).

   The plan forbids all three: "same rules in development" ([tooling.md:20–21](../../tooling.md)),
   "no production grant inheritance" ([permissions.md:1241–1246](../../permissions.md)), "Install off"
   ([ui.md:1425](../../ui.md), [roadmap.md:73](../../roadmap.md)). But the Kit gate takes only "the pin,
   build and inspection tools from 33" ([roadmap.md:68](../../roadmap.md)). Dev reload and CLI workflows
   wait for steps 33–35 ([D1:564](D1-core.md)). Trust and E2 come later
   ([roadmap.md:70,73](../../roadmap.md)). Between Kit and step 33 the only quick route anyone could reach
   for is the archived one. **Proposed gate addition (hypothesis):** the Kit gate must show that a file
   install lands off in every named app and that no author route, test harness or CLI command can
   reach Active without the host's own enable decision. The test is gap 2 below.
4. **Scope of the consent risk for these two authors.** A `raster.effect` Processor makes no host calls
   ([limits.md:51](../../limits.md)). A preset grants nothing ([permissions.md:1246](../../permissions.md)).
   So both authors face the **Enable** step with plain disclosures ([ui.md:1426–1427](../../ui.md)), not
   a permission sheet. The gate matters anyway, because Enable is exactly the step the pin skips.
5. **Recommendation (hypothesis).** Ship a minimal, consent-true loop as part of the first kit, not after
   step 33: `new` (`raster.effect` graph and kernel paths, `asset-pack`), `build`, `test` (native and
   packed Wasm on the fake host), `pack --twice`, `inspect`, then install off and Enable in the app.
   Defer live reload and in-app debugging. Until they exist, the author reloads by packing and using
   Update, which already passes the real verifier and consent.

## Journey 1 · Rust SDK author, one `raster.effect` in EffectCraft and FilmCraft

Columns: what exists at the pin (`source`), the archive reference (`source`, not shipped), the plan
(`paper`), the gap and the smallest fix (`hypothesis`).

| Step | Command or surface | Exists at pin 7c9c70be34e1 | Archive reference 68bd8c3e27f5 | Plan promise | Gap | Smallest fix |
|---|---|---|---|---|---|---|
| Scaffold | `craft-ext new paper --template raster.effect --path graph\|kernel` | Nothing. No CLI crate (K `Cargo.toml:3`). | Six API 3 templates, "effect, gpu-effect, panel, tool, task, data" (`Ka crates/cli/src/new.rs:95`). | Templates named by kind, kit pinned by exact rev, writes `Craft.toml`, tests and CI ([tooling.md:499–521](../../tooling.md)). D1 asks for `new` at the first gates ([D1:181](D1-core.md)). | No scaffold. The archive one writes API 3 packages, which must never load ([D1:91](D1-core.md)). | Port `new.rs` and `kit.rs` with two templates only: `raster.effect --path graph` and `--path kernel`, the two first-kit paths ([D1:56](D1-core.md)). |
| Edit | `src/lib.rs` on `craft-plugin`, `Craft.toml` | No SDK crate. The package type exists, but `Kind::Plugin` allows exactly one file, `plugin.wasm` (K `crates/ext-core/src/manifest.rs:43,227–233`). It also requires `compat.interface` (`:193–195`). | `Plugin` builder and `export!` (cited by [tooling.md:1815](../../tooling.md)). | `raster.effect` trait and graph path ([sdk.md:800–884](../../sdk.md)), `#[derive(Params)]` ([sdk.md:473](../../sdk.md)), generated manifest ([tooling.md:374](../../tooling.md)). | No SDK. The pin's one-file plugin cannot hold the D1 package, which has 4 members (wasm, `plugin.json`, locale, preset; [D1:185–190](D1-core.md)). | SDK crate with `Params`, the trait and `export!`. Replace the one-file plugin rule with the `plugin.json` envelope (migration steps 1–8). |
| Live reload | `craft-ext dev --app effectcraft` | Nothing. | Polls every 1 s (`Ka crates/cli/src/dev.rs:15`) on unauthenticated TCP 127.0.0.1:9877 (`:14,70`) and sends `plugin.load` with a path (`:125`). The watcher skips `Cargo.lock` (`:33`). On reload the host **stops the old instance first** and cancels its work (`Ka crates/plugin-host/src/lifecycle.rs:366,434–441`). | Stage beside the active digest. Swap at idle for new uses only. Keep old placements, Job cursors and exports on their pin. Release old modules after the last use ([engine.md:525–540](../../engine.md), [tooling.md:995–1033](../../tooling.md)). Deferred to steps 33–35 ([D1:564](D1-core.md), [roadmap.md:214](../../roadmap.md)). | **Counterexample 1.** A render job that holds the old instance is cancelled by `cancel_all`, not finished on its pin. A load failure after `stop` leaves nothing running. The archive also misses a changed lockfile and a same-length edit with a restored mtime (`measured`, [author-workflow.md:308–311](../../research/author-workflow.md)). | No dev link in the first kit. Reload is `pack`, then Update in the development profile. When step 33 lands, key modules by digest with a reference count and route only new uses. Test: gap 4. |
| Debugging | Fake host: `craft-ext run`, then `run --capture --rebuild --debug` under lldb | Nothing. | No debugger hook. Per-call epoch deadlines trap a long call (`Ka crates/plugin-host/src/runtime/wasm.rs:176,223–227`). | Breakpoints only on an offline capture replay, or `dev --debug-info` in a dedicated synthetic process ([tooling.md:1442–1454](../../tooling.md)). Never extend a deadline by pausing `call.elapsed` ([limits.md:82](../../limits.md)). Guest-only stepping is open ([tooling.md:1826](../../tooling.md)). | **Counterexample 2.** A guest paused in an app call overruns the preview limit of 100 ms work / 250 ms elapsed ([limits.md:55](../../limits.md)). Three overruns pause the entry ([limits.md:94–95](../../limits.md)). Views wait in a mailbox, not on the UI thread ([engine.md:555](../../engine.md)), so the UI keeps running, but the in-app session is useless for stepping. Capture replay needs admission machinery that is not in the first kit. | Make native `cargo test` of the same entry the first debugger target. One suite runs natively and as Wasm ([tooling.md:1057–1059](../../tooling.md)), and a native test is an ordinary process. State in `doc` that in-app breakpoints are refused. |
| Profiling | `craft-ext bench`, then Developer ▸ Calls and Profile | Nothing. | `bench` prints the sandboxed/native ratio per effect (`Ka crates/cli/src/render.rs:65–88`). | Cold and warm costs separately, `--save` and `--compare` ([tooling.md:844–898](../../tooling.md)). In-app Calls, Plan and `GuestProfiler` tabs ([tooling.md:1499–1517](../../tooling.md)). "Measurement receipts for the first gates" ([D1:182](D1-core.md)). | No in-host profile until the developer tools exist. Fake-host timings exclude app scheduling and sinks ([tooling.md:1516–1517](../../tooling.md)). | Ship fake-host `bench` with the fixture receipt first. Add the per-entry Resources counters ([ui.md:1419](../../ui.md)) before the full Profile tab. |
| Unit tests | `craft-ext test`, `craft-plugin-test` | Nothing for plugins. | `TestPlugin::load` grants every declared permission (`Ka crates/plugin-host/src/testing.rs:765–772`). | `TestHost` with the real gate, typed params and properties ([tooling.md:1063–1101](../../tooling.md)). Native, then `CRAFT_TEST_RUNTIME=wasm` on the packed module ([tooling.md:699–702](../../tooling.md)). | No test crate. The archive default grants everything, so no test ever sees a denial. | `TestHost` with no grants by default. For a Processor there is nothing to grant, so the default changes nothing here and protects later kinds. |
| Golden-image test | `out.assert_golden("…exr", Tolerance::cpu())`, `test --bless`, `--gpu require` | Nothing. | 8-bit PNG goldens with a per-channel `u8` tolerance (`Ka crates/cli/src/fixture.rs:86–115`). The harness runs a GPU plan only on its CPU twin (`Ka crates/plugin-host/src/testing.rs:1328`). | OpenEXR f32 goldens. `Tolerance::cpu()` is exact. `Tolerance::gpu()` allows a maximum normalised error of 0.001 and RMS 0.0001 ([tooling.md:1097–1101](../../tooling.md), [BM1:116](BM1-benchmarks.md)). App runs use `test.apps.<app>` tolerances ([tooling.md:1300](../../tooling.md)). | **Counterexample 3.** `--bless` "rewrites the goldens that differ" ([tooling.md:704](../../tooling.md)) without naming the route that wrote them. A golden blessed on the author's GPU then meets an exact CPU check in a GPU-less host. A GPU-less writer needs its own qualified route ([D1:583](D1-core.md)). | Record the route and device in each golden. Bless only from the exact CPU route on the fake host. Compare every GPU and in-host route against it under its agreement rule. Test: gap 3. |
| In-host conformance | `craft-ext test --app effectcraft`, `--app filmcraft`; `validate --level 7 --app` | Nothing. EffectCraft at its pin has its own wasmi loader with no imports (`source` EC `crates/plugin/src/lib.rs:1–28@c365cc90aa69`). FilmCraft at its pin has no plugin loader, only a Plugins… menu item and native effect presets (`source` FC `crates/ui-egui/src/menus.rs:217`, `crates/engine/src/presets.rs:1–19@05825bc05f5a`). | No headless runner. | Headless runner per app, same digest, real pipelines ([tooling.md:1290–1310](../../tooling.md)). Levels 2–7 in the app ([tooling.md:1381–1383](../../tooling.md)). "Include the step 33 runner at first code use" ([D1:75](D1-core.md)). | Runner not built. FilmCraft needs its adapter first (F0, [roadmap.md:80](../../roadmap.md)). | One runner contract used by both apps, starting with the N2 driver ([N2:133](N2-writer-path.md)). The same test asserts equal output for the same digest in both hosts. |
| Docs | `craft-ext doc --sdk`, `--app`, `--explain <code>` | `README.md` only. | No `doc` command (`Ka crates/cli/src/main.rs:20–28`). | Kinds, operations, limits, error pages and per-app guides generated from the wire registry and offers ([tooling.md:900–912,1598–1614](../../tooling.md)). | Only the error pages matter on day one. Every failure prints a code. | Generate `doc --explain` from the `ErrorCode` table first. Rustdoc covers the SDK. |
| Packing | `craft-ext pack --twice`, `inspect` | Read side only: the manifest is capped and parsed (K `crates/ext-core/src/manifest.rs:153–166`) and the archive is unpacked with caps of 300 MiB and a ratio of 200 (K `crates/ext-store/src/unpack.rs:28–31`). No packer. | Stored ZIP with a fixed time (`Ka crates/cli/src/pack.rs:134–137`). | Deterministic Deflate-9 ZIP, generated `plugin.json`, reopen with the installer parser, two builds compared ([tooling.md:718–731](../../tooling.md), [D1:176–182](D1-core.md)). | **Counterexample 4.** At the pin an extra permission cannot be expressed. In the plan, permissions come from `type Access` ([tooling.md:239,458](../../tooling.md)), so a hand edit cannot drift. But no `check` row catches a declared operation that the code never uses ([tooling.md:537–548](../../tooling.md)). In the archive, a dev run grants it anyway, so the author never sees the wider sheet. | `check` refuses any `Access` on a Processor entry, because it can make no host call. For session kinds, report declared operations that no test exercised, from the test receipts. |
| Local install | Plugins ▸ Install from file | `Store::install_file(path, Tier::FromFile)` stages and installs atomically (K `crates/ext-store/src/store.rs:141–159`). The same version is refused as `AlreadyInstalled` (`:186–188`) and a lower one as `Downgrade` (`:183–185`). | Approval by listed folder digest through `store enable --digest` (`Ka crates/cli/src/store.rs:109`, tested at `:448–460`); `registry.rs:1138` is the load-time approval check, corrected after H4. | Verify off the UI thread, install off, and treat a changed digest as Update ([ui.md:1423–1432](../../ui.md)). | Identity is the version, not the content. Every repack during development needs a version bump or an uninstall. Neither app links the kit yet ([LEAD-base-resolution.md:41](LEAD-base-resolution.md)). | Key installed content by digest. In the development profile, the same version with a new digest is an Update. |
| Approval | Enable in Plugins, per app | **None.** Install enables the package for every app it names (K `crates/ext-store/src/store.rs:200–202`). | Digest approval through the registry, plus a CLI path with no sheet (`Ka crates/cli/src/store.rs:108–118`). | Install off. Enable through a host-owned surface with plain disclosures for grant-free entries ([ui.md:1425–1427](../../ui.md), [permissions.md:1151–1210](../../permissions.md)). Fresh approval in FilmCraft ([roadmap.md:80](../../roadmap.md)). | Decision-changing (§Decision 3). | Add an off state and a per-app, per-profile approved digest to the store state. Test: gap 2. |

## Journey 2 · No-code author, a preset pack or graph pack

**Kind.** The first kit has one code-free kind, `asset.preset@1.0`, "targeting a local entry"
([D1:57](D1-core.md)). A graph pack has no first-kit kind. In the destination it is `asset.template` or
`asset.snippet` ([kinds.md:1670,1898](../../kinds.md)). For a compound effect, a preset can carry the graph
in typed `state` ([persistence.md:1121–1122](../../persistence.md)). That needs a host compound-effect
target, which no first offer lists (`hypothesis`). The rows below cover the preset pack. They mark the
graph pack where it differs.

| Step | Command or surface | Exists at pin 7c9c70be34e1 | Archive reference 68bd8c3e27f5 | Plan promise | Gap | Smallest fix |
|---|---|---|---|---|---|---|
| Scaffold | `craft-ext new looks --template asset-pack` | Nothing. | `new --template data` writes an API 3 LUT pack (`Ka crates/cli/src/new.rs:102,160`; `templates/data-plugin.json:2` reads `"api": 3`). | No-Rust templates `asset-pack` and `asset.shader` ([tooling.md:517](../../tooling.md)). | No scaffold. No graph-pack template exists in any source. | An `asset-pack` template that asks for the target package file and writes one typed preset. |
| Edit | `presets/<entry-id>/<preset-id>.toml` | Nothing typed. A `resource` package may hold 512 files and 256 MiB in total (K `crates/ext-core/src/manifest.rs:44`) with no required file (`:230`), but nothing checks content. | None. | Values, state and stages checked against the entry's schema at pack ([sdk.md:689–725](../../sdk.md), [persistence.md:1084–1108](../../persistence.md)). | The schema comes from the author's own package. An author who does not own the effect has no supported way to read its schema. A loose preset must carry the target's full pin, including its digest ([persistence.md:1104–1108](../../persistence.md)). | `check --target <file.craftplugin>` reads the target's `plugin.json` statically, with no code run, and types the TOML against it. Test: gap 5. |
| Live reload | Repack, then Update | Nothing. | None for data. | An asset-only change re-checks against the descriptor and repacks. The app rebinds the new digest ([tooling.md:1014–1018](../../tooling.md)). | The dev link is deferred ([D1:564](D1-core.md)). For data it is not needed. | File Update in the development profile. No dev link for data packages. |
| Debugging | `check` diagnostics | Parse errors without a position (K `crates/ext-core/src/manifest.rs:159,163`, `NotReadable`). | None. | C3101 "preset off schema" ([tooling.md:542](../../tooling.md)). Every diagnostic has a code, a place and a fix ([tooling.md:21–22](../../tooling.md)). | The place must be the TOML key with its line and column, or a no-code author is stuck. | C3101 carries `file:line:col` of the offending key and the expected type from the target schema. |
| Profiling | None needed | — | — | Presets run no code ([kinds.md:1664](../../kinds.md)). | None. A graph pack runs host kernels. Its cost appears in the read-only Plan tab ([tooling.md:1507](../../tooling.md)). | None for the first kit. |
| Unit tests | `craft-ext validate` level 1 | Nothing. | None. | C7007 checks presets against the schema ([tooling.md:1323](../../tooling.md)). A project without Rust uses `validate` and data fixtures ([tooling.md:701–703](../../tooling.md)). | Schema validity is checked. The rendered effect of the preset is not. | Same as golden below. |
| Golden-image test | `craft-ext test` with a declarative golden | Nothing. | None. | Goldens exist only as Rust `assert_golden` ([tooling.md:1080](../../tooling.md)). | A no-code author cannot assert what the preset looks like without writing Rust. Counterexample 3 applies through the target effect too. | A `[[golden]]` table in `Craft.toml`: preset, pattern, size and EXR path. `test` renders it on the fake host through the target package file, CPU route only. |
| In-host conformance | E2 and F0: "Enable only the preset at L0" | Nothing. | None. | Explicit apply through the same native draft ([D1:57](D1-core.md), [roadmap.md:73,80](../../roadmap.md)). | Apply needs the Draft gate ([roadmap.md:71](../../roadmap.md)). | None beyond the planned gates. Add the target-missing case below. |
| Docs | `craft-ext doc --app effectcraft` | Nothing. | None. | Per-app guide of slots, kinds and host features generated from the offer ([tooling.md:1610](../../tooling.md)). | Host-feature targets (built-in effects, develop settings, [kinds.md:1664](../../kinds.md)) need a schema the author can read. | `doc --app` lists every presettable target with its parameter schema. |
| Packing | `craft-ext pack --twice` | Read-side checks only, as in journey 1. | Stored ZIP (`Ka crates/cli/src/pack.rs:134–137`). | Canonical `.craftpreset` members. Code-free packages are regenerated twice from source ([sdk.md:691–692](../../sdk.md), [tooling.md:729–730](../../tooling.md)). | No packer. | Same packer as journey 1. |
| Local install | Install from file | `install_file` as in journey 1. A `resource` package installs too (K `crates/ext-store/src/store.rs:151–159`). | As journey 1. | As journey 1. | No app reads `resource` packages (K `README.md:7`). | As journey 1. |
| Approval | Enable at L0, no grants | **None.** The package is on at install (K `crates/ext-store/src/store.rs:200–202`). | As journey 1. | "Project and preset data never grant permissions" ([permissions.md:1246](../../permissions.md)). A disabled, missing or differently pinned target makes the preset ineligible ([D1:57](D1-core.md)). | The pin skips Enable. When the target updates, an exact-digest pin makes every preset in the pack ineligible. | Install off. Show the missing-target reason on the preset row. Test: gap 5. |

## The five gaps that cost an author the most time

Each test is `hypothesis` until run. Each names its null outcome: what a do-nothing implementation
or plugin leaves, and why that fails the test.

1. **No author CLI at the pin.** Without it there is no loop at all.
   **Acceptance test** `new_test_pack_twice_from_empty_dir`: from an empty directory with only `rustup`
   and one kit commit, `craft-ext new paper --template raster.effect`, `craft-ext test`, then
   `craft-ext pack --twice` all exit 0. The two packs have equal SHA-256 transport digests, and
   `inspect` reports one `raster.effect@1.0` entry with no permissions. The template's golden
   compares against an independently computed ramp result.
   **Null:** a template whose `plan` returns its input unchanged must fail that golden. A packer that
   writes nothing leaves no file and fails the digest step.
2. **Install turns code on with no approval, and identity is the version.** Decision 3.
   **Acceptance test** `file_install_lands_off_and_redigest_is_update`: install `paper.craftplugin`
   naming EffectCraft and FilmCraft. `Reader::installed_for` returns nothing for either app until the host
   records an Enable for that app, profile and digest. A second file with the same version and a new
   digest yields Update, not `AlreadyInstalled`. No CLI command, test harness or dev request can create
   the Enable record; each attempt returns a refusal and leaves the state generation unchanged.
   **Null:** today's store passes the first install and fails the test at once, because
   K `store/tests.rs:117` shows the package already on. A store that writes nothing leaves no record
   and fails the install assertion.
3. **The golden route is unrecorded.** This costs the most time later, because the failure shows up
   on a user's machine, not the author's.
   **Acceptance test** `golden_records_route_and_cpu_is_the_reference`: build a kernel whose GPU
   route fuses a multiply-add and differs from the CPU route by about 1e-6 in some samples. `test --bless`
   on a machine with a GPU writes the golden from the CPU route and stores `route = cpu-exact` in it.
   `test --gpu require` passes under `Tolerance::gpu()`. Swapping in a golden written from the GPU route
   makes the exact CPU check fail and name both routes.
   **Null:** a do-nothing effect leaves the ramp unchanged and fails the golden on both routes.
4. **Reload cancels work on the old build.** This blocks every edit-and-look cycle once a render is
   running.
   **Acceptance test** `reload_keeps_inflight_render_on_old_digest`: on the fake host with a fake clock,
   start an offline render of placement P on digest A. Stage digest B with the same entry and swap at
   idle. P's render finishes with A's bytes and a receipt naming A. A new placement renders with B.
   A's module is released only after P's render returns: its reference count reaches 0 then and not
   before. A failed load of B leaves A serving new uses.
   **Null:** a no-op reload leaves A for new uses and fails the assertion on the new placement. The
   archive behaviour (stop first, then `cancel_all`) fails the assertion on P.
5. **A no-code author cannot target an effect they do not own, and an exact pin breaks on every update.**
   This is a blocker, not a slowdown.
   **Acceptance test** `preset_pack_checks_against_target_file_and_reports_target_change`:
   `craft-ext check --target glow-1.0.craftplugin` types `presets/glow/dream.toml` against Glow's
   schema without running code. The guest call counter stays 0. A wrong type fails with C3101 at the
   key's line and column. Installing the pack beside Glow 1.0 makes the preset eligible. Updating Glow
   to 1.1 with an unchanged schema shows the preset row as "target changed" with the reason, never as
   applied silently and never as removed.
   **Null:** a pack with an empty `values` table applies nothing. The test fails, because the rendered
   result through Glow must differ from Glow's defaults.

**Next, outside the five:** in-app breakpoints. They are unworkable by design (counterexample 2).
The cost is low while native `cargo test` runs the same entry code. It rises when a bug only shows in
the host.

## What I could not verify

- Nothing was built or run. All tests above are unrun.
- That the plan's `check` refuses an `Access` type on a Processor entry. [limits.md:51](../../limits.md)
  says a Processor makes no host calls; I found no check row that enforces it at build.
- The default grants of the plan's `TestHost`. [tooling.md:1076](../../tooling.md) shows
  `.grants(Grants::none())` as an option, not the default.
- Whether D1's "targeting a local entry" ([D1:57](D1-core.md)) excludes cross-package presets, or only
  describes the E1 fixture.
- The graph-pack route through a compound-effect preset. No first offer lists that target.

## Pin citations for the spot check

Every "exists at pin" claim, at `plugins-craft-extensions@7c9c70be34e1`. Read each with
`git --no-lazy-fetch show 7c9c70be34e1:<path>`.

| # | File:line | Claim |
|---:|---|---|
| 1 | `Cargo.toml:3` | Workspace members are `crates/*`. The tree holds only `ext-core` and `ext-store`. |
| 2 | `README.md:7` | No app or launcher ships the kit yet. |
| 3 | `README.md:34–35` | The two crates and what they hold. |
| 4 | `crates/ext-core/src/manifest.rs:43` | A plugin package holds 1 file of up to 32 MiB. |
| 5 | `crates/ext-core/src/manifest.rs:44` | A resource package holds up to 512 files and 256 MiB. |
| 6 | `crates/ext-core/src/manifest.rs:153–166` | The manifest is size-capped, then parsed and validated. |
| 7 | `crates/ext-core/src/manifest.rs:174–176` | Any permission is refused. |
| 8 | `crates/ext-core/src/manifest.rs:193–195` | A plugin must name an interface version. |
| 9 | `crates/ext-core/src/manifest.rs:227–233` | A plugin must carry `plugin.wasm`. |
| 10 | `crates/ext-store/src/unpack.rs:28–31` | Archive cap 300 MiB, ratio 200. |
| 11 | `crates/ext-store/src/store.rs:141–159` | Install from memory and from a file. |
| 12 | `crates/ext-store/src/store.rs:183–188` | A downgrade and the same version are refused. |
| 13 | `crates/ext-store/src/store.rs:200–202` | Install enables the package for each app it names. |
| 14 | `crates/ext-store/src/state.rs:35–44` | State holds installed, enabled and theme choice, and no approval. |
| 15 | `crates/ext-store/src/store/tests.rs:112–118` | A test asserts that a plugin is on after install. |
| 16 | `crates/ext-store/src/reader.rs:58–66` | Apps see only enabled packages. |
