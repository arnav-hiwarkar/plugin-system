# Developer start page · Craft plugin system

**15 Dec · Local implementation** — [Current build and ownership](BUILD-10H.md) · [Nine reference workflows](NINE.md). Earlier pins below record the design baseline.

15 December 2026 · written 12:51 UTC by the lead, updated 13:05 UTC after the owner's 13:00 decision · pins: kit `7c9c70be34e1`, EffectCraft (EC) `212e73e0a0af`,
FilmCraft (FC) `9a5b06ca4b9f`, PhotoCraft (PC) `f488dbacd4bb`.

## Local development · 15 December 2026, 13:54 UTC

The design pins above remain the historical reference. Use kit `plugin-system` at `5ba7437` for local work.
The owner asked to continue development with two Astra Medium contributors after the initial SDK and Core slice.
The [kit walkthrough](../../../../../plugins-craft-extensions/README.md#local-plugin-sdk-preview) now runs through
**Inspect**. Stop at **UNBOUND**. The next step is native selection tracking and a private review in each editor
(section 4a). No installed checks, signing, publication or network access have been authorized.

- `963e59c` supplies the SDK pin, external Rust consumer and Core rules. Only the fixed 13-line Glow recipe
  is accepted. Build recognizes the recipe without executing arbitrary Rust.
- `0fcd3e9` implements LD1. `12ba4c9` renders on the CPU. `a80d5e0` checks twelve full pixel buffers before
  the editor's final conversion. `4c8e431` wires up all five commands and freezes the source at Build.
- `5ba7437` compares the retained bytes' digest and control schema with a pasted test line. A match
  grants nothing. Editors must still bind review, import, input and selection changes to an explicit Enable.
- `f132f11` adds [three standalone workloads](../../../../../plugins-craft-extensions/crates/craft-plugin-lab/README.md).
  They exercise tracking, dialogue editing and scratch repair on synthetic data. None runs inside an editor.

**Checked locally.** 147 release tests passed across the seven affected packages, including the SDK doctest.
The CLI and Store also passed 63 debug tests. Format and Clippy passed. Two fresh walks for `org.example.glow`
produced the same 294-byte package. SHA-256 `71e083487cc5b5676d1a5bb56719b7a615bb3d1f070a7d5deeaa8c857b7e0f1b`
matched the receipt. The project assumes trusted local state. The receipt is unsigned. No speed or editor claim follows.

**The map above this page is [ARCH](ARCH.md):** how the SDK stays small and grows in releases, the capability
families, permissions, performance gates, and what the 300 ranked target products need from it.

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

This needs no product decision, no installed editor and nothing that is held; the owner
allowed it at 13:00 UTC (section 5, O0). Checked independently by [DEV-KIT-SLICE](packets/DEV/DEV-KIT-SLICE.md).
At the original design pin the workspace had two
crates, `ext-core` and `ext-store`; members are `crates/*`, edition 2024, Rust 1.90, `unsafe_code = "forbid"`
(`Cargo.toml` at the pin). The working kit now adds `craft-plugin`, `craft-plugin-derive`, `craft-ext`, `craft-glow-host` and `craft-plugin-lab`.

1. **The fixture.** Lines 214 to 226 of the signed contract r5c, with the final line feed: 13 lines, 343 bytes,
   SHA-256 `b54007423f80b67c81af820ddcd66c54400ce2bffa7a587f71a0a178bd32ca24` (recomputed by the lead from the
   signed file). The test checks this hash before it compiles anything.
2. **Positive.** A separate crate under `crates/craft-plugin/tests/fixtures/dependent/`, with its own manifest, an
   empty `[workspace]` table and `craft-plugin` as its only SDK dependency, compiles the unchanged fixture
   through public paths only. The derived strength tuple is `("strength", 1.0, 0.0, 1.0)`.
3. **Negative.** The same fixture against a facade copy in which only the registration's first parameter path
   is changed to the private `$crate::recipe::Image` must fail with the compiler's private-module error (E0603)
   naming `recipe`. A facade that leaks its recipe module, or a macro that only works inside the SDK crate,
   passes the positive and fails here. Any other error, or an unresolved dependency, is not a pass.
4. **How both run, with no new dependency.** The runner in `crates/craft-plugin/tests/it/main.rs` checks the
   fixture's size and hash, then drives Cargo's own `check --offline --lib` on isolated copies, one fresh target
   directory per case. The hash check can reuse the `sha2` the workspace already locks for `ext-store`.
5. **In parallel, the Core rules** in `ext-core` (`glow.rs` beside `id.rs`, pure, no file or target access).
   Use an internal test frame, not a public wire format. Truncate the last operand while keeping `blur@0` and
   threshold .9, then repair one thing at a time and expect this order: framing refusal, then unsupported
   `blur@0`, then "Expected bright threshold 0.8.", then success. Wrong wiring must win over the bad value. Repeat
   at strength zero. A validator that checks values first fails.

**Where this slice ends.** Before any serialized package bytes are accepted. Reading real bytes, truncation of a
real file and package identity belong to the Read unit, which implements the package format in section 5, LD1,
and now has separate byte tests in the kit.

The separate consumer now compiles locally, including the expected private-path refusal for VB2 D3. Files and signatures: [SDK and Glow handoff](packets/DEV/PK-HANDOFF-SDK-GLOW-r3.md)
lines 40 to 58 and 111 to 117; order: [implementation order](packets/DEV/PK-IMPL-ORDER-r3.md) rows SDK and Core.

## 4. Phases and what each depends on

Merge order is kit, then EC, then FC, then PC, and each consumer pins the merged kit revision first. The apps
build the kit from a Git revision, so a local kit edit is invisible to an editor until it is pushed and re-pinned.

| Phase | Units | Needs first | Proof it can earn |
|---|---|---|---|
| 0 · Kit author path | SDK, Core, CPU Glow, LD1 reader, Build, Test, Pack and Inspect now run locally for the fixed recipe | Template pin `963e59c` and independent reference data are included in kit `5ba7437` | Crate tests and local walkthrough only |
| 1 · Review in each editor | A native selection revision in each engine, then Off import, Match and Enable with A5; EC first, then FC, then PC | The engine unit needs nothing from the kit and can start now. Review needs phase 0 through Pack and the merged kit pin | Engine tests (section 4a). Installed walk stays owed |
| 2 · Private Try | Kit Guard, host load and admission, native recipient per editor (EC configure and ROOT, FC staging and present, PC scratch) | Phase 1; owner item O2 for anything run in an installed editor | First private picture, per editor |
| 3 · Apply and durability | In-session Apply and undo, save and reopen, writers, disable, update (FP1 steps 6 to 9) | Phase 2 and each route's own gate; shared atomic helper merged and pinned | Per gate, per editor |

Every unit's first failing test is in the [implementation order](packets/DEV/PK-IMPL-ORDER-r3.md). Two rules from
it apply everywhere: write the failing test first, and no editor supplies another editor's authority or pixels.

### 4a. Editor side: one native unit first, in all three editors

The signed rule (VB3 B1, "A5") is that an Enable binds to the selection it was requested on: if the selection
changes and comes back (A→B→A) before the grant, the old request is dead and a fresh one succeeds once. No editor
can do this at its pin. Checked independently by [DEV-ADAPTER-CHECK](packets/DEV/DEV-ADAPTER-CHECK.md); the lead
rechecked the FC and PC lines below; the site counts are the checker's. **This corrects the implementation order, which lists no such unit, and the
lead's earlier note that PC already had one.**

| Editor | What the pin does | Unit to add before Review |
|---|---|---|
| EC | 46 places write `selected_layers`; `cmd/layer/select.rs:3–36` advances nothing | A selection-binding revision on the Session (opening, composition, layer occurrence) that every committed change advances |
| FC | 65 places write the clip selection. `timeline.select` advances nothing, and moving the playhead with Selection Follows Playhead on replaces the selection without any command (`lib.rs:1716–1724` → `sequence_tools.rs:309–315`) | The same, covering sequence and clip occurrence, with the playhead and the direct clear routed through it |
| PC | `bump_selection_revision` is the document revision (`doc_state.rs:443–458`). It advances on any edit and on reselecting the same layer (`session/layers.rs:7–20`), and not when the active document changes (`session/documents.rs:138–147`) | Its own binding revision (opening and resolved layer); leave the document revision and damage tracking alone |

The rule for all three: advance once per real change of what is selected, including delete, replace, clear and a
switch of document or sequence; advance zero for focus moves, reselecting the same thing, an unrelated Undo and
private temporary targeting; never rewind, so A→B→A adds two even when Undo restores A. The Enable gesture captures
the revision together with the review, the package digest and schema, and the generation; confirmation and the
grant compare that capture. The one interleaving a wrong build gets wrong: it reads A, lets B then A commit, then
samples the revision, and grants the stale request. Refusal text, as adopted: "Selection changed while Enable was
pending. Still Off. Review {target} and choose Enable again." No author callback, SDK name or permission is added.

**Tests developers can write without an installed editor** (eight families per editor, inputs and expected counts
in DEV-ADAPTER-CHECK Q4 and Q5): a positive grant; a missing, malformed or wrong test line refused before
anything is queued; a swapped package refused; A→B→A with a fresh request queued, in both orders, giving (old, new)
= (0, 1); focus and same-reselect giving one grant; two requests giving one grant; Disable then a stale request
giving nothing; Preview granting nothing. Each uses real engine state and a deterministic delivery barrier.
**What cannot honestly be made headless:** the picker, drop and keyboard routes, focus return, speech, the real
FC ruler and PC tabs, and any real picture. Those stay deferred behind O2.

Two smaller corrections from the same check: PhotoCraft's new commands must also be added to its command
registration order list (`crates/engine/src/install/command_ids.txt`), or its own order test fails; and
PhotoCraft's Match check sits at the shared dispatch reached by both `execute` and `start`
(`crates/engine-core/src/jobs.rs:1927` and `:1954`), as VB3 B3 says.

## 5. Owner choices and deferred proof

**Owner choices (none assumed; design defaults are in force until the owner says otherwise).**

| # | Choice | Default now | Blocks |
|---|---|---|---|
| O0 | Start development of the kit slice (section 3) | **Decided by the owner at 13:00 UTC on 15 December: yes**, initial local kit development (SDK and pure Core only) in parallel with design. Test, Match, explicit Enable and installed qualification stay in the plan. No installed runs, pushes or new authorities | Nothing now. The later continuation covers local development through the CLI and host. Installed checks still require O2 |
| O1 | Match by pasting the test line, or a capture-once handoff from the passing test (H′) | Paste | Nothing; changes 27 actions to 23 for all three editors |
| O2 | Allow scoped checks in installed editors (clears the L-049 hold) | Not asked yet | Phase 2 installed proof and every installed row |
| O3 | Interim interpreter, signing authority, hardened build (OD-5) | Open | Nothing in phases 0 and 1 |
| O4 | Items on owner sheets R6 and R7 (keyboard walks, SDK crate split, frozen-input recovery, shares, Linux controls) | Per sheet | SDK crate split touches phase 0 layout only if changed |

The handoffs say "L-049 owner clearance precedes implementation and installed trials". The signed text is narrower:
the contract (r5c line 36) and the owner sheet put the L-049 hold on **installed** work. This page follows the
signed text: kit crate work needs O0, not O2.

**Lead design decision (not an owner choice).**

| # | Decision | Outcome | Blocks |
|---|---|---|---|
| LD1 | The Glow package format ("carrier") and how the schema ID is encoded (LD1 is a lead decision; it is not the Match route called L1 in [LIMITS](LIMITS.md) L-046). The old manifest parser cannot be reused: it requires `plugin.wasm`, and the old unpack and store paths install and enable, which an Off import must not do | **Resolved at design level by 13:08 UTC ([LD1-CARRIER](packets/DEV/LD1-CARRIER.md) `86513db0379dd939`), as the lead's design default. Implemented locally without a second vote.** One canonical byte form: a ZIP with exactly one stored member named `craft.v1` holding the whole Glow declaration; fixed headers with the date word fixed at `0x0021`, no comments or extras; file at most 65,650 bytes. Schema ID is the literal `craft.glow.strength.1`. Match compares the whole-file SHA-256 and that schema ID. The reader has no extraction or install path, so a legacy package or any executable member fails framing. Sample sizes for the fixture identity in the report (both now match the kit byte tests): the three-finish reference package is 281 bytes, sha256 `cc4b72c9aa3ecf5af71432bbe1034b1a5abef06d808bda81d84f460bea4101da`; the smallest legal package, with the single exact finish, is 279 bytes, sha256 `31e2721053deb879a03207e810ba64433fecfc01c612d8d2070c65e3aebb22e3`. A later format uses a new member name (`craft.v2`) with its own reader; old readers refuse it, new readers keep v1. **Lead amendment:** the file suffix is `.craftplugin` (the owner's term; the old kit uses `.craftext`, so no clash), not the `.craftpkg` the report proposes; the suffix is only a picker hint. **Dissent kept:** a custom length-prefixed container has a smaller parser surface; ZIP was chosen so ordinary tools can list and check the member. Canonical bytes mean two different valid files for the same package cannot exist, so the strict-twin qualification stays held | Used by the local kit. Strict twin remains held |

**Deferred proof (decided on paper, owed in practice).**

| # | Owed | When |
|---|---|---|
| P1 | Native selection revision so that Enable binds to the selection (A5), in all three editors (section 4a; [L-004](LIMITS.md), [L-058](LIMITS.md)) | Before Enable is wired in each editor |
| P2 | External compile of the unchanged recipe (section 3) | Repeated from a clean Git archive of kit `5ba7437`. The isolated `glow_from_a_separate_crate` test passed offline, including the negative control and strength metadata |
| P3 | Local kit CLI, package reader and CPU Glow | Exercised through Inspect at kit `5ba7437` |
| P4 | Independent Glow reference agrees before native finish | Twelve CPU planes match. EC word `0x3efeff00` and all native finishes still need editor proof |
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
- **Known wording gaps in the references** (from DEV-KIT-SLICE, none changes signed text): the kit CLI handoff
  calls a staged swap object "Y", which elsewhere means the reserved, never-tested twin; use a distinct ordinary
  package for the staged mismatch and keep reserved Y out of Test. Three locators in the implementation order
  stop short: use kit CLI handoff lines 165 to 169 for New and Build, 170 to 173 for Test, 177 to 179 for Inspect.
- **Corrections to the implementation order** (it was reviewed as ready before these were known; this page
  governs where they differ, and no further revision of that file is planned): (1) its first line, "Owner
  clearance first", applies to installed work only; kit development was allowed by the owner at 13:00. (2) Each
  editor gets a native selection-revision unit ahead of its Review unit (section 4a). (3) Its dependency graph lists an
  "approved carrier" as an input to Read; that is the LD1 format in section 5, resolved after the order was
  written.
- **Nothing here is accepted in the sense of [QUALITY](QUALITY.md)**: acceptance needs installed proof, and none
  exists.

## 8. Working rules for whoever codes

Rules are in the home repo `RULES.md` and each repo's `AGENTS.md`; inside a repo, its rules win. Work on the
project branch, never on a base branch. Push only with the owner's word and only to the registered mirrors. No
whole-workspace test runs on the Mac: name the repo and the crate. Plugins have no network. Our own names only.
