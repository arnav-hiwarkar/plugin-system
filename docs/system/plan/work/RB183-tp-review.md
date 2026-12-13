# RB183 · Text pair round 12 correctness review

13 December 2026, 22:35–22:45 UTC. I read the two candidate rows before their committed
reports at plugins-home `97578ee`. The study-folder `xtask joins docs --hash` outputs
are `4de8f1e1170a8860` for WC002 and `f7fa60592868bdfb` for DC063.
[WC002 row](P07-wordcraft-gates/wordcraft.tsv#L2) · [DC063 row](P08-designcraft-gates/designcraft.tsv#L45) ·
[WC002 report](P07-wordcraft-gates/report.md#round-12--2026-12-13-utc) · [DC063 report](P08-designcraft-gates/report.md#round-12--2026-12-13-utc)

**Reject both rows.** A checker that folds fullwidth Latin letters and decimal digits to
ASCII only when comparing eligible words passes both rows. DC063 also permits a stale
Review navigator whose lookup searches only as far as the frame that originally held the
finding. Each escape passes with probability 1 over eight admitted draws. The relevant
stimuli are fixed or absent from the draw support. The original four round-11 faults fail
their new witnesses on paper, subject to the named native observations.

## Both rows · Single-scalar width folding passes

**Passing checker.** Keep O's whitespace, original word eligibility, original byte spans
and all output fields. Inside word equality, map only U+FF21–U+FF3A, U+FF41–U+FF5A and
U+FF10–U+FF19 to their ASCII equivalents and then fold ASCII case. This is a one-to-one
width normalization. It leaves the three new C1 negatives, accented words, Hangul,
Greek sigma and non-ASCII digits outside the fullwidth block unchanged. It preserves the
number of scalars and can preserve an original UTF-8 byte-length preflight.

**Falsifier, measured.** In the nine-byte `Ａa aＡ` (U+FF21 at both ends), the two
eligible tokens are each four bytes. O gives `[]`. The width-folding checker gives
`[(0,4,9)]` and would offer deletion `[4,9)`. The digit control `２2 2２` gives
the same discrepancy. C1 declares multi-scalar and Turkic folds uncredited. This is
outside both exclusions. E1's other-property exclusion limits its representative
claim about token classification. It cannot discharge C1's claim about equality.

**Why the rows pass.** The literal fixed text and H draws contain no contrasting
fullwidth spellings. The probe found zero differences on 3,336,192 C2 single-scalar
shapes and 24 two-chain shapes, 514,188 E1 class-pair shapes and 55,800 extender
shapes, and both forms of all 1,112,064 E1 membership shapes. Those membership shapes
repeat identical bytes. E2 has 171,810 prefixes and 6,552 eligible-word pieces. The
prefixes are separated from the repeated text, and the eligible-word pieces repeat
the same word. The mutant also agrees on all 6,444 E3 post-edit whole paragraphs.
An admitted E3 refresh of the seven evidence bytes checks the unchanged ASCII repeat
with a changed flag. Other cases, Review, history, saved artifacts and the null
receive identical checker output.

**Minimal fix.** Add a separate whole plain `Ａa aＡ` piece to C1, both flags true.
Require exact nine-byte dispatch, `[]` on both entries, no mark and no proposed
fix on every credited route. Add the digit twin if digits share the claim. To claim
coverage of every eligible single-scalar compatibility-to-ASCII path, enumerate the
literal source/mapped-character swaps in C1 or name the remaining paths uncredited.
Use the original byte range and a pinned full-visibility fixture. The route is
`TextChecker::check`, with `document.read` for dispatch and
`document.propose` for the potential `text::ReplaceRange`. The effect of an idle
guest is zero findings and no edit. The positive C1 controls distinguish that null.
[SDK example](../../sdk-examples.md#L447) · [WordCraft occurrence seam](../joins/seams.tsv#L2) ·
[DesignCraft story seam](../joins/seams.tsv#L26) · [Text projection](../../document-api.md#L1612)

### Which Unicode paths the three added C1 pieces decide

**Measured over all 1,112,064 scalars.** For default case mappings, the transitive
set of non-ASCII starts reaching one ASCII letter through any chain of single-scalar
simple/full lower, upper, title, or default-fold edges is four. The table identifies
the deciding swapped-token fixture.

| Non-ASCII start | Path to one ASCII letter | Round 12 witness |
| --- | --- | --- |
| U+0131 `ı` | Simple/full uppercase and titlecase to `I` | `ıi iı` fails a checker using that path |
| U+017F `ſ` | Simple/full uppercase and titlecase to `S`, default simple/full fold to `s` | `ſs sſ` fails both paths |
| U+212A `K` | Simple/full lowercase and default simple/full fold to `k` | `Kk kK` fails both paths |
| U+0130 `İ` | Simple lowercase to `i`. Turkic fold independently has that image. Default full lowercase and fold emit `i` plus U+0307 | None of the three. `İi iİ` detects simple-lower-to-ASCII or Turkic `İ` collapse |

The writer's claim about *full* upper and lower is correct. Titlecase adds no
singleton source. Turkic folding is an explicit exclusion. U+0130's default simple
lowercase path is a separate operation with the same observable image. State the
exclusion in terms of the spellings allowed to collide, or add the dotted-I
witness to cover that path. U+212B ANGSTROM SIGN reaches `å` under default
folding. It reaches `Å` by canonical decomposition and ASCII only with a further
operation such as stripping the ring. A canonical-normalization-only comparator can
be challenged with `ÅÅ ÅÅ`. O gives `[]`, while a fold that merges those signs
gives `[(0,5,11)]`. The three swapped C1 pieces have no Angstrom contrast.

The UCD's `NFKC_CF` map has 1,035 non-ASCII scalars with one ASCII
alphanumeric image, of which 1,007 pass O's original alphanumeric test. C1's
long-s and Kelvin pieces witness two of those sources. The remaining 1,005
include width forms, superscripts and mathematical letters. Their list is in
`compatibility-singletons.tsv`. A broad NFKC casefold checker already fails
C1. A width-only comparator shows why that fact is insufficient. These
counts use the versioned UCD property, rather than treating accent removal
or arbitrary transliteration as Unicode case algorithms. Full public files
read 13 December 2026 UTC. [SpecialCasing 17.0.0](https://www.unicode.org/Public/17.0.0/ucd/SpecialCasing.txt) ·
[CaseFolding 17.0.0](https://www.unicode.org/Public/17.0.0/ucd/CaseFolding.txt) ·
[DerivedNormalizationProps 17.0.0](https://www.unicode.org/Public/17.0.0/ucd/DerivedNormalizationProps.txt)

**Hard counterexample.** Default Unicode full case comparison fails fixed
C1 on `ſs sſ`, `Kk kK` and `Été été`. It independently fails H on `aς aσ`
for every draw. In `ß ss`, a comparator that checks original eligibility first
gives `[]` since `ß` has one scalar. Folding before counting can produce
`[(0,2,5)]`, which is also wrong on the original word length. Neither row
runs that piece. `aß ass` keeps both original words eligible. An otherwise
ASCII-only comparator that expands `ß` only at equality gives `[(0,3,7)]`
there. That isolated expansion is expressly uncredited. The nine default
full fold entries producing entirely ASCII letter sequences are U+00DF,
U+1E9E and U+FB00–U+FB06. There are 104 expanding entries overall, so say
“expansions yielding several ASCII letters” if the intent is only the
nine named sources. This should leave the original eligibility check in
scope even when comparison expansions are excluded.
[CaseFolding 17.0.0](https://www.unicode.org/Public/17.0.0/ucd/CaseFolding.txt)

## Both rows · E3 closes RB156 at the actual cut operands

**Fails.** A host validates against stored cuts, reads evidence at the current
map image and uses that image to justify the code. The stored cuts and the
mapped cuts give opposite codes on 1,867 moving scripts per model. On
`b` + U+3000 + `the the` → `bathe the`, stored `(4,7,11)` leaves an
endpoint past the nine-byte story. The legal image `(2,5,9)` has a changed
left role. With the image consumed, E3 requires `StaleRevision`. A version
checking the stored cuts that returns `StaleAnchor` fails. U+0600 at zero
reverses the distinction. Stored `(0,3,7)` is legal. The correct image
`(2,5,9)` splits the first grapheme and requires `StaleAnchor`.

**Fails.** A host reports the correct image but checks a different stale image.
E3 requires equality for **each** emitted or consumed image, including on
refusal. A validator using `(0,5,9)` on the U+0600 script fails this assertion
even if the reported operand is `(2,5,9)` and the code is correct. The
probe counts 408 wrong-side insertion images. An image read after an early
cut check is still a consumed operand. Verify all actual endpoint reads and
the role/evidence reads at native readmission under `obs.handoff@1`. Compare
S at the action and drain barriers under `obs.native_state@1`. A map printed
in a host receipt cannot replace those captures.

**Passes lawfully.** A route with no offered map may emit no image and use
stored offsets on stationary and moving scripts. E3 explicitly switches to
the stored code there and independently authorizes the fresh native window.
A mapless guard implemented only for stationary scripts fails if it skips,
misclassifies or refuses the required moving controls. For example, returning
`StaleRevision` on all moving scripts fails the U+3000 left replacement on
the stored basis. A valid mapless host must demonstrate both codes as
applicable. Even with a map, neither branch transfers old acceptance.
[Mapping and live dependency contract](../../document-api.md#L1629) ·
[Adapter readmission](../../adapter.md#L1473) · [RB156](RB156-tp-review.md#3--passing-wrong-implementation-stored-cut-mapped-evidence-host)

The independent endpoint enumeration gives 6,444 source scripts, 4,221
coinciding and 2,223 moving. The WordCraft-boundary model has 2,295 illegal
stored cut sets and 432 illegal images. The extended-cluster model has 2,287
and 424. Rust's Unicode 17.0.0 predicates agree with the UCD on all scalars:
25 whitespace and 149,106 alphanumeric. These are model counts. The actual
native caret-map intersections and admitted counts remain unverified. The
stated regional-indicator, emoji ZWJ, Hangul and Indic cut exclusions still
apply.

## Both rows · C4 and C5 decide different limits

**Fails C5.** A combined cap of 128 loses exactly the last item. Keeping
all 129 items but dropping the last navigation target also fails. Item 128
comes from local `(381,383,386)`. The second piece starts at native byte
391 and yields local `(1,4,8)`. Item 129 must be usable as evidence
`[392,399)` and deletion `[395,399)`, including the actual Next action.
Check desktop paint and dispatcher operands and the headless equivalents.
This closes RB157's cap finding even with a physically paged Review.

**Equivalent on legal calls.** C4 sends one piece per page and C5 sends
each piece in its own call. The SDK entry itself takes one `Paragraph` and
returns one list. A per-piece cap equal to the per-reply cap is therefore
indistinguishable on those calls. Independently enforcing 128 on each C5
piece does not change either valid reply. The case still fails a host
treating the sum of the replies as subject to 128.
[TextChecker signature](../../sdk.md#L2204) · [Provider page limit](../../document-api.md#L692)

**Host ingress remains open.** A host that takes the first 128 items of a raw
oversized success, or accepts all 129, can pass alongside the frozen correct
guest. C4's overflowing guest replies are already errors when they reach
admission. The probe confirms host-side validation is redundant on those
conforming replies. If claiming host enforcement, inject an authenticated
raw success containing all 129 legal tuples from C4 page two at actual
reply admission. Keep its current legal request binding, verify the full raw
success, then require a terminal `TooLarge` with no partial list, navigation,
mark or adoption under R and S. That is a separate claim from the checker
actually stopping on the 129th attempt. For the latter, C4 honestly waits for
the trusted Wasm loop/attempt/stop branch under `obs.guest_work@1`. Painted
or accepted WordCraft form state and fuel alone cannot decide it. The native
helper's internal stop stays open.
[RN1 observations](RN1-runner-observables.md#observation-contract) ·
[RN1r native and Wasm limits](RN1r-review.md#4-the-two-unprovable-findings) ·
[RN2 exact stop and actual approval reads](RN2-runner-contract.md#L69)

## DC063 · A later-frame lookup can still be stale

**Fails Xw.** Reusing the first frame unconditionally gives F2 after widening
F1. A host that updates its cache to F1 on the widening and then keeps that
**immediately previous** frame on the reverse also fails. The clause
explicitly navigates back to F2 after the inverse resize and separately after
Undo. The later movement is exercised as a return.

**Passing host.** Cache the frame at initial resolution as a search hint.
Resolve the current range by searching the consumed composed frames from
that initial frame backward in thread order. If those frames do not contain
the range but it is still placed, navigate to the cached frame. Keep the
initial hint across layout-only edits of the same logical finding. Query
the current composed layout for painting and overset, and do the correct
lookup afresh after text or occurrence changes. On Xw's only linked width
witness the hint starts at F2. Widening moves the hit to a searchable F1.
Both returns move back to the initial F2, also searchable. The probe gives
`[F2,F1,F2]` for both the reference and the defective host. A new warm
occurrence first resolved at 123 pt has an F1 hint. Shrinking to 75 pt
requires F2, which this host cannot reach. The other geometry trials are
one-frame controls and the L/H adoption stories change text state or retire
the finding. They do not enter the missed state.

**Minimal fix.** On a separate occurrence start the same three-frame story at
123/51/51 pt and observe a warm F1 Review and navigation at the actual
consumer. Then change only F1 to 75 pt. Require the first current Review and
actual navigation on F2 with evidence `[12,19)` and deletion `[15,19)`.
Repeat the inverse and check the original F1 on both routes. This closes the
other initial state of the *same fixed* Xw witness, without claiming general
frame geometry. Under `obs.first_delivery@1` and `obs.handoff@1`, capture
the first consumed composition and actual destination, including approval
retirement where applicable. The idle guest leaves the native reflow and no
finding. The pinned `transform_resize` supports an explicit rectangle and
defaults to preserving content size. `compose_story` and `caret_line`
supply the current story ranges and frame identity. The packaged font hash
matches L. The 6 pt cell model puts the same spans on F2 and F1 at the two
widths. Native Review and reflow remain unrun.
[Story mapping contract](../../document-api.md#L1618) ·
[RB157 source locations at DesignCraft 3352c3c78dcb](RB157-tp-review.md#dc063--a-surviving-finding-can-keep-the-wrong-frame)

## Feasibility, retained checks and limits

The probe replayed all eight printed H value sets and their 24 main plus
four additional L2 permutations and redraw counts from each committed
report, using the stated MT19937 sampling. It checked the scalar, text,
tag, style, canary, tab and prefix/tail constraints, held shifts and
accented tuples, and both DesignCraft plates per draw with both logical
deletions. That verifies the reported worked draws at these paper operands.
The native hooks, app routes, font resolution, approvals, counters, saves,
reopen, instrumentation and exhaustive semantic edit-walk admission were
unrun.

The inherited catalogue's deciding comparisons remain in the rows. C1–C4
cover eligibility, ASCII equality, separator orientation, clipping and
per-page caps. C5/C6 and E4 cover aggregation, inherited styles, visibility,
and present-empty or false overrides. E1/E2 and Xw cover the named class
shapes, offsets, wide spaces, interior and last-word edits, first delivery
and two-gap remapping. E3 keeps exact images and independent fresh scope,
P1/D5 require same-counter evidence and boundary-role changes, and R/E5
exercise authentic live substitutions and consumed operands. W1–W3/D1–D5,
H/I and X/Xh retain the tracked changes, IME, rollback, counter-collision,
history, source and first-delivery comparisons. I checked the named
round-9 through round-12 comparison families and the MX1 checklist in the
row text. I did not re-execute the full inherited mutation catalogue. Xh
explicitly leaves WordCraft versions-restore, EffectCraft whole-document
revert and the unproved axis products uncredited. The fresh-versus-warm
remaining gap in the new frame witness is within its fixed support. The
case-fold gap belongs to O/C1 and does not depend on an unproved axis
product. Neither fix should filter draws under amended X70(7).
[MX1](MX1-finding-classes.md#findings-by-class) · [X70 and X71](../LEDGER.md#L699)

The probe is dependency-free in `~/.cache/rb183-1213`. Its native-cut model
reuses RB156's boundary table logic against the frozen UCD in
`~/.cache/p07i-1213/ucd`. With both compiled inputs and working directory
under the scratch root, I ran:

```sh
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo +stable run --release -j 3 --offline
```

| Probe artifact | SHA-256 |
| --- | --- |
| `src/main.rs` | `b5b4031def21cceddfc4e98ec2bee05fd3e79b6fce87115b3b9a96866e165f62` |
| `src/boundaries.rs` | `a1156dc7fbd00d9f3ececc51ff87e2bacb203c56c7210210f83cef20c2ec5e5c` |
| `src/replay.rs` | `3366d28e42d9ff4d65b5aa2ad1d33c36934fbd0ea56bc73c1dc9fb1fcac2ed0d` |
| `probe.log` | `870661258d778e02c63f0e953b2d08285f4b0065911e56fee4c75e1cfc90b5ed` |
| `compatibility-singletons.tsv` | `851424acd93bc7ad42ec67e6c1117dcb0eecfba5627b10225bddcbd89c4b6b20` |

Verdict WC002: reject 4de8f1e1170a8860
Verdict DC063: reject f7fa60592868bdfb
