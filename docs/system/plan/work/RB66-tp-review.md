# RB66 · Text pair, round 7 · Editing and native acceptance

**Reject both proposals.** A native guard can approve the wrong overlap while passing every specified substitution. Each editor also has a distinct inheritance error that survives C6.

**Measured 2026-12-13 UTC.** I read [WC002](P07-wordcraft-gates/wordcraft.tsv#L2) and [DC063](P08-designcraft-gates/designcraft.tsv#L45) before their reports. Clause names refer to those two lines. The two folder-based `xtask joins docs --hash` results agree with the five proposed bindings and the independent line hashes in the replay. WC002 has 19 fixed cases and DC063 has 20. Each has two held clauses and a null.

## Three requested challenges

| Wrong implementation | Result against round 7 | Deciding clause |
| --- | --- | --- |
| Use a draft cached at display for the final comparison | Fails both | R substitutes at the **last draft input to native validation** and requires actual consumption and the guard's reads. If the input is a cache read, substitute its returned value. Changing an unused draft object earns no receipt. If the guard still consults a separate old copy and continues, the required native Conflict under S is missing. |
| Honor direct false but OR noProof within paragraph styles | Passes WC002 | C6 clears an inherited true only with direct run formatting. The paragraph descendants are empty. X-St edits a character style. See the separate paragraph control below. |
| Cache the paragraph chain by assigned ID and leaf definition revision | Fails both | C6 edits only ProbeParaBase through two unchanged descendants. Prime, hit, edit and restore require fr-FR, fr-FR, de-DE, fr-FR at dispatch. The model gave fr-FR four times. The unchanged finding cannot hide the wrong tag. |

**Source.** A leaf-local revision here means a version of the leaf's own definition. Neither pinned style record has a revision field. WordCraft `286aa1442625`, `crates/doc/src/styles.rs:25–72` and `crates/engine/src/cmd/para/styles.rs:436–456,479–481` select and patch the named style. Contrary to the [report](P07-wordcraft-gates/report.md#L37), `touch_all` only sets `s.dirty` at `crates/engine/src/cmd/para/lists.rs:198–202`. DesignCraft `3352c3c78dcb`, `crates/doc/src/styles.rs:19–32` and `crates/engine/src/cmd/style/paragraph.rs:656–669,713–730` merge the named base's fields with no rename or reparenting in this trial. A version that propagates ancestor edits would invalidate correctly.

## Both rows · R permits approval of any internally consistent choice

**Measured model and paper counterexample.** Check request, authority, evidence, generations, one-use status and all normal refusal conditions correctly. Read every operand. Check that the live choice, mark, candidate, diff and draft all describe the same member of the authentic reply. Bind approval to the request and final visible text only. Keep the independent verifier correct.

This guard agrees on all ten R trials. Even the combined display substitution leaves the original selected finding. Each later substitution changes just one field. P2 retires a request, P3 changes generations and W1/D1 replay old approvals after adoption. None presents a complete second choice under a still-current first approval. The wrong and correct guards disagreed on exactly one of the 32 two-overlap assignments with approval fixed. All five live operands pointed to overlap two. On `the the the`, both edits yield `the the`, yet [7,11) replaces the approved [3,7) as the tracked deletion. A single change of the current Review item can change all five together. Trace rejection alone cannot prevent this native publication. [Acceptance rule](../../document-api.md#L697)

**Add to R in both rows.** Genuinely display and approve overlap one. At the post-approval pause switch the current Review item as a unit to overlap two of the same reply, including choice, painted mark, candidate, displayed diff and final private draft. Keep approval one, request, grants, document, native selection and generations unchanged. Capture both states and actual consumption. Require independent trace Conflict and native Conflict under S on each adoption route before publication. Retain the unchanged success.

**Separate boundary check.** C3 and Xw exercise flags at check time. P1/D5 change bytes inside evidence. A guard that rechecks evidence bytes but omits the [boundary roles](../../document-api.md#L1622) can pass both. At the P1/D5 snapshot hook extend whole `the the` to `the theater` outside [0,7), holding the admitted selection, counters, stamps, generations and approval fixed. Revalidate before rescan. Require StaleRevision under S for changed boundary evidence. A fresh dispatch of the identical seven bytes has (true,false) and no finding.

## WC002 · C6 needs an explicit paragraph-style override

**Source and measured model.** WordCraft applies each paragraph style's character properties root first. A supplied false replaces true. See `crates/doc/src/resolve.rs:343–356,438–457`, `props.rs:8–12`, `props/char_props.rs:588–604` and `crates/layout/src/para/proof.rs:13–23` at the WordCraft pin. A projection that accumulates exclusions only inside the paragraph chain and then applies direct formatting correctly passes the deep exclusion and direct-false copies. The latter uses `review.language` at `crates/engine/src/cmd/tools/actions.rs:65–71`. Neither H nor X assigns competing paragraph values.

**Add to WC002 C6.** On another deep exclusion copy leave the runs and middle style unset. Keep ProbeParaBase.chr.noProof true and set only ProbePara.chr.noProof false. Require en-US over [0,7), both flags true and only (0,3,7) at raw return and Review. Restore the leaf to unset and require the original zero dispatch and empty Review. The faulty projection omits the entire positive.

## DC063 · C6 tests visibility within a list, but never replaces one list with another

**Source and measured model.** A projection can union inherited and direct condition names when deciding visibility, then correctly require every name to be hidden. C6 gives both names to one base and leaves the run empty. X-Hh assigns directly without a competing inherited list. The union therefore passes all their visibility states, including both mixed states. The pin replaces a supplied vector at `crates/doc/src/attrs.rs:92–95`, `attrs/char_attrs.rs:174–175` and `styles.rs:905–929` before testing `conditions_hide` at `crates/doc/src/lib.rs:260–273`.

**Add to DC063 C6.** On the deep single-condition twin keep Probe inherited on [4,7). Before priming apply only Other directly to that range using `condition.apply` with `only=true` (`crates/engine/src/cmd/conditions.rs:80–111`). Repeat the two-condition visibility sequence with the same story constraints. Require the full positive exactly while Other is visible. Both hidden and Probe alone visible must dispatch only `the ` with (true,false) and empty raw and Review lists. On showing Probe alone the union incorrectly exposes the second word.

## Prior closures, replay and limits

**Measured.** Under `~/.cache/rb66-1213/` I ran dependency-free Rust 1.99.1 with `TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline -j 3`. My `src/main.rs:23–168` checks the guards, style models, boundary change, rounding, Unicode 17.0.0, the 31-byte pair list and all 24 non-space whitespace scalars in C2's three contexts. I also rebuilt the writer's round7 source in `inherited/` against the actual proposal folders. The reference log matched. All 68 named mutations exited 101 at the recorded assertions (`rejections.tsv`). These are model checks.

| Review coverage | Deciding observations in the hashed rows |
| --- | --- |
| RB11–14 | C1–C5 fix scalar eligibility, normalization, separator boundaries, flags, order and caps. P2/P3 hold real deliveries. W3/D4 inspect both stacks through Redo. D3 retries both branches warm after partial composition. W2/D2 and R bind closed files, reader fields and fresh processes. |
| RB15–16, RB25–26 | O and X-A cut at tracked deletions. I, H and T distinguish composing, tracking and untracked edits. C4 pages three to six defeat word-count preflight, per-chain limits and width sorting. Xw forces separator offsets and both downstream marks to move. D1 and X distinguish successful counter collisions independently of D3. |
| RB37–38, RB58–59 | C6 and X-St exercise inherited properties. H fixes prior Delete lengths including 8 bytes. DC X records every first counter and forks W/S/G/M/A. C1's 21-byte and 31-byte controls reject the mixed-token and Unicode shortcuts. Xw exchanges the tab in place. R isolates choice, mark, candidate, diff and draft, and mutates attempt identity separately. RB35–36 concern VC010. |

**Feasibility and scope.** The [WC](P07-wordcraft-gates/report.md#L420) and [DC](P08-designcraft-gates/report.md#L419) records replayed for seeds 712130–712137. I found no incompatible drawn value. The replay checked 4,230,144 WC, 25,920 EffectCraft, 1,866,240 DC and 96 isolated layout model transitions. I matched all three L font hashes and verified the pinned P4 PNG dimensions. Xw covers both signs of 1–4 byte moves around 8 bytes, both sets of masks and returns. X requires first deliveries, actual sink receipts, distinct alternates and reverse restoration. A checker projection cache could still omit changes to WordCraft cell table styles or DesignCraft character-style definitions. L could omit frame geometry or font changes. Those edits receive no walk credit. The [MX1 checklist](MX1-finding-classes.md#L22) leaves the decisive gaps here in dependency coverage, guard binding and distinguishable fixtures.

**DC L also needs a tie rule.** [X67 amendment 18](../LEDGER.md#L488) requires a fixed tie. L rounds to the nearest 0.000001 pt without a tie decision. At `crates/compose/src/lib.rs:229–235` the coordinates are f64. Specify nearest with ties to even and test the actual comparator on 1/128 and 3/128 pt. These scale exactly to 7812.5 and 23437.5 millionths of a point. Require 7812 and 23438. Ties away gives 7813 on the first.

**Proof owed.** The user's selected-text check uses `TextChecker::check` with `document.read` and `document.propose` for the reviewed `text::ReplaceRange`. An idle guest leaves no positive, edit, history or saved redline. R correctly requires `obs.handoff@1` at paint and command dispatch, with `obs.native_state@1` for publication. WordCraft form state is diagnostic (`crates/ui-egui/src/proofing_pane.rs:98–124`, `crates/engine/src/session/run.rs:77`). DesignCraft dispatch is `crates/engine/src/lib.rs:813`. C4 explicitly defers the internal stop at finding 129 to Wasm `obs.guest_work@1` and leaves native stopping open. [RN1r](RN1r-review.md#L78) describes aggregate fuel and storage calls. Exact attempted tuples still need a trusted attempt observation. No live app, guest, recorder, cache, IME, layout, writer, reopened artifact or shipping parity was verified. DC authored groups and the v6 positive remain open.

Verdict WC002: reject 749be048331b6659
Verdict DC063: reject eba7e47cf1788fcf
