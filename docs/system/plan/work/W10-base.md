# W10 · Base gate for the first video proof

Base remains open. The isolated kit dependency resolved from locally seeded Git
objects. Full offline EC and FC graphs stopped on unrelated Git cache misses.
The native controls and reader behavior below are source findings. No app,
renderer, or reader was run in W10.

**Evidence tags.** `source` is a pinned location. `measured` is an invocation and
retained output. `paper` is a proposed gate or fixture. `hypothesis` requires a
later run. EC, FC, K, and H in paths stand for `plugins-effectcraft`,
`plugins-filmcraft`, `plugins-craft-extensions`, and `plugins-home`. Short
revisions below refer to the full commits in this table and in
[W10-locks.tsv](W10-locks.tsv).

## 1. Snapshots and owning workspaces

| Tree | Exact commit | Use |
|---|---|---|
| EC | `c365cc90aa69966e73eee78e0e95263078dd5b40` | Clean `effectcraft-cli`, project and native renderer |
| FC | `05825bc05f5a007b2925fc7d830aa86eacabacdc` | Clean `filmcraft-cli`, flat and folder project formats |
| K | `7c9c70be34e13d9c14508b7bc746feee00eecd9f` | Clean extension and store baseline |
| K archive | `68bd8c3e27f517fb432c9d9da2d6b9fc75b38d95` | Read-only checker and 11-crate kit reference |

`source` H/docs/redesign/BASELINES.md:8,12,14,22,27@cd78a9fddd26.
Both app roots own the CLI locks (EC/Cargo.toml:1–4 and FC/Cargo.toml:1–4 at their
pins). EC also has a separate legacy guest workspace with its own lock
(EC/examples/plugins/posterize-bands/Cargo.toml:1–13 and Cargo.lock:3–7@c365cc90aa69).
The app-level `.cargo/config.toml:1–2` at both pins defines the xtask alias.
Pinned manifest and lock searches show neither app consuming K. EC uses its own
`effectcraft-plugin` in the host (EC/Cargo.toml:67,89,
EC/crates/host/Cargo.toml:20–25, EC/crates/plugin/Cargo.toml:13–20@c365cc90aa69).
K/Cargo.toml:1–15 and K/Cargo.lock:62–79@7c9c70be34e1 identify the clean
`craft-ext-core` and `craft-ext-store`. The clean store also has a craft-libs
dependency of its own (K/crates/ext-store/Cargo.toml:13–19@7c9c70be34e1).
The archive workspace declarations are at K/Cargo.toml:1–18@68bd8c3e27f5.
The archived EC pin `85982bbafa47` belongs to that earlier integration
(H/docs/system/research/delivery-review.md:19–22@cd78a9fddd26).

`paper` EC, FC and K in their registered forks are the implementation targets.
Record the registered repository, authorized project branch, reviewed head,
owning workspace, manifest, lock, target, selected package/features and exact
CLI binary for each case. For Base use the clean originals plus reviewed scratch
overlays when exercising an integration pin. H/docs/system/roadmap.md:61–70 and
H/docs/NEXT-WORK.md:18–30@cd78a9fddd26 make Base the precondition for E0, D-read
and R. Migration steps 1 and 33 cover kit membership and tooling. Step 13 is
the two-compositor Rust probe at A (H/docs/system/migration.md:922–942@cd78a9fddd26).

## 2. U1 · Move exact Git objects locally

`measured` See the run ledger in §6. A minimal consumer imports the clean
`craft-ext-core` at the full SHA above. The path cases use a scratch copy of
pinned kit manifests and Rust sources. The app cases copy pinned manifests and
root locks and use empty source files for Cargo target discovery. Their
`--no-deps` JSON describes workspace declarations only.

| Dependency in the scratch manifest | Offline result | What the kit row says |
|---|---|---|
| `git = "file:///home/ash/Projects/artCraft/work/plugin-system/plugins-craft-extensions", rev = "<SHA>"` | Cold cache exits 101 even though the repository is local. After importing objects into that URL's Cargo cache, exits 0, including a locked replay. | `git+file:///home/ash/Projects/artCraft/work/plugin-system/plugins-craft-extensions?rev=<SHA>#<SHA>` |
| `path = "../kit-path/crates/ext-core"` | Exits 0. | `craft-ext-core 0.1.0` with no `source`. Metadata source is null. |
| Canonical Git declaration plus `[patch."https://github.com/arnav-hiwarkar/plugins-craft-extensions"]` replacing `craft-ext-core` by that path | Exits 0 even with the canonical Git cache and checkout removed. | Same source-free package row and null metadata source. The original manifest still requests a Git rev. |
| Canonical Git declaration and no patch | Exits 0 with the copied cache, 101 with the cache absent, and 0 after seeding a fresh cache from local kit objects. An unavailable SHA exits 101. | `git+https://github.com/arnav-hiwarkar/plugins-craft-extensions?rev=<SHA>#<SHA>` |

`measured` The copied EC and FC roots hit the same first missing source with
the clean lock and with each of the four integration forms. EC stops at
`cpal` `46a1628163deed5c3304e042897cf061df6e6ab1`
(EC/Cargo.toml:153, EC/apps/effectcraft/Cargo.toml:31, EC/Cargo.lock:1221@c365cc90aa69).
FC stops at the `ecolor` egui patch `c4550042e06a4bb43b2c453464b21e247e295dff`
(FC/Cargo.toml:174, FC/Cargo.lock:3362@05825bc05f5a). These are first blockers.
Neither adapted app graph produced a new lock. Use the isolated results for
Cargo source semantics. Require both complete app graphs for Base.

`paper` Keep the canonical **HTTPS URL and full Git rev** in both proof
manifests, and ship the reviewed Git objects into an isolated Cargo cache on the
proof machine. Pin the Cargo version for cache discovery. Start with fresh
Cargo checkouts and a registry/Git cache supplied by the proof operator. The
transport is a Git pack plus its SHA-256 and the expected commit and tree IDs.
This gives both apps the same package source and allows the final lock shape to
survive publication. Identify hash keys from the pinned Cargo's cache
diagnostics. This run observed `plugins-craft-extensions-e99adc7d1ed2e693` for
the canonical URL and `plugins-craft-extensions-da9facb79f710fad` for the local
URI on Cargo 1.99.1. Treat both as Cargo cache details.

The following cache import was exercised on clean K. The future proof uses
its reviewed candidate SHA. Both commands operate on scratch cache state or
read committed objects and have no network dependency.

```sh
set -euo pipefail
export TMPDIR="$SCRATCH/tmp" CARGO_HOME="$SCRATCH/cargo-home"
export GIT_NO_LAZY_FETCH=1 GIT_ALLOW_PROTOCOL=file
mkdir -p "$TMPDIR" "$CARGO_HOME/git/db"
db="$CARGO_HOME/git/db/$KIT_CACHE_KEY"
printf '%s\n' "$KIT_SHA" |
  git --no-lazy-fetch -C "$KIT" pack-objects --revs --stdout > "$SCRATCH/kit.pack"
sha256sum "$SCRATCH/kit.pack"
git init -q --bare "$db"
git --no-lazy-fetch -C "$db" index-pack --stdin < "$SCRATCH/kit.pack"
git --no-lazy-fetch -C "$db" update-ref refs/proof/input "$KIT_SHA"
test "$(git --no-lazy-fetch -C "$db" rev-parse "$KIT_SHA^{commit}")" = "$KIT_SHA"
test "$(git --no-lazy-fetch -C "$db" rev-parse "$KIT_SHA^{tree}")" = "$KIT_TREE"
```

`source` RULES 24 calls for an exact rev and `craft-ext pin --check`
(H/RULES.md:66–67@cd78a9fddd26). The archive checker rejects a local URI through
its hard-coded URL, skips path declarations and source-free rows, and compares
the lock fragment after checking only that the query starts with `rev=`
(K/crates/cli/src/pin.rs:10,71–97,220–275@68bd8c3e27f5). It can also pool a
healthy consumer with an absent one. Clean K has no `craft-ext` command.
Use the per-consumer checker proposed at H/docs/system/tooling.md:943–962
and the negative cases at H/docs/system/research/delivery-review.md:38–59
(both @cd78a9fddd26). Require the registered URL, requested rev, lock query,
lock fragment and Cargo package ID to agree in each expected consumer graph.
Reject active alternate sources even when another app still resolves the
approved Git pin. A local Git object import satisfies the provenance check.
Publication availability is a later check.

## 3. App dependency inventory

`source` [W10-locks.tsv](W10-locks.tsv) lists declared versions/revs and active
package records as written in the pinned locks, including all craft-libs
sources, egui identities, formats, GPU, runtimes and codec/writer rows relevant
to Base. The lock rows describe potential dependencies. The actual selected
target closure and features require full metadata. FC's `[[patch.unused]]`
rows are excluded (FC/Cargo.lock:11448@05825bc05f5a).

| Area | EC `c365cc90aa69` | FC `05825bc05f5a` |
|---|---|---|
| craft-libs | UI and EC project format `842aedc3b7fd`, timeline and most AV `33be35625e25`, direct EXR `241ed3863a4a`, nightly `1f6c3a21f85e`, linesweeper `98583a57b507`. EXR and XML each have two package sources. EC/Cargo.toml:14–36,103–112,135–144,256–258, EC/Cargo.lock:1463,1478,1491,1881,1897,2146,2156. | `51ae85bca957` for all craft-libs lock package rows, including UI, project format, AV and timeline. FC/Cargo.toml:63–94,105–108,164–173, FC/Cargo.lock:1495,1802,2046,2493,2515,2710. |
| UI and GPU | egui 0.37.0 fork `b9770908e0f3`. wgpu 30.0.1, its core/HAL/types, naga 30.0.1, and local `effectcraft-gpu`. EC/Cargo.toml:127,259–269, EC/crates/gpu/Cargo.toml:21, EC/Cargo.lock:3161,5318,9117. | egui 0.37.0 fork `c4550042e06a`. wgpu 30.0.1, its core/HAL/types, naga 30.0.1, and local `filmcraft-gpu`. FC/Cargo.toml:174–187, FC/crates/gpu/Cargo.toml:19,32, FC/Cargo.lock:3455,6277,10382. |
| Wasm | wasmi and its core, IR and collections 2.0.0. wasmparser 0.228.0 and 0.261.0, wasm-encoder/wat/wast rows in TSV. No Wasmtime row. EC/Cargo.toml:89, EC/Cargo.lock:8823–8915. | No Wasm plugin runtime found in pinned manifests or root `[[package]]` rows. Browser target dependencies alone supply no guest-execution evidence. FC/Cargo.toml:13–119, FC/Cargo.lock:1–11447. |
| Media and codecs | craft-media, craft-audio, craft-video, image, EXR, PNG and FilmCraft media/codecs pinned to `e7345f6e04a9`. Check codec feature declarations at the media and export edges. EC/Cargo.toml:97–117, EC/crates/media/Cargo.toml:24–57, EC/crates/export/Cargo.toml:17–37, EC/Cargo.lock:1325,1639,2094,3562,3661,4749,6404,6417. | Local `filmcraft-codecs` and `filmcraft-media`, craft-audio/video/media at `51ae85bca957`, craft-png and craft-jpeg on exporter edges, image and PNG crate versions in TSV. FC/Cargo.toml:31,85–94, FC/crates/codecs/Cargo.toml:14–24, FC/crates/export/Cargo.toml:13–39, FC/Cargo.lock:3962,4220,5590,7462,7475. |

## 4. Native controls and output identity

| Host | Existing CPU effect and native control | Existing headless file route |
|---|---|---|
| EC | **Glow**, `ec.stylize.glow`, `crates/effects/src/misc.rs::glow`. For alpha growth use Alpha Channel, Original Colors and On Top/Add. Fix nonzero intensity and compare against the same comp with the effect disabled. `source` EC/crates/effects/src/misc.rs:242–318,871–894@c365cc90aa69. | `effectcraft-cli --project control.ecproj render-frame --comp Proof --frame 0 --transparent --out frame.png --json`. Queue route `render --comp Proof --out queue.png --format png --start 0 --end 0.04 --fps 25 --channels rgba --json`. No `--gpu`. Capture the actual output path(s), including sequence naming. `source` EC/apps/effectcraft-cli/src/main.rs:118–132,510–544,841–869,1016–1109,1147–1165@c365cc90aa69. |
| FC | **Alpha Glow (Legacy)**, `alpha_glow`, `crates/render/src/vfx/lights.rs::alpha_glow`, reached via `vfx::apply`. Use a transparent plate, nonzero brightness and Fade Out. Match the source and output against a disabled control. `source` FC/crates/project/src/effect/vfx.rs:923–935, FC/crates/render/src/vfx.rs:534–540,582, FC/crates/render/src/vfx/lights.rs:356–389@05825bc05f5a. | `filmcraft-cli --project control.fcproj render --seconds 0 --out frame.png` writes over black on CPU. For actual alpha writer proof use `export writer.png --format png --start 0 --end 0.04 --gpu-rendering off --no-audio --settings '{"alpha":true}'` with a 25 fps sequence. Expect `writer000.png` for the one-frame range. `source` FC/apps/filmcraft-cli/src/main.rs:183–203,517–609,754–770, FC/crates/engine/src/lib.rs:1648–1659, FC/crates/export/src/format.rs:265–266,315, FC/crates/export/src/pipeline.rs:234–248,378, FC/crates/export/src/run.rs:250–263 and FC/crates/export/src/pcm.rs:41–55@05825bc05f5a. |

`paper` These are per-host native pixel, writer and timing controls at fixed
quality. Measure each against its own disabled and repeated reference, with
identical input, parameters, output extent, scale, depth, working space,
conversion and sink. EC uses a Gaussian with optional padding and FC blurs
alpha and composites tinted light behind the input. Their work and pixels
differ from Coverage fixture v1. For an **equal-quality plugin speed ratio** or
plugin pixel verdict, use the native Rust operation at A with the exact
Coverage v1 formula and the same host attachment, halo, output and encoder
(see H/docs/redesign/pair/README.md:32–52 and H/docs/system/roadmap.md:67,99–118
@cd78a9fddd26). Use paired runs on one machine, record CPU and elapsed times
and dispersions for render and render plus write separately. Establish the CPU
timing control above and refuse a cross-algorithm speed claim.

`paper` Use a generated asymmetric transparent plate on an odd grid, a bright
impulse, two strengths, a bypass, and black and white backing variants. Keep
a native SDR writer plate for Base and the linear float coverage oracle for A.
Freeze project, source, frame tick, color/alpha policy and expected sentinels
before running the driver. The receipts need three views of identity:

- **Frame:** SHA-256 over canonical frame metadata and ordered pixels at the
  compositor output, with a separate pre-writer digest after declared color
  conversion. Fix dimensions, channel order, precision and alpha convention.
  Compare decoded writer pixels to the independent converted reference and
  keep first mismatch coordinates and actual alpha. FC Program PNG over black
  only supports the over-black check.
- **File:** SHA-256 of bytes at each actual writer path, file count, decoded
  dimensions and ordered frame or tick. Byte identity is a deterministic
  encoder/replay check when that encoding is fixed. Decoded comparison is the
  pixel verdict. Require both strengths to differ where the reference predicts.
- **Freshness:** Run in an exclusive empty output directory, require exact
  artifact names and counts, a successful command and freshly created regular
  files. Fail if a pre-existing file is present, a writer returns without
  producing its file, or a file appears outside the run. Seed the stale test
  with **correct** prior bytes. Equal digests in fresh directories are valid.
  Add an independent fresh wrong-pixels case with valid PNG and matching shape.

## 5. U7 · Project readers and preservation

`source` **EC flat JSON and XML copy.** `Project::from_json_repaired`
deserializes typed `Project`, checks schema and repairs. Save serializes a new
envelope with typed view and project flattened into the file. The two
`flatten` attributes flatten the typed fields. The library header reads
only the schema and writer information. The app accepts current schema 2
and rejects newer schema. A newer `savedBy` within schema still opens with
a warning and can be saved. EC/crates/project/src/item.rs:367–417,
EC/crates/project/src/lib.rs:59–78, EC/crates/engine/src/cmd/file.rs:62–115
@c365cc90aa69 and craft-libs/crates/ecproj-format/src/lib.rs:66–83,92–158
@842aedc3b7fd.

At that schema, new project-level package and blob references, fields on
layers or effect `PropGroup`, and fields added to typed properties disappear
on normal re-save. A placement represented using already-typed fields such as
a group match ID and existing value cases can deserialize as data. A new
enum tag inside a known typed field makes deserialization fail. Use separate
fixtures for new fields and new tags. EC/crates/project/src/layer.rs:598–643,
EC/crates/project/src/props.rs:59–92,257–281,
EC/crates/keyframe/src/value.rs:302–325@c365cc90aa69.

`source` **FC flat .fcproj.** Shared envelope probes first and rejects schema
above 22. Current-version decode reads typed `EnvelopeIn<Project>`. Earlier
supported schemas migrate through JSON and then read the same typed envelope.
App save emits a fresh typed envelope. New top-level and `project` fields,
placement metadata on clip/track/effect, unknown fields inside typed params
and added blob references are dropped. An existing `effect: String` or a
new parameter key with a supported `ParamValue` can be read as typed data.
An unfamiliar `ParamValue` variant is a read failure. FC/crates/format/src/lib.rs:96–121,
FC/crates/project/src/lib.rs:94–138, FC/crates/project/src/track.rs:63–87,299–318,
FC/crates/project/src/effect.rs:105–128, FC/crates/project/src/keyframe.rs:11–27,185–192,
FC/crates/engine/src/commands.rs:5651–5663@05825bc05f5a and
craft-libs/crates/fcproj-format/src/lib.rs:14–25,43–88,133–140@51ae85bca957.

`source` **FC project folders.** The outer `project.fcmod` manifest and its
revision metadata deny unknown fields. The manifest accepts layouts 1 and 2
with their respective revision rules. The
pinned library splits and rebuilds raw JSON records, and the app proves they
can also be read as typed state. Untouched records can survive by hash and
an object-field overlay carries unknown keys through supported edits. The
existing test includes an unknown item field and an unknown track field.
Changed arrays of effects lacking unique numeric `id` elements can be
replaced by typed encoding. An unfaithful merge also takes a typed fallback.
The folder reader therefore provides partial preservation even though
the flat save drops the same fields. FC/crates/format/src/project_folder/mod.rs:32–51,120–128,150–191,
FC/crates/format/src/project_folder/revisions.rs:22–38,
FC/crates/format/src/project_folder/editor.rs:112–131,318–340,381–425,
FC/crates/format/src/project_folder/overlay.rs:11–57,75–85,
FC/crates/format/tests/it/folder_session.rs:102–125 and
FC/crates/project/src/effect.rs:105–128@05825bc05f5a.
craft-libs/crates/fcproj-format/src/records.rs:22–26,87–136@51ae85bca957.
W10 read the relevant pinned library blobs from `../main/craft-libs` and
confirmed them in the mirror with `git --no-lazy-fetch show`. No requested
format source blob was missing.

`paper` L-first. Put the bounded, versioned opaque record and blob-closure
primitive, source-preserving serialization and refusal rules in craft-libs
with application-neutral tests. Use FC's record handling as design evidence.
The app owns attachment identity, typed projection and repair, version policy,
undo/copy, save/adoption, old autosave and cleanup isolation, and particular
folder layout. Require explicit identity for edited arrays and refuse if a
write cannot prove retained closure. Store future plugin payloads at the
versioned boundary and make prior readers refuse writes they would damage.
Do not treat a best-effort JSON overlay as preservation of keyed state or
external blobs. D-read should reproduce the same-schema loss on both apps
and distinguish FC folder preservation, flat copies and unsafe element edits.
Preserve must pass before L0 (H/docs/system/roadmap.md:65,69,73@cd78a9fddd26).
For D-read, start with current-schema flat files carrying distinct sentinel
objects at the envelope/project and placement boundaries. Open the sentinel
copy and write to a new path with `--project <sentinel> exec file.saveAs
'{"path":"<resave>"}'` in each CLI. Compare the JSON subtrees, then repeat
independently with unknown enum tags and a bumped schema. FC folder tests
must also compare raw export after changing both an unrelated field and
the effect list itself. `source` EC/apps/effectcraft-cli/src/main.rs:510–516,
EC/crates/engine/src/cmd/file.rs:133–140@c365cc90aa69 and
FC/apps/filmcraft-cli/src/main.rs:183–203,432–436,
FC/crates/engine/src/commands.rs:2091–2113@05825bc05f5a.

## 6. Cargo run ledger

`measured` Scratch root `~/.cache/craft-plan/W10`, with `TMPDIR=tmp` and an
isolated Cargo home under that root. All commands used a ten-minute limit
for metadata (595 seconds then 5 seconds to kill). Paths below are relative
to the scratch root. Every row has `logs/<id>.stdout` and `logs/<id>.stderr`.
The version stdout was transcribed from the initial command result. The full
invocation list is also in `logs/cargo-runs.tsv`. The four minimal locks are
`logs/{https,file,path,patch}.Cargo.lock` (canonical and file Git, path, patch).
No Cargo build or test ran.

Command abbreviations expand as follows:

- `M` = `cargo metadata --offline --format-version 1`.
- `L` = `M --locked`.
- `P` = `--filter-platform x86_64-unknown-linux-gnu`.

| Log ID | Working directory under scratch | Command | Exit |
|---|---|---|---:|
| version-initial | Initial workspace | `cargo --version` | 0 |
| file-cold | file | M | 101 |
| https-cold | https | M | 0 |
| path-cold | path | M | 0 |
| patch-cold | patch | M | 0 |
| effectcraft-nodeps | effectcraft | L `--no-deps` | 0 |
| effectcraft-full | effectcraft | L P | 101 |
| filmcraft-nodeps | filmcraft | L `--no-deps` | 0 |
| filmcraft-full | filmcraft | L P | 101 |
| file-trace | file | M under `strace -f -qq -e trace=file -o logs/file-trace.strace` | 101 |
| https-no-kit-cache | https | L | 101 |
| patch-no-kit-cache | patch | L | 0 |
| https-seeded | https | L | 0 |
| file-seeded | file | M | 0 |
| file-seeded-locked | file | L | 0 |
| wrong-rev | wrong-rev | M | 101 |
| effectcraft-kit-nodeps | effectcraft | M `--no-deps` | 0 |
| effectcraft-kit-resolve | effectcraft | M P | 101 |
| filmcraft-kit-nodeps | filmcraft | M `--no-deps` | 0 |
| filmcraft-kit-resolve | filmcraft | M P | 101 |
| ec-example | effectcraft/examples/plugins/posterize-bands | L | 0 |
| effectcraft-file | effectcraft | M P | 101 |
| filmcraft-file | filmcraft | M P | 101 |
| effectcraft-path | effectcraft | M P | 101 |
| filmcraft-path | filmcraft | M P | 101 |
| effectcraft-patch | effectcraft | M P | 101 |
| filmcraft-patch | filmcraft | M P | 101 |

## 7. Base execution checklist

`paper` Run after the exact build inputs and headless CLI binaries are
available. Set `EC`, `FC`, `KIT` to reviewed workspaces, `EC_CLI` and `FC_CLI`
to matching CLI artifacts, `FIX` to a reviewed fixture directory, and
`RUN` to a private scratch root. Use fresh `HOME`, `XDG_CONFIG_HOME`,
`XDG_DATA_HOME`, `EFFECTCRAFT_CONFIG_DIR` and an explicit FC `--data-dir`.
Set `TARGET` and the Bash array `feature_args` per proof configuration.
Record the binary and fixture hashes before any render.
Use no bridge, plugin or GPU switch in the native controls. Commands named
`$DRIVER` specify the Rust proof runner interface to implement and stage
with Base/E0. Its inputs are fixture and route manifests with expected paths,
digests, frame/pixel contracts and notices. A missing runner or fixture
is a failed prerequisite. Render commands in the table are existing CLIs.

| Step | Command | Expected observable | Refuse on |
|---|---|---|---|
| 1 · Identify source and targets | For each repo, `git -C "$repo" rev-parse HEAD HEAD^{tree}`, `git -C "$repo" status --porcelain`, `git -C "$repo" ls-tree -r --name-only HEAD`. Record the registered project targets and the archived refs with `git rev-parse --verify`. | Three reviewed clean Git identities with separately recorded archive identities, workspace roots, lock owners and target paths. In the clean control tree retain the pins in §1. | Wrong or dirty tree, wrong destination, mixed archive input, or a workspace or expected lock missing from the inventory. |
| 2 · Resolve baseline graphs | From every declared owning root, `timeout 10m cargo metadata --offline --locked --format-version 1 --filter-platform "$TARGET" "${feature_args[@]}" > "$RUN/$root_id.baseline.json"`. For each claimed CLI package and feature set, `timeout 10m cargo tree --offline --locked -p "$pkg" --target "$TARGET" -e normal,build,features "${feature_args[@]}" > "$RUN/$root_id.features.txt"`. Resolve claimed standalone guests at their own roots. | Nonempty metadata graph, selected package and feature edges, actual lock digests, explicit legacy loader and codec deps, recorded shared IDs. Baseline classifies each root as kit-free or requiring the exact kit. | Nonzero exit, timeout, `--no-deps` substitute, silent feature drift, unexplained shared type split, or graph assembled from unused patches. The two cache misses in §2 currently stop this step. |
| 3 · Resolve local kit provenance | Run §2's Git pack import for the approved K SHA. Resolve every intended kit-consuming workspace with the same locked metadata command. From each owning root run the revised `craft-ext pin --check` with the reviewed consumer set. Run `"$DRIVER" pin-negative "$FIX/consumers.tsv"` on scratch lock/manifest copies. | Each expected root reaches the intended kit crates. Manifest and lock/metadata source show canonical URL plus exact query and fragment. Record kit tree, selected features and binary SHA-256. | Missing/wrong lock, nonexistent SHA, wrong query with correct fragment, active path/patch, one omitted consumer masked by the other, dirty cached checkout or unproved Git/feature graph. This is a candidate pin check once those manifests exist. |
| 4 · Establish the native fixtures | `"$EC_CLI" --empty run --commands "$FIX/ec-native.jsonl" --save-as "$RUN/control.ecproj"`; `"$FC_CLI" --data-dir "$RUN/fc" run "$FIX/fc-native.jsonl" --save-as "$RUN/control.fcproj"`; `sha256sum "$RUN/control.ecproj" "$RUN/control.fcproj"`. Prepare disabled controls through the same commands. | Saved 25 fps fixtures using the registered native effects and known asymmetric source, plus disabled copies. Record seeds, extent, effect IDs, settings and immutable source digests. | Missing fixture/asset, wrong effect ID, absent comp/sequence, unknown/degraded source, dependency on personal settings, or a baseline indistinguishable from bypass. |
| 5 · Capture CPU frames | Set `EFFECTCRAFT_CONFIG_DIR="$RUN/ec"`, run the EC `render-frame` and FC `render` commands from §4 against the saved projects, with per-case output paths under empty directories. Run `"$DRIVER" compare-frame "$FIX/native-frames.tsv" "$RUN"`. | Exits 0 with expected dimensions and tick. Decoded pixels, coverage sentinels and CPU/elapsed timing recorded per app and configuration. Two strengths and bypass change their predicted samples. | Missing/incorrect pixels, offline placeholder, wrong frame, unexpected CPU/GPU route, or use of the FC over-black PNG to validate retained alpha. |
| 6 · Capture CPU writer output | Run the EC queue and FC `export` commands from §4 in new output directories and run `"$DRIVER" compare-writer "$FIX/native-writers.tsv" "$RUN"`. | Exactly one decoded writer frame for the one-frame range, actual path and bytes hashed, expected pixel and opacity results. Screenshot path and writer path have independent evidence. | CLI reports complete without a fresh file, wrong sequence member/range/size, stale or off-directory output, source-only substitute or ignored offline warning. |
| 7 · Break the driver independently | `"$DRIVER" check-negative "$FIX/native-writers.tsv" "$RUN"`. Cases: seed a correct prior frame at the expected destination and suppress the write, write fresh wrong pixels with a good PNG header, omit native reference, and present offline or skipped-device output as complete. Repeat the good case in a second fresh directory. | Every negative fails for the intended reason. The fresh replay can match the previous byte digest. Record signatures separately. | A negative passes, fails only because a different prerequisite was absent, or a good replay is rejected solely because its bytes match. |
| 8 · Hand off Base receipts and known failures | `"$DRIVER" base-receipt "$FIX/routes.tsv" "$RUN"`. Include the dependency receipts, fixture hashes, executable source/graph identity, native output and denials, and the owner and downstream gate for each unrun route in the EC/FC inventories. | Integrator and build reviewer can reproduce the CPU control and distinguish baseline from candidate. Record the two EC Cryptomatte upload assertions and merged EXR decode race as inherited reports with source locations. | Unsupported route presented as passed, missing refusal evidence, unknown artifacts claimed as new output, or a skipped GPU check counted as a pass. D-read owns readers/recovery runs, R owns all FC writer routes, and E0 owns full save/close/reopen control and separate ordinary recovery. |

`paper` The route manifest should identify the CPU CLI controls above, then
list viewer/Program, still/frame export, queue, quick export, direct bytes,
sidecars and source-only routes where present. Record the active loader and
which consumer receives the processed plane, then link to the owners'
source inventories. Run the Base CPU cases here and track later route
qualification under R, E7 and F4 (H/docs/system/roadmap.md:63–66,78,84
@cd78a9fddd26).

`source` Known-failure anchors are EC/crates/gpu/src/tests/fx_depth.rs:318–353,
EC/crates/gpu/src/tests.rs:293–299, EC/crates/media/src/exr_planes/tests.rs:875–940
@c365cc90aa69 and H/docs/system/migration.md:977–982@cd78a9fddd26. W10
did not reproduce those reports. `hypothesis` The exact Rust coverage
operation can share a mathematical reference across hosts once A proves the
attachment, alpha contract and writer handoff. E8 then freezes one guest
package for F5 (H/docs/NEXT-WORK.md:24–42@cd78a9fddd26).
