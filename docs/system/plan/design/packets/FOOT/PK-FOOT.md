# PK-FOOT · Cross-editor footage closing set

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-FOOT, file written 08:55 UTC, sha256 of the
> original `edeb0ad263ea2f0a…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 09:10 RV2-PK-FOOT · w5/RV2-PK-FOOT/RV2-PK-FOOT-final.md · f4d956e4a5825ddc · THREAD STOPPED.
> Exact residual: FC's single schema constant is also the "upgraded" test (format/src/lib.rs:86–88) and backup trigger
> (commands.rs:5824); .fcmod writes it directly (project_folder/editor.rs:727). Split into plain write 22, protected
> write 23, read max 23; decide "upgraded" and backup per project; either refuse protected links in .fcmod in release
> 1 or give the folder writer the same choice with a never-lowering floor; add fixtures (a)–(d). Persisted queue
> projects do not exist at the pin. **Delivered, not accepted.** Votes are in the V records; findings in the
> [register](../../LIMITS.md).

15 December 2026 · PK-FOOT · Sol Medium · Archbox · EffectCraft 212e73e0a0af · FilmCraft 9a5b06ca4b9f
· PhotoCraft f488dbacd4bb · source reading and arithmetic only; nothing built or run. Input SHA-256:
fa436877b8d95b6ece8f7eaa9ed3ffac15f23c926431de9a2669dcf1897f57a7  A8-1-footage-readers.md
6a5de128c560195df4cb1dad315bb608b3ca2da4cd3bc731a0de7af6ee4ae65f  D34-cross-editor-footage-r2.md
3bd55e241b4b0a2533353a825f33d78fe1d7e4dc170948f6a25623a6b66d7f86  D34-cross-editor-footage.md
0bcc05c1246992d562ab90c28a67f74367199dfe6857f0e54013f26c20fcee54  D40-validity-rule-r2.md
766f0135ecc93a1c3131446a5fce85d1b4513996079bb525d92c26aee156d4be  R34-three-chapter-review.md
d8071ffec38c5290a1751552c6247dc1a319e43da2ae1bd0000fdef7e94ccfce  R34b-footage-r2-recheck.md
2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23  cases.tsv


## First release

Keep qualified native-only PhotoCraft footage where the existing reader can prove the actual pixels and
their interpretation. Refuse protected documents in every footage reader, even if the exact plugin is approved
locally. Preserve editable source and parent state. A safe historical picture may appear in source details
after a fresh authority check. Show the failing occurrence, required pin when known, local approval state
and the remedy there. Opening, refreshing or relinking a parent executes no guest and prompts for no grant.
There is no new author surface. The protected file floor is a prerequisite for writing those documents.

| Reader | EffectCraft project as footage | FilmCraft project as footage | PhotoCraft document as footage |
|---|---|---|---|
| EffectCraft | Unsupported at the pin and first release. Internal precomps still work. | Unsupported at the pin and first release. | Today: full/reduced composite, outline and canvas-sized layers. Offer qualified native full and whole qualified native layer import. Reduced-only becomes source-details preview, so users lose timeline and export use. Unproved layers or full pictures go offline. Block protected layer import as a unit. Existing import has limited stack fidelity. |
| FilmCraft | Unsupported at the pin and first release. A separately rendered movie is ordinary media. | Unsupported at the pin and first release. Static Import Project copies items without a live link. | Today: full-origin PNG still. Offer qualified native full stills, with the actual preview and original export routes checked separately. Users lose playback and export from unproved legacy full saves and stale proxies. |
| PhotoCraft | No native Smart Object reader at the pin or first release. | No native Smart Object reader at the pin or first release. | Today: native embedded and linked children including saved surfaces. Offer a qualified native child closure. Preserve the editable link but withdraw parent pixels from protected, missing, cyclic or otherwise unproved children. |

Counts: nine cells, six already unsupported, three potentially enabled under a positive native gate.
The case set contains 300 unique IDs with 100 per prefix (counts). PR007, PR098, PR102, AE097 and PC101
are adjacent rendered-media or image cases. No sample credit for native file-as-footage follows from them.
Keep ordinary independent media import. A provenance-free PNG or movie may contain pixels from a failed
external producer. A later native edit or matching receipt cannot turn that old handoff into managed delivery.

Dispatch at the pins: plugins-effectcraft/crates/media/src/layered.rs:82,
plugins-filmcraft/crates/media/src/still.rs:59, plugins-filmcraft/crates/engine/src/project_import.rs:13 and
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:69, :77.

## Actual pixels and signal

- Before cache eligibility, inventory the entire document including hidden and bypassed records and supported
  descendants. A protected occurrence, unknown command/bake origin or unresolved child withholds admission.
  Resolve links in each child's context. Separately rebuild the expected contributing stages and verify their
  successful emission under the declared finish. A clean graph can coexist with a valid stale PNG or surface.
- The PhotoCraft producer owns native recomposition. Use the recomposed surface directly in PhotoCraft. For a
  legacy selected full PNG or supported layer/mask, compare against the frozen closure's native output after
  the same declared finish, or require a trusted native production binding covering the same facts. Where EC
  and FC lack a native evaluator, qualify by explicit PhotoCraft verification/re-save using existing custody.
  Trust must cover the actual qualified producer, successful emissions, closure and selected bytes plus
  interpretation. A self-authored receipt or packaged assertion supplies no trust. If this custody path is
  unavailable, withhold the route or use an explicitly verified independent ordinary bake. Batch EC layer
  evidence for the whole supported import, with no per-layer proof map or partial commit.
- Bind actual colour profile, transfer, range, reference scale, association domain, coverage, precision and
  grid at each native boundary. Preserve straight words separately when required. Reject unoffered hidden
  colour, exact float, HDR, scene depth or extra planes from a flat quantized PNG. Depth needs named units,
  polarity, invalid samples and grid relation. Check output after conversion and before native use. The
  declared finish belongs in source details.

| Owner | Actual taking path and required check |
|---|---|
| PhotoCraft producer | plugins-photocraft/crates/io/src/lib.rs:1529, :1561 and plugins-photocraft/crates/format/src/store.rs:705, :1221, :1266. Verify emitted native pixels and finalize evidence after actual archive/directory omissions and recovery inventory. |
| EffectCraft | plugins-effectcraft/crates/media/src/pcraft.rs:33, :56, :106–155, plugins-effectcraft/crates/engine/src/interchange/pcraft_import.rs:60. Qualify before outline or cache, compare actual decoded full output, verify layer/mask coverage order and associated compositor domain, and check the actual selected proxy at the queue. Probe and tile integrity cannot qualify pixels. A corrupt full never falls back to reduced. |
| FilmCraft | plugins-filmcraft/crates/media/src/still/pcraft.rs:16–30, plugins-filmcraft/crates/media/src/still.rs:289, plugins-filmcraft/crates/render/src/colorman.rs:72 and plugins-filmcraft/crates/frame/src/lib.rs:551. Verify decoded full-origin picture, ICC to sRGB RGBA8 and resolved working signal before Motion, including BT.2020 working primaries under SDR wide gamut (plugins-filmcraft/crates/color/src/spaces.rs:418). Associate once. Monitor and full-res export have distinct source selection. |
| PhotoCraft reader | plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:17, :44, :222, :285, :384 and plugins-photocraft/crates/compose/src/content.rs:82. Freeze recursive child versions before cache use, bind child and parent ICC even at equal formats, verify child surface and prevent stale adoption through Rasterize, Convert to Layers and export. |

Cold cost is a full-byte pass over each distinct input plus graph traversal, decode and signal conversion.
Legacy validation adds native recomposition and one comparison pass when verifying a saved rendition.
PhotoCraft can use its newly recomposed surface directly. Cache checked backings inside one immutable
evaluation. Packed 3840 × 2160 RGBA8 is 33,177,600 bytes and float RGBA is 132,710,400 bytes (arithmetic).
Comparing two packed RGBA8 planes in a separate pass reads 66,355,200 bytes (arithmetic).
No measured timing, compositor memory ceiling or portable trust is implied.

## Cutover and version fences

1. Ship and qualify refusing readers and their terminal routes while protected writes are disabled.
2. On every participating machine, close old sessions and cancel/drain old jobs. Prevent stale queues from
   resuming. Use disjoint Save As and keep old paths intact. Refuse any shared-path cutover that cannot be
   quiesced. Relative links need their original source context during transition.
3. Invalidate pre-gate memory and disk namespaces. Detach or quarantine unproved proxies, previews and saved
   Smart Object surfaces. Reopen with new readers and force reread before enabling protected writes. Failed
   refresh withdraws current pixels. Watchers and matching stamps schedule refresh and never establish
   validity. Explicit reload and final acquisition handle changes that background polls cannot see.
4. Enforce the PhotoCraft manifest floor 2 from first protected use, after last placement removal and through
   recovery. Omit both declarations and entries for `composite/preview.png` and `composite/full.png`.
   Protected thumbnails are UI history only. Verify actual final inventory. Pinned EC rejects the newer
   placed format (plugins-craft-libs/crates/doc/src/pcraft.rs:136 at 842aedc3b7fd); pinned FC parses the newer
   rendition envelope at :171 at 9ed0b22e4e41, then refuses the missing full member at
   plugins-filmcraft/crates/media/src/still/pcraft.rs:18. Pinned PC editable load refuses the raised version
   (plugins-craft-libs/crates/pcraft-format/src/migrate.rs:25 at a7dccb62a088). Its separate full-preview
   helper sees the missing declaration (plugins-photocraft/crates/format/src/store.rs:304).
5. Fence durable FilmCraft parent references with top-level `schema_version: 23` on the pinned baseline, or
   the next unused schema after rebase. This is a separate carrier, including typed offline references.
   FilmCraft pins craft-fcproj-format at 9ed0b22e4e41 (plugins-filmcraft/Cargo.lock:1860). Its table has
   21 migrations (count), so the pinned schema is 22 (arithmetic). Old native decode rejects newer schema
   before typed acceptance (plugins-craft-libs/crates/fcproj-format/src/lib.rs:16, :22, :70, :134;
   plugins-filmcraft/crates/format/src/lib.rs:115). Persist the floor in save, recovery and queue
   snapshots, separate recovery naming from old rotation, and keep the carrier disabled until covered.
   The shared writer currently emits the active schema for every save. Enabling the bump can therefore make
   other newly saved projects unreadable by old editors as well. An old-readable parent can emit a slate or
   use stale proxies/previews despite the placed-file omission. Cold and warm paths must both be tested.
6. Downgrade with a verified independent bake or a separate pre-conversion copy. A pre-open reader can retain
   prior pixels indefinitely. The fences protect new admission and managed paths within the cutover.

## Stable export commit

Acquire freshly resolved, fully rooted, stable source versions for the entire live transitive closure and
decode only that immutable backing, using the actual route's selected source. Concurrent external writes can
fracture a recursive capture. Require coordination covering the set during capture and a condition that holds
through actual publication. For first release refuse uncoordinated live sources where a stable version
cannot be enforced. A byte-identical held snapshot qualifies as its explicitly pinned version, with no
implicit switch from live export. Held descriptors, matching stamps and final digest comparisons alone leave
a mutation window after comparison.

Stage the whole output privately. Verify successful required emissions, pixels/signal and final members.
Serialize the authority, scope, cancellation and stable-live checks with the terminal destination commit.
On refusal or cancellation, discard the stage and preserve the prior destination. Keep sidecar, reimport,
clipboard and adoption behind their own valid delivery checks. A multi-file route requires a usable atomic
publication boundary for the set. Otherwise withhold it. D40 r2 supplies validity and roots; output owners
must wire the actual terminal routes before activation.

FilmCraft entry and bypass anchors: plugins-filmcraft/crates/engine/src/export_tools.rs:565 publishes
a sidecar early and :570 builds the full-res provider. plugins-filmcraft/crates/export/src/output.rs:36 and
:61 can open/truncate then flush or call a sink. Export Frame renders separately and optionally reimports
at plugins-filmcraft/crates/engine/src/keyboard.rs:657, :677, :681. The loading check cannot certify the
picture. Equivalent EC and PC adoption and export gates remain obligations.

## What closes the reviews

| Finding | Proposed disposition and first deciding test |
|---|---|
| L-044 / A6-O1, R34b native stale pixels and signal | Design revised by actual-emission binding and an independent protected inventory. With a native red graph plus a valid cached blue PNG and its matching receipt, demand red from a fresh checked emission or refusal. Repeat with a hidden protected layer, a corrupt full with good reduced, an EC mask, differing equal-format ICCs, FC SDR-wide working gamut, partial alpha and an unsupported depth peer. No installed closure yet. |
| R34 §2.1 and §2.3 / R34b managed handoffs | First-release managed routes refuse. Exercise EC missing-effect skip/failure and FC Export Frame fallback separately, then a fresh PhotoCraft result on the return leg. A successful receipt on the last leg cannot erase a failed/missing parent emission. Ordinary files with erased lineage remain outside managed credit. |
| R34 §2.2 and §2.4 / R34b cache, version and adoption | Change a linked grandchild under unchanged parent bytes, swap a warm proxy at equal stamps, deny or replace the exact package build, then exercise all taking routes and PhotoCraft adoption after reinstall. Old inherited pixels must not qualify. EC's watcher-failed probe must withdraw current pixels. FC export must check its actual full-res source independently of the monitor. |
| R34b companion and old readers / L-002, L-032, L-045 | Treat the D08 r2 epoch disagreement as retired in light of R34b's D08r3 §5.3 finding. D19 owns the permanent floor and omitted entries. Preserve that decision through recovery, independently prove the FilmCraft carrier fence and old autosave matcher separation, and test old cold and pre-open readers. Keep old F1–F3 prose superseded by current owning gates. |
| R34b stable capture and D40 r2 / L-033 and L-061 | Mutate during recursive capture and again after terminal comparison; cancel or revoke before publication. Current picture with guarded commit or explicit refusal, with prior destination byte-identical on failure. Reinstall the exact plugin after warming a pass-through and try Rasterize and Export As. This stays open at implementation level. |

Owners for the first release are the native reader and export owners in each editor, PhotoCraft's save
owner, FilmCraft's format owner and shared validity/custody owners. The architects can vote on the amended
design. Keep L-044 and implementation gates open until installed tests exercise the actual routes.
No managed Edit In, protected footage, live sibling evaluation, saved-only exception or proof map is required
for this release. Runtime disable versus uninstall, portable trust, platform coordination and costs are
unverified. The new admission may require manual native verification/re-save for otherwise legitimate legacy
work, and the first release can expose fewer ready-to-export links wherever verification is unavailable.

## Vote sheet

| Decision | Proposed vote | Alternative | Installed editor must settle |
|---|---|---|---|
| Footage scope | Native-only qualified intake in the three eligible cells; refuse protected use. | Ship cross-editor protected saved renditions immediately. | Retain native controls, refuse hidden placements and communicate every offline state without guest execution. |
| Actual legacy output | Native verified production/independent comparison, then bind actual decoded signal; withhold unproved paths. | Trust clean graph, full flag, CRC or loose receipt. | Stale full and cached layers, ICC/mask/alpha/depth sentinels, verification cost and legacy workload loss. |
| Old readers | Protected PhotoCraft floor 2 plus permanent omissions; FilmCraft parent floor 23 at this pin; gate a one-time cutover. | Keep old-readable parent and rely on source omission or side metadata. | Cold TooNew, warm proxy/preview, old autosave and still-open sessions. |
| Final delivery | Stage privately and require stable live version and current authority through commit; otherwise refuse. | Rehash before writing or silently export the last immutable snapshot. | Capture/commit race, revocation, cancellation and absence of partial output in every enabled sink. |
| Round trip | Defer managed round trips and keep independent ordinary media available. | Treat provenance-free intermediates as checked handoffs. | EC skipped effect and FC wrong-frame producer never gain managed credit through a fresh PhotoCraft edit. |
