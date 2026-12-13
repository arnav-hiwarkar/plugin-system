# W7 · Eight compatibility and recovery changes

13 December 2026 · **Paper** rules and tests. **Source** checked against plugins-home
`5150436` and [N3 lines 184–215](N3-needs-integration.md) with its [verdicts](N3-needs-integration.tsv).
Before ranges below refer to that commit. After ranges refer to the seven edited chapters
under `docs/system/`. No conflict found with a numbered decision. No C04 label in these
chapters, so no grade changed. Undoing a block and embedding a deny list remain owner questions.

## Changes and controls

| # | Before → after | Gate, expected result and null outcome |
|---|---|---|
| 1 · X60, X57 | `engine.md:444–466,493–505` → `465–487,506–528`. `permissions.md:1324–1330,1454–1456,1492–1496` → `1327–1351,1475–1478,1518–1522`. `persistence.md:1006–1013` → `1006–1014`. `roadmap.md:73` → `73,120–134` | E2. One digest block reaches two hosts × two profiles. Stop new work, fills and undelivered hits. Keep the winning receipt. Reinstall stays Blocked. Off alone would allow Enable. Blocking everything loses the sibling marker. |
| 2 · X61 | `engine.md:240–241,416–432,466,1033–1035` → `244–245,420–452,487,1056–1058`. `permissions.md:1068` → `1068–1069`. `roadmap.md:68,72` → `108–118` | Kit and E1. Register bounded safe Rust with fuzzing or guarded host Wasm before even preview parsing. Remove the unsafe wire cast exception. An unregistered reader receives zero bytes. Refuse malformed, stuck and faulty readers without an edit. Refusing every font loses the known advance. |
| 3 · X56 | `engine.md:129,1051–1063,1117–1118` → `130,1074–1093,1147–1149`. `kinds.md:2102` → `2102–2103`. `tooling.md:1669,1672` → `1688,1691`. `roadmap.md:68` → `92–97` | Kit. Engine 1117 and tooling 1669 already agree on appending only to CraftCall. Engine 922 fixes Wasm spans at 16 bytes. Require API 5 for a span change. Engine 1063 and 1122 fix compute requests. Only open records admit ignorable suffixes after padding. A reader consuming old padding returns false for the missing true default. A blanket rejection loses revision 1 and explicit false. |
| 4 · R01, R18 | `engine.md:120–122` → `120–123`. `adapter.md:1547,1604–1607` → `1550–1552,1621–1626`. `tooling.md:1800–1804` → `1819–1841`. `roadmap.md:68,79,85` → `98–102` | Kit → E8/F5. Freeze reader binaries and digests, lock, offers, fixtures, expected outputs and refusals. Self-comparison misses a regenerated default or substituted inspector. A dispatch-only check accepts the first plane after the second succeeds. Require unchanged fixtures and correct decoded output to pass. |
| 5 · R07 | `adapter.md:1519–1528,1558–1564` → `1519–1531,1614–1619`. `engine.md:180–185` → `181–189`. `roadmap.md:68` → `98–99` | Kit/A2 and target C7. Publish API and descriptor pairs, registry coverage, package formats and validation profiles. A binder ignoring APIs accepts a missing API 4. Require `NotHosted::Api` and a matching slot after restoration. |
| 6 · R15 | `permissions.md:1465–1473,1492–1496` → `1487–1499,1518–1530`. `tooling.md:744–749,783` → `762–768,802` | First licence gate. The chosen signed prefix is ASCII `craft.licence` followed by format byte 1. Reject other purposes and formats even if signed. Never recycle a feature name. Returning None for every file loses the valid Licensed result and disjoint trial sets. |
| 7 · R08 | `tooling.md:534–535,598–603,1800–1801` → `536–538,601–621,1819–1821`. `adapter.md:1578` → `1583–1584`. `roadmap.md:68` → `103–106` | Kit step 33. Compare both packages against both offers. Fail each unrecorded lost entry, app, target and slot or promised path. A check for any surviving slot passes desktop despite web loss. Require the named loss and a clean pass after restoration. |
| 8 · R14 | `persistence.md:1350–1364` → `1351–1389`. `permissions.md:1090` → `1091–1092`. `engine.md:315` → `319`. `tooling.md:125–126,185,387,444` → `125–128,187,389,446`. `adapter.md:1623` → `1643` | C14 at the first retained store. Declare ID and version per package, check each authorized index. Interrupt a switch, race an old writer, roll back and revoke. Require Conflict on the stale write and Unsupported on incompatible reopen. Refusing every read fails the old and new page checks. |

**Counterexample.** The expiry-only case remains Active with the same grant and free result.
Blocking first yields Blocked while licensed and still Blocked after expiry. Expiring first
leaves the free result until the block. Neither order permits subsequent guest execution.
The host independently reads and saves the Q16 slot with identical ID, bypass, version and
opaque bytes even after removal. This is the D25, D155, D192 and D195 boundary.

## Source trace

- N3 F2 → stop a harmful build → `missing:plugins.block_build` (host only, family none).
  In plugins-craft-extensions `7c9c70be34e1`, `crates/ext-store/src/store.rs:161–205`
  `install_staged` enables by ID. In plugins-effectcraft `c365cc90aa69`, check native
  reopen at `crates/project/src/item.rs:398` `from_json_repaired`, cache identity at
  `crates/render/src/cache.rs:764` `layer_key` and output at
  `crates/engine/src/output_guard.rs:906` `write_output_with`. Use control 1.
- N3 F3 → resolve a packaged font → `cx.fonts()` (SDK 3521, none). Same kit
  `store.rs:164–167` calls `ThemeFile::parse` in `crates/ext-core/src/palette.rs:186`
  for a theme. Same EC pin, `crates/text/src/fonts.rs:415` `add_font_data` reads
  face bytes. Neither seam establishes decoder qualification. Use control 2.
- N3 R02, R03, R07, R08 and R18 → keep an effect usable across builds → `bind`
  (static, none), then `raster.effect` (common::OwnFrames). Same EC pin,
  `crates/render/src/pipeline.rs:820` `run_effect_stack` and the writer above.
  In plugins-filmcraft `05825bc05f5a`, `crates/export/src/pipeline.rs:288`
  `Pipeline::frame` supplies frame bytes. Use controls 3–5 and 7.
- N3 R15 and R14 → reopen a project after expiry or rollback → `cx.entitlement()`
  and `cx.store(scope).index()` (SDK 4613, 4551, none for synthetic nonsensitive data).
  Native open is the EC seam above. No verified app implementation of either service
  at these pins. Use controls 6 and 8. No grant or guest network route was added.

## Measured checks

At 14:32 and 14:38 UTC, from plugins-home, the following command exited 0 both times.

```text
cargo run -q -j 3 --manifest-path "$PWD/tools/xtask/Cargo.toml" -- joins "$PWD/docs"
```

Live output went from 777 to 779 lines while `034c168`, `d7df276` and `94c9e71`
changed installed joins. With the same tables at `94c9e71`, the seven original chapters
and the seven edited chapters each produced 779 lines, byte-identical to the live after
run (SHA-256 `68e90c14aae117c4003085a880ff11c6fe5aa8b0a5bf12a46be5ef7e802d5266`).
The validator's term extractor added `blocked.json`, `confined`, `craft.licence`,
`saferust`, `store.index_schema` and `store.index_version`. It removed zero terms.
No heading changed. Fixed-string checks found each of 14 definition markers once
across the seven chapters. The two superseded version rules had zero matches.
The scoped whitespace check passed.

**Unverified.** No implementation, guest, app, fuzz target, qualification, licence
signature or archived runtime test ran. E2 uses an L0 native marker with a second
test host. E3 and F5 owe real guest and paired app proof. The proposed decoder
closures and performance of checked wire reads still need measurement.

All 72 changed output lines follow in diff order. The controlled W7 comparison had zero.

```diff
-deckcraft	100	97	0	0	3	0	77	88	0
-designcraft	100	0	98	2	0	0	57	97	0
+deckcraft	100	95	2	0	3	0	75	87	0
+designcraft	100	0	98	2	0	0	56	97	0
-filmcraft	100	42	44	13	1	0	53	94	0
-gridcraft	100	0	76	24	0	0	104	100	0
+filmcraft	100	42	44	13	1	0	60	94	0
+gridcraft	100	4	72	24	0	0	104	100	0
-mailcraft	100	0	47	53	0	0	126	100	0
+mailcraft	100	3	44	53	0	0	126	100	0
-notecraft	100	9	89	1	1	0	45	93	0
-pdfcraft	100	95	0	1	4	0	70	90	0
+notecraft	100	9	89	1	1	0	46	93	0
+pdfcraft	100	93	2	1	4	0	68	90	0
-soundcraft-protools	100	0	94	6	0	0	19	18	0
+soundcraft-protools	100	0	94	6	0	0	20	19	0
-wordcraft	100	0	95	0	5	0	31	85	0
+wordcraft	100	0	95	0	5	0	32	85	0
-SC-03	145
+SC-03	144
-SC-02	127
+SC-02	126
-SC-07	77
+SC-07	76
-F-27	57
-GC-15	57
+GC-15	59
+F-27	58
+GC-43	54
+F-03	51
-F-03	49
-GC-43	47
-SC-14	45
+MA-01	47
+SC-14	44
-MA-01	43
+SC-06	36
-SC-06	35
+F-05	29
+F-12	28
-F-05	27
-F-12	27
+F-10	22
-F-10	20
+MA-02	18
+F-04	17
-MA-02	17
+MA-10	17
-F-04	16
-MA-10	15
+MA-32	15
-MA-32	14
+MA-13	14
+GC-28	13
-GC-28	12
+F-37	11
+GC-27	11
-F-37	10
-GC-27	10
-MA-13	10
+GC-05	8
-GC-05	7
+GC-46	7
+F-31	6
-GC-46	6
+F-28	5
+GC-47	5
-F-28	4
-GC-47	4
-F-31	2
+SC-20	1
+SC-21	1
```
