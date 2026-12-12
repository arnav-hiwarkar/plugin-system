# FilmCraft workflow checks

12 December 2026 · [Host plan](../../apps/filmcraft.md) · [Source and calculations](video-contract.md) · [Inventory](../../../redesign/apps/filmcraft.tsv)

Keep the [earlier paired cases](../../../redesign/pair/fc.tsv) as additional controls. Apply D120
to FC093 and require a real audio edge edit for FC097. The [product grades](../../apps/filmcraft.md#checked-product-rows-after-revision-2)
also test requirements beyond these individual tasks.

- FC035 combines [pause selection and bulk deletion](https://helpx.adobe.com/premiere/desktop/edit-projects/edit-video-using-text-based-editing/detect-and-delete-pauses-in-transcripts.html)
  with the effects of [sync lock](https://helpx.adobe.com/nz/premiere/desktop/edit-projects/change-clip-sequence/sync-lock-to-prevent-changes.html)
  on extraction. Review actual displaced clips alongside detected words.
- FC054 uses [Speed/Duration](https://helpx.adobe.com/uk/premiere/desktop/edit-projects/change-clip-speed/change-clip-speed-using-the-speedduration-option.html)
  as host context. Reverse, pitch preservation and ripple are distinct controls. Test them independently of image interpolation.
- FC096 [handle shortages](https://helpx.adobe.com/ca/premiere/desktop/add-video-effects/apply-video-transitions/clip-handles-settings.html)
  can prompt repeated frames in the reference editor. D131 refuses missing required samples.
  FC097 [multiple transitions](https://helpx.adobe.com/uk/premiere/desktop/edit-projects/intro-to-editing/apply-multi-transitions-across-audio-and-video-clips.html)
  includes linked sound. A two-picture blend proves only the picture half.
- FC100 [Syncaila help](https://syncaila.com/help) covers interchange, rate mismatch and alignment accuracy.
  Exercise drift at both ends and verify the returned timeline independently of the correlation score.

P means document proposal, B background, O same-installation placement data or upstream frames within
the entry's declared rights. T calls for temporal sampling. Handles mean on-canvas interaction.
Raster means qualify each effect, generator or transition separately. Audio means a prepared insert.
Repeat pixel cases at two placements, with a proxy switch, backward seek and full export. Reject any
result carrying the wrong occurrence, stage, clock, color, generation or input digest.

## Reading the checks

Use the rows below as proposed adapter tests. Each row names the main entry or handoff and the smallest
discriminating check. Read it with host §§2–7 for placement, operations, resource limits and persistence.
An entry label names the required integration even where a binding is missing. An unbound operation
must stay unavailable. Do not expose a raw command dispatcher to satisfy the test.

R and E mean scoped document read and edit. M adds an authorized media window, F a picked file or
saved location beyond supplied streams and sinks. Check these per entry. A package cannot pool them.
Use the narrowest selection, expand only after review, recheck on delivery and run a revoked case.
On edits preview privately, fail the last change, assert zero mutation, then commit once and test undo,
redo and reopening without the package. Keep native edits usable and missing live bindings recoverable.
For delivery compare the decoded artifact, cancel at the last write and require no partial publication.
Historical product names identify tasks. Only the specific manual sections above were rechecked this pass.
Treat all other product details as inventory requirements awaiting confirmation.

## Cases

| Inventory task | Entry and access | Required result and control |
|---|---|---|
| FC001 Excalibur · Run named editing commands and presets from a keyboard palette | command RE | Expand a preset into named edits on selected clips. Refuse an undeclared trim before applying the effect. |
| FC002 Watchtower · Mirror dropped media files into project bins | timer B FRE, separate Job FRE | Start explicitly each session. Reconcile a granted tree into one bin by file id and digest. Leave a partial write pending. Force overflow. Show incomplete status until an independently authorized rescan finishes. Reject timer delegation. |
| FC003 Grave Robber · Expand a nest or multicam clip into editable clips | command RE | Preview nest expansion with child track and source maps. Gap in flatten binding for holds or mixed rates. Retain the nest. |
| FC004 Quiver · Insert frequently used assets at the playhead by shortcut | command RE | Bind a chosen asset to a targeted playhead insert. Disarming the destination cancels the shortcut. |
| FC005 Chronicler · Log editing time by project or item | event B R | Attribute elapsed activity to an item only. Gap in monotonic focus and idle events. Never estimate from keystrokes. |
| FC006 Anchor (Knights) · Reposition a clip pivot while retaining visual placement | tool RE | Map the dragged pivot through the inverse placement and compensate position. Cancel both on a singular map. |
| FC007 Spell Book · Bind extension actions to keyboard shortcuts | keymap | Register only exposed actions. Reject conflicting chords and yield to a focused title field. |
| FC008 Arrow (Knights) · Copy a monitor frame and paste an image into the edit | host | Copy and paste stay native. A command may place the resulting asset with RE. No image clipboard access. |
| FC009 Portal (Knights) · Open bookmarked production folders | panel F | Page the saved directory after reauthorization. Shell reveal stays with the host. No arbitrary folder launch. |
| FC010 Compass (Knights) · Choose repeatable destinations for sequence and frame exports | command REF | Enqueue the reviewed range and destination. Revoking the still target cannot redirect it to the movie root. |
| FC011 Dagger (Knights) · Find and apply effects from the keyboard | panel command RE | Filter the static effect catalog by current stack. Recheck placement compatibility if focus moves to audio. |
| FC012 Transmute (Knights) · Adjust an effect's transform pivot with anchor mode | tool RE | Capture one placement and update its anchor in clip space. Restore on capture loss even after stack reorder. |
| FC013 Animation Composer for Premiere (Mister Horse) · Browse and insert animation, titles and sound assets | template command RE | Show a packaged thumbnail without dispatch. Insert local title, keys and sound at the chosen anchor together. Missing sound invalidates the fragment. |
| FC014 BeatEdit 2 for Premiere Pro · Place beat markers for music-led cuts | job command RME | Map beat samples to source or sequence marker ticks once. A changed rate invalidates the whole recommendation. |
| FC015 Captioneer · Turn timed words into styled editable template captions | command RE | Select language, word occurrences and template version. Create editable titles. Gap in conflict-aware refresh of overridden titles. |
| FC016 Drag Zoom Pro for Adobe Premiere Pro · Frame a zoom region with a direct viewer gesture | tool RE | Unproject a viewer rectangle and key Motion on the selected clip. Reject zero width and a changed monitor. |
| FC017 Motion Tracker for Premiere Pro · Attach text or graphic movement to a tracked mask | job command RME | Convert tracked mask points into target transform keys. Require scoped reads, editing rights and an invertible map for every occurrence. |
| FC018 Random Wiggler (Easify 4 Pro) · Add controlled random variation to motion | command RE | Seed per property and key identity. Reject one locked axis without changing the other axes. |
| FC019 Shifter 3 (Easify 4) · Offset items on the timeline in bulk | command RE | Stage offsets in original selection order. Require a native move solver and reject collision with an unselected clip. |
| FC020 Looper Pro (Easify 4 Pro) · Repeat or ping-pong animation on a keyframed property | command RE | Reflect time and exchange tangents for ping-pong keys. A single tick supplies no period. |
| FC021 Easify 4 Pro · Apply easing to selected keyframes | panel command RE | Pin key ids across pages and edit both ease sides. Reject a discrete property before changing the curve. |
| FC022 PlumePack · Archive an edit with trimmed media | job exporter RMF | Resolve referenced handles then copy or transcode to a relinked archive. Failed final decode preserves links. No arbitrary packet trim. |
| FC023 AutoPod Multi-Camera Editor · Cut a podcast between active speakers and wide shots | job command RME | Score authorized microphones and stage picture-only cuts. Keep the recorder mix continuous. An unmapped mic leaves an unresolved span. |
| FC024 AutoPod Social Clip Creator · Make portrait and square cuts from marked ranges | command REF | Create separate portrait and square sequences with independent queue requests. Gap in derived sequence creation. Empty marks enqueue nothing. |
| FC025 AutoPod Jump Cut Editor · Make a rapid edit from a mic silence threshold | job command RME | Pad measured quiet intervals, align inward and propose one extract. Recheck every sync lock before applying. |
| FC026 FireCut · Assemble an editable rough cut from raw dialogue and multiple tracks | job command RME | Join authorized speaker evidence, chapter markers and emphasis keys. Refuse stale takes or an unqualified speech graph. |
| FC027 AutoCut · Apply dialogue-driven camera switches and chapter markers | command RE | Use existing speaker spans to stage switches and chapter markers together. Reject an unknown angle. No cloud analysis. |
| FC028 Frame.io · Bring versioned reviewer notes to the edit at timecode | importer command FRE | Upsert local notes by review version and occurrence. Filtered reimport cannot remove hidden notes. No live service. |
| FC029 Epidemic Sound Adobe Plugin · Audition music and sound effects in the editor | panel importer FRE | Audition a local cue through a host preview. Stop on revocation before import. Service browsing unavailable. |
| FC030 Storyblocks Adobe Plugin · Bring licensed stock clips into a bin | importer FRE | Bind a picked stock asset by digest. Reject mismatched credit metadata and never infer download or license rights. |
| FC031 Sequence Clip Reporter · Generate a spreadsheet of clip, title and effect usage | exporter R | Page usage including repeated titles and effects at one revision. A stale last page discards the staged report. |
| FC032 prEdit · Turn logged transcript excerpts into a cut sequence | importer command FRE | Resolve each logged reel and source range into a new assembly. Require a destination creation binding. Reject ambiguous reels. |
| FC033 Transcriptize · Export speaker-tagged transcripts to a producer | exporter R | Preserve speaker and origin when exporting timed text. Missing timebase blocks delivery. No PCM needed. |
| FC034 Scene Edit Detection (Premiere) · Restore editable cuts and markers in a flattened export | job command RME | Score adjacent pictures and review linked razors plus markers. Locked audio invalidates the whole cut list. |
| FC035 Text-Based Editing (Premiere) · Build a rough edit by choosing spoken text | checker RP | Anchor words to occurrence and transcript version, then propose extract. Repeated text cannot repair a stale anchor. |
| FC036 Auto Reframe (Premiere) · Keep a subject framed after an aspect-ratio change | job command RME | Track the selected subject and stage editable reframing on a derived sequence. Gap in sequence cloning. Flag a lost subject. |
| FC037 Neat Video · Remove noise without discarding fine detail | job effect O | Measure a full-resolution patch, stamp the profile and filter five frames at radius two. Reject a textured patch or proxy substitution. |
| FC038 Beauty Box Video · Smooth skin while preserving other detail | effect | Compute a skin mask from supplied colors. At zero coverage preserve every channel of the original. |
| FC039 Flicker Free · Correct rolling-light or time-lapse flicker | effect T | Measure flicker within a shot. Changing the first frame across a cut must leave the preceding correction unchanged. |
| FC040 Flair (frischluft) · Apply optical glow and highlight treatments | effect | Declare optical reach and expanded bounds separately. Missing read halo fails the tile before presentation. |
| FC041 FreshCurves · Shape channel tone with editable curves | page effect O | Stage monotone knot edits against a tagged histogram. Reject unordered knots. Gap in private draft scope display. |
| FC042 Lenscare · Add defocus using depth or a uniform focal blur | effect M | Use an explicit depth clip with units and registration. No auxiliary depth plane. Require explicit selection of uniform mode. |
| FC043 Feathered Crop · Soften a crop on a video clip | effect | Convert crop edges on the source grid, feather once and compare proxy scale. Reject inverted edges. |
| FC044 Vignette (Creative Impatience) · Darken edges or output a shaped matte | effect | Render an elliptical matte as a named output or use it for vignette. Reject a zero radius before caching. |
| FC045 FxFactory Pro · Browse reusable filters, generators and transitions | preset raster | Resolve filter, generator and paired transition independently. A missing second input cannot select a one-input variant. |
| FC046 Photo Montage (FxFactory) · Assemble a timed slide show from still images | command FRE | Insert stills in chosen order with native durations and motion. Missing middle image leaves the timeline untouched. |
| FC047 Mercalli V2 Pro · Stabilize footage and correct rolling-shutter wobble | job effect O | Separate per-frame row estimates from whole-span crop. Trim recomputes the crop. Changed sensor direction invalidates both. |
| FC048 VitaScene V2 · Style highlights, focus and vintage film looks | preset effect | Keep look, focus and highlight parameters together. An absent lookup table cannot replace the active preset. |
| FC049 RE:Fill · Repair a hole within a user-marked region | effect | Bound the donor search outside the repair mask. Report no solution for a fully covered search area. |
| FC050 DE:Noise · Clean grain with motion-sensitive temporal filtering | effect T | Blend motion-compensated neighbors with occlusion confidence. Preserve current detail where a foreground crossing hides the donor. |
| FC051 RE:Match · Match colors between separate camera shots | effect M | Bind the exact reference frame and working profile. Relinking it invalidates the grade even if dimensions match. |
| FC052 FieldsKit · Recover progressive images from interlaced footage | effect T | Use woven rows, field times and explicit dominance. Refuse unknown order. No frame-rate doubling. |
| FC053 ReelSmart Motion Blur · Generate motion blur from estimated pixel motion | effect T | Estimate trajectories over the shutter window. Reject samples outside verified handles. No supplied motion-vector plane. |
| FC054 Twixtor · Interpolate source frames for smooth slow motion | effect T | Use the host's single mapped timestamp and irregular brackets. Reject a scene crossing. Leave audio and duration alone. |
| FC055 SmoothKit · Apply selective softening while preserving regions | effect M | Bind a registered control clip for variable smoothing. Require matching bounds before sampling. Own masks need no extra read. |
| FC056 Magic Bullet Looks · Build and compare a reusable grading look | page effect O | Preserve ordered grade nodes, transforms and split preview. A cyclic preset cannot replace the active chain. |
| FC057 Magic Bullet Mojo · Separate skin tones from a stylized background grade | effect | Separate skin hue from background grade on tagged data. An achromatic sample cannot set a hue range. |
| FC058 Knoll Light Factory · Animate an optical flare over footage | effect handles | Animate a finite point in layer coordinates. Check expanded bloom at the edge. Reject invalid keys before placement. |
| FC059 FilmConvert Nitrate · Grade camera footage with film stock and grain | effect | Pin the camera and stock profiles and seed grain per frame. Refuse unsupported transfer. Extra chosen assets need F. |
| FC060 CineMatch · Match footage captured on different camera bodies | color | Convert from trusted camera tag to selected target profile. A conflicting source tag must block the match. |
| FC061 Dehancer · Apply film emulation to a clip or adjustment layer | effect | Run film response and spatial halation in the declared working space. Reject display-only input where scene linear is required. |
| FC062 Lens Flare Dissolve (Continuum) · Hide a cut behind a flare that follows transition progress | transition | Place flare by chronological cut progress. At both endpoints it vanishes. An offline B cannot become transparent. |
| FC063 Sapphire · Construct reusable effect and transition stacks in Builder | page raster O | Wire both sides to stable child nodes and lanes. Reject feedback into an upstream node. Preview each ordered pair. |
| FC064 S_Glow · Bloom bright image regions with controllable spread | effect | Probe HDR and partial alpha over white. Fixed extent proves only the first fixture. Verify radius changes and growth separately. |
| FC065 S_LensFlare · Track an animated flare position over footage | effect handles | Map flare point through the exact clip occurrence. Replacement during drag cancels the key. Test off-edge energy. |
| FC066 S_TVDamage · Add analog display interference to a shot | effect | Derive scan displacement from the requested frame and seed. Seek back after a different frame and compare bytes. |
| FC067 S_FilmDamage · Add animated film wear and scratches | effect | Key scratches by global frame and pixel coordinates. Crossing tile boundaries must not restart a streak. |
| FC068 S_WarpChroma · Offset color channels for chromatic distortion | effect | Read shifted components under an explicit border rule. Refuse offsets outside the declared halo. |
| FC069 S_Dissolve · Blend consecutive shots during a cut | transition | Mix two placed premultiplied surfaces. For alpha 1 and 0.5 check midpoint alpha 0.75 and the separate endpoint. Reject malformed progress. |
| FC070 Continuum · Compose restoration, keying and motion graphics treatments | preset raster | Resolve keyer, restoration and generator inputs independently. Missing matte blocks only the affected chain. |
| FC071 Title Studio (Continuum) · Create animated resolution-independent titles | element RE | Preserve text runs and local transforms in an editable title. Test resize after reopen. No depth-tested extrusion. |
| FC072 Particle Illusion (Continuum) · Generate timed particles behind a title | generator | Advance particles once per completed step and replay from a verified checkpoint. Compare a cold backward seek. |
| FC073 Mocha Pro · Track planes, edit splines and replace a screen | job tool effect O M | Fit planar tracks, refine splines and bind an explicit replacement clip. Changing that clip invalidates the insert. |
| FC074 Remove Module (Mocha Pro) · Remove an object using clean frames or a clean plate | job effect O M | Select authorized plate and mask. Exceeding four distant anchors needs an offline result. No unauthorized neighboring frames. |
| FC075 Stabilize Module (Mocha Pro) · Stabilize or unwarp a tracked region | job effect O | Persist the plane solution with the original source stamp. Recompute bounds after a crop change before unwarping. |
| FC076 Universe (Maxon) · Use GPU transitions, titles and graphic treatments | preset raster | Pin both cut inputs, realized random choices and color samples. A monitor switch cannot change the chosen treatment. |
| FC077 NewBlue Titler Pro · Design multilayer lower thirds with reusable styles | element RE | Keep styled title layers independently editable. Refuse overflowing text or unsupported depth before replacing the previous layout. |
| FC078 Motype · Animate titles and apply text treatments | modifier | Animate native shaped units and preserve ligatures. Gap for direct glyph-outline reads. Reject a split inside a cluster. |
| FC079 EZTitles Plug-in for Adobe Premiere · Burn a timed subtitle file into a sequence | importer FE | Convert selected subtitle cues to the target clock and burn once. Reversed times refuse import without losing prior output. This test cannot establish P27 safe-area review. |
| FC080 BRAW Studio · Edit camera raw media with source-level settings | codec F | Separate picked raw decode, master options and proxy refresh. No qualified named decoder. Never inspect neighboring sidecars implicitly. |
| FC081 Influx · Open media in otherwise unsupported containers | codec F | Read stamped ranges, reorder packets and select stable streams. A truncated packet fails before emitting a valid frame. |
| FC082 AfterCodecs · Export alternate encoding formats from an edit | exporter | Negotiate alpha and joined timestamps before encoding. Reject unsupported alpha and drain delayed packets before sealing. |
| FC083 MediaReactor Lite · Access camera media and produce additional delivery formats | codec exporter F | Check input and output profiles separately. A rejected delivery must leave the original camera source intact. |
| FC084 ProEXR · Exchange floating-point OpenEXR footage and auxiliary channels | codec exporter F | Preserve chosen flat parts, channel names and timecode. Refuse deep samples. No implicit auxiliary effect inputs. |
| FC085 SurCode Dolby Digital 5.1 (historically bundled trial plugin) · Deliver surround audio as an encoded stream | exporter | Validate six distinct channel labels before mux. Require a qualified encoder. A duplicate label cannot become a silent remap. |
| FC086 ClipRemover (CrumplePop) · Restore speech peaks damaged by clipping | audio | Repair a clipped run with bounded pre-roll. Keep dry samples with a warning when the repair interval is exceeded. |
| FC087 Levelmatic (CrumplePop) · Keep dialogue volume steady through a cut | audio | Align lookahead and gain across cuts. Reconstruct the correct quiet opening after a seek from loud dialogue. |
| FC088 AudioDenoise (CrumplePop) · Suppress background noise while keeping speech | audio | Check local weights before prepare and preserve spoken transients. No inference service in process. Mismatched weights refuse activation. |
| FC089 PopRemover (CrumplePop) · Reduce close-mic plosive bursts | audio | Carry one burst envelope across blocks. Compare splitting exactly at the plosive peak with uninterrupted filtering. |
| FC090 EchoRemover (CrumplePop) · Reduce room reflections from dialogue | audio | Drain the declared reflection tail once. Reset between unrelated takes and check silence on the next opening. |
| FC091 RustleRemover (CrumplePop) · Reduce clothing noise on a lav recording | audio | Track rustle state by microphone channel and route generation. Reassignment invalidates the pending block. |
| FC092 WindRemover (CrumplePop) · Reduce gust noise in field recordings | audio | Rebuild overlap history from the matching predecessor. A backward seek cannot import wind from a later take. |
| FC093 TrafficRemover (CrumplePop) · Reduce passing vehicle noise under speech | audio | Check packaged weights against passing traffic and speech. Keep a valid result after the work target only for an open slot. Substitute aligned dry only on a miss or stop. Retire stale replies under D120. |
| FC094 Voice Enhance (CrumplePop) · Restore intelligibility in noisy dialogue in one insert | audio | Prepare the selected voice mode and its latency before switching. Refuse until the mixer compensates the new delay. |
| FC095 Clear (Antinode, formerly Supertone) · Mix voice, ambience and reverb independently | audio | Check three independent component gains against the prepared separation outputs. Reject a two-component model for this control set. |
| FC096 Clip handles (Premiere) · Adjust transition alignment and expose insufficient media | host transition | Report maximal verified handles for the selected alignment. Include required brackets. No edge repeats or silent shortening. |
| FC097 Multi Transitions (Premiere) · Apply or resize fades on several linked clips together | command RE | Stage all A/V fades together. Gap in exposed audio-edge operations. A locked last edge must preserve earlier durations. |
| FC098 Film Impact effects and transitions (Premiere 26) · Drag a branded effect or transition onto a chosen cut | preset transition | Resolve the drop by role and cut identity. Reject a gap between clips. A single-sided treatment requires explicit admission. |
| FC099 Timeline to Clip Marker Converter · Convert sequence markers into source clip markers | command RE | Project selected sequence markers through the chosen track map. Require a unique source occurrence. Keep gap markers untouched. |
| FC100 Syncaila · Synchronize separately recorded cameras and sound | job command RME | Compare take windows against an explicit guide, preview residuals and import accepted offsets. Two equal scores leave the take unplaced. |
