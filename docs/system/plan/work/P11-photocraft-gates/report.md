# P11 · PhotoCraft scratch repair

## Round 8 · 13 December 2026 UTC

**Paper · P5/PC-R1.** [PC035](photocraft.tsv#L34) now hashes to `058e9b93f51f9e7b`.
The [manifest](gates-photocraft.tsv#L2) requests RB154 for correctness and
RB155 for recomputation. [RB138](../RB138-pc-review.md) found two wrong
guests whose active reads missed entire colour bands. V bypasses the guest.
The new fixed case N supplies those values to an active guest in both entries.
It leaves H admission, the walk, Q, T, V and all earlier controls intact.
The status remains `paper+converted`.

**Measured in a model.** The reference passed all eight draws at identity
and transpose. N caught both wrong guests in each replay. Removing only N
let both pass again. Every previous figure reproduced by RB138 and
[RB139](../RB139-pc-review.md) stays unchanged. The new measurements below
describe a separate input. No app or Wasm guest ran.

### N · straight reads at active centres

**Paper.** Use H’s 264×264 px linear sRGB F32 setup. Pixel (0,0) is top left.
Start with opaque black and S zero. Keep M full except code 128 at (0,0).
Use full K and opacity 1 on L. Sort the 49 exact values k/32 for integer
k=−8…40 and the additional f32 word `3ecccccd` (0.4 rounded nearest-even)
into A[0…49]. Independently index centre and common donor. For every
channel c, centre index u and donor index w, set

```text
j = 2500c + 50u + w
x = 1 + 3(j mod 88)
y = 1 + 3 floor(j/88)
```

At (x,y) write A[u] in channel c and S code 210. Write A[w] in that channel
at the four axial neighbours. Retain alpha 1, other channels zero and S zero
at donors. The 88×88 possible sites fit the one-pixel reach. Pitch 3 px
keeps the 7,500 crosses disjoint. No tap uses (0,0). Repeat from fresh
copies with all planes transposed. This is a value test at fixed geometry.

| Channel | j inclusive | Centre values | Four equal donor values | δ straight | Entry and guest factor t at every centre | Sinks |
|---|---:|---|---|---:|---|---|
| R | 0…2499 | A[0…49] | A[0…49] independently | 0.032 | D at s, L at sS | Preview and flat TIFF |
| G | 2500…4999 | A[0…49] | A[0…49] independently | 0.032 | D at s, L at sS | Preview and flat TIFF |
| B | 5000…7499 | A[0…49] | A[0…49] independently | 0.032 | D at s, L at sS | Preview and flat TIFF |

For each admitted draw, repeat the full plate at each of
[Q’s 122 strength words](#exact-parameter-words). Run the two entries
separately on each sink at each orientation. This gives 976 fresh requests
per draw. The plate uses no random words. At every centre S=f32(210/255)
(`3f52d2d3`). Elsewhere t=0. Each pair below gives the model guest’s
**D t, L t** in hexadecimal f32, respectively s and f32(s×S), in ascending
s order. R widens both factors’ inputs to binary64 before multiplication.

```text
3f000000 3ed2d2d3  3f1a1cac 3efdd4df  3f1a5e35 3efe40d0  3f1b645a 3efff094
3f1ba5e3 3f002e43  3f1cac08 3f010625  3f1ced91 3f013c1d  3f1df3b6 3f0213ff
3f1e353f 3f0249f8  3f1f3b64 3f0321da  3f1f7cee 3f0357d3  3f208312 3f042fb5
3f20c49c 3f0465ae  3f21cac1 3f053d90  3f220c4a 3f057388  3f23126f 3f064b6b
3f2353f8 3f068163  3f245a1d 3f075945  3f249ba6 3f078f3e  3f25a1cb 3f086720
3f25e354 3f089d18  3f26e979 3f0974fa  3f272b02 3f09aaf3  3f283127 3f0a82d5
3f2872b0 3f0ab8cd  3f2978d5 3f0b90b0  3f29ba5e 3f0bc6a8  3f2ac083 3f0c9e8a
3f2b020c 3f0cd482  3f2c0831 3f0dac65  3f2c49ba 3f0de25d  3f2d4fdf 3f0eba3f
3f2d9168 3f0ef038  3f2e978d 3f0fc81a  3f2ed917 3f0ffe13  3f2fdf3b 3f10d5f4
3f3020c5 3f110bee  3f3126e9 3f11e3cf  3f316873 3f1219c8  3f326e98 3f12f1aa
3f32b021 3f1327a3  3f33b646 3f13ff85  3f33f7cf 3f14357d  3f34fdf4 3f150d60
3f353f7d 3f154358  3f3645a2 3f161b3a  3f36872b 3f165133  3f378d50 3f172915
3f37ced9 3f175f0d  3f38d4fe 3f1836ef  3f391687 3f186ce8  3f3a1cac 3f1944ca
3f3a5e35 3f197ac2  3f3b645a 3f1a52a5  3f3ba5e3 3f1a889d  3f3cac08 3f1b607f
3f3ced91 3f1b9678  3f3df3b6 3f1c6e5a  3f3e353f 3f1ca452  3f3f3b64 3f1d7c34
3f3f7cee 3f1db22e  3f408312 3f1e8a0f  3f40c49c 3f1ec008  3f41cac1 3f1f97ea
3f420c4a 3f1fcde3  3f43126f 3f20a5c5  3f4353f8 3f20dbbd  3f445a1d 3f21b3a0
3f449ba6 3f21e998  3f45a1cb 3f22c17a  3f45e354 3f22f772  3f46e979 3f23cf55
3f472b02 3f24054d  3f483127 3f24dd2f  3f4872b0 3f251328  3f4978d5 3f25eb0a
3f49ba5e 3f262102  3f4ac083 3f26f8e4  3f4b020c 3f272edd  3f4c0831 3f2806bf
3f4c49ba 3f283cb7  3f4d4fdf 3f29149a  3f4d9168 3f294a92  3f4e978d 3f2a2274
3f4ed917 3f2a586d  3f4fdf3b 3f2b304f  3f5020c5 3f2b6648  3f5126e9 3f2c3e29
3f516873 3f2c7423  3f526e98 3f2d4c05  3f52b021 3f2d81fd  3f53b646 3f2e59df
3f53f7cf 3f2e8fd8  3f54fdf4 3f2f67ba  3f553f7d 3f2f9db2  3f5645a2 3f307595
3f56872b 3f30ab8d  3f578d50 3f31836f  3f57ced9 3f31b968  3f58d4fe 3f32914a
3f591687 3f32c742  3f5a1cac 3f339f24  3f5a5e35 3f33d51d  3f5b645a 3f34acff
3f5ba5e3 3f34e2f7  3f5cac08 3f35bada  3f5ced91 3f35f0d2  3f5df3b6 3f36c8b4
3f5e353f 3f36fead  3f5f3b64 3f37d68f  3f5f7cee 3f380c88  3f608312 3f38e469
3f60c49c 3f391a63  3f61cac1 3f39f245  3f620c4a 3f3a283d  3f63126f 3f3b001f
3f6353f8 3f3b3618  3f645a1d 3f3c0dfa  3f649ba6 3f3c43f2  3f65a1cb 3f3d1bd5
3f65e354 3f3d51cd  3f800000 3f52d2d3
```

**X70(2) and X71.** The endpoints are included. The largest adjacent gap
is 1/32 = 0.03125 straight, strictly below 0.032 so even an open interval
of width δ in the range must hit a sample. Both endpoints of each ordered
pair vary independently. Every combination of two such intervals also
contains a pair. This detects errors above tolerance throughout the band
on the tested slice. It cannot certify arbitrary functions between samples.
Apart from the explicit controls, narrower bands and off-net word triggers
are uncredited. The full product uses the stated channel, centre, common
donor, strength, entry, orientation and sink levels. N gives no extra
credit for unequal donors, joint RGB predicates, other alpha, S, opacity
or history settings, or arbitrary thresholds between tested differences.
The earlier [history products](#candidate-edits-and-one-command-history)
and [conversion limits](#active-return-and-f32-copy-controls) still apply.

### What distinguishes the wrong guests

**Measured.** Use the straight centre v and arithmetic mean b of the
original west, east, north and south taps. Compute R’s J(t)=v+t(b−v)
in binary64. For the f32 model round nearest-even after every operation,
without fusion. Sum the four taps left to right, multiply by 0.25, and
compute r=v+(b−v)×t with the tabulated factor. D stores v+(r−v)×S.
L applies v+(r−v)×1 and then v+(that−v)×1. The final reference on both
routes is J(sS). At the centres a=M=1, so straight and associated errors
agree. Elsewhere keep v and apply M to alpha. Check the whole preview
plane and the same model words through tiff 0.11.3 and independent strip
decode. The largest reference discrepancy was 1.46351360363894e−7,
below the 1e−5 tolerance. All 3,904 model output files preserved all
278,784 sample words each. The live runner owes separate sink dispatches.

For each fault take the smaller absolute error at guest return and final
output at each affected centre, then the largest such error over witnesses
for that fault. The table gives the minimum across strengths, orientations,
draws and applicable channels, words, roles or signs, in straight units.
Use the same f32 arithmetic in every control. All exceed 2e−5.

| Change only where t>0 | D minimum | L minimum |
|---|---:|---:|
| Snap every read in [−0.12,−0.001] to 0 and [1.001,1.12] to 1 before mixing | 0.077205896 | 0.093750000 |
| Negative band alone | 0.077205881 | 0.093750000 |
| Above-white band alone | 0.077205896 | 0.093750000 |
| Keep centre red for centre red in [0.31,0.74] | 0.398897064 | 0.398897064 |
| Keep one channel on an exact word match at its centre or, separately, its common donor | 0.308823533 | 0.308823533 |
| Keep one channel for absolute donor minus centre below 0.02, each sign separately | 0.002573527 | 0.002573527 |

The exact-word control tests 3×50×2 = 300 predicates per strength and
entry. A skip returns v. Grouping the same faulty v by centre index and
then donor index scores each predicate independently. Every word has a
partner at least 0.75 away. Even the smallest effective final gain is
0.5×S. This includes `3ecccccd` in both roles. For the difference fault,
A[21] and A[22] are f32(0.4) and 0.40625. Their absolute difference is
0.0062499940395355225. Both orders occur in every channel. The smaller
error over **all** unequal pairs was also 0.002573527 rounded to nine
places. A no-op leaves each such centre at v.

**Ablation.** Remove N. On each H plate and each of its draw’s three
strengths try S codes 210, 70, 128, 255 and 0, forcing S zero on the
protected rectangle. Compare the two RB138 guests with the same f32
reference at t=f32(s×S), reading each straight word as (v×a)/a at
positive alpha, else zero. For identity the result is zero bit differences
for either guest over 8×3×3×5×264² = 25,090,560 pixels × 3 channels.
Transpose gives the same count. Outside the conversion block the largest
red below 0.3 is 0.26095447. No active centre or tap hit the snapping
bands, and no active centre hit the red band. The read check also passed
at ±1 px and found no `3ecccccd`. This absence holds independently of
positive t, including D. Reflections permute the same reads. D/U/L/F,
Q and T’s fixed read lists also miss the bands. V has no guest. At
t=f32(f32(0.602)×S)=0.4957647 the separate RB138 witness calculations
still give 0.054958 at (−0.05,−0.06) and (1.05,1.06), and 0.049576 at
(0.5,0.6). These three calculations are outside the scored plates.

**Input check.** Encode the straight N input using the [pinned TIFF
layout](#tiff-setup-and-measured-layout) and the [embedded profile](#round-7-generator-and-all-eight-draws)
below. Append the 69,696 S bytes row-major to the 1,116,054 TIFF bytes.
SHA-256 is `f5c2779a109a5af2ada18086a5929c0504cb80f39e616c0f9f35bcc34a387146`
at identity and `773fd65d5aa04f8a73625613ca8daaf869e4f02dc00c1cf3c3323c75bb90103f`
at transpose. An independent read of the strip bytes and S confirmed
exactly one instance of each ordered pair per channel on all 16 plates.

### Round 8 generator and all eight draws

**Paper and measured.** Seeds are the consecutive integers 1213 through
1220, one independent initial u64 state each. The following order and the
[shared fixture recipe](#replay-eight-held-draws) in this file specify
the generator. That recipe supplies the coordinates, all overrides,
profile codes, comparison margins, cast ties, packing and input hashes.

1. Use wrapping u64 SplitMix64 and logical shifts. Add
   `0x9e3779b97f4a7c15` to state per word. Copy state to z. Set
   `z=(z xor (z>>30))×0xbf58476d1ce4e5b9`, then
   `z=(z xor (z>>27))×0x94d049bb133111eb`. Return the high 32 bits of
   `z xor (z>>31)`. For pick(n) skip words below `2^32 mod n` and
   return the next accepted word mod n.
2. Take a salt and two words w for `f32(lo+(w/2^32)×0.1)` at lo=0.1
   and 0.8, in binary64 before casting. For P0, P1, P2 in that order
   draw `s=f32((602+5×pick(60)+pick(2))/1000)` and
   `o=f32((60+pick(31))/100)`, then edges S,K,M in px. P0 takes 256
   with no draw. For each P1 edge add one pick from [−3,−2,−1,1,2,3]
   to 256. For P2 add one from [−4,4]. Shuffle [P,s,o,S,K,M] by
   swapping j with pick(j+1) for j=5 down to 1 before testing the tuple.
3. Require each pair of s values to differ by at least 0.025 and each
   pair of o values by at least 0.06 after widening to binary64. Reset
   z to salt on each plate. Advance `z=(1664525z+1013904223) mod 2^32`
   before each scalar `u=floor(z/256)/2^24`. Take four per pixel in
   row-major order. Cast `(level[(x+y) mod 2]+u1/16,u2,u3,.375+u4/2)`
   to f32. Apply H’s edge impulses, eight crosses, five conversion
   blocks and aligned 2×2 overwrite, then masks and protected rectangle.
4. Check H’s footprints and storage margins, 64 subsets, 192 edges,
   12 parent and sibling comparisons, isolated live and baked moves,
   ±1 px translations and S steps as specified in the shared recipe.
   Require maximum channel separation over 2e−5 on each required plane
   and crossed band on both dense rows 3 and 259. Exchange axes on
   transpose. The geometric reflections map the respective coordinate
   to 263 minus itself, keeping tile origin. Continue the same stream
   only on failed input or reference geometry checks, up to 100 attempts.
   [AX1](../AX1-admission-audit.md) classes a and b remain the only
   admission tests. N, Q, T, V, all candidate results and every catalogue
   outcome are excluded. A missed control fails the check without redraw.
5. For [V](#x71-alpha--value-and-pinned-conversion) restart the same word
   function independently at `seed xor 0xd1b54a32d192ed03`. In ascending
   alpha order take 800 triples each, R,G,B in order, before transpose.
   With A₋=bits(f32(0.25)) and A₊=bits(f32(1.25))+1, use i=pick(A₋+A₊).
   Take −from_bits(i+1) for i<A₋ and from_bits(i−A₋) otherwise. The
   [third V plate](#active-return-and-f32-copy-controls) is fixed.

Seed, attempt, salt, two level words, then three groups of plate index,
s word, o word and S/K/M edges in px, then the six edits in order follow.
The hexadecimal words encode exact f32 values. Replay directly from these
lines as a second check independent of drawing.

```text
1213 2 680021562 3e16d814 3f526a5d 0 3f1ba5e3 3f2b851f 256 256 256 1 3f5e353f 3f19999a 258 254 258 2 3f245a1d 3f666666 252 260 260 M K S o s P
1214 3 1357646868 3e06703e 3f5d1a3a 0 3f283127 3f4f5c29 256 256 256 1 3f3f3b64 3f400000 253 255 253 2 3f516873 3f1c28f6 252 252 252 o S M P s K
1215 8 4139742371 3de6e84a 3f5593e0 0 3f449ba6 3f2e147b 256 256 256 1 3f1e353f 3f3d70a4 255 259 253 2 3f5f7cee 3f570a3d 260 260 252 P o S M K s
1216 21 3256915956 3e4b37bb 3f53f15f 0 3f645a1d 3f547ae1 256 256 256 1 3f1ba5e3 3f63d70a 257 254 253 2 3f3cac08 3f28f5c3 260 252 260 S o P s K M
1217 16 3050871700 3e045f6e 3f589195 0 3f5b645a 3f63d70a 256 256 256 1 3f326e98 3f1eb852 254 257 254 2 3f283127 3f2e147b 260 252 252 s P M K S o
1218 2 85261019 3e3b1a25 3f4ee3cc 0 3f5020c5 3f6147ae 256 256 256 1 3f25e354 3f2147ae 254 253 258 2 3f5ced91 3f30a3d7 252 260 260 K S M s o P
1219 7 1037940627 3def65f0 3f540443 0 3f4ed917 3f1c28f6 256 256 256 1 3f3a1cac 3f570a3d 253 255 253 2 3f245a1d 3f3ae148 252 260 260 P M K o s S
1220 5 3781616786 3e3c6197 3f524b5c 0 3f25e354 3f47ae14 256 256 256 1 3f608312 3f28f5c3 257 258 255 2 3f1df3b6 3f570a3d 252 260 260 K M s S P o
```

### Retained evidence and limits

**Measured.** All eight H input hashes, 16 original V sequence hashes,
16 baseline TIFF hashes, the strength list and the previous two result
logs matched the preceding round byte for byte. The
[quantizer table](#quantizer-arithmetic) still gives R=0.57100000861883160
and `3f122d0e` for the ordinary f32 return. Both strength quantizers give
8.9999917746e−4 absolute error. The half-input and half-output errors
against R are 8.0614125729e−5 and 1.9922736883e−4. Comparing f32 returns
gives 8.0585479736e−5 and 1.9919872284e−4 respectively. The binary64 input
comparison gives 8.0575883295e−5, with 2.0365893938e−5 for centre alone
and 6.0209989357e−5 for taps alone. No RB116 figure changed.

All 122 strengths are distinct. Removing any one leaves 121 and fails
the list check. Substitution of 0.55 at 0.603 still loses 0.02384997194409.
The issued words remain a narrow claim. For example, f32(603)×f32(0.001)
gives `3f1a5e36` instead of `3f1a5e35`. Adding 603 f32 steps gives
`3f1a5def`. Converting a one-decimal percentage to f32 before dividing
by 100 misses the set for 56 of the 120 H values. These are arithmetic
examples. The [SDK field](../../../sdk.md#L467) does not establish the
production widget’s path.

The original catalogue rejected 1,024/1,024 wrong results and passed
112 controls. The conversion and whole-file checks rejected 144 and 48
more. The two standalone tests passed, including 128 full-plane T files.
The [fork and jump table](#candidate-edits-and-one-command-history)
retains all 96 fork and 288 span-three rejections. The `be700000` writer
fault still fails with 19 of 27 sites per channel. The associated ceiling
at alpha 0.875 loses 0.09375 from 1.09375. H’s maximum stage error remains
1.751e−7. The [earlier closures](#replay-results-and-limits) still cover
both cap directions, partial alpha, masks, stale planes, U and TIFF layout.

**Source → paper.** The [selected repair](../../../needs/checks/photocraft-workflows.md#L95)
uses [`Coverage::Selection`](../../../sdk.md#L1192) in `raster.effect`.
The `plan` binds the four-tap read via [`Raster::kernels` and `g.kernel`](../../../compute.md#L865)
with one-pixel reach. Permission family **none** applies. At
`plugins-photocraft@6f2c920b2f23`, under `crates/engine-core/src/`,
PC-03 `cmd/channel_cmds/targeting.rs:37` selects Pixels via `target_of`.
PC-04 `session/execute.rs:291–398` supplies `edit_with` for D.
PC-19 `crates/compose/src/smart_mix.rs:82–90,121–163` supplies the
proposed L opacity stage `mix`. A no-op leaves the original two defects
black. N then also misses every unequal centre repair.

**Unverified.** X66 and X67 still require the full held planes, each
sink’s own warm path and first delivery. [X69](../RN2-runner-contract.md),
[MX1](../MX1-finding-classes.md) and [MX3](../MX3-x67-checklist.md)
require observations at actual use. The probe checks arithmetic and model
TIFFs. It does not establish app dispatch, actual guest reads, independent
sink execution, geometric reflections, native history, caches, reopen,
host codecs or publication. A missing observation blocks credit.

**Scratch reproduction.** In `~/.cache/p11h-1213` run `bash run`,
`bash run7`, `python3 checks.py`, `bash run8` and `python3 verify8.py` in
order. Run `cargo test --offline --locked -j 3` there with TMPDIR and
CARGO_TARGET_DIR set to its tmp and target directories. The inherited
runs used the Round 7 driver before adding the Round 8 dispatch.
[Inherited controls](/home/ash/.cache/p11h-1213/results) ·
[Round 7 controls](/home/ash/.cache/p11h-1213/results7) ·
[N results](/home/ash/.cache/p11h-1213/results8)

| Probe | SHA-256 |
|---|---|
| [src/main.rs](/home/ash/.cache/p11h-1213/src/main.rs) | `ce38d4a80bf637af4da482100ce603ca5f0a557710ab966ded05080adff9dd68` |
| [src/round6.rs](/home/ash/.cache/p11h-1213/src/round6.rs) | `bf0eb35104ba75094d75f46c62624ea40cae4fbd12ce46e710b406d64127ffeb` |
| [src/round7.rs](/home/ash/.cache/p11h-1213/src/round7.rs) | `5f3d2246e34759ce6e380b6c6095b16847c6adddba4b8e6e71de080fc133740c` |
| [src/round8.rs](/home/ash/.cache/p11h-1213/src/round8.rs) | `052f46b05172ce9733d3419f92f0547e9d58943c98e202d857a6d5ce10883905` |
| [Cargo.lock](/home/ash/.cache/p11h-1213/Cargo.lock) | `036e69ff9f25c6f91874ebee006bb552cd5618625a79785da4c52dae8dea8c85` |
| [checks.py](/home/ash/.cache/p11h-1213/checks.py) | `efe71de142b0a57cda828340f60e12a241c2b959e2d8765fb36b9f696edb3305` |
| [verify8.py](/home/ash/.cache/p11h-1213/verify8.py) | `732310f9648fd52997d4dd02acba5f7391f20b1c79989ee6143f2715e6a02b66` |
| [run](/home/ash/.cache/p11h-1213/run) | `fea6dfbbec1a5854fe5887cb8722e2c2fdc7cc1b234f3b387e7191a5386c99b5` |
| [run7](/home/ash/.cache/p11h-1213/run7) | `ea19b63bf7531f7cbf193523f1e22b6f5781fe2d5ed545297957cfc77ac118dd` |
| [run8](/home/ash/.cache/p11h-1213/run8) | `5f8dc37809d7ad34ca8ab88294d9af6f36b0d260080ab9ed7072c0d5ff5f3e69` |

**Scratch validation, 21:52 UTC.** The 100-row, 12-column copy changes
only line 34. Only acceptance and evidence differ from Round 7.
With candidate row and manifest in scratch, `xtask joins docs` changed
only PC-03 32→33, PC-04 43→44, PC-08 3→4 and PC-19 18→19 versus
installed. `xtask seams` verified 780 seams. `--gates photocraft` returned
1 without reviews, 1 with one, 0 with two matching verdict lines, 1
with the old hash and 1 after removal. Both stand-ins are gone.
Real reviews remain pending.
[Validation log](/home/ash/.cache/p11h-1213/validation.log)

## Round 7 · 13 December 2026 UTC

**Paper · P5/PC-R1.** [PC035](photocraft.tsv#L34) now hashes to `430c40a64ee2f387`.
The [manifest](gates-photocraft.tsv#L2) requests RB138 for correctness and RB139
for recomputation. [RB115](../RB115-pc-review.md) found three ways for a wrong
result to escape the walk. [RB116](../RB116-pc-review.md) found an ambiguous
rounding calculation. This revision puts the fixed settings, candidate commands
and limits in the hashed row. It supersedes the earlier coverage claims. The
status remains `paper+converted`.

**Measured in the model.** All eight draws passed in both orientations.
Every replay detected the one-strength fault, each of the six discarded-sibling
faults and stale results on three-row select in both directions and deletion.
The numeric probe exercises a model of the guest and a CPU reference. The
command sequences below are requirements for the live runner.

### Exact parameter words

**Source and scope.** [SDK §4](../../../sdk.md#L467) describes a slider with
a number field on an `f32` wire. A step controls the stepper and precision
controls display ([attributes](../../../sdk.md#L510), [types](../../../sdk.md#L532)).
Neither guarantees that edits, saved values or interpolation can only deliver
the draw generator’s words. No production strength widget for this proposed
guest was verified. The table is the **credited set**, including all 120 H
settings and the two other fixed settings. Each H value is the nearest-even
binary32 cast of `(602+5k+b)/1000`, k=0…59 and b=0,1. Adjacent numerators
differ by at least 1. The smallest spacing of 0.001 is greater than one f32
step throughout this range. The probe checked distinctness and membership of
all 24 draw fields.

**Measured.** Each decimal and hex pair is one requested strength and its
wire bits. On every replay the model ran both D and L at each pair on Q.
The runner must verify the words at actual use. It must dispatch on fresh
copies for each entry and sink. A stored label alone cannot pass.

```text
0.500 3f000000  0.602 3f1a1cac  0.603 3f1a5e35  0.607 3f1b645a
0.608 3f1ba5e3  0.612 3f1cac08  0.613 3f1ced91  0.617 3f1df3b6
0.618 3f1e353f  0.622 3f1f3b64  0.623 3f1f7cee  0.627 3f208312
0.628 3f20c49c  0.632 3f21cac1  0.633 3f220c4a  0.637 3f23126f
0.638 3f2353f8  0.642 3f245a1d  0.643 3f249ba6  0.647 3f25a1cb
0.648 3f25e354  0.652 3f26e979  0.653 3f272b02  0.657 3f283127
0.658 3f2872b0  0.662 3f2978d5  0.663 3f29ba5e  0.667 3f2ac083
0.668 3f2b020c  0.672 3f2c0831  0.673 3f2c49ba  0.677 3f2d4fdf
0.678 3f2d9168  0.682 3f2e978d  0.683 3f2ed917  0.687 3f2fdf3b
0.688 3f3020c5  0.692 3f3126e9  0.693 3f316873  0.697 3f326e98
0.698 3f32b021  0.702 3f33b646  0.703 3f33f7cf  0.707 3f34fdf4
0.708 3f353f7d  0.712 3f3645a2  0.713 3f36872b  0.717 3f378d50
0.718 3f37ced9  0.722 3f38d4fe  0.723 3f391687  0.727 3f3a1cac
0.728 3f3a5e35  0.732 3f3b645a  0.733 3f3ba5e3  0.737 3f3cac08
0.738 3f3ced91  0.742 3f3df3b6  0.743 3f3e353f  0.747 3f3f3b64
0.748 3f3f7cee  0.752 3f408312  0.753 3f40c49c  0.757 3f41cac1
0.758 3f420c4a  0.762 3f43126f  0.763 3f4353f8  0.767 3f445a1d
0.768 3f449ba6  0.772 3f45a1cb  0.773 3f45e354  0.777 3f46e979
0.778 3f472b02  0.782 3f483127  0.783 3f4872b0  0.787 3f4978d5
0.788 3f49ba5e  0.792 3f4ac083  0.793 3f4b020c  0.797 3f4c0831
0.798 3f4c49ba  0.802 3f4d4fdf  0.803 3f4d9168  0.807 3f4e978d
0.808 3f4ed917  0.812 3f4fdf3b  0.813 3f5020c5  0.817 3f5126e9
0.818 3f516873  0.822 3f526e98  0.823 3f52b021  0.827 3f53b646
0.828 3f53f7cf  0.832 3f54fdf4  0.833 3f553f7d  0.837 3f5645a2
0.838 3f56872b  0.842 3f578d50  0.843 3f57ced9  0.847 3f58d4fe
0.848 3f591687  0.852 3f5a1cac  0.853 3f5a5e35  0.857 3f5b645a
0.858 3f5ba5e3  0.862 3f5cac08  0.863 3f5ced91  0.867 3f5df3b6
0.868 3f5e353f  0.872 3f5f3b64  0.873 3f5f7cee  0.877 3f608312
0.878 3f60c49c  0.882 3f61cac1  0.883 3f620c4a  0.887 3f63126f
0.888 3f6353f8  0.892 3f645a1d  0.893 3f649ba6  0.897 3f65a1cb
0.898 3f65e354  1.000 3f800000
```

Q has one opaque grey centre at (128,128) on the 264×264 px H canvas. Use
`v=f32(0.3001)` there and `b=f32(0.7501)` everywhere else. S is full, K is
full on L, M is full except code 128 at (0,0). L opacity is 1. Repeat L at
s=f32(0.602) for o=f32(n/100), n=60…90 inclusive. These 244 + 31 entry
settings cover the individual numeric axes on this input. The H history
pairs use the draw’s two levels per class. Other strength × opacity pairs,
other numeric settings × history products, and other UI or saved words are
uncredited. Q adds no redraw predicate.

- **Full result.** Comparing the four associated stages of each Q plane to R
  gave a maximum error below 5.60e−8. For each entry and each listed strength,
  replace just that strength by f32(0.55). All 244 controls failed at the
  centre per replay, with minimum error greater than 0.02250. Forcing opacity
  to 1 on the 31 fractional controls gave an error above 0.02708 at the mix.
- **One word.** The error of the faulty f32 return at 0.603 against R is
  0.02384997194409. RB115’s coefficient-only check computes
  `f32(f32(s−f32(.55))×f32(b−v))` = 0.023849988 at nine decimal places.
  Without the strength sweep the fixed 0.5, 0.602 and 1 plus the three
  per-draw settings all miss 0.603. Maximum centre error in that ablation
  was below 4.23e−8 over all 16 replays.
- **Counterexample outside the set.** Rounding 0.60300004 to f32 gives
  `3f1a5e36`, between `3f1a5e35` and `3f1b645a`. A guest substituting
  0.55 only at that next word passed the model. Neither f32 neighbour of
  0.603 has credit. If the host changes a requested table word to a neighbour,
  the argument comparison itself fails.

### Quantizer arithmetic

**Measured.** At the original Q centre, v, b and s are `3e99a6b5`,
`3f40068e` and `3f1a1cac`. Each of the four taps is b. Use nearest-even
rounding, no fusion. Widen these three f32 numbers exactly and compute
`R = v + s × (b − v)` in binary64, giving 0.57100000861883160.
For the candidate use the f32 mean of the four identical taps and
`F(x,y,t) = f32(x + f32(f32(y − x) × t))`. This gives `3f122d0e`
before faults. Let h round a value to binary16 then widen to binary32.
For the input fault h(v) and h(b) are `3e99a000` and `3f400000`.
Only red reads change. Every error below is absolute and in straight units.

| Fault | Faulty f32 output | Difference from binary64 R |
|---|---|---:|
| F(v,b,f32(round(s×200)/200)) | `3f11f213` | 8.9999917746e−4 |
| F(v,b,f32(round(s×100)/100)) | `3f11f213` | 8.9999917746e−4 |
| F(h(v),h(b),s) | `3f1227c6` | 8.0614125729e−5 |
| h(F(v,b,s)) | `3f122000` | 1.9922736883e−4 |

Round 6 omitted the distinction between the two arithmetic paths. Comparing
the two f32 returns gives **8.0585479736e−5**. Evaluating both expressions
in binary64 from their widened inputs gives **8.0575883295e−5**. In that
arithmetic, replacing only the centre gives **2.0365893938e−5** and replacing
only the taps gives **6.0209989357e−5**. These reproduce RB116’s readings.
The f32 output-only half comparison to the f32 return gives 1.9919872284e−4.
The row uses the table’s comparison against R. All four exceed 2e−5.

### Candidate edits and one-command history

**Source.** At `plugins-photocraft@6f2c920b2f23`, under `crates/`,
`ops/src/lib.rs:178–221` gives the new child a fresh ID and clears Redo
in linear history. Allow room for every row and disable coalescing.
`engine-core/src/cmd/history_select_cmds.rs:22–86` steps to the named state
then installs the target and bumps the revision once. Linear deletion at
`engine-core/src/cmd/history_cmds.rs:64–86` instead calls Undo once per
removed current or earlier state, then clears Redo. Each ordinary Undo
advances the revision in `engine-core/src/session/history.rs:33–73`.
The span limit below bounds the test. The native loop can go farther.

**Paper.** On each draw, orientation and sink independently, observe both
the reached native state and the first actual plane at every step. Keep
caches live within each path. A failed command or missing plane fails.
The reference admission graph is unchanged. The candidate now executes
the following schedule.

1. In bit order P,s,o,S,K,M with P least significant, set up each mixed
   subset 0…62 from baseline. Apply its set bits in drawn order, prime and
   verify the warm hit. In bit order set each absent bit and restore it by
   an ordinary edit before the next. This visits 64 vertices and issues
   192 forward and 192 reverse edges, excluding setup. Each of the 15 class
   pairs therefore takes all four baseline/walk combinations. These are
   the same edges checked for reference separation, including every crossed
   dense band.
2. Execute each possible last class c. First use the drawn order. Next,
   for each other c in bit order, move c to last without disturbing the
   other five. Use a fresh primed mixed baseline each time. Deliver after
   each of the six edits. Undo the last. At the five-bit parent edit c to
   its third value. Verify a fresh child, no Redo, correct lineage and
   the new plane. Return all six by ordinary edits in that walk’s reverse
   order. The third level is credited only at this fork.
3. Keep the [17 command checks per class](#x71-history-and-other-pairs).
   Add a fresh history for each c with levels baseline, walk, baseline,
   walk at indices i through i+3. These are distinct rows even where
   values repeat. Select i from i+3 and i+3 from i, one command each.
   On an independent copy at i+3 delete i+1 once. Require i with no
   surviving suffix or Redo. This adds 18 first comparisons to the
   previous 102 per live history schedule. For D and U keep the Apply
   and M histories. Credit only the named live spans 1…3 and baked
   spans 1…2. Longer spans and untested sequences are uncredited.

**Measured.** The model enumerated the directed state pairs and checked
each distinct state’s f32 plane against binary64 C. The table gives minima
across 16 replays of the maximum absolute associated error in the **wrong**
plane. For a fork substitute the discarded child. For each jump or deletion
substitute the plane before the command. Values are rounded to six decimals.
These numbers concern planes. No native cache or history ran.

For the stale plane, use the original f32 straight samples and round
after every operation, nearest-even with no fusion. Read each channel
as (v×a)/a using its own alpha. Accumulate the four reads west, east,
north, south from zero, then multiply by 0.25 to get B. With centre
read u, compute r=u+((B−u)×s)×S. Using the original straight v, set
j=v+(r−v)×o and w=v+(j−v)×K. Compare (w×(a×M),a×M) against the
destination reference from the unmodified straight samples. For that
reference use the same tap order and binary64 gain ((s×S)×o)×K.
For the fixed D case use full S and omit K and opacity. The proposal
allows any valid candidate within 1e−5. This operation order only
reconstructs the measured model errors.

| Class | Fork | Three back | Three forward | Delete three |
|---|---:|---:|---:|---:|
| P | 0.114058 | 0.146956 | 0.146956 | 0.146956 |
| s | 0.011602 | 0.023218 | 0.023218 | 0.023218 |
| o | 0.017602 | 0.018581 | 0.018581 | 0.018581 |
| S | 0.031504 | 0.022681 | 0.022681 | 0.022681 |
| K | 0.013810 | 0.014223 | 0.014223 | 0.014223 |
| M | 0.409336 | 0.410530 | 0.410530 | 0.410530 |

All 96 class-specific fork and 288 span-three substitutions failed.
Withhold the targeted fork, including its original walk if c was already
last, and the fault escapes in each replay. Retaining only the original
walk exposes one class per draw. Its counts over the eight draws are
2,1,2,1,1,1 in bit order. All six happen to occur across these seeds, so
that reduced suite still catches each class somewhere. The new schedule
catches each on **every** draw. The span fault returns correct results at
distances one and two. Removing the three-row paths lets it pass. RB115’s
standalone `f32(f32(f32(.698)−f32(.602))×f32(.45))` also gives 0.043200005.
The table instead uses the actual held strengths, masks and source pixels.

### Active return and F32 copy controls

**Measured.** In a separate Q copy at strength 1 and full live opacity,
make the centre white at alpha 0.875 with opaque 1.25 elsewhere. D and L
both yield associated 1.09375 at the centre. A ceiling at 1 only on active
partly transparent repair loses 0.09375. This supplements T’s 128 opaque
cases. It leaves other unscheduled alpha × excursion pairs uncredited.

Preserve both V plates and their hashes. Make a third from the fixed
plate by replacing padding index 764 in each 800-pixel block with
`be700000` (−0.234375) in all RGB channels. Of the 27 input sites,
19 per channel produce that exact output word, including alpha 1.
The writer that zeroes only this word failed decoded samples and entire
file equality on all 16 replays. The original fixed V output had zero
such sites. The third plate’s SHA-256 over input TIFF then output TIFF is
`c670f28a6ecdf9fe0851f604da41e51a9e8ec31261347a60f6f66e4ee3b25ace`
for identity and
`bf856a57b134c6cd228a8a3bcc6440bc599af3f3bcbdfdf78bb5aaa1e995d4e4`
for transpose. Conversion credit covers every listed input at the 27
alphas, the resulting words at each actual boundary, and the sampled
controls themselves. Even a value-only fault on an unlisted word can
escape. There is no general f32 or arbitrary RGB triple claim.

### Round 7 generator and all eight draws

**Measured.** Use the same H fixtures and two original V plates as Round 6.
All constants, overrides and draw words are in this report. The following
steps specify stream use and admission in order. The [shared H recipe](#replay-eight-held-draws)
below gives the coordinates, profile codes, exact per-band predicates,
input packing and all eight H and 16 V SHA-256 values. The [V recipe](#x71-alpha--value-and-pinned-conversion)
gives the ascending 27 alpha words, packing and exact compositor operations.

1. Start one SplitMix64 state at each integer seed 1213…1220. To take one
   word, add `0x9e3779b97f4a7c15` to state, copy it to z, set
   `z=(z xor (z>>30))×0xbf58476d1ce4e5b9`, then
   `z=(z xor (z>>27))×0x94d049bb133111eb`. Return the high 32 bits of
   `z xor (z>>31)`. Wrap to 64 bits and use logical shifts. For pick(n)
   skip words below `2^32 mod n` and take the first remaining word mod n.
2. Read salt, then two words w for `f32(lo+(w/2^32)×0.1)` at lo=0.1,0.8
   in binary64. For P0, P1, P2 in order read
   `s=f32((602+5×pick(60)+pick(2))/1000)`, `o=f32((60+pick(31))/100)`,
   then S,K,M edges. P0 uses 256 px with no pick. P1 adds one item
   of [−3,−2,−1,1,2,3] by pick(6) per edge. P2 adds one of [−4,4] by
   pick(2) per edge. Shuffle [P,s,o,S,K,M] by swapping j with pick(j+1)
   for j=5 down to 1. This consumes the complete attempt before rejection.
3. Require every pair of s values to differ by at least 0.025 and every
   pair of o values by at least 0.06 in binary64 after f32 conversion.
   Reset z to salt separately for each plate. Advance
   `z=(1664525z+1013904223) mod 2^32` before each scalar
   `u=floor(z/256)/2^24`. Take four per pixel in row-major order. Use
   f32-rounded `(level[(x+y) mod 2]+u1/16,u2,u3,.375+u4/2)`.
   Apply the shared H impulse, eight cross, five conversion-block and
   aligned 2×2 overrides in that order, then the profile masks and
   protected rectangle. The shared recipe includes both cast tie checks.
4. Require the H footprint and signed storage tests on each applicable
   input, the 64 mixed states, 192 edges and 12 parent/sibling branch
   comparisons, all isolated live and baked moves and the ±1 px
   translations with their S steps. Check whole planes and each crossed
   band on rows 3 and 259 with maximum absolute difference above 2e−5
   per required comparison. Exchange axes on transpose. For the required
   x-flip, y-flip and half-turn map the respective coordinate u to 263−u
   on sources, masks, placement, witnesses and oracle, retaining tile
   origin. Reflections remain live checks. Resume the same stream on
   reference failure, with a 100-attempt limit. No catalogue outcome,
   candidate result, Q, T or V result can admit or discard a draw.
5. V random uses the same word function restarted at
   `seed xor 0xd1b54a32d192ed03`, independently of H. For each alpha,
   800 positions and R,G,B in order draw i=pick(A+B) with
   A=bits(f32(.25)), B=bits(f32(1.25))+1. Use −from_bits(i+1) if i<A
   and from_bits(i−A) otherwise. Generate before transpose. The third
   plate and added schedules consume no random words.

Seed, attempt, salt, two f32 level words, then three groups of plate,
s bits, o bits, S/K/M edges in px, then the six-class order follow.
Replay from these values independently of the draw loop.

```text
1213 2 680021562 3e16d814 3f526a5d 0 3f1ba5e3 3f2b851f 256 256 256 1 3f5e353f 3f19999a 258 254 258 2 3f245a1d 3f666666 252 260 260 M K S o s P
1214 3 1357646868 3e06703e 3f5d1a3a 0 3f283127 3f4f5c29 256 256 256 1 3f3f3b64 3f400000 253 255 253 2 3f516873 3f1c28f6 252 252 252 o S M P s K
1215 8 4139742371 3de6e84a 3f5593e0 0 3f449ba6 3f2e147b 256 256 256 1 3f1e353f 3f3d70a4 255 259 253 2 3f5f7cee 3f570a3d 260 260 252 P o S M K s
1216 21 3256915956 3e4b37bb 3f53f15f 0 3f645a1d 3f547ae1 256 256 256 1 3f1ba5e3 3f63d70a 257 254 253 2 3f3cac08 3f28f5c3 260 252 260 S o P s K M
1217 16 3050871700 3e045f6e 3f589195 0 3f5b645a 3f63d70a 256 256 256 1 3f326e98 3f1eb852 254 257 254 2 3f283127 3f2e147b 260 252 252 s P M K S o
1218 2 85261019 3e3b1a25 3f4ee3cc 0 3f5020c5 3f6147ae 256 256 256 1 3f25e354 3f2147ae 254 253 258 2 3f5ced91 3f30a3d7 252 260 260 K S M s o P
1219 7 1037940627 3def65f0 3f540443 0 3f4ed917 3f1c28f6 256 256 256 1 3f3a1cac 3f570a3d 253 255 253 2 3f245a1d 3f3ae148 252 260 260 P M K o s S
1220 5 3781616786 3e3c6197 3f524b5c 0 3f25e354 3f47ae14 256 256 256 1 3f608312 3f28f5c3 257 258 255 2 3f1df3b6 3f570a3d 252 260 260 K M s S P o
```

**Measured.** Input hashes and both original V sequence hashes per seed
matched the [shared replay tables](#replay-eight-held-draws) byte for byte.
The [pinned encoder order](#tiff-setup-and-measured-layout) gives 1,116,054
bytes, first IFD 1,115,856, 237 rows per strip, offsets 688 and 1,001,776,
and sizes 1,001,088 and 114,048 bytes. The original 1213 identity baseline
still hashes to `a62f8ed42aeaa0f938d90cb4b6d93769026108c8703dd1e27e5e01f16ce84f0c`.
To reproduce the file hashes without a local profile build, base64-decode
the following 648-byte ICC. Check SHA-256
`34af3367e14e1d8e67d87441a0e38e5197c65cdb5dd32316d91f5cda49c0ac19`.
Its [source and generation](#rb60-and-rb61-findings) are unchanged.

```text
AAACiAAAAAAEMAAAbW50clJHQiBYWVogB+oAAQABAAAAAAAAYWNzcAAAAAAAAAAAAAAAAAAAAAAA
AAAAAAAAAAAAAAAAAPbWAAEAAAAA0y0AAAAAKGSai8RslOG0pBz9iUQ8VAAAAAAAAAAAAAAAAAAA
AAAAAAAAAAAAAAAAAAAAAAAKZGVzYwAAAPwAAABMY3BydAAAAUgAAAC0d3RwdAAAAfwAAAAUY2hh
ZAAAAhAAAAAsclhZWgAAAjwAAAAUZ1hZWgAAAlAAAAAUYlhZWgAAAmQAAAAUclRSQwAAAngAAAAQ
Z1RSQwAAAngAAAAQYlRSQwAAAngAAAAQbWx1YwAAAAAAAAABAAAADGVuVVMAAAAwAAAAHABMAGkA
bgBlAGEAcgAgAHMAUgBHAEIAIAAoAFAAaABvAHQAbwBDAHIAYQBmAHQAKW1sdWMAAAAAAAAAAQAA
AAxlblVTAAAAmAAAABwATgBvACAAYwBvAHAAeQByAGkAZwBoAHQAOgAgAEMAQwAwAC0AMQAuADAA
IABwAHUAYgBsAGkAYwAgAGQAbwBtAGEAaQBuACAAZABlAGQAaQBjAGEAdABpAG8AbgAuACAARwBl
AG4AZQByAGEAdABlAGQAIABiAHkAIABwAGgAbwB0AG8AYwByAGEAZgB0AC0AYwBtAHMALlhZWiAA
AAAAAAD21gABAAAAANMtc2YzMgAAAAAAAQxCAAAF3v//8yUAAAeTAAD9kP//+6H///2iAAAD3AAA
wG5YWVogAAAAAAAAb6AAADj1AAADkFhZWiAAAAAAAABilwAAt4cAABjZWFlaIAAAAAAAACSfAAAP
hAAAtsRwYXJhAAAAAAAAAAAAAQAA
```

### Retained checks and runner boundary

**Measured.** The inherited catalogue rejected 1,024 of 1,024 wrong
results and passed 112 additional checks. The conversion and whole-file
checks rejected 144 and 48 more respectively. Both standalone tests passed,
including 128 full-plane T files. The smallest T clamp discriminator is
2⁻¹⁶ = 1.52587890625e−5. At alpha 0.1 the fixed V block still starts with
−0.25 at normal pixel 264. The sub-third floor loses 0.25 straight.
The 27 × 800 fixed positions retain the 764 entries plus 36 padding
positions per block. The old two-state forward strength substitution
still failed on all 16 replays. The largest reported H reference stage
error is 1.751e−7. The [earlier controls](#held-replay-and-prior-findings)
for endpoints, changed and approaching samples, masks, damage, U, TIFF
resolution, strip layout and unrecognized fields remain in force.

**Source → paper.** In the [selected repair](../../../needs/checks/photocraft-workflows.md#L95),
bypass leaves both defects black. The host supplies `Coverage::Selection`
to `raster.effect`. Its `plan` calls `g.kernel` with the one-pixel reach
of the function registered through [`Raster::kernels`](../../../compute.md#L865).
Permission family **none** applies. At PhotoCraft `6f2c920b2f23`,
under `crates/engine-core/src/`, PC-03 `cmd/channel_cmds/targeting.rs:37`
selects Pixels via `target_of`, PC-04 `session/execute.rs:291–398` records
the edit via `edit_with`, and PC-08 `cmd/smart_cmds/contents.rs:112`
supplies `replace_contents_bytes`. PC-19 `crates/compose/src/smart_mix.rs:82–90,121–163`
is the required Normal opacity mix. The pin still uses `blend_surfaces`
at fractional opacity in `cmd/smart_cmds/rendering.rs:213–228`.

**Unverified.** The model checks arithmetic, state pairs, prescribed stale
planes and library TIFF bytes. It does not run PhotoCraft, Wasm, native
history, reflections, host import/export, cache consumption, reopen or
publication. X66 and X67 still require full planes, separately primed
sinks and first delivery on actual use. Under [X69](../RN2-runner-contract.md)
bind native state, dispatch reads, hits, handoffs, compositor, files and
exclusive destinations to the runner. [MX1](../MX1-finding-classes.md)
and [MX3](../MX3-x67-checklist.md) apply. Keep the pinned host with the
reference guest as a positive control. An unavailable observation or
missed required mutant blocks scoring. No catalogue filter enters admission.

**Reproduction.** Under `~/.cache/p11g-1213`, run `bash run`, then
`bash run7` and `python3 checks.py`. Use `cargo test --offline --locked -j 3`
there with TMPDIR and CARGO_TARGET_DIR set to that directory’s `tmp` and
`target` respectively. [Inherited results](/home/ash/.cache/p11g-1213/results) ·
[Round 7 results](/home/ash/.cache/p11g-1213/results7) ·
[First replay](/home/ash/.cache/p11g-1213/raw/1213-normal/round7)

| Probe | SHA-256 |
|---|---|
| [src/main.rs](/home/ash/.cache/p11g-1213/src/main.rs) | `946c0170a499e9d0a77f9b754142fcc0b56382a678de33346d4f6b5aeadb3642` |
| [src/round6.rs](/home/ash/.cache/p11g-1213/src/round6.rs) | `bf0eb35104ba75094d75f46c62624ea40cae4fbd12ce46e710b406d64127ffeb` |
| [src/round7.rs](/home/ash/.cache/p11g-1213/src/round7.rs) | `5f3d2246e34759ce6e380b6c6095b16847c6adddba4b8e6e71de080fc133740c` |
| [Cargo.lock](/home/ash/.cache/p11g-1213/Cargo.lock) | `036e69ff9f25c6f91874ebee006bb552cd5618625a79785da4c52dae8dea8c85` |
| [checks.py](/home/ash/.cache/p11g-1213/checks.py) | `70de521ff318c391043595ad95a796bd71dfae1f37fdcd36197bcfe3fdc8fe6e` |
| [run](/home/ash/.cache/p11g-1213/run) | `fea6dfbbec1a5854fe5887cb8722e2c2fdc7cc1b234f3b387e7191a5386c99b5` |
| [run7](/home/ash/.cache/p11g-1213/run7) | `ea19b63bf7531f7cbf193523f1e22b6f5781fe2d5ed545297957cfc77ac118dd` |

**Scratch validation, 21:23 UTC.** The 100-row study has 12 columns and
only line 34 differs from the installed copy. Only acceptance and evidence
changed since Round 6. With the row and manifest installed in scratch,
`xtask joins docs` changed only PC-03 32→33, PC-04 43→44, PC-08 3→4
and PC-19 18→19. `xtask seams` verified 780 seams. `--gates photocraft`
returned 1 without reviews, 1 with one, 0 with both matching verdicts,
1 with a stale hash and 1 after removal. Both temporary reviews contained
only the verdict line. Neither remains. Real acceptance is pending.
[Validation log](/home/ash/.cache/p11g-1213/validation.log)

## Round 6 · 13 December 2026 UTC

**Paper · P5/PC-R1.** [PC035](photocraft.tsv#L34) has hash `6f9fcc39572a0c63` and
requests RB115 and RB116. RB85 rejected the low-alpha gap in Round 5. RB86 accepted
its recomputation. Round 6 adds a
separate conversion fixture so the eight original draws, their order and their input
bytes remain reproducible. The new tests cover the RB85 low-alpha floor and ceiling,
guarded return clamps, canonical TIFF bytes and the pinned one-command history jumps.
This section supersedes the admission, TIFF binding and computed-bit claims below.
[RB85 review](../RB85-pc-review.md) · [RB86 review](../RB86-pc-review.md)

### X70 admission and the fixed return tests

**Paper and measured.** Admission checks the input and reference separation only.
A missed fault control stops scoring. It contributes no rejection or redraw of an
input tuple. The probe removed the binary16-level filter, four quantizer predicates
and both approach-clamp predicates from admission. It regenerated all eight original
attempt numbers and all eight input hashes without them. The fixed quantizer control
has opaque `V=f32(0.3001)` with four `B=f32(0.7501)` taps, `s=f32(0.602)` and full
S, K, M and opacity at the centre. The case keeps M=128 at (0,0) for export. The
straight return errors for rounding strength to 0.005 and 0.01, rounding input red
to binary16 and rounding returned RGB to binary16 were **9.0000e−4, 9.0000e−4,
8.0614e−5 and 1.9923e−4**. Each exceeds 2e−5 on the fixed control.

**Measured.** Keep all 32 black T cases. Use the same four centres, two crossing
axes, two donor signs and both entries on three more backgrounds. The centre is the
background and exactly one crossing donor is `b±d`. The return is `b±d/4` at alpha 1.

| Background b | Donor offset d | Outward return | Guard caught |
|---|---:|---:|---|
| 0 | 2⁻¹⁴ | −2⁻¹⁶ | Floor for V ≥ 0 |
| 1 | 2⁻¹⁴ | 1 + 2⁻¹⁶ | Ceiling at V = 1 |
| 2⁻¹⁶ | 2⁻¹³ | −2⁻¹⁶ | Floor only for 0 < V ≤ 1 |
| 1 − 2⁻¹⁶ | 2⁻¹³ | 1 + 2⁻¹⁶ | Ceiling only for 0 ≤ V < 1 |

A clamp on `0≤V≤1` fails at both ends. The minimum straight error is
1.52587890625e−5. RB85's highlight guard has a fixed witness on every accepted
input. It no longer depends on random diagonal neighbours. With the old black T
alone, the upper guard and both strict guards escape T. Removing the white copy
alone lets the V=1-only guard pass T. Removing each near-endpoint copy alone lets
its strict guard pass T. The full-plane test compared all **128** cases and encoded
and decoded each TIFF. Each preserved the reference sample words and refused
Predictor 2. The original source and draw hashes are unaffected. D and L have
separate copies. T uses the original S ramp and M=128 at (0,0).

### X71 alpha × value and pinned conversion

**Paper.** V uses two 264×264 px bypass plates, each on a masked raster layer.
Use linear sRGB D65, RGB F32, a transparent backdrop, Normal, full opacity and fill,
72 px/in, the Round 5 ICC and TIFF setup, and exactly one visible raster layer.
Start with straight `(0.5,0.5,0.5,1)` everywhere. On both plates pack a block of 800
row-major pixels at each written alpha, starting at linear offset 264, zero-based.
Do not add row padding between blocks. M is 255 except for 128 at (0,0). There is
no stack or guest on V. Repeat in the transposed orientation with the mask transposed.
Each wrote 27 distinct positive alpha words, including its background and (0,0).
Source and mask determine these words as follows.

- Compute the f32 products of `{.375,.5,.75,.875,f32(230/255),1}` with `f32(m/255)`
  for `m∈{110,128,230,255}`. Add the f32 products of `{.5,.75}` with `f32(m/255)`
  for `m∈{51,153}`. Sort ascending and remove duplicates.
- The alpha words, in block order, are listed below. The first is `.5×f32(51/255)`,
  the D endpoint at 0.1. The first product set includes the endpoints of H's random
  source alpha envelope and its fixed alphas, mask levels and the T translucency.
- In the fixed plate use the **same** 800 H conversion samples, defined below, at
  every alpha. All three channels hold v. The full product has **21,600** pixels
  per orientation, comprising 27 × 764 listed values and 27 × 36 padding values.
  Each channel carries every pair. The five original 80×10 blocks within H still
  have their original words, positions and mask override.
- The second plate uses the same alpha blocks and three independent sample words
  per pixel. Start a separate SplitMix64 state at `seed xor 0xd1b54a32d192ed03`.
  For each alpha, then each sample, then R, G, B in order, use `pick(Nneg+Npos)`.
  `Nneg=bits(f32(.25))` and `Npos=bits(f32(1.25))+1`. For `i<Nneg`, the sample is
  `−from_bits(i+1)`. Otherwise use `from_bits(i−Nneg)`. This is uniform over the
  finite encoded values in the two stated intervals, with +0 included and −0 in
  the fixed list. Generate before transposing, using the same seed for both axes.

```text
3dcccccd 3e19999a 3e25a5a6 3e40c0c2 3e5cdcdd 3e808081 3e99999a 3ea5a5a6 3ead2d2d
3ec00000 3ec0c0c2 3ec14141 3ec735a4 3edcdcdd 3ee0e0e2 3ee66667 3ee6e6e7 3ee7ceb7
3f000000 3f008081 3f2d2d2d 3f400000 3f4a0a0a 3f5043b7 3f600000 3f66e6e7 3f800000
```

**Scope.** The fixed conversion product enumerates every positive alpha written by
V. H still compares each random plane. H's arbitrary per-pixel alpha words outside
these levels confer no full alpha × value claim. A conversion fault restricted to
an interior alpha band between the enumerated levels or to a missing value pair is
uncredited. A cutoff above 0.1 that floors every negative colour below the cutoff
hits the endpoint. The same holds for a ceiling on above-white colour. Positive
alpha below 0.1 and RGB at zero alpha carry no straight conversion credit. Outside
V, the existing mathematical tolerance applies to the computed stages. H credits
its finite fixtures and held comparisons, with no blanket claim for interior input
bands or sub-tolerance computed changes.

**Source.** In PhotoCraft `6f2c920b2f23`, the enabled M excludes the unmasked native
shortcut (`crates/io/src/flat.rs:1484–1502`) and the bare compositor copy
(`crates/compose/src/composite.rs:563–591`). With one raster layer, the masked row
path reads straight RGB F32, multiplies alpha by M and uses the Normal kernel
(`composite.rs:364–383,906–923`, `crates/raster/src/lib.rs:1753–1763`). Mask values
use division by 255 in `crates/color/src/lib.rs:125–131` through
`crates/compose/src/extents.rs:336–354`, `crates/doc/src/lib.rs:277–295` and
`crates/raster/src/lib.rs:1145–1175`. Scalar and
lane order are explicit in `crates/compose/src/psblend.rs:232–258,270–308`.
The finite F32 file write copies the four words in `flat.rs:1774–1781,1835–1866`.
For both imports, ExtraSamples 2 leaves the TIFF pixels straight. The decoder's
unpremultiply branch requires ExtraSamples 1. The matching RGBA32F layout flows
through `flat.rs:666–694,775–794,1039–1056,1084–1096,1364–1375,1436–1444` and
craft-libs `fe49a1892664` `crates/image-codecs/src/codecs/tiff/{decode.rs:617,887,bands.rs:449–452}`.

**Paper and measured.** At each V pixel calculate `a=f32(source alpha×f32(M/255))`,
`inv=f32(1/a)` and `q=f32(f32(+0+f32(a×v))×inv)`. Round each operation to nearest
binary32 with ties to even. Normal over the transparent backdrop supplies the added
+0. Apply the bit expectation to the actual CPU preview consumer, the captured writer
input, the independent TIFF decode and the stored native pixels after reimport.
Compare `q` with `v` in straight units and `q·a` with `v·a` in associated units as
well. The pinned operations and input words decide the computed output bits. The
initial input and writer's exact copies preserve their supplied finite words. The
computed +0 for a −0 input is legitimate where the pinned sum produces it.

| α and witness | Correct model at the decisive condition | Fault error |
|---|---|---|
| f32(0.1), v = −0.25 | `be800000` after the f32 round trip | 0.25 straight, 0.02500000037 associated when floored |
| f32(0.1), v = 1.25 | Above-white result survives with straight error ≤ 1.1921e−7 | 0.25 straight, 0.02500000037 associated when clipped |
| f32(.375×f32(128/255)) = `3e40c0c2`, v = 1 + 2⁻¹⁵ | Exact above-white input-derived reference word | 3.0517578125e−5 straight, 5.7444858612e−6 associated when clipped |

Across the fixed and independent random plates the modeled straight error was at
most **1.1921e−7**. The largest associated error was **1.0753e−7**. Those maxima
bound the low-alpha round-trip error below 1e−5. At alpha 0.1 the two stronger
discriminators have a margin in both domains. The small low-alpha endpoint
discriminators and the third fault above need the separate straight comparison or
the exact word check. Straight and associated comparisons have different jobs.

The scratch probe rejected floor, clip and the single alpha/value fault at each of
the writer, reader and straight conversion boundaries on all 16 replays. Those are
144 modeled rejections. Replacing all sub-third-alpha block colours by 0.5 lets
both threshold faults pass V on the fixed and random plates. Replacing only the
`3e40c0c2` and `1+2⁻¹⁵` entry by 0.5 lets the third fault pass the fixed plate.
None of the held random V plates or old baseline files exposes that third fault. These isolates compare decoded
words as well as `q` and `q·a`. The installed PhotoCraft importer and compositor
have not been run.

### Whole-file TIFF binding

**Source and measured.** The canonical encoder is the same tiff 0.11.3 call order in
[Round 5](#tiff-setup-and-measured-layout). Its producer payload is the captured
finite straight F32 words, with the V expectation also derived independently from
the input bits. Read each delivered stream through close. Re-encode with the pinned
encoder and require the frozen file's complete length, SHA-256 and bytes to agree.
Then check the independently decoded fields and samples, and require the source-traced
PhotoCraft reopen. For V derive source TIFFs from the straight fixture words and
output TIFFs from the pinned f32 compositor formula above. Use the 648-byte linear
ICC with SHA-256 `34af3367e14e1d8e67d87441a0e38e5197c65cdb5dd32316d91f5cda49c0ac19`.
The only physical layout is 1,116,054 bytes, with IFD at 1,115,856, Predictor 1 and
strips at `[688,1001776]`. The two strip sizes are `[1001088,114048]`. Re-encoding
all replay baselines gave identical entire files. Seed 1213 attempt 2 normal still
gives `a62f8ed42aeaa0f938d90cb4b6d93769026108c8703dd1e27e5e01f16ce84f0c`.

Moving the IFD by 2 bytes with its header pointer, swapping the BitsPerSample and
SampleFormat arrays with their offsets, and zeroing the superseded 1/1 rationals preserved
all decoded fields and 278,784 sample words. All 48 such files failed the byte
binding. A field-and-sample-only check passed them. RB75's strip offset and XMP
controls, required RowsPerStrip 237 and 237/27 split still fail or pass as specified.

### X71 history and other pairs

**Source.** At PhotoCraft `6f2c920b2f23`, `crates/engine-core/src/install.rs:89–93`
registers the History command groups. `cmd/table/core/edit_menu.rs:6–7` registers
`edit.undo` and `edit.redo` with empty parameters. `cmd/history_cmds.rs:243–305`
registers the aliases and the destructive and snapshot operations. The panel's
`history.stepBackward` and `history.stepForward` make one call at
`cmd/history_menu_cmds.rs:22–33,66–86`. `history.selectState` accepts a state index in
**one command** in `cmd/history_select_cmds.rs:94–104`. Its implementation moves
back or forward and installs the reached document, target, revision and damage once
at `:22–86`. `history.deleteState` can travel backward across multiple rows and
clears their Redo descendants (`cmd/history_cmds.rs:60–87`). `history.selectSnapshot`
creates a new history step from a full snapshot under the same document ID
(`:174–199`). `history.clear` changes the history list without a pixel edit and
ordinary Undo restores it (`cmd/history_menu_cmds.rs:35–48`,
`session/history.rs:22–52`). `history.options` and `history.setSource` configure
history and the History Brush. Snapshot naming and removal edit snapshot metadata.
`history.newDocument` opens a different target. The linear same-document cache
claim excludes those settings and different targets.

**Paper.** On each sink from its own primed mixed state, use 17 command deliveries
for each live class c. Write i for the recorded baseline index, i+1 after editing c
and i+2 after changing the next class cyclically in `[P,s,o,S,K,M]`. Compare history
state and the first plane to the reached state after every command, including each
native cursor jump. A restore must exercise the pinned command path directly.

| Independent path | Deliveries per class and sink |
|---|---:|
| Undo/Redo, the history aliases, panel steps, and a one-state `history.selectState` pair | 8 |
| Multi-state `history.selectState` from i+2 to i and back | 2 |
| `history.deleteState` at i+1 from i+1 and from i+2, on separate histories | 2 |
| Full `history.selectSnapshot` after editing c, then Undo and Redo that new row | 3 |
| `history.clear`, then Undo of Clear | 2 |

D and U apply the single-step, one-row deletion, snapshot and clear tests around
each of Apply and the M edit. Their multi-step tests span both consecutive edits.
Check baked pixels and any hidden record in all reached states. Separate starts avoid destructive-path contamination.
The six live classes cost 102 first comparisons per sink and orientation per draw
for the history extension. The model checked 1,632 comparisons for those classes
over eight draws and the two replay axes. The smallest modeled difference for a
content-changing command was 0.0132357 in associated units. A fault that reuses the starting plane
only on a two-state forward select involving strength fails all 16 models. Removing
that history/class pair lets it pass. The model compares reference planes and
planned transitions. Native history, damage and cache consumption remain open.

| Axes credited together | Coverage argument |
|---|---|
| Six cached classes, baseline/walk | All 64 subsets include each of the four pairs for each two classes. All 192 forward subset edges and 12 branch comparisons retain their reference admission. |
| Isolated offsets and other five mixed values | Every moving edge visits each signed offset from all six covering starts. Each pair of other bits sees 00, 01, 10 and 11 in `00000,11001,10101,10010,01111,01110`. |
| History operation × mixed class | Each named operation runs for every one of the six classes on both sinks at the prescribed checkpoint. Multi-state jumps take both directions and span c. |
| T witness dimensions | Every background, centre, crossing axis, sign and entry occurs. Full-plane normal checking keeps the coverage ramp and mask. |
| V alpha × v and channel | Every alpha block carries the identical fixed list in each channel on both axes. The separate random plate samples the same alpha levels. |
| TIFF encoding × captured pixel payload | Pinned standalone re-encoding is a function of the exact payload and fixed encoder options. Equality of full byte strings implies equality of every field and sample for that payload. |

The third live setting earns branch coverage only at the stated coordinates. The
history additions test baseline/walk states. Other third-value and history
combinations are uncredited. The row leaves unproved pairs and any
unenumerated interaction requiring three axes uncredited. Geometry uses identity,
x-flip, y-flip, half-turn and constructed transpose, keeping tile origin fixed and
transforming the fixture, edit and oracle together. The offline replay measured
identity and transpose. The reflected first-delivery routes remain paper checks.

### Replay eight held draws

**Measured.** The following recipe makes both the candidates and all admitted
inputs. It uses no private artifacts. Use one 64-bit state per seed, initialized
at that seed. The measured seeds are the integers 1213 through 1220 inclusive.
Every SplitMix64 word is the high 32 bits after these operations, with unsigned
64-bit wrap and logical shifts.

```text
state += 0x9e3779b97f4a7c15
q = state
q = (q xor (q >> 30)) * 0xbf58476d1ce4e5b9
q = (q xor (q >> 27)) * 0x94d049bb133111eb
word = (q xor (q >> 31)) >> 32
pick(n) = first word >= 2^32 mod n, reduced mod n
```

1. Consume a word as salt, then one each for the low and high checker levels.
   For lo=0.1 and then 0.8, compute `f32(lo+(word/2^32)×0.1)` in binary64 before the
   nearest-even cast. For baseline, walk and branch in that order draw
   `f32((602+5×pick(60)+pick(2))/1000)` and `f32((60+pick(31))/100)` for s and o.
   Baseline edges are each 256 px. Walk edges add one pick from `[-3,-2,-1,1,2,3]`
   to 256 px. Branch edges add one pick from `[-4,4]`. Consume the three independent
   offsets in S,K,M order for each tuple after s,o. The respective plates are P0,
   P1 and P2. Shuffle `[P,s,o,S,K,M]` with a descending Fisher–Yates swap from j=5
   down to 1 against `pick(j+1)`. Consume the entire tuple and shuffle before
   testing admission. Shape the reference fixture as specified further below.
2. Require all three pairwise s differences ≥0.025 and all three o differences
   ≥0.06, computed from their f32 values in binary64. The edge offset sets are
   disjoint and all plate indices differ. Together these rules give each class a
   distinct third value for any shuffle. Test the signed crosses in the three
   mixed tuples, the 64 binary subsets and the six branches. At each retained
   stage, the negative centre is below −2e−5 and the positive centre above
   1+2e−5, on every channel after its f32 cast. The four endpoint and approach
   checks, their storage, and the unchanged conversion pixels must satisfy the
   reference comparison and footprints. Apply these same conditions on every
   isolated or shifted state. Respect the D or L factors stated below.
3. In the mixed profile build each binary subset using the base values for absent
   classes and walk values for present classes. For each zero bit, compare its
   entire plane to the plane after setting that bit. For every class c, from the
   state with only c at baseline, give c its third value. Compare to that parent
   and to the state with all six at walk. These are 192 + 12 comparisons. Each
   maximum absolute channel difference exceeds 2e−5. For every edge transition
   check the same margin at **each** crossed column on rows 3 and 259. Count edge
   columns from the smaller through the larger minus one, including the larger
   for a soft edge. Reverse transitions have the same absolute separation.
4. Isolate each of S,K,M at signed offsets −3, −2, −1, +1, +2, +3 px. Start at
   edge 256. In mixed, use `00000,11001,10101,10010,01111,01110` on the other
   five classes in canonical order, with 0=base and 1=walk. In sharp and soft, use
   the mixed baseline tuple and constant high codes for the other masks. Check
   whole-plane and crossed-band separation on the move and restore. For baked
   D repeat the single-edge tests for S and M at all three baseline profiles.
   With D, keep the layer mask separate from the baked pixels.
5. At the mixed baseline translate the source by each of ±1 px while holding
   K,M,S in canvas space. Crop and fill the exposed strip with transparent
   black. Test each column of both dense rows on the move. At that moved state
   change S from 256 to 257 for +1 and to 255 for −1. Test the corresponding
   crossed column (256 or 255) on both dense rows. Restore the original state.
   In transpose exchange axes and row/column tests. Symmetric copies apply the
   coordinate transforms specified above. The admission compares only reference
   separation and fixture validity. T, V, fixed quantizer controls and all faults
   are scored independently of attempt selection. Continue the stream on any
   failed reference admission. Fail setup if no attempt is admitted in 100.

**H fixture.** Pixel origin is at top left, x right and y down, 264×264 px.
Reset 32-bit z to salt for each plate. Advance `z=(1664525z+1013904223) mod 2^32`
before each scalar `u=floor(z/256)/2^24`. Read four in row-major pixel order.
Set straight P to `(level[(x+y) mod 2]+u1/16,u2,u3,.375+u4/2)`, each rounded to
f32. The bits for `u4=(2^22+j)/2^24`, with j=1 and 3, calibrate the alpha cast
as `3f000000` and `3f000002`. That check consumes no word. Apply these overrides
in order, with all greys written to all three RGB channels.

- Put `(1,0,0,.5)` at `(0,128),(263,128),(128,0),(128,263)`. Each in-frame axial
  neighbour is `(0,0,0,.5)`.
- Set eight opaque centres and their four axial neighbours as follows. At
  `(32,32)`, centre/donor is `−.25/−.125`. At `(64,64)` it is `1.25/1.125`.
  At `(96,96)` both are `−.25`. At `(160,160)` both are `1.25`. At `(192,192)`
  use `−.25` and `−.25+2⁻¹⁵`. At `(224,224)` use `1.25` and `1.25−2⁻¹⁵`.
  At `(224,32)` use `−.25+2⁻¹⁵` and `−.25`. At `(32,224)` use `1.25−2⁻¹⁵` and `1.25`.
- Put five successive 80×10 blocks at x=112..191 and y=32..81 inclusive, in
  top-to-bottom order at alpha `.375,.5,.75,f32(230/255),1`. For each block start
  the RGB list with `−.25, −2⁻¹⁵, +0, 1, 1+2⁻¹⁵, 1.25, −0, −2⁻¹⁴⁹, +2⁻¹⁴⁹`.
  For exponent e=−126 through 0 append the positive word before `2^e`, the word
  for `2^e` and the word after `2^e`. For each appended v≤.25 append −v immediately
  after v. The 9 starting values and 381 positive and 374 negative additions make
  764 before padding. Pad to 800 with RGB 0.5.
- Replace the aligned 2×2 block at `(254,254)` with the four RGBA tuples
  `(1,2,6,4),(7,6,2,4),(6,4,5,4),(2,1,4,4)`, divided by 8. Place item `(j+i) mod 4`
  at row-major block index j for plate Pi. These four pixels are the only
  difference between P0, P1 and P2, and their aligned mean is constant.

Mixed S,K,M store Grey8 codes `210,190,230` below their respective exclusive
edges, `70,90,110` at and past them. Sharp moving masks use 255 below the edge,
0 at and past it. Soft is the same with 128 at the edge. Convert each byte with
`f32(code/255)`. After all mask setup override S=0 and M=255 in `[110,193]×[31,82]`.
K stays as drawn. Translate only P for placement edits. The protected rectangle
covers the H conversion pixels after either one-pixel translation. Transpose or
reflect the finished sources and masks together for the other axis or symmetry.
Check separation of all eight crosses, border impulses, conversion rectangle,
dense rows, swept edge bands and the aligned 2×2 block, under both translations.

The independent reference uses four axial neighbours from the original placed
input with clamped frame coordinates. `J(t)=V+t(B−V)` where B is their straight
arithmetic mean in binary64. The input alpha is preserved until layer masking.
D's guest factor is s at active selection and the host stores J(sS). L's guest
factor is sS, then host opacity yields J(osS), then stack mask yields J(KosS).
An absent K is 1. Bypass uses V. With stored or stack RGB w, C is `(aM·w,aM)`.
At a transparent input use associated black. Compare all components to their
own straight or associated references within 1e−5. Stage-oracle arithmetic is
binary64 in the numerical model. For the documented H baseline TIFF calibration
compute C in binary64, divide its RGB by positive alpha, then cast all four
components to f32. V has its own exact input-derived conversion above. The
physical TIFF structure, ICC and encoder setup for both are in the Round 5 table.

The tuples below list seed, attempt, salt, both level words, then three groups of
plate index, strength word, opacity word and S,K,M edge in px, followed by order.
Words are hexadecimal f32. Replay from these exact words. Neither transpose nor
history schedules consume draw words. Rebuild input files and masks from the
recipe and compare independently of admission.

```text
1213 2 680021562 3e16d814 3f526a5d 0 3f1ba5e3 3f2b851f 256 256 256 1 3f5e353f 3f19999a 258 254 258 2 3f245a1d 3f666666 252 260 260 M K S o s P
1214 3 1357646868 3e06703e 3f5d1a3a 0 3f283127 3f4f5c29 256 256 256 1 3f3f3b64 3f400000 253 255 253 2 3f516873 3f1c28f6 252 252 252 o S M P s K
1215 8 4139742371 3de6e84a 3f5593e0 0 3f449ba6 3f2e147b 256 256 256 1 3f1e353f 3f3d70a4 255 259 253 2 3f5f7cee 3f570a3d 260 260 252 P o S M K s
1216 21 3256915956 3e4b37bb 3f53f15f 0 3f645a1d 3f547ae1 256 256 256 1 3f1ba5e3 3f63d70a 257 254 253 2 3f3cac08 3f28f5c3 260 252 260 S o P s K M
1217 16 3050871700 3e045f6e 3f589195 0 3f5b645a 3f63d70a 256 256 256 1 3f326e98 3f1eb852 254 257 254 2 3f283127 3f2e147b 260 252 252 s P M K S o
1218 2 85261019 3e3b1a25 3f4ee3cc 0 3f5020c5 3f6147ae 256 256 256 1 3f25e354 3f2147ae 254 253 258 2 3f5ced91 3f30a3d7 252 260 260 K S M s o P
1219 7 1037940627 3def65f0 3f540443 0 3f4ed917 3f1c28f6 256 256 256 1 3f3a1cac 3f570a3d 253 255 253 2 3f245a1d 3f3ae148 252 260 260 P M K o s S
1220 5 3781616786 3e3c6197 3f524b5c 0 3f25e354 3f47ae14 256 256 256 1 3f608312 3f28f5c3 257 258 255 2 3f1df3b6 3f570a3d 252 260 260 K M s S P o
```

The H SHA-256 input sequence is original then transposed. For each orientation
concatenate P0,P1,P2 straight little-endian row-major RGBA32F, then the three
mixed tuples' row-major Grey8 masks with S,K,M in order per tuple. The results
match RB86's first two values and all six other Round 5 hashes.

```text
1213 5fac6c7c185560c1d8fc330677773b45a67441a609cad0ca46f19b43d1b26cc7
1214 60a4f815e870e3726a46706448af459ef76555ea3524d12cfab33051c46ab5d0
1215 1630ea7322adf71399c2f7aa611b6dcf525a08f532434f707edcbdfc62df20cf
1216 a5372e63e810b9691eed859659bfacd2c2b864cb3beae807885b11196fde7a02
1217 98ded54985eb277998bf5cf6d45c58f286504eb69e7072c20bcc8bb826980312
1218 2aa358af3e5a14306b63686dc168f150213a021df06d5851cd140650292dd98d
1219 de1806d08e8a24be1665af3741da99b5df14488a55d105809966df2a5c3d05d6
1220 d14b49e8c6d60304ae0321f6c5e2a07f13a726c9b18103fe2a7cea4c6b067f13
```

V digests each concatenate fixed input TIFF, fixed output TIFF, random input
TIFF and random output TIFF, in that order, indexed by seed and orientation.
Every member has the pinned full-file encoding with the file size above. The
mask is deterministic and only soft at (0,0). These hashes include layouts and
all four F32 sample words per pixel.

```text
1213 normal 887c05375e18727d276bd9e14dced69bb04c0c4f65355a23c6705c6c569be686
1213 transpose 9cf073765ce2856e9786b2674eb5e3cc1f79af0fe21237abed888a79ec1b0ea1
1214 normal c2224a3b7775cefda7841d3e1aa59a6d8df3790e3806c755b89967bf6cfe31be
1214 transpose 469df01013d3e0336383d2215e4f90fc1d5ba1ddf53e973d8907fb30f97421d3
1215 normal e5d7c5486b45afdc857effe06c66e27d73933b3b272dda4e7f8c1a713b65927b
1215 transpose 6b03e883246d47362a660e3f67de2685037a7760ecd8d75fa24786b4a89d7e60
1216 normal 835e366c41210dd6a8e82f0172043d663d44bd9e1325ab1974b2ab9c3c9e3900
1216 transpose 2adcd73a5b55c10e7fc3bd1d300df12cf6db24da2150abb3f99872d009b7e6bf
1217 normal 80ac3032072eb9219a728eae4be316b595c310f050afc78f7f7a4c6649e5763b
1217 transpose bffa96b3b526e74d738882a675a08ec8f061e3f408018a38fe6b244d47aa1abd
1218 normal 1b153f3acfcc290ceeb3bddfcb752049aaa116296872542a5c91b33acd82bff9
1218 transpose 0e06e8f40caf5469177f889acfd9c89ef436c0966067a034b91c38385b0e1781
1219 normal 6826c7c0b03d0c7505a6a1afbc0a8b13ac90d72795b4e9927528caf9f12f0add
1219 transpose aacd3cd6d7cdf69ec327fb71890201f30b27f093b3d2cc9a3c8e9666f2f673ea
1220 normal 8f79b76c3bfb5ff37ae27f8c99c05a33e9519a6e8999787ec101956fdf6c1011
1220 transpose 0c74f71bc434e30630684eb46d03f040496a59d56200ff1cdd557b91eeb316c8
```

### Replay results and limits

**Measured.** All 16 reference replays passed. The original catalogue rejected
1,024 of 1,024 faults and passed all 112 additional checks. Round 6 added 144
conversion rejections and 48 whole-file rejections in those replays. The binary16
and strength controls, the fixed T ablations and the new history discriminator
also passed their expected outcomes on all replays. Both standalone Rust tests
passed, including the 128 full-plane T TIFFs. The reference kept the minimum H
transition and band margins, the exact calibration bits, the eight footprints and
the 4,000 original conversion pixels. RB40's historical final errors at the first
two seeds are 0.0640026218 and 0.0861363252. The largest reference stage error on H
is 1.751e−7. [Replay log](/home/ash/.cache/p11f-1213/run.log) · [Model checks](/home/ash/.cache/p11f-1213/results) · [Tests](/home/ash/.cache/p11f-1213/test.log)

**Measured.** Re-ran the RB86 independent probe in a scratch copy. Both replay
hashes, all printed repair and approach values, cap ablations, TIFF offsets and
byte lengths, isolation and 32 black T comparisons passed. The older rejection
mechanisms also remain covered. RB29 and RB30 keep D/U/F, stale damage and
whole-plane first delivery. RB39 and RB40 keep homogeneous endpoints and resolution.
RB60 and RB61 keep the changed-sample caps and exact RowsPerStrip/ICC. RB75 and
RB76 keep the cap direction crosses, 237/27 split, four added seams and original
recorded inputs. [RB86 recomputation log](/home/ash/.cache/p11f-1213/rb86.log)

**Reproduce.** From `~/.cache/p11f-1213`, `bash run` builds offline with three jobs,
generates the tuples from seeds, compares replay input bytes and runs the held
reference and control suites. The inherited input-model driver `src/main.rs` has
SHA-256 `fe4221b04fe2e0742918c50f8adb212cad623b1e394b198e9e5446b33f2493b2`. The Round 6 probe `src/round6.rs` has SHA-256 `5ec2234479488d4ada3b384be353cf10fb730c7007cdbdd8c628453fc110a667`. The
pinned `Cargo.lock` hash is `036e69ff9f25c6f91874ebee006bb552cd5618625a79785da4c52dae8dea8c85`.
The recipe and tuples above permit independent reconstruction. No scratch copy is
needed to derive the fixtures. [Driver](/home/ash/.cache/p11f-1213/src/main.rs) · [Round 6 probe](/home/ash/.cache/p11f-1213/src/round6.rs)

**Source → paper.** The four extra PhotoCraft seams still select Pixels and Mask
(PC-03), bind edit and native history (PC-04), replace the equal-mean embedded inputs
(PC-08) and check the proposed Normal opacity mix (PC-19). The host workflow is the
selected four-neighbour repair. It supplies `Coverage::Selection` to `raster.effect`,
`plan`, `Raster::kernels` and `g.kernel` under access family **none**. A no-op leaves
both scratches black. Native history and TIFF file operations belong to the host.
The finite held full-plane comparison follows X66. Per-sink reuse, first delivery,
exact input binding, branch and damaged bands follow X67 and the MX3 checklist.
V and whole-file checks address MX1's wrong arithmetic, ambiguous domains and
unbound canonical bytes. The source and permission trace above and X69's actual
operand checks remain required. [Workflow](../../../needs/checks/photocraft-workflows.md#L95) · [MX1](../MX1-finding-classes.md) · [MX3](../MX3-x67-checklist.md) · [RN2](../RN2-runner-contract.md)

**Unverified.** PhotoCraft, the Wasm guest, the candidate's CPU preview and export,
the native reader, native history, actual cache tiers and final publication have
yet to pass the runner. The scratch probe exercises the tiff 0.11.3 encoder,
independent strip decoding and the stated pixel, layout and history models. It
cannot establish consumed operands or production first delivery. Two independent
reviews at the new hash are still required. Status remains `paper+converted`.

### Scratch validation

**Measured, 20:58 UTC.** The study has 100 data rows and 12 columns. Only PC035
(line 34) differs from the installed study. Only acceptance and evidence differ
from Round 5. `xtask joins docs` passed with the row in scratch joins and gates.
Relative to the installed report, the only changes are seams PC-03 32→33, PC-04
43→44, PC-08 3→4 and PC-19 18→19. `xtask seams <scratch>/joins ..` verified **780**
seams. The row and scratch join hash agree. `--gates photocraft` returned
**1, 1, 0, 1, 1** with no reviews, one stand-in, two accepting stand-ins, one stale
hash and after cleanup, respectively. Both stand-ins contained only the verdict
line and were deleted. [Scratch validation log](/home/ash/.cache/p11f-1213/validation.log)

## Round 5 · 13 December 2026 UTC

**Paper · P5/PC-R1.** [PC035](photocraft.tsv#L34) now has hash `e1f6a25e81c26388`.
[RB75](../RB75-pc-review.md) rejected Round 4. [RB76](../RB76-pc-review.md) accepted
the same hash, `7543151c1033c821`, after checking two draws and the strip arithmetic.
The actual encoder settles the offset question. All three RB75 faults now have
discriminators on every draw. The grid stays 264×264 px. The [manifest](gates-photocraft.tsv#L2)
requests RB85 and RB86. Status stays `paper+converted`. This round supersedes conflicting
claims below, including Round 4’s account of when the encoder writes tag data.

### TIFF setup and measured layout

**Source.** PhotoCraft `6f2c920b2f23`, paths under `crates/`. Both File › New and New
from Clipboard add XMP (`engine-core/src/cmd/table/store/file_menu.rs:69` and
`edit_cmds.rs:895`). Instead, open a flat RGBA32F TIFF containing the fixture pixels,
72 px/in and the linear profile, with no XMP or other optional metadata.
`io/src/flat.rs:666–694,887–917,1319–1355` traces `import_tiff_page_with_options`
through matching-layout writes to `single_layer_document`, which takes the file’s
metadata. Construct the embedded native sources from these imports. Check metadata
before saving and after reopening. The export takes the document resolution and XMP
at `flat.rs:1727–1737`. The layer mask excludes the unmasked raster shortcut at
`flat.rs:1484–1502`. The CPU path calls `render_bands` and copies finite straight
RGB and alpha words at `flat.rs:1774–1781,1822–1867`. The TIFF options and absence
of extra channels matter at `io/src/tiff_layers.rs:755–769,791–795`.

**Source and measurement.** PhotoCraft `Cargo.lock:1910–1912,8999–9002` pins craft-libs
`fe49a1892664` and tiff 0.11.3. Under craft-libs `crates/image-codecs/src/`,
`options.rs:332–340` enables metadata and ICC. `codecs/tiff/encode.rs:597–648,680–692`
selects the encoder, `:381–409` selects RGBA32Float and `:294–349` gives the order in
`write_one`. The [offline probe](/home/ash/.cache/p11e-1213/src/main.rs:1540) used
the cached tiff crate with default features off. This is the complete positive call order.

1. Use `TiffEncoder::new(&mut cursor).with_compression(Compression::Uncompressed).with_predictor(Predictor::None)`.
2. Call `new_image::<RGBA32Float>(264, 264)`. No EXIF or GPS subdirectories precede it.
3. Set `resolution_unit(ResolutionUnit::Inch)`, then `x_resolution` and `y_resolution`, each with `Rational { n: 72000, d: 1000 }`.
4. Get `im.encoder()`. Call `write_tag(Tag::ExtraSamples, &[2u16][..])`, then `write_tag(Tag::IccProfile, Undefined(ICC))` with the same 648 bytes as Round 4. There are no further optional tags.
5. Call `im.write_data` once on the interleaved straight f32 samples.

**Measured.** The [seed 1213 source TIFF](/home/ash/.cache/p11e-1213/raw/1213-normal/input.tif)
has SHA-256 `08b4721256035af26e74d2e6998d588ecaee0ab3763e1e17731e7c3768ef2a0e`.
The [written calibration file](/home/ash/.cache/p11e-1213/raw/1213-normal/baseline.tif)
has SHA-256 `a62f8ed42aeaa0f938d90cb4b6d93769026108c8703dd1e27e5e01f16ce84f0c`.
Its input is seed 1213, attempt 2, original axis, live mixed baseline P0. Compute
C in binary64, divide its RGB by its positive alpha, then cast the four straight
components to f32. The digest identifies this measurement only. For each candidate file
compare the actual captured CPU words to its delivered samples and hash that file.

| Half-open byte range | Measured contents |
|---|---|
| [0,8) | Classic little-endian header |
| [8,24) | Two superseded 1/1 rationals |
| [24,40) | Two 72000/1000 rationals |
| [40,688) | Linear sRGB ICC, SHA-256 `34af3367e14e1d8e67d87441a0e38e5197c65cdb5dd32316d91f5cda49c0ac19` |
| [688,1001776) | 237 rows × 4,224 bytes = 1,001,088 bytes |
| [1001776,1115824) | 27 rows × 4,224 bytes = 114,048 bytes |
| [1115824,1115856) | Four arrays of 8 bytes each |
| [1115856,1116054) | 16 directory entries with count and zero next offset |

**Source.** In tiff 0.11.3 `src/encoder/mod.rs:295–315,482–505`, a value larger
than the 4-byte slot is written as soon as its tag is set. Replacing a tag leaves
its earlier bytes in place. Lines 668–699 give 237 rows per strip and the default
resolution. Lines 766–784 record the actual strip positions. Lines 875–916 write
the four arrays. Thus 8 + 16 + 16 + 648 = 688. The strip sizes RB76 checked stand.

**Measured controls.** On all 16 replays the independent strip reader recovered
278,784 identical f32 words from each of the old-offset, reversed-order, 2-byte-gap
and single-strip rewrites. The first three failed `StripOffsets`. The last failed
`RowsPerStrip`. A 12-byte dummy XMP packet written after the ICC moved the offsets
to [700, 1,001,788] and failed tag 700. Its size says nothing about the size of
PhotoCraft’s starting packet. Changing each of the 16 entries in a real baseline
file separately gave 256 refusals. The 1 px/in, centimetre unit, changed and
missing tag 278 and one-strip controls all still fail. The probe reads bytes
itself. Reopening the constructed files in PhotoCraft remains unverified.

### Both repair directions and the conversion region

**Paper and measurement.** The two new opaque crosses exchange sites on transpose.
At (224,32) the centre is −0.25 + 2⁻¹⁵ with four donors at −0.25. At (32,224)
the centre is 1.25 − 2⁻¹⁵ with four donors at 1.25. With f = s for D and f = sS
for L, J lies (1−f) × 2⁻¹⁵ inside the endpoint. The smallest possible f there
is f32(0.602) × f32(210/255), so the distance is at most 1.54e−5. The older
(192,192) and (224,224) centres move away from the endpoints by at most 2.75e−5.
Even the latter leave more than the 1e−5 tolerance to a cap 3.8e−5 inside.
Compare the return before any mix, separately in each channel.

| Model fault | Measured result over eight draws × two axes |
|---|---|
| RB75 clips rising repairs at 1.125 and falling repairs at −0.125, exempting zero work | Passed all 16 old-plate controls. Failed all 16 new ones. The smallest error among 64 baseline centre checks was 0.1249847628. Both one-sided variants failed separately. |
| Same direction rule with the cap 3.8e−5 inside each endpoint | Failed all 16. Minimum baseline error 2.27607e−5. The two approach centres also rejected both cap widths throughout admission. |
| RB60 preserves unchanged samples, caps changes at [−0.20,1.20] or [−0.2499,1.2499] | Each passed 16 Round 3 controls. Both failed all current replays. Minimum errors at the older repair centres were 0.049972731 and 7.278e−5. |
| RB39 unconditional caps at [−0.24,1.24] and [−0.2499,1.2499] | Both passed 16 Round 2 controls and failed all current replays. The homogeneous centres still test both endpoints before masking. |
| Floor negatives or clip above-white only below alpha 0.85 | Both failed separately and together on all 16. Seed 1213 first lost −0.25 at (112,32) and 1+2⁻¹⁵ at (116,32), each at alpha 0.375. Extra multiplication and division by partial alpha failed too. |

**Measured.** The [conversion region](/home/ash/.cache/p11e-1213/src/main.rs:147) has
4,000 pixels. Each of five alphas gets the six requested greys, both zero signs,
the smallest signed subnormals and values immediately around every in-range normal
power of two, followed by padding. The 9 starting values plus 381 positive and 374
negative entries give 764 before padding. All RGB channels carry each value. The
independent byte check also read the 30 required grey/alpha pairs directly from
each written baseline. The bypass and active regions agree across all 16 files.
Differences confined to signed zero or subnormals in computed results stay below
numerical credit. The file copy must still preserve the actual finite producer words.

**Isolation, measured.** In untransposed coordinates, the region occupies x=112–191,
y=32–81. Its full halo over translations −1, 0, +1 px fits in x=110–193, y=31–82.
The last mask operation fixes S=0 and M=255 there. K is untouched. Everything
transposes together except that a placement edit moves only the source. No cross
or impulse enters the rectangle. The nearest cross footprint leaves at least
12 clear pixels to it in the Chebyshev metric. Centres are at least 32 px apart.
The nearest cross tap leaves 27 clear rows to either dense line and 26 clear
columns to edge 252 at identity, 25 after +1 px, 27 after −1 px. The same
bounds apply after exchanging axes. The protected rectangle itself leaves 27
clear rows to row 3 and 58 clear columns to edge 252. All are disjoint from
the aligned block at (254,254). The [geometry check](/home/ash/.cache/p11e-1213/src/main.rs:1901)
tests these positions on both axes. The [stage check](/home/ash/.cache/p11e-1213/src/main.rs:319)
follows the conversion sites and crosses through every tested state.

### Held replay and prior findings

**Measured.** Every admitted tuple matched Round 4 byte for byte. The fields below
are seed, attempt, salt, both level words, then three groups of plate index,
strength word, opacity word and S, K, M edges in px, then the order. Words are
hexadecimal f32 bits. In particular the first two tuples match RB76’s replay.

```text
1213 2 680021562 3e16d814 3f526a5d 0 3f1ba5e3 3f2b851f 256 256 256 1 3f5e353f 3f19999a 258 254 258 2 3f245a1d 3f666666 252 260 260 M K S o s P
1214 3 1357646868 3e06703e 3f5d1a3a 0 3f283127 3f4f5c29 256 256 256 1 3f3f3b64 3f400000 253 255 253 2 3f516873 3f1c28f6 252 252 252 o S M P s K
1215 8 4139742371 3de6e84a 3f5593e0 0 3f449ba6 3f2e147b 256 256 256 1 3f1e353f 3f3d70a4 255 259 253 2 3f5f7cee 3f570a3d 260 260 252 P o S M K s
1216 21 3256915956 3e4b37bb 3f53f15f 0 3f645a1d 3f547ae1 256 256 256 1 3f1ba5e3 3f63d70a 257 254 253 2 3f3cac08 3f28f5c3 260 252 260 S o P s K M
1217 16 3050871700 3e045f6e 3f589195 0 3f5b645a 3f63d70a 256 256 256 1 3f326e98 3f1eb852 254 257 254 2 3f283127 3f2e147b 260 252 252 s P M K S o
1218 2 85261019 3e3b1a25 3f4ee3cc 0 3f5020c5 3f6147ae 256 256 256 1 3f25e354 3f2147ae 254 253 258 2 3f5ced91 3f30a3d7 252 260 260 K S M s o P
1219 7 1037940627 3def65f0 3f540443 0 3f4ed917 3f1c28f6 256 256 256 1 3f3a1cac 3f570a3d 253 255 253 2 3f245a1d 3f3ae148 252 260 260 P M K o s S
1220 5 3781616786 3e3c6197 3f524b5c 0 3f25e354 3f47ae14 256 256 256 1 3f608312 3f28f5c3 257 258 255 2 3f1df3b6 3f570a3d 252 260 260 K M s S P o
```

**Measured.** The new plate and masks change all eight SHA-256 digests. For each
seed concatenate original then transposed. Within each orientation use P0, P1, P2
straight little-endian RGBA32F, then the three mixed tuples’ Grey8 masks in S,K,M
order. Each raw file also has its own hash in the corresponding scratch directory.

```text
1213 5fac6c7c185560c1d8fc330677773b45a67441a609cad0ca46f19b43d1b26cc7
1214 60a4f815e870e3726a46706448af459ef76555ea3524d12cfab33051c46ab5d0
1215 1630ea7322adf71399c2f7aa611b6dcf525a08f532434f707edcbdfc62df20cf
1216 a5372e63e810b9691eed859659bfacd2c2b864cb3beae807885b11196fde7a02
1217 98ded54985eb277998bf5cf6d45c58f286504eb69e7072c20bcc8bb826980312
1218 2aa358af3e5a14306b63686dc168f150213a021df06d5851cd140650292dd98d
1219 de1806d08e8a24be1665af3741da99b5df14488a55d105809966df2a5c3d05d6
1220 d14b49e8c6d60304ae0321f6c5e2a07f13a726c9b18103fe2a7cea4c6b067f13
```

**Measured.** The reference passed 16/16 with maximum absolute stage error
1.751e−7. Each replay checked 192 subset edits and 12 branch comparisons.
The smallest whole-plane maximum across those pairs was 0.00925231. The live
sweep had 144 isolated moves and 612 dense-line checks per replay. D had 36 and
168 respectively. Minimum band changes were 0.00502594 live and 0.03825712
baked. The S step after +1 px and −1 px placement changes moved each dense line
by at least 0.01378406 and 0.04407516 respectively. The signed crosses cleared
0 and 1 by at least 0.15817 and 0.07252 in the subset checks.

| Earlier review | What still decides it |
|---|---|
| [RB29](../RB29-pc-review.md), [RB30](../RB30-pc-review.md) | D, U, L, F and G are unchanged. Undo losing the hidden record and Undo keeping baked pixels each fail the model. Threshold, clamp, stale S damage at K-walk/M-base and damage in the wrong coordinate space all fail. The six covering starts, third value, branch, reverse pass and per-sink restore remain. |
| [RB39](../RB39-pc-review.md), [RB40](../RB40-pc-review.md) | The homogeneous endpoints and both resolution checks remain. The old random-alpha control still gives 0.0640026218 and 0.0861363252 at seeds 1213 and 1214 and fails admission. Those are historical clamp errors. New witnesses can raise the current whole-plane maximum. |
| [RB60](../RB60-pc-review.md), [RB61](../RB61-pc-review.md) | Keep each changed return, straight endpoint and associated endpoint × reference alpha distinct. The old bare-endpoint reading fails by 0.02450980 at (96,96). Tag 278 remains mandatory, with two LONG tables and the exact ICC. The old allowlist fails the real writer. |
| [RB75](../RB75-pc-review.md), [RB76](../RB76-pc-review.md) | Preserve the draws, 237/27-row split and four additional seams. Replace both offsets with the measured positions. Add the missing direction and partial-alpha combinations. |

**Measured.** The [catalogue](/home/ash/.cache/p11e-1213/src/main.rs:2065) required
64 separate rejections per replay and observed 1,024/1,024. These include 37 older
pixel, history and TIFF faults, the later cap, damage, field and verifier faults,
reflection and the new RB75 controls. The 112 additional controls comprise five
old-plate passes and two invalid-reference refusals on each replay. The invalid
references compare associated RGB to bare RGB or omit the negative cross.
The X70 admission rule now checks known wrong implementations before scoring.
A candidate failure cannot be discarded by drawing again.

### X67, X69 and X70

**Measured.** Case T uses separate copies so its corner donors cannot change
the aligned 2×2 means in H. Each corner centre takes a single donor across x
or y, of either sign. The exact return is ±2⁻¹⁶. Losing that tap or flushing
magnitudes below 2e−5 fails by 1.52587890625e−5. Four centres × two axes × two
signs × D and L gives 32 checks. The full-plane control wrote and decoded all
32 TIFFs and refused Predictor 2 in each. The projection onto both sides of
the seam includes (255,255). The ramp exercises every Grey8 code. A zero or
mirror pad that drops the outer sample also fails at each unshifted impulse.
The intended radius-one clamp repeats the edge, so it cannot distinguish
another implementation of the same edge repeat.

**Measured.** Following [RB74](../RB74-tc-review.md), the only forced ties use
exact dyadic arithmetic. At j=1 and 3, the source alpha calculation gives
0.5 + j × 2⁻²⁵, the exact midpoint between successive f32 values. A separate
multiply and add and a fused calculation give the same cast. Even rounding
produces `3f000000` and `3f000002`. The 256 codes, 120 strengths and 31 opacities
have no midpoint. File delivery copies actual finite f32 words. Binary16 is a
fault model only. No tie depends on reconstructing an approximate CPU result.
[Tests](/home/ash/.cache/p11e-1213/src/main.rs:2250) · [Results](/home/ash/.cache/p11e-1213/test.log)

**Source → paper.** The [source trace below](#source-trace) and
[PhotoCraft workflow](../../../needs/checks/photocraft-workflows.md#L95) still apply.
The supplied pixels and `Coverage::Selection` feed `raster.effect`, `plan`,
`Raster::kernels` and `g.kernel` under permission family **none**. A no-op leaves
both defects black. PC-03 selects Pixels, PC-04 commits the edit and history,
PC-08 replaces the embedded source and PC-19 checks the single opacity mix.
The pinned `smart_cmds/rendering.rs:213–228` still calls `blend_surfaces`.
The checked call is proposed. At `smart_cmds/stack_cache.rs:29–34,40–92`
and `rendering.rs:573–617,666–670`, the keyed in-memory stages precede K
and the layer stores the mixed surface. Repeating a request must prove
consumption of the cold generation on that sink. Saved rendition reads are
separate. No disk-cache or displayed viewport credit.

**Unverified.** Under [RN2](../RN2-runner-contract.md) and [RN2r](../RN2r-review.md),
the runner still owes exclusive observation of each destination, the actual
CPU branch and operands through use, the in-memory hit, exact native history
and frozen-file reopen in an empty profile. No PhotoCraft app, Wasm guest,
craft-libs writer, PhotoCraft import, cache, receipt, history or publication
path ran. The only live codec here was the cached tiff encoder. The acceptance
criteria describe planned checks. They confer no delivery grade.

### Reproduction and scratch validation

**Measured, 20:14–20:15 UTC.** From `~/.cache/p11e-1213`, `bash run` checks
the ICC, builds offline with three jobs, emits the draws and runs the suite.
Run `TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo test --offline --locked -j 3 -- --test-threads=1 --nocapture`
for the tie and full corner tests. The final rerun reproduced the hashes,
results and summary. [Run log](/home/ash/.cache/p11e-1213/final-run.log) ·
[Statistics](/home/ash/.cache/p11e-1213/stats) · [Per-mode results](/home/ash/.cache/p11e-1213/results)

**Measured.** The study has 100 data rows, 12 columns each. Only line 34 differs
from the installed study. Relative to Round 4 only acceptance and evidence changed.
In scratch copies of joins and gates, `xtask joins docs <copy>` passed. The only
report changes were PC-03 32→33, PC-04 43→44, PC-08 3→4 and PC-19 18→19.
`xtask seams <copy> ..` verified 780 seams. Both hash commands returned
`e1f6a25e81c26388`. The PhotoCraft gate exited 1 with zero reviews, 1 with
one, 0 with two matching stand-ins, 1 with one stale hash and 1 after cleanup.
Both stand-ins were deleted. Independent reviews remain pending.
[Validation log](/home/ash/.cache/p11e-1213/validation.log)

## Round 4 · 13 December 2026 UTC

**Paper · P5/PC-R1.** [PC035, line 34](photocraft.tsv#L34) now has hash `7543151c1033c821`.
[RB60](../RB60-pc-review.md) and [RB61](../RB61-pc-review.md) both rejected `3fec5ccf36d0c9fb`.
RB61 was present when this round started, so its two findings are closed here too. The
[new manifest](gates-photocraft.tsv#L2) names RB75 and RB76. Only PC035 changed: the work table
differs from the installed `joins/photocraft.tsv` on line 34 alone. Only the acceptance and evidence
columns changed. Every clause RB39, RB40 and RB60 accepted is still in the row word for word, apart from
the six edits below. None removes a check. Status stays `paper+converted`.

### What changed in the row

| Change | Where in H | Why |
|---|---|---|
| Fixture ICC is exactly the 648 bytes of craft-cms `Builtin::LinearSrgb.profile().to_bytes()` at craft-libs `fe49a1892664`, SHA-256 `34af3367e14e1d8e67d87441a0e38e5197c65cdb5dd32316d91f5cda49c0ac19`. The TIFF clause binds one UNDEFINED ICCProfile with those bytes. | Fixed setup, TIFF binding | RB60's ICC request. Measured below. |
| Two opaque **repair-endpoint crosses**. At (192,192) the centre is −0.25 and its four axial neighbours −0.25+2⁻¹⁵. At (224,224) the centre is 1.25 and its neighbours 1.25−2⁻¹⁵. | Plate construction, after the endpoint crosses | RB60 (1). The endpoint crosses at (96,96) and (160,160) are homogeneous, so they never change and a guest that exempts unchanged samples skipped them. Here the correct return changes, by f×2⁻¹⁵, and lands at most 2.75e−5 inside each endpoint. |
| Compare the actual guest return at both repair-endpoint centres with R's J at the dispatched factor, within 1e−5, before any host mix, on the same dispatches as the endpoint crosses. Caps more than 3.8e−5 short of an endpoint fail. Closer caps are declared uncredited. | After the endpoint-cross return comparison | RB60 (1), X67 (14). |
| Endpoint checks split by domain. Straight stages, writer input and decode compare the straight endpoint. Associated stages, including the kit return and final C, compare RGB with endpoint × that stage's reference alpha and alpha separately. "Never compare associated RGB with the bare endpoint." | Replaces "Require the same endpoint at every later stage, on final C, in the writer input and in the independent decode." | RB60 (3), RB61 finding 1. |
| RowsPerStrip one LONG 237. StripOffsets exactly [8, 1,001,096] and StripByteCounts exactly [1,001,088, 114,048], both LONG, contiguous after the 8-byte header and ending at byte 1,115,144, before the image directory. | Replaces "Strips only, with StripOffsets and StripByteCounts covering exactly 264 rows …" | RB60 (2), RB61 finding 2. |
| Three more rejection controls: RowsPerStrip changed to 264 with both strips kept, the RowsPerStrip entry removed, and a one-strip rewrite (264, [8], [1,115,136]). Null adds "a capped changed return misses a repair-endpoint centre" and "strip layout". | TIFF controls, null | The hard counterexample below. Existing null items kept. |

The evidence column adds tiff 0.11.3 `src/encoder/mod.rs:139,753–784,857–870`, craft-cms
`builtin.rs:434` and `profile.rs:369`, and PhotoCraft `flat.rs:2093–2101` and
`color_cmds.rs:543–560`. The seams column is unchanged.

### RB60 and RB61 findings

| Finding | Deciding clause or observable | Measured in scratch, 8 draws × 2 axes |
|---|---|---|
| RB60 (1): guest keeps unchanged samples and clamps changed ones to [−0.20, 1.20] | H repair-endpoint return comparison. On the host: `obs.handoff@1` at the entry return, before the opacity mix | **Fails 16/16.** Return error at least 0.04997273 (64 centre checks). The same guest on round-3 plates passes 16/16 (largest error 1.724e−7), so the new crosses alone decide it. |
| Same guest with the tighter cap [−0.2499, 1.2499] (not raised by RB60, added here) | Same | **Fails 16/16.** Return error at least 7.278e−5. Passes on round-3 plates. |
| RB60 (2), RB61 2: the pinned writer always writes RowsPerStrip 278, which the round-3 allowlist refused | H TIFF binding, RowsPerStrip 237 and both strip tables by value. `obs.file_fields@1` on the closed file | The round-3 literal allowlist (`tiff-r3-allowlist`) **refuses the reference file 16/16** ("unbound tag 278"). The new binding **accepts** it 16/16. Altered 278 (264, two strips) is refused 16/16 ("bad RowsPerStrip"), and so is omitted 278 ("missing tag 278"). |
| RB60 (3), RB61 1: the endpoint compared on final associated C fails the reference | H endpoint clause, split into straight and associated comparisons. Actual stages need `obs.delivered_plane@1` | The round-3 literal reading (`literal-final-c`) **fails the reference 16/16**: final C is −0.22549020, 0.02450980 from −0.25. The probe stops at the first centre. RB60 measured 1.127450988 at the high centre, 0.122549012 away. The new rule passes the reference 16/16 at every admitted state and stage. |
| RB60: fixture ICC was a stand-in | Fixed setup and TIFF ICCProfile clause | The probe now embeds the 648 real bytes, and the run checks their SHA-256 first. `tiff-icc`, one byte flipped, is still refused. |

**Where the ICC bytes came from (measured).** I copied `crates/cms` at craft-libs `fe49a1892664`
into scratch with `git --no-lazy-fetch show`, built it with `md-5` 0.10 and `rayon` 1 from the
offline registry, and wrote `Builtin::LinearSrgb.profile().to_bytes()` to a file. Two runs gave the
same 648 bytes. The header date is fixed (2026-01-01), so the bytes do not depend on the clock. This
is the profile PhotoCraft keeps on a 32-bit document at open (`color_cmds.rs:543–560`). If a document
had no ICC, the flat exporter would embed built-in sRGB instead (`flat.rs:2093–2101`). The row fixes
the fixture ICC, so that branch is not taken. [Builder](/home/ash/.cache/p11d-1213/icc/dump/src/main.rs)

**Where 237 and the offsets came from (source).** tiff 0.11.3 computes
`rows_per_strip = 1_000_000.div_ceil(row_bytes)` for uncompressed data and writes it as a LONG
(`encoder/mod.rs:668–690`). With 264 × 16 = 4,224-byte rows that is 237, so two strips of 237 and
27 rows: 1,001,088 and 114,048 bytes. The classic header is 8 bytes (`mod.rs:139`, `1060`).
`write_strip` writes each strip at the current offset and records it (`mod.rs:753–784`). Tag values
and the directory are written at `finish`, after the data (`mod.rs:875–916`). Craft-libs never calls
`rows_per_strip` (`codecs/tiff/encode.rs` at `fe49a1892664`). I did not run the pinned writer, so
the exact offsets [8, 1,001,096] are source-level. If the real file differs, the row fails a correct
host. That would show on the first positive run, with `obs.file_fields@1`.

### Hard counterexample: one strip

A writer emits RowsPerStrip 264, one StripOffsets value 8 and one StripByteCounts value 1,115,136.
It is a valid TIFF. The pinned reader reads the tag and checks the number of strip tables against it
(RB61's trace, craft-libs `decode.rs:524–532`), so it would reopen the same pixels. That reopen is
source-level; I did not run it.

**The row rejects it**, on RowsPerStrip and on both strip tables, and the probe's `tiff-one-strip`
mode is refused 16/16. **It should.** PC035 credits one named file sink: `file.saveACopy` through the
pinned `export_with_renderer`, tiff 0.11.3 and craft-libs `fe49a1892664`. X67 (18) says a byte
comparison names the pinned conversion, and X67 (16) binds every field the reader consumes by
value. A one-strip file means a different writer or a changed pin. A relational rule ("tables
consistent with RowsPerStrip") would accept it, and would also accept 264 rows with any strip split.
The reader then takes a different strip path that this row never traced. When the pin changes, the
binding has to be traced again, as the round-3 report already said for new tags. The cost is that
the row is tied to one writer version. That is the scope it claims.

### Closures kept

| Earlier closure | Still decided by | Measured |
|---|---|---|
| RB39 unconditional caps [−0.24, 1.24] and [−0.2499, 1.2499] | Endpoint-cross return comparison | `cap24` and `cap2499` fail 16/16. Return error 0.0100000 and 0.00010002. Both pass on round-2 plates 16/16 (control). |
| RB39 1 px/in and centimetre unit | XResolution, YResolution and ResolutionUnit by value | `tiff-1ppi` and `tiff-cm` refused 16/16. The reference run also refuses the two in-file mutations. |
| RB40 input clamp, dirty strip, canvas-space band, omitted negative cross | Unchanged H clauses | `clamp`, `dirty`, `canvas` and `omit-negative` fail 16/16. `rb40-alpha` reproduces 0.0640026 and fails admission (seeds 1213, 1214). |
| RB60 table: RB29 items, hard Undo, RB30 replay, RB40 preservation | Unchanged D, U, L, F, G text and H clauses | The 19 earlier pixel and history modes and the 18 earlier TIFF field modes all fail on seed 1213. Hard Undo stays with `obs.native_state@1`, `obs.first_delivery@1` and `obs.delivered_plane@1`, as RB60 found. |

### Measured · all eight admitted draws

**Measured.** The eight value lines are unchanged: the run checks `values` against round 3's file
with `cmp`. Only the plates changed, so each draw's SHA-256 changes. The hash is over the same
concatenation as before: original, then transpose, P0, P1 and P2 as straight little-endian
RGBA32F, then the three mixed tuples' S, K and M Grey8 masks.

```text
1213 1d1c96a023ca411d2d5262fdbb59dc16a742c9390a1ff81de6e0115df2173bd9
1214 7b0beb5b2bbb15551480675e346fe7d02860372fbb5e556a8fd5f150afaf7038
1215 64560f2be89eb8f2f263ae3a1053d53797a1be70d337fbb47af6f1f07a0a6d5a
1216 afdf1568ecbd2f0951adba96ea92e3c6a89d56fc06a74e1daaecc450e4a2cab6
1217 d292159359b535c99c692ffabbae365a83dc39f94c68d96de7a4783d2ab788b3
1218 e3fb42c991275fe26a3c8c4fd21967068b1d2d9f8ce83dbcd8f9b57422152552
1219 d36c83210fa935e3ed0054c10c51d1ed1801f19a67e2d4c4cddef525851e7089
1220 b9b3c2667cab47cd084bd28d2b653f0e298e92d9300182ceb911b5cbb37b0d60
```

Every replay passed admission, with both endpoint checks and the repair-endpoint check at every
tested state. Across the 16 replays the smallest maximum over 204 subset and branch comparisons was
0.00925231 (round 3: 0.00922899). The smallest band change was 0.00502594. The translated S step
changed both dense rows by at least 0.0137841. The repair-cross centres cleared 0 and 1 by at least
0.15818 and 0.07253 after storage. At the baseline states the correct repair-endpoint returns lay
between 1.528e−5 and 2.722e−5 inside each endpoint, under the 2.75e−5 bound the row states.

| Mode | Exits, 8 draws × 2 axes | Measured |
|---|---|---|
| `reference` | 16 × 0 | Largest stage error 1.751e−7. TIFF accepted. Five rejection controls refused: numerators (6 bytes changed), unit (1 byte), RowsPerStrip 264, RowsPerStrip removed, one strip |
| `keep-cap20` (RB60's guest) | 16 × 1 | Return error ≥ 0.04997273 at the repair-endpoint centres |
| `keep-cap2499` | 16 × 1 | ≥ 7.278e−5 |
| `keep-cap20-r3`, `keep-cap2499-r3` | 16 × 0 each | Round-3 plates: both pass, as RB60 found |
| `cap24`, `cap2499` | 16 × 1 each | Return 0.0100000 and 0.00010002 at the endpoint crosses |
| `cap24-r2`, `cap2499-r2` | 16 × 0 each | Round-2 plates, as RB39 found |
| `literal-final-c` | 16 × 1 | Round-3 wording fails the reference by 0.02450980 |
| `tiff-r3-allowlist` | 16 × 1 | Round-3 wording refuses the pinned layout: "unbound tag 278" |
| `tiff-rps-264`, `tiff-rps-omit`, `tiff-one-strip` | 16 × 1 each | "bad RowsPerStrip", "missing tag 278", "bad RowsPerStrip" |
| `clamp`, `dirty`, `canvas`, `omit-negative`, `tiff-1ppi`, `tiff-cm` | 16 × 1 each | As round 3 |
| `rb40-alpha` | 1213, 1214 × 1 | As round 3 |

On seed 1213 the 37 earlier modes (19 from threshold through bypass, and 18 TIFF field faults) each
exited 1. In all, 359 of 359 expectations held. From `~/.cache/p11d-1213`, `bash run` checks the ICC
hash, checks formatting and that `src/main.rs` has no comments, rebuilds offline with three jobs,
regenerates draws and hashes, and replays every mode three at a time. It stops at the first wrong
exit (3 min 47 s). The probe models the pixel reference, the tiff 0.11.3 layout and PhotoCraft's
resolution rule. It ran no app, Wasm guest, history, cache, receipts, PhotoCraft writer or importer.
[Probe](/home/ash/.cache/p11d-1213/src/main.rs) · [Results](/home/ash/.cache/p11d-1213/results) · [Run log](/home/ash/.cache/p11d-1213/run.log)

### X67 (18) and the gaps RB60 named

| Item | State on this row |
|---|---|
| Byte comparisons name the pinned conversion | Exact byte matches are only between like boundaries in one format. Grey8 to f32 is named ("Grey8 divided by 255 rounded to f32") and checked at codes 70 and 128. Straight and associated values are compared numerically within 1e−5, not as bytes. The TIFF layout now names tiff 0.11.3 and craft-libs `fe49a1892664`. |
| One-sided witnesses on both sides and at every width | Border impulses sit on all four sides. Isolated edge steps run ±1, ±2, ±3 px on both axes. The only credited width is 264 px, which makes one full 256 px tile and one 8 px clipped tile. |
| A fixed sample forcing each stated rounding tie | The stated rules round s=(602+5k+b)/1000, o and code/255 to f32. None of these values sits exactly halfway between two f32 values, so no tie exists to force. The drawn levels are rounded in the generator and replayed from recorded f32 bits. No candidate is judged on that rounding. |
| Near-tolerance return witness one sample before the interior tile corner, X67 (14), (15), (17) (RB60's narrative) | **Still open.** The repair-endpoint witnesses sit inside tile 0, away from the corner. A flush or rounding guest that acts only at (255,255) stays uncredited. |
| Capture-to-delivery rule and CPU branch (RB60's narrative) | **Uncredited until X69 exists.** The row names the CPU composite and the file sink. Proving which compositor produced the compared plane and that the same bytes reached the sink needs `obs.compositor_branch@1`, `obs.delivered_plane@1`, `obs.route_trace@1` and `obs.handoff@1`. Per RN1r, a host label is only diagnostic. |

### MX1 classes

| # | Class | Clause that closes it on this row, and limit |
|---|---|---|
| 1 | Known fixtures | H draws eight plates after freeze. A finite family can still be recognised. |
| 2 | Omitted dependency | H walks six classes, seals full inputs on hits and changes P at equal means. Placement has the fixed translation only. |
| 3 | Partial damage | H isolated ±1, ±2, ±3 px on both axes, three profiles, five covering starts, both dense rows, every crossed band. |
| 4 | Undo collision | D forks h2. H checks the branch against parent and sibling for every last class. |
| 5 | Collapsed history or bad retry | D and U compare exact Undo and Redo content. F compares the intervening state and retries. |
| 6 | Hidden hit damage | H compares the whole returned plane before K and M, on hits too. G challenges cache reads. Needs `obs.handoff@1`. |
| 7 | Invisible legal edit | H admission: 204 pairs and every isolated, translated and return step change C by more than 2e−5. |
| 8 | Rounding grid | Separation from both strength grids and both binary16 shortcuts on each tuple. No stated rounding rule has a reachable tie (table above). |
| 9 | Wrong arithmetic | 1e−5 comparisons and exact bytes for untouched storage. Computed signed zero stays uncredited. |
| 10 | Missing boundary or endpoint | Both endpoints are fixed samples. A changed return near each endpoint is now fixed too. **Open:** the near-tolerance witness at the tile corner. Caps within 3.8e−5 of an endpoint are declared uncredited. |
| 11 | Logged versus consumed | H captures actual Wasm reads and returns and recomputes digests. Uncredited until `obs.handoff@1` and `obs.route_trace@1` exist. |
| 12 | Unchecked guard | G substitutes bytes, receipts and each identity field alone. |
| 13 | Wrong route or sink | Each sink from empty caches. L reopens with and without approval. CPU branch needs `obs.compositor_branch@1`. |
| 14 | Header or canonical field | **Closed at this pin.** Every field the reader consumes is bound by value, now including RowsPerStrip and both strip tables. Five rejection controls. `obs.file_fields@1` on the closed file. |
| 15 | Undeclared route | Operations and compute match the supplied-input Wasm route. Native edits and writers are host actions. |
| 16 | Unbound obligations | The strip rule the round-3 verifier used is now in the hashed line, with the ICC hash and the repair-endpoint oracle. |
| 17 | Infeasible witness | The two infeasible round-3 predicates are replaced, and the reference passes all eight draws. The exact strip offsets are source-level until a real file is read. |
| 18 | Ambiguous domain | Straight against associated is stated per stage. Units and the ICC bytes are stated. |
| 19 | Algorithms coincide on fixtures | **Closed for the registered alternatives**, including RB60's changed-sample cap and its tighter twin. Undiscovered alternatives still need review. |

### Scratch validation · 19:50 UTC

**Measured.** With the proposed row and manifest in copies of `joins` and `gates` under
`~/.cache/p11d-1213`, run from plugins-home: `xtask joins docs <copy>` exited 0. Its report differs
from the installed one only in four PhotoCraft seam counts, as in rounds 2 and 3 (PC-03 32→33,
PC-04 43→44, PC-08 3→4, PC-19 18→19). `--hash photocraft PC035` gave `7543151c1033c821` on the
copy and on this folder. `--gates photocraft` exited 1 with no reviews, 1 with one stand-in, 0 with
two, and 1 again after both stand-ins were deleted. `xtask seams` printed 780 verified.

**Unverified.** No PhotoCraft build, Wasm guest, history, cache, receipt chain, PhotoCraft TIFF
writer, import or publication ran. The strip offsets and the one-strip reopen are source-level. The
ICC bytes were measured from craft-cms at the pin, not read from a PhotoCraft document.

## Round 3 · 13 December 2026 UTC · superseded where Round 4 differs

**Paper · P5/PC-R1.** [PC035, line 34](photocraft.tsv#L34) now has hash `3fec5ccf36d0c9fb`.
[RB39](../RB39-pc-review.md) rejected `def0deee96229f14` with two passing wrong
implementations. [RB40](../RB40-pc-review.md) accepted it and left one clamp figure
unreconciled. The [new manifest](gates-photocraft.tsv#L2) names RB60 and RB61. Only
PC035 changed. Every clause RB40 accepted is still in the row, word for word,
apart from the six edits in the table below. None removes a check. Status stays `paper+converted`.

### What changed in the row

| Change | Where in H | Why |
|---|---|---|
| Two opaque **endpoint crosses** on every plate. At (96,96) the centre and its four axial neighbours are all −0.25. At (160,160) all five are 1.25. | Plate construction, after the repair crosses | The repair crosses at (32,32) and (64,64) never return an endpoint, so a return cap inside [−0.25,1.25] was invisible (RB39). Homogeneous taps make J(t)=V exactly for every strength. |
| Compare the actual guest return at both endpoint centres with −0.25 and 1.25 in each straight channel within 1e−5, before any host mix. S is positive there on every H dispatch. Same value at every later stage, on final C, writer input and independent decode. | After "Follow the centres when moved" | Decides the return-cap guest on its own output, on both sinks, D and L, every branch, isolated and translated state. |
| Document resolution set explicitly to 72 px/in. No EXIF, XMP, text, Photoshop resources, guides, measurement scale, channels or quick mask. | Fixed setup | Fixes every document field the TIFF writer copies into the file. |
| Every TIFF field the pinned reader consumes is bound, every other tag is refused, two rejection controls, and a reopen through PhotoCraft's own import. | Replaces "Require exactly one image … ExtraSamples=2" | RB39's 1 px/in writer, and X67 (14). |
| "the two cross centres" → "the two repair-cross centres (32,32) and (64,64)" | Admission | The row now has four crosses. The admission rule still names the same two. |
| Null adds "a capped return moves an endpoint cross" and "a written TIFF changes resolution or its unit". | null | Existing items kept. |

The evidence column adds the reader trace below. The seams column is unchanged.

### RB39, RB40 and the hard counterexamples

| Finding or counterexample | Deciding clause | Measured in scratch, 8 draws × 2 axes |
|---|---|---|
| Guest caps its straight return to [−0.24,1.24] (RB39) | H endpoint-cross return comparison | **Fails 16/16.** Return error 0.0100000 at both centres. On final C at least 0.0040995 live and 0.0074279 baked. |
| Guest caps to [−0.2499,1.2499] | Same | **Fails 16/16.** Return error 0.00010002, ten times the 1e−5 tolerance. |
| Both caps on round-2 plates | Control | **Pass 16/16** (largest error 1.724e−7). The new crosses alone decide this fault. |
| TIFF writer stamps 1 px/in (RB39) | H TIFF binding, XResolution and YResolution equal 72 | **Refused 16/16**, "bad XResolution". PhotoCraft's rule would reopen it at 1 px/in. |
| TIFF writer stamps 72 with ResolutionUnit=3 | H TIFF binding, ResolutionUnit 2 | **Refused 16/16**, "bad ResolutionUnit". PhotoCraft's rule would reopen it at 182.88 px/in (`decode.rs:300–311` multiplies by 2.54). |
| RB40's seed-1213 clamp figure 0.064002626 against the stated bound 0.06838 | See below | Reproduced exactly. Both figures are right for different plates. |
| RB40's three named faults (clamp, dirty, canvas) | Unchanged H clauses | **Fail 16/16 each.** |
| RB40's omitted negative cross | H admission at the repair-cross centres | **Refused 16/16** at admission ("bad endpoint 0"). |
| RB29/RB30 faults and the 16 earlier modes | Unchanged clauses | All fail on seed 1213. Table below. |

### RB40's clamp figure

**Source.** RB40's probe builds the two repair crosses with `image[at(xx,yy)][..3].fill(w)`
([rb40 main.rs:32](/home/ash/.cache/rb40-1213/src/main.rs#L32)). That sets RGB only and
leaves each cross pixel at its drawn alpha. The row says "opaque grey crosses", and
P11's probe sets alpha 1. At the cross centre the input-clamp error on final L is
`a × M × o × K × (0.25 − 0.125 × s × S)`. On seed 1213 with alpha 1 this is
0.0843865 (P11 round 2). RB40's figure is the same quantity times the drawn
alpha at the larger of its two crosses.

**Measured.** The probe's `rb40-alpha` mode rebuilds round-2 plates with RB40's
alpha rule and prints 0.0640026218 on seed 1213 and 0.0861363252 on 1214, matching RB40's
0.064002626 and 0.086136319. On seed 1213 P0 the drawn alphas are 0.7584465 at (32,32) and 0.4571933 at (64,64), and 0.0843865 × 0.7584465 = 0.0640026.
Those plates also fail the row's admission: the high centre's associated C is
0.5428767, not above 1+2e−5. So P11's round-2 bound 0.06838 (the minimum over all
16 replays, seed 1219) was right for the row, and RB40's 0.064002626 is right for its
probe's plates. Neither changes RB40's conclusion: the clamp fails by thousands of
tolerances. Round 3's endpoint crosses raise the clamp minima, below.

### TIFF fields PhotoCraft's reader consumes

**Source.** With layers off the flat route at `plugins-photocraft@6f2c920b2f23` reopens a TIFF
through `import_tiff_page_with_options` (`crates/io/src/flat.rs:131–137,666–694`).
That opens bands with `codecs::TiffBands::open`, which runs `prepare` and `metadata`
at craft-libs `fe49a1892664` (`crates/image-codecs/src/codecs/tiff/decode.rs:110–158,
292–330,693–760`). With one unassociated alpha and no other extra sample, it goes to
`tiff_to_document` and `single_layer_document` (`flat.rs:857–920,1319–1356`).
The pinned writer is `tiff` 0.11.3 (`src/encoder/mod.rs:668–698,875–916`) driven by
`encode.rs:294–349,597–650`. It writes Predictor 1, RowsPerStrip 237 (two strips),
no PlanarConfiguration and no Orientation. The reader keeps the first X/Y resolution
as `resolution_dpi`, warns only when Y differs (`crates/io/src/lib.rs:274–277`), and
leaves the fresh-document default of 72 px/in when the unit is neither 2 nor 3
(`crates/doc/src/lib.rs:1152`).

| Field (tag) | What the reader does with it | Clause in H | Probe control |
|---|---|---|---|
| Header, byte order, BigTIFF | `detect` and `File::parse` pick the format and read every value | Classic little-endian | — |
| Directory count, next offset, NewSubfileType 254, SubIFDs 330 | `default_page` picks the page. Extra pages add a MorePages warning that sets `source_images` | Exactly one directory, next 0, both refused | `tiff-pages`, `tiff-subfile` refused |
| ImageWidth 256, ImageLength 257 | Document size | 264 each | — |
| PhotometricInterpretation 262 | Colour model, inversion, palette, Lab, YCbCr | 2 | — |
| SamplesPerPixel 277, BitsPerSample 258, SampleFormat 339 | Layout and depth, so RGB F32 | 4. 32 and 3 on all four | `tiff-sampleformat`, `tiff-u16` refused |
| ExtraSamples 338 | Which sample is alpha, and value 1 marks it premultiplied | Exactly one value 2 | `tiff-assoc` refused |
| Compression 259, Predictor 317 | Decompression and the bomb guard | 1. Predictor absent or 1 | `tiff-compression` refused |
| PlanarConfiguration 284 | Chunky or planar read | Absent or 1 | `tiff-planar` refused |
| Orientation 274 | `upright` turns the bands and swaps X/Y resolution for 5–8 | Absent or 1 | `tiff-orientation` refused |
| StripOffsets 273, StripByteCounts 279, RowsPerStrip 278, tile tags | Where samples are read, chunk count check | Strips only, 264 rows of 264×16 bytes inside the file | — |
| ICCProfile 34675 | Becomes `doc.icc_profile` | Bytes equal to the document profile | `tiff-icc` refused |
| XResolution 282, YResolution 283, ResolutionUnit 296 | `resolution_dpi`, unequal-resolution warning, unit 3 × 2.54, other units ignored | Both 72, unit 2 | `tiff-1ppi`, `tiff-y`, `tiff-cm`, `tiff-unit-none` refused. Reference controls refuse numerators 1,000 and unit 3 |
| Text tags 270, 271, 272, 305, 306, 315, 33432 | `doc.metadata.text` | Refused | `tiff-text` refused |
| XMP 700 | `doc.metadata.xmp` | Refused | `tiff-xmp` refused |
| Exif 34665, GPS 34853 | `doc.metadata.exif` | Refused | `tiff-exif` refused |
| Photoshop resources 34377 | Guides (resource 1032) and measurement scale | Refused | `tiff-psd` refused |
| Photoshop layer data 37724 | Sends the file to the layered route | Refused | `tiff-layers` refused |
| Pixel samples | Layer pixels | Straight and associated within 1e−5 | `tiff-floor`, `tiff-white` refused |

`tiff-unit-none` shows why the unit is bound by value: unit 1 with 72/1 reopens at the
default 72 px/in, so no document comparison could see it. The added reopen clause
checks the document PhotoCraft builds: one RGB F32 layer, 72 px/in, the same ICC
bytes, no metadata, guides, scale or channels, and no unequal-resolution or
more-pages warning.

### MX1 classes

| # | Class | Clause that closes it on this row, and limit |
|---|---|---|
| 1 | Known fixtures | H draws eight plates after freeze. A finite family can still be recognised. |
| 2 | Omitted dependency | H walks six classes, seals full inputs on hits, changes P at equal means. Placement has the fixed translation only. |
| 3 | Partial damage | H isolated ±1, ±2, ±3 px on both axes, three profiles, five covering starts, both dense lines, every crossed band. |
| 4 | Undo collision | D forks h2. H checks branch against parent and sibling for every last class. |
| 5 | Collapsed history or bad retry | D and U compare exact Undo and Redo content. F compares the intervening state and retries. |
| 6 | Hidden hit damage | H compares the whole returned plane before K and M, including on hits. G challenges cache reads. |
| 7 | Invisible legal edit | H admission: 204 pairs and every isolated, translated and return step change C by more than 2e−5. |
| 8 | Rounding grid | H requires separation from both strength grids and both binary16 shortcuts on each tuple. |
| 9 | Wrong arithmetic | H compares at 1e−5 and exact bytes for untouched storage. Computed signed zero stays uncredited. |
| 10 | Missing boundary or endpoint | H border impulses, tile seams, clipped tiles, F's halo. **Now closed for the credited range:** both endpoints are fixed samples whose correct return is the endpoint itself. |
| 11 | Logged versus consumed | H captures actual Wasm reads, returns and handoffs and recomputes digests. |
| 12 | Unchecked guard | G substitutes bytes, receipts and each identity field alone. |
| 13 | Wrong route or sink | H runs each sink from empty caches. L reopens with and without approval. |
| 14 | Header or canonical field | **Closed.** H binds every TIFF field the reader consumes (table above), refuses every other tag, runs two rejection controls and reopens through PhotoCraft's import. New TIFF tags in a later pin would need a new trace. |
| 15 | Undeclared route | Operations and compute list match the supplied-input Wasm route. Native edits and writers are host actions. |
| 16 | Unbound obligations | Oracle, generator, endpoints, TIFF fields and receipts are in the hashed line. |
| 17 | Infeasible witness | Eight draws replay from the recorded fields and hashes below. |
| 18 | Ambiguous domain | Straight donors, associated comparison, credited range, units (px/in, ResolutionUnit 2) are stated. |
| 19 | Algorithms coincide on fixtures | **Closed for the registered alternatives.** The return-cap guest now differs on the endpoint crosses by 0.0100000 on return (0.00010002 at the tighter cap). Every listed wrong guest and writer fails on every draw. Undiscovered alternatives still need review. |

### Measured · all eight admitted draws with the endpoint crosses

**Measured.** The draws are unchanged. The [scratch probe](/home/ash/.cache/p11c-1213/src/main.rs)
regenerated the same eight value lines as round 2 (`cmp` against round 2's `values`
exits 0), so the tuple lines printed under Round 2 below still hold. Only the plates
changed, so the per-draw SHA-256 values change. Same concatenation as round 2:
original then transpose, P0,P1,P2 as straight little-endian RGBA32F, then the three
mixed tuples' S,K,M Grey8 masks. Per-file hashes are in `raw/<seed>-{normal,transpose}/hashes`.

```text
1213 2f04836234be059ac75414d5860dd48cc199142ad217c7a2a3b560c0cee0086b
1214 f064ace9a1fee6a01df23746d42bf7dc8984438200a004188d78e66ba8518b42
1215 8eaeb5ab690e8a126fa165ae44abdc8e505d73bea13c1dd2739c8da37aa21cee
1216 6bd7a0a8d775e6dbed51aa9452a71158048db8e284d6fecdc70a27527d2ee69e
1217 c95191782c0fbeb37461fd903eaa756c702f3dd0febe6a276c94d700272d6015
1218 e95e3ab0a4bb22df3aef71ccddbfa29a6b209339a85aad1b2646d909f4d4bbb7
1219 78d3521ef4e7044767adf5b412f78eadb694916d5a2d4ee90b88cace70fc6e79
1220 61fb021be2824c7d7cb73be0d5628fe13b088339a34671939145487193a15614
```

Every replay passed admission with the endpoint check added at every tested state.
Across the 16 replays the smallest full-plane maximum over 204 subset and branch
comparisons was 0.00922899 (round 2: 0.00866133, the plates differ). Live and baked band
minima were 0.00502593 and 0.03825712. The translated S step changed both dense probes
by at least 0.013784. The smallest quantizer error on the L return was 0.00015434. The
repair-cross centres cleared 0 and 1 by at least 0.15817 and 0.07252 after storage.

| Mode | Exits, 8 draws × 2 axes | Measured |
|---|---|---|
| `reference` | 16 × 0 | Largest stage error 1.751e−7. TIFF accepted, reopened at 72 px/in. Both rejection controls refused (numerators: 6 bytes changed; unit: 1 byte) |
| `clamp` (input) | 16 × 1 | Return error 0.25 at the −0.25 endpoint. Final L at least 0.10248, final D 0.18569 |
| `dirty` | 16 × 1 | 12 of 36 mixed S moves fail per replay, each by more than 0.02268 |
| `canvas` | 16 × 1 | Stale column or row 256 at least 0.02206 |
| `cap24` | 16 × 1 | Return 0.0100000. Final L at least 0.0040995, final D 0.0074279 |
| `cap2499` | 16 × 1 | Return 0.00010002. Final L at least 0.0000409, final D 0.0000743 |
| `cap24-r2`, `cap2499-r2` | 16 × 0 each | Round-2 plates: the caps pass, as RB39 found |
| `omit-negative` | 16 × 1 | Refused at admission |
| `tiff-1ppi` | 16 × 1 | "bad XResolution". Reopens at 1 px/in |
| `tiff-cm` | 16 × 1 | "bad ResolutionUnit". Reopens at 182.88 px/in |
| `rb40-alpha` | 1213, 1214 × 1 | 0.0640026218 and 0.0861363252. Fails admission |

On seed 1213 every earlier mode also exited 1: threshold 0.149412, undo-placement,
undo-pixels, binary 0.307380, double 0.036057, round5 and round10 0.001346, half 0.000187,
half-return 0.000322, source-only 0.874677, inward2 0.874566, first-band 0.874677, means
0.236076, fork 0.276368, seam 0.108065, west 0.035680, zero-border 0.210737, max and bypass
0.409285. The 16 TIFF field faults in the table above were each refused on the field named.
In all, 215 of 215 expectations held.

From `~/.cache/p11c-1213`, `bash run` rebuilds offline with three jobs, regenerates the
draws and hashes, replays every mode and fails on the first wrong exit. The probe models
the pixel reference, the tiff 0.11.3 tag layout and PhotoCraft's resolution rule. It ran no app,
Wasm guest, history, cache, receipts, PhotoCraft TIFF writer or importer. Its ICC bytes are a stand-in.

### Scratch validation · 19:17 UTC

With the proposed row in copies of joins and gates under `~/.cache/p11c-1213`, run from
plugins-home: `xtask joins docs` exited 0 and the report differed from the installed one only
in four PhotoCraft seam counts, as in round 2 (PC-03 32→33, PC-04 43→44, PC-08 3→4,
PC-19 18→19). `xtask seams` printed 780 verified. `--hash photocraft PC035` gave
`3fec5ccf36d0c9fb`. `--gates photocraft` exited 1 with no reviews and with one stand-in,
0 with two, 1 after a one-character row change, and 1 again after restoring the row and
deleting both stand-ins. The other 99 PhotoCraft rows match the installed table byte for byte.

**Unverified.** No PhotoCraft build, guest, history, cache, receipt chain, TIFF writer,
PhotoCraft import or publication ran. The TIFF field trace is source reading at the pins above.
The real document ICC bytes and PhotoCraft's own reopen are obligations on the runner.

## Round 2 · 13 December 2026 UTC · superseded where Round 3 differs

**Paper · P5/PC-R1.** [PC035, line 34](photocraft.tsv#L34) now has hash
`def0deee96229f14`. [RB29](../RB29-pc-review.md) and [RB30](../RB30-pc-review.md)
rejected the first hash. The [new manifest](gates-photocraft.tsv#L2) awaits RB39 and
RB40. All three new faults fail on every draw and both axes in the model. Each has
a deciding comparison in the row. None needs a new X68 mechanism to distinguish
the outputs. Actual capture and delivery remain open.

### What the row now tests

| Fault | Deciding observation |
|---|---|
| Clamp straight RGB before repair | H fixes opaque centres at −0.25 and 1.25 on **each** plate. All four donors are −0.125 and 1.125 respectively. Every strength produces a real repair and keeps the centre outside [0,1]. H requires more than 0.00002 separation per RGB channel on return, at stored mixes and on associated C. Check the moved centres too. The guest return catches either one-sided clamp before opacity. |
| Offset selection damage by one pixel when K has moved and M has not | H moves S from six mixed starts. In P,s,o,K,M order, both `10010` and `01110` put K off 256 px with M at 256 px. Each triggers all six signed moves with a verified warm hit. The first crossed column must change on both dense lines. The first delivered plane must match in full. No walk order can avoid these starts. |
| Use canvas damage directly in a layer cache | H primes the baseline, translates the embedded layer +1 px with static masks, compares, verifies another warm hit, then moves S from 256 to 257 px. Canvas column 256 maps to local 255. Invalidating local 256 leaves the old column at canvas 256. The other axis exchanges rows and columns. Only this fixed translation earns credit outside the six-class walk. |
| Lose an existing placement on destructive Undo, or leave baked pixels | U repeats D with a separate hidden layer already carrying L. Compare the exact placement and the raster separately across Apply, Undo and Redo. D still has its independent no-package reopen. |
| Threshold the selection at 0.5 | H compares delivered coverage sample by sample. At L insertion the first grey would be 1 instead of 128/255. At alpha 0.3 the associated error is about 0.149412. |

H uses the first five columns of the X67 array because each moving edge leaves five
other classes. The probe checked all four value pairs for each of their ten pairs.
There are 108 mixed moves (3 edges × 6 starts × 6 offsets) and 36 sharp or soft
controls per axis per sink. These give 612 isolated live band probes. The separate
baked comparison has 36 moves and 168 band probes per axis. Translation adds a
separate warm S step. Interactions requiring three or more other classes or edit
adjacency are uncredited. Every admitted class already has three distinct values,
so the last-class redraw and baseline skip rules leave these eight orders intact.

### Source · placement, opacity and TIFF

The [workflow](../../../needs/checks/photocraft-workflows.md#L95) still uses
`raster.effect`, `Coverage::Selection`, `plan`, `g.kernel` and `Raster::kernels`
under **none**. The [kernel contract](../../../compute.md#L865) registers the tile
function once. H checks invocation on cold requests. The host owns the layer,
history and file edits. A no-op leaves both fixed defects black.

At `plugins-photocraft@6f2c920b2f23` the following paths are relative to `crates/`.

- `engine-core/src/cmd/smart_cmds/rendering.rs:202–228,272–280,554–617` places
  the source before a canvas filter. Whole-pixel moves are exact. The transform
  enters `stack_cache.rs:40–47` in that directory. `doc/src/lib.rs:250–254,637`
  defines the mask links. H specifies the cropped placed input and transparent
  exposed strip. The two damage faults are hypothetical.
- PC-03 checks Pixels targeting, PC-04 checks adoption and Undo, and PC-08 changes
  the embedded source. PC-19 is an explicit **proposed** checked opacity mix.
  The pin calls `blend_surfaces` at `rendering.rs:228`. For this RGB fixture,
  `compose/src/smart_mix.rs:82–90,121–163` checks and mixes Normal HDR samples.
  The `normal_native` branch there handles other colour models. K follows opacity
  in `compose/src/filter_mask.rs:40–61`.
- `engine-core/src/cmd/file_cmds/save.rs:265–317` passes TIFF options through
  encode to the file write. `io/src/lib.rs:1181–1205,1375–1389` selects flat CPU
  export here. A masked raster or Smart Object bypasses the plain-layer shortcut
  in `io/src/flat.rs:1484–1502`. At lines 1547–1576, 1656–1665, 1774–1781
  and 1848–1855 the composite keeps the document depth and writes finite F32
  channels directly. Only integer output clamps. Lines 2026–2047, 2063–2105
  and 2457–2465 retain tagged RGB and encode it. With transparency on and no
  extra channels, `io/src/tiff_layers.rs:755–769,791–795` leaves the samples alone.
- `Cargo.lock:1910–1912` pins `craft-image-codecs` at `fe49a1892664`.
  In `plugins-craft-libs` under `crates/image-codecs/src/`, `format.rs:127,339–340`
  and `fidelity.rs:127–147,182–194` keep RGBA F32. `image.rs:638–639,714–718`
  preserves matching samples. `codecs/tiff/encode.rs:320–325,349,381–409,585–604,629–638`
  passes RGBA32Float to the writer with ICC and unassociated alpha (ExtraSamples 2).
  **Neither a zero floor nor a white clamp applies.** Compare straight decoded RGB
  at positive alpha, then multiply by decoded alpha to compare C. This is a source
  trace. No TIFF was encoded or decoded in the probe.

### Measured · all eight admitted draws

The [scratch probe](/home/ash/.cache/p11b-1213/src/main.rs) uses the SplitMix64
draw order now specified in H. Each line below contains seed, one-based attempt,
decimal salt, two binary32 level bit patterns, then three groups of six fields
in baseline, walk and branch order. Each group is plate index, strength bits,
opacity bits and S,K,M edges in px. The final six fields are the edit order.
All bit patterns use hexadecimal. These are the complete admitted inputs.
The transpose, restores, covering states and fixed translation draw nothing else.

```text
1213 2 680021562 3e16d814 3f526a5d 0 3f1ba5e3 3f2b851f 256 256 256 1 3f5e353f 3f19999a 258 254 258 2 3f245a1d 3f666666 252 260 260 M K S o s P
1214 3 1357646868 3e06703e 3f5d1a3a 0 3f283127 3f4f5c29 256 256 256 1 3f3f3b64 3f400000 253 255 253 2 3f516873 3f1c28f6 252 252 252 o S M P s K
1215 8 4139742371 3de6e84a 3f5593e0 0 3f449ba6 3f2e147b 256 256 256 1 3f1e353f 3f3d70a4 255 259 253 2 3f5f7cee 3f570a3d 260 260 252 P o S M K s
1216 21 3256915956 3e4b37bb 3f53f15f 0 3f645a1d 3f547ae1 256 256 256 1 3f1ba5e3 3f63d70a 257 254 253 2 3f3cac08 3f28f5c3 260 252 260 S o P s K M
1217 16 3050871700 3e045f6e 3f589195 0 3f5b645a 3f63d70a 256 256 256 1 3f326e98 3f1eb852 254 257 254 2 3f283127 3f2e147b 260 252 252 s P M K S o
1218 2 85261019 3e3b1a25 3f4ee3cc 0 3f5020c5 3f6147ae 256 256 256 1 3f25e354 3f2147ae 254 253 258 2 3f5ced91 3f30a3d7 252 260 260 K S M s o P
1219 7 1037940627 3def65f0 3f540443 0 3f4ed917 3f1c28f6 256 256 256 1 3f3a1cac 3f570a3d 253 255 253 2 3f245a1d 3f3ae148 252 260 260 P M K o s S
1220 5 3781616786 3e3c6197 3f524b5c 0 3f25e354 3f47ae14 256 256 256 1 3f608312 3f28f5c3 257 258 255 2 3f1df3b6 3f570a3d 252 260 260 K M s S P o
```

SHA-256 per draw covers the following concatenation without padding. Use original
orientation then transpose. In each orientation take P0,P1,P2 as row-major straight
little-endian RGBA32F, then the three mixed tuples' masks in tuple order, each S
then K then M as row-major Grey8. This checks 12 logical files per draw. Individual
file hashes are in `raw/<seed>-{normal,transpose}/hashes` in scratch.
A separate reconstruction from these lines matched all 96 logical files byte for byte.
Replaying the fields through the Rust generator also reproduced all 96 SHA-256 hashes.

```text
1213 abfe32374ba22818a7fa2227ec28023bc3e8a9a24df165d7bc5abba8589bea62
1214 a2a85dc414792dd14474c741001419dc59385e8b2365dcdb17fd2f2e060cea82
1215 62c563a7d56ea1a257eb0439a37e350b523a67eb74d6553259947d1c02ddc70e
1216 cf850d24e22f6e251295c9e3779f9a1c80a4238e3d1cd1f8ed72a519e3bbdd74
1217 9d0da83d8d58876234b636acc2b6d31ddf3e63b9b2bf0fa6af1a7b0467c1b502
1218 e99883585d495da56c4b54fe1b1e237180eca5da4f77735bda49b428ac3829a8
1219 2580f9e0976df6bda429ca1baa25072b1741d4790993de9b58c43e3fa7e343ad
1220 348b97e77b075df27bc19bd1dd81da29eebbb2b9cecaed827be34659744bcfd7
```

The 16 value replays each checked 192 subset transitions and 12 branch comparisons.
Across them the smallest full-plane maximum was 0.00866133. The smallest required
mask-band change was 0.00502593 live and 0.03825712 baked. The translated S move
changed both dense probes by at least 0.013784. The smallest of 192 quantizer
errors on the L return exceeded 0.000154. Across the 64 mixed subset states of
every replay, the stored negative and high centres cleared 0 and 1 by at least
0.15817 and 0.07252 respectively. Admission also checked the centres on branches,
isolated states, full tuples and the translated control.

| Mode | Exits across 8 draws × 2 axes | Associated linear RGBA error |
|---|---|---|
| `reference` | 16 × 0 | Largest measured stage error below 0.000000176 |
| `clamp` | 16 × 1 | Smallest maximum on L return above 0.15817 and on final L above 0.06838. On D above 0.13849 and 0.10287 respectively |
| `dirty` | 16 × 1 | 12 of 36 mixed S moves failed per replay. Every triggered move had a maximum above 0.02268 |
| `canvas` | 16 × 1 | Smallest maximum from stale column or row 256 above 0.02206 |

On seed 1213 the 16 earlier fault modes also exited 1, as did `threshold`,
`undo-placement` and `undo-pixels`. The last two only exercise a small snapshot
comparator. They do not simulate the history engine. The old plate hashes and
measurements below belong to round 1.

From `~/.cache/p11b-1213`, `bash run` builds offline with three jobs, writes the
draws and hashes, then replays from the recorded fields. For a single replay use
`target/debug/p11 reference 1213 normal values`. Substitute `transpose` for
`normal` or any of the three fault names for `reference`. The probe models the
shared pixel reference for both sinks. It ran no app, Wasm guest, native history,
cache, receipt chain, TIFF writer, independent decoder or publication fault.

### Scratch validation · 18:44 UTC

With the proposed row in copies of joins and gates, `xtask joins docs` exited 0.
Only four seam counts changed against the installed table. PC-03 rose from 32
to 33, PC-04 from 43 to 44, PC-08 from 3 to 4 and PC-19 from 18 to 19.
The other 99 PhotoCraft rows matched byte for byte. The study still has 53 paper,
42 partial, 2 blocked, 3 host-only and 0 verified rows. The review gate exited
1 without reviews, 1 with one stand-in, 0 with both and 1 after a one-character
row change. Restoring the row and deleting both scratch stand-ins returned it to
exit 1. No installed table changed.

## Round 1 · superseded by the revision above

**13 December 2026 UTC · Paper proposal.** Submit [PC035, line 34](photocraft.tsv#L34) for
[P5/PC-R1](gates-photocraft.tsv), hash `51875d2edb7c58bb`. The first two reviews are pending.
This is a bounded repair within P5 with destructive controls from P3 and P4. The frozen
E8 transfer, nonlinear stack, whole-image patch search, performance and delivery proofs
remain open. See [the app plan](../../../apps/photocraft.md#9-first-work-packages) and
[roadmap](../../../roadmap.md#photo-host-dependencies). No change to the installed tables.

**Decision.** Give the author two explicit effect entries in one package. The user chooses D
for a pixel edit and L for a live placement. Both consume the supplied selection. D returns
a repair candidate inside the defect. The host weights it once. L weights its repair by the
current selection. The host applies the independent stack mask after filter opacity and
the layer mask at composition. Changing the selection later re-plans L. A baked layer
keeps its pixels. No implicit slot detection or selection copy is needed.

**Source.** The [sample task](../../../../redesign/apps/photocraft.tsv#L36) and
[workflow](../../../needs/checks/photocraft-workflows.md#L95) ask for scratch repair,
including absent, empty and fractional coverage. The four-neighbour local reference in H
is our test design. No claim about a vendor algorithm. The [app chapter](../../../apps/photocraft.md#L585)
assigns PC035 a kernel and no grant. Both entries use `raster.effect`, `Coverage::Selection`,
`plan`, `g.kernel` and `Raster::kernels` under **none**. See [SDK](../../../sdk.md#L1192),
[declared inputs](../../../compute.md#L252) and [kernel binding](../../../compute.md#L865).
Only the host edits, changes the embedded source, saves or exports. No session plane read,
extra layer input or guest file access. A no-op leaves both black defects, including the
last row. The live insertion control exposes an accidental second selection blend immediately.

## Source trace

All paths below are under `plugins-photocraft@6f2c920b2f23/crates`, read with
`git --no-lazy-fetch show`. E means `engine-core/src` and S means `E/cmd/smart_cmds`.
The changes in the last column are requirements on paper.

| Workflow | Source at the pin | Gate observation |
|---|---|---|
| Filter on Pixels | E/cmd/channel_cmds/targeting.rs:16–47,81 `target_of`, `target_surface`. E/cmd/plugin_cmds.rs:105–142 `run` branches on target, lock and layer. E/filters.rs:202–229 `apply_filter_to_surface_in` | D and F keep the initiating target. Changing to Mask during staging refuses. The old loader provides source evidence only. |
| Apply, undo, retry | E/session/execute.rs:291–328,370–398 `edit_with` clones, checks scratch and records or coalesces. E/session/history.rs:22–75,88–119 restores targets and bumps revision. ops/src/lib.rs:171–207,340–386,400–414 `History::record`, `undo`, `redo`, `row_id`, `row_ids` | D requires h → h1 → h → h1 → h → h2. Compare cursor, ordered IDs including redo, targets and bytes. h2 cannot reuse h1 even at equal depth. Use linear history and separate commits. F checks failure and retry. |
| Insert L | S/filters.rs:25–46,56–86 `filter_mask_paintable`, `add_smart_filter_in`. S/rendering.rs:213–228 `apply_smart_filter` currently passes no selection to ordinary filters and can copy the input on an unknown command | Today an active selection can become the first stack mask. For a declared live selection suppress this copy and deliver S by epoch. Insert with K absent, undo, redo, then set K. A mask cannot be painted before a filter exists. [App decision point](../../../apps/photocraft.md#L234). |
| Reuse or replace | S/source.rs:375–391 `source_image_inner`. S/contents.rs:34–48,112–114 `set_shared_source`, `replace_contents_bytes`. S/stack_cache.rs:40–79 `placed_key`, `filter_key`, `get`. S/rendering.rs:554–617,666–670 `render_in_with_source`, `refresh_layer_in` | The current key includes the prior stage, command, params, blend and opacity. Only Equalize adds mask input there. Add the kit key and S epoch. Recheck authority on reuse. The stage precedes K. The refreshed smart layer stores the mix. H changes P at identical 2×2 means and fixed placement. |
| Mask and view | S/rendering.rs:78–126,228 `blend_surfaces`. compose/src/smart_mix.rs:48–82 `normal_native`, `mix` gives the matching Normal rule. compose/src/filter_mask.rs:17–60 `mix`. doc/src/lib.rs:863–869 `surface`. compose/src/{render.rs:26–60,content.rs:11,223,composite.rs:364–383} `render_tiled`, `render_cached`, `composite_pixel_layer` | Compare the entry, opacity stage, K mix, cached layer and final C separately. A change only to M can legitimately reuse the entire prior stack. A stale blended tile still fails. |
| Check M | compose/src/extents.rs:336–349 `mask_vals`, masks.rs:169–201 `combined_mask`. doc/src/lib.rs:267–295 `values_into` | With zero native feather and no vector mask the CPU reads pixel values directly. The soft edge is painted coverage. No credit for the feather cache. |
| Reopen and export | format/src/manifest.rs:26–41,332–346 `DocM` and Smart fields. E/cmd/file_cmds/save.rs:98–114,265–318,328–365 `save_a_copy`, `encode`, `save_doc`. io/src/lib.rs:1181–1205,1375–1389 `export_with_renderer`. io/src/flat.rs:1775–1781,2026–2047 `export_flat_with_renderer`. io/src/tiff_layers.rs:755–768 `flat_transparency_and_channels` | L verifies placement and rendition on native reopen. H requests a flat TIFF with transparency. Omit the separate layers=false shortcut that preflattens the document. This route obtains encoded bytes and calls write_file. G challenges actual publication. No PSD streaming credit. |

## Fixed admission witness · measured in scratch

The dependency-free [probe](/home/ash/.cache/p11-1213/src/main.rs) compares independent
untiled f64 arithmetic with f32 stage arithmetic that reads associated inputs. Run from
`~/.cache/p11-1213` with `cargo build --offline -j 3`, then `target/debug/p11 reference 1213`.
Append `transpose` for the second orientation. Replace `reference` by any fault name below.
`target/debug/p11 emit 1213` writes raw planes for hashing in scratch. No app compilation.

**Replay values.** Seed 1213, second tuple. Salt 680021562. Even and odd red levels have
binary32 bits `3e16d814` and `3f526a5d`. H specifies every sample by integer recurrence,
including the four border impulses and the 2×2 replacement. The salt and levels are the
only plate draws. The table gives every further scalar draw. The six-class order is
M, K, S, o, s, P. Undo P1 back to P0 and install P2 with all other walk values held.
Return P, s, o, S, K, M. Transpose the completed plates and masks together, with the
same values and order. There is no additional draw on restore, branch or transpose.

| Tuple | Plate | Strength and f32 bits | Opacity and f32 bits | S, K, M edges in px |
|---|---|---|---|---|
| Base | P0 | 0.608 · 3f1ba5e3 | 0.67 · 3f2b851f | 256, 256, 256 |
| Walk | P1 | 0.868 · 3f5e353f | 0.60 · 3f19999a | 258, 254, 258 |
| Alternatives for admission | P2 | 0.642 · 3f245a1d | 0.90 · 3f666666 | 252, 260, 260 |

SHA-256 of the untransposed logical inputs. The first column of hashes covers straight
little-endian RGBA32F. The second covers the concatenated mixed Grey8 planes S then K
then M, each row-major. These hashes precede packaging and dispatch.

| i | Pi | S,K,M at tuple i |
|---|---|---|
| 0 | `14c7f5a91889e26a0c395ea96b19eafd4db1056f0ecd665a74faa900222bb088` | `8221a96935d20d8ae9dee7204e1a6fcc602f27f2afe01770c26ec7d87f7da59e` |
| 1 | `2bacdc7736afa32c4e00e421675ed38feb72945de97bcfea6c199af1e6a74955` | `b64a416519a2748a4848281f339847e212b721b80f762286bf0c93e2c33099e4` |
| 2 | `b0321055c989c4510de5aafe90945cf74cfed07c13b0ea457c6e3a0e2f65cca5` | `d1b40065ea291bf9695b7bf407308339b1c1a445c0b5a621d491c6059dca41f5` |

**Results.** At baseline C(255,255) is approximately
(0.1783149620, 0.0960851244, 0.2304441054, 0.4509803951). D's two fixed probes have
associated red 0.1505882353 and 0.1129411765. After o and K, L gives 0.0752941176 and
0.0564705882. All four have alpha 0.3. The final row repeats the black centre once.

Every subset has one outgoing edit for each absent class. This gives 6 × 32 = 192 pairs.
Each possible last class adds parent versus alternative and discarded child versus
alternative. The minimum maximum-channel change of C across all 204 pairs is
0.008661333386819736. Undo and reverse returns traverse checked pairs backwards.
The smallest channel maximum at a required band probe is 0.00502593599525511 for L
and 0.0382571210832526 for D. Admission requires strictly more than 0.00002.
All three mixed tuples also separate the two strength grids and both half conversions
on the L return by more than 0.00017 each.

Each cell below is a lower bound rounded down at six decimals. Take the minimum across
all changed columns at both dense probes and all three profiles for that offset.
The transposed row checks give the same minima. One orientation has 54 live moves,
36 baked moves and respectively 252 and 168 band probes including both soft endpoints.

| Live input | −3 px | −2 px | −1 px | +1 px | +2 px | +3 px |
|---|---:|---:|---:|---:|---:|---:|
| S | 0.040297 | 0.040297 | 0.040297 | 0.009984 | 0.009046 | 0.009046 |
| K | 0.044539 | 0.044539 | 0.044539 | 0.005547 | 0.005025 | 0.005025 |
| M | 0.223702 | 0.223702 | 0.223702 | 0.192502 | 0.180470 | 0.180470 |

## Falsifiers · measured in scratch

Seeds 1213 through 1220 each passed in both orientations, exit 0. Maximum observed f32
stage error was below 1.76e−7. On 1213 each of the 16 fault modes below exited 1 with
its own comparison failure. Errors are approximate maximum absolute channel differences
in linear associated RGBA, across evaluated stages or the stale composite as applicable.

| Mode | Fault | Error |
|---|---|---:|
| source-only | Keep every blended tile whose source bytes match | 0.874677 |
| inward2 | Skip only a 2 px inward edit | 0.874566 |
| first-band | Refresh only the first column traversed | 0.874677 |
| means | Key on aligned 2×2 averages. Verified equal for P0 and P1 | 0.236076 |
| fork | Reuse the discarded P1 child for P2 at the same history depth | 0.276368 |
| bypass | Set strength to zero | 0.384111 |
| round5, round10 | Quantize strength to 0.005 or 0.01 | 0.001264 each |
| binary, double | Boolean S or a second S mix | 0.307380, 0.033839 |
| half, half-return | Half precision input red or returned RGB | 0.000205, 0.000213 |
| seam, west | Lose every cross-tile tap or only west at x=256 | 0.108065, 0.035680 |
| zero-border, max | Pad with zeros or choose the brightest donor per channel | 0.210737, 0.296254 |

**Hard counterexample.** Every isolated move keeps the source fixed. Reusing its old
blended tiles reproduces the old C. The source-only mode failed 54/54 comparisons on
each axis. Inward2 failed 9/54 and first-band 42/54 on each axis. Reusing raw L after
only K or M changes is legal if the new downstream mix is checked. Caching after that
mix without its weights fails. The test compares both dense lines across the 256 px
tile boundary, including the 8 px end tiles.

**Round 8 cross-check.** The [CV9 objections](../CV9-gates-confirm.md#surviving-faults)
apply to the template. H measures the quantizer error on each admitted draw. It moves
the soft profile at all six offsets and includes its extra endpoint. It has a third
value for every class, so the reverse walk starts with a real change. Placement is
fixed. Neither translation nor native feather invalidation is credited here.

## MX1 checklist · paper

The 19 rows follow [MX1's order](../MX1-finding-classes.md#findings-by-class).
D, L, F, G and H are clauses on the hashed line. The table records test obligations,
including those only a real driver can verify.

| # | Finding | Clause and limit |
|---|---|---|
| 1 | Known fixtures | H draws eight plates after freeze and compares all samples. Recognition of this finite family remains possible. |
| 2 | Omitted dependency | H changes six classes separately and seals full inputs on hits. P changes at equal means. No claim for other classes. |
| 3 | Partial damage | H isolated ±1, ±2, ±3 px, both axes, three profiles, both dense lines and every changed band. |
| 4 | Undo collision | D forks h2. H checks each possible branch against parent and sibling and exercises the drawn last class. |
| 5 | Collapsed history or bad retry | D checks exact Undo and Redo content. F checks failure deltas and successful retry. H checks ordered row IDs and cursor. |
| 6 | Hidden hit damage | H checks the whole returned plane before K and M, including pixels behind a zero mask. G challenges cache reads. |
| 7 | Invisible change | H tests all 204 pairs and all isolated steps on final C before admission. D's later selection invariance is a separate control. |
| 8 | Rounding grid | H forces off-grid strengths and inexact levels, then measures separation against all four quantizers. |
| 9 | Wrong arithmetic | H checks finite associated samples, straight storage and exact untouched bytes. Equal outputs inside tolerance, including signed zeros in computed colour, earn no bitwise claim. |
| 10 | Missed boundary | D includes the last row. H puts an impulse on every border, samples across both seams and checks clipped tiles. F removes a halo texel. |
| 11 | Logged versus consumed | H captures actual guest reads and host handoffs and recomputes byte hashes. Equal bytes before capture cannot identify their producer. |
| 12 | Unchecked guard | G separately challenges prior bytes, receipts and individual identities at each applicable handoff, then checks retry. |
| 13 | Wrong route or sink | L reopens with and without approval. H starts each sink separately and checks the first delivery, cold dispatch and same-sink warm lineage. |
| 14 | Header gap | H checks TIFF dimensions, orientation, profile, float depth and alpha tag. L checks native saved fields. Unrelated metadata is outside scope. |
| 15 | Undeclared route | The row lists the two supplied-input effect entries' common operations and Wasm route. Native edits and writers remain host actions. |
| 16 | Unbound obligations | H contains the reference, generation, admission, walk, receipts and comparison. G contains the substitutions. The report only illustrates them. |
| 17 | Infeasible witness | Exact levels, salt, tuples, order, raw hashes and branch above. H requires value replay on every draw. |
| 18 | Ambiguous domain | H fixes straight donors, associated comparisons, mask order, edge inclusion, coordinates and tolerance. D and L expose different selection ownership. |
| 19 | Algorithms indistinguishable | D fixes the black defects. H varies neighbours and alpha, carries lit edge probes and preserves the reduced source. The 16 faults above exercise these distinctions. |

## Validation · measured 18:27 UTC

The prebuilt `tools/xtask/target/debug/xtask` ran from plugins-home against scratch copies
of joins and gates. Only PC035 changed among 100 rows. `joins docs` exited 0.
The unchanged study totals are 53 paper, 42 partial, 2 blocked, 3 host-only, 0 verified,
27 missing operations, 88 shapes and 0 repeated nulls. Only PC-03 (32→33), PC-04
(43→44), PC-08 (3→4) and PC-19 (18→19) changed usage. These support targeting,
history, source replacement and opacity respectively.

`joins docs --hash photocraft PC035` returned `51875d2edb7c58bb`.
`joins docs --gates photocraft` exited 1 with no reviews and with only one stand-in.
It exited 0 with two scratch stand-ins and 1 after a one-character change to the row.
I restored the row, deleted both stand-ins and confirmed exit 1 again.

**Unverified.** No PhotoCraft build, guest, installed package, real history, receipt,
file writer, independent TIFF decode or publication fault injection ran. The probe
models pixels and stale returns. The adapter work, exact TIFF format support on this
path and acceptance by RB29 and RB30 remain open.
