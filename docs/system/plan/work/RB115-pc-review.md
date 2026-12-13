# RB115 · PhotoCraft PC035 round 6

13 December 2026, 21:03–21:16 UTC · P5/PC-R1. The prescribed xtask command printed
`6f9fcc39572a0c63`, matching the candidate and the proposed manifest. I read the
row and recorded findings before opening the writer's report. The modelled seed
and pinned TIFF layout reproduce. A wrong guest can pass above the 0.05 cutoff
on the credited strength axis. The history schedule also leaves a live fork
coverage gap. [Candidate](P11-photocraft-gates/photocraft.tsv#L34) ·
[Manifest](P11-photocraft-gates/gates-photocraft.tsv#L2) ·
[X67–X71](../LEDGER.md#L583) · [Converted row rule](../joins/README.md#L41)

## Decisive counterexample · strength

Keep the input reads, coverage, alpha, history and all host behaviour correct.
In `Raster::plan`, use 0.55 as the repair strength when the supplied strength
is exactly `f32(0.603)`. Use the supplied strength everywhere else. This is a
one-axis coefficient error. It needs no position, history, sink, alpha or
second input condition. At an opaque centre of 0.3001 with four donors at
0.7501 and S full, the pre-mix straight error is **0.023849988**, against
**0.00001** allowed. PC035 draws 0.603 legally. H's fixed quantizer uses 0.602,
T uses 1, and the fixed D/U/L/F cases use 1 or 0.5. None of the 24 generated
strength fields in the eight recorded tuples is 0.603. Case V bypasses the
guest. The same suite results and receipt bytes follow wherever this branch is
absent. [Probe and output](/home/ash/.cache/rb115-1213/run.log)

The probability result does not require estimating admission bias for 0.603.
Define the same fixed mutant separately for each of the **119** supported
strengths left after removing 0.602 from the 120 H settings. Every eight-draw
suite supplies at most **24** different members of that set to the candidate,
even if it exercises all possible branches of each admitted tuple. For any
distribution over such suites, the average pass probability across these
fixed mutants is at least **95/119 = 0.798319**. At least one mutant has that
pass probability or higher. Under independently and identically admitted
draws, the corresponding bound is **(116/119)⁸ = 0.815245** for at least one
mutant. Neither calculation relies on a conjecture about the SplitMix stream
after rejection, an eight-draw frequency estimate or a second axis. The row
declares near-endpoint caps and sub-tolerance errors uncredited. It gives no
strength resolution or residual covering this fault. The 0.602 control
still rejects the named two global quantizers. X70 calls for a fixed witness
per credited strength level or an explicit scope. [Amended X70](X70r-convergence.md#5--paste-ready-changes)

## X71 · pairs, forks and jump spans

| Pair or product | Check and scope |
|---|---|
| Six live binary classes | The 15 pairs are P×s/o/S/K/M, s×o/S/K/M, o×S/K/M, S×K/M and K×M. Reference admission evaluates the 64 subset states and 192 forward edges. The candidate's main walk executes six forward edges and the corresponding reverse-order returns. The other candidate cases add specific starts, edits and restores. The admission graph is evidence of separation for a transition if issued. It supplies no observation of cache behaviour on a transition the candidate never executes. |
| Isolated edge offset × other live settings | Each moving edge S, K or M takes each of the six signed offsets at the six mixed starts. I checked all ten pair projections of the other five bits. Each has 00, 01, 10 and 11. Every offset therefore sees both values of each other bit and all four pairs of any two other bits at those starts. Sharp and soft use the prescribed constant/high other masks and baseline settings. Their crosses with nonbaseline settings are outside the covered product. |
| History command × class | The named commands cover P, s, o, S, K and M at the stated mixed checkpoints, independently per sink. D/U also cover Apply and M with the hidden record preserved in U. Single-step operations and the two-row jumps are explicit. The destructive and snapshot cases have their own checks. Multi-state class combinations use the cyclic next class. Arbitrary other multi-class histories, alternative snapshot scopes, nonlinear history and `history.newDocument` on another target are uncredited. The third level is only credited at the specified fork. |
| T dimensions | All 128 centre × crossing-axis × sign × entry × background combinations are present, with both sinks. Return alpha is fixed at 1. The selection ramp supplies 256 codes in its one prescribed row. There is no code × arbitrary position or active return alpha × T product. |
| V dimensions | Each of the 27 alpha words takes every listed fixed v in each channel, in both orientations and at the named consumers. The random plate samples triples at those same alphas. The fixed plate does not supply arbitrary channel-to-channel combinations. Alpha between the listed levels, arbitrary combinations with H's other alpha words and straight RGB at alpha zero are uncredited. H's computed sub-tolerance changes are uncredited. |
| Geometry and route | The fixed grid, clipped tiles, four frame symmetries and transpose, plus the specified one-axis ±1 px translations and their S steps, define the geometry tested. Mixed, sharp and soft, translation and other settings are paired only where the row schedules them. Other translations, grids, targets and sinks, nonlinear stacks, GPU, E8, timing and general recovery or revocation remain outside the row. |
| Cache or transfer × sink, and TIFF options × payload | The row runs both sinks independently at its cold, warm and reopen checkpoints. G challenges separate stale receipts and changed bytes at actual handoffs. Disk cache is uncredited. With fixed TIFF options and captured straight words, the pinned encoder determines a single byte string. Equality implies every sample, tag and byte for that delivered payload. It proves no claim about unsampled payloads. V also verifies its producer words against the source fixture. |

The row excludes other unsupported level-pairs, unenumerated interactions of
three or more axes and edit adjacency. The first row of the table is the
claimed coverage whose use of reference admission needs correction. There is a
concrete failing pair on the credited path. Use a live stage cache that keeps
a discarded sibling's cached plane only when the edit that creates the new
branch changes one particular class. Keep node, row and rendition handling
correct otherwise. For example, a branch from an undone opacity edit can
read the same-depth discarded opacity plane. The new opacity differs. H's
branch admission ensures the old and new planes differ by more than
`2e-5`, and the actual first delivery and lineage checks reject it when that
class is last. The histories from i+1 or i+2 preserve row identities or restore
snapshot content as prescribed. They do not introduce a conflicting fresh
third-level sibling. The fault uses the fork operation × one class. It does
not depend on which edit came immediately before the fork.

H checks all six fork classes in reference admission and gives the candidate
one per draw. The six last-class probabilities sum to 1 under any common
admitted-draw distribution. For at least one fixed class the eight-draw miss
probability is therefore at least **(5/6)⁸ = 0.232568**. The printed tuples
happen to visit all six classes. The counts in P,s,o,S,K,M order are
**2,1,2,1,1,1**. Those counts do not establish the required pass bound over
independently admitted draws. Issue each already admitted branch against the
candidate to close this pair. [Fork and array probe](/home/ash/.cache/rb115-1213/run.log) ·
[Writer's description of reference admission](P11-photocraft-gates/report.md#x71-history-and-other-pairs)

The specified one- and two-row history tests reject a stale plane after
`history.selectState` and stale content or retained Redo after
`history.deleteState`. `history.selectSnapshot` keeps the document ID and
calls `s.edit`. Normal edit recording calls `bump_revision`, so the pin
advances the same document's revision. A host that keeps the previous
revision and reuses its published plane fails both that revision check and
the first delivery at i+1→snapshot. A stale revision-keyed hit with a fresh
observed revision still fails the plane and lineage checks. Clear and Undo
Clear preserve the current pixels and check the row list separately. Undo
Clear advances the native revision for panels. [PhotoCraft pin `6f2c920b2f23`,
state selection](/home/ash/Projects/artCraft/work/plugin-system/plugins-photocraft/crates/engine-core/src/cmd/history_select_cmds.rs:22) ·
[Deletion and snapshot](/home/ash/Projects/artCraft/work/plugin-system/plugins-photocraft/crates/engine-core/src/cmd/history_cmds.rs:60) ·
[Edit revision](/home/ash/Projects/artCraft/work/plugin-system/plugins-photocraft/crates/engine-core/src/session/execute.rs:370) ·
[Undo Clear](/home/ash/Projects/artCraft/work/plugin-system/plugins-photocraft/crates/engine-core/src/session/history.rs:22)

There is a separate jump-span escape. A live cache invalidates correctly for
one- and two-row linear jumps but delivers the pre-command plane on a
one-command jump spanning three or more rows. It passes every prescribed
span, with probability **1**. From i, apply s₁, s₀, s₁ in three separate
edits with coalescing off, then call `history.selectState` to i. These are
two already credited levels of one live class. The correct plane changes.
The same setup tests deletion of i+1 from i+3. The probe's straight
difference on a contrast of 0.45 and strengths 0.602/0.698 was
**0.043200005**. The native loop accepts a valid target throughout the list.
The row should bind a credited span range or explicitly withdraw the longer
linear spans. This fault is independent of the ordering of prior edits and
of any live-class combination. [Native jump loop](/home/ash/Projects/artCraft/work/plugin-system/plugins-photocraft/crates/engine-core/src/cmd/history_select_cmds.rs:40) ·
[Probe](/home/ash/.cache/rb115-1213/run.log)

## Requested conversion, clamp and file checks

| Wrong implementation | Pass or fail and deciding clause |
|---|---|
| Conversion wrong only between the 27 alpha words | **Pass in V, declared residual.** V enumerates its 27 positive words and offers no uniformity invariant between them. H can catch a sizeable error on an actual drawn word. A small computed error there is explicitly uncredited. A literal table returning one conversion per top-eight raw alpha-bit bucket does fail V. The 27 words fall in only three such buckets, and I found 169 same-bucket alpha pairs with distinct expected output for a fixed v. A table exact at all 27 words and wrong in the gaps has the stated residual. |
| Flush only subnormal straight RGB | **Fail** for an unconditional flush at V import, composition, writer or reimport. The input contains signed subnormal words. The pinned conversion leaves 84 nonzero subnormal results across the 27×800 fixed values per channel. Use V's exact input and result bits. The pinned computed result for input −0 may be +0. A copy that changes a supplied signed zero is a distinct error. |
| Floor or ceiling only at written alpha below about 1/3 | **Fail** at V's 0.1 endpoint. The straight error for −0.25 or 1.25 is 0.25 and the associated error is about 0.025. The tested site can be the compositor or either copy direction. The specific `alpha=3e40c0c2`, `v=1+2⁻¹⁵` clipping fault also fails exact words and the separate straight test. Its associated difference alone is below tolerance. |
| Clamp only the alpha-premultiplied return, without a separate alpha guard | **Fail.** T's centre has a=1. In each direction and entry, the guard sees an outward value exceeding [0,1] by **1.52587890625e−5**. The black and white fixtures defeat inclusive guards. Near-black and near-white defeat strict guards. |
| Omit or clamp the contribution only at one crossing axis | **Fail** at the corresponding T witness. Each centre has its own horizontal and vertical crossing case, and each is run separately for both signs. Removing just the donor changes the result by 2⁻¹⁶ or 2⁻¹⁵. A floor/ceiling on that axis changes the outward result by 2⁻¹⁶. |
| Apply a ceiling to associated RGB only at an active repair with 0<a<1 | **Pass, outside the T alpha product.** V has no guest. T's guest is opaque and the fixed defect colours stay in [0,1]. In H, S is zero in the conversion rectangle and its shifted halo. At an ordinary partly transparent centre, a≤0.875 and at most two donor taps can exceed 1. Even at s=0.898 this gives an associated upper bound of 0.97321875. At a=0.875, V=1, four donors at 1.25, and full-strength/full-coverage repair, the ceiling would erase 0.09375 associated. That requires an active guest return alpha × excursion combination the fixture never claims. |
| Save the same pixels in a different valid layout | **Fail** the explicit canonical-file contract. This is a false fail if judging semantic TIFF equivalence alone. PC035 requests the pinned physical encoding and its null rejects a change to a single byte, so it is a valid failure of this gate. The pinned route supports the required layout. |
| Return old pixels at the prescribed history jumps, deletions or snapshot restore | **Fail** as described above. Compare actual native state, cursor and row IDs and the first consumed image. The distinct longer-span and class-specific fork versions escape with the schedules and rates above. |

A value-only TIFF fault also illustrates why the hash equality does not
factor over the entire value domain. At the F32 writer copy, turn
`be700000` (−0.234375) into zero, regardless of alpha. None of the fixed V
inputs delivers that word after composition, and none of the 16 random
replays supplies it. H's opaque cross centres either stay near −0.25 or
remain at or above −0.222296 after repair. The cross arms stay above
−0.208444. Other active centres start nonnegative, so even an average of
−0.25 gives at least −0.2245 at the largest strength. The bypass and
protected rectangle use a fixed list with no such word. The V model found 30
input preimages summed over all 27 alphas, at most two per alpha. At the
row's uniform-word sampling rate, a union bound gives at least **0.999727792**
probability of an eight-draw miss. This bound uses the specified uniform
sample model and is separate from the distribution-free strength result.
The exact file comparison rejects the fault as soon as the word is
exercised. The row could explicitly limit value credit to the fixed list at
the enumerated alpha words plus sampled controls. A residual for missing
alpha/value *pairs* alone does not cover this value-only fault across all alphas.
[Conversion probe](/home/ash/.cache/rb115-1213/src/main.rs:417) ·
[Round 6 conversion scope](P11-photocraft-gates/report.md#x71-alpha--value-and-pinned-conversion)

### Pinned file path and measured layout

At PhotoCraft `6f2c920b2f23`, `file.saveACopy` skips preflattening when
`layers` is omitted. Its export calls `export_with_renderer` with no custom
renderer. For flat TIFF the enabled M excludes the native `single_layer`
copy. `FlatSource::bands` calls the CPU `render_bands` path and writes
finite F32 words directly. At least one translucent pixel keeps RGBA.
`tiffTransparency=true` plus the absence of channels and scale leaves the
flat payload alone. At craft-libs `fe49a1892664`, `write_image` selects
`RGBA32Float` and `write_one` sets the inch unit and the two rationals
before ExtraSamples, ICC and `write_data`. The sole ExtraSamples 2 becomes
transparency, so the ordinary import takes the banded path. It stores
matching RGBA32F bytes directly and does not unpremultiply. The writer report
also traces the extra-channel whole-image path. That path is unnecessary
for this fixture. [Save command](/home/ash/Projects/artCraft/work/plugin-system/plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:328) ·
[Flat CPU export](/home/ash/Projects/artCraft/work/plugin-system/plugins-photocraft/crates/io/src/flat.rs:1774) ·
[Native TIFF import](/home/ash/Projects/artCraft/work/plugin-system/plugins-photocraft/crates/io/src/flat.rs:666) ·
[Codec call order](/home/ash/Projects/artCraft/work/plugin-system/plugins-craft-libs/crates/image-codecs/src/codecs/tiff/encode.rs:294)

The cached tiff 0.11.3 encoder reproduced **1,116,054 bytes**, IFD offset
**1,115,856**, **237 rows per strip**, offsets **688 / 1,001,776** and
counts **1,001,088 / 114,048 bytes**. I made four independently decodable
alternatives. One strip, moved IFD, zeroed unused rationals and swapped
out-of-line arrays each decoded to all **278,784** identical finite words.
All four failed full-file equality. All **16** V sequences matched the
report's aggregate hashes, each covering four TIFFs. The ICC file also
matched the row's SHA-256. This reproduces the source-traced encoder call
order with the public TIFF crate. Actual Save a Copy and PhotoCraft reimport
remain runtime checks. [Layout probe output](/home/ash/.cache/rb115-1213/layout.log) ·
[Hash check](/home/ash/.cache/rb115-1213/hash-check.log)

## Prior findings, product and outstanding evidence

- **RB85.** The specific low-alpha conversion threshold, inclusive and strict
  in-range return clamps, and the byte-level TIFF gaps are closed in the new
  cases. Catalogue-based admission is removed. The eight attempt numbers
  2, 3, 8, 21, 16, 2, 7 and 5, all three tuples per seed, and all eight H
  hashes regenerated. The earlier attempts failed the checked reference
  predicates without a catalogue test. Fixed strength quantization errors
  were about **0.000900**, with separate half-input and half-return errors of
  **0.000080585** and **0.000199199**. The new strength finding is independent
  of those controls. [RB85](RB85-pc-review.md) · [RB86](RB86-pc-review.md)
- **RB29/RB30 through RB76.** The opaque endpoint, changed-sample and approach
  crosses still decide the old caps. At a gap of **3.8e−5** inside an endpoint,
  the straight error is at least **1.0595e−5** when the return moves away and
  **2.2612e−5** when it approaches. Comparing final associated endpoints to
  **−0.225490198 / 1.127450988** with M=230/255 keeps the correct reference.
  Resolution and its unit, RowsPerStrip, the corrected strip tables and
  absent XMP still bind. The independent reference kept all **192** mixed
  edges and **12** branch comparisons on each of eight tuples. The minimum
  crossed-column margin for the checked isolated and translated moves on
  the identity orientation was **0.005025934** associated. The mixed and
  geometric rules, typed refusals, per-sink first delivery, equal-mean P
  replacement and checks on U's hidden placement are retained. [RB29](RB29-pc-review.md) ·
  [RB30](RB30-pc-review.md) · [RB39](RB39-pc-review.md) · [RB40](RB40-pc-review.md) ·
  [RB60](RB60-pc-review.md) · [RB61](RB61-pc-review.md) ·
  [RB75](RB75-pc-review.md) · [RB76](RB76-pc-review.md)
- **Product and seams.** A four-neighbour scratch repair uses the supplied
  source and pointwise `Coverage::Selection`. `Raster::plan` selects the
  registered `Raster::kernels` tile function through `g.kernel` with the
  one-pixel read reach. Permission family **none** fits because the host
  supplies operands and owns document edits and publication. PC-03
  `target_of` distinguishes Pixels from Mask for D and F. PC-04
  `edit_with` owns the atomic history boundary for D, U and F. PC-08
  `replace_contents_bytes` makes the equal-mean replacement on the same
  live placement. PC-19 `smart_mix::mix` provides one checked native opacity
  mix for L. The pin's existing smart-filter function still uses
  `blend_surfaces` at fractional opacity. PC-19 is an adapter requirement.
  Bypass leaves both defects black. [Workflow](../../needs/checks/photocraft-workflows.md#L95) ·
  [SDK](../../sdk.md#L814) · [Compute](../../compute.md#L865) ·
  [Seams](../joins/seams.tsv#L516) ·
  [Pinned opacity dispatch](/home/ash/Projects/artCraft/work/plugin-system/plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:213)
- **Runner evidence.** Dirty strips and stale planes need
  `obs.first_delivery@1`, `obs.delivered_plane@1` and `obs.handoff@1` on
  both sinks. Distinguish a logged hit from the generation actually read
  with `obs.route_trace@1`. Prove the compositor branch with
  `obs.compositor_branch@1`, the reachable native history and failed
  publication with `obs.native_state@1`, and the closed TIFF and reader
  fields with `obs.file_fields@1`. The clauses already require this evidence.
  The probes are numerical or codec-level. Live PhotoCraft, Wasm, native
  history, reflected deliveries, cache consumption, saved rendition reopen,
  and publication were unverified. [X69 runner](../LEDGER.md#L585) ·
  [RN1](RN1-runner-observables.md) · [RN1r](RN1r-review.md)

Reproduction from `/home/ash/.cache/rb115-1213`. The first probe uses only
the Rust standard library. The second uses the cached TIFF crate.

```sh
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --release --offline -j 3
cd layout
TMPDIR="$(realpath ../tmp)" CARGO_TARGET_DIR="$(realpath ../target)" cargo run --release --offline -j 3
cd ..
sha256sum --check expected-h.sha256 expected-v.sha256
```

The probe SHA-256 values are
`cecd637c337087e029e5d621d29b590dea83d01c52ec9d70679f191f3f98943e`
and `cc05fbee7ef72146fbcfd2551cc4ce9931361622151743bcd90bafcb46092895`.
Summary. Eight H hash matches, 16 V hash matches, 128 numerical T cases, and
four same-pixel TIFF layouts refused. The fixed RB85 discriminators close
and the earlier numerical closures checked here hold. The strength and
class-specific history coverage counterexamples prevent conversion credit.
[Reference probe](/home/ash/.cache/rb115-1213/src/main.rs) ·
[Layout probe](/home/ash/.cache/rb115-1213/layout/src/main.rs)

Verdict PC035: reject 6f9fcc39572a0c63
