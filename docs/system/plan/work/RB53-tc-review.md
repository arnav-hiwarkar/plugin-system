# RB53 · TG174 independent recomputation

2026-12-13 UTC · Review of TG174 hash `cccb6bbe55ddc9c8`.

## Method · measured

I read TG174 before the writer report and built a dependency-free Rust probe under `~/.cache/rb53-1213/`. It used the formulas and comparison domains in [TG174](texturecraft.tsv#L95), then consumed the first two complete draw records printed in [P15 report](P15-texturecraft-gates/report.md#fully-fixed-held-witness--measured) and its `replay.tsv` companion. The probe command and complete output are preserved under the permitted cache directory.

Command:

`TMPDIR=/home/ash/.cache/rb53-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb53-1213/target cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb53-1213/Cargo.toml`

Output:

```text
draw1 row=47 states=[Recipe { e: 1, dir: true, rgb: [0.26031, 0.457702, 0.157256], h: -1.62575, flow: 0.66139, mask: 0.698916 }, Recipe { e: 2, dir: false, rgb: [0.756532, 0.164701, 0.66719], h: 1.672409, flow: 0.858187, mask: 0.422168 }, Recipe { e: 5, dir: true, rgb: [0.510866, 0.656452, 0.442655], h: 0.307412, flow: 0.514906, mask: 0.823744 }]; directed transitions=384; minimum margins=[5491.0, 5491.0, 86.0, 5242.0, 19500.000000000004]; marks red=2 green=32 viewport_green=2 height=32772 delta=4
draw1 seeded walk steps=16, minimum margins=[5311.0, 5311.0, 96.0, 3525.0, 11739.999999999987]
fixed step minimums across both directions, e=4/e=1, signed 1/2/3 px: [24576.0, 24575.0, 749.969482421875, 22727.0, 49152.0]
draw2 row=45 states=[Recipe { e: 1, dir: false, rgb: [0.311439, 0.483373, 0.163562], h: -1.840636, flow: 0.755528, mask: 0.614458 }, Recipe { e: 2, dir: true, rgb: [0.755019, 0.234398, 0.590086], h: 1.712571, flow: 0.920067, mask: 0.326167 }, Recipe { e: 6, dir: false, rgb: [0.526192, 0.749626, 0.392419], h: 0.362322, flow: 0.496077, mask: 0.830772 }]; directed transitions=384; minimum margins=[5212.0, 5212.0, 79.0, 4616.0, 18464.000000000022]; marks red=2 green=32 viewport_green=2 height=32772 delta=4
draw2 seeded walk steps=16, minimum margins=[5212.0, 5212.0, 54.0, 4616.0, 16053.015959014696]
fixed step minimums across both directions, e=4/e=1, signed 1/2/3 px: [24576.0, 24575.0, 749.969482421875, 22727.0, 49152.0]
```

The margin order is flat bake codes, padded U16 codes, viewport tolerance units (one RGB code or 0.0005 signed Height), PNG16 codes, and reimport units of 1/65,535. Every replayed draw and seeded walk exceeds 2 in every domain. The fixed signed 1, 2 and 3 px steps also exceed 2 in all five domains in both directions.

The literal boundary arithmetic reproduces. At forward k=-1, coverage/RGB/Height are 32768, 24576/16384/8192 and 45056; its x=207 reciprocal gutter has the same four channel words. At reverse k=0, they are 65535, 49151/32768/16384 and 57343; x=48 has the same four channel words. Therefore extending e=-2 to -1 gives the stated 24,576 red at x=207 and 49,151 at x=48. The near-zero fixture gives red word 2, green word 32 packed to viewport code 2, and PNG Height 32772, four codes above neutral. Its second Height mark stores word 32792, or signed 0.000747692 mm.

The four `records-replay` PNGs in the writer cache have the same SHA-256 values printed in the report. `file` recognizes the two color outputs as RGB16 and the two Height outputs as Gray16, each 128 × 128. These files are the replay outputs; I found no separate first-run PNG set in that cache, so the byte-for-byte equality of two preserved runs remains unverified. [Measured file hashes and probe notes](/home/ash/.cache/rb53-1213/row-findings.md)

## Finding · measured

**A wrong direction-only Undo can pass TG174.** In the seeded walk the single Undo/Redo/Undo applies to the last randomized class. The row requires that last class to admit a third value, which excludes direction. The initial literal Undo covers a normal fixed-direction stroke. Direction changes in the seeded walk are followed by ordinary edits and the reverse-order return, not by a native Undo of a direction edit. A cache that updates direction edits correctly but, on Undo of a direction edit, restores covered texels while leaving the reciprocal gutter from the later direction can pass the listed walk and fixed cases. It leaves stale values at x=48 or x=207 on the next delivery. This is one class plus the explicit Undo operation, not a three-class interaction or an edit-adjacency fault.

The row should add a direction-edit history step: change direction, compare the first delivery, Undo that edit and compare both gutters, Redo and compare, then Undo again and compare. Keep the same-sink warm source read and complete-plane check around those deliveries.

## Runner boundary · hypothesis

The row specifies what the runner must observe, and the report labels app and runner execution as proof owed. The row does not bind those checks to the versioned RN1 contracts `obs.first_delivery`, `obs.delivered_plane`, `obs.handoff`, `obs.compositor_branch`, and `obs.file_fields` ([RN1](RN1-runner-observables.md#runner-observables)). Until those hooks execute, the result remains paper evidence; no native app, guest, cache or importer ran in this review.

Verdict TG174: reject cccb6bbe55ddc9c8
