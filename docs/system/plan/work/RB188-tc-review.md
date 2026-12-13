# RB188 · TG174 recomputation

**Measured, bounded recomputation.** Review date: 2026-12-13 UTC. The row hash command returned `23a23eb2c530396f`. I read the TG174 row before the Round 7 section of the committed `report.md`. The report names the fixed plate and its expected coverage at `docs/system/plan/work/P15-texturecraft-gates/report.md:5–56`; its generator and records are at lines 196–242.

## Plate geometry

The plate is 768 × 768 = 589,824 texels. The centres `(3i+1, 3j+1)` for `i,j=0..255` give 65,536 covered texels. Each 3 × 3 cell has one centre and eight non-centres. On each axis the middle texel is strictly closer than either neighbour, so every non-centre has one nearest centre. Enumerating the whole plate gave 524,288 padded texels. Counting the lane words at the selected centre for every texel gave each of the 65,536 words exactly once covered and eight times padded in R, G, B and Height. The lane transforms `w`, `w XOR 0x5555`, and `w XOR 0xaaaa` preserve the full word set.

This confirms the mathematical layout. It does not confirm that the pinned native bake interprets each 0.5 px UV square as exactly its intended single covered texel.

## Split-byte packer

I implemented the report's binary32 transfer and packer: `s = linear_to_srgb(word / 65535) * 65535`; pinned output is `(s + 0.5) as u16`; the fault combines the high byte of `s as u16` with the rounded low byte. On the same x86_64 Linux runtime, the faulty packer differs on 130 input words per RGB lane. One covered plus eight padded copies makes 1,170 failing samples per RGB lane. The identity input's first mismatch is word 1,443 (`s` bits `3e23ff6c`): pinned 10,496, fault 10,240. The covered-only count is 130 per lane. Height is outside this RGB split-byte probe.

Applying the fault only on the padded branch produces 1,040 failures per RGB lane. Removing padded texels gives zero failures for this padded-only mutant. This reproduces the hard counterexample and the plate's split-byte counts. The model covers the RGB transfer and sample multiplicity; it does not exercise the native PNG writer.

With the plate removed, the probe checked all 72 RGB recipe scalars printed across the eight report records; the split-byte packer had zero mismatches. This is a bounded record-input check, not a reconstruction of every dabbing sample in the report's full schedule model. Height and the other packer mutants were not independently recomputed.

## Two unchanged records

I replayed records 1 and 2 from the report's SplitMix64 specification, printing every generator output word before comparing record data. Both generated rows match the report exactly. The complete eight-line record excerpt hashes to `fdab3d222d1bf8f8d846658c51ff995b28f33d698d2f020ae298cdd89ff8a1a2`, the report's stated digest. I also compared the first two exact lines in the report's Round 6 and Round 5 sections; they are byte-identical. Round 7 states that the eight records are unchanged from Round 6. I did not independently replay records 3–8 from their seeds.

## Probe

Probe source: `/home/ash/.cache/rb188-1213/probe/src/main.rs`, SHA-256 `5d3a5d81d9e78f1d031eba77064dce8f3e5bbaec269869715651ba405065b500`.

Records excerpt: `/home/ash/.cache/rb188-1213/records.tsv`, SHA-256 `fdab3d222d1bf8f8d846658c51ff995b28f33d698d2f020ae298cdd89ff8a1a2`.

Output: `/home/ash/.cache/rb188-1213/output.txt`, SHA-256 `092f906d529ef6da6b8a0ce9231da45cd04713ea9c5dfe6ca66b91cf3ef8e28d`.

Command, run from `plugins-home`:

```sh
TMPDIR=/home/ash/.cache/rb188-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb188-1213/target cargo +stable build --release --offline -j 3 --manifest-path /home/ash/.cache/rb188-1213/probe/Cargo.toml
/home/ash/.cache/rb188-1213/target/release/rb188-tc-review /home/ash/.cache/rb188-1213/records.tsv
```

Build completed in 0.68 s. Probe output (generator words are printed before any record comparison); record-field tabs are shown as `\t`:

```text
attempt 1 RNG words: 5a5cf640ed94bbd7 a94a912b648376c5 6be8815780f03666 32e305f02105c41b 6c194a696b0f83b8 40ad0b1ab12539fc 10293d159792b3ba 82747699a1086dab ff2b6434ef49b562 deb56d51c5bc2724 44204595c9fa927d f02fd3c4d2ca4b53 c420006fbd735898 21ef4d9fd8c7f80c aa1cd53e4050383f c87192062b78fc34 6727743c80c34818 7140df9c99f45901 76f5730592dbc545 5611614d1cc769c8 3f3b1303e29bd8d6 b1b235953e6b3cf4 5c29824b1b8c20ad 00306a5a30f9574d b009f5601e0efc3d 9d06b2d0237defad 94e890bf92e4d34d
record 1 generated: 54433137342d5031\t1\t47\t4\t3\t2\t1\t0\t5\t1\t1\t3e85475a\t3eea57eb\t3e2107b8\tbfd01893\t3f2950db\t3f32ec29\t2\t0\t3f41ac15\t3e28a761\t3f2accf7\t3fd61180\t3f5bb225\t3ed82667\t5\t1\t3f02c81d\t3f280d3d\t3ee2a3ad\t3e9d651b\t3f03d0e1\t3f52e0e3
record 1 exact match: true
attempt 2 RNG words: aa56bd9a6ea85b05 f2a050eb4b8faa60 20f22143f0a6da78 e3fbd74fc88cbcd6 4cd4338b5c9c9708 8c711452e1c122c6 4626610e485d1307 d721c381baaa658b 0da737ea63764f32 fbf6260435e1b04e a8c1df1beb56f29d 0c749e4c80368485 b126b8f865ff2b90 81b1db180416ce89 6e0c462a28ecb8ef 048fccdbbd2685f5 e8599bacfe397e1d 77de5909a4d4b8bf 31f47ca6aa68bae6 fc9e3aa8d1dd73a0 406020875075cad5 dadfcec58b89b7e1 06266fa371d1e67f f95608bc6fb4473e dcd9425c9929e221 10fa5a1bddaa9e4d fc5a9a2576cbcc4b 76a9e278ee3d09f6 5af12e493d673d29 16f33a0950e407b1 c686fcd60cfbb276 cd5975365a041997
record 2 generated: 54433137342d5032\t1\t45\t0\t5\t3\t4\t1\t2\t1\t0\t3e9f74ef\t3ef77caa\t3e277ccc\tbfeb99f6\t3f416a48\t3f1d4d1f\t2\t1\t3f4148ed\t3e700608\t3f170fe0\t3fdb3587\t3f6b8983\t3ea6ff5c\t6\t0\t3f06b485\t3f3fe77d\t3ec8eb25\t3eb98245\t3efdfdce\t3f54ad79
record 2 exact match: true
plate dimensions: 768x768; covered centres: 65536; padded texels: 524288; unique nearest centre per padded texel: true
word distribution: 65,536 distinct words x 1 covered + 8 padded = 589,824 samples per lane
observed per-word frequency check across RGB and Height lanes: true
split-byte full plate failures per RGB lane: [1170, 1170, 1170]
split-byte covered-only failures per RGB lane: [130, 130, 130]
padded-only split-byte failures per RGB lane: [1040, 1040, 1040]; covered-only ablation: [0, 0, 0]
first identity input word mismatch: Some((1443, "3e23ff6c", 10496, 10240))
split-byte record RGB parameter failures across 72 logged scalars from all eight records: 0
two-record exact replay: 2/2
```

## Limits

I did not run the native export, confirm the UV rasterization precondition, recompute Height packing, replay records 3–8, or reproduce the complete no-plate schedule from all derived dabbing samples. The checked counts and the two exact seed replays match the committed report. I found no concrete mismatch or infeasible case in the checked material.

Verdict TG174: accept 23a23eb2c530396f
