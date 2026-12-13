# P1 · Authority for consent and panel edits

Independent design review, 13 December 2026. Scope is X32, X33 and development
loading. References to chapters are under `docs/system` at plugins-home
`3c03f575652e`. C1 and W11 refer to the local work papers. API 4 is a proposal
(`ui.md:3–14`). The failure traces below concern existing primitives and proposed
checks. No running API 4 guest or consent flow was demonstrated.

| Claim | Verdict |
|---|---|
| X33 · A higher layer can obscure a Foreground dialog | **Confirmed for EffectCraft** at the egui level. Other pins share the modal, tooltip and hit-test code. Their final paint order remains unverified offline. |
| X33 · Tooltip always passes clicks through and a passive guest can place one over Allow | **Refuted** for unconditional pass-through. **Weaker than claimed** for guest reachability. The host chooses placement, eligibility and rendering. |
| X33 · One empty paint ledger across all windows makes approval safe | **Stronger alternative**. Protect the presented decision surface and route input exclusively to it. An empty submission log neither proves this nor is required everywhere. |
| X32 · Ordinary panel edits lack a base revision and therefore commit stale work | **Refuted** as a reading of the whole contract. The link from the displayed action to the transaction base needs to be explicit. |
| X32 · A single-use document and revision pair suffices | **Confirmed** for an ordinary successful undo then redo in all four engines, assuming distinct live identities and no overflow. **Refuted** as a general guarantee. DesignCraft can restore the exact pair after that cycle. Selection can also change without a document edit. |
| Development automatically authorizes all requested rights in API 4 | **Refuted** in the design. An explicit migration test is already planned. |

## X33 · Follow the pixels and the click separately

### Pin coverage

Each number after an app is the source line of the resolved egui package in
its root `Cargo.lock`. All report 0.37.0. I compared the commit trees using
`git --no-lazy-fetch` in `../main/egui`, read available blobs by object ID
there or in the local Cargo egui database and checked their Git hashes.

| egui commit | Consumer and lock line |
|---|---|
| `b9770908e0f3` | EffectCraft 3163 |
| `c4550042e06a` | FilmCraft 3457, WordCraft 2952, FigCraft 2687, PhotoCraft 3232, SoundCraft 2443, TextureCraft 2273 |
| `6efc317490d9` | DesignCraft 2966 |
| `861d60a65c50` | AniCraft 2648 |
| `07c20531f897` | LightCraft 3249 |
| `079906a4e03f` | MaterialCraft 2245 |
| `c81dc5608eb5` | VectorCraft 2986 |
| `399fc6e0ea65` | Launcher 2160 |
| `131f0f905fe8` | craft-libs 6039, for comparison only |

Under `crates/egui/src` all nine trees share `containers/modal.rs` (`23190ddf6ee`),
`containers/popup.rs` (`e88c7782fda`), `containers/tooltip.rs` (`72518f0927d`),
`hit_test.rs` (`9b43de4120e`), `interaction.rs` (`0409ca3729e`) and
`response.rs` (`ed6057727fc`). EffectCraft's `layers.rs` (`1753579b966`) was
recoverable from Cargo. All eight other trees reference missing `layers.rs`
`04ccf9c76cd` and `memory/mod.rs` `37af7b270ab`. Their `context.rs` variants
`ef11f74a370`, `4410a02c646` and `a95da32ba6b` were also missing. The change
to retained paint in `14c39fed` changed the layers blob. Neither its title nor
the local checkout proves equality of the code. Recheck the drain and input
filters from those exact objects before claiming parity.

**Shared code.** The default modal puts an interactable area in Foreground,
registers a modal layer and adds a click and drag backdrop
(`containers/modal.rs:40–46,84–108`). Popup kinds select Tooltip or Foreground
(`containers/popup.rs:145–149,701–706`). A tooltip can become interactable
based on prior interactive contents or inspection. The normal hover path
checks hover or pointer containment (`containers/tooltip.rs:156–179,388–406`).
Hit testing filters by order eligibility, uses widget rectangles and discards
covered candidates (`hit_test.rs:42–75,120–158`). Press chooses a candidate
at the press position. A qualifying release resolves that stored ID
(`interaction.rs:158–194`). This alone cannot attest the displayed release target.

**EffectCraft's egui pin.** `layers.rs:10–47,247–293` drains Foreground,
Tooltip, then Debug, including lists outside area order. Both higher orders
return true from `allow_interaction`, despite the Tooltip prose.
`context.rs:518–565,3341–3343` hit-tests previous-pass widgets separately
from draining this viewport's graphics. `memory/mod.rs:1119–1137,1493–1514`
permits layers equal to or above the modal and compares order before area rank.

- A paint-only shape or non-interactable area can relabel a real control while
  leaving the host button as the click target. A genuine pointer event can be misleading.
- A large enabled clickable widget on an interactable higher area can take the
  hit instead. Interception alone gives the widget no power to issue a host grant.
- An ordinary obscured hover target need not produce a tooltip at all. API 4
  exposes a region and text to a host renderer. A passive overlay receives no
  hits and chooses no egui order (`ui.md:37–49,903–917`). C1 §4.2 assumes a
  particular host mapping and continued hover. It identifies a bad renderer
  to test. Guest control of that path remains unproved.

### What the four apps actually use

Craft UI has its own ranks. These are the pinned `craft-libs` sources under
`crates/`. Column two names `ui-panels/src/dialog/modal.rs`. The remaining
columns are under `ui-contract/src/runtime/`.

| App, lock line, craft-libs commit | Dialog rank | `overlay.rs` class, family sort, modal registration, other viewport | `egui/areas.rs` mapping | `egui/input.rs` drop filter |
|---|---:|---|---|---|
| EC 1899 `842aedc3b7fd` | 204 | 57–74, 873–874, 999–1007, 1083–1103 | 239–241 | 574–599 |
| FC 2517 `51ae85bca957` | 238 | 58–75, 1074–1075, 1282–1292, 1394–1411 | 294–296 | 1000–1022 |
| WC 2233 `823197fcff9e` | 238 | 58–75, 1074–1075, 1282–1292, 1394–1411 | 294–296 | 976–998 |
| DC 1904 `586aec6c0f36` | 238 | 58–75, 1034–1035, 1210–1220, 1322–1339 | 294–296 | 975–997 |

For an ordinary layered dialog, modal and modal chrome map to Foreground.
Tooltip maps higher in the Craft rank scheme. Family class sorts before raise
order, so raising an independent plain popup alone does not establish C1's
same-order variant. The cross-window filter already blocks several press
classes. It permits releases and has a sampler exception. Its modal lookup
uses the latest completed state and strictly newer opening order for a
competing modal. This is useful routing, with no guarantee about pixels
already presented in another window.

### Deferred window counterexample and recommendation

At `b9770908e0f3`, `viewport.rs:19–23,656–681` describes independent
repaints and exposes always-on-top and mouse pass-through requests.
`context.rs:4956–4980` either embeds a window or retains a deferred callback.
Consider a native child B presenting a host-rendered plugin surface. A opens
review while B's next redraw is pending. Even if every new plugin submission
stops, B can retain its previous image or present already queued work. An
empty frame in A says nothing about B. If the compositor puts B over A and
honors pass-through, A can receive a genuine click through misleading pixels.
An ordinary opaque B taking input instead should block or cancel A's decision.
No egui order spans native windows. This trace assumes platform support and
host-selected window flags. It requires no guest access to native APIs.

The literal absence of all untrusted pixels from every presented surface
would rule out this particular visual substitution. It still permits a stale
or injected activation. C1's check (`C1-ui-journey.md:294–325`) measures
new shapes and samples hit layers. A click-through drawing need never appear
in that hit map (`memory/mod.rs:955–961,1538–1554` at the EC pin).

**Protect the whole decision from presentation until consumption.** Use one
host-owned review at a time. Fence other input, pending gestures, commands,
focus and accessible actions across existing and new windows before showing
it. Prefer a protected native modal with request-bound completion when the
platform can guarantee it. In a shared surface, compose an opaque host-only
decision region last, after all guest-derived content including cached draws,
popups and tooltips. Reserve its hit map and semantic root too. Prevent child
surfaces from covering or imitating the review. Hide or occlude overlapping
floats and wait for presentation acknowledgement or a platform guarantee.
Invalidate on new interfering windows, geometry changes or focus loss.
Inert content on a demonstrably disjoint surface can remain. Host-formatted,
bounded, attributed author text is explicitly allowed (`ui.md:1610–1612`).

Require fresh input tied to the presented generation, window, control and
reviewed facts. Preserve origin before queues merge. Consume the decision once
under the authority gate. Withhold approval when any condition is unprovable
(`ui.md:1614–1629`, `decisions.md:138`). A new viewport alone cannot do this.
See also `W11-runtimes.md` §U8. At the EC pin `context.rs:1862–1877` maps keyboard and
accessibility activation to the same flag and `response.rs:188–189` combines
it with primary clicks. Origin tagging cannot fix occlusion. Ordinary panel
automation also keeps its own origin and cannot borrow a human gesture
(`permissions.md:659–664,698–707`).

## X32 · What survives a delayed action

`document-api.md:532–536,566–572` already binds ordinary edits to scope and
base revision and rechecks at publication. `ui.md:77–82,171–181,190–195`
captures an edge and invalidates dependent actions. `adapter.md:742–743`
requires a checked draft and captured context. The open question is whether
the base is inherited from the displayed tree or freshly sampled when the
queued callback runs. Comparing only the latter twice can accept the wrong
edit. Undo returns earlier content, generally with a **new** revision.

App paths below are relative to `crates/engine/src`.

- **EffectCraft `c365cc90aa69`.** `history.rs:69–76` formats an Arc address.
  With unchanged resolution, `session/edit.rs:146–156,164–199` can swap the
  identical allocation back on redo. Both operations bump (`:117–126`).
  A fresh session starts at zero (`lib.rs:379`). Replacement rotates
  `project_closed`, clears history and advances the existing counter
  (`session/edit.rs:220–223,278–283,300–306`). A layer selection can change
  without a bump (`cmd/layer/select.rs:3–41`, `session/dispatch.rs:10–54`).
- **FilmCraft `05825bc05f5a`.** `lib.rs:584–593,767–775,1449–1472,1546–1549`
  shows stable `project_instance: Arc<()>`, initial revision 1 and two bumps.
  `commands.rs:5764–5768,5787–5791` replaces the identity and increments on
  install. Hold the Arc and use `Arc::ptr_eq`. Value equality on two different
  unit Arcs returns true. `timeline.select` writes selection directly
  (`commands.rs:3494–3531`).
- **WordCraft `286aa1442625`, read-only.** `session/history.rs:233–255,266–281`
  calls `touch` on both paths. `session/query.rs:91–104` advances a body epoch
  and wraps `rev`. The document ID normally stays fixed. Separate documents
  start at 1 with distinct IDs. Switching A → B → A can restore both fields
  exactly (`session/documents.rs:19–25,126–127,395–396,425–436`).
  `session/query.rs:296–309` changes selection without touching the revision.
  Failed or no-op commands can restore it (`session/run.rs:344–349,464–483`).
- **DesignCraft `3352c3c78dcb`.** Use `identity_epoch` because Revert can
  preserve `uid` (`lib.rs:117–120,165–170,185–201,288–290`). Both history
  commands allocate new revisions (`cmd/edit.rs:276–322`). Even
  `selection.set` bumps here (`:323–359`). The process-wide allocator
  does not make the current field monotonic.

**Exact revision counterexample.** In a plain DesignCraft session with one
undoable edit, capture `(identity_epoch, N)`. Call `begin_interaction` for a
dialog, then execute `edit.undo`, `edit.redo`, then `cancel_interaction`.
The dialog stores N with `tool = false` (`tooling.rs:374–379,394–409`).
The selection-tool settlement predicate requires `tool` (`:58–62`,
`lib.rs:842–859`). The history enable checks require only nonempty stacks
(`cmd/edit.rs:26–31`). Each command bumps. Cancel copies back the saved
document, selection and **N** (`tooling.rs:463–475`). The identity never
changed. This uses public engine calls, with no assertion that a particular
desktop dialog routes these shortcuts. Pure undo then redo alone did not
restore the numeric revision in any of the four traced paths. A separate
modal fence may already have retired the action, which is precisely why
pair equality alone is insufficient.

**Stronger alternative.** Let the host retain one pending action record
bound to the settled node, mount, window, original target and origin. Bind
the displayed document incarnation and an independent generation advanced
on every published edit, undo and redo, outside snapshots. Invalidate on
relevant selection, time, projection, authority and mount changes, including
switching away and back. Retire on exhaustion. Use the existing selection
epoch and scoped invalidations (`document-api.md:336,483–489`). Recheck before
dispatch and atomically consume at commit with diff and grant checks. Return
a stale result and rebuild without retargeting. A move-only SDK `Act` can
express this, but the host must reject replay even from a hand-written guest.
An implicit binding on the action's edit context also works. Keep ordinary
dependency-based adoption (`document-api.md:604–607`) separate from this
strict user-action policy.

## Development loading

The only `load_for_session` reference found in the top-level system chapters
is under API 3 defects (`permissions.md:757–765`). API 4 requires the same
enable, update, admission and consent rules in a separate profile
(`permissions.md:1239–1246`, `ui.md:1457–1465`, `engine.md:525–540`).
The dev channel and watcher can stage bytes. They cannot grant access
(`tooling.md:968–978,1020–1033`). The quick start explicitly enables an
entry requesting no permissions (`:48–53`). Synthetic decisions are confined
to isolated test fixtures (`:1294–1295`). Retain the existing migration
criterion for first load and widened access (`migration.md:864,945`).
Implementation and delivery remain unproved.

## Two headless regression specifications

1. **`review_requires_unobscured_presentation`.** At EC's egui pin settle a
   default modal and record the real Allow rectangle. Draw a uniquely colored
   opaque paint-only Tooltip rectangle over its center. Repeat with Debug.
   Use separate press and release passes with stable geometry. Check final
   clipped shapes in draw order and the actual button response. The raw-modal
   control fails the invariant that a covered button cannot approve. Replace
   the shape with a settled, enabled clickable Area covering the hit radius
   and check that this higher widget can receive the hit. Then disable viewport
   embedding and drive a deferred child with a fake presenter retaining its last
   overlapping pass-through surface. Withhold its hide acknowledgement while
   the parent produces an empty plugin ledger. Assert zero approvals, including
   after late presentation of old child output. C1's ledger-only condition
   admits this state. Acknowledge isolation, settle the semantic tree and send
   a new trusted test activation. Expect exactly one decision. An identical
   injected action must give zero. OS stacking still needs platform proof.
2. **`panel_action_expires_even_when_revision_returns`.** Start from DC's
   `tests.rs:37–49` two-frame fixture. Capture a pending edit of B. Run the
   dialog, undo, redo and cancel sequence above without a preview. Assert
   selection A then B, two fresh intermediate revisions, then the exact
   captured pair. Deliver the unused action. The pair-only control accepts
   its first use and fails the required stale refusal. Compare document,
   selection, history stacks and event count immediately before and after
   delivery. Require no changes. Repeat with normal undo and redo in each
   app, and with selection alone in EC, FC and WC. A fresh action must commit
   once and replay must have no effect. In EC additionally compare the original
   and redone history IDs with unchanged resolution.

Neither integration specification was run. Two offline std-only
scratch checks passed for the extracted EC `Order` declaration and methods
and for separate unit Arcs comparing equal by value while differing by
identity. No app build, window, network access or repository commit.
