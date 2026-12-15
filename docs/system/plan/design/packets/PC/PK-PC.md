# PK-PC · PhotoCraft adapter, closing set

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-PC, file written 08:55 UTC, sha256 of the
> original `20e15c3a216fdbbd…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 08:50 Integrator update: 7 direct packets (PK-FOOT added); cap 3 + finals among seven, max 10.
> Queue extended from PACKETS-2.md (sha256 d05ccbc22a90eeaf verified): PK-TIME, PK-PERF, PK-TOP-PR, PK-LIFE,
> PK-ERRORS, PK-P0-FC (after PK-FC-final), PK-P0-PC (after PK-PC-final). Host check: w5/PK-STROKE and w5/PK-RASTER
> already exist on this disk, so children run here. **Delivered, not accepted.** Votes are in the V records; findings
> in the [register](../../LIMITS.md).

15 December 2026 · packet PK-PC · Opus Medium · editor pins plugins-photocraft f488dbacd4bb, plugins-effectcraft
212e73e0a0af, plugins-filmcraft 9a5b06ca4b9f · inputs (sha256, first 16 hex): D08-photocraft-r3.md 6d5c00e90fc85354,
R08c-d08r3-recheck.md 6dc28da17f5e2878, R08b-d08r2-recheck.md 54e572f84ccdda6c, R42-signal-identity-review.md
13cc16ef80f44687, SINK1.tsv 0beb0cc3c2e1fa00, D47-output-routes.md a597d5d082a77899 (through R47 only),
R47-output-routes-review.md d620a85654610ed5, AM1-operations-signal-amendment.md 3eba734758ddb944, cases.tsv
2b9705b1b5a2dbde, w5/XPS/XPS.tsv 0100f8b7f0e6e481. All matched the manifest. Source reading and arithmetic only;
nothing built or run.

Numbers are counts unless marked arithmetic or estimate. Lines, pins and IDs are identifiers. Milestone files beside
this one carry the detail: PK-PC-m1-bind.md, -m2-writeback.md, -m3-nested.md, -m4-patches.md, -m5-coverage.md.

## 1. Deciding findings

1. **The default document gets a route.** D08 r3 refused every plug-in on 8-bit and 16-bit RGB, the default
   (plugins-photocraft/crates/ui-egui/src/dialogs/new_doc_ui.rs:280-284). Adopting AM1's host return recipe for
   PhotoCraft (`PC-RGB-U8-sRGB r1`, round half up exactly as plugins-photocraft/crates/raster/src/lib.rs:492) gives
   Filter › Plug-ins › Blur… › OK in count 4 clicks. Unchanged pixels keep their codes. Changed channels reload
   within 0.5 code (arithmetic: 0.00196 encoded, at most 0.00446 linear at 8-bit). This depends on the leads
   accepting AM1 C4 and C5.
2. **One type change binds every compositor reader.** Compose reads smart caches only through `Layer::surface`
   (plugins-photocraft/crates/doc/src/lib.rs:882). Making that arm private and splitting the compositor into a
   Display family (screen texture only) and a Use family (kit-checked view) binds Define Pattern, Define Brush
   Preset, the three R47 thumbnails and the automation renders without a hand list. Plugin-free closures are
   granted at once, so plugin-free documents are byte-equal to today.
3. **The edit path re-pins through two callers, not one.** The smart-filter builder at
   plugins-photocraft/crates/ui-egui/src/dialogs/smart_filter_dialog.rs:116-121 is reached from OK
   (plugins-photocraft/crates/ui-egui/src/panels/smart_ui.rs:210) and from the live canvas preview
   (plugins-photocraft/crates/ui-egui/src/canvas/filter_preview.rs:120). The record holds no pin at all today
   (plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:115, :148). Fix: a typed pin field on
   `SmartFilter`, required by `recorded_params`, untouched by `replace`.
4. **Install replaces by default.** `plugin.install` defaults `replace` to true (plugin_cmds.rs:196), so the
   collision check at :197 that r3 and R08c credit is off unless asked. Folder load at
   plugins-photocraft/crates/plugins/src/registry.rs:112 never checks. One compare-and-insert fixes both.
5. **The stale nested child is owned by the outer placement.** Today the child is decoded from bytes and
   flattened from its saved caches (plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:222, :394),
   the decoded child is cached by bytes alone (:385), and the link watcher's first look never refreshes
   (plugins-photocraft/crates/engine-core/src/link_watch.rs:203-216). Rule: caches from bytes start `Loaded`; Use
   of a `Loaded` cache runs a closure check in the child decode; any plugin occurrence means leaf-first
   re-render under the exact pin or a refusal naming outer › child › filter.

## 2. Strongest counterexample and its answer

T-R then edit. Place A on a smart object, remove A, install B under A's id, then change one value in the filter's
editor. Under r3 the dialog resolves by id against B's manifest and rewrites the record with no pin, so the next
refresh runs B for A. No r3 check sees it, because the pin r3 relies on is never in the record. Answer: M1's typed
pin. Fixture F-M1a: count 0 B calls, record still A, edit refused with a named repair.

Second: a linked `.pcraft` child edited while closed with the same stamp exports the old look today. F-M3 rejects
any stamp-based fix.

## 3. Answers to the five milestones

| M | Answer | Detail |
|---|---|---|
| M1 | All five routes bound: edit path (two callers plus engine `setParams` at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:181), folder reload and single install, Define Pattern (plugins-photocraft/crates/engine-core/src/cmd/pattern_cmds.rs:199), Define Brush Preset (plugins-photocraft/crates/engine-paint/src/cmd/brush_cmds.rs:1774 and a second renderer at :1768; R08c cited :1773), R47's Navigator, Channels and Home recent thumbnails, automation previews (plugins-photocraft/crates/automation/src/files.rs:65-68) and `render_png_with_warnings` (:242) | m1 |
| M2 | Recipe in the first release; count 4 clicks; only changed pixels change; half-code bound; refusals keep named repairs (Image › Mode › RGB Color at plugins-photocraft/crates/ui-egui/src/menu_catalog.rs:183, Edit › Assign Profile at :151) | m2 |
| M3 | Owner: the outer placement, acting through the loader's `Loaded` state and a closure check beside source.rs:384. Plugin-free closures keep today's loaded caches | m3 |
| M4 | Count 12 first-release patches: H1, H2, H3, I, P, F0, A, VE, B, Q, F, L. F0 (minimal kit runtime) gives A, B and E runnable checks. V and E land together. H2 is scoped to plugin occurrences, so plugin-free users see count 0 intended changes | m4 |
| M5 | Count 19 routed, 72 gaps, 5 cannot, 4 unknown, reproduced. The count 19 now holds on RGB 8, 16 and 32 bits with the exact build installed. Cut ids: PC114 (peers), PC029 and PC039 (tray, per R08c), none removed by saved-result delivery | m5 |

R08c §9 items not covered above, decided here:
- S63 Export As preview (plugins-photocraft/crates/ui-egui/src/dialogs/export_dialog.rs:957) is an encoder call: Use
  family, placeholder on refusal, so the preview never shows a look the file then refuses.
- S32 Contact Sheet (plugins-photocraft/crates/engine-core/src/cmd/automate_cmds.rs:1029) commits pixels into a new
  document: class Authored, under r3 §6's destructive rule.
- Copy Merged failure: status message "Not copied: layer L uses filter A, which is not current." The image flavour
  is not written; no old bytes reused.
- Convert to Smart Object (S54): structure succeeds; the new outer cache starts `Loaded` if any child is not
  current, so Use refuses until the child is current.
- Font capture re-anchor from plugins-photocraft/crates/text/src/fonts.rs:204 (a struct) to the fallback list at
  :134 and :567.

## 4. Verdict per D08 r3 section after this set

| § | Verdict | Change |
|---|---|---|
| 0 | Revise | "Explicit Apply and a placed smart filter on RGB 8, 16 and 32-bit documents" becomes true only with M2 |
| 2 | Accept | — |
| 3 | Revise | Add M1 rows: typed pin, two edit callers, engine `setParams`, compare-and-insert, `replace` false |
| 4 | Accept | Add the `Loaded`/`Current` state to the Session row |
| 5.1 | Accept | Font re-anchor above |
| 5.3 | Revise | Narrow "recompute after reopen" to closures with a plugin occurrence (M3) |
| 6 | Revise | Display and Use families (M1); S63, S32, Copy Merged, Convert to Smart Object as above |
| 7 | Revise | Case 1 owner per M3; add F-M1a…f, F-M2a…f, F-M3 |
| 8 | Revise | Replace lines 266-275 with M2's recipe |
| 12 | Revise | Replace with M4's order |
| 13 | Revise | Qualify the count 19 as in M5; list cut ids |
| 14, 15 | Accept | — |

**Ready for a two-lead vote: yes, conditionally.** §8 and the count 19 depend on AM1 C4 and C5. If the leads
reject AM1, D08 r3's 32-bit-only route stands and §0 must say so.

## 5. Three required changes for D08 revision 4

1. Write-back: adopt M2's recipe and move Q before F (AM1 C4, C5; R42 changes 1 and 2).
2. Binding: the typed pin field and the Display/Use compositor split (M1), with the nested-child rule (M3).
3. Patches: M4's order with F0, VE as one landing, and H2 scoped to plugin occurrences with its no-plugin fixtures.

## 6. Vote sheet

| # | Decision | Chosen | Alternative | Only an installed-editor run can settle |
|---:|---|---|---|---|
| 1 | Where the pin lives | Typed field on `SmartFilter`, required by `recorded_params` | Pin inside `params` with merge rules | F-M1a, F-M1b: count 0 B calls after T-R and edit |
| 2 | Install collisions | One compare-and-insert; `replace` defaults to false | Keep default true, confirm in UI only | F-M1c folder twin report |
| 3 | Binding compositor readers | Private cache; Display and Use families | Classify count 173 calls by hand | No-plugin byte equality across all routes |
| 4 | Define Pattern and Brush | Use family, refuse when not current | Display with history marks | F-M1d, F-M1e libraries unchanged |
| 5 | Automation `.pcraft` previews | Omit previews, save continues | Refuse the save | Saved file opens without preview |
| 6 | Default-document write-back | Host recipe in first release (AM1 C4, C5) | r3: refuse, 32-bit only | F-M2a…c; real click count |
| 7 | Author opt-out of integer store | None in first release | R42's opt-out flag | Whether any plugin needs it |
| 8 | Selection mix domain | Linear associated (AM1 S5) | PhotoCraft straight mix like built-in filters | F-M2d; whether artists see the edge difference from built-in blur |
| 9 | Nested child owner | Outer placement; `Loaded` state; closure check on Use | r3: recompute every smart object after reopen | F-M3; decode cost on large nested documents |
| 10 | Display of a loaded cache with no plugin in the outer stack | Unmarked, as today | Decode children at open to mark them | Open-time cost |
| 11 | Making A, B, E checks runnable | F0 minimal kit runtime before A | Test-only placed-filter harness | T-R through F0 |
| 12 | V and E | One landing | V with a refusing interim view | Build of the merged patch |
| 13 | H2 scope | Plugin occurrences only; native pass-through and Rasterize fallback unchanged | Harden native paths too (R47 PC a, b) | No-plugin PSD and Rasterize fixtures byte-equal |
| 14 | D47's PC hardening patches | Owned by this list | Two lists | — |
| 15 | Count 19 qualification | RGB 8/16/32, exact build | 32-bit only | Each case's experiment in XPS.tsv |
| 16 | T-R blocker label on PC003, PC019, PC062, PC079 | Relabel to their remaining needs | Keep | — |

Prefer-removal notes: no author finish flag (7), no per-caller list (3), no decode at open (10).

## 7. What I could not verify

- Whether `file_cmds::import` of a child `.pcraft` re-renders any smart layer; I found no refresh in the decode
  path I read.
- The sRGB top-code decode: 1.0 in my double-pow arithmetic, 0.99999988 in R42's f32 pow. The recipe must pin it.
- R08c's mapping of PC029 and PC039 to the tray cut.
- H3's effect on native cancel and failure.
- Pixels copied out of display textures and screen capture stay outside the guarantee (R47 bypass 1).
- AM1 is an unreviewed draft. Everything in M2 and the widened count 19 rests on it.
