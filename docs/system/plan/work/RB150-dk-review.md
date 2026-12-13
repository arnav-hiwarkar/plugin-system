# RB150 · DeckCraft DK001 round 1 · correctness review

**13 December 2026 UTC (started 22:03, written 22:13) · reviewer RB150 · claude-opus-5-5 high · read only, scratch under `~/.cache/rb150-1213/`.**

Row: `P21-deckcraft-gates/deckcraft.tsv` DK001, hash `55718c645912c780` (printed by `xtask joins docs --hash deckcraft DK001 docs/system/plan/work/P21-deckcraft-gates`). Report: committed `P21-deckcraft-gates/report.md` (commit 122fdf8; no uncommitted change in that folder). DeckCraft source: `git --no-lazy-fetch show 720c81d951b5:<path>` in `work/main/deckcraft`, extracted read-only to `~/.cache/rb150-1213/src`.

## Result

**Reject.** I found four wrong implementations outside what the row declares uncredited. Each passes every case, held clause and null of DK001 in all eight recorded draws (pass probability 1 in the schedule model). Each fails a one-step addition to the schedule in all eight draws.

| # | Wrong implementation | Why the row misses it | Deciding clause it escapes | Fix |
|---|---|---|---|---|
| E1 | Approval guard that only checks that key ID 20 still exists | The refusal column claims "missing **or changed** key after review". C1 only deletes the key. No case moves or edits the key between review and approval | C1 stale case | After review, move key 20 by 2 pt with a native command, then submit the old approval; require refusal and unchanged targets |
| E2 | The brief's hard counterexample: PNG export from a cache keyed by document, slide and revision, with no revision bump when a guest edit touches shapes inside a group | PNG is exported only from package-absent cold copies (bound replay contract: "Cold controls (package-absent, PNG, file, fresh reopen) take real cold dispatches"; C2 "on native control copies built to the oracle"). No clause exports PNG after a guest edit in the same document lifetime | C2, H "whole PNG and native file scope of C2" | In H, export PNG at both scales after each guest T edge and after its Undo and Redo, in the edited session, and compare the first file |
| E3 | Show that resets a slide's trigger state on forward entry only through the loop wrap, and keeps it on an ordinary forward entry | With two slides, A can only be re-entered forward by the wrap. B has no trigger, so an ordinary forward entry to a revealed slide never happens | Show sequence S0–S11 | Give B its own trigger and marker, click it on a B visit, wrap, and require the next plain Right to B to show B's marker hidden |
| E4 | `file.revert` that restores the saved document without a revision bump, with the editor texture keyed by document and revision | X71 asks for every history and reload operation the pin exposes. `file.revert` is one command that jumps back to the saved state and clears both stacks. The bound replay contract calls multi-step history "unavailable" and never issues it | H history | After a save and a guest T edit, issue `file.revert {}` and compare the first canvas delivery and native state |

E1 and E2 are clear escapes. E3 is an escape under amended X70 (the navigation-route axis is neither enumerated nor declared). E4 is borderline: the row's word list includes "multi-step history", which a reader could stretch to cover Revert, but the bound text states the operation does not exist, which is false at the pin. Any one of E1 to E3 is enough to reject.

## How I worked

I read RULES.md, AGENTS.md, the brief, X66 (joins README status row), X67, amended X70 and X71 (README decision log, X71r line 35) and the MX3 checklist. I read the row and the pinned source, and wrote preliminary findings (`~/.cache/rb150-1213/prelim.md`) before opening the report. I then read the report to settle the fixture: loop setting, group frames and which outputs are cold. The bound replay section (from the "Replay contract DK-R1/1" heading to the line before "Result") hashes to `38d73e933d1677d3cebc2b2b988e693a816f4c334c7c60c21511f9a4119f2f59`, the value the row names (measured with `sha256sum`).

## Findings in detail

### E1 · Changed key after review is claimed but never issued

- **Row.** Refusal column: "Missing or changed key after review, or locked selected target". Case C1: "delete only key ID 20 after review, then submit the old approval". Expected: "With a missing or stale key or a locked target, refuse". No case changes the key, and the bound C1 only uses `edit.delete {ids:[20]}`. (source: row text, report.md C1)
- **Wrong guest or host.** The approval guard tests only that a shape with ID 20 exists. Deletion trips it. A key moved after review does not, so the old approval aligns to the stale position (or the new one) and publishes.
- **Measured.** Probe mutant `KeyIdOnlyGuard`: passes the row schedule 8/8 and fails the added step 8/8. The reference refuses the changed key.
- **Not inside a declared residual.** The declared list (unissued pairs, intermediate states, 3-class or adjacency faults, wide or nonsampled values, other geometry, tiling, sub-tolerance errors, multi-step history, complex animation, glyph reflow, in-progress resume) has no refusal-route item, and the refusal column claims the case.

### E2 · No PNG after a grouped guest edit (the hard counterexample)

- **Question in the brief.** Does any clause export after a grouped edit? **No.**
- **Fixture.** Targets 13 and 15 are children of groups 11 and 12 inside root group 10 (bound replay contract). Every guest T edit is therefore a grouped edit.
- **Where PNG appears.** Row C2 compares "static PNG at 1 and 2 px/pt" over the 96 authored states. The bound text builds those states as "native control copies built to the oracle" with the package absent, and its axis table lists PNG among the cold controls. H issues "the C2 product slice for p, including PNG at both scales". The retained sinks with warm walks are only the canvas texture and the audience frame. C1 applies two guest edits and then saves and reopens, with no PNG.
- **Wrong host.** PNG export reads a cache keyed by (document UID, slide ID, revision). The guest command path for edits inside a group publishes without a revision bump. At the pin, `Session::edit` always bumps (`crates/engine/src/lib.rs:813-824`, `st.revision += 1` at 822) and native PNG export renders fresh (report T8), so this is a host mutant. The canvas (slide and master pointers, report T5) and show (document allocation in `Key`, `crates/ui-egui/src/show.rs:112-123`) stay correct, and the native save serializes the live model. Only PNG goes stale.
- **Measured.** Probe mutant `PngCacheNoBumpOnGroupEdit` passes 8/8 and fails 8/8 once PNG is exported after each guest T edge in the same session.
- **Variant.** A cache keyed by (slide ID, revision) with no document identity collides across documents, because every new document starts at revision 1 (`lib.rs:266`). It is caught only if the runner builds the cold copies in one process. The row does not say which, so a runner that follows the row can miss it as well (hypothesis; not modelled separately).

### E3 · Forward re-entry is tested only through the wrap

- **Pin.** `crates/anim/src/show.rs` keeps runs per slide index. `next()` uses `enter_forward` (drops the run) for both the ordinary next slide and the loop wrap, while `prev()` and `goto()` use `enter` (keep the run). Looping needs `loop_until_esc` or kiosk (`looping()`); the bound fixture sets `loop_until_esc=true`.
- **Gap.** Slides are A (trigger 24, marker 25) and B (no trigger). A forward entry into A is always the wrap branch. B has nothing to reveal. So the ordinary forward branch never lands on a slide with revealed state.
- **Wrong host.** Use `enter` instead of `enter_forward` in the ordinary branch only. This is the brief's "preserved on a fresh visit that the host resets", on the route the fixture cannot reach.
- **Measured.** Probe mutant `PreserveOnPlainForward` gives the same 12 show deliveries as the reference in all 8 draws. With a trigger on B, the sequence Start, Right, click B, Right (wrap), Right fails it 8/8. The reference shows B's marker hidden on that last delivery.
- **Not declared.** The navigation axis (ordinary next, wrap next, Back, wrap Back, goto, link actions in `ShowState::follow`, zoom return) is neither enumerated nor declared uncredited in the row. "Complex animation" does not cover a single instant trigger.

### E4 · Revert is a one-command history jump the row never issues

- **History and reload commands at 720c81d951b5** (brief item 3):

| Command | Source | What it does | Issued by DK001? |
|---|---|---|---|
| `edit.undo {}` | `crates/engine/src/cmd/edit.rs:18`, `restore` 47-64, `undo` 66-68 | Pops one snapshot, restores document and selection, `revision += 1` (line 60) | Yes, once per edge, first delivery compared (bound H) |
| `edit.redo {}` | `edit.rs:19`, 69-71 | Same, in reverse | Yes, once per edge; Redo is refused after a fresh T2 |
| `file.revert {}` | `crates/engine/src/cmd/file.rs:74`, 830-836 | Sets the document to `saved_doc`, clears Undo and Redo, `revision += 1` | **No.** The report trace T10 gives it no credit, but that text is outside the bound section. The bound text says multi-step history is unavailable |
| `file.open {path}`, `file.openBytes` | `file.rs:25`, `file.rs:35` | Adopts a document in the same process: new UID, revision 1 (`lib.rs:257-278`) | Only in an empty process; never in the same process |
| `file.recovery.open` | `file.rs:72` | Adopts AutoRecover copies | No; no credit in T10 (unbound) |
| `file.close` | `file.rs:60` | Drops the document | Only as part of empty-process reopen |

  The report's T4 searched for Undo, Redo and History and found no multi-step operation. It missed Revert. Undo of the whole guest command as one step is issued: one T edge moves both targets in one entry, and one `edit.undo` restores both (bound H: "T must change both targets in one entry").
- **Wrong host.** Revert without a revision bump, with the editor texture keyed by revision. Probe mutant `RevertKeepsRevision` passes 8/8 and fails 8/8 after save, guest T1 and revert.
- **Status.** Borderline (see Result). The row should name `file.revert`, same-process reopen and recovery open either as issued or as uncredited by name.

## The brief's other checks

### 1 · Show state

- **Caching per slide ID instead of per visit.** The settled key holds `plays` (clicks per trigger) and the document allocation (`show.rs:112-123`). A host keyed by slide ID alone fails at S2 (blue required). The report's "overwrite the last A image" host fails at S4. Both are caught.
- **Reset on Back or goto.** S8 (Back) and S10 (number then Enter) require the blue marker. Caught.
- **Preserved on a fresh visit.** Caught on the wrap only (S4). The ordinary forward route is E3.
- **Presenter and audience disagreeing.** Not compared. The row says "Compare only the stated editor/settled audience paths, static PNG and native persistence". That declares the presenter view and its next-slide preview (`frames.rs` `PreviewFrame`, keyed by document allocation, slide and size) outside credit. Inside the declared scope.

### 2 · Geometry

- **Group space vs slide space, nested rotation, unselected shapes, key moved.** The fixture nests 90° and 270° frames with a scale of 2, so local and slide axes differ per target. The report's mutants (requested x used as local x, outer or inner rotation omitted, scale omitted) fail. The row checks invariant siblings 14 and 16, ID 23 and key 20. Caught.
- **Weak spot inside the declared scope.** The composed linear parts are +2I for ID 13 and −2I for ID 15, so the composed rotations are 0° and 180°. A guest that inverts each frame with the wrong rotation sense (or a transposed matrix) writes the same local deltas. **Measured:** equal on 96 of 96 directed T target moves. Its error appears only under other composed rotations, which the bound text excludes ("rotations other than the fixed group frames", "a transposed witness"). So it is inside the declared residual. But the row's credit for nested rotation sense is empty. A frame chain whose composed rotation is 90° (for example root 270°, child 0°) would close it.
- **Rounding of stored transforms on save and reopen.** Every target local x is an integer at every p and T level (**measured:** 0 non-integer values over 8 × 3 × 2). By my hand derivation the refitted group and child frames are also integers (hypothesis, not probed). A writer that rounds stored geometry to 1 pt or 0.5 pt passes. That falls under "wide/nonsampled values", so it is inside the declared residual. Even so, the row's phrase "integer/half-point fixtures" promises halves that no legal draw produces. Odd p would produce them.

### 3 · History (X71)

See the table under E4. Single Undo and Redo are issued once per edge with first delivery compared, including Undo of the whole two-target command. Revert and same-process reload are not issued.

### 4 · Admission, draw domain (amended X70(7)) and δ-nets (X70(2))

- **Admission.** It reads only reference planes on legal inputs: a nonzero plane change on all 48 edges, changed edge columns and more than 2e-9 pt of native change on T edges. Every one of the 16 (p, order) pairs meets it, so admission rejects nothing and cannot bias the draw. I replayed all eight records from seed `0xd600014720c81d95` (zero nonce). Each matches the report at attempt 0 (a, b, p and order). **Measured.**
- **Draw domain.** p ranges over even values 0 to 14 only. That leaves out odd p, which is the only legal neighbourhood that would produce half-point local coordinates (see the rounding point above). The row declares nonsampled values uncredited, so this is not an X70(7) breach. The row should still say why the domain is even only, or include odd p.
- **δ-nets.** No continuous range is credited. T, M, L and P are literal tuples, and "Exact scope covers these … fixtures and stated literal tuples only". X70(2) has no credited interval to net, so it is met by declaration.

## Other defects (not decisive)

- **Truncated null.** The row's null ends mid-sentence: "A cached ghost edit would alter at least one". The acceptance field is 5,311 characters, the shortest converted row in any study (the others run from 10,858 to 87,447). It looks cut off, not capped. Finish the sentence.
- **Lock case has no recipe.** "A locked selected target is a separate atomic refusal" gives no command (`shape.lock`, `shape.rs:148-156,385-420`), no target and no timing (before or after review). Native `edit_geometry` skips locked targets and moves the rest (`crates/engine/src/cmd.rs:539-546`). So the partial-move behaviour is caught only if exactly one target is locked. A guard that checks the lock only at review passes if the runner locks before review. State the target (13 alone), the command and that the lock comes after review.
- **Report trace not bound.** T10's no-credit list (recovery, revert, presenter previews) sits above the bound section, so it is not part of the gate (X66 last sentence).

## Falsifiable tests

Probe: `~/.cache/rb150-1213/probe/src/main.rs`, SHA-256 `b2ff3f9a206d23e0a042d806e32f722299d17644844dd10fa28d41fac309b623`. Dependency-free Rust, no comments, built with `cargo run --offline -j 3 --release` (TMPDIR and target under `~/.cache/rb150-1213/`). Output: `~/.cache/rb150-1213/probe-output.txt`, SHA-256 `c8f25c9d8a78f5aab5a257a674d042d9f63211c5286cbfc2a56064111b520c33`.

The probe models the row's schedule as events: C1 (two approvals, save, empty-process reopen, deleted-key refusal), the 12 package-absent cold copies per p (fresh host each, PNG and canvas), all 48 directed edges with a warm prime, edit, Undo and Redo, the drawn MLT or LMT walk with Undo T, fresh T2, refused Redo and reopen, N, and S0–S11. It compares each mutant's 73 observations per draw with the reference's.

| Test | Reference | Mutant on row schedule | Mutant on fixed step | Deciding clause |
|---|---|---|---|---|
| E1 move key 20 after review, submit old approval | refuses | `KeyIdOnlyGuard` passes 8/8 | fails 8/8 | C1 refusal (missing today) |
| E2 PNG after each guest T edit in the same session | T1 then T2 pictures | `PngCacheNoBumpOnGroupEdit` passes 8/8 | fails 8/8 | C2/H PNG (cold only today) |
| E3 trigger on B, wrap, then plain Right to B | B marker hidden | `PreserveOnPlainForward` passes 8/8 | fails 8/8 | show sequence |
| E4 save, guest T1, `file.revert` | T0 canvas | `RevertKeepsRevision` passes 8/8 | fails 8/8 | H history |
| Rotation-sense guest | — | equal local deltas on 96/96 moves | — | inside declared residual |
| Stored-transform rounding | — | 0 non-integer target locals | — | inside declared residual |
| Draw replay | 8/8 records match the report | — | — | generator |

The reference also passes every added step, so the fixes are feasible in the model.

## Limits

- The probe is a schedule model, not DeckCraft. No DeckCraft build, guest, runner, renderer, PNG encoder, package writer or show ran. Pixel planes are abstracted to document states, so this review rechecks none of the report's pixel, tie or density figures (that is RB151's role).
- E2's pass assumes cold copies are fresh hosts, as the bound text's "real cold dispatches" reads. For the keyed-by-document version that assumption is not needed.
- I did not recompute native group refit values (integer refit is my hand derivation).
- I read no writer scratch directory.

Verdict DK001: reject 55718c645912c780
