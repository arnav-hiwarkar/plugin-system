# Can another editor use this design?

15 December 2026 · Review method and source checks against home `931edee`. These are design tests. No adapter ran.
Use for SU1 and before freezing D04 or assigning release promises in D11. Keep decisions in the relevant design
chapter, issues and opportunities in [LIMITS](LIMITS.md), assignments in [QUEUE](QUEUE.md).

## Start with an artist outcome

Take a real workflow from [the case list](cases.tsv). Trace it through author code, host offer, placement, preview,
edit, undo, reopen, export and recovery where applicable. Identify every route that bypasses the proposed change.
Repeat with a second editor and one fundamentally different medium. Mark each step supported on paper, requiring
native work, unsupported, or unknown. Record measured support separately. A menu entry proves only discovery.

| Proposed home | What belongs there | Evidence required for the boundary |
|---|---|---|
| Common kit | Package and version resolution, permission checks, resource accounting, cancellation, lifetime of borrowed resources, validation dispatch and one terminal outcome per request | The invariant has the same meaning in different media. A host can omit a family without carrying its data model or worker costs. |
| Optional family contract | Typed inputs, outputs, units, identity, valid operations, bounds, validation and failure behavior for e.g. raster tiles, audio blocks or structured edits | Compare two real consumers. If semantics differ, isolate the common subset or keep a namespaced operation local until qualified. A family need not be a new crate. |
| App adapter | Translate host identities, clocks, UI intent and actual consumer routes. Offer only the combinations the native engine can honor. | Show the native entry and return path, including rejection. Duplicating grant logic, a scheduler or the editor's document model here is a design smell. |
| Native editor | Own source truth, undo, protection, change ordering, rendering and playback deadlines, persistence, recovery and any missing primitives | Show the exact symbols that must change, an independent host regression test, a migration and rollback plan. Expose missing functionality explicitly. |

For generic UI or platform services shared across apps, check existing craft-libs facilities at **each resolved pin**.
Keep plugin policy in the kit and avoid a reverse dependency. Compare the smallest local change to extraction.
Count shared code, generated bindings, adapter code, native changes, removed legacy code and ongoing tests
separately. The [old adapter estimates](../../adapter.md#11-the-22-apps) cannot establish actual cost.

## Challenge the common lifecycle

At `931edee`, [D04 §1](D04-contract.md#1-two-kinds-of-request-one-life-cycle) admits sample renders and edits,
but capture names a region, resolution names a decoded picture, admission can wait or shrink tiles and checking
requires tile coverage. Try to validate a protected text replacement or an audio block literally against that table.
The table leaves the non-image checks unspecified. This is a contract ambiguity in a draft.

Test the narrower common guarantee. Freeze authority, consumer identity and the relevant revision. Bound inputs
and work before use. Validate the typed result and recheck eligibility at handoff. End once, including on failure.
Ask each family what constitutes a complete result, when work may wait and who owns the final handoff.
An audio deadline, a private preview and an undoable change can have different answers. Reject a design that
requires dummy tiles, simulated document edits or calling back into an editor from its real-time audio path.

| Source observation at the Mac revision | Independent challenge for the reviewer |
|---|---|
| SoundCraft `5497ed5a0b3b`, `crates/playback/src/callback.rs:674,1256` handles a render quantum and prepares instances across rate changes | Change rate while looping. Preflight off the callback. Show how stale blocks expire, bound the queue, specify underrun behavior and verify no new waits or allocations on the callback. |
| VectorCraft `c1f389a794fb`, `crates/engine/src/session/edit.rs:160` edits document and selection. `crates/svg/src/lib.rs:458,465` offers different export results | Edit two paths, undo selection and geometry together, then export with linked content. Account for warnings and loss of editability. A raster preview cannot prove editable export. |
| WordCraft `26fd9123a6e3`, `crates/doc/src/position.rs:60` locates a position by story, path and offset. `crates/engine/src/cmd/protect.rs:445` checks protected content | Insert a sibling while a replacement is pending. Require a native position check and protection check. Refuse an ambiguous target without partial edits. Read-only study. |
| AniCraft `3466648aa806`, `crates/doc/src/lib.rs:568` maps local frames by loop mode. `crates/doc/src/eval.rs:358` evaluates shown elements | Address two occurrences showing the same local frame. Edit one, seek, undo and export. Compare selected occurrence, shared definition and cached results. |

### Proposed fourth-host exercise

1. Carry one unchanged, versioned color operation through EffectCraft, FilmCraft and PhotoCraft for a declared
   common color space, alpha convention and region. Supply the same input and acceptance tolerance. Compare
   preview and final output with native equivalents. Enumerate unsupported combinations explicitly.
2. In AniCraft, offer that operation only at a qualified raster stage. The adapter maps the evaluated occurrence
   and time to the input. The editor must retain occurrence-specific placement, invalidate affected frames and
   use the same stage on export. Identify missing native hooks before promising support. A saved placement that
   targets one instance must leave its sibling untouched after reopening. No loop modes in the common kit.
3. Remove the export hook, change the saved version, deny permission, then cancel at handoff in separate trials.
   Also combine two individually offered features whose joint resource demand exceeds the budget. State what the
   artist sees, what stays unchanged and when work can resume. A success in one route cannot qualify another.
4. Show the minimal fourth-host patch by file and dependency, including any shared change. If it needs a branch
   on the app name in common code, explain which missing contract caused it. Compare the smaller alternative.
   Repeat the design exercise for a non-raster edit so that image reuse cannot stand in for suite coverage.

### Versioning and scale

- Apply [D179](../../decisions.md) to the whole package including optional schemas. Distinguish what a reader
  understands, which combinations a host offers and what the user has granted. Trace an older reader, a missing
  optional feature, an incompatible required operation, a revoked grant and a rollback. Preserve saved pins and
  unknown content. Specify when a refusal, a read-only view or an explicitly chosen alternative is possible.
- For each phase show what an author writes, which parts can be derived, and the minimum editor patch. Repeat
  the [simplicity review](R03-simplification.md) after adding a family. Explain any new concept on the first-use path.
- Compare one instance with many simultaneous instances across documents, interactive work competing with
  export, cancellation under memory pressure, and a cold reopen after upgrade. Specify admission, fairness,
  bounded memory and recovery. Follow [D10](D10-evidence.md) for matched native controls and actual measurements.
  Record misses, copies, peak bytes and latency distributions. Keep paper budgets separate from measured results.
- Have a fresh reviewer trace a different consumer at the same pins. Link evidence to the affected release and
  register ID. Withhold only the unsupported claim and continue on independent capabilities.

## Source refresh evidence

Compared every row of [seams.tsv](../joins/seams.tsv) at home `931edee` with local Mac commits below.
For each row compare the Git blob ID at its recorded repo, revision and path with that same path at the listed
commit using `git --no-lazy-fetch ls-tree -r <rev> -- <path>`. Count rows, including repeated paths.
All 780 paths resolved across 21 hosts. **330 rows point to changed files**, including 55 of 116 in the three
primary editors. Re-read the named symbol and its callers before carrying a claim forward. File changes may be
unrelated and unchanged files may have changed callers. [LoopCraft](../../apps/loopcraft.md) is the 22nd
planned app and has no row in this map. Keep that study separate.

| Host | Compared commit | Changed rows / total | IDs to recheck against the pinned study |
|---|---|---:|---|
| cadcraft | `377ba49718ae` | 8 / 44 | CC-01, CC-07, CC-09, CC-12, CC-15, CC-18, CC-33, CC-38 |
| craft-anything | `d03b11f1a736` | 6 / 31 | CA-02, CA-08, CA-19, CA-25, CA-27, CA-29 |
| deckcraft | `e330d6e5ea50` | 6 / 16 | DK-04, DK-06, DK-10, DK-13–DK-15 |
| gridcraft | `0a7149122223` | 5 / 54 | GC-04, GC-10–GC-11, GC-33, GC-48 |
| mailcraft | `1f3717f70739` | 18 / 44 | MA-01–MA-05, MA-08, MA-11–MA-14, MA-16–MA-17, MA-26, MA-34–MA-36, MA-40, MA-44 |
| notecraft | `930c6b3326ac` | 10 / 42 | NC-04, NC-07, NC-27–NC-28, NC-33–NC-35, NC-39–NC-40, NC-42 |
| pdfcraft | `4c05bfe64d66` | 26 / 32 | PD-01–PD-04, PD-06–PD-07, PD-09–PD-10, PD-12, PD-14–PD-20, PD-22–PD-24, PD-26–PD-32 |
| solidcraft | `aea574c6b61f` | 90 / 122 | SO-01, SO-04–SO-08, SO-13, SO-03, SO-100–SO-114, SO-116–SO-122, SO-15–SO-25, SO-28–SO-31, SO-34–SO-37, SO-39–SO-41, SO-43, SO-46–SO-47, SO-50–SO-54, SO-56, SO-59, SO-61–SO-67, SO-70–SO-76, SO-80, SO-82, SO-85–SO-88, SO-90–SO-94, SO-97–SO-99 |
| stencilcraft | `ccb972a600a2` | 4 / 29 | ST-01, ST-03, ST-09, ST-24 |
| anicraft | `3466648aa806` | 0 / 28 | None |
| designcraft | `90f445eefa6a` | 7 / 35 | DC-06, DC-09, DC-14–DC-16, DC-20–DC-21 |
| effectcraft | `212e73e0a0af` | 6 / 42 | E-10–E-13, E-27, E-29 |
| figcraft | `8d48f538bf07` | 13 / 29 | FG-01, FG-03–FG-04, FG-06, FG-08–FG-10, FG-14, FG-16, FG-24–FG-25, FG-28–FG-29 |
| filmcraft | `9a5b06ca4b9f` | 31 / 46 | F-01–F-02, F-04–F-07, F-11–F-12, F-14, F-16–F-17, F-20, F-22–F-23, F-25–F-28, F-30–F-31, F-33–F-36, F-39–F-44, F-46 |
| lightcraft | `b752b5f0501d` | 14 / 27 | LC-01, LC-03, LC-06–LC-07, LC-09–LC-11, LC-13, LC-16–LC-17, LC-19, LC-23–LC-24, LC-26 |
| materialcraft | `589e1e10fc4d` | 17 / 34 | MC-03–MC-06, MC-10, MC-18–MC-20, MC-24, MC-26–MC-28, MC-30–MC-34 |
| photocraft | `f488dbacd4bb` | 18 / 28 | PC-01, PC-03–PC-06, PC-08–PC-11, PC-13, PC-15–PC-16, PC-20–PC-22, PC-24, PC-26–PC-27 |
| soundcraft | `5497ed5a0b3b` | 8 / 21 | SC-03–SC-04, SC-06–SC-07, SC-14, SC-16, SC-19–SC-20 |
| texturecraft | `8d5f47c70996` | 7 / 26 | TC-06, TC-08, TC-10, TC-12, TC-17–TC-18, TC-20 |
| vectorcraft | `c1f389a794fb` | 20 / 25 | VC-02–VC-10, VC-12, VC-14–VC-20, VC-22–VC-23, VC-25 |
| wordcraft | `26fd9123a6e3` | 16 / 25 | WC-02–WC-03, WC-05, WC-09–WC-16, WC-18, WC-20, WC-22–WC-24 |
