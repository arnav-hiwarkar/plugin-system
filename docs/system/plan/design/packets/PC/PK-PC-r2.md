# PK-PC-r2 · PhotoCraft adapter, closing set revision 2

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-PC-r2, file written 09:07 UTC, sha256 of the
> original `5c38fb5726093f71…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: (none) **Delivered, not accepted.** Votes are in the V records; findings in the
> [register](../../LIMITS.md).

15 December 2026 · packet PK-PC-r2 · claude-opus-5-5 Medium · design role · editor pins plugins-photocraft
f488dbacd4bb, plugins-effectcraft 212e73e0a0af, plugins-filmcraft 9a5b06ca4b9f · inputs (sha256, first 16 hex):
PACKETS.md 0407f4e1315b6408, PK-PC-final.md 20e15c3a216fdbbd, RV-PK-PC-final.md 0d170cc2eb93ccb2,
AM1-operations-signal-amendment.md 3eba734758ddb944, D08-photocraft-r3.md 6d5c00e90fc85354, R08c-d08r3-recheck.md
6dc28da17f5e287c, R08b-d08r2-recheck.md 54e572f84ccdda6c, R42-signal-identity-review.md 13cc16ef80f4468e,
SINK1.tsv 0beb0cc3c2e1fa00, D47-output-routes.md a597d5d082a77899, R47-output-routes-review.md d620a85654610ed5,
cases.tsv 2b9705b1b5a2dbde, w5/XPS/XPS.tsv 0100f8b7f0e6e481. All cur/ files matched cur.MANIFEST.sha256. Source
reading and arithmetic only; nothing built or run.

Numbers are counts unless marked arithmetic. Milestones beside this file: PK-PC-r2-m1-store.md,
-m2-current-use.md, -m3-landing.md, -m4-replay.md. Unchanged parts of PK-PC-final.md stand and are not reopened:
typed pin on `SmartFilter`, the two edit callers, Define Pattern and Brush bindings, the 4-click route, linear
associated mix, no author finish flag, VE atomic, H2 scoped to plugin occurrences, D47's PC patches owned here.

## 1. Deciding findings

1. **The default document is transparency-locked.** File › New makes one Background with Lock Transparency on
   (plugins-photocraft/crates/doc/src/lib.rs:1201-1205; test at :1620-1625). Refusing locked targets would refuse
   the default document. So the lock goes inside the single store: alpha keeps its word, color is
   `encode(M/α_M)`, and the post-store alpha copy (plugins-photocraft/crates/engine-core/src/cmd/
   plugin_cmds.rs:138-142, copy at plugins-photocraft/crates/engine-core/src/filters.rs:584-587) is not reached
   by a kit result. White at α .001 over locked red stores opaque white, not opaque black.
2. **The half-code claim was false; the bound is now stated and not relied on.** At U8 bits 0x3b008080 the
   pinned writer (plugins-photocraft/crates/raster/src/lib.rs:492) stores 1 for exact 0.4999999701976776, error
   0.5000000298023224 code (arithmetic). The bound is 0.5 + 2^-16 code at U8 and 0.5 + 2^-8 at U16. Fixtures
   check equality with Q, not the bound.
3. **Linked sources are captured at every checked Use.** First-use-only proof let a same-stamp second export
   publish the old look. Now each checked Use reads each linked layered source in full, hashes it, and
   reuses a decode only on equal hash. The `Loaded`/`Current` flag remains for embedded sources only.
4. **Direct cache readers exist outside the compositor.** Profile conversion clones `smart.cache`
   (plugins-photocraft/crates/engine-core/src/cmd/color_cmds.rs:1717-1725) and CMYK split transforms it in place
   (plugins-photocraft/crates/compose/src/cmyk_split.rs:241). The field becomes private to the doc crate. The
   compiler, not a search count, finds every reader.
5. **Async exits are removed for plugin closures, not guarded.** Only the synchronous atomic write
   (plugins-photocraft/crates/engine-core/src/cmd/file_cmds/paths.rs:44) publishes, with the revocation epoch
   re-read before rename. Layer-file callbacks and GPU band sinks refuse for these documents.

## 2. Strongest counterexample and its answer

RV-PK-PC break 3. Reopen outer with linked `c.pcraft` whose plugin A paints red. Export: red, cache now
`Current` under r1. Replace `c.pcraft` (A paints green) keeping size and mtime. Export again: r1 publishes red.
Answer: per-Use capture by content. Fixture F-M3′ expects green on the second export, then a refusal naming
`Outer › c.pcraft › Filter A` after revoking A, with no file written.

The second strongest is new here: the locked Background. RV-PK-PC's "visibly refuse locked targets" would have
refused every default document. F-M2h on the default document decides it.

## 3. RV-PK-PC required changes: closed or refused

### Change 1 · write-back (L-011, L-053, L-057)

| Sub-item | Status | New text or reason |
|---|---|---|
| Pinned return spec with final-store fixtures | Closed | Recipe `PC-RGB-sRGB-int r2` (m1 steps 1–7), single store at raster/src/lib.rs:492/:497; F-M2a…k |
| Numeric error in the correct domain, binary32 allowance | Closed | "The stored code is exactly Q of the recipe's s″. Against exact s″·N it is within 0.5 + 2^-16 code at 8-bit and 0.5 + 2^-8 code at 16-bit. Pixels whose alpha stores as 0 are black and are outside any straight-color bound." |
| Rounded-zero alpha → black | Closed | m1 step 5 (unlocked). F-M2i |
| Lock in the single store **or** refuse locked targets | Closed, first option | m1 step 6: α word kept; color encode(sat(M/α_M)); α_M = 0 keeps original codes. F-M2h, F-M2j |
| Refuse locked targets | Refused | The default document is locked (doc/src/lib.rs:1204); refusing it removes the route the packet exists to provide |
| Mismatched known ICC → explicit conversion | Closed | "This filter needs sRGB here. Edit › Convert to Profile… → sRGB." (menu_catalog.rs:152). Assign Profile only for missing or wrong interpretation (:151). F-M2k |
| AM1 C4/C5 decided | Open to the leads | Vote rows 1–2. Everything in Change 1 rests on them |

### Change 2 · current use and publishing (L-022, L-033, L-061)

| Sub-item | Status | New text or reason |
|---|---|---|
| Closure from actual source at every current Use | Closed | m2 "Capture at each checked Use", steps 1–5 |
| Native fallback only for proven native-only closure | Closed | extra_cmds.rs:1087 fallback and H2 pass-through only on a native-only verdict from the capture. F-M3c |
| Bind snapshot, parents, result, authority through final handoff | Closed for sync writes | Proof held through rename; epoch re-read before rename. F-V4 |
| Private cache, Display and Checked | Closed | `SmartObject.cache` private; Display and Checked accessors only |
| Move direct writers and async endpoints, or defer | Closed: move direct, defer async | color_cmds.rs:1717-1725 and cmyk_split.rs:241 take Checked in VE (F-V1, F-V2). Layer-file callback export_dialog.rs:1564-1567 and GPU band sink automation/src/gpu.rs:230 refuse for plugin closures (F-V3) |
| Staged ownership to async publication | Refused | A new mechanism for a first release; deferral is simpler and loses no correct output |
| Test missing-pin child with empty outer stack | Closed | F-M3c |
| Test direct profile rasterization | Closed | F-V1 |
| Test queued export revoked before publish | Closed | F-V4 (sync) and F-V3 (streamed refused) |
| Native-only cost | Closed | One full read of each linked layered source per checked Use; decode on hash change. Flat images (PNG, JPEG, WebP, EXR) need none. Zero-decode promise withdrawn |

### Change 3 · runtime landing and release (R08c cycle, L-050)

| Sub-item | Status | New text or reason |
|---|---|---|
| Durable exact pin with the first real runtime | Closed | F0 and A merge into F0A. First release 11 landings, total 13 (arithmetic) |
| Inert legacy ID-only records | Closed | `LegacyUnpinned`: Display as history, Use refuses, save byte-for-byte, no upgrade, Remove only |
| VE atomic | Closed (unchanged) | — |
| Cold folder duplicates and reload under one boundary | Closed | Under the registry write lock: same digest no-op, different digest keeps the present one, cold twins insert none. `replace` parameter removed |
| T-R through preview and OK | Closed | F-M1a (filter_preview.rs:120), F-M1b (smart_ui.rs:210, filters.rs:181) in F0A |
| A/B/VE with a real placement before F | Closed | Order in m3 |
| H2 with native PSD and native Rasterize controls | Closed | Both byte-equal fixtures before H2 lands |
| Count 19 as conditional classification | Closed | "Routed, unverified" until each case passes a fixture for a named profile/depth/lock combination |
| Profile/depth validated before widening | Closed | No depth promotion in this set |
| PC111 fine-hair alpha and despill reference | Closed as requirement | Integer store alone does not credit PC111 |
| PC029/PC039 tray attribution | Closed by removal | XPS blocker is "-"; attribution withdrawn |

## 4. Replay summary (m4)

RV-PK-PC breaks under r2: 2 same, 5 refused, 1 correct, 0 wrong (r1: 1 same, 1 refused, 6 wrong), count, design
reading. R08c rows: 11 of 11 closed in design or words. §5.3 latency stays open. Coverage recomputed with case ids
as a set: 300 ids, 100 PC, symmetric difference 0; 19 routed, 72 gap, 5 cannot, 4 unknown.

## 5. Verdict per D08 r3 section after this set

| § | Verdict | Change |
|---|---|---|
| 0 | Revise | RGB 8/16 route only with `PC-RGB-sRGB-int r2` and AM1 C4/C5 |
| 2, 14, 15 | Accept | — |
| 3 | Revise | Typed pin, F0A, twin rule, `replace` removed, `LegacyUnpinned` |
| 4 | Revise | `Loaded`/`Current` for embedded only; linked capture per Use |
| 5.1 | Accept | Final-use read now mandatory on every checked Use; font re-anchor to fonts.rs:134, :567 |
| 5.3 | Revise | "Recompute after reopen" replaced by m2 capture; cost per Use stated |
| 6 | Revise | Private cache; direct writers in VE; S63 proof before proxy; async exits deferred |
| 7 | Revise | Add F-M1a…c′, g; F-M2a…k; F-M3′, n, c, e; F-V1…4 |
| 8 | Revise | Replace with m1 recipe |
| 12 | Revise | m3 order, 11 landings |
| 13 | Revise | m3 coverage wording |

**Ready for a two-lead vote: yes, on the rows below.** Rows 1–2 gate the 8/16-bit route. If the leads reject AM1
C4/C5, D08 r3's 32-bit-only route stands, §0 must say so, and F-M2 fixtures drop out.

## 6. Vote sheet

| # | Decision | Chosen | Alternative | Only an installed-editor run can settle |
|---:|---|---|---|---|
| 1 | Integer return in first release | Host-offered `PC-RGB-sRGB-int r2` (AM1 C4, C5) | 32-bit-only scope | F-M2a…g on default U8 and U16 |
| 2 | Lock Transparency | Inside the single store, alpha word kept | Refuse locked targets (kills the default document) | F-M2h, F-M2j on a new default document |
| 3 | Tagged non-sRGB | Refuse, repair Convert to Profile | Assign Profile as repair | F-M2k on a P3-tagged file |
| 4 | Linked source freshness | Content capture at every checked Use, decode on hash change | First-use proof with `Current` reuse | F-M3′; read and decode cost on large nested files |
| 5 | Native-only linked closures | Today's output, byte-equal, after capture | No capture (stale plugin closures escape) | F-M3n output parity, reads per Use |
| 6 | Direct cache readers | Private field, compiler-found, migrated in VE | Hide only `Layer::surface` | F-V1, F-V2 |
| 7 | Async and streamed exits | Refuse for plugin closures in first release | Staged ownership with publish-time recheck | F-V3, F-V4 |
| 8 | First runtime landing | F0A (runtime + pin + legacy retirement) | F0 then A with a temporary pin | T-R through preview and OK |
| 9 | Legacy ID-only records | Inert, Use refuses, Remove only | Re-pick to the installed package | F-M1g |
| 10 | Install collisions | Twin rule; `replace` removed | `replace` default false | F-M1c′ |
| 11 | Coverage | 19 routed, unverified; credit per passing combination | Credit 19 at RGB 8/16/32 | Per-case XPS experiments, PC111 first |

Prefer-removal notes: no locked-target refusal path, no async receipts, no re-pick flow, no `replace` flag, no
authority-keyed decode cache, no search-count census, no separate F0 landing.

## 7. Limits

- Unverified: the decoder list for "layered" linked sources; the S63 proxy construction line; whether headless
  `write_render` (plugins-photocraft/crates/automation/src/headless.rs:538) is synchronous.
- Not measured: per-Use read and hash latency on large linked files; decode cost on hash change.
- Lock branch at α_M = 0 keeps original codes. No built-in filter reference was read to confirm artists expect
  that. An installed run of F-M2j against a built-in blur settles it.
- Pixels copied from display textures, screen capture and OS clipboard after copy stay outside the guarantee
  (R47 bypasses 1 and 3).
- AM1 is a draft that has not been reviewed. Rows 1–3 rest on it.
- `file_cmds::import` of a child `.pcraft` re-rendering on import: still not proven for every importer.
