# RB59 independent text-pair recomputation

Measured 2026-12-13 19:22 UTC. Sources: plugins-home candidates at `dce0a1b`, `docs/system/plan/work/P07-wordcraft-gates/wordcraft.tsv` (WC002) and `docs/system/plan/work/P08-designcraft-gates/designcraft.tsv` (DC063); frozen checker rule `docs/system/sdk-examples.md:447` and each row's C1–C5. Each row specifies Unicode 17.0.0, UTF-8 byte offsets, Rust whitespace/alphanumeric predicates, ASCII-only case folding and 128 findings before whole-page `TooLarge`.

The independent Rust probe is in `~/.cache/rb59-1213/probe`. It scans source UTF-8 and asserts every listed C1 positive and negative, C2 separators, C3 boundary flags, C4 page tuples and C5 split pieces. C2 also enumerates the 24 non-U+0020 whitespace scalars recognized by this Rust toolchain and checks all three row contexts. The fr-FR and noProof entries check the row's stated dispatch metadata and result expectations. Xw replaces exactly byte range `[3,8)` in each direction. The two seed records below are P07d-1213-a and P07d-1213-b, listed in both reports.

The FNV row checks used the specified `xtask joins docs --hash` command against scratch table copies:

- WC002: `8d54c4ba64ff370a`
- DC063: `53896155a8ad1fa6`

Command, from the probe directory:

```text
TMPDIR=/home/ash/.cache/rb59-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb59-1213/target cargo run --offline -j 3
```

Rust was `1.99.1 (58cf8f9c3 2026-10-13)`, Cargo `1.99.1 (5f94df478 2026-08-27)`. The row names Unicode 17.0.0; the Rust toolchain reports no Unicode-data version at runtime, so this version match is unverified independently.

The row-derived tuples all match. C1 includes the new `B2 b2 éT ét a_b a_b` result `[(0,2,5),(6,9,13)]`. C2's four explicit separators and all 24 scalar contexts match the byte formulas. C3 admits only the true paragraph edges and the internally bounded padded hit. C4 matches the 773-byte and 779-byte pages, including the 129th-attempt locations and the page-six stop point. C5 returns the separate left and right findings. The fr-FR control is role `fr-FR` over `[0,7)` with `[(0,3,7)]`; noProof has zero dispatches and `[]`. Xw gives `(4,7,11) → (0,3,7) → (4,7,11)`.

After finishing my probe, I inspected the writer probe in `~/.cache/p07f-1213/probe`. It models additional checker mutations, C6 style resolution, document state, guard and reader cases, and Xw memo/input behavior. It uses the supplied Unicode `CaseFolding.txt` for a separate full-fold mutant; the frozen rule itself and my probe fold ASCII A–Z only. My probe is deliberately limited to recomputing row tuples and stated controls. It does not independently run a native host, resolve actual document styles, or verify the writer's larger state models. I found no tuple difference in the requested fixed cases.

## Independent probe output

```text
Unicode properties: Rust 1.99.1, row specifies Unicode 17.0.0
C1 the the: [(0, 3, 7)]
C1 🙂 the the: [(5, 8, 12)]
C1 été été: [(0, 5, 11)]
C1 is is: [(0, 2, 5)]
C1 10 10: [(0, 2, 5)]
C1 2026 2026: [(0, 4, 9)]
C1 éé éé: [(0, 4, 9)]
C1 日日 日日: [(0, 6, 13)]
C1 café café: [(0, 5, 11)]
C1 THE the: [(0, 3, 7)]
C1 ᾳ ᾳ: [(0, 4, 9)]
C1 가나 가나: [(0, 6, 13)]
C1 가나 가나: [(0, 12, 25)]
C1 CAFé café: [(0, 5, 11)]
C1 red red CAFé café: [(0, 3, 7), (8, 13, 19)]
C1 is is the the: [(0, 2, 5), (6, 9, 13)]
C1 the THE the: [(0, 3, 7), (4, 7, 11)]
C1 B2 b2 éT ét a_b a_b: [(0, 2, 5), (6, 9, 13)]
C1 negative a a: []
C1 negative 7 7: []
C1 negative é é: []
C1 negative 日 日: []
C1 negative ٣ ٣: []
C1 negative Été été: []
C1 negative café café: []
C1 negative café café: []
C1 negative 가나 가나: []
C1 negative the, the: []
C1 negative a-b a-b: []
C1 negative the — the: []
C1 negative the  the: []
C2 U+0009 middle: [(4, 7, 11)]
C2 U+0009 left: [(2, 5, 9)]
C2 U+0009 right: [(0, 3, 7)]
C2 U+00A0 middle: [(5, 8, 12)]
C2 U+00A0 left: [(3, 6, 10)]
C2 U+00A0 right: [(0, 3, 7)]
C2 U+2009 middle: [(6, 9, 13)]
C2 U+2009 left: [(4, 7, 11)]
C2 U+2009 right: [(0, 3, 7)]
C2 U+3000 middle: [(6, 9, 13)]
C2 U+3000 left: [(4, 7, 11)]
C2 U+3000 right: [(0, 3, 7)]
C3 no-structure "the the": []
C3 no-structure " the the ": [(1, 4, 8)]
C3 the the flags=true,true: [(0, 3, 7)]
C3 the the flags=true,false: []
C3 the the flags=false,true: []
C3 the the flags=false,false: []
C3  the the  flags=false,false: [(1, 4, 8)]
C3 the the x flags=false,true: []
C3 x the the flags=true,false: []
C4 129 copies: 773 bytes, 128 tuples, last Some((762, 767, 773))
C4 130 copies: 779 bytes, attempted 129th Some((768, 773, 779)); row requires whole-page TooLarge
C4 page tail "is is to of": 779 bytes, 128 tuples, last Some((768, 770, 773))
C4 page tail "is is to to": 779 bytes, attempted tuple (774, 776, 779); row requires whole-page TooLarge
C4 page tail "is is is is": 779 bytes, attempted 129th Some((771, 773, 776)); row forbids attempted 130th Some((774, 776, 779))
C4 page six capped at attempted 129th; theoretical 130th Some((774, 776, 779)) is not sent
C4 prefixed 129: 775 bytes, 128 tuples, last Some((764, 769, 775))
C5 piece "prefix red red the ": [(7, 10, 14)]
C5 piece "the is is": [(4, 6, 9)]
Xw original: [(4, 7, 11)]
Xw tab-to-space: [(0, 3, 7)]
Xw space-to-tab: [(4, 7, 11)]
ProbePara fr-FR [0,7): ("fr-FR", 0, 7, [(0, 3, 7)])
ProbePara noProof: ("dispatch_count", 0, [])
draw P07d-1213-a: shifted triples (9, 12, 16), (11, 14, 18); accent [(0, 5, 11)]
draw P07d-1213-b: shifted triples (13, 16, 20), (6, 9, 13); accent [(0, 5, 11)]
all assertions passed
```

Verdict WC002: accept 8d54c4ba64ff370a
Verdict DC063: accept 53896155a8ad1fa6
