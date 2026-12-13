# One product family, two host tests

[AE tasks](ae.tsv) · [Premiere tasks](pr.tsv) · [Full verdict audit](#audit-of-the-other-full-verdicts) · [Sapphire recount](#sapphire-recount)

**20 families match across the two samples. Eight pairs have different grades.** Six pairs
are full on both tasks and six are partial on both. The other 80 rows per host have no
counterpart in the opposite sample. Their availability elsewhere is unknown from this join.
Keep both denominators at 100. Neither titles nor repeated mentions measure adoption.

## Product crosswalk

Join on maker and named product, retaining the host edition. Seventeen names match verbatim.
The three aliases are Looks, Neat Video and Animation Composer. F means full on paper and P means partial,
in AE then Premiere order. Each difference is between **our tests**. Even F/F requires
separate adapter proofs. The [AE](ae-evidence.md#product-ledger) and
[Premiere](pr-evidence.md#product-ledger) ledgers give the sources for each ID.

| AE | PR | Family | AE/PR | What changes from EffectCraft to FilmCraft |
|---|---|---|---|---|
| AE001 | PR031 | Sapphire | P/F | Parent must own time and both cut ports. Premiere asks only for one recipe, published lane and active node preview. |
| AE002 | PR032 | Continuum | P/P | Live contour emission needs sampled geometry. A tracked cut and extruded title need independent plate binding and depth drawing. |
| AE003 | PR034 | Universe | F/F | A keyed library transition reverses the reveal. A palette offset additionally reads B10 even when the current B ends at 9. |
| AE004 | PR033 | Mocha Pro | P/P | Both hit the fifth distant donor. AE also refines the matte. Premiere must retain donor validity after a recut. |
| AE031 | PR057 | [Lenscare](https://www.frischluft.com/lenscare/) | F/P | A calibrated auxiliary depth plane suffices in AE. A separately timed depth clip needs a FilmCraft binding. Constant blur skips the test. |
| AE032 | PR035 | [Magic Bullet Looks](https://support.maxon.net/hc/en-us/articles/23987275556764-Red-Giant-Compatibility) | P/F | The Red Giant prefix changes no identity. Measuring an unpublished graph needs a draft tap. Displaying two fixed tool orders needs one parameter. |
| AE034 | PR036 | [Nitrate](https://www.filmconvert.com/tutorials?product=nitrate&software=adobe) | F/F | Vary grain by exposure versus gauge. Supply profiles locally and apply the camera transform once. Exclude grain from a LUT. |
| AE035 | PR042 | [Beauty Box Video](https://digitalanarchy.com/beauty-box-video/) | F/P | Anonymous swatch weights suffice on the chart. A face moving past a like-colored wall under changing light needs temporal isolation. |
| AE036 | PR043 | [Flicker Free](https://digitalanarchy.com/support/flicker-free/) | F/F | Both need timed motion compensation. Check a hard cut and a periodic pulse separately. A lower mean alone proves neither. |
| AE037 | PR041 | Neat Video | P/F | Reduce Noise is the menu entry in [AE](https://www.neatvideo.com/support/quick-start-guides/nv6/ae) and [Premiere](https://www.neatvideo.com/support/quick-start-guides/nv6/pr). Nine 8K pictures exceed the GPU visit limit. Five 1080p pictures allow bounded tiles. |
| AE038 | PR046 | Twixtor | P/P | Learned interpolation needs a suitable admitted model. Reverse variable-rate brackets leave clip duration and linked sound to the timeline. |
| AE039 | PR047 | [ReelSmart Motion Blur](https://revisionfx.com/products/rsmb/premiere-pro/) | F/F | A planar bar crosses tiles. The panorama crosses a seam and a pole. Both must leave stationary detail sharp. |
| AE041 | PR048 | DE:Noise | F/F | Protect newly uncovered lettering versus remove isolated film dirt. Reject occluded donors in both. |
| AE042 | PR050 | FieldsKit | P/P | Reconstructing woven rows in place preserves cadence. Changing field metadata or emitting two pictures per interval requires host work. |
| AE043 | PR052 | [SmoothKit](https://revisionfx.com/products/smoothkit/) | F/F | AE uses a signed map to sharpen and soften different regions. Premiere tests adaptive smoothing on one picture. |
| AE084 | PR020 | [Animation Composer](https://misterhorse.com/what-s-new/premiere-composer-renamed-to-animation-composer) | P/F | Premiere Composer is the earlier name of the Premiere edition. Browsing personal compositions exceeds the local, protected-end title test. |
| AE085 | PR021 | [Motion Bro](https://motionbro.com/products/stretch-overlap-transitions/) | P/P | Creating an overlapping layer pair and repairing cut handles after a trim require different edits. Packs can be sold by host. |
| AE086 | PR074 | [AEJuice Pack Manager](https://aejuice.com/blog/improve-render-speed-premiere-pro/) | P/F | Account acquisition stays closed. Local editable and rendered choices work only for an item that supplies those variants. |
| AE092 | PR084 | [Influx](https://www.autokroma.com/Influx) | P/P | Both need packet refill after seek. Premiere also needs stream identity across relink. Log which importer claimed MKV before crediting the decode. |
| AE095 | PR085 | [AfterCodecs](https://www.autokroma.com/AfterCodecs/Main_Features/) | F/P | One MOV profile with program stereo differs from marker ranges, alpha and independent tracks. A mix cannot reconstruct canceling stems. |

**Exclude component and edition collisions.** [Boris FX](https://support.borisfx.com/hc/en-us/articles/10006962512909-What-is-Mocha-General-Mocha-Pro-and-Mocha-AE-information)
distinguishes Mocha AE, tracking inside Sapphire and Continuum, and Pro inside Silhouette.
Keep AE005 separate from PR033. Keep AE033 Colorista apart from Looks and PR037
[CineMatch](https://www.filmconvert.com/plugin/cinematch) apart from Nitrate. The
[additional AE cases](ae-evidence.md#additional-cases) AX12 and AX16 correspond to the
Nodes family (different editions, PR070) and FxFactory Pro (PR059). They add no scored pair.

**Check the join.** Compare all 10,000 pairs by unordered [requirement sets](requirements.tsv).
Equality finds 42 candidates. Only seven are matches. It incorrectly pairs AE034 with PR037
and misses 13 real pairs including AE003 with PR034. Even a true match with identical keys
can split on budget, as [Neat Video](performance.md#five-pictures-through-a-cpu-filter) does.

## Minimum bundles in proof order

Keep the [common obligations](capabilities.md#always-required) and
[delivery dependencies](changes.md#delivery-order-and-stop-conditions). The following order
prioritizes tests that isolate the next dependency. Each set contains exactly the keys of its
example rows. Read each set independently. These are minimum **indexed** requirements. A key can
cover several operations and says nothing about an actual offer. Use `xtask needs` for the
row and `xtask video` for its limits. Counts below require exact set equality.

| Priority | Bundle and first case | Why this case comes here |
|---|---|---|
| 1 | `image` · AE030, PR071, SP001 | After the unchanged coverage package, test spread and cutoff through the writer. Ten full product rows use only this key. Of 102 such Sapphire rows, six still lack the required algorithm or bounds. |
| 2 | `cut` · PR064, SP232 | Add two host-owned clocks before optional sources. Test a reversed asymmetric reveal. PR069 and 62 other Sapphire rows also use only this key. |
| 3 | `image peer` · AE029, AE043, SP109 | Change only the second occurrence. Reversing subtraction detects swapped inputs. All 21 exact Sapphire matches require FilmCraft binding. Add `plane` only for typed data such as SP135. |
| 4 | `image time` · AE049, SP215 | Resolve presentation identity before estimating motion. Eleven of 12 exact Sapphire matches fit both designs. SP217 requires 64 distinct samples. |
| 5 | `image time motion` · AE036, PR043, SP211 | Six full product tests share these keys. Recover one moving peak to rule out a dissolve. Branch separately to `image time history` for SP201 and cold replay. |
| 6 | `image time motion analyze` · PR041 | Verify one stamped profile on reopen. AE037, PR033 and PR044 have the same keys and still lose scale, donors or crop validity. SP293 separately needs a Job selector for one side of a cut. |
| 7 | `image color library` · AE034, PR036, SP070 | Prove profile identity with packaged tables before enabling an editor. Four product tests fit. SP101 still needs a pinned configuration resolver. |
| 8 | `image graph controls panel keys` · PR031 | Keep preview overrides private and the keyed target stable across reorder. SP230 has identical keys but needs scaled and offset links. |
| 9 | `selection keys command` · AE058 | Prove identity and one undo before adding an easing library or timeline shift. Replace a key at the same tick before commit. |
| 10 | `time audio panel analyze selection timeline text command` · PR017 | A reviewed ripple combines sound analysis with linked cue edits. Lock one affected cue after preview and reject the whole change. |
| 11 | `audio codec file writer` · AE095 | Decode the MOV and match [interior cues](media.md#what-the-writer-receives) as well as both ends. PR086 adds a GXF input direction despite identical keys. |

Synthesis and pointwise color can branch directly from the image proof. There are 35
`image synth` and 18 `image color` Sapphire cases, all core/core. Neither needs a timeline
edit. The `audio` case PR080 can start with a prepared insert and independent block tests.
This order is advisory. It estimates neither engineering cost nor demand.

## Audit of the other full verdicts

The crosswalk accounts for nine full AE rows and eleven full Premiere rows. The remaining
62 are grouped below by the check that could overturn full credit. Every ID occurs once in
this table. Keep the [original proof](README.md#search-and-verify) and its complete dependency
set. The shared checks below narrow the claim further.

| Full IDs outside the pairs | What must survive |
|---|---|
| AE005 AE006 AE007 AE008 AE009 AE010 AE011 AE012 | [Local paint, keying and insertion](scene-inputs.md) must distinguish source, donor, foreground and matte revisions. Export solved mesh samples only. No live scene projection. |
| AE025 AE052 AE055 AE061 AE063 AE068 AE070 | [Owned controls and expression links](ae-automation.md) keep identity and evaluation time through copy or bake. Reject ambiguous references and singular parent transforms. |
| AE029 AE030 AE047 AE048 AE049 | Reject insufficient tile reach and seeds that change with crop. Vary only the dirt layer in AE029 and require every AE047 burst to follow one clock. |
| AE033 AE079 | Cancel the guided grade without changing the inspector. Keep the gallery on committed, authorized pixels even while a draft is visible. |
| AE057 AE058 AE060 AE062 AE066 | Preserve untouched key sides, dependent shape operators and membership after reorder. Recheck every destination before one commit. |
| AE071 AE074 AE087 AE093 AE100 | Verify glyph identity, text timing, instance overrides, shape topology or checker anchors on the delivery revision. A stale sibling or cue must never receive the change. |
| PR011 PR012 PR013 PR017 PR022 PR023 PR028 | [Review the actual edit](pr-editing.md). Test sample-to-marker conversion, monitor inversion, duplicate target ticks, locked tracks, cut direction, sound offset and title exit respectively. |
| PR037 PR038 PR039 PR040 PR061 PR067 PR072 | Separate camera conversion, spatial diffusion, per-channel curves, valid-pixel reductions, range protection and visual comparison. Never compute statistics from a display-only preview. |
| PR045 PR051 PR053 PR054 PR058 PR062 PR071 PR073 | Test seam or pole support, tile-spanning holes, saved stroke identity, glass alpha and padded highlights or detail. [PR053 remains a disputed listing](pr.md#selection-and-evidence). |
| PR059 PR064 PR065 PR066 PR068 PR069 PR070 | Separate a running generator from held inputs, progress from clip time and a local projection from a host camera. PR065 assumes two aligned opaque copies and one sound stream. |
| PR080 | [Compiled DSP](media.md#models-and-local-assets) must preserve latency across blocks and reset on seek. No learned-model or live service claim. |

### Corrections behind the grades

- The [Colorista guide](https://help.maxon.net/rg/en-us/Content/html/01-Colorista-magic-bullet-colorista.html)
  sends wizard results back to editable fields. AE033 uses a raster effect because the
  [builder](../sdk.md#31-the-plugin-builder) omits a placement editor on `color.transform`.
  PR039 and PR040 need only parameter editors. [FilmTouch](https://www.pixelan.com/filmtouch/help-adobe-premiere-plugins.htm)
  allows a swatch for PR067. PR072 uses a point on the input, sampled by the effect itself,
  and [two host previews](../ui.md#39-preview) of visible clips at the same tick. The
  comparison grants no render input. [Cinema Grade](https://www.cinemagrade.com/) is a legacy example.
- The [FilmCraft preview list](../apps/filmcraft.md#5-ui-integration) omits the SDK's Child
  source. For PR031 use a fixed recipe with a declared output selector and override that
  parameter in a Placement preview. Verify that the saved output still includes the downstream
  flare. A direct inspector for arbitrary child graphs remains unproved.
- AE035 never stores a subject record. PR042 cannot use `OwnData` to persist a sensitive
  track. Follow the [session restrictions](media.md#models-and-local-assets). For AE043
  map strengths 0, ½ and 1 to −1, 0 and 1, then add that multiple of the source minus its
  edge-aware mean. A blur-only implementation fails the positive control.
- For PR045 and PR047 use an 8×4 panorama with distinct texels. Sample (−1,1), (1,−1)
  and (1,4). Expect (7,1), (5,0) and (5,3). Crossing a pole reflects latitude and adds
  half a turn. [Require whole eligible input or refuse](../compute.md#2-images-at-the-boundary).
  This tests our resampling rule independently of any vendor implementation.

## Sapphire recount

Join by SP ID, article heading and canonical URL. Count each primary test once, including
both builders. The eight time neighbors are repeat challenges. A second test or an
optional host control never changes the denominator. Columns give EffectCraft/FilmCraft.

| Manual interval | Core/core | Core/binding | Gap/binding | Gap/gap | Inputs initially unassigned |
|---|---:|---:|---:|---:|---:|
| [SP001–112](sapphire-optics.md#second-checks) | 86 | 17 | 2 | 7 | 138 |
| [SP113–199](sapphire-synthesis.md#second-checks) | 68 | 16 | 0 | 3 | 100 |
| [SP200–229](sapphire-time.md#second-checks) | 20 | 7 | 1 | 2 | 26 |
| [SP230–298](sapphire-cuts.md#second-checks) | 67 | 0 | 0 | 2 | 70 |
| Total | 241 | 40 | 3 | 14 | 334 |

All 43 FilmCraft binding rows have `peer` and no other SP row does. Only 40 have
a core EffectCraft route. SP077 needs a motion map tied to a frame pair, SP112 needs
two registered depth pairs and SP216 needs 100 distinct times. Binding alone leaves
these open. Of 632 input labels, 298 default to the current layer. Counting the other
334 as required reads would overstate even ordinary glow. The 207 Mocha markers
do not qualify any tracking Job.

[SP211](https://borisfx.com/documentation/sapphire/ae/repairframes/) now tests a moving
dot across two defective frames. Changing either damaged frame must leave both repairs
unchanged. A dissolve also ignores the damage but leaves two peaks. Keep the existing
[SP215 arithmetic check](performance.md#ten-pictures-and-eight-bindings) on any cached
implementation. See [review 14](reviews.md#14--two-host-crosswalk) for the checks performed.
