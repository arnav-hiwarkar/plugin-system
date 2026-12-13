# RB110 · AniCraft AC116 round 5 (recomputation)

**Reviewer RB110 (Opus Medium), 13 December 2026, 20:48–20:53 UTC (`date -u`).** This is a bounded recomputation of AC116 round 5 (writer P13e), not the correctness review. The candidate is [P13-anicraft-gates/anicraft.tsv](P13-anicraft-gates/anicraft.tsv). `xtask joins docs --hash anicraft AC116 docs/system/plan/work/P13-anicraft-gates` prints `95dca5d03e4b446a`, which matches the [gate manifest](P13-anicraft-gates/gates-anicraft.tsv).

I read the row first and built my own probe from the row and the pinned source. Only then did I read [report.md](P13-anicraft-gates/report.md) "Round 5". I did not open `~/.cache/p13e-1213/`.

## Source

- plugins-anicraft `3466648aa806`, `crates/engine/src/anim.rs` (SHA-256 `c1d4ff63…2f74`). `fps_ratio` (lines 77–88) and `gcd` (90–95) are copied verbatim into the probe. `start_ms` (99–102) is copied too. It rounds half up, and `apng_delays` (106–131) uses milliseconds only when `p > 65,535` (`u16::try_from(p)` fails). **Source.**
- Tick oracle: N = 705,600,000 × k × q in u128. Divide by p and round half to even on `2r = p`. **Measured.**

## Probe

The probe lives under `~/.cache/rb110-1213/probe/` and has no dependencies. Files: `src/main.rs` SHA-256 `392cefce40a566692bad3ce76038210b81fd8b2badc95a1f31f351466181a725` and `src/gen.rs` SHA-256 `7803cbdd05d714415a255b12c0efcb8435ca060490252e5e33daaf895826493c`. `gen.rs` holds a hand-written SHA-256 and the report's generator.

Build and run:

```text
export TMPDIR=~/.cache/rb110-1213/tmp CARGO_TARGET_DIR=~/.cache/rb110-1213/target
cd ~/.cache/rb110-1213/probe && cargo build -q -j 3 --offline --release
B=~/.cache/rb110-1213/target/release/rb110probe
$B; $B plate row; $B plate wide; $B plate round4; $B draws
```

Each run takes about 1 s. The outputs are saved under `~/.cache/rb110-1213/out-*.txt`.

My plate enumeration does not copy the report's wording. I enumerate every p that is a multiple of 1,024 up to 240 × 1,001. For each p I take q from ceil(p/240) to 1,001 with gcd 1, and I keep a ratio only if some k in 1 to 36 has `2r = p`. Then I scan the stored-f32 envelope through the pinned `fps_ratio`. I ran this twice: once with the report's envelope (±2·10⁻⁶ relative, ±0.000501 fps when q divides 1,000, plus one encoding at each end) and once with that envelope doubled (`wide`). For APNG I use p | 2000k (p and q are reduced), with p from 65,536 to 240,240, q coprime and 2000kq/p odd. Each candidate then goes through the same reachability scan.

## Results (measured)

### 1. Cached-period host at 129.47127 fps, frame 11

```text
bits 0x430178a5 fps 129.471267700 ratio (11264, 87)
frame11 exact 59948437 rem 5632/11264 even 59948438 up 59948438 down 59948437 cached_ratio_period 59948437 cached_f32_period 59948436
```

The exact value is 59,948,437.5 ticks. Half to even gives **59,948,438**, matching the row. A cached binary64 period `f64(705600000·q)/f64(p)`, multiplied by k and rounded half to even, gives **59,948,437**, matching the row and RB81. **Reproduces.** A period taken from the stored f32 directly gives 59,948,436, which would also fail the control.

The other two first-delivery controls also reproduce. `0x43124925` maps to 1024/7, and at k = 35 the answer is 168,820,312 (half up gives 313). `0x42c04934` maps to 64512/671, and at k = 35 the answer is 256,867,188 (half down gives 187).

### 2. Hard counterexample: `0x430f2ab9`

```text
bits 0x430f2ab9 fps 143.166885376 ratio (66000, 461)
apng 66000/461 end33 exact 15213000/66000 ms = 230.5 pinned start_ms 231 half_even 230 half_down 230 prior start_ms(32) 224
nearest f32 to 66000/461: bits 0x430f2ac2 value 143.167022705 ratio (47961, 335)
f32 bits near 66000/461 that map to it: ["0x430f2ab9"] of 21 scanned
```

The pinned `fps_ratio` returns **66000/461** for `0x430f2ab9`. The nearest f32 to 66000/461 is `0x430f2ac2`, and it returns a different ratio, **47961/335**, because the smaller denominator 335 passes the tolerance first. In the ±1.1·10⁻⁶ window, `0x430f2ab9` is the only encoding that reaches 66000/461. End 33 is exactly 230.5 ms. The pin gives 231 ms, and half even and half down both give 230 ms. The prior start is 224 ms. **Reproduces.**

### 3. APNG end ties (all 13, not only three)

```text
apng millisecond end ties: 13
  0x434c558c 66000/323 end 33 up 162 even 162 down 161 pin 162
  0x430f2ab9 66000/461 end 33 up 231 even 230 down 230 pin 231
  0x4301aa88 66000/509 end 33 up 255 even 254 down 254 pin 255
  0x43552a96 68000/319 end 34 up 160 even 160 down 159 pin 160
  0x43464023 68000/343 end 34 up 172 even 172 down 171 pin 172
  0x43394932 68000/367 end 34 up 184 even 184 down 183 pin 184
  0x431f401c 68000/427 end 34 up 214 even 214 down 213 pin 214
  0x43197fc0 68000/443 end 34 up 222 even 222 down 221 pin 222
  0x433baad9 70000/373 end 35 up 187 even 186 down 186 pin 187
  0x4312c019 70000/477 end 35 up 239 even 238 down 238 pin 239
  0x42f8aae8 70000/563 end 35 up 282 even 282 down 281 pin 282
  0x42b2ccb7 70000/783 end 35 up 392 even 392 down 391 pin 392
  0x432e557f 72000/413 end 36 up 207 even 206 down 206 pin 207
```

All 13 rows match the report table exactly: bits, ratio, end, and the half-up, half-even and half-down values. The pinned `start_ms` equals half up in every row. Half even differs from the pin in 5 rows and half down in all 13. Both counts match the report's "five of 13" and "all 13". **Reproduces.**

### 4. Tick-oracle counts

```text
mode row: ratios 4133 tied_ratios 4133 tied_pairs_1_36 40262 renderable_1_35 39716 buckets 7615
cached period: fails 26 renderable ties, 26 bucket representatives, 26 (ratio,k 0..36) checks in all
```

The probe finds **4,133** reachable ratios, **40,262** tied pairs through k = 36, **39,716** renderable pairs at k = 1 to 35 and **7,615** (ratio, parity of the lower integer) buckets. One scalar check per bucket gives the 7,615 count. The cached period fails 26 renderable ties, and all 26 are bucket representatives. Every figure matches the row and report. The doubled envelope gives identical counts, so the report's envelope loses no reachable ratio here. **Reproduces.**

I also checked the report's parity argument against the arithmetic. At a tie, half up differs from half even exactly when the lower integer is even, and half down differs exactly when it is odd. So a wrong constant direction, or a correct prefix followed by a fixed fallback, shows at the largest tied index of the affected parity bucket. The report states the limit itself: independent fallback directions per ratio and parity are not covered. **Paper; consistent.**

### 5. Falsifiable test: round 4 rate set

```text
round4 rate set size 31
mode round4: ratios 31 tied_ratios 1 tied_pairs_1_36 18 renderable_1_35 18 buckets 2
cached period: fails 0 renderable ties, 0 bucket representatives, 0 (ratio,k 0..36) checks in all
apng millisecond end ties: 0
TEST cached-period host detected: false
exit=1
```

The round 4 set has 31 rates: the baseline pool, the edit extras, the fixed list and 40.96 fps. On that set the cached-period host differs at no rate and frame from 0 to 36, and there are no APNG millisecond ties, so the probe exits 1. On the row's plate it detects the host 26 times and exits 0. This matches RB81's 31-rate, zero-difference finding. **Measured.**

### 6. Two draws replayed from the report's generator

I implemented Round 5 generator steps 1–4 and the step 5 stream-seed hash from the report text alone. For candidate seeds 6479 and 19638 I printed every input value and every derived value:

- placement seed, K₁, K₂, length, barrier;
- a₀/a₁/a₂, fps and ratio, rate, variation;
- every tick and boil step;
- the stream seed;
- the walk order, all walk values and all third values.

Every printed value equals the report transcript (lines 119–138), for example `0x6137c3e96be89f75`, stream `0xbe1233f0` and walk order `["translate-k0", "ease", …]` for 6479, and `0xd99c5cd105ef63a6`, stream `0x1fb03458` for 19638. Output SHA-256 `57ddce64…2939`. **Reproduces.**

## Findings

None. Every figure I checked reproduces, and I found nothing that makes the row wrong, unreplayable or infeasible. One note: the plate's lowest witness for 11264/87 is `0x4301789d`, while the first-delivery control uses `0x430178a5`. Both encodings map to 11264/87 through the pin, so they are the same clock input. The report says aliases are one input.

## Limits (not checked)

- Admission (steps 1–7). I did not replay rejection counts ("admitted after 5,267 tries"), smallest admitted changes, sensitivity controls or the 512-mask walk. The two draws are checked as input and derived-value regeneration only.
- Geometry: the contour oracle, anchor offsets (such as anchor 0 → (−10.161047, 6.782328)), the 40.96 fps geometry deltas (9.095582 and 13.342139 units) and the pixel tolerances.
- The other six draws.
- Runner observables (`obs.handoff@1`, `obs.first_delivery@1`, `obs.file_fields@1`, `obs.delivered_plane@1`), RN2 #25 custody and the proposed slot. These are runner or host obligations, not recomputable here.
- Identity, delete-Undo, copy identity, the 144 history first deliveries, the placement and reorder clauses, and the X71/X67/MX3 rule conformance.
- The APNG merged-hold delay layouts through `apng_delays`. I checked the end sums only.

Verdict AC116: accept 95dca5d03e4b446a
