# Authoring a FilmCraft edit

[Product tasks](pr.tsv) · [Evidence by ID](pr-evidence.md#product-ledger) · [Review record](reviews.md#results)

**Let the artist review the consequences of an edit on the exact sequence that will change.**
A cut suggestion at frame 20 is insufficient. The artist needs to see which speaker,
camera, linked sound, cues and later clips would move, and which would stay put.
The 38 workflow checks below use [FilmCraft at 05825bc05f5a](../apps/filmcraft.md#1-snapshot)
and its path abbreviations. The [kit at 7c9c70be34e1](../../redesign/BASELINES.md)
has two crates, ext-core and ext-store. All author calls refer to the API 4 proposal.
Examples and numerical expectations are ours. Arrows compare with review 02.
[Review 10](media.md#four-grade-changes) updates PR074.

## From analysis to one undo

1. **Capture the target.** For a context action keep the clicked clip separate from
   the ordered selection, primary, targeted tracks, Program sequence and Source monitor.
   Bind document and sequence revisions, selection epoch when relevant, occurrence path,
   track IDs, links and lock policy. Read `tracks`, `clips`, `map` and `source_at` through
   [timeline](../document-api.md#72-timeline) on the admitted snapshot. Two uses of the
   same media can have different source In, speed, active angle and transcript coverage.
2. **Analyze only the approved window.** A panel declares its Jobs and calls
   `cx.start_job::<J>(id, &args)`. Under `document.read` and `media::Samples` use
   `cx.media().samples(&media, span)` per stream. Keep frame index, rate and channel labels.
   Missing or pending sound never contributes a zero. A [checkpoint](../sdk.md#514-job-and-placement-data)
   ends leases. Reacquire and compare sources each unit. Keep the project untouched.
3. **Hand off a result.** Observe `Topic::Job(handle)` for completion. Exchange bounded
   candidates via [project cache](../sdk.md#85-settings-and-the-store) only with equivalent
   [store bindings](../permissions.md#package-resources-settings-and-store). Match run,
   source stamps, scope, settings and complete ordered page set. An old completion, evicted
   page or revoked input invalidates review. Never put handles in the cache. For a one-time
   read without retention use a fitting single interaction or withhold resumable review.
4. **Show the actual candidate.** List original In/Out beside proposed In/Out and the reason
   for each change. Distinguish keep, cut and unresolved in text as well as color. Selecting
   a row auditions its boundaries in the authorized monitor. A [docked panel](../ui.md#82-staged-preview-in-a-panel)
   uses `cx.stage` from base on every override. Watch `Topic::Pending`. Bind
   `cx.commit_pending()` to the displayed revision and `cx.cancel_pending()` to Cancel.
   Stage cuts A+B, press Apply, then let the panel receive the replacement A alone
   before dispatch. That old click must commit neither version. A failed restage
   removes the superseded preview.
   Alternatively a [command](../sdk.md#510-session-entries-and-command) with `preview@1`
   begins a draft and ends with `cx.open_page(page, Bind::Draft(draft.id()))`. The page
   calls `draft.restate` under both entries' scopes. The page gets no inherited
   handles, second edit or tap on the private preview.
5. **Publish once.** Host review covers split IDs, transition loss, net duration, affected
   tracks and new gaps. Recheck the entire diff and authority on fresh Apply or host OK.
   Only the accepted revision reaches autosave, export and shared caches. Resolve the
   commit receipt before retry. Undo within a bound page changes the proposal alone.

Seed document history with a redo branch. Fail change two, close the page, revoke a mic
and change the selection away and back in separate trials. Expect no plugin project event,
revision bump, history change or lost redo. Preserve any independent user change. On success
compare project, selection, playhead, marks and link identities before, after, after one undo
and after redo. E/lib.rs:1283–1319,1350–1365,1546–1549 explains the trap. `edit_group`
can roll back yet emit ProjectChanged. `one_undo_step` can keep a failed prefix. Stage privately.

## Cuts and clocks

### A reviewable ripple

[AutoCut's preview](https://knowledge.autocut.com/en/article/how-to-use-autocut-silences-1bnz8nf/)
separates scope, detection, margins and review. At 25 fps keep 90 ms at the start
and 70 ms at the end of a measured pause [400,1000) ms. Snap the remaining [490,930) ms inward to
frames [13,23). Selecting those same remaining milliseconds as speech for removal
snaps outward to [12,24). Convert indices through `tick_of`. Merge overlaps and touching
cuts on the original clock. Apply right to left in one `tx.timeline()?.extract(sequence,
&targets, &spans)` under `document.edit`.

For two removals [5,9) and [30,32), map a boundary t to the number of surviving frames
before t. A synced cue [20,40) becomes [16,34) with its text intact. A linked clip
crossing both cuts splits into surviving pieces. A sync-only music bed [0,50) requires
explicit targeting and fresh review or refusal. If instead it starts at 40 it shifts to
34. An independent bed stays at 40. A locked affected cue prevents both cuts. Compare
D/lib.rs:416–429, which clears sync-only intersections and skips locks, and
E/commands.rs:2872–2888, which consumes live marks and changes editor state.
Neither is the [D132 contract](../apps/filmcraft.md#two-sequences-and-a-reviewed-ripple).

| ID | Grade | Second check and failure control |
|---|---|---|
| PR015 | Partial | [AutoPod](https://www.autopod.fm/pricing) needs separate speakers. Map A alone → A, A+B → wide, B alone → B. Mute B or revoke its stream and invalidate the old proposal. Test actual cuts below. |
| PR016 | Partial | [Chapters](https://learn.firecut.ai/features/detect-chapters) after the two cuts need region [16,34) or point 16. Preserve an existing absolute marker at 20. Read back Chapter kind. Count [every other zoom](https://learn.firecut.ai/features/add-zooms) on surviving guidance cuts. Scaling one clip leaves an overlaid title still. |
| PR017 | Partial → Full | The measured pause, unequal margins, preview and linked cue all fit D132. Expand scope only on explicit inclusion. Restage without the second cut and check the cue ends at 36. A silent skip of a lock fails. |
| PR018 | Partial | Keep the reference pinned. A take starting at sample 2,000 needing −2,105 would start at −105. Refuse before moving either. Test a third clap against the [drift ratio](pr.md#1-pr015-and-pr018--a-synchronized-recording-can-still-produce-a-bad-edit) before proposing a derivative. |
| PR076 | Partial | [Rough Cut](https://docs.primcut.app/features/rough-cut) separates transcription, take judgment and overrides. Keep the second identical phrase by word revision, speaker and occurrence. Trim a fresh duplicate only. A private preview supplies no durable copy. |

D/transcript.rs:68–107 can omit held or reversed words and suppress a lower track
at a word midpoint. Cover just that midpoint on another track. The waveform must
still veto a pause. Resolve a word across a repeated source interval explicitly.
Keep the source transcript unchanged on cue edits. Analysis of the accepted new
sequence is a separate run if the next operation needs new media evidence.

### The audio must survive the angle change

At 24 fps, switch a 30-frame occurrence at frames 10 and 20. Require A, wide, wide,
B at 9, 10, 19, 20. Compare every one of 60,000 sample frames per channel at 48 kHz
against the uninterrupted mix, even with [audio following video](https://helpx.adobe.com/premiere/desktop/edit-projects/set-up-multi-camera-sequences-for-editing/create-a-multi-camera-source-sequence.html)
selected in the editor. Compare audio IDs, routing, fades and links too.

E/multicam.rs:753–784 uses time to find a whole clip. Repeating the switch on the
same ID can leave only B. An explicit audio ID can enter even in video-only mode.
D/multicam.rs:168–207 can split linked audio and omit locked tracks. The proposed
[typed switch](../apps/filmcraft.md#speed-synchronization-and-linked-edits) must
resolve the right-hand pieces inside the host draft. Splitting at 20 then 10 keeps
the left ID available for the second split. Validate angle membership on each result.
Refuse an unreviewed structural sound change, a locked second change or an oversized
show before publishing any prefix. At two splits and two switches per three-shot group,
251 independent groups would need 1,004 steps before any other work. A list would
need its own typed offer. Even one list step must fit the [8 MiB draft](../limits.md)
and a View reply must fit 2 MiB.

For `clip.synchronize` compare signed sample offsets and source coverage separately.
At 25 fps a requested start of +1 sample lands at 1,920 with source In advanced by 1,919 samples
at unity speed in E/multicam.rs:326–330,419–457. This can also shorten a long take
by a frame. A matching clap then hides lost head material. Reject when exact coverage
is required. [Drift correction](https://help.maxon.net/rg/en-us/Content/html/Pluraleyes-the-menu-items.html)
cannot be represented by that slip.

### Presets and retiming

For [In, Out and Scale](https://helpx.adobe.com/premiere/desktop/add-video-effects/apply-video-effects/create-effect-presets.html)
use a 100-tick fragment with relative keys 10 and 80. Give the target source In 100
and media length 120. E/presets.rs:680–682,718–732 gives (110,180), (130,200)
and (112,196). Scaling keys 0 and 1 from length 3 to 2 puts both at zero.
Resolve collision policy before insertion. Preview any overwritten key by ID.
For protected timing use [fragment fit](../document-api.md#71-motion) and scale
only the middle. Reject a destination shorter than the fixed ends.

For PR014 keep destination [0,12) and map its three four-tick parts to source
starts 10, 14, 14 with slopes +1, 0, −1. Ticks 3, 4, 7, 8, 9 read 13, 14, 14,
14, 13. Mapping source 13 back to just tick 3 loses 9. Use `timeline.retime`
only with a valid solution for linked sound. A picture `time_map` cannot do this edit.

For a duration change at 2×, linked V [0,20) and A [0,16) shrink by 10 and 8.
The largest signed change is −8. A V follower at 20 moves to 12, leaving two frames
of gap. An A follower at 16 moves to 8. With V primary, sync-only observers starting
at 18 and 22 move to 18 and 14 respectively on **separate** clear tracks.
Permute the member list. D/lib.rs:1316–1337 takes the first origin, so the adapter
must preserve the primary explicitly. Refuse a locked displaced item or a non-ripple
extension clamped by a neighbor. Check pitch policy, cue mapping and handles again.

## Actions, beat grids and metadata

Search can return a typed action plus eligible targets. Store its qualified ID and
inert arguments on a user shortcut. For a single undo compile the admitted edits into
one transaction using [generated bindings](../sdk.md#75-app-commands). Replaying
[several commands](../permissions.md#commands-and-batches) gives no such guarantee.
An unavailable step disables the recipe. Never fall back to a menu name.

| ID | Grade | Second check and failure control |
|---|---|---|
| PR001 | Partial | [Excalibur chains](https://manuscript.knightsoftheeditingtable.com/extensions/excalibur/user-commands) can include keystrokes. Test two identical stage names in reverse order. Apply Merge only to the second stable ID. The SDK's `tx.apply_preset` needs own-package placement access. A foreign preset requires host application. |
| PR002 | Partial | [Watchtower’s file completion fix](https://manuscript.knightsoftheeditingtable.com/extensions/watchtower/change-log) motivates replacing an in-progress file between enumeration and import. Recheck the stamp and bin ID. Do not delete the prior item or infer a rename from name equality. |
| PR003 | Partial | [Unnest](https://manuscript.knightsoftheeditingtable.com/extensions/grave-robber/what-is-it-for) two overlapping opaque children at parent opacity ½. Applying ½ separately produces alpha ¾. Require group evaluation or refuse before replacing the nest. |
| PR004 | Partial | [Quiver start markers](https://manuscript.knightsoftheeditingtable.com/extensions/quiver/settings) at local 8 and 3 with old start 40 require new start 45 to keep the hit at 48. Check a linked locked partner and the outgoing handle after this shift. |
| PR005 | Partial | With a 10 s idle cap and activity only at 0 and 25 s, change sequence at 12 s and stop at 30 s. Credit 10 and 5 s respectively. Timer wakeups cannot prove activity elsewhere. |
| PR006 | Partial | Reverse the [pivot test](pr.md#six-changes-to-the-assessment) from 90° to 0°. The same midpoint must survive. Compare a half-frame sample after a rate change against a frame bake. |
| PR007 | Blocked | A viewer tap may contain the correct frame. Attempt image paste with an unrelated text clipboard. No still, no clipboard mutation and no history. |
| PR008 | Partial | Disable the shortcut target and enable a namesake from another package. Reject both a stale saved binding and an unsolicited device trigger. |
| PR009 | Partial | Queue the same named preset for two projects. Changing one saved Location must not redirect the other's frame or change the application's defaults. |
| PR010 | Partial | At a cut at 10 on the chosen video track, incoming B with In 40 gets the point at 40. Show its other uses. A duration marker [9,11) crosses two owners. Require a split decision or keep the original. |
| PR011 | Full | [BeatEdit](https://aescripts.com/beatedit-for-premiere-pro/) on one unmodified WAV at unity speed and sequence origin. At 48 kHz use peaks 1 + 24,000n and page break 48,001. Keep alternate beats in [1,144001). Expect sequence ticks 5,292,000 / 254,021,292,000 / 508,037,292,000 exactly once. |
| PR012 | Full | On a 960×540 monitor showing 1440×1080 media at pixel aspect 4/3 in 1920×1080, box the upper-left 480×270. With default center anchor expect 720×540 source pixels, 200% scale and position (1920,1080). Cancel on monitor switch. |
| PR013 | Full | [Mask to position](https://creatorstoolbox.com/products/motion-tracker-for-premiere-pro) needs no raster geometry grant. Sample keyed contour centers on the owner clock, transform to sequence, then key the overlay on its own clock. Refuse two distinct positions at one held target tick. |
| PR014 | Partial | Halve a key interval at unchanged value range. Double endpoint speeds to retain the shape. Preserve neighboring tangents. Apply the separate map and duration tests above. |

[Clip and file metadata](https://helpx.adobe.com/premiere/desktop/organize-media/edit-metadata/metadata-in-premiere.html)
can differ. Keep an occurrence note, a project source marker and a file write separate.
E/source_monitor.rs:190–225 targets media, clamps duration and defaults to Comment
with empty URL. E/commands.rs:3251–3294 also creates Comment. E/marker_edit.rs:117–154
and [motion markers](../document-api.md#keys-and-time) support ID-based edits.
Before optional deletion prove that the new owner can retain kind, duration, link,
label and comment. Reject lossy transfer atomically. Never write XMP as a side effect.
Keep two equal-time notes distinct. Deduplicate PR011 by analyzed beat identity across
pages, never by deleting unrelated notes on that tick. 1,001 individual
adds exceed the draft step limit even if the bytes fit.

For PR012 use [gesture updates](../sdk.md#513-toolpointer) from base, including Release.
Overlay marks cannot take input. R/lib.rs:463–513 separates anchor and position.
For PR013 check P/track.rs:193–222 and E/masks.rs:549–573. Hold Filters changes the
effect clock independently of picture hold. Refuse an out-of-range sample before native
clamping. Verify saved key identities and values after reopening.

## Titles, sound cues and delivery

| ID | Grade | Second check and failure control |
|---|---|---|
| PR019 | Partial | [Captioneer editing](https://docs.captioneer.com/resources/faq) exposes graphics after conversion. Compare old generated value, current override and new cue per word ID. Update untouched fields, preserve one-sided changes and flag divergent edits. A spelling match cannot resolve two identical neighbors. |
| PR020 | Partial → Full | Browse indexed local graphics and sounds, apply one [editable title](https://misterhorse.com/changelog/starter-pack-for-premiere-composer/3283) through `tx.apply_fragment`. With protected ends 6 and 4, fitting 30 frames to 20 maps middle key 16 to 11. Reject length 9. Verify the first instance did not change. |
| PR021 | Partial | Rebuild the transition against new endpoint IDs after trim. Refuse when the same name now supplies three of four required incoming frames. A packed script cannot repair the cut. |
| PR022 | Full | Use a bound cut preview for a seeded shake. Reopen, render in shuffled order and compare both lopsided edge markers with the same evaluation order of transforms. A flipped pan must fail. |
| PR023 | Partial → Full | [Paired effects and sounds](https://premieregal.com/blog/2022/9/10/premiere-pro-fx-new-plugin-review) need only one configured look and hit here. Preview the admitted Entry on the clip, freeze overrides, stage that fragment and insert the approved local sound together. Hit offset 3 at cut 42 needs start 39. Lock audio after preview and reject both. |
| PR024 | Full → Partial | [Caption Burner](https://fxfactory.com/help/captionburner/topics/parameter-captions.html) can format a substring. Swap emphasis between two words of identical text. Uniform track styling produces identical frames. Test subframe loss below too. |
| PR025 | Partial | At [10% margins](https://eztitles.com/Webhelp/Plugins/AdobePremierePro/safe_area.htm) on 1920×1080, x ink [194,1726) plus 2 px fits [192,1728). Another pixel fails on both sides. Recheck after a font change. |
| PR026 | Partial | At fixed face transform rotate the extruded title edge-on. Flat face motion cannot produce the visible side. Shorten below protected length and require refusal. |
| PR027 | Partial | Swap selected and unselected overlapping glyphs without changing the flattened picture. Trails must follow the selected ink. Unit offsets alone cannot separate it. |
| PR028 | Full | [Roll](https://fxfactory.com/info/manifesto/) a prelaid 2160 px block through a 1080 px frame. With both ends offscreen and linear motion, key offsets +1080 to −2160. Seek to midpoint −540 and include post-roll to see the exit. |
| PR029 | Partial | Move an interior vertex at fixed endpoints after baking the route. Halfway along the new arc should change. Flag stale keys until rebuilt. |
| PR030 | Full → Partial | [Easy Counter](https://fxfactory.com/help/easycounter/35AE2713-9787-459F-BA8C-0BB41CC18A84.localized/B499E8CD-4942-4F1A-A52E-70E7134D6451.localized/) offers clip and keyed controls. Our remaining-seconds test needs the current duration. At 30000/1001 fps with 300 frames, ceiling of time left changes 10→9 at frame 31. Trim to 270 frames and frame 30 must already show 9. |
| PR074 | Full | Keep editable and rendered variants keyed by format and digest. Disable the rendered choice and try its old drag payload. Do not silently insert another variant. |

PR020 and PR023 test local content authored for Craft. Neither test requires online
acquisition, executing a foreign template or evaluating an arbitrary pack. [FilmCraft previews](../apps/filmcraft.md#5-ui-integration)
support a bound Entry with typed overrides. Sound placement is checked on the accepted
timeline. A preview image alone gives no evidence of sound or permission to read it.

For PR024, SRT and WebVTT use elapsed times here. With a one-hour display start and
25 fps, boundaries 0, 40, 80 ms produce A then B then blank. Require one burn per
frame on the selected track and compare with burn disabled. E/captions.rs:301–352
can create a sequence and insert a new first track. Pin an existing destination and
show track changes. The labeled-time adjustment there concerns SCC/MCC.
`crates/captions/src/burn.rs:120–139` wraps plain lines in track style.
At the [locked library revision](#source-experiments), 0, 20, 40 drops B with a
warning, while 0, 21, 40 extends B to 80 without one. Compare proposed and requested
spans before approval. Require a new reviewed timing or refuse lossy import.

R/graphic_clip.rs:663–670,714–722 separates remapped design time from roll elapsed
time and length. PR028 can use a keyed native transform for the chosen duration.
PR030 needs two different answers at identical local time after a trim. The
[wire carries span](../compute.md#time-and-stages), but [modifier](../sdk.md#57-motionmodifier)
inputs expose units and RunCx time without a documented live length accessor.
A manually supplied end value works until trimmed. Test an explicit host-maintained
duration binding before crediting an automatic countdown.

## Audio and indexed material

R/audio.rs:244–257,347–377 places clip processing before gain. Feed ¼ into a square
insert then double the gain. Expect ⅛, versus ¼ in the wrong order. The native
`clip_signal` helper returns two channels after gain and excludes nested sources.
It cannot supply independent raw mics or a surround insert. Test the
[offered layouts](../apps/filmcraft.md#cache-and-audio-paths) independently.

At 48 kHz send one ½ impulse to each of L, R, C, LFE, Ls, Rs at sample offsets
0, 1, 63, 64, 127, 128. In a dry identity test with latency 32 require offsets
32, 33, 95, 96, 159, 160 on those same channels before host alignment. A mono
fold of opposite left and right inputs gives silence. Reject an unknown layout
before arming. Compare 192 frames rendered as 64+128 and 128+64, with the same
event at 64, one latency compensation at the parallel join and one tail drain.
A stereo pass gives no credit for 5.1.

| ID | Grade | Second check and failure control |
|---|---|---|
| PR075 | Partial | Use [vector search](../sdk.md#85-settings-and-the-store) with matching text and image encoder space, preprocessing and source digest. Deny the best hit before ranking and request one result. Expect the next eligible shot. Change a model pin and refuse the old index. |
| PR077 | Partial | [Two inserts](https://support.borisfx.com/hc/en-us/articles/14608194943885-What-is-the-best-order-to-stack-CrumplePop-audio-plugins) in opposite orders can see different noise. Reject downstream masks prepared against the old upstream signal, even on unchanged media. |
| PR078 | Partial | [Three gains](https://antinodeaudio.com/clear) on voice (¼,−¼), reflection (⅛,⅛), ambience (0,1/16) give (⅜,−1/16) at unity and (¼,−3/16) muting reflection. Keep one stereo bus. Prepared stems cannot separate new live input. |
| PR079 | Partial | At unity gain compare [0% and 100% processing](https://www.accentize.com/products/dxReviveManual.pdf#page=6) on a missing-band fixture. Require dry equality at zero and a continuous restored band across a window join at full treatment. Reject a stale overlap after relink. |
| PR080 | Full | With EQ and dynamics bypassed, [12 dB reduction](https://www.accentize.com/products/DialogueEnhanceUserManual.pdf#page=5) gives amplitude 0.251189 on an isolated fully classified noise component. Then re-enable both, vary spectral tilt and input level independently and compare seek after reset with fresh state. |
| PR081 | Partial | For [DeRoom](https://www.accentize.com/products/DeRoomUserManual.pdf#page=5) hold sensitivity at 50% and vary reduction. Require dry at zero. Compare equal direct impulses with short and long room tails. A fixed gate that clips the next syllable fails. |

For prepared results in PR077–079 and PR081 a [bound clip Job](../sdk.md#bound-audio-clip) scans ordered source
ranges and seals source-keyed data. Verify coverage again at prepare. The live block sees preallocated state and
timed controls. No model service in playback or offline insert processing. PR080
uses compiled adaptive DSP. Its grade does not cover missing-band synthesis.

## Source experiments

- At FilmCraft's Cargo.lock pin `51ae85bca957` in plugins-craft-libs, isolate
  `crates/captions/src/lib.rs:277–310` and `crates/time/src/lib.rs:371–374,398–405,438–452`.
  At 25 fps build [a,b), [b,c) for all integer milliseconds 0 ≤ a < b < c ≤ 80.
  Of 85,320 pairs, 36,350 lost B with a warning. With N(t) = 40 floor((t+19)/40),
  exactly those have N(a) = N(b) and N(c) ≤ N(a)+40. This adversarial grid gives
  no frequency estimate for real subtitles.
- For each source and target length 1…40 ticks, unit speed and In 100, run every
  relative key from zero to source length minus one through E/presets.rs:718–732.
  Of 32,800 Scale results, 28,648 had a fractional remainder discarded and 10,660
  equaled the preceding key's mapped value. These counts overlap. Check both anchor
  modes separately. For `frame_align` exhaust the first frame's sample phases at
  48 kHz for 24, 25, 30, 48, 50 and 60 fps. All 8,280 cases satisfied
  start − slip = request.
- Independently model every ordered pair of nonempty removals with endpoints 0…8
  and every nonempty cue on that grid. After merging, descending deletion and boundary
  remapping matched filtering individual frames in all 46,656 cases. Ascending deletion
  at unchanged indices gave the wrong sequence for 252 of 1,296 removal pairs.

Only the clock, normalization and preset probes ran isolated Rust function bodies
with minimal types. The ripple comparison is a mathematical model. All editor,
parser, DSP, plugin, UI and file-output tests above remain proposed.
