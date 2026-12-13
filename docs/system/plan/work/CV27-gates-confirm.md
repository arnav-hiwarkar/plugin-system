# CV27 · Confirmation 2 of 2 · pixel round 16

Reviewer: CV27 (Claude Opus 5.5, high). Work ran from 20:49 to 21:02 UTC on 13 December 2026, from `date -u`.

Rows under review, read in full at the working tree on top of plugins-home `37a6cf4`:

- PR071 in `docs/system/plan/joins/filmcraft.tsv`, hash `872123ef68256186`.
- AE029 in `docs/system/plan/joins/effectcraft.tsv`, hash `1ec24ce3855d8b69`.

I printed both hashes with `tools/xtask/target/debug/xtask joins docs --hash`. `git diff 37a6cf4` shows the round-16 edits. I read [PX16 report.md](PX16-pixel-round16/report.md) and its catalogue. The catalogue SHA-256 is `77adb02162c285f30ba62d356b247bcd58c3a5b572d11343c3ec8310389d8b4f`, which matches the hash bound in both rows. The brief's `c3b6d4bd…` is the PX15 hash, which round 16 replaced.

## Result in one paragraph

PR071 has no escape outside its declared residuals. Its history faults need two Undo or Redo commands in a row. The row declares that kind of multi-step history uncredited.

AE029 has one clear escape. A host that keys history pictures on (parent state, edit label) passes AE029 with eight-draw probability 1. It serves the wrong picture when goto moves between two siblings of the same class. The row's sibling list has only the 42 ordered pairs of distinct classes. Yet the walk's own third-value step makes exactly such a same-class sibling. The goto commands the row credits can reach it.

Four more AE029 hosts pass with probability 1 because no history command starts below the top of the working line. These include the brief's stale multi-step Undo host in a form PX16 does not catalogue. Whether they escape turns on the undefined phrase "other depths".

## The four axes X70r predicted

| Axis | PR071 | AE029 |
|---|---|---|
| Pinned host with reference guest as positive control | Present ("Require the pinned host with the reference guest to pass"). I checked every pinned conversion it names against source. All match (see below). | Present. I spot-checked the output transform. It matches. |
| Bit-exact comparison where exact | Present ("Where the independent reference is exact use bit equality throughout…"). | Present, same sentence, plus the binary16 packer and EXR floor rules. |
| Per-input admission after crop | Present ("Require each discriminator on each transformed input after cropping at the compared stage, never pooled"). | Present, same sentence, with local tile tests re-anchored per pose. |
| Wall-clock-dependent cache writes | Every listed FilmCraft tier is free of wall-clock writes in source. Sequence RAM is `FrameCache::new(256 << 20)` keyed by (index, level) (`media/src/sequence.rs:142,202,223–230`). Frame memory evicts by a byte budget and a use counter (`ui-egui/src/frames.rs:521–561`). `render_cost` drives playback planning only (`frames.rs:695`), and the row's preview is paused. "No credit for … unforced timing paths" covers the rest. | Present. The rate is pinned at each write decision, a skip or drop voids the trial, and the trial reruns on the same draw. Observed failures are never erased. |

The pinned conversions I checked for PR071 at `plugins-filmcraft@05825bc05f5a` [source]:

- `export/src/pipeline.rs:591–607`, `srgb_floats`. With straight=false it multiplies by 1.0. Then `v > 0.0 ? linear_to_srgb(v.min(1.0)) : 0.0` per lane. This matches the row's "+0 for v≤0, else x=min(v,1)…".
- `color/src/lib.rs:201–203`, `linear_to_srgb`. It is `v*12.92` at or below `0.003_130_8`, else `1.055*v.powf(1.0/2.4)-0.055`, in f32. My probe found that `1.0f32/2.4f32` and `(1.0f64/2.4) as f32` both have bits `3ed55555`. So the row's "1.0/2.4" has a single meaning.
- `color/src/lib.rs:256–278`. The table index is `(v.clamp(0,1)*4095+0.5) as i32 as u16`.
- `render/src/image.rs:270–280`, `alpha_u8`. It truncates, then adds one when the fraction is at least 0.5. Both match the row.
- `render/src/mask.rs:170–177`, `mix`. It computes `o + (p − o)*c` per channel, which is the row's B+(R−B)c.

For AE029, `render/src/color.rs:285–299` and `color/src/space.rs:105–129,222–226` at `plugins-effectcraft@c365cc90aa69` keep the pixel when a≤0. Otherwise they divide by a, apply Rec.709 `Gamma24`, which is `|v|.powf(1/2.4)` with the sign restored, and multiply by a again. This matches the row [source].

## Round-16 history check (X71)

The pinned EffectCraft `edit.history {steps:n}` and `{redo:n}` loop single `undo()`/`redo()` (`engine/src/cmd/app_more.rs:87–107`). `edit.history.goto` with `steps` loops the same way. With an id or index it calls `goto_history`, which rebuilds the working line and keeps the old line as a branch (`cmd/edit.rs:1081–1104`, `history.rs:279–368`) [source].

**Probe.** I wrote a dependency-free Rust probe at `~/.cache/cv27-1213/probe/`. Its `src/main.rs` has SHA-256 `23e64ef6135f97d009169def828bb72abd2c8c6289411f1b941cf213e8577758`, `Cargo.toml` has `8810d0fb…7781b` and `run.log` has `09c78845…91`. Rust 1.99.1, `--offline -j 3 --release`, with TMPDIR and target inside the scratch directory. It exited 0.

The probe models the pinned history as a tree with a working line and a cursor, and it ports `goto_history`'s line rebuild. It runs every command the two rows issue:

- the walk with Undo, Redo, Undo and the third value;
- the separate third value right after Undo;
- the return pass;
- all 42 ordered pairs with Undo, Redo, Undo;
- on AE029 only: the pair jumps back and forward two, the 84 directed sibling switches by id and by index, and the seven cyclic rotations with Undo k and Redo k for k=2..7 and the k=1 singles, each through all four jump paths.

It does this for all 5,040 walk orders. A picture is identified by its document state. Admission guarantees that distinct states differ by more than 2e-5 on every subset pair, at third versus discarded, and between distinct-class siblings, so this abstraction is sound for those states. Hosts run once with caches fresh per replay and once with caches shared across replays. The results agree.

| Host (wrong unless stated) | Catalogued? | PR071 orders failed | AE029 orders failed | Eight-draw pass | Killed by (not in rows) |
|---|---|---:|---:|---:|---|
| Correct | — | 0/5040 | 0/5040 | 1 | — |
| M0: counted Undo k≥2 keeps the pre-jump picture, Redo always fresh (the brief's host) | AE029-jump-back | not issued (multi-step uncredited) | 5040/5040 | 0 on AE029 | — |
| M0b: counted Undo k≥2 serves a snapshot cached by history depth, Redo fresh | no | 0 | 0/5040 | 1 | Branch switch at depth 3, then Undo 2 (E4) |
| W1: Undo pushes one picture per command, Redo pops one per command and serves it | no | 0 | 0/5040 | 1 | Undo k, then Redo j<k (E1) |
| W2: Undo of any k serves the picture k below the *line top*, not the cursor | no | 0/5040 | 0/5040 | 1 | Two Undos in a row (E2) |
| W3: goto serves the picture cached under (parent state, edit label) | no | n/a (no goto) | 0/5040 | 1 | goto the discarded top after the third value (E3b, 5040/5040), or any same-class sibling (E3) |
| W4: any Redo serves the picture of the line top | no | 0/5040 | 0/5040 | 1 | Undo, Undo, Redo (E2) |

Why they survive: on both rows every Undo and every counted jump starts at the top of the working line. Every Redo ends at the top. Every goto by id or index targets a state on the current line or a sibling of a *different* class. M0, the brief's host, is killed on AE029 at the first pair jump (`pair-jump-01-history`). The deeper form M0b is never reached, because no counted Undo follows a branch switch.

## Findings and classification

| ID | Row | Wrong implementation | Pass probability | Classification under amended X70 |
|---|---|---|---:|---|
| F1 | AE029 | W3: history picture key (parent, label) collides between same-class siblings | 1 | **Escape.** The sibling enumeration ("each ordered pair … edit the first class alone, Undo, edit the second alone, then goto") covers 42 ordered pairs of distinct classes and leaves out the 7 same-class pairs. The row itself creates a same-class sibling: the third value after Undo is kept as a branch (`tests/history.rs:40–80` per PX16). The row checks "between third and discarded results" for more than 2e-5 but never goes back to the discarded state. goto by id and by index is a credited command. The null "a history action delivers a stale picture" claims this case. No residual sentence names it, and it is a single-step fault at a tested depth, so neither "other depths" nor "three or more axes" applies. |
| F2 | AE029 | W1: partial Redo after a counted Undo serves the top picture | 1 | **Escape, unless "other depths" means history start depth.** X71 enumerates the commands and k. It does not enumerate where a command starts. The row never issues a Redo shorter than the Redo stack, which `{redo:n}` with n < redo.len() allows in one command (`app_more.rs:97–103`). |
| F3 | AE029 | W2: Undo measured from the line top, not the cursor | 1 | Same as F2. No Undo of any size starts below the top. |
| F4 | AE029 | M0b: counted Undo after a branch switch serves a stale depth snapshot | 1 | Same as F2. This is the brief's stale multi-step Undo host in the form that survives. |
| F5 | AE029 | W4: Redo serves the line top | 1 | Same as F2. |
| F6 | PR071 | W2 and W4 through two single-step Undos in a row | 1 | **Declared residual.** "Multi-step history including History panel jumps is uncredited for all seven classes." Two single Undos make a multi-step traversal. Catalogue addition only. The sentence should name consecutive single-step commands explicitly, because "single-step" can be read as covering them. |

**Smallest fix for AE029** (one sentence, for the writer): "After the third value, goto the discarded top and back by id and by refreshed index. For each class make a same-class sibling from baseline (edited, Undo, third value) and switch both ways. From the top of each rotation also issue Undo 1 then a counted Undo k, and Undo k then Redo j and Redo k−j for every 1≤j<k. After a depth-3 branch switch issue a counted Undo 2 and Redo 2. Compare the first delivery each time." In the probe this kills W1–W4 and M0b on 5040/5040 orders, and the correct host still passes. Pictures for these extra states need their own admission margins. Same-class siblings from baseline are not yet admitted by more than 2e-5. Only the top pair is admitted.

## Other notes (non-rejecting)

- **Positive control versus the stamp mutants.** The pinned FilmCraft watcher compares only size and mtime (`engine/src/media_watch.rs:79–82`). The image-sequence RAM cache is keyed by (index, level) (`media/src/sequence.rs:223–230`). After the row's same-stamp in-place rewrite, the unmodified pinned host would deliver the stale frame. That is exactly the catalogued `PR071-stamp-sequence-ram-*` host mutant. CV23 found the same for EffectCraft's disk cache. Read literally, "require the pinned host with the reference guest to pass" and "reject each host mutant" then contradict each other once execution is live. Both rows say "Before live execution use pinned conversion models only", so this does not bite on paper. Before any live run, both rows should say that the positive control is the pinned host plus the integration's stale-input check [source, not run].
- PR071's SIMD tail control at x=124 on a 127 px input sits in the remainder lanes for vector widths 4, 8 and 16 (127 mod 4 = 3, mod 8 = 7, mod 16 = 15) [arithmetic].

## X70 stop condition

**Met for PR071. Not met for AE029.**

- PR071: F6 is the only new mutant, and it lies inside a declared residual. It goes into the catalogue without a new round.
- AE029: F1 escapes an enumerated closure. The enumeration that is incomplete is the X71 sibling list: ordered pairs of *distinct* classes, which leaves out the same-class branch that the walk's own third-value step creates. Its eight-draw pass probability is 1, well above 0.05. By the stop condition that is a rejection, not a catalogue addition. The catalogue cannot hold it as a runner control while the row never issues the goto that triggers it.
- F2–F5 escape the start-state dimension of X71's command enumeration, unless the lead reads "other depths" in the residual sentence as history start depth. In that case they are catalogue additions. F1 alone decides AE029 either way.

## Limits

- No host, kit, runner, guest, GPU, codec, cache or installed build ran. The history model is abstract. Distinct document states stand for distinct pictures, which admission guarantees only for the states the rows admit.
- I did not rerun PX16's 823 catalogue checks, its converter sweeps or its draws. I did not recompute any figure in PX16's report.
- I checked the PR071 conversion source in full and the AE029 output transform only in part. I did not check the binary16 packer, the EXR writer or the disk-cache paths.
- The probe ran 2 rows × 7 hosts × 2 cache modes × 5,040 orders on the row schedules and on the extended schedules, plus 5,040 walk-top sibling replays for each of two hosts. Total runtime was about 3 minutes.
- Web research: none.

Summary: 6 new wrong hosts, none in the PX16 catalogue. F1 rejects AE029. F2–F5 reject AE029 or are catalogue additions, depending on how "other depths" is read. F6 is a PR071 catalogue addition inside a declared residual. The brief's stale multi-step Undo host, M0, is killed by AE029 on every order. No correct host failed in the model.

Verdict PR071: accept 872123ef68256186
Verdict AE029: reject 1ec24ce3855d8b69
