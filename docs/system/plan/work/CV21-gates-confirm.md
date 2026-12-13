# CV21 · Round 13 confirmation

13 December 2026, 19:23–19:36 UTC. Confirmation 2 of 2, Opus High. I read both rows in full at plugins-home `0741594`, the round-13 diff (`git diff 0741594~1 0741594`) and CV19. The rows have not changed since then: at `ce36ab9`, `xtask joins docs --hash` prints `f04a2ee7bcf28a9f` for PR071 and `cca99cf8328988a5` for AE029. I checked each new sentence against FilmCraft `05825bc05f5a` and EffectCraft `c365cc90aa69`, read-only, with `git --no-lazy-fetch show`. CV20 was not in the tree while I worked.

**Summary.** I reject both rows. Each has a fault outside the declared uncredited classes, and each fault has a one-sentence fix.

- **PR071.** The new byte equation does not name the conversion it checks against. The only 8-bit conversion the row defines is `code()`. The pinned FilmCraft conversion is a 12-bit lookup table, and it differs from `code()` by 1 code at 2,110–2,380 bytes per fixture variant. A runner that reads the clause through `code()` fails every correct host. A runner that uses the host's own conversion passes the dithering host and binds nothing.
- **AE029, faint tile witness.** The witness at (ku−1,lv−1) carries a dim contribution across seams in only one set of directions. A guest that is wrong only when the faint source lies in a later tile passes, with error 0.000119985.
- **AE029, binary16 ties.** The clause correctly says ties go to even, but no admitted draw has to contain a tie. A packer that rounds ties away from zero passes on 6 of 8 fixture variants. Where ties do occur, its error is up to 0.000976562.

The round-13 fixes to CV18 and CV19 are correct and satisfiable. The X68 stop condition is not met.

## Round-13 sentences checked against the pins

| Sentence | Check | Result |
|---|---|---|
| PR071: float capture before 8-bit conversion, within 1e-5 | One named point exists: `let img = canvas.into_image()` in `render_sequence_rgba8` (`crates/render/src/lib.rs:111`). The preview reaches it through `render_job` (`crates/ui-egui/src/frames.rs:1559–1563`). The opaque shortcut (`lib.rs:108–110`) skips the float image, but it cannot fire while an entry is present (CV19). The render-preview path (`frames.rs:1540–1556`) decodes a stored file, not a CPU composite, so "CPU-composited" excludes it. The size depends on Program playback resolution. The paused default is Full (`ui-egui/src/state.rs:357`, `panels/monitor.rs:65–70`). Playback defaults to 1/2, which would give a 64×48 capture. The row does not state this. | Sound, given the precision below |
| PR071: presented 8-bit frame equals "that capture's conversion" byte for byte | The conversion is `Image::over_black_with_alpha_rgba8` (`render/src/image.rs:239–247`) → `over_black_row` (`:256–271`). It computes a 12-bit index `(clamp(v,0,1)·4095+0.5) as i32` (`color/src/lib.rs:276–278`) and looks it up in a 4096-entry table of `(linear_to_srgb(i/4095)·255+0.5) as u8` (`:256–259`). Alpha is `alpha_u8`, which rounds half up (`image.rs:276–280`). There is no dither. The row does not name this function, and its own `code()` differs from it. | **Finding 1** |
| PR071: is the conversion deterministic? | Yes (measured). The table built with f32 `powf` agrees with an f64 build at 4096/4096 entries. The closest pre-truncation value lies 4.30e-4 code from an integer, far beyond libm error (about 3e-5 code), so the table does not depend on the platform. The conversion runs per value, with rayon splitting only by row. | Deterministic |
| PR071: runs with T=(1,0) px; each top and bottom substitution changes an entry sample by more than 2e-5 | Satisfiable on CV19's repaired plates in all 8 variants. Smallest changes: top repeat 0.235333443, top reflect 0.004902778, bottom repeat 0.224666685, bottom reflect 0.005319444. "Must" is an admission condition here, because a substitution exists only in the reference. | Sound |
| AE029: witness at (ku−1,lv−1) for an interior tile corner | Feasible at (91,74) on all 8 variants. Catches both of CV19's axis guests (0.000119985). Covers cross-tile reads in only five of eight directions. | **Finding 2** |
| AE029: capture at `cpu_frame` (`frames.rs:936–942`) | Correct. `cpu_frame` packs `CpuF16` only under `skip_hdr_step`, which is the 32 bpc desktop case (`frames.rs:922–927`). It is called from three sites (`frames.rs:2235, 2252, 2260`): CPU compositing with GPU layer effects, GPU compositing read back, and pure CPU. All three pass the composite as the `img` argument, so the capture point is single. With a GPU read-back, the 1e-5 comparison still decides numerically. A `FrameImage::Gpu` delivery (`:2217`) has no `CpuF16` and fails. | Sound |
| AE029: memory and disk hits, across reopen | A disk hit rebuilds `CpuF16` from stored bits through `from_bits` (`frames.rs:2041–2049`, `f16.rs:53–58`). Entries are written only when `dc.pays_off(bytes, took_us)` (`frames.rs:2024–2027`), so 128×96 frames may never reach disk. That makes the clause possibly vacuous, not wrong (unverified, nothing ran). | Sound |
| AE029: round to nearest, ties to even, subnormals kept, after the finite step | Matches `half` `convert_from_f32_slice` followed by `finite` (`f16.rs:28–50`). The words "after the pinned finite step, rounded" can be read as finite-then-round. The two orders differ only for values of 65520 or more, or NaN, which the admitted inputs never produce. | Correct as a rule. Trigger never issued: **Finding 3** |

## Finding 1 · PR071 · The byte equation's conversion is unnamed, and `code()` is not the pinned conversion

**Clause:** "the presented 8-bit frame, cache hits included (render/src/lib.rs:105–113, ui-egui/src/frames.rs:80–86), which must equal that capture's conversion byte for byte." The citation points at the call site, but the clause names no function, rounding rule or alpha rule. Elsewhere the row defines exactly one 8-bit conversion: `code(v)=round(255 linear_to_srgb(clamp(v,0,1)))`. X67 (17) itself asks for the "pinned conversion (rounding mode stated)".

**Measured** (probe, 393 PR071 planes per variant: 128 walk states × 3 frames plus 9 clip planes):

| Conversion compared with the pinned 12-bit LUT | Planes differing | Bytes differing | Worst |
|---|---:|---:|---:|
| `code()` (the row's formula) | 345–393 / 393 | 2,110–2,380 | 1 code |
| Ordered 4×4 Bayer dither, then floor | 393 / 393 | 9,954–11,027 | 1 code |
| Pure gamma 2.2 | 393 / 393 | 39,660 | 9 codes |

A sweep of 65,537 values on a 2^-16 grid gives the same picture: the LUT and `code()` differ at 1,007 values, each by 1 code.

**Which reading decides:**

1. *Conversion = `code()`.* Every correct pinned host fails, on 345 or more of 393 planes per variant.
2. *Conversion = whatever the host does.* The runner cannot compute that independently. The equation then only ties the bytes to some function of the capture. The dithering host passes, and the gamma-2.2 host is caught only by the 8-code check (32/393 planes exceed 8 codes).
3. *Conversion = `over_black_with_alpha_rgba8` at the pin.* The correct host passes, and every host above fails on every variant.

Only reading 3 lets the clause do its job. That job is to bind the presented bytes to the compared float capture, so that a detached or stale frame fails. Readings 1 and 2 do not.

**Hard counterexample (FilmCraft host with ordered dithering).** The deciding clause is the byte equation. Under reading 3 the dithering host is a **wrong host that is caught**: its presentation is not the pinned FilmCraft presentation, and it differs at about 10,000 bytes per variant. The 8-code checks cannot catch it, because they allow a 1-code difference. If FilmCraft adopts dithering, that is a new pin and the row is re-pinned. The clause is **not worded so** at present. Under reading 1 the correct host fails as well, and under reading 2 the dithering host passes.

**One-sentence fix.** *The presented 8-bit frame must equal, byte for byte, `Image::over_black_with_alpha_rgba8` of that capture as pinned (crates/render/src/image.rs:239–280, crates/color/src/lib.rs:256–278: RGB from the 4096-entry table at index ⌊clamp(v,0,1)·4095+0.5⌋, alpha ⌊clamp(a,0,1)·255+0.5⌋, no dither), with the Program monitor paused at Full resolution; `code()` serves only the 8-code checks.*

## Finding 2 · AE029 · The corner witness crosses seams in only five of eight read directions

**Clause:** "Full-mask P0 also runs once more with only that impulse moved to (ku−1,lv−1) … so its clear neighbours lie in the next tile across both axes." The faint source sits in the north-west tile. Its east, south and south-east neighbours read it across a seam. Seen from the reading pixel, those reads point west, north-west, north, south-west and north-east. No dim read points east, south or south-east.

**Wrong guest (new area: read direction).** This is a tiled guest that normalises an isolated dim contribution by one tap. Unlike CV17's and CV19's guests, it does so only when the source lies in a *later* tile, that is, to the east or south of the reading pixel's tile. This mirrors CV10's one-direction repaint host. Its fault needs no edit history and no saturation.

**Measured** (corner (92,75), tiles 23×25, s₀ = 0.337, all 8 variants identical):

| Witness position | CV19's axis guests | Later-tile-read guest |
|---|---:|---:|
| (ku−1,lv−1) = (91,74), as written | 0.000119985 | **0** |
| (ku,lv) = (92,75) | 0.000119985 | 0.000119985 |
| (ku,lv−1) = (92,74) | 0.000119985 | 0.000119985 |
| (ku−1,lv) = (91,75) | 0.000119985 | 0.000119985 |

The guest is exact on P0–P2 first pass and at the in-tile faint witness (0 on all variants). The trigger is an isolated excess in [3e-4, 5e-4), which only the faint witness provides. Masked walk states scale it below threshold. The L=2 seam rotations are bright and never trigger it. So it passes AE029 as written, and its error of 0.000119985 exceeds 2e-5.

**One-sentence fix (tested).** *Full-mask P0 also runs twice more, with only that impulse moved first to (ku−1,lv−1) and then to (ku,lv) for an interior tile corner (ku,lv) outside every reserved region, keeping every isolation rule, so its clear neighbours read it across a tile boundary in all eight directions.* Together the two positions cover all eight read directions. (92,75) passes every draw assertion on all 8 variants.

## Finding 3 · AE029 · No admitted draw has to present a binary16 tie

**Clause:** the delivered `CpuF16` must equal the capture "rounded to binary16 to nearest with ties to even". The rule is right. Under X67 (9), though, a fault whose trigger is never issued is not tested. Ties are exact f32 values halfway between two binary16 values, and the row has no fixed sample that is one.

**Wrong host (new area: tie rule).** This packer is correct except at ties, which it rounds away from zero. Hand-written f32→f16 packers that add half an ulp and then truncate commonly do this.

**Measured** (131 preview captures per variant: P0–P2 first pass plus 128 walk states):

| Variant | Tie samples | Above 2e-5 | Worst error |
|---|---:|---:|---:|
| v0 | 12 on 12 planes | 12 | 0.000976562 |
| v1–v6 | **0** | 0 | 0 |
| v7 | 16 on 16 planes | 16 | 0.000976562 |

On 6 of 8 variants the ties-away packer equals round-to-nearest-even on every sample, so it passes. The fixtures are not random draws, so the miss rate over eight real draws is a hypothesis. The fault is still draw-dependent, which X67 (9) forbids. Errors at ties reach one binary16 ulp: 0.000976562 near 1, and more than 2e-5 for any value of 2^-5 or more. They fall inside the credited range and outside every declared uncredited class.

**One-sentence fix (tested values).** *Each plate also holds one opaque sample, at Chebyshev distance at least 3 from every other non-clear sample, of exactly (0.5+2^-12, 0.5+3·2^-12, 0.5+2^-12), so every full-mask preview delivery presents binary16 ties with an even lower neighbour and an odd lower neighbour.* Probe: round-to-nearest-even gives (0.5, 0.50097656). Ties away from zero gives 0.5004883 in red. Ties toward zero gives 0.5004883 in green. The sample is below threshold, inside the credited range, and passes through unchanged where the mask is full.

## Probe · wrong implementations tested

Scratch is in `~/.cache/cv21-1213/`. It starts from a copy of CV19's probe (`~/.cache/cv19-1213/`, not edited) and adds new functions. It has no dependencies and no comments. Build: `TMPDIR=$PWD/tmp cargo build --release --offline -j 3`. Output is in `run.log`, eight fixture variants per test.

| # | Wrong implementation (new area) | Result | Disposition |
|---|---|---|---|
| 1 | FilmCraft presentation with 4×4 ordered dither | Differs from the pinned LUT at 9,954–11,027 bytes per variant, worst 1 code. Passes the 8-code check | Fails the byte equation once Finding 1's fix names the conversion. Undecided as worded |
| 2 | FilmCraft presentation with pure gamma 2.2 instead of sRGB | 39,660 bytes differ, worst 9 codes. 32/393 planes exceed 8 codes | Caught by the 8-code check. Also caught by the byte equation under Finding 1's fix |
| 3 | FilmCraft presentation with exact `code()` (no LUT) | Differs at 2,110–2,380 bytes, worst 1 code | A host change. It fails under the fix. As worded, a `code()` reading fails the *correct* host instead (**Finding 1**) |
| 4 | AE029 tiled guest wrong only for dim reads from a later tile | 0 at (ku−1,lv−1). 0.000119985 at the other three corner samples | **Finding 2** |
| 5 | AE029 binary16 packer rounding ties away from zero | 0 mismatches on 6/8 variants. Up to 0.000976562 where ties occur | **Finding 3** |
| 6 | PR071 border admission at T=(1,0) | Top and bottom, both modes: smallest 0.004902778 | Satisfiable |
| 7 | Determinism of the pinned sRGB table | f32 and f64 builds agree at 4096/4096. Closest boundary 4.30e-4 code | Deterministic |

## Executability and X69 dependence

Neither capture point can be reached without code inside the app process. FilmCraft's control API has no float frame read-back (I searched `crates/ui-egui/src/control.rs` for linear, f32 and read-back terms and found none). The float canvas exists only as a local in `render_sequence_rgba8` and is dropped after conversion. EffectCraft's `cpu_frame` argument is likewise local. I did not search exhaustively for an EffectCraft test seam (unverified).

Both two-point clauses therefore depend on RN1's `obs.delivered_plane`: the stage plane plus the delivered payload with its conversion. They also depend on `obs.first_delivery` for "first delivery" and on `obs.handoff` for hits, including across reopen. PR071's second sentence depends on `obs.compositor_branch`. RN1r found all of these to be in-host hooks that a host could falsify (RN1r:7, :20, :41). The binding of capture to delivered bytes is therefore only as strong as a hook the host does not control. Findings 1–3 do not depend on X69. Each is a text fault that a runner could not resolve by observing more.

## X68 stop condition

**Not met.** Three faults lie outside the declared uncredited classes, and none of them needs a runner observable:

1. PR071's byte equation has no named conversion. The row's own `code()` fails every correct pinned host at 2,110–2,380 bytes per variant, and the alternative reading passes a dithering host.
2. AE029's corner witness misses dim cross-tile reads from later tiles, with error 0.000119985.
3. AE029's tie rule has no fixed witness, and a ties-away packer passes on 6/8 variants.

None of them involves three or more classes, edit adjacency, saturation outside the credited ranges, or errors bounded by 2e-5. Each has a one-sentence fix, and the fixes for 2 and 3 are tested. The remaining capture and branch bindings are runner observables (X69) and stay host-side hooks until RN1r's gap closes. If round 14 adds exactly these three sentences, I found nothing else outside the declared classes in this pass.

Not verified: no app, guest, adapter, GPU, codec, egui paint output or installed gate ran. The capture points, call sites and table come from reading source at the pins. The table's arithmetic and the conversions were reproduced in the probe, not run in FilmCraft. The tie counts come from CV19's fixtures, not from random draws.

Verdict PR071: reject f04a2ee7bcf28a9f
Verdict AE029: reject cca99cf8328988a5
