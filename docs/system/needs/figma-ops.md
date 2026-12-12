# Figma and FigJam operations against FigCraft

12 December 2026 · Pass 09 · API 4 design at `plugins-home` `2cb56b0`, through D133

This is the dated baseline. The [independent recount](checks/design-contract.md) records four
objections and the subsequent changes through D139 by ID. Use its last column set for current coverage.

**Prototype interactions have the most missing operations in this sample.** The pinned editor has native
commands for destinations, triggers and actions. The proposed plugin offer exposes none of
the 35 complete flow tasks below. The most consequential collaboration gap is smaller. Two correct votes
can leave the wrong total on screen for a viewer who has no package.

These are 311 user outcomes drawn from 92 public Figma Help Center articles. Each source key links to
the manual for that row. The source establishes the user task. The grade, proposed route and tests are
our analysis. Availability varies by product, plan, role and device. Assume eligibility for the task.
The study makes no claim about a vendor plugin API, implementation, popularity or feature parity.
No Craft host has passed these tests.

## How to read the grades

Ask whether an author can deliver the stated outcome in FigCraft using [the current design](../README.md).
Use the [latest applicable decision](../decisions.md), [spine §§6–9](../00-spine.md#6-the-document-api),
[SDK §7](../sdk.md#7-document-access), [document API](../document-api.md) and
[FigCraft offer](../apps/figcraft.md#2-the-offer). Unqualified section numbers refer to FigCraft.

- **Y** means a proposed route covers this precise case. This includes host obligations tied to an author's
  entry, such as showing its saved fallback. Only the host may perform those steps. A typed command in
  FigCraft §3 counts within its stated scope through the SDK generator, subject to its required offer.
- **P** means a usable part exists. The last column identifies what would be lost or remains unspecified.
- **G** means a necessary operation is missing. An app feature, a general field setter or a similar UI
  elsewhere cannot establish a route. A gap can warrant keeping an action native.
- **X** means the task crosses an explicit boundary. Examples include host-only history, administration,
  collaboration controls and library publishing, private simultaneous reveal and guest networking.
  These exclusions should survive a recount unless a controlling decision changes.

Count each task once. A second shortcut, file format or button for the same outcome gets no extra row.
Reading, modifying and recovering the same object are distinct when their effects or authorities differ.
IDs are local to this census. Keep them separate from [FG001–100](../../redesign/apps/figcraft.tsv),
[product rows T19–35](../apps/figcraft.md#82-the-checked-rows) and the [other studies](README.md).
The unit here is an operation, so several gaps can affect one product and many operations may share one fix.

| Area | IDs | Y | P | G | X | Total |
|---|---|---:|---:|---:|---:|---:|
| Ownership, offline editing and collaboration | O01–O62 | 3 | 9 | 17 | 33 | 62 |
| Widgets and shared board objects | W01–W48 | 10 | 19 | 7 | 12 | 48 |
| Canvas, layout, paths and type | A01–A68 | 31 | 32 | 5 | 0 | 68 |
| Shared components, styles, variables and libraries | S01–S70 | 18 | 24 | 20 | 8 | 70 |
| Prototype authoring and playback | F01–F35 | 0 | 13 | 22 | 0 | 35 |
| Inspection, handoff and static export | H01–H28 | 10 | 13 | 4 | 1 | 28 |
| All operations | All | 72 | 110 | 75 | 54 | 311 |

## Shared assumptions

Use one admitted document, one captured selection or authorized page, a current offer, bounded inputs
and no conflicting lock unless a row tests that assumption. Resolve the original target and its generation
again at commit. Refuse a vanished or inaccessible reference. An alias, comment, flow edge or library
reference cannot widen the projection. A receipt for a local change cannot attest that another peer saw it.

| Work | Normal entry and authority | Unit, identity and observable effect |
|---|---|---|
| Read or inspect | Panel or command with scoped `document.read` | Page plain projections in one snapshot. Reacquire handles by authorized identity before editing. Never retain a page lease in saved data. |
| Edit or fix | Command or tool with `document.edit` and read where needed. Checker uses `document.propose` for review | One staged group per user operation. Recheck owner, source revision and indirect targets. A refused group leaves no partial edit or history item. |
| Place or interact | Named element slot, active editor role, compatible pin and binding | One materialized placement per insert, one settled event per action. Own record access differs from reading other layers. Keep both shape and accessible summary on reopen. |
| Share | Host replication of validated changes | Key by document, branch, placement and author where applicable. No plugin on remote apply. Keep intent identity distinct from account identity. |
| Render and hand off | A scoped command or exporter, `media.read` for others’ pixels, picker or staged sink for files, separate clipboard operation | Per target, revision, region, profile and scale. Validate all dependencies, then publish or return an explicit loss. No shell, URL fetch or inherited file authority. |

Use [limits](../limits.md) for actual ceilings. A projection page is bounded by both 4,096 rows and 1 MiB.
A handle page admits 512. A list edit counts as one draft step but its payload still counts against
the byte budget. Challenge a command with 1,001 small renames in one list and again with an encoded draft
over 8 MiB. Refuse the oversized command before commit. Splitting it into visible undo steps changes the task.

## Ownership, offline editing and collaboration

O01–12 distinguish a resident page, an unacknowledged edit and an independent import. The [offline guide][Oa]
limits disconnected work to available state. A local snapshot omits unloaded pages, history and comments.
[Reimport][Ob] establishes a new file. O13–27 concern custody and access. O28–43 concern discussion and
presence. O44–62 concern historical roots and branches.

Check [FigCraft §§3–6](../apps/figcraft.md#3-document-api), [command exposure](../document-api.md#8-app-commands),
[shared documents](../document-api.md#13-shared-documents-and-web-builds) and
[recovery](../persistence.md#13-autosave-recovery-collaboration-and-web). Text review handles in
[§7.5](../document-api.md#75-text) are scoped to stories. A thread anchored on the canvas needs its own target.

| ID | What the user does | Guide | Grade | Proposed route or missing step |
|---|---|---|---|---|
| O01 | Keep working on the current page after losing connectivity | [Oa] | Y | A local command can still stage a reorder on resident layers under continuing authority. Sync is separate. |
| O02 | Insert an instance from the current file while disconnected | [Oa] | Y | Resolve the local definition under the grant and use `instance.place`, with no library lookup. |
| O03 | Continue using an already open, self-contained plugin offline | [Oa] | Y | An admitted local command or panel needs only its installed resources and current grants (§§2–5). |
| O04 | Tell whether an edit is still waiting to sync | [Oa] | G | A local edit receipt has no replication progress field. |
| O05 | Save a disconnected snapshot of the loaded pages without discussion or history | [Oa] | P | A scoped exporter can emit scene data. No loaded-page manifest or guarantee of a reimportable design copy (§4). |
| O06 | Recover work kept locally across an offline shutdown and sync it after reopening | [Oa] | P | Persistence §13 restores committed data. A durable queue of unacknowledged edits tied to the original share is unspecified. |
| O07 | Reconcile two collaborators’ disconnected edits to the same file | [Oa] | P | §6 orders native changes and merges distinct widget authors. Reconnect admission and conflicting opaque writes need a single rule. |
| O08 | Reconcile pending changes from two tabs of the same file | [Oa] | P | §6 deduplicates widget intents. Nothing specifies how two offline streams from the same author retain distinct edits. |
| O09 | Locate files flagged as having unsynced changes on this device | [Oa] | G | Document queries cannot enumerate a profile’s pending file queue. |
| O10 | Discard pending offline changes when leaving the desktop app | [Oa] | X | Discarding the host’s recovery data is a management operation. Cancelling a draft affects only uncommitted edits. |
| O11 | Inspect conflicting offline edits against the checkpoints on either side of sync | [Oa] | X | History stays in the host. A watched change supplies neither checkpoint. |
| O12 | Import a local backup independently and reconnect its instances to the copied definitions | [Ob] | P | An importer can build components and instances. §3 lacks a complete file remap rule for this detached copy. |
| O13 | Hand a file to an existing collaborator without relocating it | [Oc] | X | Native sharing controls assign ownership. A placement owner is a node, never a file account (§§3, 6). |
| O14 | Transfer a folder while leaving each file’s owner intact | [Oc] | X | Folder governance stays outside document edits. A page tree confers no sharing authority. |
| O15 | Move a draft to a team folder so its members can access it | [Od] | X | Host sharing policy controls membership after a move. A brokered output creates no shared folder role. |
| O16 | Invite an individual to just one file | [Oe] | X | Direct access grants belong to native collaboration controls (§3). |
| O17 | Give a group access that follows changes to its membership | [Oe] | X | A host-managed group role has no guest grant equivalent. |
| O18 | Limit general file access to invitees while retaining inherited roles | [Oe] | X | The host controls audience policy separately from the document grant. |
| O19 | Stop a nested folder inheriting its parent’s individual roles | [Oe] | X | Only the host can change the role inheritance boundary. |
| O20 | Let a folder viewer edit one file without elevating their folder role | [Oe] | X | A scoped document edit cannot increase another person’s rights. |
| O21 | Distinguish direct file invitees from people with inherited access | [Oe] | G | The projection lacks invitations and their provenance. Widget author keys cannot identify accounts. |
| O22 | Get a share link that opens the design on a particular top-level frame | [Of] | G | A saved document reference does not resolve to a shareable URL. No typed deep-link request. |
| O23 | Give a client access to the prototype alone on an eligible plan | [Of] | X | Published HTML is a separate artifact. Access to a live prototype is a host decision. |
| O24 | Exclude a file from organization search where policy permits | [Of] | X | Organization discovery belongs to the host’s sharing policy. |
| O25 | Prevent viewers from copying or exporting the design | [Og] | X | File-wide restrictions apply outside the package. Its own output grant cannot set viewer policy. |
| O26 | Restore a trashed file to its original folder with its prior access | [Oh] | X | Only host management can restore the shared identity and earlier permissions. |
| O27 | Salvage a draft copy from trash when the original folder has gone | [Oh] | X | Recovery from trash is host management. Importing supplied bytes cannot retrieve the deleted item. |
| O28 | Pin feedback to a region inside a frame so it follows the frame | [Oi] | P | An anchored object can follow geometry (§4). Text comments in document API §7.5 lack canvas regions and shared pin identity. |
| O29 | Mention an eligible reviewer and notify them about the design | [Oi] | G | No host mention request or audience lookup. A string alone carries no recipient. |
| O30 | Attach an image showing the problem to a discussion | [Oi] | G | Image placement does not create a thread attachment. |
| O31 | Correct the body of a comment you posted | [Oj] | G | No canvas comment author check or body revision operation. |
| O32 | Reposition an existing comment pin without rewriting the discussion | [Oj] | G | The transform family addresses layers. No movable thread anchor is projected. |
| O33 | Move a layer to another page with its associated comments | [Oj] | P | Reparenting targets layers. §3 gives no rule to carry attached threads while leaving canvas pins behind. |
| O34 | Move artwork between files but leave its detached discussion at the source | [Oj] | P | Scoped output can carry the artwork. No source thread detachment contract accompanies a cut. |
| O35 | Jump from a search result to a discussion on another page | [Ok] | G | No searchable file discussion index with page and canvas coordinates. |
| O36 | Collect threads that involve you through replies or mentions | [Ok] | G | No viewer-relative participation filter. Document-local widget authors cover a different audience. |
| O37 | Reply within an existing canvas thread | [Ok] | G | A text anchor can start a text comment. No parent thread key accepts a reply here. |
| O38 | Mark a discussion resolved while retaining its replies | [Ok] | G | `resolve_comment` requires a projected text comment. FigCraft supplies no canvas thread handle. |
| O39 | Reopen a discussion closed by mistake | [Ok] | G | No transition from resolved to active on a shared thread. |
| O40 | Delete your top-level comment together with its replies | [Ok] | G | No authorized thread removal distinct from erasing a layer. |
| O41 | Lead collaborators through the file using your live viewport | [Ol] | X | The host retains shared viewport controls. A local overlay cannot invite followers. |
| O42 | Observe a participant navigating a prototype during a test | [Ol] | X | `show@1` delivers local events. Following a remote session is native collaboration. |
| O43 | Show a short-lived message beside your moving cursor to peers | [Om] | G | A local overlay has no transient peer channel. A saved widget would retain the message. |
| O44 | Find an earlier autosave by time and inspect its pages | [On] | X | Host history owns past snapshots. Page queries use the admitted revision. |
| O45 | Save a named design milestone and describe the change | [On] | X | Only the host writes version history. A grouped edit adds an undo step. |
| O46 | Label a previously unnamed checkpoint | [On] | X | Past checkpoint metadata is outside command exposure. |
| O47 | Duplicate a selected version as a new file without prior discussion or history | [On] | X | Selecting a historic root is a Core history action. Layer duplication uses the live projection. |
| O48 | Restore an earlier design while retaining later discussion and the displaced revision | [On] | X | Version restore is explicitly native (§3). Undo cannot supply this retention policy. |
| O49 | Send an editor a link pinned to an earlier design iteration | [On] | X | The host owns historic revision access. A live node link cannot pin a shared checkpoint. |
| O50 | Remove a milestone’s description and title without erasing its snapshot | [On] | X | Host history owns both the metadata and the retained checkpoint. |
| O51 | Create an isolated branch from the current design | [Oo] | X | Branch controls stay native (§5). A private draft never creates a shared line of work. |
| O52 | Apply incoming changes from the main file to the working branch | [Op] | X | Only native branch controls can update the base. A list edit does not reconcile two roots. |
| O53 | Choose the winning side for each conflicting object before updating | [Op] | X | Conflict resolution belongs to native branch review. §6 placement ordering cannot select whole object versions. |
| O54 | Request a review with context from selected reviewers | [Oq] | X | Reviewer selection and formal requests stay in host collaboration. |
| O55 | Check whether the branch was approved or returned with suggestions | [Oq] | G | No read projection for review status. Findings describe the scene alone. |
| O56 | Locate changed layer properties grouped by page across a branch and its base | [Or] | G | A single authorized snapshot lacks the paired branch revisions and their diff. |
| O57 | Compare the proposed and original artwork with an adjustable overlay | [Os] | P | UI §4 can vary opacity over two supplied images. `cx.pixels` cannot render arbitrary branch revisions. |
| O58 | Approve the whole branch without merging it | [Or] | X | Review authority stays native. Approval of a plugin draft has a different target. |
| O59 | Return the branch to its author with changes requested | [Or] | X | A checker can report issues locally. It cannot change the shared review decision. |
| O60 | Merge the complete branch into the main design and archive it | [Os] | X | §6 requires native merge to include owner and placement records. No guest merge command (§3). |
| O61 | Archive an abandoned branch without integrating its edits | [Ot] | X | The host controls branch lifecycle. Discarding a draft leaves branches untouched. |
| O62 | Restore an archived, unmerged branch for more editing | [Ot] | X | Native branch controls reopen the branch. Existing handles expire on a switch. |

## Widgets and shared board objects

W01–15 cover placed widgets and their lifecycle. W16–32 concern native group activities that test a possible
widget replacement. [Board voting][Wc] hides choices until the end. This is **not** evidence that a specific
third-party poll offers secrecy. W33–44 cover objects shared on the board. W45–48 test account integration.

Check [the widget contract](../kinds.md#elementwidget1), [SDK §5.16](../sdk.md#516-elements),
[FigCraft §4](../apps/figcraft.md#widgets-and-shows-d87-x-033-x-034), [pins](../persistence.md#7-pins-updates-and-replay)
and [transfer](../persistence.md#11-copy-drag-and-transfer). A widget can update its own record through
`act`. An editor still needs live edit rights. An unrelated document edit needs a separate admitted operation.
D24 rules out executing a guest on open. D87 allows public per-author data. D112 excludes private reveal.

| ID | What the user does | Guide | Grade | Proposed route or missing step |
|---|---|---|---|---|
| W01 | Put an interactive widget in the open file | [Wa] | Y | Register an `element.widget` and use the editor’s insertion slot for a new validated placement. |
| W02 | See a placed widget as a viewer | [Wa] | Y | Commit a measured fallback with the placement. Opening reads that picture without a call. |
| W03 | Operate another editor’s widget with file edit access | [Wa] | P | Act on one’s own record only. The peer also needs an enabled, compatible entry and admission. |
| W04 | Move a widget to another part of the canvas | [Wa] | Y | Translate the unlocked, granted owner frame. Preserve placement and part identities. |
| W05 | Use a widget to change a different layer in the file | [Wa] | P | A separate command can edit a scoped target. Widget act has no arbitrary transaction. |
| W06 | Remove every widget in a file together | [Wa] | P | Query granted placements and delete owner nodes. No all-file widget selection across inactive pages is promised. |
| W07 | Keep placed widgets on their current release when a new one appears | [Wa] | Y | Save the exact pin. Changing the default for future inserts leaves old records untouched. |
| W08 | Upgrade a placed widget carrying its existing data forward | [Wa] | Y | Declare a compatible migration. Host previews the draft and commits only the approved replacement. |
| W09 | Undo a damaging widget upgrade | [Wa] | Y | Restore exact previous placement bytes from history without running the migration backwards. |
| W10 | Consult the publisher’s release notes before upgrading | [Wa] | X | Public catalogue history is outside local package management. A digest is insufficient. |
| W11 | Save a widget across connected accounts | [Wa] | X | Profile storage cannot update an account library under D67. |
| W12 | Request organization approval for a widget with a justification | [Wb] | X | Administrative review and notification stay outside the guest. Local consent cannot grant team policy. |
| W13 | Take a roll-call portrait on the board | [Wf] | X | Direct device capture is closed. Picking an existing image changes the task. |
| W14 | Duplicate plain meeting sections for reuse in the same file | [Wf] | Y | Copy the granted roots together and remap internal references. A section with live ballots raises the separate ownership problem below. |
| W15 | Publish the board as a team template | [Wf] | X | A portable copy has no team publication rights. |
| W16 | Create a voting prompt with a per-person allowance | [Wc] | P | Widget parameters and a per-author record can express an allowance. No host-enforced ballot schema. |
| W17 | Run several prompts in sequence on one board | [Wc] | P | Store separate placements. No shared exclusive active round across placements. |
| W18 | Join an ongoing round after initially declining | [Wc] | G | No invitation or late admission operation for a board voting session. |
| W19 | Stamp a vote directly on a board object | [Wc] | P | Pointer targeting and widget parts exist separately. Missing checked link from the stamped object to the ballot. |
| W20 | Check my own choices while other participants’ choices stay hidden | [Wc] | X | D112 exposes applied records to peer hosts. Hiding marks would give only visual privacy. |
| W21 | Admit visiting editors to a vote through an open session | [Wc] | X | Only the host can extend temporary editing rights to guests. A widget cannot grant participation rights. |
| W22 | Finish voting individually without closing the round | [Wc] | P | Can mark my record finished. No shared round identity or trusted quota check. |
| W23 | End the vote for everyone and reveal results together | [Wc] | X | D112 excludes a private reveal barrier. A local button cannot impose one. |
| W24 | Inspect the final tally across participants | [Wc] | P | Render can count merged records. A saved picture can still show only one concurrent edit. |
| W25 | Review how a particular participant voted | [Wc] | P | Records carry document-local author keys. No mapping to account identities. |
| W26 | Revisit a prior round’s saved results | [Wc] | P | A placement retains data and fallback. No versioned round history or guaranteed fresh total. |
| W27 | Delete one saved round from the results history | [Wc] | G | No round target. Deleting an entire multi-round placement would lose unrelated results. |
| W28 | Start a countdown for the group | [Wd] | P | FigCraft specifies a host-approved deadline but no public shared deadline setter. |
| W29 | Extend the remaining time during a meeting | [Wd] | G | No ordered increment against a particular live or paused countdown. |
| W30 | Pause and resume the clock for all participants | [Wd] | G | A local timer cannot freeze a shared remaining duration or coordinate resume. |
| W31 | Stop the group timer and reset it for reuse | [Wd] | G | Local cancellation cannot invalidate another editor’s pending expiry. |
| W32 | Receive an expiry signal with the timer panel closed | [Wd] | P | A session timer can fire locally. No host broadcast and announcement for every participant. |
| W33 | Connect two shapes so the line follows moves | [We] | Y | Bind two node references on an anchored object. Resolve both after layout, including peer moves. |
| W34 | Reattach one endpoint to a different shape | [We] | P | Resolve and draw links. No demonstrated endpoint edit that picks and validates a replacement reference. |
| W35 | Pin a connector to a point inside a shape away from its edges | [We] | P | Bounds are available. No specified attachment coordinates that survive resize and rotation. |
| W36 | Leave one end loose for later attachment | [We] | Y | Use one resolved reference and one free point parameter with a grip. |
| W37 | Route a bend around a blocking object by dragging the path | [We] | Y | Bind a bend grip to a point and draw the path through it. No automatic obstacle search needed. |
| W38 | Paste diagram notation and keep the result editable | [We] | P | Read plain text on a gesture and generate nodes. Grammar coverage and editable connector adoption remain open. |
| W39 | Import a chosen CSV as an editable board table | [Wh] | P | Connector supplies rows. The table offer is read-only and grid generation lacks a complete insertion contract. |
| W40 | Convert table cells to individual sticky notes | [Wh] | P | Read keyed rows and create text. No native sticky-note type or authorship field in the offer. |
| W41 | Merge adjacent board cells | [Wi] | G | No editable cell span or conflict rule in the FigCraft table projection. |
| W42 | Reorder a table’s rows without detaching their contents | [Wi] | G | Moving layer children cannot reorder the underlying keyed table. |
| W43 | Export selected notes as CSV | [Wj] | P | Stage CSV from accessible text. No projection of the native sticky set. |
| W44 | Paste design content into a whiteboard in another file | [Wh] | P | Host transfer can carry a rendition. No mapping to editable board objects is guaranteed. Guest clipboard access is text only. |
| W45 | Bring a remote project onto the board from its URL | [Wg] | X | D67 forbids authenticated lookup by a guest. |
| W46 | Turn selected notes into tasks in that project | [Wg] | X | A staged task file cannot create remote records. |
| W47 | Reassign a task on the board and sync the change back | [Wg] | X | No guest account access or remote write. |
| W48 | Manually refresh a task card from the service | [Wg] | X | D67 blocks the pull. D88 also gives copied links no refresh authority. |

## Canvas, layout, paths and type

A01–18 cover structure and selection, A19–34 responsive layout, A35–48 vector geometry and A49–68 text,
appearance and media. Use [transactions](../sdk.md#73-transactions), [families](../sdk.md#77-family-calls),
[vector](../document-api.md#74-vector), [text](../document-api.md#75-text) and
[FigCraft’s projection](../apps/figcraft.md#families-offered). Geometry examples assume invertible transforms,
simple paths where stated and supported colour and font inputs. A one-time arrangement cannot pass a reflow test.

| ID | What the user does | Guide | Grade | Proposed route or missing step |
|---|---|---|---|---|
| A01 | Draw a blank screen at a chosen size | [Aa] | Y | Use `node.create` for a frame with the tool’s page rectangle. |
| A02 | Duplicate a standalone screen with its contents | [Aa] | Y | `tx.duplicate` places a sibling and remaps copied identities. |
| A03 | Nest an existing frame inside a larger one | [Aa] | Y | Use `node.reparent` and map coordinates into the new parent. |
| A04 | Hide child artwork beyond the frame edge | [Aa] | P | Frame clips are projected. The offer omits a clipping switch. |
| A05 | Resize an unconstrained frame once to enclose its children | [Aa] | P | Child bounds give the rectangle. Frame resizing independent of child scaling lacks a defined edit. |
| A06 | Dissolve an unstyled frame while retaining its layers | [Aa] | Y | Move children in order with mapped transforms, then delete the empty frame in one draft. |
| A07 | Wrap selected screens in a new canvas section | [Ae] | P | Project bounds and move children. The reviewed creation command names shapes and frames only. Section creation needs an admitted type. |
| A08 | Delete a section together with everything in it | [Ae] | Y | Use `tx.delete` on the authorized subtree after validating descendant locks and references. |
| A09 | Pick a nested layer directly through its ancestors | [Af] | Y | A pointer hit resolves the child. Return its checked ID for UI selection. |
| A10 | Select objects within a drawn rectangle | [Af] | Y | `select.area` supplies candidates, then selection changes on the UI lane. |
| A11 | Select layers sharing the same solid fill | [Af] | Y | Project authorized paints, compare tagged values and return matching IDs. |
| A12 | Number selected layers in sequence | [Ag] | Y | Use selection order and `tx.set_many` on `common::NAME`. |
| A13 | Rewrite only the matching portion of each layer name | [Ag] | Y | Match projected names locally and batch the replacements against their original IDs. |
| A14 | Centre a freely positioned layer inside its parent | [Ah] | Y | Map the two centres into parent space and `tx.translate` the difference. |
| A15 | Even out gaps while retaining both outer objects | [Ah] | Y | Compute the free span from bounds and translate only interior layers. |
| A16 | Rotate artwork around an offset pivot | [Ah] | P | Compute the pivot transform locally. Only translation has an explicit common method here. No offered writable rotation field. |
| A17 | Bring an overlapping layer to the front | [Ah] | Y | Use `tx.move_to` with the front position in the same ordered slot. |
| A18 | Swap two tiles’ positions without changing their stacking order | [At] | Y | Exchange locations with paired translations. Leave child order untouched. |
| A19 | Keep a control pinned to the right edge as its frame grows | [Ad] | P | Read the frame constraints and place once. No named edge constraint edit. |
| A20 | Stretch a banner between fixed left and right insets as the screen resizes | [Ad] | P | Trial geometry can show one width. No two-edge resize rule is writable by name. |
| A21 | Maintain proportional layer size and position through parent resizes | [Ad] | P | A transform works at one size. Persistent percentage constraints are unspecified. |
| A22 | Turn selected objects into an automatically arranged layout | [Ab] | P | The proposed query can supply a candidate. The existing handler also mutates. Need a pure read and a separate guarded apply. |
| A23 | Switch a horizontal control strip to a vertical stack | [Ab] | P | A command can restack layers once. The offer lacks a flow axis edit. |
| A24 | Wrap excess tags onto new rows as width decreases | [As] | P | Compute rows for one width. The frame has no declared wrap setter. |
| A25 | Make a button resize around its changing label | [Ab] | P | Text measurement supports a size proposal. No continuing content sizing policy. |
| A26 | Let a search box take the space left beside its siblings | [Ab] | P | The draft can measure free space. No child fill rule on the offered axis. |
| A27 | Bound a responsive card between minimum and maximum widths | [Ab] | P | Check current bounds against limits. No min/max fields for layout enforcement. |
| A28 | Float a badge inside its frame without displacing flowing siblings | [Ab] | G | No operation removes a child from layout participation while preserving parentage. |
| A29 | Apply different internal margins on the four sides of a stack | [As] | P | Inset the content once. No per-side padding edit survives reflow. |
| A30 | Align differently sized labels along a shared baseline in a responsive row | [As] | P | Text layout supplies baselines for a one-time adjustment. No row baseline policy. |
| A31 | Count an inside border when calculating stack spacing | [As] | G | Stroke paint alone cannot change the layout engine’s measurement policy. |
| A32 | Give a grid column a fixed width | [Ac] | Y | `layout.setTrack` is the proposed grid sizing edit. Recheck the target before applying. |
| A33 | Make a child span multiple grid cells as the grid resizes | [Ac] | P | Track sizing exists. A child span edit is unspecified. |
| A34 | Keep a grid cell empty instead of letting later items fill it | [Ac] | G | No automatic placement toggle. Generated child slots do not control native grid packing. |
| A35 | Draw an open path by placing anchors | [Ai] | Y | A pointer tool builds an open contour for `tx.vector()?.path`. |
| A36 | Add a branch at a shared vertex in one vector layer | [Ai] | P | FigCraft calls for network replacement. Ordered contours cannot preserve a shared junction. |
| A37 | Insert an editable point along a simple path segment | [Aj] | Y | Split at the segment hit parameter and `replace` the checked contour. |
| A38 | Bend a straight segment into a curve | [Aj] | Y | Set the cubic handles on adjacent anchors in the replacement geometry. |
| A39 | Couple opposing handles so future edits preserve symmetry | [Aj] | Y | Use the symmetric anchor kind on a simple contour and validate topology. |
| A40 | Break a simple path at a chosen point | [Aj] | Y | Split the contour into open runs and submit one geometry replacement. |
| A41 | Rotate a subset of anchors without moving the rest of the path | [Aj] | Y | Capture part hits, rotate selected anchors and handles, then recheck the source revision. |
| A42 | Erase a swath of filled artwork while keeping the new edges editable | [Aj] | Y | Subtract the tool footprint in guest geometry and replace the simple path with editable contours. |
| A43 | Paint one enclosed face of a branching drawing | [Aj] | P | Whole-path paint exists. The shared family lacks a face target tied to junction identity. |
| A44 | Taper a line at a movable width point | [Aj] | P | Generate an expanded outline. No editable width points are specified on `Stroke`. |
| A45 | Assign different end caps to individual branches | [Al] | P | Draw cap shapes, losing native endpoint bindings. No addressable network ends. |
| A46 | Reduce a path’s point count with adjustable simplification | [Au] | Y | Fit a simpler contour locally to the chosen tolerance, preview and replace it. |
| A47 | Unite shapes so moving an operand updates the union | [Av] | P | `combine` preserves inputs and creates a sibling. No live dependency on the operands is promised. |
| A48 | Collapse disjoint paths with identical paint into one editable vector layer | [Ak] | Y | Transform contours into one space, create one path and delete the source layers atomically. |
| A49 | Change the typeface on selected text | [Am] | Y | Resolve a local face by ID and patch the anchored run’s font. |
| A50 | Adjust letter spacing across a phrase | [Am] | Y | `tx.text()?.style` patches tracking over the validated range. |
| A51 | Set a paragraph’s line height | [Am] | Y | Patch explicit leading in points, then let the host recompose. |
| A52 | Justify a block of text | [Am] | Y | Apply the justified paragraph alignment through a style patch. |
| A53 | Strike through obsolete copy without deleting it | [Am] | G | No text decoration field is specified in the run patch. |
| A54 | Turn paragraphs into an automatically numbered list | [Am] | P | Insert literal numbers. The offered text patch lacks automatic list structure. |
| A55 | Select a font’s alternate letterforms | [Am] | G | A resolved face ID has no declared OpenType feature selection. |
| A56 | Truncate a growing label after a line limit with an ellipsis | [Am] | P | Measured lines expose overflow. No editable line clamp preserving hidden text. |
| A57 | Expand a text box horizontally as the user types | [An] | P | Read committed layout and wrapping. No persistent width sizing mode is specified. |
| A58 | Balance line breaks across a heading as its width changes | [An] | P | A text checker can suggest breaks. No balanced wrapping policy is declared. |
| A59 | Add a solid fill to a closed shape | [Ao] | Y | Set an inline tagged colour with a typed paint edit. |
| A60 | Reorder several fills on one object | [Ao] | P | Compound fills are projected. No editable order of individual paint entries is specified. |
| A61 | Use another canvas object as a repeating pattern source | [Ao] | P | `asset.pattern` supplies a reusable asset. A live source node dependency is missing. |
| A62 | Insert a colour stop midway through an existing gradient | [Aw] | P | A gradient asset can supply a new fill. No stop edit is defined for an existing FigCraft paint. |
| A63 | Place several selected local images into separate canvas objects | [Ar] | Y | In one bounded draft place scoped image tokens at distinct authorized targets. Require a pick for each source. |
| A64 | Replace a photo while retaining its crop and position | [Ar] | P | Replace the image source. The fill replacement contract omits crop and position. |
| A65 | Tile a photo at a chosen fraction of its original size | [Ap] | P | Render repeated pixels with a generator. No tile scale edit appears in the offer. |
| A66 | Adjust exposure without altering the source image | [Ap] | Y | Use a saved `raster.effect` with an editable exposure parameter on an image layer. |
| A67 | Use a lower layer’s alpha to mask the sibling layers above it | [Aq] | P | Mask policy is projected. No edit defines the sibling range or stopping boundary. |
| A68 | Reveal artwork according to a mask’s brightness | [Aq] | P | Derive coverage from approved pixels. No live luminance link is specified. |

## Shared components, styles, variables and libraries

S01–16 cover definitions and instances, S17–32 variant axes, properties and slots, S33–40 styles,
S41–60 variables and modes, and S61–70 library lifecycle. Use [FigCraft’s commands](../apps/figcraft.md#app-commands)
through [generated bindings](../sdk.md#75-app-commands) with the
[host restrictions](../apps/figcraft.md#5-ui-integration).
One file may contain read-only imported definitions. Reading an instance’s effective paint confers no right
to read its source file. FigCraft declines `workspace@1`. S49–52 deliberately test individual fields.

| ID | What the user does | Guide | Grade | Proposed route or missing step |
|---|---|---|---|---|
| S01 | Turn a card frame into a reusable component | [Sa] | Y | `component.create` converts the granted frame. |
| S02 | Make one component per selected frame in a batch | [Sa] | Y | Stage one conversion per distinct frame in a bounded draft. |
| S03 | Add usage notes and a documentation link to a component | [Sa] | G | No component documentation fields in the projection. |
| S04 | Remove a main component while retaining its instances | [Sa] | P | Generic delete lacks a dependent-instance survival rule. |
| S05 | Recover a deleted local definition from a surviving instance | [Sa] | G | No restoration operation for the missing source identity. |
| S06 | Find a component by name among assets available in this file | [Sb] | Y | Filter projected definitions by name within the grant. |
| S07 | Place an instance from an already imported library | [Sb] | Y | `instance.place` takes a granted source and page point. |
| S08 | Check a component in different configurations before inserting it | [Sb] | P | A placement preview exists. No trial of unplaced variants is specified. |
| S09 | Edit the local main design to update linked copies | [Su] | Y | Edit the granted definition and resolve dependent instances at layout. |
| S10 | Follow an instance to edit its source in another file | [Su] | X | Single-document scope. Imported definitions are read-only. |
| S11 | Inspect which properties were overridden on a layer | [Sc] | Y | Project effective overrides by property key. |
| S12 | Reset one override and resume inheriting future changes | [Sc] | P | Can set the current value. No operation removes that override. |
| S13 | Promote instance edits to their local main component | [Sc] | P | Can edit the main separately. No promotion and override reconciliation. |
| S14 | Break the component link and keep editable child layers | [Se] | G | No detach operation that materializes resolved children. |
| S15 | Swap an instance for another component already in scope | [Sd] | P | §5 specifies a checked ghost. The native point-based swap is an editor action. The target-based guest binding remains unspecified. |
| S16 | Retain a compatible fill override when changing variants | [Sc] | P | Variant switching lacks a correspondence rule for overridden layers. |
| S17 | Combine existing components into a variant set | [Sf] | G | No set constructor for existing definitions. Grouping does not create axes. |
| S18 | Add a variant by copying a state and giving it a new value | [Sf] | P | Can copy nodes. No variant registration or tuple validation. |
| S19 | Make one variant the default choice in the assets list | [Sf] | G | No default selector or rule connecting arrangement to default identity. |
| S20 | Resolve a duplicate combination of variant values | [Sf] | G | No write to the defining value tuple or uniqueness check. |
| S21 | Apply one change to corresponding layers across variants | [Sf] | P | List edits take known targets. No mapping of homologous children. |
| S22 | Give a component a switch that controls icon visibility | [Sg] | G | No Boolean property declaration and layer binding. |
| S23 | Choose a short list of suggested replacements for an icon | [Sg] | G | No preferred-source list on a swap property. |
| S24 | Surface a nested component’s controls on the outer instance | [Sg] | G | No edit to the definition’s exposed child set. |
| S25 | Change a property default without overwriting customized copies | [Sg] | G | No default mutation with an override-preservation rule. |
| S26 | Unlink a child layer from a property while keeping its declaration | [Sg] | G | No component binding removal separate from deleting a property. |
| S27 | Edit the label of an instance through its text property | [Sh] | Y | `instance.setProperties` takes a compatible text override. |
| S28 | Switch a button instance to an existing variant state | [Sh] | P | The property edit can select a sibling. Missing or duplicate tuples need an exact-match guard before any write. |
| S29 | Convert a frame in the main component into a content slot | [Si] | G | No exposed slot declaration. A generated grid slot has another owner. |
| S30 | Set advisory limits on the number of items in a slot | [Si] | G | No slot guidance metadata or warning contract. |
| S31 | Insert custom content into one card’s slot without detaching the card | [Si] | G | No slot insertion edit. Property overrides cannot take child lists. |
| S32 | Restore the slot’s default content while retaining unrelated overrides | [Si] | G | No slot-scoped reset against the current definition. |
| S33 | Capture the paint of an existing object as a named style | [Sj] | Y | `style.create` takes the scoped source paint. |
| S34 | Save a reusable typography definition from a heading | [Sv] | Y | Project the text settings and use typed style creation. |
| S35 | Apply a linked library style to several layers | [Sl] | Y | `style.apply` targets granted layers and an imported style. |
| S36 | Use a style’s colour at reduced opacity without linking the style | [Sl] | Y | Read resolved colour and write an inline paint with adjusted opacity. |
| S37 | Detach an existing style while retaining all current properties | [Sl] | P | Can reproduce inline paint. No general detach across style kinds. |
| S38 | Organize styles in folders reflected in the picker | [Sk] | P | Can rename local nodes. No folder or picker hierarchy contract. |
| S39 | Redefine a local style for all its consumers | [Sk] | P | Can create and reapply a replacement. No in-place update contract. |
| S40 | Duplicate a local style for independent editing | [Sk] | Y | Read the typed definition and create a fresh style with those values. |
| S41 | Start a collection for localization variables | [Sm] | G | `variable.create` needs an existing collection. No collection constructor. |
| S42 | Define a typed variable with an initial value | [Sm] | Y | `variable.create` in a granted local collection. |
| S43 | Link a semantic variable to an existing token | [Sm] | Y | `variable.set` assigns a same-type alias with draft cycle checking. |
| S44 | Replace an alias with an independent literal | [Sm] | Y | Read the resolved mode value and set it directly in that mode. |
| S45 | Restrict a number variable to corner radii | [Sm] | G | Field type checking does not set a per-variable usage scope. |
| S46 | Supply platform-specific code names for a token | [Sm] | P | Exporters can emit names. No shared platform mapping on the variable. |
| S47 | Find variables in a collection by value | [Sm] | Y | Filter projected typed values and collection references. |
| S48 | Delete a collection and disconnect its consumers | [Sm] | G | No cascade covering contained variables, modes and incoming references. |
| S49 | Tie a gradient stop to a colour token | [Sn] | P | The binding action exists. Its offered fields omit stop addresses and revision guards against reordered stops. |
| S50 | Drive spacing in an auto-layout frame from a number | [Sn] | P | `variable.bind` exists. The native gap target needs an explicit typed entry in the permitted field list. |
| S51 | Populate a text layer from a string variable | [Sn] | P | `variable.bind` exists. The native characters target needs an explicit typed entry in the permitted field list. |
| S52 | Control layer visibility with a Boolean variable | [Sn] | P | `variable.bind` exists. The native visibility target needs an explicit typed entry in the permitted field list. |
| S53 | Tokenize the shadow colour in a reusable effect style | [Sn] | P | Layer effects accept bindings. No edit to the style’s internal binding. |
| S54 | Add a mode initialized from an existing column | [So] | G | No mode constructor or operation to clone its values. |
| S55 | Change the collection default without moving explicit overrides | [So] | G | Container mode assignment cannot change the collection’s default. |
| S56 | Override the inherited colour mode on a frame | [So] | Y | `variable.setMode` with a checked collection and mode, then invalidate dependents. |
| S57 | Return a frame to inheriting its parent’s mode | [So] | P | The native action accepts an inherited mode. The guest signature has no stated clear case. |
| S58 | Switch variants through a string token when its mode changes | [So] | P | A property binding exists. No missing-value policy for a stale variant name. |
| S59 | Import compatible token files into a new collection with one mode per file | [So] | P | Can parse picked files. No collection or mode creation in the offer. |
| S60 | Export a local collection’s mode values as JSON | [So] | Y | Use `variable.export` for local values through a sealed output. This checks JSON data, without a foreign interchange guarantee. |
| S61 | Enable a published library for the current file | [Sr] | X | Library administration stays native. Consumption begins after import. |
| S62 | Remove a library from the file’s picker while keeping placed assets | [Sr] | X | Only the host can change library availability. |
| S63 | Publish a design library to a chosen team | [Sp] | X | The host owns publication, audience and access. |
| S64 | Release selected library updates while holding others back | [Sp] | X | No guest control over the release selection. |
| S65 | Hide an internal asset from future publications | [Sp] | X | Persistent publication policy stays with the host. |
| S66 | Move a published component to a new file and reconnect consumers | [Ss] | X | Requires two source files, publication and subscriber acceptance. |
| S67 | Compare a pending library change against the current instance visually | [Sq] | P | Can render the current instance. No pending library revision to overlay. |
| S68 | Accept an update for only one instance | [Sq] | X | Only native library management can adopt a pending revision. |
| S69 | Identify assets disconnected from a missing library | [St] | P | Can group imported identities. No active-library status to verify availability. |
| S70 | Replace matching assets across libraries and keep unmatched links | [St] | P | Can swap known instances and remap tokens. No complete matching and override policy. |

## Prototype authoring and playback

F01–15 cover flow roots, interactions and triggers, F16–26 transient overlays, transitions and scroll,
F27–35 player state and settings. Compare [FigCraft §2](../apps/figcraft.md#extension-offers),
[§3](../apps/figcraft.md#app-commands) and [§4](../apps/figcraft.md#output-coverage).
A transition processes an already chosen pair. `show@1` supplies visit and reveal events.
Neither constructs an interaction. D133 does not add a FigCraft command. A playback action must leave
committed design values and document history untouched.

| ID | What the user does | Guide | Grade | Proposed route or missing step |
|---|---|---|---|---|
| F01 | Create a second prototype flow on the same page | [Fa] | P | Can inspect page roots. No reviewed flow constructor with a top-level frame target. |
| F02 | Move the start of a flow while keeping its identity | [Fa] | P | Read current roots. No validated reassignment preserving incoming links. |
| F03 | Explain a flow to testers in its description | [Fa] | G | No writable flow metadata. |
| F04 | Preview a chosen flow in the editor | [Fa] | G | A placement preview cannot start a flow. No guest binding to the native prototype player. |
| F05 | Wire a button to another screen | [Fb] | P | Source and destination nodes resolve. No typed hotspot edge insertion. |
| F06 | Connect multiple hotspots to one destination together | [Fb] | P | Select the sources in one snapshot. No edge list edit with destination checks. |
| F07 | Return to the last visited screen | [Fd] | G | A static link lacks navigation history and a back action. |
| F08 | Reset object state on navigation | [Fb] | G | No target-specific reset policy for playback state. |
| F09 | Switch a component’s variant inside the running prototype | [Fd] | G | Editing a saved instance would change the design. No runtime variant action. |
| F10 | Make a drag trigger a screen change | [Fc] | G | Editor tools cannot bind a persisted drag trigger to a prototype layer. |
| F11 | Show a tooltip only while a hotspot is hovered | [Fc] | P | A rendition can have its own tooltip. No hover lifetime on arbitrary flow nodes. |
| F12 | Bind a shortcut or controller chord to an interaction | [Fc] | G | No prototype key binding. Editor accelerators have another scope. |
| F13 | Advance after spending a specified interval on a frame | [Fc] | G | A session timer cannot represent a visit-relative navigation trigger. |
| F14 | Fire an interaction at a point in a video | [Fc] | G | No prototype media time event through the offer. |
| F15 | Seek a video to an exact moment from a control | [Fd] | G | Media preview seek does not target a video layer in a running flow. |
| F16 | Display a confirmation over the current screen | [Fe] | G | No open action and overlay stack. Editor overlays are a different surface. |
| F17 | Position a popover manually relative to its frame | [Fe] | P | Can measure relative bounds. No placement field on a prototype overlay. |
| F18 | Dismiss a dialog when clicking outside it | [Fe] | G | No outside-click policy on the active overlay. |
| F19 | Dim the screen behind the dialog | [Fe] | G | A paint on the frame would persist outside the dialog’s lifetime. |
| F20 | Swap the open dialog for a second one | [Fe] | G | No targeted replacement of the active overlay. |
| F21 | Tune the direction, duration and ease of a dialog entrance | [Fe] | P | A transition receives progress. No binding of timing to the dialog edge. |
| F22 | Retune several transitions with one timing variable | [Fg] | P | Can set a number variable. No interaction timing field in the reviewed bindings. |
| F23 | Make a nested frame scroll when content overflows | [Ff] | P | Frame bounds and children are readable. No scroll-axis edit. |
| F24 | Keep a toolbar fixed as the parent scrolls | [Ff] | G | Layout constraints do not specify a fixed scroll position. |
| F25 | Let a heading scroll up and then stick | [Ff] | G | No sticky position rule in the frame projection. |
| F26 | Jump to an item inside a scrolling region | [Fd] | P | Resolve the child. No scroll action with a checked enclosing frame. |
| F27 | Toggle visibility when the user activates a control | [Fh] | P | Bind a Boolean to visibility. No session-only assignment on activation. |
| F28 | Compute a new numeric value from the previous value on click | [Fi] | G | A motion expression cannot update a prototype variable. |
| F29 | Choose the next action according to a condition | [Fd] | G | No branch action with validated conditions and nested targets. |
| F30 | Reorder actions that run on the same trigger | [Fj] | G | No ordered action list or revision guard for moving one step. |
| F31 | Change just one mode’s value in a multi-mode interaction | [Fk] | P | Can address a stored mode. No transient write with a context override. |
| F32 | Change the page theme during playback | [Fk] | P | Can set the design mode. No page mode action in the player. |
| F33 | Simulate a chosen device model | [Fg] | G | No prototype device setting or model selection. |
| F34 | Disable the player’s keyboard shortcuts for a usability test | [Fl] | G | No control over the player’s shortcut policy. |
| F35 | Remove all interactions on a page without deleting the artwork | [Fe] | G | No scoped edge clear operation. Layer deletion would remove the design. |

## Inspection, handoff and static export

H01–08 cover inspection and markup, H09–13 developer handoff and H14–28 export. Read
[FigCraft’s output requirements](../apps/figcraft.md#output-coverage) alongside [session pixels](../sdk.md#79-pixels-in-session-code),
[files and clipboard](../sdk.md#78-files-clipboard-media) and [providers](../sdk.md#511-providers).
A custom exporter owns its output encoding. A native writer in the app supplies no blanket export permission.
Assume one admitted still, bounded output and an explicit destination unless the task specifies a batch.

| ID | What the user does | Guide | Grade | Proposed route or missing step |
|---|---|---|---|---|
| H01 | Measure the horizontal and vertical gap between two nested rectangles | [Ha] | Y | Project page-space bounds for both granted rectangles and compute signed edge distances in a panel. |
| H02 | Inspect a layer’s typography, paint and variable values | [Ha] | Y | Project styled runs and direct and resolved properties within the grant. |
| H03 | Copy generated CSS for a simple solid rectangle | [Ha] | Y | Format measured dimensions and inline colour. Write plain text within the clipboard gesture. |
| H04 | Leave a visible measurement between layers for the next editor | [Hb] | Y | Resolve two anchors, draw a dimension and save its label and fallback as an object. |
| H05 | Customize the caption of a saved measurement | [Hb] | Y | Use a text parameter on that object and update its measured rendition. |
| H06 | Attach explanatory notes to layer properties | [Hb] | P | A callout can follow geometry. No durable reference to an arbitrary changing property in an annotation. |
| H07 | Organize annotations into categories specific to the file | [Hb] | P | Can label own objects. No shared native category registry. |
| H08 | Show only the annotation categories relevant to implementation | [Hb] | P | Can filter a panel of own objects. No native canvas annotation filter. |
| H09 | Mark a component ready for implementation | [Hc] | G | No shared handoff status field. A decoration is local. |
| H10 | Detect subsequent changes while ignoring an attached token’s value update | [Hc] | P | A watcher sees committed changes in scope. No baseline or complete cause classification. |
| H11 | Compare the changed design with its last handoff version | [Hc] | G | No addressed handoff snapshot. A current render has no previous baseline. |
| H12 | Record why a changed design is ready again | [Hc] | G | No atomic note and state transition recorded in design history. |
| H13 | Mark development complete and notify previous viewers | [Hc] | X | Native policy controls delivery to previous viewers. A guest notification service is closed under D67. |
| H14 | Define a reusable export slice with fixed padding | [Hd] | P | Render a bounded region. The offer lacks a persistent slice constructor. |
| H15 | Store several export configurations on a layer | [Hd] | P | Export settings are projected on shapes. No writable list of configurations. |
| H16 | Preview one configured asset before exporting | [Hd] | P | Can preview a render. No exact preview of bytes under the selected native encoding options. |
| H17 | Exclude a frame’s fill from exported output alone | [Hd] | G | Isolation and trim do not suppress the target’s own fill. No export-only paint flag. |
| H18 | Export all configured items on the page as a batch | [Hd] | P | Batch staging exists. Need complete discovery of export settings across all node types. |
| H19 | Turn slash-separated layer names into nested output folders | [Hd] | P | Can plan staged artifacts. No complete mapping for reserved names, collisions and path segments. |
| H20 | Render a selected frame as a double-density image | [He] | Y | Request isolated pixels at scale two under media access and encode to a chosen staged output. |
| H21 | Export at a fixed width while retaining aspect ratio | [He] | Y | For a nonempty frame derive uniform scale from its width, request pixels and verify output dimensions. |
| H22 | Export with a filename suffix without renaming the layer | [He] | Y | Compose a safe suggested name for the save picker from the projected name and suffix. |
| H23 | Select an output colour profile independent of the document | [He] | P | Tagged source and native profile handling exist. No complete exporter destination-profile selector. |
| H24 | Limit a nested slice to overlapping artwork in its own container | [He] | P | Isolate the parent and crop the region. Exact overlap and backdrop handling need a slice policy. |
| H25 | Include blank space up to a text layer’s bounding box | [He] | Y | Render the measured region without trimming. Clip to those bounds. |
| H26 | Generate an SVG identifier from the layer name | [He] | Y | A custom vector exporter can encode a unique safe name on its own element. |
| H27 | Convert text to SVG outlines to preserve appearance | [He] | P | Glyph outlines exist. Need positioned glyph runs with exact shaping and fallback faces. |
| H28 | Preserve inside and outside stroke appearance in SVG | [He] | P | Paths and stroke policy are visible. Expansion of network strokes and joins needs verification. |

## What to challenge first

These are proposed checks for [pass 10](../work-plan.md). They do not expand the offer or regrade a product.
The observations below use local FigCraft `3edf3755897f43165a997b715e1c8bc99f77027e`,
matching [the baseline](../../redesign/BASELINES.md). Source paths start at that repository’s root.
The bounded calculations exercise small models of the stated rules. They execute no app code.
Prioritize lost edits and incorrect results ahead of feature count. A stale ballot affects fewer studied
workflows than layer styling, but a plausible wrong answer can survive save and reopen.

### Distinguish four owners

| Authority | What it controls | Test that must fail closed |
|---|---|---|
| File or folder owner, O13–21 | The host’s audience and sharing policy | Transfer a folder. Do not infer new file owners, a new widget author or permission to activate a package. |
| Document author key, W03 and W25 | Which sub-record a live actor can replace | Reconnect from a second tab as the same editor. Do not create a second voter or disclose an account ID. |
| Owner node and placement, W04 and W14 | Location, lifecycle, references, child parts and fallback | Copy the section beside itself. Moving or deleting either copy must leave the other’s anchors intact. |
| Package and entry, W05 and W07–09 | Code identity, private data and migration eligibility | Swap a package for another ID or digest. No implicit access to the old private bytes or permission to migrate. |

Tie an approved action to the original document, branch, owner, placement, acting role and displayed
revision under D117 and D119. If a host revokes edit rights, changes branch, reuses an ID or loses the
binding while the panel is open, discard the pending action. Never send a delayed click to a replacement.
A viewer may read an inert fallback without permission to operate it. A host can admit an editor’s own
record edit without granting general document access. Clarify the distinction between the kind’s
no-extra-permission rule and the R + E labels on FG090–092 before using those examples as manifests.

### One vote each, two different pictures

The [placement format](../persistence.md#2-the-placement-record) treats each record as opaque to the host.
The SDK lets the widget read the records when it renders. FigCraft §4 expects public totals after merge
and zero peer calls. The saved display list, semantic summary and native children are separate outputs.
The legacy `Entry::PluginData` in `crates/collab/src/change.rs:274–277` keys plugin data by two strings.
That observation proves neither author ownership nor recomputation of an aggregate.

1. From an empty round let editors A and B independently choose either red or blue. Each saves a record
   and a one-vote picture. Give each edit one identical retry with the same intent ID. Enumerate four
   choice pairs and all 24 orders of the four labelled deliveries.
2. In all **96** cases deduplicating by intent and merging by actor retains both votes. Choosing the last
   authored picture gives one vote in all 96. Adding every delivered subtotal gives four in all 96.
   Even deduplicated sums fail when both pictures include the same earlier vote. Two pictures of two
   then sum to four for three voters.
3. Undo A after both edits. The correct picture and accessible summary now count only B. For a reordered
   delivery test, include one already authorized deletion of A at version 2 among the four version 1
   deliveries. For each pair enumerate all 120 orders. Keep the greatest version per actor, including a
   deletion marker. All **480** orders leave only B. Discarding A’s marker and deduplicating only by
   seen intent resurrects A in **160** orders, those where deletion beats both copies of A.
4. In one author’s two tabs change red to blue and back to red with distinct intents. Value equality alone
   would let the first inverse erase the later choice. Check the winning write identity as well as the
   expected value. Undo by A must preserve B. No scenario permits re-executing a remote guest event.

**Smallest design to test.** Stamp each rendition with its exact input frontier. A mismatch makes the
picture stale. A host can compose independent per-author marks or count a declared public choice only
under a bounded, validated representation. For arbitrary opaque records, retain a visibly stale fallback
until an authorized local render can replace it. Do not present an old total as current or silently export
it. The generic guest-free path cannot infer how to combine two arbitrary pictures. This makes W24 and
T33 different tests from the confidential vote excluded by D112.

**Budget check.** [Persistence](../persistence.md#validation-and-limits) proposes 4,096 records of up to
64 KiB each. Neither proposed author limit appears in the limits table. The existing `placement.frame`
cap is 64 MiB including encoded fields. A padded base64 encoding of 65,536 bytes needs
`4 × ceil(65,536 / 3) = 87,384` bytes. Just 768 such values take 67,110,912 bytes, already 2,048 bytes
over the entire frame before keys or fallback. Check aggregate bytes before allocating or accepting a merge.
Never evict an earlier author to fit a new one. A per-record maximum cannot guarantee round capacity.

### Disconnection and transfer

The native client already tracks pending batches (`crates/collab/src/client.rs:218–220,542–564`).
The server can resume a client number or issue a fresh one. It suppresses processed batches by client
and batch number, checks the current role and records the sending client as `Accepted.author`
(`crates/collab/src/server.rs:572–582,698–721`, `message.rs:560–564` in the same directory).
This is evidence for transport retries. Two fresh clients for one editor can have different numbers.
Using those numbers directly as persistent voter keys would count that editor twice.

The source tests in `crates/collab/src/reconnect_tests.rs:56–106,211–249` distinguish a lost reply,
a rejected offline change, duplicate delivery and a different session. The last expects the pending
queue to empty with a loss notice. Those tests were read only. They do not prove a durable recovery
copy, a plugin projection of sync status or a stable author mapping across sessions.

For O04–12, distinguish the saved local revision, the last acknowledged frontier and the pending edits.
Test a crash after local commit, a lost acknowledgement, a second tab, and reconnect after demotion.
A replayed receipt may settle an old intent once. A changed role cannot authorize a fresh write.
Keep an unsent candidate recoverable under host policy and show rejection separately from successful sync.
No guest connects to the service. Do not promise the offline retention interval of another editor.

The [spine](../00-spine.md#9-documents-that-use-plugins) and persistence §13 pick a whole writer for
opaque state. FigCraft §6 refuses a same-field race. Document API §13 allows concurrent writes only when
intent survives. Test admission separately from replication. Refuse a stale local candidate before emitting
its diff. For two already accepted, disconnected replacements, require one documented order and a visible
conflict for a displaced intent. Test a pin upgrade against an old-state edit independently. Never merge
unknown bytes or rerun migration on receive.

For O12, O34, S66 and W44, copy a frame, nested instance, shared style, two-ended connector and widget with
a pending timer. Omit one endpoint. Repeat with a different destination document and an older client.
Check the [fragment rules](../persistence.md#11-copy-drag-and-transfer) for remapped internal references,
an explicit missing external endpoint, retained fallback, and absence of grants and running timers.
Document-local actor keys from the source cannot establish authorship at the destination. Until the host
can map or safely retire them, offer an inert rendition or refuse a live copy. Leave the source intact on
a failed transfer. An independent import must not drain the source file’s pending sync queue.

### Authoring failures at the native boundary

- **A22 and A32.** `crates/engine/src/cmd/structure.rs:128–132` registers the layout suggestion as an edit.
  `cmd/structure/suggest.rs:226–272` under the same source root can wrap objects, change their sizing and
  set selection. FigCraft §3 calls for a query. Extract a read-only candidate on the captured snapshot.
  Verify unchanged tree, selection, dirty state and history after preview or cancel. Apply only on a fresh
  reviewed draft. In `cmd/layout.rs:45–83` the track target uses an index. Reorder columns between read and
  commit and require a stale result, even if the index is still in range.
- **A36, A43 and A45.** Draw a junction with three arms, two regions and different terminal caps. Move the
  shared point and undo after a peer changes one face. Three coincident contour endpoints can draw the
  initial image but lose incidence. Require checked network identity and region membership before replacing
  that layer. Limit the shared contour route to representable inputs.
- **S15–16, S20, S28 and S58.** `crates/engine/src/cmd/component/props.rs:111–138` checks each axis.
  `crates/engine/src/assets/components/variants.rs:80–87` picks the first exact match or a best score.
  Given small blue then large red, a small red request passes each axis and can choose large red.
  The point swap in `crates/engine/src/cmd/component/instance.rs:409–426` also filters overrides and
  changes selection. Recheck the expected definition and require one exact tuple before writing overrides.
  In all ordered lists of one to three siblings drawn with repetition from four two-axis tuples, try each
  of the four requests. Of `4 × (4 + 16 + 64) = 336` cases, 136 have one match, 156 none and 44 multiple.
  A unique-match gate must refuse 200. Repeat with an edited label and a stale nested override.
- **S49–53 and S57.** `crates/engine/src/cmd/styles.rs:34–68,177–219` separates style binding from layer
  binding and distinguishes setting a mode from clearing it. The proposed list says “permitted field”.
  Publish the actual permitted targets, validate the full alias graph, and reorder two stops while a bind
  is staged. A stale stop index must never retarget a different colour. Do not expose a free-form field path.
- **F01–35.** `crates/engine/src/cmd/proto.rs:18–161,382–398` contains native interaction, flow and
  presentation operations and nested destination checks. No `proto.*` appears in the 20 reviewed IDs.
  Start with a typed read of a flow, a versioned interaction replacement and a separately invoked preview.
  Change the order of two actions while a patch is open. Delete the destination of a nested conditional.
  Reject both stale drafts without modifying the first action. Preview twice and verify that transient
  page mode, navigation history and overlay state never become design edits.
- **H10 and H18–28.** Change a token while leaving the layer untouched. A handoff label can stay unchanged
  under the [documented exceptions][Hc] even though pixels differ. Invalidate render dependencies on their
  own evidence. Compare two scales of a clipped nested frame with a missing widget, including accessible
  fallback and profile. Cancel after staging the first output. An all-or-none batch leaves no published
  subset. A handoff flag or old screenshot cannot qualify an export.

## Evidence and recount

The manual links in the Guide column were checked on 12 December 2026. Each link’s title locates the
relevant subject. Some rows are constrained examples of a broader documented operation, such as copying
CSS for a rectangle. No source asserts the Craft grade. The local checkout, available Git refs and reflogs
contained the earlier [product study](vector-fig.md) and inventory but no separate Figma operation census.

For a recount, split only pipe rows whose first cell matches `^[OWASFH][0-9]{2}$`. Require five cells,
one manual key, one of Y, P, G or X, and a nonempty explanation. Check consecutive numbers separately per
letter. Resolve each key once against the reference definitions. Compare each task’s **outcome** across
groups before counting it. Recheck the host offer and the SDK independently. Keep a later recount beside
this dated baseline so that a new operation cannot retroactively improve its own evidence.

[Aa]: https://help.figma.com/hc/en-us/articles/360041539473-Frames-in-Figma-Design "Frame creation, properties, nesting, fitting and ungrouping"
[Ab]: https://help.figma.com/hc/en-us/articles/360040451373-Guide-to-auto-layout-in-Figma "Adding auto layout, choosing a flow, sizing and exclusions"
[Ac]: https://help.figma.com/hc/en-us/articles/31289469907863-Use-the-grid-auto-layout-flow "Resizing tracks, automatic placement and spanning cells"
[Ad]: https://help.figma.com/hc/en-us/articles/360039957734-Apply-constraints-to-define-how-layers-resize "Horizontal and vertical constraints"
[Ae]: https://help.figma.com/hc/en-us/articles/9771500257687-Organize-your-canvas-with-sections "Creating and deleting a section"
[Af]: https://help.figma.com/hc/en-us/articles/360040449873-Select-layers-and-objects "Deep selection, marquee and matching properties"
[Ag]: https://help.figma.com/hc/en-us/articles/360039958934-Rename-Layers "Numbered names and partial replacement"
[Ah]: https://help.figma.com/hc/en-us/articles/360039956914-Adjust-alignment-rotation-position-and-dimensions "Alignment, distribution, rotation origin and order"
[Ai]: https://help.figma.com/hc/en-us/articles/360040450213-Vector-networks "Branching paths and pen construction"
[Aj]: https://help.figma.com/hc/en-us/articles/360039957634-Edit-vector-layers "Network edits, width, cutting, curves, erasing, point sets and regions"
[Ak]: https://help.figma.com/hc/en-us/articles/30101373312279-Flatten-layers "Flattening vector layers"
[Al]: https://help.figma.com/hc/en-us/articles/360049283914-Apply-and-adjust-stroke-properties "Caps on more than two endpoints"
[Am]: https://help.figma.com/hc/en-us/articles/360039956634-Explore-text-properties "Font, spacing, paragraphs, decoration, lists, OpenType and truncation"
[An]: https://help.figma.com/hc/en-us/articles/27378154668951-Adjust-text-dimensions-and-resizing "Text resizing and wrap style"
[Ao]: https://help.figma.com/hc/en-us/articles/360041003694-Guide-to-fills "Fill types, applying paints and changing their order"
[Ap]: https://help.figma.com/hc/en-us/articles/360041098433-Adjust-the-properties-of-an-image "Image fill modes and reversible adjustments"
[Aq]: https://help.figma.com/hc/en-us/articles/360040450253-Masks "Mask scope, alpha and luminance"
[Ar]: https://help.figma.com/hc/en-us/articles/360040028034-Add-images-and-videos-to-designs "Bulk placement and replacing image fills"
[As]: https://help.figma.com/hc/en-us/articles/31289464393751-Use-the-horizontal-and-vertical-flows-in-auto-layout "Wrapping, padding, baseline alignment and strokes"
[At]: https://help.figma.com/hc/en-us/articles/360040450233-Arrange-layers-with-Smart-selection "Rearranging a selection without changing layer order"
[Au]: https://help.figma.com/hc/en-us/articles/33792593975575-Simplify-a-vector-path "Automatic path simplification"
[Av]: https://help.figma.com/hc/en-us/articles/360039957534-Boolean-operations "Union and editing a boolean group"
[Aw]: https://help.figma.com/hc/en-us/articles/34208860210199-Use-gradients-as-a-fill-or-stroke "Adding gradient stops"
[Fa]: https://help.figma.com/hc/en-us/articles/360039823894-Create-and-manage-prototype-flows "Start, manage and preview flows"
[Fb]: https://help.figma.com/hc/en-us/articles/360040315773-Connect-your-prototype "Connect, select multiple hotspots and manage state"
[Fc]: https://help.figma.com/hc/en-us/articles/360040035834-Prototype-triggers "Triggers and input devices"
[Fd]: https://help.figma.com/hc/en-us/articles/360040035874-Prototype-actions "Actions, destinations and media controls"
[Fe]: https://help.figma.com/hc/en-us/articles/360039818254-Create-overlays-in-your-prototypes "Overlay settings, swap and removal"
[Ff]: https://help.figma.com/hc/en-us/articles/360039818734-Prototype-scroll-and-overflow-behavior "Scroll overflow and object positions"
[Fg]: https://help.figma.com/hc/en-us/articles/360040314193-Guide-to-prototyping-in-Figma "Motion variables, device and background"
[Fh]: https://help.figma.com/hc/en-us/articles/14506587589399-Use-variables-in-prototypes "Set variable from an interaction"
[Fi]: https://help.figma.com/hc/en-us/articles/15253194385943-Use-expressions-in-prototypes "Expression inputs and destinations"
[Fj]: https://help.figma.com/hc/en-us/articles/15253220891799-Multiple-actions-and-conditionals "Stack, nest and reorder actions"
[Fk]: https://help.figma.com/hc/en-us/articles/15253268379799-Variable-modes-in-prototypes "Mode context and changing page mode"
[Fl]: https://help.figma.com/hc/en-us/articles/360040318013-Play-your-prototypes "Playback options and navigation history"
[Ha]: https://help.figma.com/hc/en-us/articles/22012921621015-Guide-to-inspecting "Distances, code and properties"
[Hb]: https://help.figma.com/hc/en-us/articles/20774752502935-Add-measurements-and-annotate-designs "Saved measures, notes, categories and filtering"
[Hc]: https://help.figma.com/hc/en-us/articles/26781702258583-Dev-Mode-statuses-and-notifications "Handoff stages, change detection and notifications"
[Hd]: https://help.figma.com/hc/en-us/articles/360040028114-Export-static-designs-from-Figma "Slices, settings, naming, preview and bulk export"
[He]: https://help.figma.com/hc/en-us/articles/13402894554519-Export-formats-and-settings-for-static-designs "Scale, color, overlap, bounds and SVG settings"
[Oa]: https://help.figma.com/hc/en-us/articles/360040328553-What-can-I-do-offline-in-Figma "Offline availability, autosave, sync and version history"
[Ob]: https://help.figma.com/hc/en-us/articles/8403626871063-Save-a-local-copy-of-files "Local copy and reimport"
[Oc]: https://help.figma.com/hc/en-us/articles/360038512093-Transfer-ownership-of-files-or-folders "File and folder transfers"
[Od]: https://help.figma.com/hc/en-us/articles/360038511573-Move-a-file "Moving a draft and destination access"
[Oe]: https://help.figma.com/hc/en-us/articles/35361119554711-File-and-folder-permissions "Audience access, inherited and individual roles"
[Of]: https://help.figma.com/hc/en-us/articles/360040531773-Share-files-and-prototypes "Share by link, prototype-only access and search settings"
[Og]: https://help.figma.com/hc/en-us/articles/360040045574-Restrict-copying-and-sharing-on-files "Viewer copying and export restrictions"
[Oh]: https://help.figma.com/hc/en-us/articles/360047512294-Delete-and-restore-files "Restore or duplicate from trash"
[Oi]: https://help.figma.com/hc/en-us/articles/360041068574-Add-comments-to-files "Comment anchors, mentions and media"
[Oj]: https://help.figma.com/hc/en-us/articles/360041547853-Move-or-edit-comments "Edit comments, repin and move layers"
[Ok]: https://help.figma.com/hc/en-us/articles/360041547593-View-and-manage-comments "Find, reply, resolve, reopen and delete"
[Ol]: https://help.figma.com/hc/en-us/articles/360040322673-Present-to-collaborators-using-spotlight "Lead a file tour and follow a prototype"
[Om]: https://help.figma.com/hc/en-us/articles/4403130802199-Use-cursor-chat-in-Figma-Design "Live cursor messages"
[On]: https://help.figma.com/hc/en-us/articles/360038006754-View-a-file-s-version-history "Version timeline, labels, duplicates, restore, links and metadata deletion"
[Oo]: https://help.figma.com/hc/en-us/articles/360063144053-Guide-to-branching "Create branches"
[Op]: https://help.figma.com/hc/en-us/articles/5665728006423-Get-updates-from-main-files "Apply changes and resolve conflicts"
[Oq]: https://help.figma.com/hc/en-us/articles/5691414603543-Request-a-branch-review "Request review and view feedback"
[Or]: https://help.figma.com/hc/en-us/articles/5693123873687-Review-branch-changes "Review, approve or suggest changes"
[Os]: https://help.figma.com/hc/en-us/articles/5691189138839-Merge-branch-into-main-file "Overlay comparison and merge"
[Ot]: https://help.figma.com/hc/en-us/articles/5668839659415-View-and-manage-branches "Archive and restore branches"
[Sa]: https://help.figma.com/hc/en-us/articles/360038663154-Create-components-to-reuse-in-designs "Create, bulk creation, deletion and restoration"
[Sb]: https://help.figma.com/hc/en-us/articles/360039150173-Create-and-insert-component-instances "Assets tab and component details modal"
[Sc]: https://help.figma.com/hc/en-us/articles/360039150733-Apply-changes-to-instances "Supported changes, preservation, reset and push"
[Sd]: https://help.figma.com/hc/en-us/articles/360039150413-Swap-components-and-instances "Instance menu"
[Se]: https://help.figma.com/hc/en-us/articles/360038665754-Detach-an-instance-from-the-component "Effects of detachment"
[Sf]: https://help.figma.com/hc/en-us/articles/360056440594-Create-and-use-variants "Combining, adding, organizing and managing variants"
[Sg]: https://help.figma.com/hc/en-us/articles/5579474826519-Explore-component-properties "Boolean properties, preferred instances, defaults, exposure and detaching"
[Sh]: https://help.figma.com/hc/en-us/articles/8883757553943-Edit-instances-with-component-properties "Configure properties"
[Si]: https://help.figma.com/hc/en-us/articles/38231200344599-Create-and-use-slots-to-build-flexible-components-in-Figma-Design "Creating slots, layer limits, content and reset"
[Sj]: https://help.figma.com/hc/en-us/articles/360038746534-Create-and-edit-styles "Create styles from an existing object"
[Sk]: https://help.figma.com/hc/en-us/articles/360039820134-Manage-and-share-styles "Grouping, editing and duplicating styles"
[Sl]: https://help.figma.com/hc/en-us/articles/360040316193-Apply-styles-to-layers-and-objects "Apply styles, colour picker and detach"
[Sm]: https://help.figma.com/hc/en-us/articles/15145852043927-Create-and-manage-variables-and-collections "Variable creation, aliases, scope, code syntax, search and collections"
[Sn]: https://help.figma.com/hc/en-us/articles/15343107263511-Apply-variables-to-designs "Gradient stops, numeric fields, styles, text and visibility"
[So]: https://help.figma.com/hc/en-us/articles/15343816063383-Modes-for-variables "Mode creation, default, switching, import, export and variant instances"
[Sp]: https://help.figma.com/hc/en-us/articles/360025508373-Publish-a-library "Publication, asset visibility, audience and updates"
[Sq]: https://help.figma.com/hc/en-us/articles/360039234193-Review-and-accept-library-updates "Single-instance updates and visual comparison"
[Sr]: https://help.figma.com/hc/en-us/articles/1500008731201-Add-or-remove-a-library-from-a-design-file "Adding and removing libraries"
[Ss]: https://help.figma.com/hc/en-us/articles/4404848314647-Move-published-components "Identity changes and consumer adoption"
[St]: https://help.figma.com/hc/en-us/articles/4404856784663-Swap-libraries "Missing libraries, unmatched assets and overrides"
[Su]: https://help.figma.com/hc/en-us/articles/360038665934-Edit-main-components "Updating and locating main components"
[Sv]: https://help.figma.com/hc/en-us/articles/360039957034-Create-and-apply-text-styles "Create text styles from a layer"
[Wa]: https://help.figma.com/hc/en-us/articles/4410047809431-Use-widgets-in-files "Access, insertion, removal, version history and undo"
[Wb]: https://help.figma.com/hc/en-us/articles/17882120337815-Request-approval-to-use-a-widget-or-plugin "Approval requests and refusals"
[Wc]: https://help.figma.com/hc/en-us/articles/9359912208663-Run-voting-sessions-in-FigJam "Set up, cast, end and review votes"
[Wd]: https://help.figma.com/hc/en-us/articles/4402269549591-Stay-on-track-with-the-timer-in-FigJam "Timer controls and expiry"
[We]: https://help.figma.com/hc/en-us/articles/1500004414542-Create-diagrams-and-flows-with-connectors-in-FigJam "Create, move and customize connectors"
[Wf]: https://help.figma.com/hc/en-us/articles/14942424871575-Create-your-first-meeting-board-in-FigJam "Roll call, reusable sections and team templates"
[Wg]: https://help.figma.com/hc/en-us/articles/360061900153-Asana-and-Figma "Projects, tasks, notes and sync in the widget"
[Wh]: https://help.figma.com/hc/en-us/articles/4407533721239-Import-spreadsheet-data-images-and-designs-to-FigJam "CSV, cell conversion and cross-file paste"
[Wi]: https://help.figma.com/hc/en-us/articles/12583849250199-Tables-in-FigJam "Cell merges, row order and size"
[Wj]: https://help.figma.com/hc/en-us/articles/1500007927941-Import-and-export-with-FigJam "Export the board and data"
