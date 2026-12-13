# CV19 · Round 12 confirmation

13 December 2026, 19:08–19:25 UTC. Confirmation 2 of 2, Opus High. I read both installed rows in full at plugins-home `48df41e`, the round-12 diff (`git diff 48df41e~1 48df41e`), CV16 and CV17. `xtask joins docs --hash` printed `e4cc9784d3425442` for PR071 and `6340a6d39655447b` for AE029. I checked every new sentence against FilmCraft `05825bc05f5a` and EffectCraft `c365cc90aa69` with read-only `git --no-lazy-fetch show`. [RN1](RN1-runner-observables.md) appeared while I worked. I read it after my source pass and cite it where it agrees.

**Summary.** Both rows have one decision-changing fault, each with a one-sentence fix. The border sentence is sound and satisfiable on both layouts. PR071's new provenance sentence names the wrong boundary at the pin. The FilmCraft preview delivers sRGB RGBA8, not a linear plane, so a correct host fails the literal clause. AE029's new tile-seam repeat lets the runner choose the seam axis. A guest that fails only across the other axis passes with an error of 0.000119985. The hard counterexample (CPU on cold frames, GPU on warm hits) is caught, but only by the runner's branch observation on hits. No numeric clause catches it.

## PR071 · The preview sink delivers RGBA8, so "the plane that the sink delivered" has no linear form

**Source.** The FilmCraft CPU preview never delivers or caches a float plane:

- `render_sequence_rgba8` builds the float canvas and converts it at once: `canvas.into_image()` followed by `over_black_with_alpha_rgba8()` (`crates/render/src/lib.rs:105–113`).
- The preview frame type is `Rgba { w, h, px: Vec<u8> }`, "sRGB RGBA8 over black" (`crates/ui-egui/src/frames.rs:80–86`).
- `render_job` returns that RGBA8 (`frames.rs:1539–1577`). The worker stores `Arc<Rgba>` in the done cache (`frames.rs:1435`, `Cache::insert` at `:535`). A hit returns the same `Arc<Rgba>` (`frames.rs:890–896`).
- The Program monitor uploads it as an egui managed texture (`panels/monitor.rs:116–134,801–831`; `Rgba::color_image` at `frames.rs:88–98`).

**The new clause.** Round 12 reads: "Every linear-plane comparison within 1e-5 reads the CPU-composited plane that the sink delivered … on the first delivery and on every hit." On the preview sink the delivered plane is 8-bit sRGB over black. Taken literally, a correct host fails the 1e-5 comparison at once. sRGB quantisation alone is about 1e-3, and over-black projection clamps the signed −0.5 samples to 0. On a hit no linear plane exists anywhere in the host, so "on every hit" cannot be run on the literal reading.

**The intended reading also needs text.** The runner could instead capture the float canvas before conversion. The row does not name that point. It also does not require the delivered RGBA8, cached hits included, to equal `over_black_with_alpha_rgba8` of the captured plane byte for byte. Without that equation, two runners can implement the clause differently. One reads the delivered bytes and fails every correct host. The other compares a float capture that nothing ties to the presented bytes, which is the detached-plane gap CV17 found. Round 12 already wrote the equivalent sentence for AE029 (row line 148). PR071 needs its counterpart. RN1 reaches the same conclusion independently: "The CPU preview stores RGBA8, so its cache alone cannot supply signed f32" ([RN1 FilmCraft row](RN1-runner-observables.md)). RN1 is not part of the hashed row.

**One-sentence fix.** *The preview sink compares at two named points, both bound by the runner to the same frame and attempt: the f32 canvas that `render_sequence_rgba8` captures before `over_black_with_alpha_rgba8` (crates/render/src/lib.rs:105–113), against C within 1e-5, and the RGBA8 frame actually presented, cached `Arc<Rgba>` hits included (ui-egui/src/frames.rs:535,890–896,1435), which must equal `over_black_with_alpha_rgba8` of that capture byte for byte.*

**What the runner must record for PR071's provenance clause.** These items come from source and have not been exercised. RN1 lists the same anchors.

1. The launched process environment, read by the runner from outside the app: `FILMCRAFT_CPU_COMPOSITE=1`. Under it `set_wgpu` never runs (`apps/filmcraft/src/main.rs:658–662`), `app.gpu` stays `None`, and `gpu_present` returns at its first line (`ui-egui/src/app/gpu.rs:46–47`).
2. For each Program paint, the egui texture of the picture shape, observed at the egui paint output, not in FilmCraft code. A CPU delivery is a managed texture named `monitor-program` (`monitor.rs:107–113`) whose `TexturesDelta` bytes equal `color_image(false)` of the cached RGBA8. A GPU delivery is a native `TextureId::User` from `register_native_texture` or `update_egui_texture_from_wgpu_texture` (`gpu.rs:64–80`). That holds even when a CPU-rendered layer is only drawn by the GPU (`render/src/plan.rs:665–669`).
3. The shown `FrameKey` (`program_picture()`, `ui-egui/src/app/textures.rs:68–73`), with target `Sequence` and never `SequencePlan` (`monitor.rs:84–86`), plus frame, size, revision and `draft=false`. Only an exact key counts as a delivery. The CPU path shows stand-ins from earlier frames, earlier requests and the last texture while a frame renders (`monitor.rs:812–818,830`). Comparing a stand-in as the "first delivery" would fail a correct host.
4. For every render job, the float canvas, its SHA-256 and its attempt. For every hit, the producing job of the served `Arc<Rgba>`, by pointer identity or byte hash. The binding is then the byte equation above.
5. That the render-preview path (`frames.rs:1540–1556`) and the opaque 8-bit shortcut (`render/src/lib.rs:108–110`) were not taken. The second cannot fire while an entry is present.
6. Optional, independent of the app: a wgpu API trace showing that the `filmcraft-composite` shader module (`crates/gpu/src/lib.rs:353`) is never created.

## AE029 · The tile-seam repeat does not fix the seam axis

**Clause.** "Full-mask P0 also runs once more with only that impulse moved to one sample before an interior tile boundary … so its clear neighbour beyond the boundary lies in the next tile." Tiles are 2-D (odd u × v). The clause lets the runner pick a vertical boundary (x = k·u) or a horizontal one (y = l·v). CV17's guest normalises a dim cross-tile contribution by one tap when the neighbour lies in another *horizontal* tile. The mirror-image guest does the same for a neighbour in another tile *row*. It is equally natural, for example a guest that processes rows in bands.

**Measured** (probe below, u,v = 23,25, s₀ = 0.337, eight fixture variants, the same result on each):

| Z position | Guest faulty across vertical seams | Guest faulty across horizontal seams |
|---|---:|---:|
| (91,78), before x = 92 | 0.000119985 | **0** |
| (83,74), before y = 75 | **0** | 0.000119985 |
| (91,74), before interior corner (92,75) | 0.000119985 | 0.000119985 |

Whichever axis the runner picks, one guest passes the repeat. Away from a seam, both guests are exact on every other plane (CV17 measured the vertical-seam case over 128 walk states). The randomly drawn Z touches a horizontal seam only when its row is ≡ v−1 or 0 (mod v), about 2 in 25 per draw. Eight draws therefore miss with probability about 0.51, from (23/25)⁸. That is arithmetic, not a measurement. The error 0.000119985 exceeds 2e-5. The fault needs no edit history and no saturation, so it lies outside the declared uncredited classes.

**One-sentence fix (tested).** *Move that impulse to one sample before an interior tile corner not used by any drawn corner region, at (k·u−1, l·v−1), so its east, south and south-east neighbours lie in three other tiles.* The draw rules admit (91,74) on all eight variants: isolation within Chebyshev 2, lit-row distance, the grey distance and every corner region. It catches both guests.

**The preview capture point is executable, with three precisions.**

- The cited lines `ui-egui/src/frames.rs:2041–2069` are the disk-cache read (`disk_frame`) and `finish_key`. Packing happens in `cpu_frame` (`frames.rs:936–942`), which calls `F16Frame::from_image` (`frames/f16.rs:39–50`). The f32 capture point is the `img` argument of `cpu_frame`. This is a citation fix only.
- A cached delivery may be a **disk** hit (`frames.rs:1988–1993,2041–2049`), and the disk cache survives project close and reopen. C5 replays after close and reopen, so the runner must persist each attempt's f32 capture across processes, keyed by disk key and bit hash. The disk round trip is lossless: binary16 bits under LZ4 (`render/src/disk_cache.rs:19,1313–1346`), re-run through the idempotent `finite`. After C5's same-size, same-mtime rewrite, a stale disk hit binds to the pre-rewrite attempt, whose capture fails the comparison against R(P′). That is the intended outcome.
- "Rounded to binary16" should mean round to nearest, ties to even, with subnormals kept, then `finite` (NaN to 0, ±inf to ±65504). That is what the pinned `half` conversion does. A runner must also record the `FrameImage` variant (`frames.rs:150–156`). A `Cpu` (8-bit) or `Gpu` delivery has no CpuF16 frame and fails.

What the runner must record for AE029: each fresh render's f32 image at `cpu_frame` with job key, attempt, `skip_hdr_step` and SHA-256. For each delivery: the variant, the bit SHA-256 and its source (fresh render, memory hit or disk hit, the last with its disk key and producing attempt). Then check that bits = finite(RNE₁₆(capture)) exactly, and that the capture is within 1e-5 of the signed reference for the current inputs.

## Border sentence (both rows)

The round-12 text is word for word the sentence CV16 tested. Reflection maps −1 to 1 and N to N−2 per side. The comparison covers each side alone, edge repeat and reflection, on unmasked first-pass P0–P2 output after RGBA32F storage.

**Satisfiable on the fixed layouts (measured).** On CV17's plates (CV16's main layout) top and bottom reflection change nothing (0 on all eight variants), as CV16 found. Repaired as CV16 did, every one of the eight side and mode tests passes on all eight variants. For PR071, P1's level in (1,1.5) moves to (25,1) and P2's to (25,94), both at 1.125. The count stays at 9, and the distance-3 pair (0,10)–(3,10) remains. For AE029, P1 gains level-2 impulses at (40,1) and (40,94), giving 12 impulses. Smallest change after repair: PR071 top 0.004902778, bottom 0.005319444, left 0.011256415. AE029 top and bottom 0.039222222. Walk admission is unchanged: PR071 0.020111110 and AE029 0.004046023.

The sentence is a draw rule only. The guest is one function, so certifying it on P0–P2 first-pass output covers every later dispatch of the same guest on every route. Each route runs P0–P2 cold, tiled and untiled in AE029. A host that alters border behaviour on later dispatches has to change the consumed bytes or the dispatch. The consumed-input binding catches that (variant 3 below).

## Hard counterexample · CPU on cold frames, GPU on warm hits (PR071)

**Caught by round 12, at exactly one observation:** "the runner itself observes the final compositor branch … on the first delivery and on every hit". On a warm hit this host presents a native GPU texture with a `SequencePlan` key. No CPU plane of that attempt is bound to that handoff, so the binding fails.

**No numeric clause catches it (modelled).** I modelled the GPU frame as the CPU composite stored in binary16 (`gpu/src/lib.rs:54,641–650`) and resolved to sRGB 8-bit. The CPU frame is the same composite converted directly. Across 393 planes per variant (128 walk states × 3 frames plus 9 live-clip planes), the RGB bytes differ on 11 to 118 planes, by at most **1 code**. The 8-code check passes everywhere. The 1e-5 linear check, on the reading that captures a float plane, sees the cold CPU capture and nothing else. With the PR071 fix above, the byte equation adds a numeric catch on the planes that differ, but not on all of them. The resolve shader's exact arithmetic is unverified, since no GPU ran.

## Probe · wrong implementations tested

Scratch is in `~/.cache/cv19-1213/`, with `TMPDIR=$PWD/tmp cargo build --release --offline -j 3`. The probe copies CV17's helper code (fixtures, Coverage v1, walk states, admission) unchanged and adds new code. It has no dependencies and no comments, and CV17's original was not edited. Output is in `run.log`, eight fixture variants per test. Exact binary16 rounding uses f64 arithmetic: RNE, RTZ and RNE with subnormal flush.

| # | Wrong implementation (new area) | Result | Disposition |
|---|---|---|---|
| 1 | AE029 preview packer rounds binary16 **toward zero** | Differs from RNE(capture) on 131/131 compared planes and 17,716–19,717 samples per variant, worst 0.0078125. Grey 0.95 gives 0.9497070312 against 0.9501953125 | Fails AE029 line 148 (delivered = capture rounded to binary16) |
| 2 | AE029 preview packer **flushes binary16 subnormals** | Z's neighbours: capture 1.4998e-5, RNE 1.5020e-5, flushed 0. Differs on 1–65 of 131 planes per variant. On four variants the worst error is 0.000015020, below 2e-5 | Fails line 148 by exact equality, even where the error falls in the declared uncredited band |
| 3 | PR071 host serves the **clip's source-space entry plane translated** to the adjustment on warm hits, so border halos differ from first pass | Composite error 0.093611114–0.168933317 in all 128 states. CV17 plates 0.117666662. Also at T = (3,−5), (1,6), (5,7). It consumed S, not B (gap 16) | Fails "every entry plane … equals R(B,s) of the plane it consumed" and the reuse-receipt hash |
| 4 | PR071 compositor **switches to GPU on warm hits only** | At most 1 code of RGB difference. 8-code check passes | Caught only by the branch observation on hits (above) |
| 5 | AE029 tiled guest faulty only **across horizontal seams** | 0 at a vertical-boundary repeat; 0.000119985 at a horizontal boundary or a corner | **Finding** (AE029 above) |
| 6 | Border repair under the existing walk | All 16 side and mode tests pass on both rows. Walk admission unchanged | Sentence satisfiable |

Not verified: no app, guest, adapter, GPU, codec, egui paint output or installed gate ran. The FilmCraft LUT is modelled as exact sRGB rounding. The GPU resolve is modelled as binary16 storage followed by sRGB 8-bit. The capture points, hit sources and texture kinds come from reading source at the pins, not from executing them. The (23/25)⁸ miss rate is arithmetic.

## Round-12 changes and executability

| Change | Check |
|---|---|
| Border admission (both rows) | Correct and satisfiable. It catches CV16's reflection guest and the top-only repeat. It certifies the single guest function on every route |
| PR071 provenance clause | The branch is observable at the egui paint output (managed against native texture) and in the Program `FrameKey` target. The env var is a control. The linear-plane wording fails at the pin because the preview delivers RGBA8. Needs the two-point sentence above |
| AE029 seam repeat | Reachable. It needs a P0 variant, which `layer.replaceSource` with an equal-size sequence supplies (row line 119), or a separate cold session. The command is not named. The axis is open: needs the corner placement above |
| AE029 preview two-point clause | Executable at `cpu_frame` (`frames.rs:936–942`). The citation points at the disk read instead. Disk hits need captures that persist across reopen. "Rounded" should state RNE with subnormals kept and `finite` |

## X68 stop condition

**Not met.** Two faults lie outside the declared uncredited classes. First, AE029: a tiled guest faulty across horizontal seams passes the round-12 repeat when the runner chooses a vertical boundary, and the reverse guest passes when it chooses a horizontal one, with error 0.000119985 > 2e-5. Second, PR071: the provenance clause compares "the plane that the sink delivered" within 1e-5, but the FilmCraft preview delivers and caches only sRGB RGBA8. A correct host fails the literal clause, and the float capture point and its byte relation to the presented frame are unnamed. Neither fault involves three or more classes, edit adjacency, saturation outside the credited ranges, or errors bounded by 2e-5. Both have one-sentence fixes, and both define runner observation boundaries. Under X68 they belong in RN1's runner specification, cited from the rows by versioned rule once that runs. If round 13 adds exactly these two sentences, I found nothing else outside the declared classes in this pass.

Verdict PR071: reject e4cc9784d3425442
Verdict AE029: reject 6340a6d39655447b
