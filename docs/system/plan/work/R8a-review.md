# R8a review of five A1 join studies

**Decision: reject FilmCraft, PhotoCraft, LightCraft and StencilCraft. Accept VectorCraft.** 8 of the 44 sampled rows are wrong (18.2%). 5 more are doubtful and are not counted.

| Study | Wrong / checked | Rate | Threshold | Doubtful | Verdict |
|---|---:|---:|---|---:|---|
| FilmCraft | 4 / 12 | 33% | reject at 2 | 2 | **rejected** |
| PhotoCraft | 1 / 8 | 12.5% | reject at 1 | 1 | **rejected** |
| LightCraft | 1 / 8 | 12.5% | reject at 1 | 1 | **rejected** |
| StencilCraft | 2 / 8 | 25% | reject at 1 | 0 | **rejected** |
| VectorCraft | 0 / 8 | 0% | reject at 1 | 1 | accepted |
| **Total** | **8 / 44** | **18.2%** | | **5** | |

PhotoCraft and LightCraft each fail on a single row. With 8 rows per study the threshold works out to one. That rejection is therefore marginal. A second sample of 8 would settle it.

**N2 writer proof.** N2 cites no FilmCraft join row ([N2](N2-writer-path.md)). None of the 12 sampled rows contradicts it. PR035 ("commit matches preview") and PR087 (hardware encode stays unavailable) touch the writer, and both agree with N2's X15 and its `hardwareEncoding: off`. (source)

**Hard counterexample (retime or hold).** One sampled FilmCraft row retimes its clip: PR046, a reverse. Its pass check, "valid midpoint interpolated", names no clock. "Irregular timestamps" points to source PTS through `temporal.around(input.source_time())` (sdk.md §5.1.5). At the pin, reverse maps through `moving_source_time_at`, which subtracts one tick (`crates/project/src/track.rs:210–218` @ 05825bc05f5a). A sequence-time midpoint and a source-time midpoint therefore differ. I count PR046 as doubtful, not wrong. Its fixture is retimed but has no hold, so it does not hit CP3's Hold Filters split (`effect_time_at`, track.rs:202–208). PR032 and PR057 have the same missing clock name for a trim and a keyed depth read. Both are already wrong for other reasons. (source; the clock offset is read from source, not measured)

## Sample

For each study I ranked every ID in `joins/<study>.tsv` by the ascending hex SHA-256 of `R8:<study>:<id>` and took the first 12 (FilmCraft) or 8 (the others). Study keys are the lowercase join filenames. The hash input for each row is in [R8a-review.tsv](R8a-review.tsv). Rerun:

```sh
for s in filmcraft photocraft lightcraft stencilcraft vectorcraft; do n=8; [ $s = filmcraft ] && n=12
  tail -n +2 joins/$s.tsv | cut -f1 | while read id; do
    printf '%s %s %s\n' "$(printf 'R8:%s:%s' $s $id | sha256sum | cut -c1-64)" $s $id; done | sort | head -$n; done
```

IDs: FilmCraft PR004 PR037 PR057 PR041 PR081 PR046 PR032 PR035 PR091 PR087 PR063 PR096 · PhotoCraft PC115 PC079 PC097 PC029 PC108 PC015 PC105 PC111 · LightCraft LC056 LC035 LC078 LC007 LC116 LC061 LC011 LC060 · StencilCraft ST101 ST130 ST022 ST123 ST151 ST015 ST036 ST143 · VectorCraft VC004 VC029 VC045 VC111 VC092 VC006 VC015 VC121. (measured, run at 14:09 UTC on 13 December)

## Method

The classes follow [R5](R5-text-rereview.md):

- **a:** a do-nothing or input-ignoring plugin passes the stated requirement and differs from the stated null.
- **b:** the passing case needs a behaviour the row itself marks `missing:`, and no supported subset is bounded.
- **c:** an operation listed without `missing:` contradicts the API 4 chapters, for example an extension the host does not offer.
- **d:** the status or scope contradicts the cited seam at its pin. I read it with `git --no-lazy-fetch show` or `git grep` at the pin.

A row is **doubtful** when it names the discriminating observation but gives it no pass threshold or clock. Doubtful rows stay out of the numerator.

Pins read: plugins-filmcraft 05825bc05f5a, plugins-photocraft 6f2c920b2f23, plugins-lightcraft 97d2fe48064c, plugins-vectorcraft 98524ed58d7e. For StencilCraft I used only the chapters. Its pin 8d34572e4c9f was not opened, and no ST verdict depends on its source. Extension hosts come from the kinds.md extension table, and kind hosts from each kind's **Hosts** line.

## Wrong rows

| Row | Class | Defect |
|---|---|---|
| PR004 | b | "Unlocked replacement synced" is the row's own `missing:synchronized-replacement-preserving-links`. No subset is bounded. |
| PR057 | b | The focus-plane flip needs `missing:typed-depth-clip-track-projection`. The row does not bound itself to a same-clock `layers@1` read. `aux-channels@1` is not offered on FC. |
| PR032 | c, b | `draw@1` is offered only on EC, and the row's own evidence says "withheld on FC", yet it is listed without `missing:`. The timed flare across a cut needs `missing:external-clip-binding`. |
| PR063 | b | "Graphic changes composite" needs `missing:typed-third-track-cut-input` and does not bound itself to `layers@1`. |
| PC029 | a | Tile-order repeats test only tile invariance. A generator that ignores the seed and draws one fixed planet passes. |
| LC035 | a, d | Native export already embeds copyright, creator, usage terms and URL under every `MetadataPolicy` except `None`, and `remove_location` is native (`crates/engine/src/export/encoding.rs:321–368`, `options.rs:269–286` @ 97d2fe48064c). A pass-through `chain@1` stage passes "rights embedded". |
| ST123 | c | `outputs@1` is offered only on EC, FC, PC and MC, yet it is listed without `missing:`. |
| ST143 | b | Resolving a linked image into the label needs the row's own `missing:linked.picture`. No subset is bounded. |

The TSV has a replacement cell for each wrong row. Each replacement bounds the supported subset, names the clock where a retime or trim applies, and gives a null that fails a plugin ignoring the input.

## Doubtful rows

PR041 and PC108 name an edge or band comparison without a limit. A broadband filter that ignores the input passes the requirement as written. PR046's clock is unnamed (see above). LC061 marks `missing:folder.size`, but the pinned catalog `Photo` record carries `file_size`, so the scope is unclear. VC111's "packed" has no count or coverage threshold.

## Pattern

Six of the eight wrong rows are class b or c. The row lists an operation as `missing:` or unoffered, but its pass check still needs it. A checker could catch both mechanically:

1. Compare each unprefixed extension with the host list in the kinds.md extension table. That would flag PR032 and ST123.
2. Flag `partial` rows whose acceptance has no supported-subset clause. This is a hypothesis: I did not test how precise the rule would be.

The two class a rows have the templated shape R5 described: a "Require X" line with a null that only a do-nothing plugin produces.

## Not verified

- I did not rerun `xtask joins` or `xtask seams`. The 738-seam figure is A1's claim.
- I did not read StencilCraft source at its pin.
- No acceptance test was run. Every corrected cell is a hypothesis.
- PR046's clock argument is read from source. The one-tick offset is not measured.
