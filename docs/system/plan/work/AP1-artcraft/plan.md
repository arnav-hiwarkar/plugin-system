# ArtCraft desktop and browser

13 December 2026 · AP1 research draft · [Case inventory](products.tsv) · [Pinned seams](seams.tsv) · [Decision and counts](summary.md)

**Keep X12 deferred.** A centered camera match, a primitive key edit and a drawing reference placement
have local value before save, upload or generation. The source shows editable native state and places
to bind a future adapter. A live proof is still owed for review and one-step undo before an account
action. Saved camera motion also loses its binding on reopen. The two editors remain one research
candidate alongside the existing 22-host roadmap.

## 1. Source snapshot and document model

| Surface | Checkout | Revision |
|---|---|---|
| Desktop Tauri webview | `artcraft` | `14fefebf386f00bb6bd91ceb43c7067b67a02434` |
| Browser frontend and HTTP server | `artcraft-services` | `b00b3dfa670a38dfbde4b0267b78836f68432612` |

In this plan `S/` means `frontend/libs/components/pagescene/src/lib/` and `P/` means
`frontend/libs/components/pagedraw/src/lib/`. References with AR numbers resolve against the
checkout and revision in [seams.tsv](seams.tsv). The evidence covers the desktop React/Tauri editor,
browser React editor and their HTTP transport. The separate `artcraft-native` app has no qualified
scene offer. The server and generation workers supply app services.

- **3D scene.** Desktop tabs mount Drawing, Edit Scene and Video Editor. Both scene wrappers mount
  `Stage3D`. The live `Editor` owns the Three scene, edit and output cameras, timeline and history.
  Zustand mirrors selection, camera configs and scene metadata. An object UUID names an occurrence.
  A media token names its source. Ordinary saved objects have `object_uuid` restored after load.
  One asset can have two independently editable occurrences. Nested identity and old formats need
  qualification before offering them. [source: AR-01–08, AR-20–21; desktop
  `S/proxy/storyteller_proxy_scene.ts:32–60,99–114,253–265`]
- **Camera.** The store seeds `main` and `cam2`. `Camera.ts:1–8` models ID, label, focal length,
  position, rotation and look target. The editor instantiates a viewport camera and a render camera
  from the first non-main config. The `::CAM::` outliner frustum is transient. Camera config ID,
  frustum UUID and selection have different lifetimes. Use focal length in mm, an explicit scene-unit
  basis and a checked rotation conversion. Conversion assumes a 24 mm sensor height. Scene metadata
  carries aspect ratio. Arbitrary film gates, shift, sensor sizes, distortion and multiple live render
  cameras need more native support. [source: AR-04, AR-07–11, AR-41–42; desktop
  `S/PageSceneStore.ts:147–164`, `S/engine/editor.ts:439–488`, `S/sceneMetadata.ts:9–17`]
- **3D animation.** The controller owns time in seconds, FPS, object transform tracks keyed by object
  UUID, and skeletal clip lanes. Saving filters tracks and lanes against live scene roots. Qualify
  clock, source and interpolation explicitly. The browser controller also clamps loaded duration
  and refits clip lanes. Test sampling and extent on each target. [source: AR-15–19, AR-38–39;
  browser `S/engine/editor/TimelineController.ts:155–175`]
- **Drawing and boards.** Drawing owns ordered native image, shape and line nodes. It reads a chosen
  image File locally. Drawing JSON can embed image data and reconstruct nodes. It also handles
  stored model and URL fields, so start with plain local image fixtures. The optional desktop
  Storyboard tab has separate board UUIDs, shot numbers, notes, dialogue and duration. Reordering
  recomputes shot numbers. Its inspected store provides in-memory edits. Board-level undo, durable
  persistence and browser parity remain unverified. [source: AR-29–33, AR-43–44; desktop
  `P/stores/SceneState.ts:1057–1179`, `MainApp.tsx:324–329`,
  `PageStoryboard/StoryboardStore.ts:4–13,27–48,63–84`]
- **Video project.** Desktop bootstraps a project with a local ID, one main scene and default local
  storage. Browser starts with a temporary ID, arms autosave and replaces that ID with a server token
  on first save. Borrow FilmCraft's track, clip, time and duration cases before considering a second
  timeline mapping. Verify that a local proposal can be accepted while browser cloud autosave is out
  of scope for that action. [source: AR-34–35; desktop `PageVideoEditor/index.tsx:17–48,57–87`;
  browser `video-editor/video-editor.tsx:29–37,70–89,166–179`,
  `video-editor/adapters/project-storage-adapter.ts:70–117`]

## 2. Future bindings and authority

No offer file is proposed at X12. A future adapter would attach at the mounted editor boundary
below the app shell and above the native scene and drawing actions. Desktop and browser can share
the document projection and tests. Runtime, grants and conformance remain target-specific.
Keep the account-side implementation of `PageSceneAdapter` inside trusted app code.

| Proposed entry | Initial binding and native materialization | Authority and boundary |
|---|---|---|
| `io.importer`, `doc.checker`, `cx.fix` | A chosen local calibration file or reference image. Propose a centered static camera or bounded image placement through a private preview. AR-07–11, AR-14, AR-29–32. | `files`, `media.read` for pixels and only the allowed `document.read` fields. `document.propose` covers the suggestion. Host acceptance settles the native change. |
| `command`, `preview@1`, `tx.scene()?.lens`, `tx.scene()?.transform` | Bind the active static camera or one primitive occurrence. Read via `doc.scene()?.camera`. A typed camera-pose write is missing from the scene contract. AR-04–14, AR-41–42. | `document.read` and operation-scoped `document.edit`. Validate finite values, basis, scale and handedness. Refuse a solve that needs an off-center principal point. |
| `ui.overlay`, `tool.pointer`, `ui.panel` | Host-painted camera guides or reference preview inside Stage3D. Map image pixels to the displayed aspect frame. AR-02–03, AR-07–09. | Bind gestures to the current view, input and revision. Release them on Escape, document switch, engine disposal or revoke. Preserve mounted canvas hosts and keep trust controls in the app shell. |
| `tx.keys_set` | Bind one ordinary Stage3D object track. Adapt it to the native timeline action with its source clock, snapping and easing. Reuse FilmCraft for clip trims and sequences. AR-15–19, AR-34–35, AR-38–39. | `document.read`, `document.propose` and scoped `document.edit`. Withhold saved camera animation until a durable camera binding passes both target routes. |
| `io.importer`, `image::place` | Decode chosen bytes into native drawing reference nodes. Preview placement and assign IDs as one edit. AR-29–32, AR-43–44. | `files`, `document.propose` and scoped `document.edit`. Refuse remote URLs, library enumeration and upload from this binding. |
| `job` | A later cancellable local solver can return a bounded candidate. AR-07–08, AR-14–16. | Admit explicit inputs. A facial workflow with identifiable inputs needs a separate `Derived::People` and data-retention proof. |

The [SDK](../../../sdk.md), [Scene family](../../../document-api.md#79-scene),
[transactions](../../../document-api.md#5-edit-once) and [permissions](../../../permissions.md)
describe the proposed contracts. `missing:` in the inventory names an operation this design
does not supply.

The trusted bridge would encode an immutable projection with document session, committed revision,
affected IDs, resolved capabilities and asset generations actually read. Host code would lower
typed replies to native actions. Recheck after async decode or analysis and immediately before
adoption. Reject a stale editor, value, privacy decision, owner, mode, lock or dependent asset.
A recreated engine session gets a fresh generation. A saved media token, dirty bit or selection
label supplies too little evidence. Simulate the full change privately and apply exactly the
verified change once. A failed, cancelled, stale or revoked proposal leaves native history intact.

Desktop would use the approved kit runtime through a typed Tauri bridge. Browser would qualify the
separate [worker route](../../../engine.md#123-browser) without Tauri commands or ambient credentials.
Restrict both bridges to projected data and operations. Refuse raw Zustand, Three objects, JavaScript
evaluation, arbitrary commands and the adapter's account, upload, fetch and generation hooks.
The browser's inspected `enqueueGeneration` callback prompts anonymous users to sign up and
returns failure even with a user. The desktop callback calls `GenerateImage`. Browser capture
has a separate host library upload. [source: AR-22, AR-37; desktop
`useTauriPageSceneAdapter.tsx:172–188`; browser `web-adapter.tsx:283–301,498–503`]

## 3. Save, reopen and undo

**Desktop.** `ControlsTopButtons` asks the editor to Save or Save a Copy. `SaveManager` collects
the version, scene objects, skybox, camera, timeline and prompt/aspect metadata, writes JSON and
captures a cover. `useTauriPageSceneAdapter.saveScene` wraps that JSON in `<title>.glb` with media
type `application/json`. The legacy `/v1/media_files/upload/new_scene` and
`.../saved_scene/{token}` endpoints store the bytes. Desktop create requests public visibility.
Cover upload and attachment follow and can fail after the JSON has landed. Desktop loads metadata,
downloads the CDN blob and parses it. [source: AR-18, AR-22–23, AR-26, AR-36, AR-40;
desktop `useTauriPageSceneAdapter.tsx:51–86,123–154,190–219`]

**Browser.** `saveSceneViaApi` wraps JSON in `<title>.scn.json`, calls `ProjectsApi` with
`scene_3d` and schedules the cover separately. Server update accepts legacy scene rows and
retains the token subject to the request's ownership check. Pinned server writers read, hash
and upload document bytes. Browser reader fetches media metadata and CDN text, retains an
original snapshot for Reset and returns `JSON.parse(text)`. A cached mount prefers its
current snapshot to fetching the token. The browser UI prompts an anonymous visitor to sign
up for Save, while the protocol also has visitor-identity cases. Verify login, owner rights,
legacy update and CDN bytes independently. [source: AR-03, AR-19, AR-24–28, AR-36;
browser `pagescene.tsx:308–346`, `web-adapter.tsx:63–111,136–170`,
`S/comps/ControlsTopButtons/ControlsTopButtons.tsx:58–73,170–175`]

**Undo.** 3D `HistoryManager` has capacity 64 and serializes undo and redo. Transform actions
capture before and after a gesture. Timeline actions snapshot live data and the older Cancel
baseline. Timeline Save updates that baseline independently of cloud scene Save. Drawing has
its own snapshots and async image rehydration. A future proposal must apply one complete
native action with reversible field and timeline effects. A camera batch needs coverage of
both the native config and live pose. Keep accepted edits in native data after disabling a
package. Observe preview, acceptance, tab cache, explicit Save, cover upload and generation
as separate phases. [source: AR-12–19, AR-29–32, AR-43–44; desktop
`S/engine/editor/TimelineController.ts:536–558`,
`S/contexts/EngineContext/EngineProvider.tsx:89–104`]

## 4. Camera transfer counterexample

Both pins share `PageSceneStore.ts` blob `17d0840deab7726e690eb190c1f3bed60334c876`
and `save_manager.ts` blob `0af7d7f8655bca944af0fd34c3d69cb9ac0c4353`.
Identical source defines a shared projection. Three independent losses matter.

1. **An unmodeled field drops on both ends.** Set a camera principal point of
   `[0.68, 0.42]` in normalized image coordinates. The desktop writer copies only ID, label,
   focal length, position, rotation and look target into each saved camera, so the field drops
   before upload. If a future desktop writer emits it, the pinned browser still drops it when
   rebuilding each `Camera`. The original cached JSON can contain the field while the editor has
   nowhere to store it. [source: AR-18–19; both `S/engine/save_manager.ts:157–171,297–322`;
   public [fSpy import notes](https://fspy.io/)]
2. **An existing camera key survives as bytes and loses its target.** In a desktop scene key
   `::CAM::` twice at different X positions. The save filter sees the live frustum UUID and keeps
   the track. The scene proxy skips the frustum itself because it has no media ID. Browser re-creates
   the frustum from the camera config as a new `THREE.Group` with a different UUID. The track
   holds the old UUID, so `writeTransform` resolves no object and returns. A later save drops the
   resulting orphan. Fresh desktop reopen has the same mechanism. An ordinary saved primitive
   track supplies a positive control because its target UUID is loaded from the stored object.
   [source: AR-10–11, AR-15–21, AR-38–39; desktop `S/engine/save_manager.ts:178–188`,
   `S/engine/scene.ts:479–510`; browser `S/engine/scene.ts:482–513`,
   `S/engine/editor/TimelineController.ts:575–599`,
   `S/engine/editor/actions/snapshots.ts:46–56`]
3. **A field can survive without affecting delivered framing.** Both explicit camera projections
   carry focal length. The per-frame focal-length branch updates the selected viewport camera and
   render synchronization there copies position and rotation. The editor instantiates the render
   camera before loading the scene. Check lens readback and rendered framing independently.
   [source: AR-07–11, AR-18–25, AR-41–42; desktop `S/engine/editor.ts:439–488,659–675`,
   `S/engine/editor/CameraController.ts:286–298,339–343`]

**Measured in isolation.** Ran pinned desktop `getSceneJson`, browser `loadScene` and camera
rehydration, and browser timeline evaluation and `writeTransform` under Node 26 using substitutes
for the scene, backend transport, event delivery and key sampling. JSON transfer kept a static cam2
lens of 28 mm and the live X of 2 scene units. Both camera projections dropped `principalPoint`.
A saved key at X=4 scene units with the old frustum UUID left the camera at X=2. Changing the fixture
track UUID to the live UUID moved it to X=4. This isolates the observed failures from any service
field filter. The deployed API, CDN, renderer and user gestures were outside this probe.

**Live proof owed.** Use a controlled fixture and authorized account. In desktop set a known lens
and two different frustum keys with asymmetric markers in the shot. Save, record the token and
emitted camera and track JSON, then open the token in a cold browser profile without a current or
original cache entry. Check raw CDN bytes, restored camera ID/config, aspect-frame projection and
sampled framing at both key times. Include one primitive track as the positive identity control.
Re-save in-browser and reopen on desktop to observe the reverse path and which camera tracks
survive. Check a warm browser cache separately. Record viewport pixels and local render output
independently. Use an extended JSON fixture for the off-center field as a reader-rejection control
until native support exists. Avoid guessing the target of old camera tracks by label.

## 5. First three local tests and FaceBuilder boundary

Use blank scenes, primitives and local fixtures. Start each editor in a ready state. During review,
acceptance and undo, count new upload, Save and generation requests and assert zero. Verify unchanged
history on dismiss, close, stale input and revoke. Exercise the account save in §4 separately.

| Case | Desktop action and observation | Browser action and observation | Null and failure check |
|---|---|---|---|
| AR001 centered static camera import | Open a blank Edit Scene with two asymmetric cube markers. In Camera view, review a local solve for `cam2` with X changing by 2 scene units and lens from 10 mm to 28 mm. Accept once. Read the native config and live frustum, compare marker positions in the aspect frame and undo to the original pose and lens. | Use a fresh `/edit-3d` scene, select the same camera ID and record marker positions before review, after Accept and after Undo. Cold Save/reopen is the separate test in §4. | **Null:** cam2 X, the 10 mm lens and both marker positions stay unchanged. Move the target while review is open and require stale rejection. Also test refusal of an off-center solve with the same basis. |
| AR043 object key easing | Set a cube track to X=0 at 0 s and X=4 at 2 s with linear interpolation. Review changing outgoing easing on the first key to an ease-in curve that puts X below 2 at 1 s. Accept, scrub and undo once. | Add the same two native keys to a cube. Scrub to 1 s on the Stage3D ruler, read its transform and observe its movement. Check both endpoints and an independent second cube. | **Null:** the midpoint remains X=2 scene units. Delete and recreate the target under the same name during review and require stale rejection. |
| AR013 / AR022 drawing reference placement | In Drawing choose a red still and a blue still in reverse order. Review red left and blue right beside a native line. Inspect two editable node positions after Accept and undo once to the line alone. Use the local drawing-file route where exposed. | In a blank browser Drawing canvas choose the same files. Inspect node positions and unchanged line pixels, try one undo and check local drawing JSON restore. Delay one decode and switch documents. | **Null:** zero new image nodes and neither color patch appears. A late decode must leave the replacement document untouched. |

**AR004 FaceBuilder boundary.** Its public workflow fits a textured head from several photos.
Use a synthetic fixture for a smaller comparison. In both Stage3D editors bind a supplied head
mesh and one reference with three correspondences. Review one rigid move and rotation via
the native transform, compare projected landmarks and undo. Null leaves the nose mark at
its original pixel and the eye-line slope unchanged. Two heads that share an asset test
occurrence identity. A changed landmark or replaced head must invalidate the proposal.
Refuse fitting new vertices, generating texture, reconstructing a rig or creating a remote
identity in this draft. The inventory grades the full FaceBuilder workflow refused.
[FaceBuilder listing](https://keentools.io/products/facebuilder-for-blender)

## 6. Admission decision and remaining checks

The inventory records 49 public comparisons accessed on 13 December 2026. Each was inspected as
an excerpt. `reference` covers standalone apps, web services and named built-in features.
`local` covers bounded workflows worth testing, including a few FilmCraft reuse cases. Those
cases still need an in-editor proof. `account-bound` covers workflows whose requested value
requires live service state. `refused` covers unsupported native representations, operations
or bindings, including operations another app could perform locally.

Future admission needs a local native edit under each target's runtime, undo independent of
remote Save, a cold round-trip for every offered persistent field, and stale or revoked proposals
that produce no mutations. Evidence that all three first cases inherently need an account operation
for their first useful result would support exclusion. The source and isolated check support
continuing research under X12.
