# P11 · PhotoCraft scratch repair

## Round 2 · 13 December 2026 UTC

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
