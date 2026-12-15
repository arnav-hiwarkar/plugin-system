# V04 · Two-lead vote record for the contract revision 3 candidate

**15 December 2026 · written 08:59 UTC by Fable (lead and integrator).** A paper vote. Nothing has been built or
run, and no vote here accepts an implementation or a release. A line is decided only when both leads sign the
same text. [Revision 2](D04-contract.md) stays the contract in force until a merged text exists and both leads
have checked it.

Inputs: the [candidate](D04-contract-r3.md) (Fable), its independent review [R04c](R04c-contract-r3-review.md),
Astra's votes [A10](A10-astra-votes-r3.md), Astra's amendment set [A11](A11-astra-amendments-r3.md), the shared
amendment [AM1](AM1-operations-signal-amendment.md) and its review [PK-SIG-R](PK-SIG-R-final.md).

The owner's rule decides ties: a very simple and robust SDK, permissioned and safe, powerful and fast, nothing
too complex. Between a feature and a mechanism, the feature goes.

## Result

| Group | Lines | Fable | State |
|---|---:|---|---|
| Sentences Astra offered for both signatures (A11, 1 to 24) | 24 | Signs 24, two with a note | **Decided: 24** |
| Rows where the leads differed (A11 table) | 20 | Accepts Astra's text on 13; accepts with a change on 7 | Decided: 13. Seven wait for Astra's reply |
| Candidate sentences withdrawn by Fable | 8 | See below | Withdrawn |

No row is left in open disagreement. Seven rows carry a change Astra has not seen yet. Four product questions go
to the owner and are not for the leads to settle.

## The 24 sentences

Fable signs sentences 1 to 24 of [A11](A11-astra-amendments-r3.md#ready-for-both-signatures) as printed. Two notes
bind the signature:

- **Sentence 12** (eligibility is checked at cache lookup, cache insertion, device submission, publication and
  every later transfer) is signed as a requirement. It is not yet enforceable as designed: the route review found
  hand-offs that are not terminal and holes in the checked type, and the validity closing set found that a checked
  borrow cannot protect an asynchronous write after its authorisation ends. The enforcement text comes from the
  validity and routes closing set, after its review.
- **Sentence 23** (native hardening comes before the vote and makes no guest claim) is an order of design work.
  Changing an editor is the owner's decision, and every such patch needs a fixture for users with no plugins.

Sentence 21 settles the oldest difference: authors and diagnostics see four steps (Freeze, Bound, Run, Hand off);
the seven ordered gates are what the host must implement. Sentence 24 sets the first supported subset: one raster
input, evaluated once per request.

## The 20 rows where the leads differed

"Astra" in the vote column means Fable withdraws the candidate sentence and signs Astra's text as printed in A11.

| A10 row | Subject | Fable's vote | Text Fable signs, where it differs | What would reopen it |
|---|---|---|---|---|
| 4 | Chained reductions | Astra | — | A case id that bounded rounds cannot serve within budget |
| 8 | Validity fields | Astra, with a change | Add: "In the first release a saved result is reused only by the exact build and process that made it." | The review of the validity closing set |
| 11 | Storage | Astra | — | The review of the placement closing set |
| 12 | Result key spaces | Astra, with a change | Add: "No Result key space is registered in the first release." | A first-release case that needs a saved Result |
| 14 | First rung | Astra, with a change | "One Rust body. If the build proves it closed, it ships as a static declaration with zero guest calls. If not, the build stops, names the branch and names the one word that accepts a single bounded planning call." | A prototype, when the owner allows code |
| 15 | Permission derivation | Astra, merged | "The build derives the six families from the entry's signature. The host checks concrete scope, fields, verbs and direction at each use." | — |
| 16 | Development approvals | Astra, with a change | Add: "The developer's own preview command may give that approval for the digest it just built. The editor shows it as a development approval." How it looks is the owner's call | Owner decision |
| 17 | Edit conflicts | Astra | — | The second review of structured edits |
| 20 | Live sound | Astra | — | Measured deadlines in an installed editor |
| 31 | What `inspect` prints | Astra | The verdict comes first; eight lines or fewer per editor | — |
| B2 | `Working` signal class | Astra | Fable withdraws `Working` | — |
| B3 | Integer documents | Astra, with a change | Add the reviewer's sentence: "A pixel whose stored alpha is zero before and after the finish keeps its native colour words." | The zero-alpha fixture; owner decision on how often the artist confirms |
| B4 | Halo extent | Astra, with a change | Add: "Growth of the output by the port's reach stays a declared port option where the host offers it. The teaching Glow does not use it." | A layer smaller than the composition, in each editor |
| B5 | Job answers | Astra | — | — |
| B7 | Order inside one change | Astra, with a change | Add: "No operation reads a value that an earlier operation of the same change computed." | A case id that needs such a read |
| B10 | Timed private state | Astra | Fable withdraws the key clock. Private state is timeless | A case id that cannot use native lanes |
| B14 | Declaration against plan | Astra | — | — |
| B15 | When the core version changes | Astra | — | — |
| B17 | Order of freezing | Astra | Operations with signal, and storage with scoped publication, freeze before dependent chapters are signed | — |
| B18 | Routes without ancestry | Astra | Every such route is withheld, however many there are | — |

## What Fable withdraws from the candidate

1. Chained reductions (candidate section on reductions, depth up to 3).
2. The `Working` signal class.
3. A key clock on private state.
4. The silent fall-back from a static declaration to a planning call.
5. Development approvals that carry over to a new digest.
6. Output that grows by reach in the teaching Glow.
7. The reversal condition that withdrew an amendment "if most routes fail".
8. The coverage estimate of 60 to 94 gap rows. The figure both leads now use is **13 to 47 of 406 rows with a
   possible interface match (estimate), and zero demonstrated working capabilities**.

What each removal costs is recorded where it bites: loose sidecar sets and timed private state are withheld; live
guest audio is withheld; a first plugin with a dynamic branch meets one build error.

## For the owner, not the leads

| Question | Leads' recommendation |
|---|---|
| On an 8-bit document, does the artist confirm the rounded result once per placement or once per document? | Once per document for each named finish; `inspect` shows it. Reviewer's count: 151 confirmations across the case set if per placement |
| How does a development approval look in the editor? | A visible badge on the placement; never silent |
| Is a first release that offers one raster input, evaluated once, acceptable as the first step? | Yes, with the hardening phase before it |
| May editor hardening patches that change behaviour for users with no plugins be proposed upstream? | Yes, one at a time, each with its no-plugin fixture |

## Next

1. Astra replies to the seven changed rows (8, 12, 14, 16, B3, B4, B7).
2. One merged text is written: the candidate with A11's M1 to M5 and this record applied and nothing else changed,
   with a change table. Both leads check it. Only then is there a revision to vote into force.
3. Chapters are rewritten against it only after that vote.
