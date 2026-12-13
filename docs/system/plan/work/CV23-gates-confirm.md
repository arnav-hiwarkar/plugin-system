# CV23 · Round 14 confirmation

13 December 2026, 19:35–19:49 UTC. Confirmation 2 of 2, Opus High. I read both rows in full at plugins-home `f39e9d7` and the round-14 diff (`git diff f39e9d7~1 f39e9d7 -- docs/system/plan/joins`). At HEAD `c29b308`, `xtask joins docs --hash` still prints `e82cbcdaed7ab864` for PR071 and `364e9f9bf3450f42` for AE029, so the rows have not changed since round 14. I checked each new sentence against FilmCraft `05825bc05f5a` and EffectCraft `c365cc90aa69`, read-only, with `git --no-lazy-fetch show`. CV22 was not in the tree while I worked.

**Summary.** I reject both rows. Round 14 fixes CV20's and CV21's faults correctly, and every new sentence matches the pins. But three faults remain outside the declared uncredited classes. All three are mirrors or neighbours of faults that earlier rounds fixed one instance at a time.

- **PR071, padding on the other axis.** Round 14 makes every *leading* (left) clear strip fire. Strips on the right, top or bottom still occur only through the drawn Motion. A guest that pads top and bottom wrongly whenever the last two columns are clear passes eight draws with probability 0.558 on the CV21 fixture plates. A guest that does the same whenever the top or bottom two rows are clear passes with probability 0.257. Both are exact on every input round 14 added.
- **AE029, disk-cache trigger.** The pinned disk cache writes a frame only if rendering it took longer than reading it back would (`pays_off`). At the default rate that threshold is 937.5 µs for a 128×96 binary16 frame. The row never forces a disk entry. The pinned stamp-only check serves a stale frame after a same-size, same-mtime rewrite, which is exactly what C5 does, and its own test says so. A host that keeps that check passes C5 and the new reopened-hit clause whenever its renders are fast.
- **AE029, binary16 packer outside the 0.5 binade.** The new tie sample covers ties in [0.5,1) only. A packer that flushes the smallest normal binade [2^-14, 2^-13) to zero passes on 6 of 8 fixture variants (error up to 0.000120044 when triggered). A packer that rounds ties away from zero only at |v| ≥ 1 also passes on 6 of 8 (error 0.000976562).

**X68 stop condition: not met.** Rounds 9 to 14 each found one to five faults, and most were the mirror of the previous fix. Adding one sentence per fault will not reach the stop condition. X68 should require class-closed witnesses and a mutant catalogue instead (see the last section).

## Round-14 sentences checked against the pins

| Sentence | Check | Result |
|---|---|---|
| PR071: presented 8-bit frame = `Image::over_black_with_alpha_rgba8` of the capture as pinned (`image.rs:239–280`, `color/src/lib.rs:256–278`) | `over_black_with_alpha_rgba8` is at `crates/render/src/image.rs:239–246`. It calls `over_black_row` (`:256–271`), which uses `linear_to_srgb_index` = `(v.clamp(0,1)*4095.0+0.5) as i32` (`color/src/lib.rs:276–278`) on the table at `:256–259`. `alpha_u8` is at `image.rs:276–280`. There is no dither. The monitor reaches it in `render_sequence_rgba8` (`render/src/lib.rs:105–113`) via `render_job` (`ui-egui/src/frames.rs:1559–1563`). | Correct. A nit on arithmetic is below |
| PR071: the gloss ⌊clamp(v,0,1)·4095+0.5⌋ and ⌊clamp(a,0,1)·255+0.5⌋ | Measured over all 1,065,353,217 f32 values in [0,1]. Pinned f32 arithmetic and exact real arithmetic give different indices at 2,048 values, and different bytes at 68 of them (first 0.00012210011). Alpha differs at 127 values (first 0.50392157). "As pinned" decides, so the correct host passes. A verifier written from the gloss in f64 would fail it on those exact values, but drawn data is very unlikely to hit them. | Nit: say "in f32, as the pinned code computes it" |
| PR071: Program monitor paused at Full resolution | Reachable. The command is `view.pausedRes.full` (View ▸ Paused Resolution ▸ Full, `ui-egui/src/menus.rs:95`, handled at `panels/monitor_view.rs:141–144`). It is the default (`state.rs:357`). While paused, the render scale is the Paused Resolution (`state.rs:385–387`) and is not capped to the monitor's on-screen size (`panels/monitor.rs:66–70`). Playback Resolution defaults to 1/2 (`state.rs:356`), so the word "paused" matters. | Sound. Naming the command id would make it exact |
| PR071: T=(dx,0) for every dx 1–8 | Admissible on the fixtures. The smallest top or bottom substitution change is 0.224666685 for repeat and 0.004902778 for reflection. It catches CV20's left-strip guest. It does not cover right, top or bottom strips. | **Finding 1** |
| AE029: faint witness at (ku−1,lv−1), then at (ku,lv) | Same geometry as CV20 and CV21 tested. I did not repeat it. | Sound (inherited) |
| AE029: fixed tie sample (0.5+2^-12, 0.5+3·2^-12, 0.5+2^-12) | Below threshold and ≥3 px from other samples, so full-mask delivery presents it unchanged. Round-to-nearest-even gives (0.5, 0.50097656, 0.5). Ties-away gives 0.5004883 in red and blue. It covers ties in [0.5,1) only. | Correct, but narrow: **Finding 3** |
| AE029: pack, then apply the finite step, which "runs after packing and again on disk reads (frames/f16.rs:39–50)" | `from_image` converts and then calls `finite` (`f16.rs:42–51`). Disk reads go through `from_bits` (`f16.rs:53–58`, called from `frames.rs:2041–2049`), which also calls `finite`. The citation leaves out `:53–58`. `finite` changes 2,048 of 65,536 words (NaN and infinity patterns only) and is idempotent (0 words change on a second pass). Credited preview values lie within about [−1.21, 28], far inside the finite range. | Correct. Citation nit: add `f16.rs:53–58` |
| AE029: a reopened hit is linked to its original float capture | Disk entries can also be carried to a new content key by `link_frame` (`frames.rs:1437–1445`), so a hit's capture can come from an earlier revision. Comparing that capture with the *current* reference handles this correctly. The clause holds only if a disk entry exists, and nothing forces one. | **Finding 2** |

## Finding 1 · PR071 · Strip-conditioned padding faults on the axis the lit row does not cover

**Clause:** "the adjustment also runs on P0–P2 at their original strengths with T=(dx,0) px for each integer dx from 1 through 8, so every leading clear-strip width from 1 through 8 px is exercised." Positive dx clears only the left strip. A right strip needs dx < 0. A top or bottom strip needs dy ≠ 0, and the drawn Motion always has dy ≠ 0. But a vertical shift moves the fixed border impulses off the top and bottom rows. So the content at the faulty border is random, which is the same mechanism CV20 found for the left strip.

**Wrong guests (new area: trailing and vertical strips).** These are the mirrors of CV20's guest. Each uses mixed top and bottom padding (reflection above, edge repeat below) and is exact everywhere else.

- **G1:** fires when the last two columns of its input are clear.
- **G2:** fires when the top two rows or the bottom two rows are clear.

The left/right counterpart of G2 (left reflection and right repeat when the top two rows are clear) is **caught** on every drawn T. The full-width lit row always puts excess on the left and right borders. Nothing does the same for the top and bottom borders.

**Measured** (`~/.cache/cv23-1213/probe`, the CV21 fixture plates P0–P2 and Q at strengths s_i and 0.362). The schedule for each draw is the drawn T, the walk's (dx,−dy), and both translation steps (dx+u,dy) and (dx,dy+v), over all 256 legal (dx,dy) with u and v uniform among legal values. I left out the third value of T. That makes the pass rates slightly too high.

| Guest | Error on unshifted and T=(1..8,0) | Drawn T that fire it | Pass per draw | Pass in eight draws |
|---|---:|---:|---:|---:|
| G1 (right strip) | 0 | 112/256 | 0.930 | **0.558** |
| G2 (top/bottom strip) | 0 | — | 0.844 | **0.257** |
| G2 with a full-height lit column added at x=64 | 0 | — | 0.062 | 0.000 |
| Left/right counterpart of G2 | 0 | 224/256 | 0.000 | 0.000 |

All 8 variants give the same figures, because the fixtures share their border layout. Real draws place impulses at random, so the true pass rates will differ (hypothesis). The fault is still draw-dependent, which X67 (9) forbids. The error is in the credited range, with no class interaction and no edit history.

**One-sentence fix (measured).** *Each plate also has one full-height lit column, defined like the lit row with x and y exchanged and kept in frame under every T. The adjustment also runs on P0–P2 at their original strengths with T=(dx,0) and T=(0,dy) for every nonzero integer dx and dy in [−8,8]. A draw is admitted only if, on each of those inputs, every frame side that is not entirely clear changes a compared RGBA32F entry sample by more than 2e-5 under repeat and, separately, under reflection.*

Measured parts of the fix:
- For negative dx, the T=(dx,0) runs are admissible: the smallest change is 0.224666685 for repeat and 0.004902778 for reflection.
- They catch G1 with a smallest error of 0.241333321.
- On the plain fixtures, T=(0,dy) cannot meet the opposite-side admission: the smallest change is 0.
- With the lit column, the smallest change becomes 0.000997424, so the admission is satisfiable.
- The lit column alone lowers G2's eight-draw pass probability to 0.000.

AE029 does not need this, because its effect runs in layer space before the translation.

## Finding 2 · AE029 · The disk-cache clauses depend on a timing threshold

**Clauses:** "the CpuF16 frame actually delivered, memory and disk-cache hits included (disk-cache hits survive close and reopen …)". Round 14 adds: "A reopened hit is linked to its original float capture". C5 says: "Rewrite frame n's EXR in place … same item, path, size and mtime. Replay that sink … again after project close and reopen. Repeat from a separately primed run reopening immediately after rewrite before any render".

**Pinned facts (source):**
- The disk cache is on by default (`engine/src/settings/prefs/sections.rs:201`).
- A preview frame is written only if `dc.pays_off(bytes, took_us)` (`ui-egui/src/frames.rs:2028`; background writes at `:1356`).
- `pays_off` is true when the render took longer than reading the frame back would (`render/src/disk_cache.rs:885–888`). The read rate starts at `DEFAULT_READ_US_PER_MB` = 10,000 µs/MB (`disk_cache.rs:59, 733`) until reads of 64 KB or more are timed.
- A 128×96 binary16 frame is 98,304 bytes, so it is written only if its render took more than 937.5 µs.
- Entries are checked against each source file's size and modification time only (`disk_cache.rs:11–18`, `get_checked` at `:1015–1050`). The pinned test asserts "same size and time: still a hit" after a same-size rewrite with the old mtime restored (`disk_cache.rs:3310–3314`).

**Wrong host (new area: disk-cache tier).** This host's memory path detects the in-place rewrite. Its disk cache keeps the pinned stamp-only check. After close and reopen, with a disk entry for frame n, it serves the pre-rewrite frame: a stale delivery that C5 must catch. Without a disk entry, the reopened request renders cold and is correct. The row neither forces the write nor checks that it happened, so whether the fault fires depends on render time. That is a timing condition, which RULES 17 rules out for tests. The same applies to any other disk-path fault, for example a writer that truncates a frame: `from_bits` pads missing words with zeros (`f16.rs:55`). I did not measure render times. Whether a 128×96 render stays under 937.5 µs on the gate machine is unverified (hypothesis).

**One-sentence fix.** *Before each close, the runner lists the disk cache folder and confirms that an entry exists for every primed preview frame. A run where one is missing is repeated with the disk cache's read rate set to zero, so every frame pays off. After reopen, the first request for each such frame must be served from that entry, compared, and rejected if stale.* The folder listing is a runner-side file-system observation, not a host hook, so this fix does not wait on X69. Proving that a delivery came from disk still uses RN1's `obs.handoff`.

## Finding 3 · AE029 · The binary16 packer is tested in one binade only

**Clause:** the delivered frame must equal the capture "rounded to binary16 to nearest with ties to even and subnormals kept". The rule is correct. The fixed witnesses are the faint impulse's neighbours (about 1.5e-5, subnormal) and the new tie sample (in [0.5,1)). No fixed sample lies in the smallest normal binade, and no fixed tie lies at |v| ≥ 1.

**Measured** (131 preview captures per variant: P0–P2 first pass plus 128 walk states of the stack, CV21 fixtures, with the round-14 tie sample added):

| Wrong packer (new area) | Variants where it equals RNE on every sample | Worst error where it differs | Disposition |
|---|---:|---:|---|
| Flushes subnormals to 0 | 0/8 | 0.000060022 | **Caught.** Every variant presents the faint witness's subnormal neighbours, and exact equality fails |
| Flushes the smallest normal binade [2^-14, 2^-13) to 0 (an off-by-one exponent test) | **6/8** (v0, v1, v3, v4, v5, v7) | 0.000120044 | **Passes** |
| Rounds ties away from zero only at \|v\| ≥ 1 | **6/8** (v1–v6) | 0.000976562 | **Passes** |

The P0 two-placement stack does not present the smallest binade either (0 samples). Both passing packers are host-side, inside the credited range, and outside every uncredited class. The second is CV21's Finding 3 again, one binade higher. Red outputs above 1 always carry a drawn halo, so no fixed red sample above 1 can be a tie after the effect. Only a delivery that skips the effect can present a fixed tie above 1.

**One-sentence fix.** *The preview sink also delivers, with the entry bypassed and full mask, one conversion plate. Each of its opaque samples is ≥3 px from any other non-clear sample. In every binade from 2^-14 to 2^4, and for 3·2^-16 in the subnormal range, it presents an exact binary16 value, a tie with an even lower neighbour, a tie with an odd lower neighbour, and the f32 values one ulp either side of each tie, in each sign within the credited range. The bypassed delivery must equal those values rounded to nearest even.* That is about 19 binades × 7 values per sign, a few hundred samples, so one plate holds it. The probe confirms the smallest-binade part: the exact values 1.5·2^-14 and 3·2^-16 are unchanged by RNE. Binade-flush gives (0, 4.58e-5), and subnormal-flush gives (9.16e-5, 0). The bypassed delivery tests the host packer apart from any guest. The credited range has to state that this plate's values lie within it.

## Probe · wrong implementations tested

Scratch is in `~/.cache/cv23-1213/probe/`. It is a copy of CV21's probe (`~/.cache/cv21-1213/`, not edited) with new functions. It has no dependencies and no comments. Build: `TMPDIR=$PWD/tmp CARGO_TARGET_DIR=$PWD/target cargo build --release --offline -j 3`. Logs: `run.log` (all), `adm.log`, `vs.log`, `ht.log`.

| # | Wrong implementation (area not named in earlier reviews) | Result | Disposition |
|---|---|---|---|
| 1 | PR071 guest: mixed top/bottom padding when the last two columns are clear | Eight-draw pass 0.558 | **Finding 1** |
| 2 | PR071 guest: mixed top/bottom padding when the top or bottom two rows are clear | Eight-draw pass 0.257 | **Finding 1** |
| 3 | PR071 guest: mixed left/right padding when the top two rows are clear | Caught on every drawn T (lit row) | Caught |
| 4 | AE029 host: disk cache validated by size and mtime only (the pinned behaviour) | Fires only when a render takes > 937.5 µs | **Finding 2** (source-verified; timing not measured) |
| 5 | AE029 host: disk cache that stores the words before the finite step | `finite` is idempotent and never fires on credited values | Same output as correct: not a fault |
| 6 | AE029 packer: flushes subnormals | Caught on 8/8 (exact equality at the faint witness) | Caught |
| 7 | AE029 packer: flushes [2^-14, 2^-13) | Passes on 6/8, error 0.000120044 | **Finding 3** |
| 8 | AE029 packer: ties away from zero at \|v\| ≥ 1 | Passes on 6/8, error 0.000976562 | **Finding 3** |
| 9 | PR071 host whose frame cache ignores the resolution | Resolution is fixed at Paused Full, so this cannot be observed | Outside the seven cached classes: uncredited by the row's own rule |
| 10 | PR071 verifier that reads the conversion gloss in exact arithmetic | 68 byte and 127 alpha disagreements over all f32 in [0,1] | Nit: correct hosts are safe under "as pinned" |

## X69 dependence of round-14 clauses

These round-14 clauses need a host-side hook that RN1r found a host could falsify:

- **PR071 byte equation:** binding "that capture" to the presented bytes needs `obs.delivered_plane`. FilmCraft has no float read-back in its control API (CV21).
- **PR071 compositor branch:** needs `obs.compositor_branch`.
- **AE029 reopened hit:** linking it to its original capture needs `obs.handoff`, plus runner storage of captures across processes.
- **First delivery after each restore (both rows):** needs `obs.first_delivery`.

The three findings above do not depend on X69. Finding 2's fix uses a file-system observation that the runner makes itself.

## X68 stop condition

**Not met.** Three faults lie outside the declared uncredited classes, and none of them needs a runner observable to catch. Each has a one-sentence fix. But one-sentence fixes are the problem, as the trend shows:

| Round fixed | Witness added | Next review found |
|---|---|---|
| 12 → 13 | Padding check with a 1 px left strip | CV20: strips 2 px or wider |
| 13 → 14 | Left strips 1–8 px | CV23: right, top and bottom strips |
| 12 → 13 | Faint witness on one side of a corner | CV20/CV21: the other side |
| 13 → 14 | Tie sample in [0.5,1) | CV23: ties above 1, and the smallest normal binade |
| 11 → 13 | Memory and disk hits named | CV23: disk hits never forced |

Each fix adds a point witness, and the next review finds its reflection, its neighbouring binade or its other cache tier. The space of such neighbours is finite: 8 plane symmetries, about 19 binades, and a few cache tiers. But closing it one sentence per round needs many more rounds. So **the stop condition is unreachable in practice by row text added one fault at a time.**

X68 should require these instead:

1. **Symmetry closure.** Every fixed geometric witness (padding strips, seam witnesses, border impulses, lit row) is defined together with its images under the plate's symmetry group (both axes, both signs). For translations, every nonzero step on each axis runs as a fixed input.
2. **Class-complete conversion witnesses.** Every scalar per-sample conversion the row names (f32→binary16, f32→sRGB8, alpha→8-bit, the finite step) is tested on a fixed, bypassed conversion plate. That plate covers each binade, tie parity, subnormal, sign and boundary value in the credited range, not just values that drawn data happens to present.
3. **Forced tiers.** Every cache tier a clause names (memory, disk, reopen) must be made to fire deterministically, and the runner must confirm from outside the host that it fired. Otherwise the clause is declared uncredited.
4. **A mutant catalogue in admission.** The verifier carries every wrong implementation from CV4 to CV23 (about 40 so far) as a mutant. A draw is admitted only if every mutant fails on it. That turns draw-dependence into a deterministic check for every known fault, and each review's probe becomes a lasting regression test. The stop condition then becomes: "a confirmation review's new mutants are all killed by the admitted schedule without changing the row text."

Not verified: no app, guest, adapter, GPU, codec or installed gate ran. Source facts come from reading the pins. Fault rates come from CV21's fixed fixture plates, not random draws. The 937.5 µs threshold is computed, and real render times were not measured. The lit-column plates in Finding 1 are a probe construction (`with_lit_column`, gaps near other samples). I did not check them against every spacing rule.

Verdict PR071: reject e82cbcdaed7ab864
Verdict AE029: reject 364e9f9bf3450f42
