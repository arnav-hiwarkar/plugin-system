# PK-OWNER-r2 · Owner decision sheet, revision 2

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-OWNER-r2, file written 09:04 UTC, sha256 of
> the original `aae7870689efe6ec…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 09:04 done PK-OWNER-r2 · w5/PK-OWNER-r2/PK-OWNER-r2-final.md · aae7870689efe6ec · 36
> rows; 30 of 32 review items closed, 1 partial, 1 refused (keeps author opt-out removed); 10 defaults change; replay
> 0 wrong, 7 refused, 1 same. OD-35 fixed: revoke clears, only checked current result can be baked/exported; owner
> asked only about badged view (default clear). OD-31 explicit interpretation then host rounding accepted once, no
> author opt-out. OD-5 asks only where Wasmtime runs. Leads decide: opt-out removal before D41/D42 reconcile; OD-3
> storage; OD-35 default. **Delivered, not accepted.** Votes are in the V records; findings in the
> [register](../../LIMITS.md).

15 December 2026 · PK-OWNER-r2 · Opus Medium · Mac · editor pins EffectCraft 212e73e0a0af, FilmCraft 9a5b06ca4b9f,
PhotoCraft f488dbacd4bb (from the brief; no editor source read for this sheet) · sha256 first 16 hex: PACKETS
0407f4e1315b6408, PK-OWNER final d03a59e48b6eec24, RV-PK-OWNER final 1b395b35d7249069, PK-EC final
00e09fa71f5614bf, PK-SIG-R final b1449a322135acad, OD1 43899f985c5812d5, OD2 27fe25958d8d7dac, D43 r2
d412ef4bc487d97f, D47 a597d5d082a77899, D48 3472462fbe0f328d, R40b 5c431df34803226f, R41 97b9ec999aea53b2,
R42 13cc16ef80f4468e, R08c 6dc28da17f5e287c, cases.tsv 2b9705b1b5a2dbde (300 ids loaded as a set; 14 of 14 cited
present) · plugins-home 1ee6f19 for D115 · source reading and arithmetic only; nothing built or run.
Draft for the two leads. It has not been sent to the owner. Milestones: M1 changes, M2 sheet, M3 replay.

## Summary in ten lines

1. 36 owner decisions (count): 7 needed now, 10 block the first build, 19 can wait. Same rows and order as r1.
2. The review's 32 change items (count): 30 closed, 1 partly closed, 1 refused (author opt-out on OD-31).
3. Ten defaults or default texts change from OD2 (count): OD-3, 5, 8, 9, 13, 20, 24, 31, 32, 35. Each needs a word.
4. OD-35 now asks one thing: may an old picture stay visible, badged, while its build is missing? Default: clear.
5. Under every OD-35 answer, revocation clears, and only a checked current result can be baked or exported.
6. OD-31: interpretation first, host rounding, artist accepts once; no author opt-out, as PK-EC and PK-SIG-R vote.
7. OD-5 keeps guarded Wasmtime (D115) and asks only where it runs; inside the editor is a proposal pending X1.
8. OD-8 is licences only, OD-24 the file cap only; separate model files and a fixed pool are stated, not asked.
9. Four unsafe shortcuts are gone from the options: silent skip, silent conversion, "as today", copied consent.
10. Replay of the review's eight challenges: 0 wrong, 7 refused, 1 same on paper (was 4 wrong).

**How to answer.** One line each, for example "OD-31: b". You may also write "orphans: leads" (see below).
Silence keeps a default only as a working assumption for paper design. Silence never authorizes builds, signing,
permission changes or publication; OD-9 needs your word.

**Proposed priorities (editorial pick, not a ranking from data):** OD-9, OD-17, OD-31, OD-5, OD-35. OD-35 takes
the place OD2 gave OD-29.

## The sheet

Rows 1–7: needed now. Rows 8–17: block the first build. Rows 18–36: can wait. P0 to P9 are the plan's phases.

| # | ID | Question (18 words or fewer) | Options | Default if you say nothing | What it blocks | Reversible later |
|---|---|---|---|---|---|---|
| 1 | OD-9 | May the team run installed editors and make signed measurement builds? | (a) yes, P0–P2, no pushes; (b) only after each plan is shown to you; (c) no | none until you answer | All evidence; P0 exit | yes |
| 2 | OD-36 | Is the in-app download path out, and does the Plugins window stay in scope? | (a) local files only in this run, window stays, later download policy left open; (b) download path kept in this run; (c) window also out | (a) | Scope of contract r3; UI chapters | yes |
| 3 | OD-29 | Accept the After Effects corrections, the Premiere third pass, a Photoshop third pass and missing categories? | (a) accept all; (b) accept corrections only; (c) keep lists as they are | (a) | Crosswalks, coverage counts, OD-12 | yes; each change reruns the coverage counts |
| 4 | OD-28 | In other apps' web builds, do plugins get a browser tier or a named refusal? | (a) refuse by name per host; (b) browser-engine Worker tier; (c) bundled interpreter | (a) | Contract r3; web runtime | yes |
| 5 | OD-31 | On an 8-bit or 16-bit document, may plugins write back through a visible host rounding? | (a) refuse until the user converts to 32-bit; (b) unmanaged input first gets an explicit interpretation; the host offers a registered rounding; the artist accepts once per placement; the same recipe binds the selection mix; unchanged pixels keep their stored words | (b) (changed) | First plugin; PhotoCraft first release | yes |
| 6 | OD-5 | Guest code uses guarded Wasmtime. Must it run inside the editor or a separate signed runner? | (a) decide after the signed-build test, inside the editor proposed; (b) separate signed runner now; (c) reopen and use an interpreter | (a) (changed) | Runtime chapter; P7 kernels | yes until P7 |
| 7 | OD-17 | If a plugin is missing, unapproved or fails, does export stop by name? | (a) stop by name; the missing part shows cleared and named; a bypass makes a new, visibly marked edit; (b) stop, no bypass | (a) | Public release; export routes | yes before a public build |
| 8 | OD-1 | Does the API 4 proof replace old API 3 milestone steps 1, 3, 4 and 5? | (a) yes, keep retirement tests; (b) run both | (a) | P1 | yes |
| 9 | OD-3 | Approve file versions, old-build refusal, support terms and how long operation revisions stay available? | (a) version bump, mixed versions locked; every shipped file version stays readable and every pinned operation revision stays available; new placements bind the newest; (b) as (a) with a fixed support window per version; (c) defer and hold P3 | (a) (changed) | P0 locks, P3 data, host operation pins | no, once files ship |
| 10 | OD-4 | Name the shared-code destination now, and reserve format numbers later? | (a) name craft-libs now, no push; (b) decide at P3 | (a) | P1 | yes |
| 11 | OD-11 | Will you forward native fixes upstream yourself, or do they stay in our forks? | (a) you forward P0 fixes; (b) they stay in forks | (a) | nothing; P0 entry discussion only | yes |
| 12 | OD-21 | After a crash or rollback, where does recovered plugin work live? | (a) new recovery folders old builds ignore; (b) inside existing recovery files | (a) | Every durable write | no, once files ship |
| 13 | OD-33 | When the document changed under a plugin edit, may it retry or apply only part? | (a) refuse whole, offer a fresh run; (b) retry automatically; (c) apply parts still valid | (a) | Edit contract; batch runs | yes |
| 14 | OD-34 | At cutover, which old in-editor paths are removed, and which stay as gated host features? | (a) remove loaders and the legacy effect helper; automation, MCP, command line and Blender stay but refuse while an affected placement exists; (b) remove every script route; (c) keep all until P6 | (a) | P2 entry, P6 | no, once code is removed |
| 15 | OD-35 | When the exact plugin build is missing, may its old picture stay visible, badged? | (a) clear it and mark unavailable; (b) badged view only, with a valid pin and a fresh display check. Under both: revocation or a lost pin clears it; only a checked current result from the authorized exact build becomes pixels or leaves the editor | (a) (changed) | PhotoCraft P2; saved results | yes |
| 16 | OD-37 | May old plugin records with only an id bind automatically to an installed plugin? | (a) no, the user picks once and a new pin is recorded; (b) bind to the only installed match | (a) | PhotoCraft P4 loads, recorded actions | yes |
| 17 | OD-38 | Where a destination cannot publish a file set at once, refuse or allow incomplete sets? | (a) refuse before writing; (b) write and warn | (a) | Export changes in all three editors | yes |
| 18 | OD-2 | Design PhotoCraft fully now, and qualify it separately in P4? | (a) yes, at the cost of PhotoCraft design time before any proof; (b) defer PhotoCraft design | (a) | P4 | yes |
| 19 | OD-6 | Keep the no-network rule, or allow manual hand-off or host-brokered requests? | (a) keep, 0 rows gained; (b) easier manual file hand-off, about 31 rows (estimate); (c) brokered requests to approved destinations, about 38 rows (estimate) | (a) | 24 ranked targets; P9 | yes |
| 20 | OD-7 | In PhotoCraft's web build: Worker tier, bundled interpreter, or a stated loss? | (a) Worker if the test passes in that host, else stated loss; no interpreter fallback (D160 stands); (b) interpreter; (c) no plugins on web | (a) | PhotoCraft web, P6 | yes |
| 21 | OD-8 | Which model weight licences are allowed? | (a) 8 ids: EffectCraft's 7 plus CC-BY-4.0; code-only grants refused; (b) also code-only grants; (c) defer to P9. Fixed in release 1: weights in a separate local model file; people-derived data stays on hold | (a) (changed) | P9 model jobs | yes |
| 22 | OD-10 | Do repeated GPU shared-memory reads count against the per-pixel visit cap? | (a) count every read; (b) count once per tile | (a) | P7 temporal | yes |
| 23 | OD-12 | What may the first release promise while most target rows lack a route? | (a) hold claims until P5 passes in all three; (b) promise per editor as each passes. Today (OD2, 15 Dec): 30 of 600 rows routed on paper, 83 need native change, 406 gaps | (a) | P6 | no, once promised |
| 24 | OD-13 | Host VST3, AU and CLAP audio plugins, or exclude them in writing? | (a) exclude in writing; cost: none of those plugins run; (b) plan a host bridge; cost: a native bridge and its own sandbox | (a) (changed; none before) | Audio rows | yes |
| 25 | OD-14 | May licence checks go online, or only use offline licence files? | (a) offline files only; (b) online checks | (a) | Commercial authors | yes |
| 26 | OD-15 | May plugins drive control hardware or send live picture and sound to output devices? | (a) reserved and refused; (b) host-owned devices only; (c) allow | (a) | 11 "cannot" rows; P8 | yes |
| 27 | OD-16 | May plugins run scripts or link directly to other running apps? | (a) no: typed host edits, manual file round trip; (b) recorded guest actions; (c) live links | (a) | P8; AE077–AE088 | yes |
| 28 | OD-19 | At cutover, may an old plugin block rendering until the user acts? | (a) yes, named; (b) render without it | (a) | P6 | no, after cutover |
| 29 | OD-20 | With no window (batch, command line, farm), which plugins run? | (a) only plugins enabled and consented on that machine and profile, others refused by name; (b) none | (a) (changed; none before); farm renders fail without local consent | Public release; farm rows | yes |
| 30 | OD-22 | Should plugin audio follow time remapping in EffectCraft? | (a) no, uncoupled like native; (b) yes | (a) | P7 sound | yes |
| 31 | OD-23 | May code-free content packs exceed 512 MiB? | (a) up to 4 GiB; (b) keep 512 MiB | (a) | P8 | yes |
| 32 | OD-24 | What size cap applies to one model file? | (a) 4 GiB, holds SD 1.5 parts and Whisper large; (b) 1 GiB, holds the three defaults; (c) defer to P9. Fixed in release 1: no models inside a plugin file; the memory pool does not grow | (a) (changed) | P9 large models | yes |
| 33 | OD-25 | Move PhotoCraft to manifest 2 the first time a file holds a plugin? | (a) yes, keep a legacy original; (b) stay on manifest 1 | (a) | P4 | no, once files ship |
| 34 | OD-26 | Per codec, platform and direction: host codec, vetted vendor or local code, or withhold? | (a) withhold until implementation, licence, patent and bundling responsibility are assigned; (b) host codec; (c) vetted vendor binary | (a) | P9 decode; PR083, PR087 | yes |
| 35 | OD-30 | Does the first release include live guest audio, and where would it run? | (a) offline audio only until P9; cost: no live plugin audio in release 1; (b) live in a runner; (c) live in the editor | (a) | P9; SoundCraft cells | yes |
| 36 | OD-32 | Accept the generated-media trial for plugin-made clips, or defer it? | (a) accept the whole trial: ProRes LT MOV in EffectCraft and FilmCraft, mono float WAV where qualified, embedded integer raster in PhotoCraft; next to the project with a durable override; private PhotoCraft staging; Collect for transfer; caps below; deletion only when custody is closed; (b) defer to P9 | (a) (changed) | Generated media jobs, P9 | yes |

Caps for OD-32 (a) (arithmetic, GiB = 2^30 bytes): one job 4 GiB; one document 3 × 4 = 12 GiB; staging 4 × 4 = 16
GiB; free-space floor max(8 GiB, 5 % of the volume, rounded up). Source D43 r2:133–136.

## Where each change comes from

- OD-35 (row 15): R40b:214–217, :232; D47:65–72 (V and O rows), :316–318, :365–366. Old (b) labelled export and
  (c) "as today" removed. OD-18 stays merged here.
- OD-17 (row 7): D47:72, O row "only an explicit undoable bypass produces a new request, visibly marked"; V row
  "otherwise clear and mark unavailable".
- OD-31 (row 5): R42:62 (row 4, interpretation), :214–217; R08c:14–16, :139–144, :234–237. Opt-out dropped:
  PK-EC final vote line 77 and PK-SIG-R final vote row C4.
- OD-5 (row 6): plugins-home docs/system/decisions.md:134 (D115) names guarded Wasmtime with epochs and leaves the
  process open. OD2:104–115.
- OD-3 (row 9): R41:183, :193 block host operations until retention and new-placement binding are stated.
- OD-20 (row 29): OD1:196–201 option (a). Own-data consent (O7) stays with the owner and is not delegated.
- OD-8, OD-24 (rows 21, 32): D48:186–187, :293–296, :319–335. 7 + 1 = 8 licence ids (arithmetic). Today on paper
  2 routed + 2 native change + 35 gaps = 39 model rows (count). Licence sufficiency is for owner and counsel.
- OD-32 (row 36): D43 r2:126–136, :272–276. OD2's r1 text is superseded.
- OD-12 (row 23): OD2:29, dated 15 December: EffectCraft 12 + FilmCraft 18 + PhotoCraft 0 = 30 of 600 routed
  (arithmetic); about 229 after five packages is an estimate.
- OD-7, OD-34, OD-11 (rows 20, 14, 11): OD2:120–126 (D160), :85–90, :28.
- OD-13, OD-30 (rows 24, 35): costs added; OD-13 (c) "leave unstated" removed. OD-6 row estimates (31, 38) have no
  row inputs in this read set.
- All other rows: wording and defaults from OD2 §1 and §6; options from OD1 §§2–10.

## Not owner rows (for the leads)

- Six old owner choices with no row (OD2:149–164). If the owner writes "orphans: leads", the leads take O5 debug
  symbols in packages, O6 Job lifetime cap, O9 picked-file size, O10 saved folder locations and O17 whether every
  new public operation needs the owner. O7 own data and frames without a consent family stays the owner's, pending.
- Editor upgrades: who declares them compatible and how a bad declaration is withdrawn (R40b:229, blocked).
- Suspension per digest per session; a panel extension surface; revoke order for committed jobs.
- D41's 26 operations under O17; D41/D42 conflicts C1–C7 (R42:220–233); R08c's linked-child refusal owner and
  the two unbound preset routes (R08c:14, :226).
- Proposed tests for OD-35 (none run): render A in PhotoCraft, revoke A, with warm and with purged cache try
  Rasterize, Convert to Layers with one and with several children, and ORA export. Expect no layer change, no
  undo entry, no child fallback and no output. Repeat with current authorized A: success. Rasterize today reads
  the warm cache directly (plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1077–1094, cited from the
  review, not reread here).
- Gate ids moved here from the sheet: X1 signed-build test (OD-5, OD-9), SINK1 80 unbound routes (OD-17, OD-34),
  GAP1 coverage (OD-12, OD-29), NET1 (OD-6, OD-29).

## Required changes from the review

RC1 OD-35 and baking: 8 items, all closed (rows 7, 13, 15; tests above).
RC2 authority and provenance: 8 items, all closed (how to answer; rows 1, 2, 6, 11, 29; leads section; summary).
RC3 complete answers: 16 items, 14 closed, 1 partly, 1 refused.
- Partly (gate ids, "PC"): PhotoCraft, EffectCraft, FilmCraft spelled out; phase names kept because the packet
  requires a "what it blocks" column and phases are the plan's words; other gate ids moved to the leads section.
- Refused (OD-31 optional author refusal): removed instead. PK-EC and PK-SIG-R both drop it; it adds an author
  concept and a second refusal path for the same pixels, and no source gives a plugin that needs it.
Per-item new text is in M1 (PK-OWNER-r2-m1-changes.md).

## Replay of the review's eight challenges

| # | Challenge | Before | Now | Deciding r2 text |
|---|---|---|---|---|
| 1 | OD-35(a): revoke, Rasterize warm cache, export ORA | wrong | refused | only a checked current result becomes pixels or leaves |
| 2 | OD-35(b): purge, revoke, labelled export, Convert to Layers | wrong | refused | labelled export gone; revocation clears under both |
| 3 | OD-31(b): unmanaged 8-bit EffectCraft, no interpretation | wrong | refused | interpretation first |
| 4 | OD-31(b): tagged PhotoCraft integer, identity, partial selection | same | same | unchanged pixels keep stored words; recipe binds mix |
| 5 | OD-33(a): finish on a newer revision | refused | refused | unchanged |
| 6 | OD-20(a): consent copied to another profile, headless | wrong | refused | consent on that machine and profile |
| 7 | OD-37(a): id-only record, cancel the pick | refused | refused | unchanged |
| 8 | OD-38(a): multi-file export without set publication | refused | refused | unchanged |

Count: 0 wrong, 7 refused, 1 same (was 4, 3, 1). On paper only.

## Vote sheet

| Decision | Chosen | Alternative | Only a run in an installed editor could settle |
|---|---|---|---|
| Circulation | Send r2 to the owner after the two-lead vote | Hold for another review | — |
| OD-35 | One fixed baking rule; ask only about a badged view; default clear | Badged view while missing (b) | Warm and purged Rasterize, Convert to Layers and ORA export refuse after revocation |
| OD-31 | Interpretation first, host rounding, artist accepts once, no author opt-out | Keep author opt-out (R42) | 3 menu clicks + OK = 4 if the choice is in the OK dialog, 5 if separate; identity changes 0 words (target) |
| OD-5 | Keep guarded Wasmtime; placement after X1, editor proposed | Commit placement now | Signed macOS startup and recovery with the engine in each placement |
| OD-3 | Keep every shipped version and pinned revision; new placements bind newest | Fixed support window; defer | — |
| OD-20 | Local enabled consent on that machine and profile | Refuse all windowless runs | A project copied to a second profile refuses by name |
| OD-8, OD-24 | Licence row and cap row apart; separate files and fixed pool stated | One combined custody row | Load memory of the three default models; 2 GB/s hashing is an estimate, unmeasured (D48:333) |
| OD-32 | Whole D43 r2 trial or defer | Per-item choices | Profile round trips, out-of-space and floor behaviour |
| Unsafe shortcuts | Removed from options | Keep for completeness | — |
| Remove rather than add | No new row, mechanism or permission; author lines +0 | — | — |

What the leads must decide: whether to drop the OD-31 author opt-out here before D41/D42 reconcile; whether OD-3's
keep-everything default is acceptable storage; whether OD-35 should default to clear or to the badged view.
Not verified: any editor behaviour, all estimates (OD-6 rows, 229 routes, hashing), legal sufficiency of licences,
the PhotoCraft source lines cited only through the review.
