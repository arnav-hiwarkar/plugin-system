# RB208 · PD034 Round 6 recomputation

**2026-12-13 23:03 UTC · plugins-home.** The committed Round 6 report names PD034 hash `64d995b7e7aac41d`. `xtask joins docs --hash pdfcraft PD034 docs/system/plan/work/P18-pdfcraft-gates` printed the same hash. A diff of the installed `docs/system/plan/joins/pdfcraft.tsv` against the candidate TSV shows only the PD034 row changed. I read the committed report and manifest, plus the pinned PDFCraft `80acbd07015b` annotation sources. I did not read writer scratch.

## C1a and C1b

The pinned `add_annotation` reads the current annotation list, appends the new reference, and calls `change_annots` (`crates/annot/src/create.rs:520–524`). `annots` resolves an indirect array (`crates/annot/src/lookup.rs:77–84`). `set_annots` writes through the array reference when it resolves to an array and otherwise writes a direct array on the page (`lookup.rs:142–157`). This agrees with the report's expected C1a save: page 1 is redefined with `[L new]`; and C1b: array object A becomes `[L new]`, while page 1 retains its reference.

I made a dependency-free Rust model of the two fixture states and seven hosts at `~/.cache/rb208-1213/src/c1.rs`. The full checks reproduce the report's table: append passes; replace and prepend fail Lists; ignoring an indirect array fails Lists; copying it to the page fails the array/page row condition; renumbering L fails Lists; and editing L fails Graph(L). All seven hosts pass the Round 5 fixture with no existing annotations. The ablations reproduce the report: removing C1a leaves the C1b witnesses, removing C1b lets IgnoreIndirect and CopyToDirect pass, removing order lets Prepend pass, removing Graph(L) lets EditLink pass, and removing the array clause lets CopyToDirect pass. Every new clause has a named host that passes without it. For an empty annotation list, C1a and C1b do not change any Round 5 outcome.

Probe hashes: `main.rs` `f056869d763f6576c016a09a0025084353cca40e5b656a12d03e64f0e44af926`; `c1.rs` `be918c0d833c3296d1660e1a7929cf5ef58756f1230ed84f3e34266310b69173`; complete stdout `b50e24b55e631c8532b1220b453977e5608f81eb65c8a47d5741c570869486e2`.

## Draw replay

I ran the dependency-free Rust probe under `~/.cache/rb208-1213/` with `cargo run --offline -j 3`. It implements the report's SplitMix64 generator, inclusive four-decimal grids, candidate construction, ordered admission, and rectangle mapping. It printed the full generator word sequence for each selected attempt before reporting results; both candidates are admitted on attempt 1.

- Draw 0, seed `0x5018121300000000`: 43 words, final state `0xe369843b6182d787`. All four page rotations, crops, labels, requests and Rects match the report. The first page is rotation 270, crop `[23.1154, 15.5478, 541.912, 697.8161]`, `REVIEW-07`, request `[49.8428, 14.3211, 94.4932, 31.6246, 11.9]`, Rect `[37.4365, 553.4801, 69.06110000000001, 647.9733]`.
- Draw 7, seed `0x5018121300000007`: 45 words, final state `0x1fd877ae6017cfb8`. All four page records match. The 0-degree page is crop `[29.2384, 45.4397, 549.1414, 723.3392]`, `REVIEW-04`, request `[25.1366, 42.2422, 91.9512, 23.8565, 10.42]`, Rect `[54.375, 87.6819, 146.3262, 111.5384]`.

The three retained RB180 results also reproduce: draw 0's 43-word/final-state record, draw 7's 45-word/final-state record, and C12o's two selected-page Rects. The C12o reference walk produces `[532 66 552 156]` for page 2 and `[18 24 108 44]` for page 0; the probe reproduced both from the listed crop, rotation and offset inputs. Breadth-first and ascending object-number order select the report's wrong leaves for both indices.

## Limits

This is a structural model and generator replay, not a PDF writer or parser. I did not rebuild the held PDFs, reproduce their input/save SHA-256 receipts, run the pinned PDFCraft app or runner, recompute all eight draws, or recheck the arithmetic residual and other retained controls. The row's broader file, route and history behavior remains outside this bounded recomputation.

Verdict PD034: accept 64d995b7e7aac41d
