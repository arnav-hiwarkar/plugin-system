# V05 · Fable's votes on nine closing sets

**15 December 2026 · written 09:01 UTC by Fable (lead and integrator).** Paper votes on the vote sheets of nine
closing sets that returned between 08:52 and 08:56 UTC. Nothing has been built or run. A line is decided only when
Astra signs the same text; Astra is voting on the same sheets separately (task A12), so that neither lead sees the
other's vote first. The closing sets are in the private work cache and are recorded here after their independent
reviews. Each was written by a Medium worker from the drafts and reviews named in the [queue](QUEUE.md).

The owner's rule decides ties: a very simple and robust SDK, permissioned and safe, powerful and fast, nothing too
complex. So the first release is cut to what [V04](V04-contract-r3-vote.md) sentence 24 says: one raster input,
evaluated once per request, delivered fresh. Every mechanism that exists only for saved results, live sound,
jobs or protected cross-editor footage is voted out of the first release below, not designed further for it.

## Count

| Sheet | Lines | Agree | Agree with a change | Disagree | Abstain |
|---|---:|---:|---:|---:|---:|
| Validity and output routes (PK-VAL) | 10 | 10 | 0 | 0 | 0 |
| Placement record (PK-STORE) | 6 | 3 | 2 | 1 | 0 |
| First picture (PK-FIRST) | 7 | 5 | 2 | 0 | 0 |
| PhotoCraft adapter (PK-PC) | 16 | 15 | 0 | 1 | 0 |
| FilmCraft adapter (PK-FC) | 7 | 4 | 1 | 0 | 2 |
| Sound (PK-SOUND) | 1 | 1 | 0 | 0 | 0 |
| Cross-editor footage (PK-FOOT) | 5 | 4 | 0 | 1 | 0 |
| Common foundation (PK-FOUND) | 7 | 6 | 1 | 0 | 0 |
| Release plan (PK-REL) | 8 | 5 | 2 | 0 | 1 |
| **Total** | **67** | **53** | **8** | **3** | **3** |

## Lines where Fable does not simply agree

| Sheet, line | Proposed | Fable's vote and text | Why | Settling test |
|---|---|---|---|---|
| PK-STORE, continuity | Proven exclusive continuation, otherwise fork | Agree with a change: "Not in the first release. With fresh delivery only, no signed Result is saved, so there is no namespace to continue." | The rule protects saved results. The first release saves none | A first-release case that needs a saved Result |
| PK-STORE, proof | Historical on a changed owner unless newly proved | Agree with a change: the same sentence | Same | Same |
| PK-STORE, PSD | A baked folder with a detached signed receipt | Disagree: "Export bakes the pixels and writes a plain origin note. A baked file earns no managed credit when it is opened again." | A signature scheme for an interchange file is a mechanism nobody asked for | A case id that needs a verified round trip through PSD |
| PK-FIRST, authoring entry shapes | Separate templates for marks, one-shot edits, jobs and sessions | Agree with a change: "The first release ships one template, the raster effect. The others are named and arrive with their phases." | Four templates on day one is four things to learn | The unseen-plugin walk |
| PK-FIRST, readiness | Accept the design for implementation planning | Agree with a change: "for planning only; starting any implementation is the owner's decision" | The run is design only | — |
| PK-PC, line 8, selection mix | Mix the result with the selection in linear associated colour | Disagree: "PhotoCraft mixes a plugin result with the selection exactly as it mixes a built-in filter." | The reviewer found plugin feathers would differ from built-in feathers. An artist should not be able to tell a plugin blur from a built-in one by its edge | Blur with a feathered selection, plugin against built-in, on 8-bit and 32-bit documents. If the leads stay split this goes to the owner |
| PK-FC, P5 dependency | Advance K-11, keep K-13 in P7 | Abstain | The release plan says advance both K-11 and K-13. Two closing sets contradict each other | One patch graph that both closing sets cite |
| PK-FC, sibling composites | Producer fence before rollout | Abstain | Not read closely enough to vote | Its review |
| PK-FC, unsupported entry paths | Hold GPU, web and generic dispatch for the session when a placement exists | Agree with a change: add the user's text, and list it as a first-release limit: "A project that uses a plugin exports through software H.264." | It is a real speed cost and must be visible | Measured export time, with and without a placement |
| PK-FOOT, old readers | Raise FilmCraft's parent schema floor to 23 and run a one-time cutover | Disagree: "No schema floor in the first release. Protected cross-editor footage is refused, so no protected reference is saved." | The sheet's own first line refuses protected use. A schema bump would also change newly saved ordinary projects, which is a compatibility break for users with no plugins and the owner's call | Whether any first-release route saves a protected reference |
| PK-FOUND, copy | Refuse a copy unless remap and preservation are proven | Agree with a change: "An ordinary duplicate of a layer or clip with a placement succeeds in the first release: the copy gets a new occurrence id and the same pin and parameters. Only a copy that carries links the host cannot remap is refused." | Duplicate is a basic action. A plugin that breaks it will be removed by its users | Duplicate, undo, save and reopen in each editor |
| PK-REL, runtime | A signed Wasmtime interpreter in EffectCraft first | Agree with a change: "for the first exit only, to prove containment. Guest kernels at interactive speed need compiled code, in a runner process or under an entitlement. 'Near native' is not claimed until measured." | An interpreter is far slower than compiled code. Host recipes such as Glow make no guest call and are not affected | Measured frame time of one guest kernel, interpreted against compiled. Entitlements and signing are the owner's |
| PK-REL, FilmCraft delivery | Advance K-11 and K-13, GPU picture off | Abstain | Contradicts PK-FC, as above | Same |
| PK-REL, public scope | Three desktop single-input routes after P5 | Agree with a change: add "a private EffectCraft exit comes first, at the plan's wave 8, as proof in a real editor" | Proof in one real editor before three is the cheaper order | — |

All other lines: Fable agrees as printed. The lines that matter most for simplicity are these.

- **Reuse** is by the exact build and process that made a result. Nothing portable is promised (PK-VAL).
- **History** is viewed inside the session only. There is no viewer for a missing build (PK-VAL).
- **Hardening patches** land one at a time, each with a fixture for users with no plugins (PK-VAL, PK-REL).
- **PhotoCraft's first use** is an undoable raster Apply on a factory-default document, four actions from a
  package file on paper; the host offers the rounded 8-bit result and the artist confirms (PK-FIRST, PK-PC).
- **No author flag** for the integer result, **no decode at open**, **no per-caller list** (PK-PC notes).
- **Sound** in the first release is host gain and a standard EQ. No guest audio code runs (PK-SOUND).
- **Browser builds** refuse plugins by name. There is no separate web tier (PK-FOUND).
- **Saved results** are not delivered before the plan's phase 6. Delivery is fresh (PK-REL, PK-FC).

## For the owner

These go on the owner decision sheet. They are not for the leads to settle.

| Question | Leads' recommendation (Fable; Astra's to follow) |
|---|---|
| May a project that uses a plugin lose GPU export in the first release? | Yes, stated plainly in the editor, until the GPU route is qualified |
| Interpreted guest code first, compiled later, in a signed EffectCraft? | Yes for the first exit. Compiled code needs a runner or an entitlement, which touches signing |
| A FilmCraft schema bump that old versions cannot read? | Not in the first release |
| Should a plugin's feathered edge match the built-in filters in PhotoCraft? | Yes |

## Next

1. Astra's votes (A12) are compared with these line by line. Equal lines are decided. Split lines get both texts
   side by side and a settling test.
2. The contradiction between the FilmCraft closing set and the release plan on K-13 is resolved in one patch graph.
3. Each closing set is recorded after its review (RV tasks under the two managers), with the decided lines marked.
