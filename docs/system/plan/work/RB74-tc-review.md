# RB74 · Recomputation of TG174 round 2 fixed values

Reviewer: RB74. Date: 13 December 2026, 20:00 UTC. Row: `texturecraft.tsv` line 95 (`TG174`), hash `4c8fabdc97902290`, gate TC-S1.

## Question

Do the row's new fixed values reproduce from the row text alone?

## Scope

I recomputed the arithmetic only. I checked:

- case 1 coverage, red and Height words at k=-1 and k=0, and the padded red words at x=207 and x=48;
- case 3 green words at x=47, 207, 48 and 208;
- the faint marks at flow 2/65,535 and 128/65,535 (coverage, RGB, Height, PNG RGB and viewport codes);
- the tie samples named in the held text;
- the two f16 Height marks (words 24 and 65,511) and the red word 886 PNG tie;
- the 4,096 `srgb_lut` entries for exact ties.

I did not check Undo, Redo, history, the held battery, the runner observables or the PNG reimport. Those need a runner, and this review did not run one.

## Source checks

- `to_u16` at `plugins-texturecraft@9db7c11ba5a5` `crates/texel/src/tile.rs:225–247` is `(v.clamp(0.0, 1.0) * 65535.0 + 0.5) as u16`. This matches the row's `Q(t)`. Read with `git --no-lazy-fetch show 9db7c11ba5a5:crates/texel/src/tile.rs`.
- `from_u16` is `v as f32 * (1.0 / 65535.0)`. `from_u16_signed` is `from_u16(v) * 2.0 - 1.0`. Same file. Both match the row.
- I did not read `srgb_lut`, the PNG writer or the viewport pack in the app. I used the row's definitions for them.
- I did not read `docs/system/plan/work/P15-texturecraft-gates/report.md` until after I wrote my probe. I read its Round 2 section only after that.

## Probe

Probe source: `/home/ash/.cache/rb74-1213/src/main.rs`. It has no dependencies, no code comments and no `unsafe`. It uses binary32 (`f32`) throughout, as the row names. `f16` packing uses round-to-nearest-even on `f64`. The `srgb_lut` and sRGB encoding use `f32::powf`.

Build (rustc 1.99.1 on this host, since no cargo is needed for a single file; `TMPDIR` and output inside `~/.cache/rb74-1213/`):

```
export TMPDIR=$HOME/.cache/rb74-1213/tmp
rustc --edition 2021 -O -C codegen-units=1 -C debuginfo=0 src/main.rs -o target/rb74probe
./target/rb74probe; echo EXIT=$?
```

The probe prints each value, the row's value and `ok` or `MISMATCH`. It exits 1 on any mismatch.

### Output

```
== Case 1: e=1, f=1, m=0.5, C=(0.75,0.5,0.25), h=1.5 mm (hits k=-12..1, 14 hits)
k=-1 coverage word Q(f*mask)                                       computed=32768                    row=32768                    ok
k=-1 red word Q(a*0.75)                                            computed=24576                    row=24576                    ok
k=-1 Height word Q(0.5+a*h/4)                                      computed=45056                    row=45056                    ok
k=0 coverage word Q(f*mask)                                        computed=65535                    row=65535                    ok
k=0 red word Q(a*0.75)                                             computed=49151                    row=49151                    ok
k=0 Height word Q(0.5+a*h/4)                                       computed=57343                    row=57343                    ok
  arithmetic k=0 red: 0.75*65535 = 49151.2500 ; +0.5 = 49151.7500 ; trunc = 49151
  arithmetic k=-1 red: a=from_u16(32768)=0.5000076294 ; a*0.75*65535 = 24576.0000 ; +0.5 trunc = 24576
  arithmetic k=-1 height: 0.5+a*1.5/4 = 0.6875028610 ; *65535+0.5 = 45056.000000 ; trunc = 45056
case 3 green 0.25 at k=0 (x=208)                                   computed=16384                    row=16384                    ok
case 3 green 0.25 at k=-1 (x=47)                                   computed=8192                     row=8192                     ok
case 3 green 0.5 at k=-1 (x=47)                                    computed=16384                    row=16384                    ok
case 3 green 0.5 at k=0 (x=208)                                    computed=32768                    row=32768                    ok
== Faint marks at flow 2/65535 and 128/65535 (white, h=0)
flow 2/65535 coverage word                                         computed=2                        row=2                        ok
flow 2/65535 RGB word                                              computed=2                        row=2                        ok
flow 2/65535 Height word                                           computed=32768                    row=32768                    ok
flow 2/65535 PNG RGB word                                          computed=26                       row=26                       ok
flow 2/65535 viewport code                                         computed=0                        row=0                        ok
flow 128/65535 coverage word                                       computed=128                      row=128                      ok
flow 128/65535 RGB word                                            computed=128                      row=128                      ok
flow 128/65535 Height word                                         computed=32768                    row=32768                    ok
flow 128/65535 PNG RGB word                                        computed=1654                     row=1654                     ok
flow 128/65535 viewport code                                       computed=7                        row=7                        ok
== Tie samples
flow 0x3e800180 times 65535 (binary32)                             computed=16384.5                  row=16384.5                  ok
flow 0x3e800180 coverage word Q (half-up)                          computed=16385                    row=16385                    ok
h=0 Height pre-truncation 0.5*65535 (binary32)                     computed=32767.5                  row=32767.5                  ok
h=0 Height word                                                    computed=32768                    row=32768                    ok
h=-1.998535 mm Height word                                         computed=24                       row=24                       ok
h=+1.998535 mm Height word                                         computed=65511                    row=65511                    ok
  binary32 signed of word 24 = -0.999267578125 ; of word 65511 = 0.999267578125
  exact tie between binary16 neighbours = 0.999267578125 (= 4093/4096)
viewport Height lane word 24 (f16 ties to even)                    computed=-0.99902344              row=-0.99902344              ok
viewport Height lane word 65511 (f16 ties to even)                 computed=0.99902344               row=0.99902344               ok
red word 886 encoded *65535 (binary32 pre-quantize)                computed=7902.5                   row=7902.5                   ok
red word 886 PNG word                                              computed=7903                     row=7903                     ok
== Marks at (-1,12),(0,16): RGB=(2,32,0)/65535, h=17/65535 mm
red word                                                           computed=2                        row=2                        ok
green word                                                         computed=32                       row=32                       ok
Height word h=17/65535 mm                                          computed=32772                    row=32772                    ok
viewport green code of word 32                                     computed=2                        row=2                        ok
== Viewport sRGB LUT tie check (4096 entries)
  closest LUT pre-value fraction to .5 code = 1.526e-5
exact LUT tie present (fraction exactly 0.5)                       computed=false                    row=false                    ok
RESULT: all checks match the row
EXIT=0
```

Every row value reproduces under the binary32 reading the row names. The probe exits 0.

### Sensitivity checks (separate scratch programs, same directory)

The red word 886 sample is a tie only in one binary32 path. I checked the same tie under other readings of the stated conversion `T(c)=1.055*c^(1/2.4)-0.055`:

```
f32 exp, f32 powf                  T*65535 = 7902.500000000 -> PNG 7903
exact exp, powf in f64 then f32    T*65535 = 7902.499023438 -> PNG 7902
f32 exp, powf in f64 then f32      T*65535 = 7902.500000000 -> PNG 7903
all f64 from the f32 word          T*65535 = 7902.499859257 -> PNG 7902
all f64 from exact 886/65535       T*65535 = 7902.499695232 -> PNG 7902
```

Neighbouring binary32 values of `T` also flip the word. One ulp below gives 7902.4995 and PNG 7902. One ulp above gives 7903.

The Height boundary at k=-1 also sits on an integer exactly (45056.000000). I tried a fused multiply-add form. It also gives 45056. The reading does not change that word.

## Hard counterexample: is 49,151 from the row's arithmetic?

Yes. The row's arithmetic for the red word at k=0 (x=208, and its mate x=48) is:

- `Q(0.75) = trunc(0.75 × 65535 + 0.5) = trunc(49151.25 + 0.5) = trunc(49151.75) = 49151`.

Floor, round-half-up and round-to-nearest all give 49151 here, so the value does not depend on which of these is meant. Only a ceiling, or a scale of 65536, would give 49152. The row does not use either.

The same check for k=-1 gives `trunc(24576.0 + 0.5) = 24576`. The Height words are 45056 and 57343, as stated.

## Findings

### F1 · The red word 886 tie is not a true tie (important)

The row says `Word 886 converts to 7,902.5 and must write 7,903`, and that the PNG check is exact with no tolerance. Under the exact conversion `T(c)=1.055*c^(1/2.4)-0.055`, `T(886/65535)*65535 = 7902.4997`, which writes 7902. The 7903 result needs one binary32 path, where the exponent `1/2.4` is first rounded to binary32 and then `powf` returns the nearest binary32 value. A host that uses the exact exponent, or evaluates `T` in f64, writes 7902. A host with a `powf` one ulp off in either direction also gets 7902 or 7903.

So a correct host can fail this sample, and a second correct host can pass it. An exact-compare sample must have one answer for every correct host. This one does not, so the seed is infeasible as written. Name the exponent as a pinned binary32 constant, or pick a red word whose exact pre-quantize value is at least 1e-3 away from a half.

### F2 · The f16 "tie" at ±0.99926758 is an f32 artifact (minor)

The row says the signed values `-0.99926758` and `0.99926758` lie halfway between binary16 neighbours. In binary32 they round to exactly 4093/4096, the midpoint. In exact arithmetic `65487/65535` is about 1.1e-8 below that midpoint. The expected pack `-0.9990234375` holds under both readings. The claim that half-away gives one quantum more holds only in binary32. It is a weaker test than the row says. This does not make the sample infeasible.

### F3 · The rest reproduces (no finding)

All other fixed values in the list above match. The tie at flow `0x3e800180` gives 16,385. The h=0 Height tie gives 32,768. The faint marks give coverage 2 and 128, RGB 2 and 128, PNG words 26 and 1,654, and viewport codes 0 and 7. The srgb_lut has no exact tie. Its closest entry is 1.526e-5 codes from a half, which matches the row's 1.5e-5.

### Not verified

- Undo, Redo, direction-only replacement, the six-class battery and the walk values.
- Padding admission and the other held cases.
- The count of 12 viewport Height ties, and the count of 253 PNG colour ties, in the report's tie table. Both are unverified.
- The PNG Height closest value of 0.496 codes from a half. Unverified.
- The runner observables `obs.*@1`. These cannot run without the app and runner.
- Any claim about GPU or wgpu output. The row does not credit GPU execution.

## Verdict

The arithmetic reproduces, and no row value is wrong under its own binary32 reading. But the red word 886 sample is an exact-compare oracle that a correct host can fail under the stated conversion, so the seed is not feasible as written.

Verdict TG174: reject 4c8fabdc97902290
