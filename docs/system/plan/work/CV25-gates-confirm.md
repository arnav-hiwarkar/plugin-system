# CV25 · Confirmation 2 of 2 for pixel round 15

13 December 2026, 20:18–20:30 UTC (`date -u`). Claude Opus 5.5, high effort. Correctness review of the test specification only. Reviewed plugins-home `37a6cf4`, round 15. Round 14 is `f39e9d7`. The installed hashes match the brief: `xtask joins docs --hash filmcraft PR071` printed `15aa484dcf0c99e2`, and `--hash effectcraft AE029` printed `aeff5667df916de1`.

Read in full: RULES.md, AGENTS.md, both rows (all fields), the sentence diff from round 14, the PX15 report, the PX15 catalogue (798 rows), the X70 decision row in README.md and X70r. MX3 and the EffectCraft and FilmCraft sources below were read in part. Sentence numbers below come from splitting each acceptance field at ". ". The split copies are `~/.cache/cv25-1213/pr071.acc.txt` (154 sentences) and `ae029.acc.txt` (254 sentences).

Catalogue SHA-256 checked: `c3b6d4bd6d99741b73376b0fbf24521092eb52a733c885b3153743b4572b0d0b` (measured, matches both rows).

## Result

- **Both rows: a wrong host passes with probability 1.** In that host, Redo restores the document but keeps the Undo state's cache key. Neither row ever issues Redo, and no declared residual covers it. Fix: add one sentence (below).
- **No correct host fails in my checks.** The reference guest stays within 4.2e-7 of the f64 reference on the four PR071 fixed plates (measured). I found no clause that the pinned host plus the reference guest cannot meet. One timing risk on the EffectCraft disk tiers is marked unverified below.
- Three guest faults outside the catalogue fail cited clauses: an unassociated-red threshold, a missing centre tap, and SIMD remainder lanes (AE029 only). Two faults pass PR071 inside a declared residual or outside the stated fixture, so they are catalogue additions.

## The four axes X70r named

| Axis | PR071 text | AE029 text | Holds? |
|---|---|---|---|
| Pinned host with the reference guest as a positive control | s13 "Require the pinned host with the reference guest to pass"; s14 pinned conversion models before live runs | s78, s79 (same words) | Yes |
| Bit-exact where the reference is exact | s104 byte-for-byte Rgba.px against `over_black_with_alpha_rgba8` of the same operand; s113–s116 expected bits come from the runner's input bits, with bit equality wherever the reference is exact | s194 next f32 operand checked bitwise; s199 EXR decoded bitwise; s205–s208 | Yes |
| Admission per input after crop | s66 "on that very input"; s88 "on each transformed input after cropping … never pooled" | s130, s168, plus s141 seam response "on every grid" | Yes |
| Wall-clock-dependent cache writes | s135 "No credit for unlisted tiers or unforced timing paths" | s229 (same), s235 pins `set_read_us_per_mb(0)` and `set_min_layer_ms(0)` before each disk write decision | Yes in text. See the timing note under Other checks |

[Source · EffectCraft `c365cc90aa69`] `render/src/disk_cache.rs:885` `pays_off` returns true when `read_us == 0`. `render/src/cache.rs:314` writes a layer when elapsed ms ≥ `min_layer_ms`. Both are therefore forced once the two controls are 0.

## Finding 1 · Redo is never issued (both rows, rejects)

**Wrong host.** Redo swaps the document back to the edited state but does not advance the revision that keys the preview frame cache. The cache then serves the Undo state's frame for the redone state.

**Why it is realistic.** [Source · FilmCraft `05825bc05f5a`] `ui-egui/src/frames.rs:61–66` keys `FrameKey` on `revision`. `engine/src/lib.rs:1448–1472` gives Undo and Redo separate code paths, and each must call `bump()` (lib.rs:1546). The pinned host does call it on both paths, so it is correct. A host that forgets it on Redo alone is the mutant. EffectCraft also has Redo, including multi-step forms (`engine/src/cmd/app_more.rs:88–100` `{steps: n}` and `{redo: n}`, and `automation/src/tools.rs:560`). FilmCraft binds Redo to the menu as `edit.redo` (`engine/src/commands.rs:2240`).

**What the rows do.** PR071 s73 and AE029 s153: "Compare after each step, Undo once, compare, set a distinct third value by the same rule and compare." The return pass, isolated edits and covering states all use plain edits. "Redo" appears 0 times in either row (measured with `grep -ci`). Multi-step Undo is never issued either.

**Declared residuals checked.**
- Three-class interactions, edit adjacency, other colour domains and errors that never exceed 2e-5 (PR071 s92, AE029 s172).
- Unlisted tiers and unforced timing (s135, s229).
- Arbitrary content triggers (PR071 s43, AE029 s108).

None of them covers Redo. The fault needs no adjacency: a Redo issued after any compare, render or warm hit is stale.

**Measured** (probe H1, below). The model applies the row's walk to a revision-keyed cache. The walk includes the 7×6 covering-state isolated edits, opacity then edge, the seeded random order with edit, Undo and third value, and the reverse return pass.
- As written, the walk caught the mutant in 0 of 10,000 walks. Eight-draw pass probability: 1.
- With "Undo, compare, Redo, compare, Undo, compare" inserted before the third value, the walk caught it in 10,000 of 10,000.
- The correct host failed in 0 of 20,000 walks.

The rows already admit a draw only when each Undo transition changes the output by more than 2e-5 (s75, s155). A Redo compare therefore always discriminates on an admitted draw.

**Classification.** This is an escape from an enumerated closure. The rows call the seven edits "the closed cache classes" (s70, s150). The operations they apply to those classes are edit, one Undo, third value and return. That operation list is the incomplete enumeration: it leaves out Redo and multi-step Undo. MX3 named this class (N2, `MX3-x67-checklist.md:207`, "Undo, Redo, Undo once per cached class") as a proposed rule, and it was never adopted. X70 (7) would make the mutant a runner historical-fault control. The runner cannot reject it, though, unless the row issues Redo, so a catalogue entry alone cannot close it.

**One-sentence fix (both rows, in [Walk]).** "After the Undo compare, Redo, compare against the edited result, Undo again and compare, then set the third value; once in each walk also Undo two steps in one history command and Redo both, comparing after each."

## Probe

[Measured] `~/.cache/cv25-1213/probe/`: std only, no comments. Run with `TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline -j 3`. It exits 0 with no warnings. `src/main.rs` SHA-256 is `680a4b62131072125f1b6c156764d6ead7cf0557adad581363d95557c2648f35`. Output is in `run.log`.
- The reference is Coverage v1 in f64. Each guest is f32.
- The PR071 fixed plates follow PX15's fixed replay table: row 42, column 76, the border, cluster, isolated, signed and alpha samples, and strengths 0.337, 0.353, 0.383 and 0.353.
- The range ramp follows PR071 s39 and AE029 s104 at all 28 legal strengths, plus 0.25 and 0.50.
- Kill threshold: a maximum absolute difference above 1e-5.

| ID | Wrong implementation (not in the catalogue) | Axis | PR071 | AE029 | Clause or class |
|---|---|---|---|---|---|
| H1 | Redo keeps the Undo state's revision key | History operations | passes, 0/10,000 | passes, same walk | Finding 1 |
| G1 | Skip the alpha update where the receiver's red is negative | Joint channel domain (red < 0, alpha < 1, h > 0) | passes: max 4.1e-7 on fixed plates, 1.0e-6 on the ramp, bit-identical on 2,000 rule-following draws, 0 trigger pixels | killed: 0.0165–0.0210 at opacity 0.60–0.80 | AE029 [Planes] s178 |
| G2 | Threshold on unassociated red (red/alpha) | Alpha domain | killed by the ramp, smallest 0.413 | killed by the ramp, smallest 0.236 | [Range] s38–s41 / s103–s106 with [Planes] s95 / s178 |
| G3 | Leave out the centre tap | Kernel support | killed: 0.451–0.562 on every fixed plate | killed (same kernel) | [Planes] s96 / s182 |
| G4 | SIMD remainder lanes (width mod 4) drop the right-hand taps | Frame or tile extent | passes: max 1.0e-6 on every 128 px, 96 px and transposed plate | killed: smallest 0.0113 over tile sides u = 23–31 | AE029 s6 tiled runs, s185 |

**G1 classification: catalogue, inside a declared residual.** PR071 never presents a receiver with negative red and partial alpha that also receives light.
- s28 makes the negative samples opaque.
- The ramp's negative sites (s39) sit 3 px apart, so h = 0 at each of them.
- The conversion plates bypass the guest.

AE029 catches G1 because EffectCraft multiplies the source by the mask before the guest runs. Source: `render/src/masks.rs:344` calls `Image::mul_mask` (`raster/src/lib.rs:241–246`), so masked negative red arrives at alpha w. PR071 s43 ("Do not infer generality for arbitrary content triggers") and X70r §2.8 declare this residual, so G1 does not reject. A cheap witness would close it. On P0, give the negative-red sample alpha 0.5 (associated red −0.25). The probe kills G1 there at 0.0187. Returned red stays near −0.21, so the s29 admission still holds on the fixed replay.

**G4 classification: catalogue, outside the stated fixture.**
- PR071 runs only 128×96 and the transposed 96×128, untiled (s18, s86). Both widths are multiples of 32, so remainder lanes never run.
- X70 (1) enumerates symmetries, translations and tile grids, not extent. PR071 claims nothing beyond the N2 extent.
- I read the row as not claiming other extents, so G4 does not reject.
- Suggested sentence: "Frame extents other than 128×96 and 96×128 px are uncredited." Alternatively, run one Wasm dispatch with an odd-width input.

## Other checks

- **Signed zero.** [Source] `mul_mask` gives −0 for negative source red outside an EffectCraft mask. The IEEE reference guest then returns +0 (−0 + h with h = +0). That would collide with "unchanged zero-halo lanes" under bit equality (s207). But the s94 admission requires returned red below −2e-5 at the negative-red sample in every walk state. That keeps the sample inside the mask, and the green sample is untouched by R. No correct host fails here. Not a finding.
- **Timing on the EffectCraft disk tiers** [Source, unverified at runtime].
  - `note_read` (disk_cache.rs:892–900) re-averages the read rate on any read of 64 KiB or more. A 128×96 binary16 frame is 98,304 bytes, so one disk read between the runner's pin and a `pays_off` call makes the write depend on time again.
  - Writes can also be dropped when the queue is full (`QUEUE_LIMIT` 64, disk_cache.rs:55) or after two tries (`ui-egui/src/frames.rs:1361`).
  - s235 asks the runner to pin "before each disk write decision, guarding against rate updates". That needs an in-process hook at the call site, the RN1r class.
  - If the runner pins only per request, a correct host could miss a required hit and match the null "a tier never supplies its required hit".
  - I could not run the host, so this is a risk, not a finding. Suggested clarification: a write the runner observes skipped by `pays_off` or by a queue drop voids and reruns the trial rather than failing it.
- **Round 14 to 15 diff.** The PR071 acceptance field lost 39 sentences and gained 148. AE029 lost 76 and gained 180. I checked that the round-14 clauses CV22 and CV23 relied on survive in new wording: the 448 transitions, eight draws, negative-red admission, endpoint samples, faint impulse, CPU composite, the per-side padding substitution and the tie sample. I did not audit every removed sentence for lost meaning.

## X70 stop condition

**Not met.** H1 is a wrong host that passes both rows with eight-draw probability 1, outside every declared residual. It escapes the rows' "closed cache classes" walk because the history-operation enumeration (edit, Undo, third, return) leaves out Redo and multi-step Undo. That is a rejection under X70's stop condition, not a catalogue addition. Adding it to the catalogue as a runner historical-fault control cannot kill it while the row never issues Redo. The fix is one sentence per row.

The other new mutants are G1, G2, G3 and G4.
- G2 and G3 are killed by the fixed witnesses on both rows. G1 and G4 are killed on AE029.
- G1 survives PR071 inside the declared content-trigger residual.
- G4 survives PR071 outside its stated fixture extent.
- Under X70 these four go into the catalogue without a new round. If the lead reads G4 as within PR071's claim, it would also reject PR071, and a one-sentence declaration fixes it.

## Limits

- No host, kit, runner, guest, GPU, codec or cache ran. The H1 cache model is abstract: distinct class values stand for distinct planes, which the s75 and s155 admission guarantees by more than 2e-5.
- G1–G4 run on the PX15 fixed replay, the ramp and a simplified PR071 draw generator. The AE029 model covers only the masked fixed samples and tiling.
- I did not rerun PX15's 798 catalogue tests or its conversion probes.
- Web research: none.
- Summary: 1 rejecting finding on both rows. 4 catalogue additions: 2 killed everywhere, 2 surviving PR071 inside a residual or outside its stated scope. 1 unverified timing risk. The probe is 5 models, std only, about 20 s.

Verdict PR071: reject 15aa484dcf0c99e2
Verdict AE029: reject aeff5667df916de1
