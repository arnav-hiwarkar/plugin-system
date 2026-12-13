# N2 · EffectCraft writer to FilmCraft export

**measured** · Base remains open on Linux x86-64. The exact EffectCraft `cpal` fetch worked. After a second local Git import, the locked graph stopped at the missing `pulseaudio` registry entry. The FilmCraft egui commit and tree were present, but checkout stopped at a missing blob. Neither app emitted resolved metadata.

**hypothesis** · Take the shortest writer route first: CPU EffectCraft Render Queue → numbered float RGBA OpenEXR → CPU FilmCraft Program export → closed, independently decoded ProRes MOV. First run it with the private Rust coverage operation at A. Replace that producer with the installed coverage entry at E7/E8, and use the unchanged package for a second, live FilmCraft occurrence through F5. The EXR handoff proves that FilmCraft reads EffectCraft's delivered pixels. The live occurrence proves FilmCraft can produce those pixels from the same package. A baked-only MOV can pass while FilmCraft drops every enabled external effect.

**source** · A PNG-to-PNG smoke run is cheaper and useful at Base. An ordinary SDR input cannot exercise the above-white threshold of Coverage v1. FilmCraft's CLI still also flattens over black, and its numbered EXR writer receives byte RGBA. EffectCraft's RGBA32F EXR writer retains positive over-range values. A viewer readout can help isolate a fault after a writer mismatch. [W10 §4](W10-base.md), [W06 writer trace](W06-filmcraft.md#writer-trace-at-05825bc05f5a), [Coverage fixture v1](../../../redesign/pair/README.md#coverage-fixture-v1)

## Base replay

**measured** · From the workspace root, the exact source commits were EffectCraft `c365cc90aa69966e73eee78e0e95263078dd5b40` and FilmCraft `05825bc05f5a007b2925fc7d830aa86eacabacdc`. Cargo 1.99.1 `5f94df478`, rustc 1.99.1 `58cf8f9c3`, target `x86_64-unknown-linux-gnu`. The workspace lock SHA-256s were `1972fff93af308127856a5873b9a3961131e73b8c3c4502bd9d8eb558bcd0698` and `c5905ee34d33e70fe19d4e6118e64964e77c9e17af1a23db45ce3868e3e0b4a7` respectively. Both app worktrees were clean before and after metadata. Logs and packs are under `~/.cache/n2-1213`. No build, build script, plugin or app render ran.

**measured** · Setup and exact metadata command, run once per row with the stated cache state. The copies came from the W10 isolated cache. `CARGO_HOME` points only into this run.

```sh
n2="$HOME/.cache/n2-1213"
mkdir -p "$n2/logs" "$n2/tmp"
cp -a --reflink=auto "$HOME/.cache/craft-plan/W10/cargo-home" "$n2/ec-cargo"
cp -a --reflink=auto "$HOME/.cache/craft-plan/W10/cargo-home" "$n2/fc-cargo"

CARGO_HOME="$n2/$lane-cargo" TMPDIR="$n2/tmp" \
  GIT_NO_LAZY_FETCH=1 GIT_ALLOW_PROTOCOL=file timeout 10m \
  cargo metadata --manifest-path "$manifest" --offline --locked \
  --format-version 1 --filter-platform x86_64-unknown-linux-gnu \
  > "$n2/logs/$log.json" 2> "$n2/logs/$log.stderr"
```

| Tag | Lane and manifest | Cache state and log stem | Exit and exact next blocker |
|---|---|---|---|
| measured | `ec`, `plugins-effectcraft/Cargo.toml` | W10 copy, `ec-before` | 101, cannot check out `storytold/cpal` rev `46a1628163deed5c3304e042897cf061df6e6ab1` offline. |
| measured | Same EC manifest | After exact cpal fetch, `ec-cpal-seeded` | 101, `craft-ai-agents` from `storytold/craft-ai-integrations` rev `d94a3593adcff504eaaad9e5aee4c84fd2f07a72`; reached through `craft-control` at craft-libs `842aedc3b7fd`. |
| measured | Same EC manifest | After local AI integration import, `ec-ai-seeded` | 101, `no matching package named pulseaudio found` in the offline crates.io index. `Cargo.lock:6600` pins registry package `pulseaudio 0.3.2`. No matching local Cargo cache entry was found. |
| measured | `fc`, `plugins-filmcraft/Cargo.toml` | After partial egui import, `fc-egui-seeded` | 101, checkout for `ecolor` at `c4550042e06a4bb43b2c453464b21e247e295dff` fails at object `3bf838d7a5a1bcec2cd890af42c6ceab36a5e533`, `.typos.toml`. This is a missing blob after finding the pin. |
| measured | `ec`, `$HOME/.cache/craft-plan/W10/https/Cargo.toml` | Copied canonical kit cache, `kit-canonical`; omit `--filter-platform` | 0. Resolved source `git+https://github.com/arnav-hiwarkar/plugins-craft-extensions?rev=7c9c70be34e13d9c14508b7bc746feee00eecd9f#7c9c70be34e13d9c14508b7bc746feee00eecd9f`. This is W10's minimal consumer. |

**measured** · Cache keys for the initially missing dependencies came from the identical metadata invocation under `strace -f -qq -e trace=file -o "$n2/logs/ec-cache.strace"` and its second run `ec-ai-cache.strace`. The single network dependency operation fetched the locked cpal commit, exit 0. Its tree was `1036cc0b0f265436b81554034f9edf20bed80457`.

```sh
db="$n2/ec-cargo/git/db/cpal-40c19fce62ebc2f5"
sha=46a1628163deed5c3304e042897cf061df6e6ab1
git init -q --bare "$db"
TMPDIR="$n2/tmp" GIT_TERMINAL_PROMPT=0 GIT_CONFIG_NOSYSTEM=1 \
  GIT_CONFIG_GLOBAL=/dev/null GIT_ALLOW_PROTOCOL=https timeout 10m \
  git -C "$db" -c credential.helper= -c core.hooksPath=/dev/null \
  fetch --no-tags --depth=1 https://github.com/storytold/cpal "$sha:refs/proof/input"
git --no-lazy-fetch -C "$db" rev-parse "$sha^{commit}" "$sha^{tree}"
```

**measured** · For the local imports, use the following object-list pack, with `tag=ai`, `src="$PWD/../main/craft-ai-integrations"`, `db="$n2/ec-cargo/git/db/craft-ai-integrations-c015a294b2492b19"` and the full AI rev above. Then use `tag=egui`, `src="$PWD/../main/egui"`, `db="$n2/fc-cargo/git/db/egui-057e9a0485eda407"` and the full FC egui rev above. The AI input had 879 tree objects, zero missing, with tree `7ade2e1733793ddb1ce4e1159cdd26bbff249463`. The egui input had 1,113 unique tree objects, 206 absent in that mirror. The copied Cargo database filled 120 of those. The combined database lacked 86 distinct blobs, including the root `Cargo.toml`. Checking the local worktree bytes at those 86 paths with `git hash-object --no-filters` found zero matches. Egui tree `efad77e0b225417d43dea0cbfa5d65a57c5a0ffe` is readable. [W10 cache procedure](W10-base.md#2-u1--move-exact-git-objects-locally)

```sh
export GIT_NO_LAZY_FETCH=1 GIT_ALLOW_PROTOCOL=file
git --no-lazy-fetch -C "$src" rev-list --objects --no-object-names \
  --missing=print "$sha^{tree}" > "$n2/logs/$tag-tree-objects.txt"
{
  printf '%s\n' "$sha"
  awk '!/^\?/' "$n2/logs/$tag-tree-objects.txt"
} | git --no-lazy-fetch -C "$src" pack-objects --stdout > "$n2/$tag-local.pack"
git init -q --bare "$db"
git --no-lazy-fetch -C "$db" index-pack --stdin < "$n2/$tag-local.pack"
git --no-lazy-fetch -C "$db" update-ref refs/proof/input "$sha"
git --no-lazy-fetch -C "$db" rev-parse "$sha^{commit}" "$sha^{tree}"
git --no-lazy-fetch -C "$db" ls-tree -r --object-only "$sha" |
  git --no-lazy-fetch -C "$db" cat-file --batch-check |
  awk '$2 == "missing" { print $1 }' | sort -u
```

**hypothesis** · To resume Base, supply a complete exact-tree egui object pack and a locked registry cache including `pulseaudio 0.3.2`. Replay both metadata commands and capture any next misses. Once each graph resolves, from that owning workspace run `timeout 10m cargo tree --offline --locked -p effectcraft-cli --target x86_64-unknown-linux-gnu -e normal,build,features` or the same command with `-p filmcraft-cli`, using its isolated cache. Repeat the checks on the actual adapter locks when they exist. The clean controls currently have no kit dependency. Keep the canonical Git URL and full rev for the adapter graphs. Base also requires the native writer controls below and W10's per-consumer pin and known-failure checks. [W10 execution checklist](W10-base.md#7-base-execution-checklist)

## Headless fixture

**hypothesis** · Use private `RUN`, `FIX`, `EC_CLI` and `FC_CLI` as absolute paths. Give each attempt a fresh output directory and separate profile state, including `HOME`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `EFFECTCRAFT_CONFIG_DIR` and FilmCraft `--data-dir`. `DRIVER` below is the proposed Rust implementation of the existing step 33 proof runner. Its commands describe the interface to implement. Native binary commands use the current CLI syntax. Set one deadline per process and retain exits, JSON, notices and actual files. Treat a missing executable, fixture or decoder as a failed prerequisite. An installed-plugin headless run consumes an operator-approved private profile created through trusted app consent. Approval is a separate later test. [Step 33 and migration](../../migration.md#10-ordered-migration-steps), [paired driver](../../../redesign/pair/checks.md#executable-driver-specification)

**hypothesis** · Generate three 128×96 tagged linear Rec.709 D65 premultiplied RGBA32F source frames, square pixels, full scale, fixed extent, 25 fps and identity clocks. Start with transparent black. Put a red impulse `(10,0,0,1)` at zero-based `(24,24)` and sample its clear neighbor `p=(25,24)`. Put a second impulse at `(72,24)` with black at alpha 0.25 at `(73,24)`. Put an opaque 4×2 green marker at `(92+3*i,14)` for frame index `i` and an opaque 3×5 blue patch at `(108,72)`, both at linear level 0.5. Check the latter stays unchanged across strengths. Use a zero-outside radius-one box, threshold 1, and keyed strengths `0.25, 0.50, 0.25` at frames 0, 1 and 2. The independent expected plane at `p` is `(s,0,0,s)`, at the impulse it is `(10+s,0,0,1)`, and the partially covered neighbor has alpha `0.25 + 0.75*s`. At A also test black/white backing, odd tiles and alpha-zero RGB rejection. Make the native Glow plate from the same geometry, with opaque red at linear level 1 at each impulse. The first MOV has zero audio tracks. Add the timed audio and masked adjustment cases at F3/F4. [Roadmap video acceptance](../../roadmap.md#what-the-video-comparison-must-show)

**source** · EffectCraft project settings expose `bitDepth:32`, `workingSpace:"rec709"`, `linearize:true`, `outputSpace:"rec709"`, `renderer:"software"` and `frameStart:0`. Verify actual source interpretation and delivered float values at A before staging the export. Its EXR route skips the HDR step, converts the associated picture to linear output space and floors negative RGB. FilmCraft's EXR decoder supplies premultiplied linear floats with Rec.709 primaries. Its explicit `file.import` `imageSequence:true` route admits numbered EXR. These facts identify the bridge format. [EC project settings and writer](W05-effectcraft-seams.tsv), [FC writer and decoder](W06-filmcraft.md#writer-trace-at-05825bc05f5a), [FC source seams](W06-filmcraft-seams.tsv)

### Native controls

**source** · Prepare EC `ec.stylize.glow` with Alpha Channel (`based:0`), Original Colors (`colors:0`), On Top (`operation:0`), Add (`glowOperation:1`), radius 8 and intensities 0.5 and 1.0. Prepare FC `alpha_glow` with `glow:8`, `brightness:64` and 128, `fade_out:true`, `use_end:false`. Keep a disabled project per host. Resolve layer/effect or clip IDs from the app, including the returned parameter path or effect index. Use EC `comp.new`, `file.import`, `layer.addItem`, `effect.apply` and `prop.set`. Use FC `file.newSequence`, `file.import`, `timeline.place`, `effects.apply` and `effects.setParam`. Set 25 fps and save copies through each native writer. Replay these commands for each variant in a separate output directory. CLI option and effect anchors are at [W10 §4](W10-base.md#4-native-controls-and-output-identity) and [paired driver](../../../redesign/pair/checks.md#executable-driver-specification).

```sh
mkdir -p "$RUN/native-ec" "$RUN/native-fc"
EFFECTCRAFT_CONFIG_DIR="$RUN/ec-profile" "$EC_CLI" --empty \
  run --commands "$FIX/ec-native.jsonl" --save-as "$RUN/native.ecproj"
"$FC_CLI" --data-dir "$RUN/fc-profile" run "$FIX/fc-native.jsonl" --save-as "$RUN/native.fcproj"

EFFECTCRAFT_CONFIG_DIR="$RUN/ec-profile" "$EC_CLI" --project "$RUN/native.ecproj" \
  render-frame --comp Proof --frame 0 --transparent --out "$RUN/native-ec/frame.png" --json
EFFECTCRAFT_CONFIG_DIR="$RUN/ec-profile" "$EC_CLI" --project "$RUN/native.ecproj" \
  render --comp Proof --out "$RUN/native-ec/queue_#####.png" --format png \
  --start 0 --end 0.04 --fps 25 --channels rgba --json
"$FC_CLI" --data-dir "$RUN/fc-profile" --project "$RUN/native.fcproj" \
  render --seconds 0 --out "$RUN/native-fc/frame.png"
"$FC_CLI" --data-dir "$RUN/fc-profile" --project "$RUN/native.fcproj" \
  export "$RUN/native-fc/writer.png" --format png --start 0 --end 0.04 \
  --gpu-rendering off --no-audio --settings '{"alpha":true}'
"$FC_CLI" --data-dir "$RUN/fc-profile" --project "$RUN/native.fcproj" \
  export "$RUN/native-fc/writer.mov" --format prores --start 0 --end 0.04 \
  --gpu-rendering off --no-audio \
  --settings '{"proresProfile":"4444","hardwareEncoding":"off","alpha":false,"burnCaptions":false}'
"$DRIVER" compare native --fixture "$FIX/coverage-v1.toml" --input "$RUN"
```

**hypothesis** · Require `queue_00000.png`, `writer000.png` and a freshly decoded one-frame MOV alongside the CLI frame controls. For each native effect, test positive halo versus disabled and the stronger control versus the weaker one, given the same source and each writer's conversion. Check coverage in transparent PNG or at the pre-writer plane. Use the FilmCraft `render` PNG as an opaque Program reference. Use the direct Rust Coverage v1 implementation for equal-quality comparison with the package. Both native Glow controls measure a different algorithm. Run the same writer settings and six-frame range for the matched cost comparison.

### EffectCraft result and FilmCraft consumption

**hypothesis** · After trusted approval, the runner prepares `coverage.ecproj` with the selected committed entry and key ticks, then saves, closes and reopens it. For A the candidate uses the private Rust operation with the same test source, bindings and writer. For E7/E8 select each approved plan and custom-kernel entry in separate attempts. Freeze the archive, content, module and kit identities at E8. Run the normal export from each admitted project even when a previous attempt already proved dispatch.

```sh
"$DRIVER" fixture --spec "$FIX/coverage-v1.toml" --work "$RUN"
"$DRIVER" prepare ec --fixture "$FIX/coverage-v1.toml" --package "$PACKAGE" \
  --profile "$RUN/ec-profile" --out "$RUN/coverage.ecproj"
EFFECTCRAFT_CONFIG_DIR="$RUN/ec-profile" "$EC_CLI" --project "$RUN/coverage.ecproj" \
  render --comp Proof --out "$RUN/handoff/coverage_#####.exr" --format exr \
  --start 0 --end 0.12 --fps 25 --resolution full --channels rgba \
  --exr-compression zip --exr-depth float --json
"$DRIVER" compare exr --fixture "$FIX/coverage-v1.toml" --input "$RUN/handoff"

"$DRIVER" prepare fc --fixture "$FIX/coverage-v1.toml" --package "$PACKAGE" \
  --profile "$RUN/fc-profile" --handoff "$RUN/handoff/coverage_00000.exr" \
  --out "$RUN/coverage.fcproj"
"$FC_CLI" --data-dir "$RUN/fc-profile" --project "$RUN/coverage.fcproj" \
  render --seconds 0.04 --out "$RUN/fc-out/program.png"
"$FC_CLI" --data-dir "$RUN/fc-profile" --project "$RUN/coverage.fcproj" \
  export "$RUN/fc-out/coverage.mov" --format prores --start 0 --end 0.24 \
  --gpu-rendering off --no-audio \
  --settings '{"proresProfile":"4444","hardwareEncoding":"off","alpha":false,"burnCaptions":false}'
"$DRIVER" compare mov --fixture "$FIX/coverage-v1.toml" --input "$RUN/fc-out/coverage.mov"
```

**hypothesis** · The Rust runner creates the project and media through the real host paths. It checks exactly three EXRs named `coverage_00000.exr` through `coverage_00002.exr`, their grid and tag, and all decoded float samples in scope against the independent oracle (absolute tolerance `1e-5` in the nonnegative bridge plate). The full signed input case is checked at the kernel boundary. FC `prepare` imports `{"paths":[absoluteFirstExr],"imageSequence":true,"fps":25}` with `file.import`, places it with `timeline.place` at frame 0 for three frames, imports the raw source separately and places it at frame 3 for three frames. On the latter clip only, bind the frozen entry before Motion, with strengths indexed by the clip's actual evaluation ticks. Use identity Motion for this run. At F2 add a translated case with the same local effect plane. For the baked-only control use just the first clip and an export end of `0.12`. The placement route and grant for the live clip must come from the new adapter. [FilmCraft seam inventory](W06-filmcraft-seams.tsv)

**source** · The pinned craft-libs `51ae85bca957` provides `craft_media::isobmff::open(&file)`, `Mp4File::read_sample`, `Track::presentation_pts`, and `craft_video::prores::decode_frame`. The verifier can read closed bytes outside FilmCraft's compositor, cache and preview layers using these functions. The SDR writer uses `Image::over_black_rgba8` before ProRes conversion and emits MOV `colr` tags from `ColorSignal`. [W06 writer trace](W06-filmcraft.md#writer-trace-at-05825bc05f5a)

**hypothesis** · In the separate Rust verifier, inspect the actual `ap4h` sample entry, 4:4:4 picture profile and 128×96 extent, require zero audio tracks, and decode all packets at six ordered presentation times `i/25`. Read the header and container color metadata and use an explicit limited-range BT.709 matrix to recover the writer's SDR RGB codes. Reject unexpected signaling or time edits. Hash the pre-conversion linear plane, accepted writer input, output bytes and decoded samples independently. Preregister per-channel absolute error at most 8 codes at pixel sentinels against reference conversion, with a separate same-codec control encoded from the reference plane for calibration. If the codec or decoder exceeds that bound, the fixture fails calibration. Fix the target or fixture before taking new evidence. Check stable markers and record whole-frame error and first mismatch.

**hypothesis** · **Drop discriminator:** at a clear neighbor `p` of the isolated impulse, in each MOV segment, the reference red code is approximately 137 at `s=0.25` and 188 at `s=0.50`, with green and blue near zero. Require the independently decoded red `R_hi(p)-R_lo(p) >= 32` and `R_lo(p)-R_bypass(p) >= 100`, with the same tolerances and stable distant markers. Measure against an actual freshly decoded disabled/bypass control made from the raw plate, with the matching source frame and encode settings. Substitute the raw EC plate at the handoff, then separately bypass the live FC entry. The two substitutions must fail in their own segments even if the command exits 0 and the other segment is correct. Decode and compare the actual samples before evaluating the receipt. Require a positive cold dispatch and a writer receipt binding each consumed plane to its own placement, source tick, parameter and attempt.

**hypothesis** · Run the caption-order negative through the planned pre-caption export boundary using the same coverage kernel as a test probe and a single raw impulse. Pin the rasterized native caption mask and choose a fully opaque backdrop pixel `q` of dark blue caption adjacent to a clear caption pixel `p`. Put red 10 exactly at `q` in the input picture. Verify the pair's alpha states from the independent native caption raster before the run. Require the output at `q` to show the caption, and the decoded red at `p` on caption-on and caption-off renders to agree within 8 codes at each strength. Require the on-caption halo also to meet the bypass separation above. A caption rendered before this processor covers the only above-white input, so the halo at `p` disappears. Re-run the export command with `burnCaptions:true` in a separate directory and a caption-on project. Repeat through float/off-screen and direct byte when eligible. A traced early return or missing pre-caption input cannot pass. This exercises the writer boundary without requiring a public export-processor offer for the clip proof. [X15 trace](W06-filmcraft.md#designsource-discrepancies)

**hypothesis** · Time only verified routes. Cold means a fresh process, empty app render/preview state and first admissible package/module load and decode. State the OS page cache condition. Warm means repeated work in one persistent headless session with the same profile and bound source, with a fresh output directory each time. The one-shot CLI examples supply cold measurements. The driver times warm requests through the same render/export entry points inside the session. Log cold/warm process-to-file elapsed and process CPU, and split source decode, binding/plan/compile, copy, dispatch/host operation, composition, output conversion, encode/mux/final close and independent decode. Keep the verifier's decode outside writer time. Use three matched process-pair batches alternating AB and BA. Warm batches start with eight unscored pairs followed by 32 measured pairs. Cold batches use fresh process pairs and empty app caches for each trial with zero warm-ups. Compare native Rust with the plan and custom Wasm in separate pair series, reporting median ratios, absolute differences and spread. Also report each app's built-in versus disabled under identical sink settings. Require positive dispatch on cold and compatible receipt-linked reuse on warm. [Comparison protocol](../../compute.md#comparison-protocol)

## How a false proof gets through

| Objection | Source at the app pins | Hypothesis to falsify at the consuming boundary |
|---|---|---|
| X15 | FC `render/src/lib.rs:330–332` and `render/src/plan.rs:294` already add captions. `export/src/pipeline.rs:288–350` can return direct bytes before `finish`. | Run the caption occlusion probe above and require the caption and halo at their respective decoded pixels. Require the processor's recorded input to precede caption compositing on each eligible route. |
| X17 | FC `media/src/sequence.rs:240–253` substitutes nearer pictures. `render/src/lib.rs:268–269` makes blank sides and `media_image` at line 734 keeps the first frame on a failed bracket. | After a good import, remove the required middle EXR in a cloned fixture. Keep both neighbors readable and their markers distinct. The strict writer must give a typed missing-input refusal before publication. A successful held picture fails both frame identity and the high-minus-low comparison. Then repeat with a removed temporal bracket at F4. |
| X19 | FC `engine/src/export_tools.rs:509–565` writes the sidecar before export starts. `export/src/output.rs:36–52` opens with truncation. W06 F-40 traces web flush. | Seed the principal and a sidecar with valid prior bytes outside the positive run. Fail before handoff, then fail during broker-owned switching. Before handoff require old hashes, no changed path and no success receipt. After handoff require the recorded safe whole-set outcome or a reconciled refusal. A correct old MOV alone cannot witness a fresh publish. |
| X21 | W06 F-28/F-45 trace one program audio track in MOV and byte RGBA in the numbered EXR route. | Inspect actual sample entries and decoded output, and verify zero audio tracks on this fixture. For later F3/F4 timed audio, verify one program track, interior cue positions and tail separately. Qualify float retention via EC EXR and matched float planes. Award any host EXR or stem claim only against a measured specimen of that sink. |
| X24 | EC `render/src/pipeline.rs:906–916` filters through `find`. Its slot failure path can return input and a later success can clear the error. | Put two enabled placements in one stack. Reject an unresolved first occurrence even with a succeeding second one. In a separate positive run feed the first successful plane to the writer instead of the second. A final receipt must bind the latter, and fresh bypass or earlier-plane bytes must fail the relation. |
| X30 | EC W05 S-11/S-12 trace a frame ID omitting revision and a deferred chain returning a clone of the input. | At the same tick and output path class, warm at 0.25, edit only the second placement to 0.50 and compare to a cold 0.50. Force deferred completion and revoke after the worker acquires the old binding. The first attempt may wait or return a typed failure. The revoked or superseded result cannot publish. Repeat after restoring with a new generation. |

**source** · These failure modes are open at the reviewed pins. FilmCraft's independent external-effect classifier loss (X16) also applies to the live segment: `EffectInstance::def()` controls fast paths. For F3 require an enabled package entry with no matching native definition to execute or visibly refuse. [Contradiction ledger](../LEDGER.md#outstanding-objections), [W05](W05-effectcraft.md#contract-assumptions-contradicted-by-the-pin), [W06](W06-filmcraft.md#designsource-discrepancies)

## Ordered gates and first failures

**measured** · Today's first stop is Base, at the locked metadata command above. No host run was attempted. The table shows the first gate-specific command, assuming any earlier gate's artifacts have been supplied. `$DRIVER gate <name> --work "$RUN"` invokes a named case in the proposed step 33 runner, following the contract in its row. All gate outcomes are **hypothesis**. The cited roadmap and source explain why the native pins cannot supply those outcomes today. [Gate dependency graph](../../roadmap.md#first-dependency-graph)

| Gate | First command for this gate | Why today's implementation stops and what must pass |
|---|---|---|
| E0 | Native EC `run --commands "$FIX/ec-native.jsonl" --save-as "$RUN/native.ecproj"` above, then `"$DRIVER" gate E0 --work "$RUN"` | The native command has a path in source. Base resolution, staged fixture and proof driver are outstanding. Runner must reopen in a new process and independently reject wrong pixels, a valid stale file, absent control and an unavailable claimed device. Ordinary recovery with a missing effect is a separate test through the app's normal recovery entry, including autosave. |
| D-read, R, A | `"$DRIVER" gate D-read --work "$RUN"`, `"$DRIVER" gate R --work "$RUN"`, then `"$DRIVER" gate A --work "$RUN"` | D-read and R can be investigated alongside E0 after Base. Resolve lossy same-schema reader writes and exercise every FC writer or identify a source-only route. A is the first private Rust dispatch through both app compositors, after E0, D-read and R. No native pair hook currently binds it through EC layer, FC clip and FC adjustment. Require the same operation and plane oracle with an actual writer, missing input and pass-through cases. |
| E1 | From the reviewed package root, `"$CRAFT_EXT" pack --twice --out "$RUN/pkg"`, then `"$CRAFT_EXT" inspect "$PACKAGE" --members --wasm` | Clean kit lacks the API 4 tool. Kit and A must pass first. Require identical archive/content index and host inspection with zero guest execution. Refuse changed bytes and duplicate members. |
| E2 | `"$DRIVER" gate E2 --work "$RUN"` | The EC pin exposes legacy `effect.plugins.install`, which handles Wasm. It cannot represent this archive and per-entry install-off/consent. Complete Preserve and Trust before L0. Prove preset-only approval, withheld siblings, cancel, offline reopen, removal and reinstall-off with the trusted operator. |
| E3 | `"$DRIVER" gate E3 --work "$RUN"` | There is no separately granted guarded API 4 pure preview entry. Pass the guarded sample dispatch, denied siblings, independent mutable state and mid-wait revocation before binding it to a persistent placement. |
| E4 | `"$DRIVER" gate E4 --work "$RUN"` | No API 4 plan and custom-kernel previews through the app. Prove both against independent coverage planes, on identical tagged grids, with distinct receipts and footprint refusal. |
| E5 | `"$DRIVER" prepare ec --fixture "$FIX/coverage-v1.toml" --package "$PACKAGE" --profile "$RUN/ec-profile" --out "$RUN/coverage.ecproj"` | Native `effect.apply` resolves the host registry, while current typed save and autosave cannot preserve the proposed entries. After Draft, require stable occurrence IDs through duplicate, reorder, two edits, undo, resave while absent and restore. |
| E6 | `"$DRIVER" gate E6 --work "$RUN"` | The EC stack can skip the missing placement (X24) or return the deferred input (X30). Exercise mask, equal-size source replacement, warm edits, rejected authority and both distinct placements. |
| E7 | EC EXR `render` above, then `"$DRIVER" gate E7 --work "$RUN"` | The CLI reaches the real queue. The queue lacks mandatory preflight for API 4 occurrence and consumed-plane identity. Require exact fresh decoded EXRs, pre/post handoff denial/recovery and the additional viewer, still, queue and direct encode route checks. |
| E8 | `"$DRIVER" gate E8 --work "$RUN"` | No installed empty-profile end-to-end API 4 path at this pin. Repeat positive, denial, missing digest and recovery through the headless and operator paths. Freeze the unchanged package, entries, module, settings and references. |
| F0 | `"$DRIVER" gate F0 --work "$RUN"` | FilmCraft has no API 4 installed binding. Require E8, R, Preserve and Trust. Install the E8 bytes off, enable preset separately, then approve the chosen code in FC with independent authority. Retest the native controls. |
| F1 | `"$DRIVER" prepare fc --fixture "$FIX/coverage-v1.toml" --package "$PACKAGE" --profile "$RUN/fc-profile" --handoff "$RUN/handoff/coverage_00000.exr" --out "$RUN/coverage.fcproj"` | The native media import can be attempted after Base. `effects.apply` rejects an external entry absent from its native lookup, and the existing placement record cannot supply the required pin/identity semantics. After Draft, test flat and folder reopen, absence and recovery before rendering. |
| F2 | `"$DRIVER" gate F2 --work "$RUN"` | Clip processing uses native standard-effect classification. Bind the package before Motion, test two placements, actual origin, scale, reverse, speed and Hold Filters, refuse growth and preserve duration and audio. |
| F3 | `"$DRIVER" gate F3 --work "$RUN"` | CPU and GPU planners also classify adjustments by native definitions. Run overlapping moving underlays and a masked adjustment below an unaffected sentinel, with a timed audio cue. Compare a forced CPU result with each further claimed route. Fail X16 rather than treating absent dispatch as a plain media path. |
| F4 | FC MOV `export` above, then `"$DRIVER" gate F4 --work "$RUN"` | The native export starts, but lacks strict input/plane and set-publication checks (X15/X17/X19/X21). Decode the MOV, run early-caption, dropped-plane, missing-media and revoked-work negatives. Exercise R's further writers with full-res originals while previews use proxies. |
| F5 | `"$DRIVER" gate F5 --work "$RUN"` | No matching E8 and F0–F4 receipts. Repeat the pair from clean profiles on one kit candidate and the same frozen archive, including cold dispatch in both hosts, two-strength decoded relations, warm replay and refusal. Keep unqualified routes and unrun operator cases open. |
