# MX2 · Challenge of MX1 and proposed decision X68

**13 December 2026, 18:16–18:26 UTC · Opus High · second-model review.** I read [MX1](MX1-finding-classes.md) at plugins-home `06cec51`. Its SHA-256 there is `4b462bef4e07341ca958c79641b08e1c4663f0540a76b6d3234c045c2f5329bc`; the file last changed in `e139571`. I also read [X65–X68](../LEDGER.md#L396), the [status rule](../joins/README.md#L41), [joins.rs](../../../../tools/xtask/src/joins.rs#L359), every review line MX1 cites for the two recounted classes and the ten retrospective rows, round 8 of [PR071](../joins/filmcraft.tsv#L71) and [AE029](../joins/effectcraft.tsv#L30), [ADR 0003](../../../decisions/0003-api4-first-kit.md), [compute §10](../../compute.md#L1487), [SDK §6.7](../../sdk.md#L3533), [persistence:1336–1347](../../persistence.md#L1336), [engine:1485–1498](../../engine.md#L1485) and [W8:70–80](W8-implementation-order.md#L70). No app, guest, cache, gate or build ran. Every result below is **paper** unless marked otherwise.

## Result

- **Counts hold.** I recount 18 findings in "key omits a dependency" and 12 in "missing boundary" from MX1's cited lines. The strict range is 17–20 and 12. Neither differs by 3 or more, so the ranking stands.
- **The blocked column holds: I agree with all 10 marks** (9 blocked, RB19 not). **The full-coverage column does not.** I find 2 of 10 fully covered (CV5, RB20), not 4. For CV7 and CV8, full coverage depends on bands defined per column, and those reviews discovered that need. MX1's own rule gives no credit for discovering an unlisted semantic case.
- **The 9 of 10 is fitted to its own sample.** All ten reports were inputs to the mechanism text. Mechanism 1 quotes CV5 and CV8, mechanism 2 quotes RB15, RB16 and CV10, and mechanism 6 quotes RB21. One later rejection, [RB24](RB24-vc-review.md), lies outside MX1's sample. Mechanism 5 blocks its first finding.
- **No counterexample to commutation.** In round 8 every walk edit sets one parameter to an absolute value. The two edits that rewrite media, the grey move and the source switch, are written to commute. The 448-transition admission covers every order. I found a separate row defect: an undefined branch in the Undo-and-third-value step on about 32% of eight-draw runs.
- **Mechanism 3 should leave the runner build order.** It is not distribution work. But the clean kit has no runtime to put it in. It restates the compute §10 key already planned in W8 package 31. It reaches only 8–9 of the 18 key-class findings, and it is the only deciding mechanism for no retrospective rejection.

## 1 · Recount of the two classes

**Rule used.** This is MX1's rule: one finding = one review × one host × one class. Missing checks count. Overlap with other classes is allowed. Attacks the row already catches are excluded.

### "Key omits a dependency or substitutes a weaker identity" — MX1 18, recount 18 (strict range 17–20)

| # | Cell | Cited line says | Counts? | Cache owner |
|---|---|---|---|---|
| 1 | F · [RB3:14](RB3-p04-review.md#L14) | Cache keyed by placement, tick and strength; warm replay repeats the source | yes | entry |
| 2 | F · [RB4:3](RB4-p04-review.md#L3) | "Repeat a changed source at unchanged placement, tick and strength to expose stale reuse" | **weak**: one sentence inside an algorithm finding; no passing host is shown | entry |
| 3 | F · [RC6:49–54](RC6-p04-confirm.md#L49) | Hash taken from the request, not from the bytes; planes cached on media id | yes | entry |
| 4 | F · [CV2:21–29](CV2-gates-confirm.md#L21) | Composite cache omits mask opacity; the second form omits B's hash | yes | host composite (second form: entry) |
| 5 | F · [CV4:11](CV4-gates-confirm.md#L11) | Mixed-adjustment cache omits rectangle position | yes | host composite |
| 6 | F · [CV6:9–13](CV6-gates-confirm.md#L9) | W1 export cache without strength, mask or T; W2; W5 | yes | host composite |
| 7 | E · [RB9:15](RB9-p06-review.md#L15) | Stale tile after a feather-only change | yes | ambiguous (host content cache or entry) |
| 8 | E · [RB10:28](RB10-p06-review.md#L28) | Read cache checks only size and mtime (`reads.rs:1–35`) | yes | host read cache |
| 9 | E · [RV7:10](RV7-p06-verify.md#L10) | Stale direct plane reused for duplicates (RB10 left open) | yes | host writer |
| 10 | E · [CV2:53–68](CV2-gates-confirm.md#L53) | Per-placement key omits upstream placements' settings | yes | entry |
| 11 | E · [CV4:30–38](CV4-gates-confirm.md#L30) | B keyed on a 2×2-mean thumbnail of A | yes | entry |
| 12 | E · [CV6:9–13](CV6-gates-confirm.md#L9) | W1, W3 thumbnail, W4 mask cache without edge | yes | mixed (W3 entry, W4 host) |
| 13 | W · [RB15:61–89](RB15-tp-review.md#L61) | Projection keyed by paragraph text; misses "Do not check" | yes | host projection |
| 14 | W · [RB16:79–92](RB16-tp-review.md#L79) | Triples keyed without separator bytes | yes | entry |
| 15 | D · [RB13:91–119](RB13-tp-review.md#L91) | Layout cache on (StoryId, rev) after a failed draft | yes | host layout |
| 16 | D · [RB15:182–211](RB15-tp-review.md#L182) | Projection cache on (StoryId, `Story::rev`) | yes | host projection |
| 17 | D · [RB16:79–104](RB16-tp-review.md#L79) | Separator collision, plus an adoption cache on the story counter | yes | mixed |
| 18 | V · [RB19:157–169](RB19-vc-review.md#L157) | Rendition bound to placement and parameters, not input bytes | yes | host rendition |

**Possible additions.** [CV5:122](CV5-gates-confirm.md#L122) states a key omission for each host: a FilmCraft adjustment cache missing the source dependency, and a stale EffectCraft masked input. MX1 counts CV5 only as a blind edit. Under MX1's rule these could add 2 cells. **Range:** 17 (drop RB4) to 20 (add CV5 F and E). The difference is at most 2.

**Who owns the omitted key (decision-relevant).** 8 of the 18 cells involve an entry-level result that a kit key built from observed input bytes would separate: rows 1–3, 10–12, 14 and 17. Row 7 is ambiguous. 9 cells sit in host-owned composite, read, writer, projection, layout or rendition caches, which mechanism 3 cannot reach: rows 4–6, 8, 9, 13, 15, 16 and 18. MX1 says "only reduces" in this row ([MX1 table](MX1-finding-classes.md#findings-by-class)). The ownership split shows that most of the largest class is left to mechanisms 1 and 2.

### "Missing side, seam, endpoint, block or limit boundary" — MX1 12, recount 12

| Cell | Cited line | Boundary | Counts? |
|---|---|---|---|
| F · [RB3:16](RB3-p04-review.md#L16) | Masked F3 samples only zero x offset at the edge | mask edge | yes |
| F · [RB7:19](RB7-p04-review.md#L19) | Error only on lit border pixels | frame border | yes |
| F · [RB8:23](RB8-p04-review.md#L23) | Same, confirmed independently | frame border | yes |
| F · [CV2:37–43](CV2-gates-confirm.md#L37) | `x ≤ x_m` passes; the draw never forces the edge | mask edge | yes |
| E · [RB9:12](RB9-p06-review.md#L12) | Only east/south cross-tile taps ignored | tile seam direction | yes |
| E · [RB10:26](RB10-p06-review.md#L26) | B pads A's ring-2 input with zeros | tile seam reach | yes |
| E · [RV8:18](RV8-p06-verify.md#L18) | Zero pad left/top, clamp right/bottom | frame border side | yes |
| W · [RB11:127–135](RB11-p07-review.md#L127) | Finding cap never reached | 128 limit | yes |
| W · [RB12:13–17](RB12-p07-review.md#L13) | Cap at 127; thin-space separator; both flags clear | limit, separator, endpoint | yes |
| W · [RB16:45–59](RB16-tp-review.md#L45) | Flags checked only for a whole-piece hit; preflight at 129 words | endpoint side (the preflight is an algorithm error, per MX1's note) | yes |
| D · [RB16:45–59](RB16-tp-review.md#L45) | Same, "both rows" ([RB16:34](RB16-tp-review.md#L34)) | endpoint side | yes |
| S · [RB17:7–15](RB17-sc-review.md#L7) | First-block-only trim; no D greater than the block | block | yes |

I searched the 26 uncited reports for border, seam, corner, endpoint, limit and block. Every other hit was an attack the row already catches, such as [RB5:11](RB5-p04-review.md#L11), [RC5:24,31](RC5-p04-confirm.md#L24) and [RB18:56](RB18-sc-review.md#L56), or a finding placed in another class, such as [RB19:63](RB19-vc-review.md#L63) (sampling oracle) and [RB13:147–154](RB13-tp-review.md#L147) (contradiction). **Recount 12.** All 19 class counts sum to 127.

## 2 · The ten retrospective rows

**Rule.** "Blocked" means the named mechanism rejects at least one concrete bad draw, observation or missing proof in that report, using only the rejected version's fixtures and semantics (MX1's own rule). For CV7, CV8 and CV10 I also checked whether the block needs a semantic fact first stated in that review.

| Review | MX1 blocked | My mark | Deciding evidence | MX1 full | My full |
|---|---|---|---|---|---|
| CV5 | Yes | **agree** | [CV5:111–120](CV5-gates-confirm.md#L111): every hole leaves zero reference change on a reachable transition. Mechanism 1's admission rejects each draw. Its rule is CV5's own fix text ([CV5:124](CV5-gates-confirm.md#L124)). | Yes | **agree** |
| CV6 | Yes | **agree** | W1 ([CV6:21–34](CV6-gates-confirm.md#L21)): the edits are no-ops on sinks 2 and 3, and mechanism 2 restores before each sink. W2–W4 ([CV6:44–48,59–73,83–85](CV6-gates-confirm.md#L44)): blind steps measured on 2,520 of 5,040 orders, which mechanism 1 rejects. W5 is scope. | No | agree |
| CV7 | Yes | **agree** | [CV7:124](CV7-gates-confirm.md#L124): the literal B plane changes by zero on all 64 T transitions, so mechanism 1 finds no admissible draw. [CV7:128](CV7-gates-confirm.md#L128): a shortened entry return behind a mask is caught when the runner compares each reused return with R. This does not need the kit constructor. | Yes | **disagree**: the narrow strip ([CV7:126](CV7-gates-confirm.md#L126)) passes generic admission (minima 0.0201 and 0.0040 > 2e-5, [CV7:110,113](CV7-gates-confirm.md#L110)). Only a column-by-column band check rejects it, and CV7 discovered that need. |
| CV8 | Yes | **agree** | [CV8:28–30](CV8-gates-confirm.md#L28): no draw qualifies under the literal B plane (mechanism 1). [CV8:36](CV8-gates-confirm.md#L36): an unobserved first delivery after restore (mechanism 2). | Yes | **disagree**: the two passing hosts pass all 448 transitions on sparse draws ([CV8:15–20](CV8-gates-confirm.md#L15)). [CV8:24](CV8-gates-confirm.md#L24): "Requiring a visible change somewhere ... still lets both hosts through." |
| RB15 | Yes | **agree** | [RB15:93–125](RB15-tp-review.md#L93): the row supplies two overlaps. Mechanism 2's A, Undo, B fork in one warm session is RB15's own fix ([RB15:121–125](RB15-tp-review.md#L121)). | No | agree |
| RB16 | Yes | **agree** | [RB16:63–73](RB16-tp-review.md#L63): replacing only the displayed diff uses a supplied contrasting value, which matches mechanism 4. [RB16:91–104](RB16-tp-review.md#L91): the adoption fork, mechanism 2. | No | agree |
| RB19 | No | **agree** | [RB19:157–169](RB19-vc-review.md#L157): offset is the only warm edit. No mechanism supplies a fill-rule or subpath edit. A reopen with unchanged inputs serves a correct rendition. | No | agree |
| RB20 | Yes | **agree** | [RB20:56–62](RB20-vc-review.md#L56): no seed, PRNG or grid origin, and 15.6653 vs 15.6648 pt. Mechanism 5 requires an exact replay and recomputes margins. | Yes | **agree** |
| RB21 | Yes | **agree** | [RB21:24–26](RB21-sc-review.md#L24): drain gain differs from the declaration. Mechanism 4's runner-owned twin readback through the final drain catches it. [RB21:28–30](RB21-sc-review.md#L28): `fact` ≠ data/blockAlign (mechanism 6). [RB21:20–22](RB21-sc-review.md#L20): the quiet-zero result needs a new pinned oracle. | No | agree |
| CV10 | Yes | **agree, with one condition** | [CV10:7–36](CV10-gates-confirm.md#L7): the row text fixes the edge direction. Mechanism 2 enumerates both directions at 1, 2 and 3 px only if the adapter declares the edge an ordered, bounded move. That declaration is generic, not semantic discovery. Finding 2 ([CV10:40–58](CV10-gates-confirm.md#L40)) is not blocked. | No | agree |

**Totals.** Blocked 9 of 10, agreeing with MX1. Fully covered 2 of 10, against MX1's 4 of 10.

**Sample caveat (hypothesis).** These are training-set marks. MX1 wrote each mechanism after reading these ten reports. Mechanism 1 cites "CV5's cropped Q" and "CV8's exposed control", mechanism 2 cites RB16:91–104 and CV10's ±1/2/3 px, and mechanism 6 cites RB21's `A9903AA6`. A high hit rate is therefore expected and predicts little. **Out of sample, one case.** [RB24](RB24-vc-review.md) rejected VC010 round 2 after MX1 froze at `80f4207`. Finding 1 ([RB24:43](RB24-vc-review.md#L43)), a margin that contradicts its own definition (4.8177 vs 5.7223 pt), is caught by mechanism 5's margin recomputation. Finding 2 ([RB24:45](RB24-vc-review.md#L45)), fixed witnesses that cannot be derived from random move vectors, is only partly caught. Mechanism 2 enumerates bounded discrete moves, and VC010's moves are continuous. So RB24 is blocked but not fully covered. That is 1 of 1. It is consistent with MX1, but it is not yet a rate.

## 3 · Hard counterexample: do the round 8 walk edits commute?

**Source, row text.** PR071's seven edits ([PR071:71](../joins/filmcraft.tsv#L71), walk sentence) are:

- "all three adjustment strengths to s′";
- "mask opacity to w′";
- "mask edge to x_m+e";
- "T to (dx,−dy)";
- "the sentinel to its new pixel";
- the reserved grey moved within its block;
- "frame n's source back to P_n, carrying any reserved-grey move already applied".

AE029's seven ([AE029:30](../joins/effectcraft.tsv#L30)) are A→a″, B→b″, opacity→w″, edge→x<m−e, feather→2 px, translation by (−1,dy) and the grey move.

**Argument.** Each edit except the grey move and the source switch sets a different parameter to a fixed target. Targets of different parameters commute, so the reference depends only on the set of applied edits. Two specific pairs:

- **Translation with an edge move.** In PR071, T moves the backdrop and the edge lies in sequence coordinates. In AE029 the mask is in layer space, and translation is applied after the effects. [CV7:124](CV7-gates-confirm.md#L124) states this pipeline order, and CV7:134 states that masks stay on the layer. Either way both are absolute settings.
- **Opacity with the source switch.** These are independent parameters: the adjustment mask versus the clip media.

The only edits that rewrite media are G (grey move) and S (source switch). The row writes S as "carrying any reserved-grey move already applied". So G then S and S then G both give P_n with its grey moved, and the same G applies at the other frames. [CV5:30](CV5-gates-confirm.md#L30) used that convention. [CV7:68](CV7-gates-confirm.md#L68) rendered "all 128 subsets independently", which relies on the same fact.

**Result.** I found no pair whose order changes the reference. The 448-transition count and the admission claim stand for round 8.

**Limits that remain (paper).**

- **Host state does not commute.** S then G returns the original P media identity, while G then S creates new media. The runner must prepare up to four media sequences, as [CV5:30](CV5-gates-confirm.md#L30) notes. This is a runner concern, not a reference concern.
- **Admitted steps outside the 128-state lattice.** These are the six isolated edge steps (checked per column), the third-value step and the first return step, which reverses it. The rows admit both kinds ("admit it like a walk step"). Mechanism 1 should state that it admits these too, not only the 448.
- **Undefined branch (row defect, for CV9/CV11).** "When the class has no third value ... Undo once more and use the class undone then" fails when the last two drawn classes both lack a third value. In PR071 these are G and S, which the row names. In AE029 they are G and feather: feather has no draw rule, and AE029's text names a "source switch" class it does not have. The chance is 2 of 42 ordered last pairs, 1/21 per draw, so 1 − (20/21)⁸ = **32.3%** of eight-draw runs (computed). Mechanism 2's "record that limit and withhold fork credit" covers this. The row text should too.
- **Adjacent states only.** Admission compares states one edit apart. A collision with a state several edits back passes adjacency admission. The Undo fork (X67 item 7) tests the known case of that kind. No other case was shown.

## 4 · Mechanism 3 (kit entry cache): scope and duplication

**Measured.** At `plugins-craft-extensions@7c9c70be34e1` the tree has `crates/ext-core` and `crates/ext-store`, 23 files in total. `git --no-lazy-fetch grep -i cache` finds no match. There is no runtime, host or compute crate to hold a "kit constructor".

**Scope.** The owner restricted current work to the local core: local `.craftplugin` install and capabilities, with no distribution or management. Mechanism 3 is not distribution. Result reuse is runtime work, and the first kit needs a runtime to run any plugin. But it cannot start until the runtime packages exist. Those are W8 packages 27–31: lifecycle, grants and the compute cache at [W8:70–74](W8-implementation-order.md#L70). Its authority partition and revocation checks also depend on E2 (package 29). So it cannot be step 3 of a runner build that is meant to start before the apps exist.

**Duplication.**

- **The host's frame cache: no.** compute §10 separates the app-owned **Frame** cache ("→ app-owned result and receipt"; "Keep frame ownership with the app", [compute:1496,1509](../../compute.md#L1496)) from the **Probe and node** cache. ADR 0003's X31 invariant ("stage in cache identity", [0003:44](../../../decisions/0003-api4-first-kit.md#L44)) and [persistence:1343](../../persistence.md#L1343) ("The cache belongs to the host") cover the frame and render level. Mechanism 3 works at the entry level and does not repeat them. For the same reason it cannot fix the 9 host-owned key-class findings in §1.
- **The existing plan: yes.** The key MX1 specifies is compute §10's Probe and node row: canonical length-delimited records, domain-separated SHA-256, authority partition, and rechecks at lookup, fill and delivery ([compute:1487–1489](../../compute.md#L1487)). [SDK §6.7](../../sdk.md#L3533) already says "The host constructs the key". W8 package 31 already builds "K compute graph, kernels, cache" ([W8:74](W8-implementation-order.md#L74)). Two parts of mechanism 3 are new: a single constructor that only a validated request plus observed buffers can call, and a sealed return digest checked on every hit. Both belong in package 31's interface and its `G E4` test, not in a separate mechanism.
- **Its unique retrospective credit is zero.** In §2 the only row where MX1 cites mechanism 3 is CV7, for the shortened return. There the runner-side check (compare each reused return with R, MX1 mechanism 3's last paragraph) is enough without the kit constructor.

## 5 · Build order

MX1's order is 1 admission, 2 per-sink driver, 3 kit cache, 4 read capture, 5 validator replay, 6 comparators. Mechanisms 1, 5 and 6 need no app and no kit runtime. CV5–CV10 already ran reference probes, and `xtask joins` exists. Mechanisms 2 and 4 need app drivers and the runtime, so they wait for W8's adapter and E-chain packages. I recommend this order:

1. **Admission check.** Use one shared reference crate in place of the six reviewer probes. Include per-edit band designation as typed adapter input, not inference. Also admit the off-lattice steps from §3.
2. **Validator witness binding and exact replay** in `xtask joins`. This catches RB20 in full and RB24 finding 1 today.
3. **Typed comparators and independent decoders** (WAV `fact` and block align, EXR, ProRes). These are standalone.
4. **Per-sink and reversible-branch driver**, once adapters run. Withhold fork credit where no third value exists.
5. **Read capture with per-handoff substitution**, once the runtime and the test twin exist.
6. **Mechanism 3** becomes an acceptance requirement on W8 package 31 (and on package 33 for EffectCraft's cache). It is not a runner step.

MX1's rule for dropping row clauses is sound, with one condition. Drop a clause only when the row hash binds the rule version (mechanism 5), and only after the mechanism has rejected the recorded historical negatives: CV5's cropped Q, CV8's exposed control, RB16's display swap, RB21's two fixtures.

## Not verified

- I did not render frames, run any probe or rebuild CV7's or CV10's draws. The commutation result comes from the row text and the cited reviewers' probes.
- The cache-owner labels in §1 come from each review's wording and cited seams. Row 7 (RB9) stays ambiguous.
- RB24 is one out-of-sample case. CV9 (an untracked file at read time), CV11, and the next P07c and P10 reviews should be scored blind against MX1's mechanisms at its current hash.

Verdict X68: amend — (1) state the reason as "in-sample paper fit: 9 of 10 blocked, 2 of 10 fully covered; 1 of 1 later rejection (RB24) blocked", not 4 of 10 full; (2) remove mechanism 3 from the runner order and make its single constructor and sealed return digest an acceptance requirement of W8 package 31 under compute §10; (3) order the rest 1 admission, 5 validator replay, 6 comparators (all buildable now), then 2 driver and 4 read capture once adapters run; (4) require admission of the off-lattice steps and withheld fork credit when no third value exists; (5) freeze the mechanism specs by hash and score CV9, CV11 and the next text-pair and vector rejections blind before citing a block rate.
