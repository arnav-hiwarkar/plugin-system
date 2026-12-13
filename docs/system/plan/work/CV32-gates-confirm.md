# CV32 · Pixel round 19 correctness · AE029 and PR071

13 December 2026 UTC. Reviewed the round-19 candidates at plugins-home `ee3e6ef12fea`.
`xtask joins docs --hash` printed `ddbad7eb8b945dba` for AE029 and `aa0eaa01db33d838` for PR071.
Both match their four manifest entries. The installed hashes are `3422376312644699` and
`872123ef68256186`. [AE029 row 30](PX19-pixel-round19/effectcraft.tsv#L30) ·
[PR071 row 71](PX19-pixel-round19/filmcraft.tsv#L71) · [PX19](PX19-pixel-round19/report.md)

**Fail on both rows.** CV31's 0.001 and binary16 keys fail the new fixed warm edit every time.
A host with an entry-cache key rounded to 0.0001 still passes eight independent draws with
probability about **0.588 on AE029 and 0.588 on PR071**. Its stale hit changes a compared plane
on a legal strength-only edit beyond the declared 2e-5 key-resolution residual. The deciding
rule is the amended X70 stop condition. [X70(2), (7) and stop condition](../README.md#L625)

## 1. Fail · key resolution between 2e-5 and 2e-4

**Paper model, measured.** Keep every other entry-key field and render from the exact requested
strength on a miss. Replace the stored strength word in the key with `round(f64(s)/w)`, where
`w` is the cell width in strength units. On a match use the primed plane. One affected entry
cache on one sink suffices, even if a runner chooses fresh pairs for each sink. Cold calls stay
exact. The 1,001 stored net strengths have a minimum gap of 0.000999987125 and distinct keys
at each tested width. The history walk, branches and third values use those grid strengths.
The free-strength plate requires no warm edit. The fixed warm pair,
0.5 → f32(0.5002), separates the keys for all three widths below. For the 0.0001 key the fixed
indices are 5000 and 5002. The runner records the actual lookup and first delivery. No clause
requires an exact strength word as a component of every observed lookup key. When there is no
collision, the observed delivery and its receipts can be correct. [CV31, §§3–5](CV31-gates-confirm.md#L49) ·
[PX19, changes and model](PX19-pixel-round19/report.md#L13) · [RN2 handoff](RN2-runner-contract.md#L34)

**Falsifier.** For `w=0.0001`, prime at f32(0.75), then edit only strength to f32(0.75004).
Those words are `3f400000` and `3f40029f`. Both keys are 7500 and the stored gap is
0.00003999471664429. Serving the primed plane produces maximum linear RGBA errors of
0.000040054321 on AE029 and 0.000066757202 on PR071. Both exceed the 1e-5 comparison
tolerance. The reference guest remains correct on every cold call. At 0.00005 and 0.00015 the
probe also finds legal collisions starting at 0.75, ending at words `3f400171` and
`3f4003ef`, at stored gaps of 0.000021994114 and 0.000060021877.

The probe sampled four million two-pair draws per row with f32 storage, endpoint reflection and
the legality retry. It counts a draw caught when either pair collides. For these widths every
admitted collision can change the bright clear-neighbour by more than 1e-5 linear. Its red gain
is approximately the strength gap on AE029 and 5/3 of the gap on PR071. With independent draws,
an estimated per-draw catch rate `c` gives eight-draw pass probability `(1-c)^8`. The last
column is a separate lower bound from the draw law, with every collision counted as a failure.

| Key cell width in strength units | AE029 draws caught of 4M | PR071 draws caught of 4M | AE029 eight-draw pass | PR071 eight-draw pass | Pass lower bound, both |
|---:|---:|---:|---:|---:|---:|
| 0.00005 | 73,412 | 73,298 | 0.86227 | 0.86247 | 0.60776 |
| **0.0001** | **257,247** | **257,077** | **0.58756** | **0.58777** | **0.25586** |
| 0.00015 | 446,593 | 447,084 | 0.38786 | 0.38744 | 0.10252 |

**Arithmetic.** In the continuous interior-cell approximation, for an offset magnitude `m<w`
the phase fraction sharing a key is `1-m/w`. Integrating from `L=2e-5` to `w` gives
per-pair catch `(w-L)^2/[2w(M-L)]` for `M=0.001`. That yields eight-draw pass
probabilities 0.86276, 0.58792 and 0.38782, close to the measured results. For the bound,
write `e=2^-25+1e-14` for the maximum rounding allowance and `q=(M-L)/2^24` for
one magnitude bin. A collision requires `m<=w+e`. Admission is certain for `m>L+e`.
At each priming value the conditional collision probability is therefore at most
`(w-L+e+q)/(M-L-e-q)`. Raising one minus that bound to the 16th power gives the last
column. The reflection changes the sign only. The finite f32 grid and the repeated draws
cannot move any of these lower bounds below 0.05 under the stated independent law.
[Cell stream and admission](PX19-pixel-round19/report.md#L61)

**Deciding clause.** [Range] explicitly declares a key uncredited if it merges *only* stored
strengths at most 2e-5 apart. The host above merges farther-apart words. The 0.0011 residual
governs a strength-only render fault confined to a narrow band on the cold plate. This host
can be wrong across [0,1] after a same-cell prime, including on the explicitly paired strength
edit with every other input held fixed. X71's unproved-pair residual does not cover that
witness. “Exposure only” describes the drawn checks for other merges. It supplies no
X70(2) input-band or key-resolution residual. PX19 itself places the 0.0001 example in that
exposure class and says keys merging words farther apart than 2e-5 are outside the
residual. The published PR071 replay catches this key once, in j=2. The AE029 replay
catches it zero times. Neither replay frequency determines the probability under eight
independent draws. [PX19, results and residual](PX19-pixel-round19/report.md#L28) ·
[X70](../README.md#L625) · [X71](../README.md#L668)

## 2. Pass for CV31's named controls · fail away from 0.5

**Measured.** Round-to-nearest 0.001, floor at thousandths and binary16 nearest-even and
truncation each merge the fixed pair. The stored gap is 0.0001999735832214 strength.
The cold-reference maximum differences are 0.000200271606 linear RGBA for AE029 and
0.000333309174 for PR071. Exact word keys separate the pair and serve the new result.
[Range] makes this comparison mandatory on every run. Without that pair, the two drawn
pairs alone give the binary16 keys a pass probability near 0.078 on each row. Thus CV31's
specific binary16 escape is closed by the fixed edit. The PR071 null now names the
0.01 and 0.005 grids, as AE029 does. A nearest key with dyadic width `2^-16` can also
serve the wrong plane, but its mergers fall below 2e-5 and are explicitly uncredited. It
passes the fixed and drawn edit test. [CV31 findings 5–6](CV31-gates-confirm.md#L25) ·
[PX19 fixed pair and null](PX19-pixel-round19/report.md#L13)

**Fail, measured and bounded.** A host can use exact strength words except in
[0.75,0.80), where it uses an independently tagged rounded 0.001 key. All net/history
ticks in the band have distinct keys. The fixed warm pair is outside that band. The legal
edit f32(0.775) → f32(0.7752) collides, with errors 0.000200271606 and 0.000333786011
linear RGBA. Four million draws caught it 191,143 times for AE029 and 191,787 times for
PR071. Eight-draw pass probabilities are 0.67589 and 0.67498. A collision requires the
first strength to land in the 0.05-wide band, so the chance that all 16 priming values
avoid it is at least 0.44012 on the specified grid. Neither [Range] residual covers
this stale result. X70's stop condition applies independently of finding 1.

## 3. Pass on paper · sink, tier and admission

- **Sink and tier scope.** The new [Range] clause says “on every sink and every cache
  tier of [Tiers]” and requires priming that tier alone. [Tiers] supplies isolated stores,
  a verified unchanged hit and sole-tier observation. Both CPU plan and Wasm kernel
  routes use the applicable preview, blocking CLI and queue trials. AE029 includes
  preview frame disk, preview layer disk and EXR channel disk on the applicable sinks.
  The disk write controls, drain and consumer observations remain required, with
  AE029's EXR channel RAM explicitly excluded. PR071 lists kit reuse, preview frame
  memory and sequence decode RAM. For a decode tier, identical source bytes can
  legitimately hit after a strength-only edit. The first rendered result must then
  reflect the new strength. For an effect-result tier, a cold fill after a genuine
  miss is valid, and a retry after delivering the stale plane fails. One invocation of
  the plate per route cannot satisfy the per-tier wording. This verifies the written
  obligations under X70(4) and X67(2). Disk fills remain unverified.
  [AE029](PX19-pixel-round19/effectcraft.tsv#L30) · [PR071](PX19-pixel-round19/filmcraft.tsv#L71)
- **Pinned seams.** EffectCraft `c365cc90aa69`, `crates/render/src/disk_cache.rs:860–888,890–898`
  exposes the disk cost setters and the measured rate update. Its
  `crates/export/src/pipeline.rs:323–337,385–398,577–580` connects job/queue layer
  cache ownership to the renderer. FilmCraft `05825bc05f5a`,
  `crates/ui-egui/src/frames.rs:60–72,804–810` defines the preview frame key and RAM
  store, and `crates/media/src/sequence.rs:221–231` reuses source frames by index and
  decode level. For the held Coverage v1 workflow the supplied pixels reach the
  `raster.effect` guest with permission family none. Compare the first preview or
  export plane to the independent cold effect reference. The bypass null leaves
  the bright clear neighbour dark.
  [SDK raster operation](../../sdk.md#L80) · [CV30 source trace](CV30-gates-confirm.md#L105)
- **Admission.** [Range] holds `a` fixed, reflects `d` at endpoints and retries `d`
  only if the stored words are within 2e-5. It declares no other filter. The
  independent cell stream reads neither candidate results nor catalogue values.
  The separate main-fixture predicates and the two unadmitted free strengths
  keep their round-18 roles. I reproduced all 64 stored words of the 32 published
  pairs, with no retries. Each pair changes the reference by more than 2e-5
  linear RGBA on the ramp. The minima were 0.000184059143 for AE029 and
  0.000099182129 for PR071. The published pairs pass the X67(1) margin. The
  new admission meets X70(7) without filtering out fine-key escapes.
  [PX19 replay](PX19-pixel-round19/report.md#L61) · [X67 and X70](../README.md#L506)

## 4. Pass · inherited closures within their declared scope

**Measured and inherited.** For each study the probe found one changed row and one
changed column. Removing the [Range] insert and undoing the null edit recovers round
18 byte for byte. The fixed ramp independently reproduces the AX3 near-grid snap
(400 of 1,001 kills) and AX4 cap and holds (500, 101 and 499 kills). Lower and upper
endpoint faults each fail at one fixed value. The maximum grid gap is 0.001000046730
strength, below the stated 0.0011 cutoff. PR071's deleted binary16 exclusion in [9,10]
stays deleted. The fixed/free strength controls and their distinction from cache-key
tests stand as in CV30. `sha256sum` confirmed the PX18 catalogue file's SHA-256,
`3d1656a8640499faa883e170e0fe7f0120bd4f6d9d96a1a6477da8f4fd79cd82`.
[AX3](AX3-carveout-check.md) · [AX4](AX4-escape-confirm.md) ·
[CV30 fixed and free tests](CV30-gates-confirm.md#L11)

**Pass by diff and prior reviews.** PR071's [Walk] still issues native single-step
Undo/Redo and compares first delivery on its ordered pairs and forks. AE029 keeps
[Walk], [Branches], [Cursor] and [Switch] for equal-class siblings, counted
history, both address modes and active continuations. The per-pose translations,
EffectCraft tile and border products, packed and pre-pack comparisons, writer
checks and same-stamp rewrite controls are unchanged. PX19 records 848 inherited
catalogue checks. The unchanged clauses carry the earlier confirmation results.
[CV26](CV26-gates-confirm.md) · [CV27](CV27-gates-confirm.md) ·
[CV28](CV28-gates-confirm.md) · [CV29](CV29-gates-confirm.md) ·
[CV30 inherited closures](CV30-gates-confirm.md#L129) · [PX19 regression](PX19-pixel-round19/report.md#L105)

## Reproduction and limits

Independent, dependency-free Rust 1.99.1, using the committed row and report files.
The source and log are under `~/.cache/cv32-1213/`. The replay seeds are the
reported row seeds xor `0x2000000000000000`. Simulation uses `0x19c00001` for
AE029 and `0x19c00000` for PR071, continuing each stream across the four million
draws. Only the two cell pairs consume that stream per draw, including any legality
retries. The log prints each replay draw's words and reference changes.

```sh
cd ~/.cache/cv32-1213
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --release --offline -j 3 -- \
  /home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work
```

The command exited 0. Source SHA-256 `daa6b119ccf22d3191f820fbfd1b16e7e91b86ec6f5e1004146a203f40a95660`.
Log SHA-256 `bb3a1885824cf36b7f33f941ea8f63cb56f334d3bef5bd851a300c963f1c039e`.
The probe independently checked the changed cells and the round-19 pair and key
arithmetic, plus the inherited ramp counts. Full-fixture, format, history and
catalogue executions rely on the cited prior reports. Live apps, guests, sinks,
disk fills, X69 mediation and E/F delivery credit remain unverified by this review.

Verdict AE029: reject ddbad7eb8b945dba
Verdict PR071: reject aa0eaa01db33d838
