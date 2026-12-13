# W08 · Round 1 allocation: unknowns, effort and P2 host briefs

13 December 2026 · Worker W08 (claude-opus-5-5) · Review and prioritization only. No builds were run.
Paths are relative to `plugins-home/docs/system/` unless prefixed with a repository folder
(`plugins-effectcraft/…`, `main/<repo>/…` = `~/Projects/artCraft/work/main/<repo>`).
Tags follow [LEDGER.md:31-43](../LEDGER.md).

## 0. Three facts that change the reading of the plan

1. **The clean EffectCraft and FilmCraft trees do not depend on the kit at all.** `plugins-effectcraft/Cargo.toml`
   and `plugins-filmcraft/Cargo.toml` contain no `craft-extensions` or `craft-ext` dependency (`source`,
   grep at c365cc90aa69 and 05825bc05f5a). There is no workspace `.cargo/config.toml`. The project learning
   "EffectCraft … build kit rev 85982bb from GitHub" describes the archive, not the clean baseline. The clean kit
   is two upstream crates, `ext-core` and `ext-store`, 21 Rust files at 7c9c70be34e1 (`source`, `git ls-files`;
   [migration.md:15](../../migration.md)). Base therefore starts by creating a kit↔app link that does not exist.
2. **Seven of the 22 hosts already ship an in-tree Wasm runtime.** `source`, Cargo.toml greps at the revisions in §3:
   EffectCraft `crates/plugin` on wasmi 2 with `deterministic` (`plugins-effectcraft/Cargo.toml:89`,
   `crates/plugin/src/lib.rs` header, 973 lines); PhotoCraft, VectorCraft, FigCraft, AniCraft on wasmi
   (`crates/plugins` or `crates/plugin`); SolidCraft on Wasmtime with WIT (`main/solidcraft/crates/craft-plugin-wasm`,
   [apps/solidcraft.md:22](../../apps/solidcraft.md)); Craft Anything on Wasmtime 49 components
   ([apps/craft-anything.md:23](../../apps/craft-anything.md)). AniCraft and PdfCraft also embed `boa_engine`.
   The plans list them for removal ([migration.md:842](../../migration.md), [apps/vectorcraft.md:426](../../apps/vectorcraft.md),
   [apps/photocraft.md:519](../../apps/photocraft.md)), but no plan uses them as the **existing seam into the
   compositor**, which is exactly what gate A needs ([roadmap.md:67](../../roadmap.md)).
3. **Both video hosts have a headless renderer today.** `plugins-effectcraft/apps/effectcraft-cli/src/main.rs:27,680`
   renders a project queue; `plugins-filmcraft/apps/filmcraft-cli` exists (`source`). E0 and R can be driven
   without a GUI launch, which matters on this machine ([RULES.md:57](../../../../RULES.md) rule 20).

## 1. Ten unknowns that change a decision

Ordered by how early the affected decision binds. Each row: the decision, the cheapest resolving step
(≤ 2 agent hours, CPU only, offline) and the expected outcome range. "Bench crate" means a copy of
`~/.cache/craft-pair-bench` under `~/.cache/craft-plan/<worker>/`, which already resolves Wasmtime 51 offline.

| # | Unknown | Decision it changes | Cheapest resolution | Expected outcome → consequence |
|---|---|---|---|---|
| U1 | How a local, unpushed kit change reaches EffectCraft and FilmCraft (§0.1) | Base gate ([roadmap.md:63](../../roadmap.md)); writer allocation "one writer carries a kit change through EffectCraft at the exact kit revision" ([roadmap.md:31-34](../../roadmap.md)); RULES 24 exact-rev pin ([RULES.md:66](../../../../RULES.md)); LEDGER ban on pushes ([LEDGER.md:18](../LEDGER.md)) | In a scratch copy of the EC manifest, add a dependency on the kit by (a) `git = "file:///…/plugins-craft-extensions", rev = …` and (b) `path` plus a `[patch]`; run `cargo metadata --offline` and `cargo tree -i` only (no build). 45 min | (a) resolves offline → keep the exact-rev rule; every proof pins a local commit and `craft-ext pin --check` stays meaningful. (b) only → amend RULES 24 to a development path override with an exact-rev check at proof time. Either way Base gains a concrete first step. `hypothesis`: (a) works |
| U2 | Whether EffectCraft's existing wasmi loader already reaches every sink (preview, CLI render, queue, export worker) | Gate A design: build a new "private Rust operation" probe ([roadmap.md:67](../../roadmap.md), migration step 13 [migration.md:942](../../migration.md)) versus drive A through the existing `register_plugin` path; step 38 removal order | Read `plugins-effectcraft/crates/effects/src/plugin.rs` and list callers of `effectcraft_effects::plugin` (one is `crates/render/src/cache.rs:799`) through render, export and CLI. 1 h. Add as rows to W05's seam table, not a new worker | All sinks covered → the A probe for EC is a test fixture over an existing registry entry, and R for EC is mostly done. Gaps → each gap becomes an EC seam with a size. `hypothesis`: preview and CLI covered, at least one export shortcut bypasses it |
| U3 | Cost of a guarded Wasmtime custom kernel under the actual D115 stop policy | D115 "all ordinary desktop Wasm uses guarded Wasmtime" ([decisions.md:134](../../decisions.md)); whether E4 may ship custom kernels or must stay plan-first ([roadmap.md:108-119](../../roadmap.md)) | M1 in §4 | ≤ 1.3× native SIMD → custom kernels are a first-class E4 path. 1.3–2× → keep graph-first, custom kernels allowed only behind a cost receipt. > 2× → re-examine the epoch policy (per-call deadline only) before E3 |
| U4 | Whether Wasmtime output is bit-identical to EC's shipped wasmi `deterministic` path on `craft-wasm-1`, including simd128 and NaN payloads | D3 "bit-exact CPU output on every machine" ([decisions.md:11](../../decisions.md)) contradicts `cranelift_nan_canonicalization(false)` in [engine.md:622](../../engine.md); replay-only wasmi (D115, step 34 [migration.md:963](../../migration.md)) | M5 in §4. wasmi 2.0.6 has SIMD (`src/engine/executor/handler/exec/simd.rs` in the cached crate, `source`) | Identical except NaN bits → either turn canonicalization on (if M5 cost ≤ 5 %) or narrow D3 to finite outputs and refuse NaN at publication. Finite mismatches → D3 is false as written; the replay profile cannot serve as an oracle |
| U5 | Cost and memory of a fresh guest instance per entry × document × projection × grant generation | D117 granularity ([decisions.md:136](../../decisions.md)); D9 pooled processors ([decisions.md:17](../../decisions.md)); `OnDemand` allocation with 4 GiB reservation ([engine.md:618-630](../../engine.md)); `memory.pool` ([limits.md:102](../../limits.md)) | M2 in §4 | < 25 µs and flat RSS → instantiate per call and delete reset logic; isolation becomes trivially correct. 25–250 µs → per-placement pools with generation-keyed retirement. > 250 µs or RSS growth → D117 needs a reset proof, which is a larger kit unit |
| U6 | Cold compile time of a realistic guest | D116 authenticated disk snapshot cache ([decisions.md:135](../../decisions.md), [engine.md §5.3](../../engine.md)); kit step 8 scope ([migration.md:937](../../migration.md)) | M3 in §4 | p95 < 150 ms for the largest archive guest → ship v1 with an in-memory cache only and defer D116 machinery out of the first kit unit. Seconds → D116 stays in step 8 |
| U7 | Whether the clean EC and FC project readers drop unknown fields today | Preserve gate placement ([roadmap.md:69](../../roadmap.md)): a craft-libs primitive first (L-first merge order) versus per-app fixes; component tests found two typed serializers dropping fields ([roadmap.md:102-104](../../roadmap.md)) | Read serde attributes in `plugins-effectcraft/crates/project` and `craft-ecproj-format` at craft-libs `842aedc3b7fd` (`plugins-effectcraft/Cargo.toml:20`), and FilmCraft `crates/project` and `crates/format`. Look for `deny_unknown_fields`, typed structs without `flatten` catch-alls. 1.5 h, source only | Both drop → one L preservation type is the first library PR, before E2. One drops → app-local fix, no L blocking. Neither → D-read shrinks to a test |
| U8 | Whether Craft UI (egui fork) can tell a verified user action from an injected or replayed one | Trust gate B1 "verified input precede approval" ([roadmap.md:70](../../roadmap.md)); D119 ([decisions.md:138](../../decisions.md)) | Source read of `main/egui` input path (`RawInput`, accesskit action requests) and Craft UI dock mounting in `plugins-craft-libs`. 1.5 h | Origin is available per event → consent sheets may render in the shared frame. Not available → consent must be a host-owned surface that plugin views can never overlap or synthesize into. That changes ui.md and step 23 scope |
| U9 | Whether a writable WordCraft target will exist | Text gate ([roadmap.md:86](../../roadmap.md)); step 39 ([migration.md:968](../../migration.md)); NEXT-WORK says the checkout is read-only ([NEXT-WORK.md:43-44](../../../NEXT-WORK.md)). The local `wordcraft` worktree's origin is `storytold/wordcraft` (`source`) | Ask the owner once (5 min). In parallel, 1 h source check of guide APIs in `plugins-photocraft` and `plugins-vectorcraft` for the guide-grid pair PC103/VC035 ([products/proofs.md:32,37,44](../../products/proofs.md)) | Fork authorized → keep the text pair. Not authorized → make guide grid the second portability proof (both hosts have mirrors), and move the text pair behind it |
| U10 | Epoch callback jitter in live audio blocks | D85 block deadline ([decisions.md:104](../../decisions.md)); audio stop via epoch callback ([engine.md:1666](../../engine.md)); earlier max 523,396 ns under `ship` ([research/performance-review.md](../../research/performance-review.md) table row 6) | M4 in §4 | Max < 100 µs at 64-frame / 48 kHz → in-process guarded audio stands. Larger → live audio uses a separate engine configuration without per-tick callbacks and relies on the D109 CPU-time monitor alone |

Not listed because a running worker owns it: EffectCraft and FilmCraft seams (W05, W06), the minimal core
(W07). U2 and U7 should be handed to W05 and W06 as extra rows if they have not covered them.

## 2. Effort check on the phase plan

### Over-invested

- **Product cataloguing in P1.** W02, W03 and W04 are three of seven workers on the 2,400-row sample
  ([LEDGER.md:62-64](../LEDGER.md)). No gate before Suite consumes product rows ([roadmap.md:87](../../roadmap.md)):
  E0–F5 run one fixture. Finish the running tasks; start no follow-ups on excerpts, links or adoption in P2–P4.
- **100-row joins for all 24 studies.** [joins/README.md:98-99](../joins/README.md) requires exactly 100 rows per study.
  For the ten hosts with no writable target ([roadmap.md:24-27](../../roadmap.md)) every row stays `paper` until
  a fork exists. Fill those as light passes (§3) and spend the source time on hosts that can be built.
- **P4 as four authoring forms plus a shared IR.** The graph-first choice already rests on a measured
  1.015 median ratio for a host plan ([roadmap.md:115-117](../../roadmap.md)). Node graphs and operation chains do not
  block any gate before Suite. Narrow P4 to one decision: is the compute-graph wire type also the author-facing
  chain IR, yes or no, with one example from MaterialCraft MC106 and one from EffectCraft.

### Under-invested

- **Base has no owner in this engagement.** Nobody is assigned U1, the lock inventory, or the native control
  list ([roadmap.md:63](../../roadmap.md)). Toolchain is ready: rustc 1.99.1 and `wasm32-unknown-unknown` installed
  (`measured`, `rustup target list --installed`, this machine, 13 Dec).
- **In-tree runtimes (§0.2).** No document inventories what each of the seven runtimes reaches, which
  users' files they load, or what their removal costs. Steps 38 and 40 depend on it.
- **D-read and R** run "alongside E0" ([roadmap.md:65-66](../../roadmap.md)) but have no P2 worker. U7 is the cheap first slice.
- **Runtime measurements under the current policy.** Every surviving number predates D115–D117
  ([research/performance-review.md](../../research/performance-review.md) "What to repeat" column). P3 must run §4 before
  P4 debates authoring forms.
- **Kit port triage.** 24,229 archive runtime and adapter lines ([migration.md:15](../../migration.md)) against a two-crate
  clean kit. A one-hour table of "port as is / port with API 4 change / rewrite" per archive module would size
  steps 1–8 better than further design text.

### Suggested P2 slot use (8 workers maximum, [LEDGER.md:26-27](../LEDGER.md))

W05 and W06 continue. Six host briefs (§3) would fill the machine, so run **four host briefs at once**
(B1, B3, B5, B6 first; B2 and B4 when two finish) and give the other two slots to **Base+U1+U7** and
**U2/U8 source reads plus the in-tree runtime inventory**.

## 3. P2 host briefs for the 20 non-video hosts

Revisions recorded 13 Dec 2026 with `git rev-parse --short=12 HEAD` (`source`). "Mirror" is the writable
`plugins-<app>` worktree on branch `plugin-system`; "main" is the read-only `work/main/<repo>` checkout.
Where both exist and differ, **pin the mirror**, since that is where implementation would land
([redesign/BASELINES.md:7-20](../../../redesign/BASELINES.md)), and note the main delta.

| Host | Mirror rev | Main rev | Plan length | In-tree runtime |
|---|---|---|---:|---|
| PhotoCraft | 6f2c920b2f23 | f58d30c04719 | 726 | wasmi |
| LightCraft | 97d2fe48064c | 178a2549a0ab | 661 | — |
| StencilCraft | — | 8d34572e4c9f | 375 | — |
| VectorCraft | 98524ed58d7e | 99fd2e891906 | 608 | wasmi + JS filters |
| AniCraft | 3466648aa806 | 3466648aa806 | 607 | wasmi + boa |
| FigCraft | 3edf3755897f | ae8b19181dc8 | 720 | wasmi |
| MaterialCraft | 66008fcf601f | 98c6be8ff8aa | 581 | — |
| TextureCraft | 9db7c11ba5a5 | 9c352ba017d4 | 658 | — |
| SoundCraft (2 studies) | 6d26c3317e52 | ccb07e4539fa | 590 | — |
| LoopCraft | — | none (no checkout; [apps/provenance.md:27](../../apps/provenance.md)) | 425 | CLAP/VST3 in process ([apps/loopcraft.md:26](../../apps/loopcraft.md)) |
| WordCraft | `plugin-system/wordcraft` 286aa1442625, origin storytold (read-only) | 7374341f4754 | 822 | — |
| DesignCraft | 3352c3c78dcb | 7fa387ae1b9e | 518 | — |
| DeckCraft | — | 720c81d951b5 | 357 | — |
| PdfCraft | — | 80acbd07015b | 403 | boa |
| GridCraft | — | 607466faeaf4 | 547 | — |
| MailCraft | — | fc280110faa7 | 431 | — |
| NoteCraft | — | 544156880190 | 399 | — |
| CADCraft | — | 8273ef22d617 | 599 | — |
| SolidCraft (2 studies) | — | fbbba21c490a | 539 | Wasmtime + WIT, rhai |
| Craft Anything | — | b8be97a8ce47 | 356 | Wasmtime 49 components |

Plan lengths are `wc -l apps/<host>.md`. Several main checkouts moved past the plan pins in
[apps/provenance.md:21-33](../../apps/provenance.md) (for example SolidCraft, MailCraft, NoteCraft); light passes
must recheck cited symbols with `xtask seams` at the new pin rather than reuse old line numbers.

**Full join** = 100 rows with source seams for every row that touches the host, pinned in `seams.tsv`.
**Light pass** = 100 rows satisfying the `joins` check from the plan and product rows (`status` `paper`),
plus source seams only for the [proofs.md](../../products/proofs.md) case and at most five seams it needs.

| Brief | Hosts | Shared model | Depth | Reason |
|---|---|---|---|---|
| B1 Raster and catalog | PhotoCraft, LightCraft, StencilCraft | Tiled raster layers, colour layouts (D93), non-destructive recipes | PC full, LC full, ST light | PC is the third raster host in step 24 ([migration.md:953](../../migration.md)) and has a mirror and a wasmi smart-filter seam. LC has a mirror and a catalog family with no other host. ST has no mirror and 149 Rust files at main; its proof ST161 is read-only |
| B2 Vector and timeline canvas | VectorCraft, AniCraft, FigCraft | f64 paths, artboards, symbols with clocks, element trees | VC full, AC full, FG full (last) | All three have mirrors and existing wasmi loaders to inventory. VC pairs with PC on the guide grid (U9). FigCraft collaboration (FG104) is the weakest local case; run it last and reuse W04's adoption output |
| B3 Surface graphs | MaterialCraft, TextureCraft | Typed node graphs, cooks, multi-map outputs | MC full, TC full | Both mirrors. MC106 port rewrite is the best P4 test of a graph IR; sharing one worker avoids two readings of the Substance studies ([products/README.md:55-56](../../products/README.md)) |
| B4 Audio | SoundCraft (Logic and Pro Tools studies), LoopCraft | Sample clock, note events, instruments | SC full (both studies share seams, [joins/README.md:120](../joins/README.md)), LP light | SC has a mirror; LP has no source at all, so every LP row stays `paper` and the brief records the missing checkout as a blocker |
| B5 Text and layout | WordCraft, DesignCraft, DeckCraft, PdfCraft | Styled text runs, story flow, pages, revisions | WC full, DC full, DK light, PD light | WC and DC are the roadmap's Text gate. WC is read-only but its source is local, so a full join is cheap and resolves U9's fallback. DK and PD have no mirror |
| B6 Records, geometry and workbench | GridCraft, MailCraft, NoteCraft, CADCraft, SolidCraft (SOLIDWORKS and Fusion studies), Craft Anything | Structured records with app-owned transactions; exact geometry for the two CAD hosts | all light | No mirrors, so no implementation in this programme. SolidCraft and Craft Anything get one extra row each recording their Wasmtime runtime and WIT surface, since both contradict the core-module ABI ([research/engine-perf.md §4.3](../../research/engine-perf.md)). Craft Anything still lacks a graded study ([NEXT-WORK.md:47-49](../../../NEXT-WORK.md)) |

Coverage check: 3 + 3 + 2 + 2 + 4 + 6 = 20 hosts, each once. Ten full joins (PC, LC, VC, AC, FG, MC, TC, SC, WC, DC),
ten light passes (ST, LP, DK, PD, GC, MA, NC, CC, SO, CA). Every brief also returns one line on its host's
in-tree runtime or plugin loader, if any, for the inventory in §2.

## 4. Five CPU-only measurements for P3

All run in a bench-crate copy, offline, `-j 3`, `taskset` to one core, on this 8-thread, 7 GB machine with
swap full (`measured`, `free -g`, 13 Dec). Record the command, `rustc 1.99.1`, Wasmtime 51.0.0 or wasmi 2.0.6,
and the output path under `~/.cache/craft-plan/<worker>/`. Each measurement checks output equality before timing.

| # | Measurement | Setup | Pass / fail threshold | Decision it changes |
|---|---|---|---|---|
| M1 | Guarded custom kernel versus native | 1080p RGBA32F radius-1 glow, guest built with `+simd128`, native built with AVX2. Wasmtime with `epoch_interruption(true)`, a 1 ms ticker thread calling `increment_epoch`, and `epoch_deadline_callback` reading a cancel flag per [engine.md:1654-1667](../../engine.md). 30 interleaved trials, median and p95 of the ratio | Pass: median ≤ 1.3× and p95 ≤ 1.5×. Fail: median > 2× | U3: custom kernels in E4 as first-class versus plan-first only; whether D115's per-tick callback stays |
| M2 | Instance lifecycle under D117 | `InstancePre::instantiate` into a new `Store`, first call, drop; 10,000 cycles with the archive-sized guest. Repeat with the pooling allocator. Track RSS and virtual reservations at 1, 64 and 512 live instances with `memory_reservation(4 GiB)` | Pass: p95 < 25 µs, RSS returns to baseline ± 5 %, 512 live instances admitted. Fail: p95 > 250 µs or any reservation failure | U5: instance per call versus pooled reuse with a reset proof; `OnDemand` versus pooling in [engine.md:630](../../engine.md); a cap on simultaneous grant generations |
| M3 | Cold compile and cache hit | Build one archive guest (Lumen Glow at `archive/pre-redesign-20261212`) to Wasm once. Time `Module::new` cold 20 times, then `Module::deserialize` from an in-memory serialized copy, then the same plus an HMAC-SHA-256 over the bytes | Pass (drop the disk cache from v1): cold compile p95 < 150 ms. Fail: > 1 s | U6: whether D116's authenticated disk snapshot belongs in kit step 8 or later |
| M4 | Live audio jitter with epochs | 64-frame stereo biquad at 48 kHz pace (1.333 ms period) for 60 s, guard callback as in [engine.md:1666](../../engine.md), a second thread running M1 load. Record per-block p99.9 and maximum elapsed | Pass: p99.9 < 20 µs and max < 100 µs. Fail: max > 300 µs | U10: in-process guarded live audio versus a separate audio engine configuration without per-tick callbacks |
| M5 | Bit equality and NaN cost | Same guest kernel set (scalar, simd128, `f32` min/max, division by zero, NaN-producing ops) on Wasmtime with canonicalization off and on, and on wasmi 2.0.6 `deterministic`. 10⁶ random inputs including NaN payloads; FNV-1a of outputs as in [research/performance-review.md](../../research/performance-review.md) "A faster answer can be different". Time Wasmtime on/off with M1's kernel | Pass: finite outputs identical across all three; canonicalization costs ≤ 5 %. Fail: any finite mismatch | U4: whether D3's "bit-exact on every machine" holds, whether `cranelift_nan_canonicalization` flips to `true`, and whether wasmi replay can be an oracle for step 34 |

None needs a GPU, an app GUI, plugin networking or a push. M3 is the only one that compiles an archive package;
schedule it as the single cargo build slot.

## 5. Evidence tags for this file

- `source`: §0 facts, §3 revisions and runtime column, the wasmi SIMD module, EC and FC CLI paths, engine.md config lines.
- `measured`: toolchain and memory facts in §2 and §4, on this machine on 13 Dec 2026.
- `paper`: all decision references in §1 and §2.
- `hypothesis`: every expected outcome in §1 and every threshold in §4.
