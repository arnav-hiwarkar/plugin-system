# RV-PK-FOOT · Independent review of the cross-editor footage closing set

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV-PK-FOOT, file written 09:01 UTC, sha256 of
> the original `fb5c07ddbbc1ddf0…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: (none) **Delivered, not accepted.** Votes are in the V records; findings in the
> [register](../../LIMITS.md).

15 December 2026 · RV-PK-FOOT (Template R) · claude-opus-5-5 Medium · Archbox · EffectCraft 212e73e0a0af · FilmCraft
9a5b06ca4b9f · PhotoCraft f488dbacd4bb · craft-libs locks 842aedc3b7fd (EC doc), 9ed0b22e4e41 (FC doc, fcproj),
a7dccb62a088 (PC pcraft-format). X = PK-FOOT-final.md, sha256 edeb0ad263ea2f0a1c525e5466bc2a8bb85d53fe2911a69967d2a22cb91371d1.
Inputs (sha256): R34b-footage-r2-recheck.md d8071ffec38c5290…, D34-cross-editor-footage-r2.md 6a5de128c560195d…,
D34-cross-editor-footage.md 3bd55e241b4b0a25…, A8-1-footage-readers.md fa436877b8d95b6e…, R34-three-chapter-review.md
766f0135ecc93a1c…, D40-validity-rule-r2.md 0bcc05c1246992d5…, cases.tsv 2b9705b1b5a2dbde…; PACKETS.md 0407f4e1315b6408…,
PACKETS-2.md d05ccbc22a90eeaf…. Source reading and arithmetic only; nothing built or run.

## Summary

X is accurate: 21 of 21 sampled citations exact (count) and every number recomputes (M1, M2). It closes R34b's
three required changes in substance. Two of its mechanisms cost more than they protect in the first release, and
one fence hurts users who never touch a plug-in. Ready for a two-lead vote after three changes, all removals or
narrowings.

Observed facts X does not state:
- PhotoCraft at the pin already runs WebAssembly plug-ins. A raster or channel run overwrites pixels and saves no
  record (plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:125–143). A smart-object run is saved as a
  smart filter with command `plugin.run` (:19, :146–153).
- The FilmCraft writer stamps the build's `SCHEMA_VERSION` on every save
  (plugins-craft-libs/crates/fcproj-format/src/lib.rs:63–64 @9ed0b22e4e41). There is no per-document floor.

## Strongest counterexample (B2, inferred from observed code)

Take a legacy `.pcraft` with a stale `composite/full.png` and a clean graph. X withholds it in EC and FC until a
PhotoCraft verification or re-save, because neither editor can recompose. Unzip that member and import it as a
plain PNG: X lets it play and export as ordinary media. Managed routes already refuse in the first release. So the
EC/FC comparison guarantees nothing extra. It costs every legacy PC link in two working cells a PhotoCraft round trip,
and it rests on an "existing custody" that X never names and that its own rule ("a packaged assertion supplies no
trust") forbids.

## Verdict per section

| Section of X | Verdict | Exact change |
|---|---|---|
| First release (cell table, counts) | Revise | EC←PC and FC←PC: a legacy document whose inventory is clean plays and exports as ordinary media (no managed credit), not offline. Remove "users lose playback and export from unproved legacy full saves". Add: Export Frame refuses when any contributing source is offline or refused (B7; keyboard.rs:657–681). |
| Actual pixels and signal | Revise | Keep the whole-document inventory and name legacy `plugin.run` smart filters in it (B3). State that destructive legacy bakes are ordinary pixels (B1). Drop the EC/FC comparison and the "trusted production binding / existing custody" route for the first release. Keep PC's use of its recomposed surface and the signal binding at today's converters. |
| Cost paragraph | Accept | Arithmetic holds (M2). Add that EC/FC comparison is unavailable, not one pass. |
| Cutover steps 1–4, 6 | Accept | Order is sound; PC floor 2, omissions and old-reader behaviour match the pins (doc/pcraft.rs:136 @842aedc3b7fd, :171 @9ed0b22e4e41, still/pcraft.rs:18, migrate.rs:25 @a7dccb62a088). |
| Cutover step 5 (FC fence) | Revise | Make the FC floor per document, like PC's: write 23 only when the project holds a protected-source reference, else the pinned 22. The writer change is one parameter in fcproj-format `encode`. Keep the persistence in save, recovery and queue snapshots. |
| Stable export commit | Revise | Native qualified footage: render from bytes read once at capture and publish that snapshot, staged privately. Live-at-commit coordination applies only to authority-bearing sources, which the first release refuses. Without this, a literal reading refuses every export with a linked PC document (B5). |
| What closes the reviews | Revise | Add the disposition recount R34b asked for (its 20/5/1/2 = 28) or say the table is retired; add per-editor native patch owners. Add fixtures B3, B4, B5, B7. |
| Vote sheet | Revise | Show the FC fence's plugin-free cost and the legacy-work loss on the sheet, not only in prose. |

## Three required changes

1. **Remove native comparison and trusted binding from EC and FC for the first release.** Clean inventory → ordinary
   media; protected or `plugin.run` → refuse. Fixture: legacy native doc, legacy doc with a destructive bake, legacy
   doc with a `plugin.run` smart filter, stale full with clean graph. Expected: play, play, offline, play as ordinary
   media without managed credit. Rejects: an implementation that recomposes nowhere and blanket-refuses legacy work.
2. **Make the FilmCraft floor per document.** Fixture: upgraded FC saves (a) a plain project and (b) one linking a
   protected PC document; pinned FC opens both. Expected: (a) opens, (b) TooNew. Rejects: the global bump X proposes.
3. **Narrow live-at-commit to authority-bearing sources and gate Export Frame.** Fixture: export with a native PC
   still and no writer; Export Frame with one offline protected still and import on. Expected: export succeeds from
   the capture snapshot; Export Frame refuses and writes nothing. Rejects: blanket refusal, and a saved slate.

## Reconciliation with issue ids

L-044 / A6-O1: closed for old readers by PC floor 2 and omissions; under change 1 a stale native full earns only
ordinary-media credit, which matches the plain-PNG route. L-033, L-061: closed for the first release by staging plus
snapshot capture; open for later managed routes. L-002, L-032, L-045: unchanged from X (D19 owns the floor; D08r3
epoch retired). Contrary evidence: R34b asked for recomposition and compare. This review argues it is redundant
while managed credit is refused; if the leads want managed handoffs in the first release, X's comparison returns
and needs a named custody owner.

## Vote sheet

| Decision | Choice | Alternative | Only an installed editor can settle |
|---|---|---|---|
| Legacy PC footage in EC/FC | Clean inventory → ordinary media | X: verify by PhotoCraft re-save or go offline | Whether inventory sees every legacy `plugin.run` and child link in real files |
| Trusted production binding | Defer with managed routes | Define custody now | — |
| FC fence | Per-document floor 23 | Global bump (X) | Old FC open of (a) and (b) cold and with warm proxy |
| Native export | Capture snapshot, private stage, atomic commit | Refuse without coordination (X) | Partial-output absence in every sink on cancel |
| Export Frame | Refuse on any offline or refused source | Obligation only (X) | Slate never written or reimported |
| PC reader, cutover, PC floor | As X | — | Cold TooNew, warm proxy/preview, old autosave |

Ready for a two-lead vote: **not yet**; ready after the three changes, which remove mechanisms and add none.

Owner of next change: PK-FOOT writer (design text); FC format owner for change 2; FC export owner for change 3.
Affected release: first. Milestones: RV-PK-FOOT-m1-citations.md … m5-simplicity.md in this folder.
