# RB132 · TextureCraft TG174 recomputation

2026-12-13 21:34 UTC

## Result

The requested recomputations reproduce from TG174’s row, the pinned arithmetic, and the committed Round 5 report. The join hash command prints `84f313be8fb7a933`.

The row-derived schedule gives 25,920 ordered endpoint sequences. Thirty-two of its 90 ordered endpoint pairs cross the `-1/0` chart boundary, giving 9,216 sequences that change the touched chart set. Thirty ordered distinct class pairs across six states, two directions, three sinks, and eight records give 8,640 two-step histories. The guest-value plates give 135 sink plates and 4,158 dabs. These calculations match report.md lines 23–25 and its Round 4 endpoint accounting at line 164.

My SplitMix64 probe regenerated draw 6, seed `54433137342d5036`, attempt 1, at y=47, with order `[3, 0, 4, 2, 1, 5]`. It reproduced all three recipes’ binary32 fields and directions from report.md lines 101–129. They decode to the report’s Height, endpoint, flow, RGB, direction, mask walk. Draw 1 also reproduced as a second record check.

The current rule admits draw 6 if the remaining reference checks pass. The report records those checks as passing with no redraws. Restoring the Round 4 reduced-precision condition rejects this same attempt: the probe’s binary Height binary16 cube comparison has a maximum change of exactly two stored codes, while the old condition requires strictly more than two. This matches the Round 5 change and the reported Round 4 reason, “rounding witness absent in height-mm” (report.md lines 13, 21–23, 63–99, 229–230).

The probe applied each of the 13 rounding guests to all eight generated records, using the three recipes and the six listed binary covering states. Each guest changed at least one compared stored word by more than one code in all eight records. Draw 6 and draw 1 both show the same result. In the fixed-mark ablation, RGB binary16 changed the sampled output by at most one code, and the three mask roundings changed no sampled word. That matches the report’s finding that the drawn control is needed for those four guests (lines 29–52).

The arithmetic follows the row and pinned TextureCraft source: `to_u16` clamps, multiplies by 65,535, adds 0.5 and truncates; `from_u16` divides by 65,535. I read these at `plugins-texturecraft@9db7c11ba5a5`, `crates/texel/src/tile.rs:225–247`. The pinned `linear_to_srgb` and LUT definitions are at `crates/texel/src/lib.rs:20–43`. The row defines the paint words as `Q(a*C)`, `Q(0.5+a*h/4)` and `Q(flow*mask)`, with `a` decoded from the coverage word.

## Probe

Scratch source: `/home/ash/.cache/rb132-1213/src/main.rs`  
SHA-256: `c1799b521d83717d5e480d06c7f2fb03be371453a1a25c1b9dd27ef0c4e73eb8`

Command:

```text
TMPDIR=/home/ash/.cache/rb132-1213/tmp cargo run --manifest-path /home/ash/.cache/rb132-1213/Cargo.toml --offline -j 3 --target-dir /home/ash/.cache/rb132-1213/target
```

Output:

```text
ordered_endpoint_pairs=90
changing_chart_pairs=32
endpoint_sequences=25920
endpoint_sequences_changing_chart=9216
two_step_history_sequences=8640
plates=135
dabs=4158
binary16_fixed_samples=[0.75, 0.5, 0.25, 1.5, 0.72, 0.65]
binary16_fixed_roundtrip_changes=2
projected_binary_pair_count=4
draw_replay_and_rounding_controls:
draw=1 seed=54433137342d5031 attempt=1 y=47 order=[4, 3, 2, 1, 0, 5]
state=0 e=1 reverse=true rgb=3e85475a,3eea57eb,3e2107b8 h=bfd01893 flow=3f2950db mask=3f32ec29
state=1 e=2 reverse=false rgb=3f41ac15,3e28a761,3f2accf7 h=3fd61180 flow=3f5bb225 mask=3ed82667
state=2 e=5 reverse=true rgb=3f02c81d,3f280d3d,3ee2a3ad h=3e9d651b flow=3f03d0e1 mask=3f52e0e3
draw=1 fault=rgb binary16_max_code_delta=5 grid_0.01_max_code_delta=111 grid_0.005_max_code_delta=69
draw=1 fault=height binary16_max_code_delta=2 grid_0.01_max_code_delta=32 grid_0.005_max_code_delta=17
draw=1 fault=flow binary16_max_code_delta=12 grid_0.01_max_code_delta=265 grid_0.005_max_code_delta=64
draw=1 fault=flow_binary16_when_mask_above_0.5 max_code_delta=12
draw=1 fault=mask binary16_max_code_delta=8 grid_0.01_max_code_delta=127 grid_0.005_max_code_delta=122
draw=1 six_covering_states fault=rgb binary16_max_code_delta=8 grid_0.01_max_code_delta=185 grid_0.005_max_code_delta=86
draw=1 six_covering_states fault=height binary16_max_code_delta=5 grid_0.01_max_code_delta=32 grid_0.005_max_code_delta=23
draw=1 six_covering_states fault=flow binary16_max_code_delta=11 grid_0.01_max_code_delta=83 grid_0.005_max_code_delta=83
draw=1 six_covering_states fault=mask binary16_max_code_delta=10 grid_0.01_max_code_delta=122 grid_0.005_max_code_delta=122
draw=6 seed=54433137342d5036 attempt=1 y=47 order=[3, 0, 4, 2, 1, 5]
state=0 e=1 reverse=false rgb=3e87f2c3,3ee71759,3e5517a4 h=bfcebe2f flow=3f2d5a5c mask=3f2413fd
state=1 e=2 reverse=true rgb=3f41758e,3e30b4e1,3f2846fa h=3feb9abf flow=3f59d580 mask=3ebe7664
state=2 e=6 reverse=false rgb=3f0ca70d,3f31e796,3edb43fa h=3eca2b9d flow=3ef979c0 mask=3f63fc87
draw=6 fault=rgb binary16_max_code_delta=4 grid_0.01_max_code_delta=141 grid_0.005_max_code_delta=54
draw=6 fault=height binary16_max_code_delta=1 grid_0.01_max_code_delta=35 grid_0.005_max_code_delta=3
draw=6 fault=flow binary16_max_code_delta=4 grid_0.01_max_code_delta=160 grid_0.005_max_code_delta=132
draw=6 fault=flow_binary16_when_mask_above_0.5 max_code_delta=4
draw=6 fault=mask binary16_max_code_delta=8 grid_0.01_max_code_delta=111 grid_0.005_max_code_delta=111
draw=6 six_covering_states fault=rgb binary16_max_code_delta=6 grid_0.01_max_code_delta=154 grid_0.005_max_code_delta=87
draw=6 six_covering_states fault=height binary16_max_code_delta=2 grid_0.01_max_code_delta=34 grid_0.005_max_code_delta=6
draw=6 six_covering_states fault=flow binary16_max_code_delta=7 grid_0.01_max_code_delta=119 grid_0.005_max_code_delta=91
draw=6 six_covering_states fault=mask binary16_max_code_delta=10 grid_0.01_max_code_delta=111 grid_0.005_max_code_delta=111
draw=6 round4_height_binary16_binary_cube_max_code_delta=2; required_greater_than=2; witness=false
draw=6 selector_round5_admitted=true selector_round4_admitted=false
fixed_guest_ablation_rgb_binary16_max_code_delta=1
fixed_guest_ablation_mask_binary16_max_code_delta=0
fixed_guest_ablation_mask_0.01_max_code_delta=0
fixed_guest_ablation_mask_0.005_max_code_delta=0
rounding_guest_record_failures=[8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8]
```

The failure-count vector follows this order: RGB binary16/0.01/0.005; Height binary16/0.01/0.005; flow binary16/0.01/0.005; mask binary16/0.01/0.005; gated flow binary16. Each entry counts records with a sampled change greater than one code.

## Limits

This probe independently recomputes the endpoint/history/plate counts, regenerates the two printed draw records, checks the round 4 Height witness, and checks rounding effects over the row’s recipe and covering-state samples. It does not independently rerun the full 28,224-transition admission matrix, all native history and cache sequences, the 20,000-attempt escape estimates, or X69’s live app routes. Those checks remain paper-model results in the committed report. The report itself marks the live viewport, bake, export, and reimport routes as owed. I found no mismatch, unreplayable draw, or infeasible case in the requested recomputations.

Verdict TG174: accept 84f313be8fb7a933
