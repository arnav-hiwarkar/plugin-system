# Developer start page · Craft plugin system

15 December 2026 · written 12:51 UTC by the lead · pins: kit `7c9c70be34e1`, EffectCraft (EC) `212e73e0a0af`,
FilmCraft (FC) `9a5b06ca4b9f`, PhotoCraft (PC) `f488dbacd4bb`.

**State in one paragraph.** The design for the first working path is signed by both leads and is on paper only.
Nothing has been built, compiled or run in an installed editor, and this page authorises no code, build or push:
starting development is the owner's decision. What exists is enough to start the kit side today with a failing
test first. The editor side has an agreed order and one native prerequisite (section 4). Everything after the
first private picture is designed in outline and is not ready to code (section 6).

## 1. What gets built first

A plugin author writes one 13-line file, runs five commands (`craft-ext new`, `build`, `test`, `pack`, `inspect`)
and pastes one line from `test` into each editor. The editor imports the package switched off, checks the pasted
line against the package (Match), and only then lets the user Enable it and choose Try Glow to see a private
preview. That is the **first private picture**: [FP1](FP1-first-working-path-r3.md) steps 1 to 5. Apply, undo,
save, disable and update are steps 6 to 9 and come later, one gate each.

The Glow is a closed recipe of three host operations (bright pass, blur, light). The host runs it with its own
kernels. Running author code as a Wasmtime guest is the next rung, not this one.

## 2. Authoritative decisions

Signed text wins over everything else. Where two signed texts meet, the later vote says which governs.

| Read | Governs | Signed |
|---|---|---|
| [FP1 revision 3](FP1-first-working-path-r3.md) | The walk, six shared guarantees, native changes per editor | [V09](V09-first-path-vote.md) |
| [CP1 revision 3](CP1-copy-map-and-gate-r3.md) | Every full-frame copy and the gate before any speed wording | V09 |
| [Contract r5c](D04-contract-r5c-candidate.md) (`e461c227e64b79f4`) | Base contract for the first private picture; [revision 2](D04-contract.md) governs the rest | [V10](V10-base-contract-vote.md) |
| [E01](E01-r5c-walkthrough-erratum.md) | Author walkthrough: Match on the Off import before every Enable; Preview grants nothing | [V11](V11-e01-erratum-vote.md) |
| [VB1](VB1-vote-batch-1.md) | 13 checks; export staging rule A for EffectCraft | both leads |
| [VB2](VB2-vote-batch-2.md) | D1 Pack replays the frozen Build source; D2 `Image` is a compile-only facade; D3 the 11 SDK names; D4 Match by manual paste | both leads |
| [VB3](VB3-vote-batch-3.md) | One CLI reference; oracle custody with independent QA; Enable binds to the selection revision (A5); PC grant and Match placement | both leads |
| [LIMITS](LIMITS.md) | Known limits and process errors; L-004, L-049 and L-058 matter first | lead |

Implementation references (reviewed, copied unchanged into [packets/DEV](packets/DEV/); proposals where they
name files and Rust items, binding where they quote signed text):

| Reference | Use it for |
|---|---|
| [Implementation order r3](packets/DEV/PK-IMPL-ORDER-r3.md) (`e0c4d407335a4e9f`; [review](packets/DEV/RV3-PK-IMPL-ORDER.md): ready) | Unit order, files per unit, first failing test per unit |
| [CLI design r2](packets/DEV/PK-KIT-CLI-DESIGN-r2.md) (`73191a88be67c013`) | The only CLI reference (VB3 V3-1) |
| [SDK prelude design r2](packets/DEV/PK-KIT-SDK-PRELUDE-DESIGN-r2.md) (`83185e00b9582534`) | The facade crate and derive |
| Handoffs: [kit CLI r3](packets/DEV/PK-HANDOFF-KIT-CLI-r3.md), [SDK and Glow r3](packets/DEV/PK-HANDOFF-SDK-GLOW-r3.md), [adapters r3](packets/DEV/PK-HANDOFF-ADAPTERS-r3.md), [editor routes r2](packets/DEV/PK-HANDOFF-EDITOR-ROUTES-r2.md) | Per-owner patch lists and acceptance tables |
| [Author guide r8c](packets/DEV/PK-GUIDE-r8c.md) (`8696ec7be0408412`) | What the author sees and types |
| [Owner sheet](packets/DEV/PK-OWNER-SHEET-CONSOLIDATED.md) (`660d72bcdff566c4`) | The open owner choices in one place |

## 3. Start here: the first independent crate test

This needs no owner decision, no installed editor and nothing that is held. At the kit pin the workspace has two
crates, `ext-core` and `ext-store`; members are `crates/*`, edition 2024, Rust 1.90, `unsafe_code = "forbid"`
(`Cargo.toml` at the pin). None of `craft-plugin`, `craft-plugin-derive`, `craft-ext` or `craft-glow-host` exists.

1. **The fixture.** Lines 214 to 226 of the signed contract r5c, with the final line feed: 13 lines, 343 bytes,
   SHA-256 `b54007423f80b67c81af820ddcd66c54400ce2bffa7a587f71a0a178bd32ca24` (recomputed by the lead from the
   signed file). The test checks this hash before it compiles anything.
2. **Positive.** A separate crate under `crates/craft-plugin/tests/fixtures/dependent/`, with its own manifest, an
   empty `[workspace]` table and `craft-plugin` as its only SDK dependency, compiles the unchanged fixture
   through public paths only. The derived strength tuple is `("strength", 1.0, 0.0, 1.0)`.
3. **Negative.** The same fixture against a facade variant whose registration expands to the private
   `$crate::recipe::Image` must fail to compile for private module access. A facade that leaks its recipe module,
   or a macro that only works inside the SDK crate, passes the positive and fails here.
4. **In parallel, the pure validator** in `ext-core` (`glow.rs` beside `id.rs`): a truncated frame is refused
   before `blur@0`; a framed `blur@0` is refused before a wrong threshold; a legal header with threshold .9 gives
   "Expected bright threshold 0.8."; the same at strength zero; legal A passes. No file or target access.

This closes the correction recorded against VB2 D3: the recipe has only been type-checked on paper, and the
compile from a separate crate is still owed. Files and signatures: [SDK and Glow handoff](packets/DEV/PK-HANDOFF-SDK-GLOW-r3.md)
lines 40 to 58 and 111 to 117; order: [implementation order](packets/DEV/PK-IMPL-ORDER-r3.md) rows SDK and Core.

## 4. Phases and what each depends on

Merge order is kit, then EC, then FC, then PC, and each consumer pins the merged kit revision first. The apps
build the kit from a Git revision, so a local kit edit is invisible to an editor until it is pushed and re-pinned.

| Phase | Units | Needs first | Proof it can earn |
|---|---|---|---|
| 0 · Kit author path | SDK → Core → Read → New/Build → Inspect → Host arithmetic → Test → Pack | Nothing for SDK and Core. Read needs the package carrier and schema. Test needs the independent Glow oracle data (owned by QA, VB3 V3-2). | Crate tests. No editor credit |
| 1 · Review in each editor | Off import, Match, Enable with A5; EC first, then FC, then PC | Phase 0 through Pack. A **native selection revision** in the editor (section 5, row P1) before the Enable tests mean anything | Engine tests. Installed walk stays owed |
| 2 · Private Try | Kit Guard, host load and admission, native recipient per editor (EC configure and ROOT, FC staging and present, PC scratch) | Phase 1; owner item O2 for anything run in an installed editor | First private picture, per editor |
| 3 · Apply and durability | In-session Apply and undo, save and reopen, writers, disable, update (FP1 steps 6 to 9) | Phase 2 and each route's own gate; shared atomic helper merged and pinned | Per gate, per editor |

Every unit's first failing test is in the [implementation order](packets/DEV/PK-IMPL-ORDER-r3.md). Two rules from
it apply everywhere: write the failing test first, and no editor supplies another editor's authority or pixels.

## 5. Owner choices and deferred proof

**Owner choices (none assumed; design defaults are in force until the owner says otherwise).**

| # | Choice | Default now | Blocks |
|---|---|---|---|
| O1 | Match by pasting the test line, or a capture-once handoff from the passing test (H′) | Paste | Nothing; changes 27 actions to 23 for all three editors |
| O2 | Allow scoped checks in installed editors (clears the L-049 hold) | Not asked yet | Phase 2 installed proof and every installed row |
| O3 | Interim interpreter, signing authority, hardened build (OD-5) | Open | Nothing in phases 0 and 1 |
| O4 | Items on owner sheets R6 and R7 (keyboard walks, SDK crate split, frozen-input recovery, shares, Linux controls) | Per sheet | SDK crate split touches phase 0 layout only if changed |

**Deferred proof (decided on paper, owed in practice).**

| # | Owed | When |
|---|---|---|
| P1 | Native selection revision so that Enable binds to the selection (A5): EC and FC change the selection with no revision bump at the pins ([L-004](LIMITS.md), [L-058](LIMITS.md)) | Before phase 1 Enable tests |
| P2 | External compile of the unchanged recipe (section 3) | First test |
| P3 | Kit CLI, SDK and Glow host do not exist at the kit pin | Phase 0 |
| P4 | Independent Glow oracle agrees with the kit at zero difference (EC word `0x3efeff00`) | Phase 0, Test |
| P5 | Off import, Match, Enable and keyboard routes in installed EC, FC and PC | After O2 |
| P6 | Speed and copy counts against the built-in effect ([CP1](CP1-copy-map-and-gate-r3.md)); no speed wording before this gate passes | After phase 2 |
| P7 | Held on purpose: strict same-version twin qualification, the #75 fixture, the true-trap first check | Later, each by its own decision |

## 6. Boundary: what this page does not cover

Designed in outline in the chapters of this folder, not signed for coding, and not part of the first path:
running author code as a Wasmtime guest; the permission model beyond "no file, network, edit or conversion grant";
GPU work in plugins; panels and plugin UI; sound, text, vector and the other editors; parity with the product
lists (the crosswalk counts in [QUEUE](QUEUE.md) are paper coverage); distribution, signing and the catalogue,
which are out of scope by the owner's rule. A developer who needs any of these should stop and ask for that
chapter to be closed first, not infer it from the Glow path.

## 7. Dissent kept on record

- **Match route.** The signed default is manual paste (27 actions for all three editors). The handoff H′ saves 4
  and detects a swapped package while Off, but needs verified delivery. The owner asked for simplicity, which
  argues for H′; the leads chose paste for the first picture. Open as O1.
- **Pack.** A sealed-only Pack (no replay) was not adopted; Pack replays the frozen Build input and refuses on
  divergence (VB2 D1).
- **"Compiles unchanged".** VB2 D3 first said the recipe compiles; corrected to "type-checks on paper".
- **Strict twin and #75.** Reviewers judged both ready for a decision; the leads kept them held (VB3 V3-3, V3-6).
- **Nothing here is accepted in the sense of [QUALITY](QUALITY.md)**: acceptance needs installed proof, and none
  exists.

## 8. Working rules for whoever codes

Rules are in the home repo `RULES.md` and each repo's `AGENTS.md`; inside a repo, its rules win. Work on the
project branch, never on a base branch. Push only with the owner's word and only to the registered mirrors. No
whole-workspace test runs on the Mac: name the repo and the crate. Plugins have no network. Our own names only.
