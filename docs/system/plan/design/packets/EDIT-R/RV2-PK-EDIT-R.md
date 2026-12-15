# RV2-PK-EDIT-R · Independent review of the structured-edits closing revision

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV2-PK-EDIT-R, file written 09:07 UTC, sha256 of
> the original `21c03e386aeeb3ed…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 09:07 RV2-PK-EDIT-R · w5/RV2-PK-EDIT-R/RV2-PK-EDIT-R-final.md · 21c03e386aeeb3ed ·
> THREAD STOPPED (D44). Residual: D19 and D44 must advance the shared history stamp on every effective restore,
> including EC history jumps by ID or index that bypass undo/redo handlers and branch jumps; keep it when the user
> selects the current node; add both to F2. F8: one-byte refusal measured against total charged memory (402,653,184 B
> output tiles under 805,306,368 B four-layer ceiling). Ledger 75/52/22/10/43 reproduced; PC057 C conditional.
> **Delivered, not accepted.** Votes are in the V records; findings in the [register](../../LIMITS.md).

15 December 2026 · RV2-PK-EDIT-R · gpt-6.2-sol Medium · Archbox · review.
Editor pins EC 212e73e0a0af, FC 9a5b06ca4b9f, PC f488dbacd4bb. Committed home context 1ac31f9.
Source reading and arithmetic only; nothing built or run.

|Input|SHA-256|
|---|---|
|pk/PACKETS.md|0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445|
|w5/PK-EDIT-R-r2/PK-EDIT-R-r2-final.md (X)|b082e4eb43907990a277ea4d9c52804828e1714b10a3348abbc0bc976428875b|
|w5/PK-EDIT-R/PK-EDIT-R-final.md|84b5b9f112bc0c58b5cedd2515b70d00bed8e09391c21df307fddec431c59a4c|
|cur/D44-structured-edits-r2.md|d6d5fed181583aeae85f548af71c34e0b3f574f5ef280ce7c3cb152c1bdcb5f7|
|cur/D19-placement-record-r4.md|6fe497455e65bde3fac6bd58b9fa0ab4638fe0f145f5499924dc1c2e296ef565|
|cur/R44-structured-edits-review.md|ef5e594c89bb79077d0d2c762d495e78d8f2163ffafdb37527098d4384002b95|
|cur/GAP1-capability-packages.md|c3912eeaabfefd331ddc4876e5089dcb8a8154a46f1a93c644c5befc2a87e00e|
|cur/cases.tsv|2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23|
|w5/XAE/XAE.tsv|4aa570a4723f70d5fb96ae6de0ddc57e8ea63fa8d2411837d0cb8260b2dc35f9|
|w5/XPR/XPR.tsv|76aa80ae6a807cdf00732b805cad165f28f7842b961f28bc13fe3fb8ee529c5a|
|w5/XPS/XPS.tsv|0100f8b7f0e6e48133033746ff641dc1fe47970f16507678301ae678e92f9e13|
|cur/D15-stroke-protocol-r3.md|079ac325efdbbdd868987a42399cb18c871e5ac7330bfe83472b07546488de2c|
|.projectash/design-worker-1215.md|335546c4730634d9ef5570a7f9945d772928069b627fc29673681c2f59e0b3d0|

X is PK-EDIT-R-r2-final.md. Counts describe paper routes in Release 1. Findings below distinguish source facts
from expected design outcomes. Owners are the D19/D44 editors, D04 integrators and the three host adapters.

|X section|Verdict and required disposition|
|---|---|
|1. Revision vocabulary|Accept. Freeze scoped operation evidence on the original checked revision and build the whole candidate on the current checked head. Discard any superseded candidate. A consumed Result advances its dependency stamp. Carry both vocabularies in the same D04 amendment.|
|2. History and scopes|Revise. Define the shared stamp trigger as any state-changing history restore, including branch/tree jumps by ID or index, plus whole-document replacement and external invalidation. Put the rule in D19 and D44 and leave no-op navigation unstamped. Keep the four scoped kinds and restricted scopes.|
|3. Ceilings, replacement and refusal|Accept the design. Label F8's 402,653,184 bytes as output tiles and separately as available overhead at the full cap. Show 805,306,368 total accepted and 805,306,369 refused, or refusal with host cap 805,306,367. Cite the native tile formula separately from the proposed checked arithmetic. Preserve F11 offline, clamp and unauthorized-member controls alongside the new metadata checks.|
|Row ledger|Accept. Independently reproduced 300 case IDs, 75 assigned, 52 surviving, 22 routed, 10 extra native and 43 gaps. PC057 C is conditional on one configured direct invocation. If Actions are required, there are 9 native and 44 gaps.|
|Replay outcomes|Revise F2. Add ID/index history navigation crossing an unrelated edit with an unchanged owner witness and a current-node control. All other paper outcomes reviewed are consistent with the cited rules.|
|Handoff and vote sheet|Revise the history decision to cover all effective restores. The existing typed marker entry still takes three source lines and adds no author-side choices. Keep conditional row credit and all installed qualification gates.|

The previous review's three requirements replay as **closed**, **open**, and **closed in words only** respectively.
The deciding counterexample is EffectCraft's same-admission history jump. ID/index navigation bypasses undo/redo
in plugins-effectcraft/crates/engine/src/cmd/edit.rs:1081–1099 and swaps the project and branches directly
in plugins-effectcraft/crates/engine/src/history.rs:354–368. At :283–288 a request for the current node returns
without swapping. If the adapter only hooks the events named in X:51–53, a pending owner tracker can pass after
jumping across an unrelated edit even though the policy requires refusal across any history move. Under the
amended rule the tracker refuses after an effective jump and can land after a current-node request.
The other three break attempts refuse on insertion-gap ABA, an unauthorized FilmCraft mate with Linked
Selection off, and independently over-budget nested expansion after normalization.

The leads can retain the shared history stamp and its deliberate cost of discarding pending jobs on history
moves. The branch-jump requirement adds no stamp kind. The adapter owners still owe complete writer coverage,
authority and cancellation races, F8 peak retained bytes, F11 durable metadata and offsets, and the direct PC057 C
check before enabling Release 1 profiles. No save or runtime result was established.

Residual for the leads: require one shared stamp update on every effective history restore in D19 and D44,
explicitly cover EC history-tree jumps, preserve current-node no-ops, and add the F2 jump and no-op controls.
