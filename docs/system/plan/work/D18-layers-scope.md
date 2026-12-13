# D18 · FilmCraft peer reads (X18)

**Paper decision · 13 December 2026 UTC.** Offer `layers@1` at L1 for a picked clip
at the host's current sequence tick. The pin cannot serve this directly. Keep it out
of the published offer until F3 passes. No track-relative selector or guest-chosen
peer time. The user picks a stereo partner, depth map or wipe graphic once. Moving
another clip into its place never transfers consent.

**Source · plugins-filmcraft@05825bc05f5a.** P = `crates/project/src`,
R = `crates/render/src`, M = `crates/media/src`.

- `ItemEnv::track` takes an index and uses `self.t` (R/vfx.rs:50–51,153–159).
  `render_seq_tracks` → `seq_canvas` selects that position even when hidden. It can mix
  both sides of a cut or use `Track::item_at(t)` (R/lib.rs:227–249,268–281,
  P/track.rs:352–355). After a swap the same index and tick select B in place of A.
- **The skip is in `ItemEnv::frame`**, which omits temporal effects before the caller
  (R/vfx.rs:106–109,121–147). The track path can run them.
  `item_layer_ex` supplies an environment and `echo` reads other times
  (R/lib.rs:641–660, R/vfx/temporal.rs:38–54,82–86).
- Even `base_layer` can render a nest or mix another sample. `video_source_time`
  accounts for holds and reverse snapping. `ImageSequenceSource::video_frame`
  can return a neighbour for a missing frame (R/lib.rs:696–714,726–775,
  P/track.rs:194–217, M/sequence.rs:235–253).

**Paper contract.** Project a host-picked occurrence to `NodeRef<kind::Layer>`.
`layers.layer` takes a stage and returns an optional image. It has no time argument.
`temporal.at` takes a bound input, so it cannot retime that image (sdk.md:983–989,
1005–1007,1059, kinds.md:1738–1740). Persist the document, sequence occurrence,
track ID and `ClipId` (P/track.rs:64–81,299–303). Resolve afresh on a pinned revision.
Check `media.read` for the occurrence, requested stage and exact mapped samples,
including nested and upstream dependencies. Refuse cycles and unprovable samples.
Key cached work by that binding, revision, source stamps, sequence tick, resolved
samples and grant epoch. Recheck before reading, cache insertion and delivery.
An unresolved saved reference stays `None` until rebound. Never reuse its old permit.

## apps/filmcraft.md §2.2 · line 149

Before

```md
| `layers@1` | raster kinds | L1 | R/vfx.rs:44 `FxEnv::track`, clip and track references |
```

After

```md
| `layers@1` | raster kinds | L1 | `layers.layer` reads a picked clip at the current sequence tick. Bind sequence occurrence, track ID and `ClipId` at a pinned revision (P/track.rs:64–81,299–303). Require `media.read` for the stage and every mapped sample. Refuse ungranted predecessors. A track identifies the clip's owner only. Never resolve by position (R/vfx.rs:121–159). Prove at F3 before publishing. |
```

## roadmap.md · line 83

Before

```md
| F3 | F2 | FC compositor → timeline reviewer | Test the adjustment, mask and sentinel below. An external entry with no built-in definition must execute or visibly refuse. Compare cached and forced CPU paths. |
```

After

```md
| F3 | F2 | FC compositor → timeline reviewer | Test the adjustment, mask and sentinel below. An external entry with no built-in definition must execute or visibly refuse. Compare cached and forced CPU paths. Run the [peer cases](plan/work/D18-layers-scope.md#f3-peer-cases) separately. Prove the picked clip and tick. Refuse a track position, a swapped clip and a processed read needing an ungranted temporal predecessor. Fail on skipped effects, substitute pixels or late delivery. |
```

## F3 peer cases

**Hypothesis · unrun.** Use a separate `raster.effect` probe. Keep the E8 guest frozen.
Copy A's opaque marker into a black patch. Use aligned clips at 25 frames/s with
zero source In. For Echo, put one opaque yellow copy from 40 ms earlier in front
at full strength. Grant only the stated stage and samples per trial. Codes below are
host gate outcomes, never extra `Option` variants (permissions.md:675–694).
Inspect the peer dependency trace. A refusal must expose no image, fetch no
unauthorized sample and publish no result. Repeat cold and warm on both paths.

```text
case: A Source at 40 ms, red marker => red patch
case: A Source at 80 ms, green marker => green patch
case: request “below me” by track position at 40 ms => refused: Denied
case: pin A at 40 ms, move A and put blue B below before the live read => refused: StaleRevision
case: A Composited at 40 ms with Echo and 0 ms granted => yellow patch
case: A Composited at 40 ms granted, Echo needs ungranted 0 ms => refused: Denied
case: A Source at 40 ms with that Echo present => red patch with no Echo read
case: A Source at 40 ms missing, 0 ms present => refused: Unavailable
case: revoke after a warm hit before delivery => refused: Retired
held: reviewer picks a fresh nonblack marker and tick after freeze, swaps the other markers => only the picked marker appears
null: a do-nothing effect leaves the black patch unchanged at both ticks
```

**Added by the lead from [D18V](D18V-layers-check.md) (pair check, agree with changes).** Run these with the cases above; each defeats a wrong host that passes them.

```text
case: host tick 40 ms, guest requests the peer at 80 ms with both samples granted => refused: Denied, zero peer fetches
case: fresh revision, tracks reordered, read saved A at 40 ms => red patch (the old index yields blue)
case: same revision, B placed directly after A, read A at 80 ms => None (track lookup yields blue)
case: warm A, then explicitly bind and grant B at 40 ms => blue patch (a stale cache yields red)
case: at 80 ms two full-strength front Echoes at −40 ms, 0, 40 and 80 ms granted => yellow patch
case: same stack with only 40 and 80 ms granted => refused: Denied before fetching 0 ms
case: warm opaque red Source, then read Masked at the same tick => mask alpha 0.25 (stage-blind reuse yields 1)
case: nested peer with two source In values, pick the green second occurrence => green patch (the shared sequence alone can return red)
case: native Track Matte Key, alpha-1 then alpha-0 clips on the matte track above => foreground alpha 1 then 0
```

**Paper joins · 0 status changes.** PR049, PR057 and PR063 stay `partial`
(`joins/filmcraft.tsv:50,57,63`). Their aligned `LayerStage::Source` cases fit.
Typed stereo and depth projections and a dedicated third cut input remain missing.
Transition execution still follows F5 (roadmap.md:274).
