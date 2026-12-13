# P14 · LightCraft LC082

## Round 9 · 13 December 2026 UTC

**Paper result.** LC082 schedules all 16 subsets of four rendered baseline keys before each named edit at each wide and tight position. The model rejects [RB172's mixed-residence exposure host](../RB172-lc-review.md) on **8/8** draws. Removing the new roots lets it pass **8/8**. [LC082](lightcraft.tsv#L83) alone changes from `0032015abdd54bde` to `3af67a0a25465ede`. The [manifest](gates-lightcraft.tsv#L2) names RB191 for correctness and RB192 for recomputation.

### X70(4) · What is resident when the edit is issued

A photographer picks the film base, then adjusts the crop and recipe on the master or a virtual copy. `interact@1` supplies the pick. `raster.effect`, `plan`, `Raster::kernels` and `g.kernel` invert the supplied input before native geometry. The guest permission is `none`. A do-nothing entry leaves the negative, including its film border, unchanged. The pinned source for the recipe and History step is `plugins-lightcraft@97d2fe48064c:crates/engine/src/lib.rs:1560–1592`. The wide and tight rectangles, sink sizes and operand arithmetic follow [Round 8 geometry](#x71--issued-edits-and-cache-state). [Picking workflow](../../../needs/checks/lightcraft-workflows.md#L152) · [Interaction](../../../ui.md#L389) · [Compute](../../../compute.md#L859)

**Baseline keys.** A is the master with its original left pick. B is the copy with its original right pick. The subscript is absolute within this matrix. 0 is centred and 1 is shifted. All four keys use F0, baseline strength, 0 EV, Normal, the original pick of that record and the exact rectangle. Bit 0 is A0, bit 1 is A1, bit 2 is B0 and bit 3 is B1. A bit denotes residence in the selected rendered tier at issue. This table applies independently on every listed path, for both active records and each action arm below.

| Position | Rendered paths | E | O | S | Y | V | K | F |
|---|---:|---|---|---|---|---|---|---|
| Wide centred | 16 | All | All | All | All | All | All | All |
| Wide shifted | 16 | All | All | All | All | All | All | All |
| Tight centred | 2 | All | All | All | All | All | All | All |
| Tight shifted | 2 | All | All | All | All | All | All | All |

| Mask | Resident keys | Mask | Resident keys |
|---|---|---|---|
| `0x0` | ∅ | `0x8` | B1 |
| `0x1` | A0 | `0x9` | A0 B1 |
| `0x2` | A1 | `0xa` | A1 B1 |
| `0x3` | A0 A1 | `0xb` | A0 A1 B1 |
| `0x4` | B0 | `0xc` | B0 B1 |
| `0x5` | A0 B0 | `0xd` | A0 B0 B1 |
| `0x6` | A1 B0 | `0xe` | A1 B0 B1 |
| `0x7` | A0 A1 B0 | `0xf` | A0 A1 B0 B1 |

**Order.** Use G128, G256, G384, G512, L512, L2048, L2560 and L3072, memory then disk for each. Wide uses both positions on all eight sinks. Tight uses both positions on L512 only. For a path and extent visit centred then shifted, A then B active, and the arms in this order. Each arm gets all masks from 0 to 15 inclusive, one fresh root per mask.

| Arm | Starting live state | Issued action |
|---|---|---|
| E out, E return | Both at the named rectangle. Active at 0 or −1 EV respectively. | Commit the opposite exposure. |
| O out, O return | Both at the named rectangle. Active is Normal or half-turned respectively. | Commit the opposite orientation. |
| S out, S return | Both at the named rectangle. Active uses baseline or edited strength respectively. | Commit the opposite strength. |
| Y | Both at the named rectangle. | Move the active record to the other position of this extent. Both starting rectangles supply the two directions. |
| V same, V opposite | Active at the named rectangle. Other record at the same or opposite rectangle respectively. | Select the other record at its actual rectangle. Both active-record starts supply the two selections. |
| K out, K return | Both at the named rectangle. Active uses its original or other pick respectively. | Set the opposite point with `interact@1` and commit that one change. |
| F out, F return | Both at the named rectangle. Shared file is F0 or F1 respectively. | Rewrite to the opposite file, Reload the master, check both results in active-first order. |

Any field unnamed in the table uses its baseline value. Set up A0 on the named sink, then issue `Y V Y` to produce A1, B0 and B1 in that order. Confirm all four baseline fills with their real producers. Next visit A then B on the same sink, selecting or moving only as needed to reach the rectangle in the table. Select the starting record. For a return arm make the setup edit and check its delivery. For F this means writing F1, reloading the master and checking both records. Compare first results and repeats throughout fixture setup. Verify an actual outgoing hit in the selected tier. Keep the sealed outgoing producer, with its original identity. Wait for an observed drain of that sink's work and cache writes. Use a dedicated 64 MiB rendered-memory budget, 32 GiB disk limit on disk trials, and at least 256 MiB total media share. [Hashed setup](lightcraft.tsv#L83)

**Memory forcing.** Use the memory-only rendered cache. Start with the four baseline keys resident together. Touch every entry that will stay, including any nonbaseline setup result, in increasing native key order via `PreviewCache::get_memory`. The omitted keys are now the oldest in that LRU. Call `PreviewCache::evict_oldest` once per absent bit. Confirm the exact evictions and survivors without touching them again. For an empty mask all four baseline keys leave, even when one of them supplied the verified outgoing hit. There can still be a nonbaseline edited result. At the LightCraft pin, `crates/preview/src/lib.rs:58–66,111–139,277–304` supplies memory construction, a non-refreshing memory dimension lookup, a touching get and oldest eviction. `crates/preview/src/lru.rs:30–62` gives the underlying order.

**Disk forcing.** Wait for each intended native cache payload to close and the writers to drain, then evict all rendered memory. Remove only the actual cache file for each omitted baseline bit in increasing bit order from the runner-owned private root. Confirm absence under both the current and legacy filename, with no pending writer. The retained files keep their sealed payloads and actual producer receipts. Use a non-promoting snapshot. At the pin, `crates/preview/src/disk.rs:164–204,232–255` defines the cache names, old alias and read path. Grid writes synchronously at `crates/engine/src/media/render.rs:539–543`. Loupe writes via the deferred queue at lines 544–550 and `crates/preview/src/lib.rs:193–244`. A disk hit actually decodes the file, and the cache normally promotes it to memory (`crates/preview/src/lib.rs:98–108`). After a trial, drain and close the root, seal the required receipts and reference planes, then release its private cache. The next trial starts with a fresh root.

**Check at issue.** Inspect the four real keys immediately before the native action and on entry to the first resulting sink request, before lookup or fill. Also inspect empty rendered memory at both boundaries on disk trials. No request or repeat may refill a removed key between the outgoing hit and the action. Verify the scene and draw as usual, with `obs.native_state@1` for current recipes and identities, `obs.route_trace@1` for actual cache operations and `obs.file_fields@1` for closed disk payloads. Arm `obs.first_delivery@1` before issue and use `obs.handoff@1` and `obs.delivered_plane@1` to compare the actual first current delivery and its origin against the independent planes, then check a same-path repeat. A held predecessor can paint only under its old identity. When K matches the other item's complete render operands, the pinned content-based key can reuse that producer. Verify the matching producer operands and planes and the actual current consumer's photo, version and placement. The thumb key and loupe view key use content and settings at `crates/engine/src/media/session.rs:97–118,354–396`. Reload updates the content of both records and drops their decoded sources at `crates/engine/src/cmd/reload.rs:89–107`, `cmd/convert.rs:602–649` and `media/cache.rs:269–274`. The rendered key can revisit the F0 producer via `media/quick.rs:181–186`. [RN2 observations](../RN2-runner-contract.md#L33)

**Counts.** There are `2 × (16 + 2) × 2 × 13 × 16 = 14,976` new first deliveries and `2 × (16 + 2) × 2 × 2 × 16 = 2,304` secondary F-record deliveries per draw. Of the first deliveries 13,312 are wide and 1,664 tight. The previous 152 roots and 3,648 first deliveries remain as a distinct block. The new total is **15,128 roots**, **18,624 first deliveries** and **2,760 secondary F-record deliveries** per draw, or **148,992 first** and **22,080 secondary** across the eight. These counts exclude fixture setup, outgoing checks and repeats. PNG keeps its Round 8 schedule. Candidate execution and timings are unverified.

### Control results and ablation

**Measured in the model.** The positive producer returns the expected first recipe and plane in every arm. For each arm the model computes the maximum absolute channel gap between the correct C plane and the actual outgoing C plane. It checks the least such maximum against 0.00002. Y also checks that margin in every row and O in every row and column. Unequal-crop V also tests the destination record with the outgoing crop. The strictest separating gaps in the following table use linear C units.

| Host control | Round 8 witnesses per draw | Added witnesses per draw | Result and smallest tested gap |
|---|---:|---:|---|
| RB172 tight E uses the outgoing producer when the active alternate is absent and the other alternate is resident | 0 | 64 | **Fails 8/8**. The exact three-key pattern after the old `V YY V` setup accounts for 16 of the 64, with the role-dependent masks `0xd`, `0xe`, `0x7`, `0xb` for A0, A1, B0, B1 respectively. Minimum maximum C gap **0.421754867**. Removing this matrix leaves 0 witnesses and the host passes all eight draws. |
| A stale result only when two baselines are resident, one per item | Round 8 scheduled a subset of these cases | 3,744 | **Fails 8/8**. Each arm, position, active item and tier has masks `0x5`, `0x6`, `0x9` and `0xa`. There are 416 tight witnesses per draw. The smallest maximum gap across these arms is **0.056889594**. |
| RB148 shifted tight E when both positions are resident | 16 (8 in the starting-position phase and 8 once both items moved) | 32 | **Fails 8/8**. The inherited smallest maximum C gap remains **0.756835282**. Removing the old warm session in the inherited schedule alone leaves 0. |
| V serves destination record under the outgoing rectangle when they differ | 72 | 1,152 | **Fails 8/8**. Of the new calls, 576 also have the destination's alternate baseline absent. The smallest maximum gap for the wrong rectangle is **0.756835282**. |
| Tight disk Y serves the outgoing position's same-extent entry | 32 | 32 | **Fails 8/8** with the outgoing entry resident in disk. Every row separates by at least **0.494993448**. A collision resolved with the correct producer and a genuine repeat can pass. |
| One rendered-memory entry per output size | 104 tight and 936 total conflicting prerequisites | 468 all-four-ready issue points, plus all memory setups | **Fails 8/8** on exact key residence. Correct immediate repeats alone cannot satisfy co-residence on a single same-size slot. |
| RB148 serves stale output on navigation at held centred tight | 288 recipe-changing actions | 0 | **Fails 8/8** on Tight History. All 336 tight navigation checks per draw and three minimum gaps stay as before. |

The exposure ablation removes the added roots, including their setup. In Round 8 only the second session's preparation reaches the mixed state. Its next Y fills the missing alternate before E. The other trials supply no eligible E in that state. The inherited model counts zero triggers. The 64 new failures per draw are `2` tight paths × `2` positions × `2` active items × `2` E directions × `4` masks. In the four masks, the alternate bit of the active item is clear and that of the other item is set. The two same-position bits vary freely. The smallest maximum C gap is the same whether the old or new recipe was exposed. [RB172 schedule and predicates](../RB172-lc-review.md)

**Limits.** The exact-mask product is confined to the four named F0 baselines in one selected rendered tier under the specified case setup. It claims no joint state with unenumerated edits, nonbaseline keys, multiple tiers, background timing or real pressure. [X67(10)](../MX3-x67-checklist.md#L91) leaves edit adjacency uncredited, including the literal E after a K on the other item following the completed move phase. The old routes still give 0 such adjacency triggers. A cache-residency test also cannot grant new History credit. The held shifted-tight History and Clear, and the F, V and K History limits from Round 8 still apply. [Amended X70](../X70r-convergence.md#L204) · [X71](../X71r-review.md#L35)

### Replay and comparison

Run the generator, admission and arithmetic in [Round 8 draw replay](#round-8-draw-replay) and [Full-plane reference replay](#full-plane-reference-replay). Seed the unsigned 64-bit state once per draw at 1401–1408. Use the stated SplitMix64 sequence for the two salts, the three strength numerators, signed d and Fisher–Yates order, continuing the stream through rejected permutations. Apply the same reference predicates in their stated order, including the row and column rules to the arms above. Every arm compares a recipe pair already issued in the old orders. Their two starts cover both unequal-crop V directions. The masks do not alter any reference operand. Draw acceptance uses legal current and contrasted recipes. The mask proof and negative controls run after admission. The [eight admitted draws](#round-8-draw-replay) give the salts, strengths, d, permutations, restarts, Z words, odd numerators, block operands and byte hashes. This replay gives **28** permutation restarts and **0** whole-draw restarts. Tight d still maps exactly to `d × 2^33` ticks. For `−3, −2, −1, 0, 1, 3` the tick counts are `−25769803776, −17179869184, −8589934592, 0, 8589934592, 25769803776`. The zero is the centred crop.

For each of the eight seeds the matrix prints the same counts. In order they are first **14,976**, secondary F **2,304**, tight first **1,664**, mixed E **64**, exact review mask **16**, two-key split **3,744**, tight split **416**, shifted E **32**, unequal V **1,152**, unequal V without the destination alternate **576**, and tight disk Y with outgoing resident **32**. In the following tables each value is the smallest maximum C difference in linear channel units for the stated comparisons. Row and column entries take that minimum over the credited rows and columns as well.

| Seed | E | O | S | Y | V | K | F |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1401 | 0.456847340 | 0.849815369 | 0.117422879 | 0.756835282 | 0.140062571 | 0.140062571 | 0.473942399 |
| 1402 | 0.421754867 | 0.825049639 | 0.103710234 | 0.828459561 | 0.137250066 | 0.137250066 | 0.408560306 |
| 1403 | 0.458471984 | 0.873551726 | 0.084233582 | 0.864643097 | 0.142875075 | 0.142875075 | 0.476459205 |
| 1404 | 0.431876063 | 0.858238041 | 0.096986651 | 0.860039532 | 0.141937613 | 0.141937613 | 0.502821684 |
| 1405 | 0.443883747 | 0.843712807 | 0.108148277 | 0.841079950 | 0.140062571 | 0.140062571 | 0.559803605 |
| 1406 | 0.432537943 | 0.861244082 | 0.115265727 | 0.841860712 | 0.139312565 | 0.139312565 | 0.400512815 |
| 1407 | 0.428605855 | 0.828363776 | 0.122960627 | 0.796206594 | 0.137250066 | 0.137250066 | 0.435042560 |
| 1408 | 0.433498800 | 0.859417737 | 0.056889594 | 0.829399049 | 0.142875075 | 0.142875075 | 0.473818779 |

| Seed | Mixed E | Wrong V crop | Y row | O row | O column | Tight disk Y row |
|---:|---:|---:|---:|---:|---:|---:|
| 1401 | 0.456847340 | 0.756835282 | 0.301482737 | 0.328794003 | 0.175681919 | 0.494993448 |
| 1402 | 0.421754867 | 0.828459561 | 0.340508878 | 0.336439639 | 0.157071188 | 0.569224179 |
| 1403 | 0.458471984 | 0.864643097 | 0.376500964 | 0.378196239 | 0.168615133 | 0.584902644 |
| 1404 | 0.431876063 | 0.860039532 | 0.400509775 | 0.380282074 | 0.175241500 | 0.591754794 |
| 1405 | 0.443883747 | 0.841079950 | 0.310755759 | 0.338955015 | 0.182344258 | 0.567077398 |
| 1406 | 0.432537943 | 0.841860712 | 0.382649481 | 0.366091609 | 0.158293113 | 0.541684866 |
| 1407 | 0.428605855 | 0.796206594 | 0.369232982 | 0.316249669 | 0.134022146 | 0.594433010 |
| 1408 | 0.433498800 | 0.829399049 | 0.437590659 | 0.437611878 | 0.176931366 | 0.596994519 |

**Regression.** The entire Round 8 plane run and ablation log matched their old logs byte for byte. RB173's independent program reproduced its published output exactly. The two full phases still have 1,064 first deliveries each. The preparation, move and final phases still have 304, 304 and 912 respectively, for 3,648 per draw and 29,184 across eight. One full legacy class/position cell is still 68 wide or 8 tight. RB173's two seed rows, tight tick vector, 8 shifted-E triggers per draw in the old starting-position phase and zero with its warm sessions removed all reproduce. The older reference, fixed, strength, History, Clear and conversion runs matched. Both earlier fault matrices still reject **136/136** and **272/272**, and 17 individual negative modes exit 1 with the same diagnoses. The older rounds give their individual counts and separating margins. [RB173](../RB173-lc-review.md) · [Round 8 regression](#regression-and-validation)

The probe executes the pinned Rust LRU on model keys and pinned RGBA8 entry costs. The disk portion models membership of closed files and an empty memory tier at issue. It computes C once for each distinct recipe and geometry and reuses those references across equivalent masks and routes. The first-result controls compare the actual legal contrast planes. The probe can be rerun offline with the report as its input.

```sh
cd ~/.cache/p14i-1213/probe
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline -j 3 --release -- /home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/P14-lightcraft-gates/report.md --residence
```

| Scratch evidence | SHA-256 |
|---|---|
| [Draw driver](/home/ash/.cache/p14i-1213/probe/src/main.rs) | `2fe88b88a6f6b4ac0601c8e42160dc353067cf80f1fcf400ea4b5b1ee415783b` |
| [Inherited plane reference](/home/ash/.cache/p14i-1213/probe/src/pixels.rs) | `1bbe4e87ad2407871e87f1ac867c3d728181008f4afc7ff4b37964166a9577ae` |
| [Mask driver and first-result controls](/home/ash/.cache/p14i-1213/probe/src/pixels/residence.rs) | `ca80733d66f6c2e0bf48629ecd7b42c17e47d04b561e16648d0340ab02e5e5d5` |
| [Pinned LightCraft LRU](/home/ash/.cache/p14i-1213/probe/src/pixels/pinned_lru.rs) | `b5aa56e9f872e2c48f0301428a47552c338bc6654dfb76628b39d9dda4df1638` |
| [RB172 schedule used for ablation](/home/ash/.cache/p14i-1213/inherited/state/schedule.rs) | `3bda5ace032e5736f020f31e54d4874cc84b9428ece4f9d7f4894f725f4cfea5` |
| [New replay](/home/ash/.cache/p14i-1213/residence.log) | `55448e9098adfc20754a68354f13a8846ecedb889aa7707e16d717ca93ae702e` |
| [Round 8 full-plane replay](/home/ash/.cache/p14i-1213/inherited/round8-replayed.log) | `d68158eb26875cc065837f58ff9510b462dd6403b0b35a7ea5dbb087b7449fab` |
| [Round 8 ablation replay](/home/ash/.cache/p14i-1213/inherited/ablate-replayed.log) | `aa635f500947910b456244e4548bde2aaf1ea4e46ffdbb478010d293afe7c352` |
| [RB173 reproduction](/home/ash/.cache/p14i-1213/inherited/rb173-replayed.log) | `acbc8d8715c7ab4c02752c69ad039e5ce8a2d8ef3cdb1bd026e1a40868e2eaf5` |

**Scratch validation.** Copied joins and gates under `~/.cache/p14i-1213/validation`. The installed and candidate joins reports differ only by one added use each of LC-10, LC-14, LC-15, LC-20, LC-23 and LC-24. The candidate hash is `3af67a0a25465ede`. `xtask seams <scratch>/joins ..` verified **780**. The LightCraft gate rejects the two missing reviews, passes with two temporary exact-hash acceptance lines at the named roles, and rejects again after both stand-ins are deleted. The two independent reviews and live proof are open. Actual app jobs, adapter keys and hits, recorder custody, native delivery, JPEG ingestion, guest execution and PNG publication remain unverified. [Join comparison](/home/ash/.cache/p14i-1213/validation/joins.diff) · [Seams](/home/ash/.cache/p14i-1213/validation/seams.log) · [Gate check](/home/ash/.cache/p14i-1213/validation/checks.log)

## Round 8 · 13 December 2026 UTC

**Paper result.** Both [RB148](../RB148-lc-review.md) hosts fail all eight draws. Removing the sessions that warm both crop positions before exposure lets the first host pass all eight. Removing Tight History lets the second pass all eight. The three fault comparisons have moved out of admission. [LC082](lightcraft.tsv#L83) is the only changed study row. Its hash moves from `ebd51142848ff21c` to `0032015abdd54bde`. The [manifest](gates-lightcraft.tsv#L2) names RB172 for correctness and RB173 for recomputation. Both reviews and the live proof remain open. This section supersedes earlier schedules and admission rules.

### X71 · Issued edits and cache state

**Source.** A photographer [picks the film base](../../../needs/checks/lightcraft-workflows.md#L152), crops and adjusts a negative, then revisits the recipe. [`interact@1`](../../../ui.md#L389) sets the pick. [`raster.effect`, `plan`, `Raster::kernels` and `g.kernel`](../../../compute.md#L859) invert the supplied input before geometry. Guest permission is `none`. A do-nothing entry leaves the negative and film border unchanged. At `plugins-lightcraft@97d2fe48064c`, paths relative to `crates/`, `Session::develop_op` sets the recipe and appends a saved step (`engine/src/lib.rs:1560–1592`). `reload_ops` updates the master and copies sharing a file (`engine/src/cmd/convert.rs:602–649`). `thumb_job`, `build_job`, `view_key` and `loupe_job` select source and cache operands (`engine/src/media/session.rs:16–26,47–74,350–396`). The preview cache has a deferred disk writer, eviction and a memory budget (`preview/src/lib.rs:206–248,279–299`).

**Geometry.** Follow the [full-plane replay](#full-plane-reference-replay) below, including its masks, source selector and binary32 arithmetic. Use the draw's d in output rows. Wide uses [0,1] × [1/4,3/4] or adds 8d/w to both y edges. Tight uses [1/4,3/4] × [3/8,5/8] or adds 4d/512 to both y edges. Form each offset in binary64, multiply by 2^40, round to the nearest integer with ties away from zero, then scale by 2^-40. For tight this is exactly d/128. The 512 × 512 px request sees a 1536 × 96 px crop even after a half turn. The required edge is 512 × 3072 / 1536 = 1024 px. This takes Preview 2560 (`engine/src/media/source.rs:65–99`). Mitchell yields 1024 × 128 px. The 512 × 32 px result samples at (256.5+x, 48.5+y) with d added to y for shifted tight. Seed 1401 starts at (256.5,48.5) and (256.5,49.5). For the pinned sampler see `pipeline/src/geometry.rs:323–355,403–411`, `raster/src/resample.rs:34–42,62–82,123–166` and `raster/src/lib.rs:254–276`. C is linear RGB after the native zero floor and exposure gain, before tone (`pipeline/src/lib.rs:739–746,850–872`, `pipeline/src/local.rs:27–45`, `pipeline/src/finish.rs:827–829`).

**Orders.** Use independent memory and disk paths at G128, G256, G384, G512, L512, L2048, L2560 and L3072, plus PNG. Tight uses only L512 memory and disk. For every starting rectangle, path and starting item, open two cold sessions with separate roots. Both items have F0, baseline strength, 0 EV, Normal and the starting rectangle. The master picks left, the copy right. Prime and confirm the initial hit. Each letter below is a single action. Each doubled letter goes out and back.

| Session and phase | Actual order | State immediately before issue | First deliveries per draw |
|---|---|---|---:|
| First | `EE OO SS VV KK FF YY` | No alternate before the six non-Y pairs. Y fills it, then returns with both present. | 1,064 |
| Second, prepare other item | `V YY V` | The other item receives its first two positions. Return to the starting item. | 304 |
| Second, starting position | `YY EE OO SS VV KK FF` | Y fills the missing position on the starting item. Both F0 baseline positions for both items are now resident before every non-Y pair. | 1,064 |
| Second, move both items | `Y V Y V` | Both positions are warm. Each Y moves just the active item. Each V uses the destination item's actual crop. | 304 |
| Second, opposite position | `EE OO SS VV KK FF` | Both positions are warm and the previous position holds **both endpoints** of each edit, including F1. | 912 |

E commits −1 EV, O a half turn, S the edited strength, K the other pick on the same item and Y the other position of this extent. Their reverse legs commit the original value. V changes selection. F rewrites the shared file to F1 then F0, each time reloading the master and checking both records, active first. Keep the source, entry and selected rendered tier intact. On disk wait for the confirmed write and evict only rendered memory before each request. Size the tier for all distinct results in the root. The runner must observe absence or continued residence at issue through actual keys, producer fills, reads and evictions. An unproved state earns no credit. PNG follows both orders with a kit hit and fresh publication. Its counts show order only. PNG has no rendered-position cache claim.

**Issued product per draw.** Each cell gives first deliveries with the alternate F0 baseline absent / present for the active item at issue. This table counts the two 1,064-delivery phases. A row names the starting position of a pair. On Y the outward leg has no destination entry and the return leg has both. Starting at the other position swaps which direction runs cold. The final 912-delivery phase adds one more present count of 68 or 8 for each non-Y column at the opposite position.

| Position | Paths | E | O | S | Y | V | K | F |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Wide centred | 17 | 68 / 68 | 68 / 68 | 68 / 68 | 68 / 68 | 68 / 68 | 68 / 68 | 68 / 68 |
| Wide shifted | 17 | 68 / 68 | 68 / 68 | 68 / 68 | 68 / 68 | 68 / 68 | 68 / 68 | 68 / 68 |
| Tight centred | 2 | 8 / 8 | 8 / 8 | 8 / 8 | 8 / 8 | 8 / 8 | 8 / 8 | 8 / 8 |
| Tight shifted | 2 | 8 / 8 | 8 / 8 | 8 / 8 | 8 / 8 | 8 / 8 | 8 / 8 | 8 / 8 |

Each main phase preserves [RB149's arithmetic](../RB149-lc-review.md). Paths × two starting items × two legs gives 68 wide and 8 tight per class and position. Across all four starts that is 912 class edits and 152 K controls. The old 76 sessions become 152. The old 1,064 directed first deliveries per draw become **3,648**, or **8,512 → 29,184** across eight draws, including preparation and the final six pairs. There are also 456 secondary F record checks per draw. Counts omit initial renders and repeats. All directed model comparisons pass with the current producer and fail when given the outgoing C. Equal grids share arithmetic, weighted by paths.

**Decision at the sink.** Before every action verify the outgoing hit. Compare the first delivery before allowing any repeat to count. On reuse trace it back to the actual producer and compare that producer's full C, signed samples, R and input to the current reference. Check the conversion and delivered bytes separately. [RN2](../RN2-runner-contract.md#L33) `obs.first_delivery@1` decides order, `obs.handoff@1` and `obs.route_trace@1` bind the producer, `obs.delivered_plane@1` checks the planes and `obs.native_state@1` checks the recipes and both bindings. Capture keeps destination and compositor custody. A correct recipe, cache label or later repair cannot pass for a stale first result.

**Measured counterexamples.**

- RB148's shifted E host returns the centred baseline producer when both positions are present. The prior order gave **0** triggers. Moving Y before E gives **64** across the eight draws, exactly the review's witness. The last six pairs add **64** in the mirrored starts. The smallest whole-plane maximum C gap is **0.756835282**. Removing the second sessions leaves zero triggers, including outside this product. No other trial commits E while shifted tight.
- The two tight rectangles overlap by **32−|d| = 29, 30 or 31 of 32 rows**. This is 87, 90 or 93 of the original 96 rows. All exceed half. Even a shortcut that requires the *requested* file, item, pick, S, E and O already cached at the other position fails. Among the tight non-Y pairs the second session has 56 such first deliveries per draw at its start and 96 after moving both items. The first count includes E, O, S, K and F returns plus both V directions. The last phase covers both directions of all six. All **1,216** substitutions fail over eight draws. The smallest maximum C gap is **0.378417641**. An ordinary Y swap also fails, including where only the outgoing entry exists.
- [RB142](../RB142-lc-review.md) still fails **64/64** centred E legs per full phase and another 64 shifted if extended to that position. Three passes now give 192 per position. The minimum whole-plane maximum E gap remains **0.421754867**. Stale O only on the right-pick copy fails **64 → 192** legs across both tight positions. The smallest row and column maxima are **0.616553307** and **0.338633478**. A disk key that omits position and serves the colliding entry fails **64 → 256** tight Y legs including setup. Every row separates by at least **0.494993448**. A collision refused before use with a correct delivery and subsequent genuine disk hit is safe. Actual JPEG ingestion is unverified.

### X71 · Tight History

**Source.** The pin exposes one-step `edit.undo` and `edit.redo` (`engine/src/cmd/edit.rs:7–11`). `history.clear`, `history.restore {index}`, `history.previous` and `history.next` are in `engine/src/cmd/develop.rs:1641–1683,1702–1712`. Restore can jump in one command. There is no multi-step Undo or Redo command. `photo.virtualCopy` starts a one-step list (`engine/src/cmd/organize.rs:127–138`). Read raw recipes and cursor separately. `history.list` gives labels and an effective index, which maps a raw None to the last step on these nonempty lists (`engine/src/cmd/query.rs:371–379`, `catalog/src/model.rs:508–512`).

Use a fresh copy of a master with cursor None at each starting recipe. Keep F0 and both placements. Repeat independently per pick and L512 path. Hold centred tight through E, O and S. Also exercise Y from centred to shifted tight. Run each class alone starting at its baseline, then in a separate session starting at its edited value. Make the opposite value a single native commit on the copy. Step 0 is the start and step 1 the committed recipe. From the confirmed hit on step 1 run this list.

| Command | Live step | List | Raw cursor |
|---|---:|---|---|
| `edit.undo` | 0 | 0 | None |
| `edit.redo` | 1 | 0,1 | None |
| `history.previous` | 0 | 0,1 | Some(0) |
| `history.next` | 1 | 0,1 | None |
| `history.restore {index:0}` | 0 | 0,1 | Some(0) |
| `history.restore {index:1}` | 1 | 0,1 | None |

For distance coverage make a separate five-step list holding centred tight, one per pick and path. Start at baseline. Commit edited S, −1 EV, half turn, baseline S, retaining the other changes. Do four single Undo calls, four Redo, four previous and four next, then restore indices **0,1,0,2,0,3,0,4,1,2,1,3,1,4,2,3,2,4,3,4**. Each command starts from a confirmed hit and checks the first C and producer. Undo removes one appended step, Redo reinstates one, both with raw cursor None. The rest preserve all five steps with raw cursor Some(index) except None at index 4. Each direction gets 4, 3, 2, 1 restores at distances 1, 2, 3, 4.

**Measured.** For seed 1401, left pick, S=0.747, red C at (4,16) changes **0.746999741 → 0.373499870 → 0.746999741** on E and Undo. At the same start O changes green C at (453,18) from 0 to 0.892645836. The first five commands of forward E alone reproduce RB148's **160** separating deliveries over eight draws. Forward O and S give 160 each too. Including reverse starts and the return restore, the three isolated held classes contribute 144 commands per draw. Y contributes 48. The held distance block adds 144. Total **0 → 336** new navigation checks and 48 setup commits per draw. Of these 336, **288** change the recipe under held centred tight. Skipping invalidation there fails **2,304/2,304** over eight draws, including **320** if limited to Undo. The minimum maximum gaps in the isolated held classes, Y and held distance block are **0.056889594, 0.756835282 and 0.028444827** in linear C units.

Without Tight History the bad host passes all eight draws. The original 9,792 wide block commands include 5,440 direct restores. The 192 saved-crop actions cross extents. The 848 Clears and their Undo and Redo give 2,544 actions with unchanged live recipe. Case B stays wide. Crop by edit class returns by fresh commits, never by navigation. These counts and the [Clear levels](#clear-levels-for-replay) are unchanged. Tight History adds 144 direct restores per draw (64 isolated and 80 in the distance block). The two wide circuits and the held circuit together issue 5,440 + 640 direct restores over eight draws. The isolated tight trials add another 512.

**Limits under [X71](../X71r-review.md#L35).** No single-command multi-step Undo or Redo credit. The held circuit covers distances 1–4 under centred tight. Y changes position and has its own two-step trials. No claim for History held at shifted tight, Clear there, History for F, V or K, arbitrary cache subsets, eviction histories, trimming, reuse across a changed list or untested three-axis faults. Guest reset only constrains the guest. The host checks rely on the issued calls above.

### Round 8 draw replay

Initialize one unsigned 64-bit state with each seed 1401 through 1408. One draw adds `0x9e3779b97f4a7c15` with wraparound and returns `mix(state)`. In `mix`, apply XOR with a right shift of 30, multiply by `0xbf58476d1ce4e5b9`, apply XOR with a right shift of 27, multiply by `0x94d049bb133111eb`, then apply XOR with a right shift of 31. Both multiplications wrap in u64. `index(n)` uses one draw modulo n.

1. Use two draws for the F0 and F1 salts in that order.
2. In order for i=0,1,2, take j=`index(7)` then k=`index(2)` and set the strength numerator to `[732,812,902][i] + 5j + k`. Convert each numerator divided by 1000 to binary32 once.
3. Take the signed output-row move from `[−3,−2,−1,1,2,3][index(6)]`.
4. Start with `[0,1,2,3,4,5]` = S,E,F,Y,O,V. For j=5 down to 1 take `index(j+1)` and swap that slot with j. If the last entry exceeds 1, reset only the order to identity and continue with the next generator word until the last entry is 0 or 1. Delete F and V from this order to obtain the four History commits for both picks.
5. Derive each file's `Z[c] = 0.75 + ((salt >> (12c)) & 4095)/2^17`. For the two odd blocks at x0=480 and 504 set `j = mix(salt XOR (3x0+c)) >> 45`. The numerators are `(j>>16)×131072 + 32768 + 2(j & 32767) + 1`, divided by `2^23`, with sign minus at 480 and plus at 504.

**Admission order under amended [X70(2) and (7)](../../README.md#L78).** Letters a and b use [AX1's classification](../AX1-admission-audit.md) and [AX2's check](../AX2-admission-confirm.md). Run after freezing the fixture and builds. Use only the following predicates.

1. **a, legal inputs and support.** Require distinct salts and different F0 and F1 P at n=512, 2560 and 3072. Require the fixed samples, all 18 exact swatches, both signs in the small pairs and at least one sample of each sign in each open magnitude band (0.001,0.03) and (0.0625,0.125) in every channel, file and width. The discrete strength sets have 14 choices apiece. All choices remain eligible. There is no continuous strength claim. The normal random body has no exclusions around grid points, half words or ties. The four extra small blocks are deterministic fixture values for each salt. No distance test filters the salt, body, strength or blocks. The permutation condition ensures the last edit can fork to a third value.
2. **b, stored reference.** For both picks, each file, width, drawn strength and channel require R at the low and high endpoints above 1.00002 and below −0.00002 respectively. Require the pair about the matching base to have opposite signs and magnitudes strictly between 0.00001 and 0.00002. Apply these checks to Z on its rewrite too. At F0 baseline for both picks require a signed sampled value below −0.00002 and one above 1.00002 in each channel at every sink width.
3. **b, changed references.** At each sink compare all 192 binary single-edit edges and 128 comparisons to third values. Check isolated edits, walk, Undo, fork against predecessor and abandoned result, then returns. Require a maximum absolute C difference above 0.00002 per changed pair, in every row for Y and in every row and column for O. For each isolated Y probe use offsets ±1, ±2 and ±3 divided by each of 384, n/8 and w/8, then apply the binary64 tick rule. Run Y and O out and back. The six settings for the other five fields are 00000, 11001, 10101, 10010, 01111 and 01110 in the fixed class order S,E,F,Y,O,V, omitting Y or O respectively. A third E means +1 EV and gain 2.
4. **a/b, rewrites and crop tiers.** For each item use Z at both original addresses (a,6) and (a+3,9), then each alone. Use a=768 on the master and a=2304 on the copy. Require changed C at (0,0) above the same margin on changed bases, unchanged C on unchanged bases. For the fine swap exchange (1536,194) and (1537,194). Require the reduced P planes and aligned 2 × 2 means unchanged, and both full-size R and C samples separated. Compare the legally selected wide and tight C planes in every row for Crop tier and Saved crop tier. Then check all directed changes in both orders above, including the four single changes in each preparation phase.
5. **b, History.** Check the Tight History transitions and the [original wide circuits](#crossed-history-block) at each pick. Check the [Clear levels](#clear-levels-for-replay), their setup commits, each single-field substitution by another scheduled level and the other item's actual recipe. Apply the whole-plane margin to changed pairs and the row and column rules on single Y and O edits. An identity-only change keeps C equal. Check identity independently at handoff.

On any reference miss restart at step 1 of generation with the next two salts from the current state. All eight first attempts passed. There were 28 permutation restarts and zero whole-draw restarts. Freeze admitted bytes before running any implementation or fault. A failed candidate or surviving control fails the gate. Neither can change the input.

**Arithmetic detail for replay.** Use the [plate and sampling specification](#full-plane-reference-replay) with shifted tight as above. For the measured C values use binary32 b=c=1/3. With t the absolute kernel argument, evaluate the following terms in written order, left to right within each product, without fusion. Normalize taps by their increasing-index binary32 sum. For bilinear interpolation use `a+(b−a)×fraction` in each dimension. This fixes the operation order for reproducing the last bits of the reported model.

| t | Mitchell weight |
|---|---|
| [0,1) | `((12−9b−6c)×t×t×t + (−18+12b+6c)×t×t + (6−2b))/6` |
| [1,2) | `((−b−6c)×t×t×t + (6b+30c)×t×t + (−12b−48c)×t + (8b+24c))/6` |
| ≥2 | 0 |

**Admitted draws.** The salts and binary32 words below are hexadecimal. The strength numerators, signed d, walk permutation, permutation restarts, Z, odd numerators and right-pick results match Round 7 exactly. The block orders below are for the original wide circuits. Tight History uses the fixed sequences above.

| Seed | salt0 | salt1 | s | dy | Order | Restarts | Z0 words | Z1 words |
|---|---|---|---|---|---|---|---|---|
| 1401 | `604d77009c9b2fcc` | `45a8d26c21154ea6` | 747, 843, 917 | 1 | Y V O F S E | 2 | `3f47e600 3f44d900 3f404e00` | `3f475300 3f40aa00 3f461080` |
| 1402 | `d516109fbc34ae7f` | `fae4b84c10ea35c8` | 732, 822, 907 | 3 | E V Y O F S | 5 | `3f473f80 3f41a500 3f47de00` | `3f42e400 3f475180 3f460800` |
| 1403 | `fd5e9a83078b9037` | `f910efc03c8b67c4` | 762, 832, 908 | 3 | Y E V O F S | 2 | `3f401b80 3f445c80 3f418380` | `3f43e200 3f445b00 3f401e00` |
| 1404 | `493f4e87b3a8ab2f` | `95376ce629ff6218` | 757, 842, 932 | −2 | S V F O Y E | 0 | `3f459780 3f454500 3f43d980` | `3f410c00 3f47fb00 3f431480` |
| 1405 | `6802d24ee833c803` | `315bf34362d85ca3` | 747, 838, 908 | −3 | S V Y O F E | 5 | `3f440180 3f419e00 3f477400` | `3f465180 3f46c280 3f41b100` |
| 1406 | `2fe1ecace818924a` | `dda6f3bb6482f88d` | 743, 842, 903 | 3 | Y E F V O S | 8 | `3f412500 3f40c480 3f467400` | `3f444680 3f441780 3f45b200` |
| 1407 | `d270744ddd556814` | `eef53aa177d5994e` | 732, 837, 908 | 3 | O V E F Y S | 0 | `3f440a00 3f42ab00 3f46ee80` | `3f44a700 3f46ac80 3f40bb80` |
| 1408 | `1c92c79db3374848` | `b8f9c6d5ed0cf33e` | 762, 812, 912 | −2 | F O V Y S E | 6 | `3f442400 3f41ba00 3f46d980` | `3f419f00 3f406780 3f42f680` |

The four RGB triples give the odd numerators for F0 at 480 and 504 px, then F1 at 480 and 504 px.

| Seed | Numerators |
|---|---|
| 1401 | 596203,855171,606841 · 455545,83609,863779 · 63895,172733,848135 · 469031,971417,963891 |
| 1402 | 81253,229191,331969 · 178239,708749,880667 · 844171,218645,690053 · 1003059,358405,1010775 |
| 1403 | 197113,998393,301929 · 93977,189623,192511 · 867655,621451,741767 · 202745,611435,609293 |
| 1404 | 441593,491041,834059 · 1006783,841481,339807 · 714007,740397,995365 · 870411,724635,825091 |
| 1405 | 732951,836627,876197 · 176499,176963,855881 · 352133,163917,298475 · 46513,747377,835909 |
| 1406 | 470029,170945,833395 · 1013871,164629,695947 · 430413,838351,722029 · 342661,478465,296857 |
| 1407 | 42375,211059,853631 · 76505,53389,431323 · 598339,82427,206475 · 444371,561201,429075 |
| 1408 | 881935,964547,601681 · 597961,848365,340709 · 176629,988607,569347 · 737195,334997,175669 |

Block values per draw. Block order is the History block's commit order. R is f32(f32(B−A) × f32(s/1000)) at the exact A swatch with the right pick. The left-pick fault gives (0,0,0).

| Seed | Block order | Baseline S | R at baseline S (words) | Edited S | R at edited S (words) |
|---|---|---|---|---|---|
| 1401 | Y O S E | 0.747 | `be0f6c8b bd3f3b64 3d3f3b64` | 0.843 | `be21db23 bd57ced9 3d57ced9` |
| 1402 | E Y O S | 0.732 | `be0c8b44 bd3b645a 3d3b645a` | 0.822 | `be1dd2f2 bd526e98 3d526e98` |
| 1403 | Y E O S | 0.762 | `be124dd3 bd43126f 3d43126f` | 0.832 | `be1fbe77 bd54fdf4 3d54fdf4` |
| 1404 | S O Y E | 0.757 | `be115811 bd41cac1 3d41cac1` | 0.842 | `be21a9fc bd578d50 3d578d50` |
| 1405 | S Y O E | 0.747 | `be0f6c8b bd3f3b64 3d3f3b64` | 0.838 | `be20e560 bd56872b 3d56872b` |
| 1406 | Y E O S | 0.743 | `be0ea7ef bd3e353f 3d3e353f` | 0.842 | `be21a9fc bd578d50 3d578d50` |
| 1407 | O E Y S | 0.732 | `be0c8b44 bd3b645a 3d3b645a` | 0.837 | `be20b43a bd5645a2 3d5645a2` |
| 1408 | O Y S E | 0.762 | `be124dd3 bd43126f 3d43126f` | 0.812 | `be1be76c bd4fdf3b 3d4fdf3b` |

The conversion plate has its own stream, independent of the eight draws. Start the same generator at `0x4c43303832555038`. Map an f32 word to an ordered u32 by complementing negative words and toggling the sign bit otherwise. For the inclusive interval from −0.75 to 1.75 let a be the lower code and h the number of codes. Discard generator words at or above `u64::MAX − (u64::MAX mod h)`. Invert the ordering at a plus the word modulo h. In row-major Bayer order take 1,024 words per cell and then 4,096 for the LUT. This reproduces the scalar checks in [Round 3](#pinned-rounding-and-the-two-conversion-plates).

**Held input bytes.** For each file use little-endian classic TIFF. The first directory is at 8 bytes with twelve entries in increasing tag order and next IFD 0. LONG tags 256, 257, 273, 278, 279 have values 3072, 384, 170, 384, 14155776. SHORT tags 259, 262, 274, 277, 284 have values 1, 2, 1, 3, 1. SHORT triples 258 and 339 point to offsets 158 and 164 containing (32,32,32) and (3,3,3). Zero unused bytes. Append a single interleaved RGB binary32 strip in increasing y, x, channel order. Each file is 14,155,946 bytes. These measured SHA-256 digests bind the full files. Seed 1401 agrees with the Round 3 plate, which already contains the extra colours.

| Seed | F0 | F1 |
|---|---|---|
| 1401 | `8f2331c7188cf2023a5a86dcda54495839ac750e64443e6328f4737e9f771200` | `2bbeda4ede38f3de27ff62d9436666197c127fe265620275912b1e2fcbe02bb1` |
| 1402 | `df0e3d0af74aae45bf756172fc499358fcb4149445cdc04afe86ae54955d4d39` | `f0fe49763a8d9da534eebe7eb9ca6598bb5bb445f362c231a0b6b557d07c0440` |
| 1403 | `bccee1204ccceb0ffcc62c1f6c49ab27aa0bd9b380c936d20d72ee7edc930777` | `41aa17e1ade91a6c65ade800abf1c99a060f3e338a65f8aafe66c35e672b9561` |
| 1404 | `beaaaead4ef1e1f41f7a4182d7796f8c273c9c86f4be0b2543030159f11c9f79` | `bc605a97477251a98e3bba97edab60086a294a5883dd201b77650335a1da7e1c` |
| 1405 | `d61038ff07323901ea78689e68e06f9cbfb85ccdb2147d513aafd96597111227` | `0008393dc418de9a6a47c33d1e8c6d480076e2e04b171be9d36621ec71b58f25` |
| 1406 | `ebf448b4f3dc9a6d5b235afed1ed95b9beeed0ad5a00f8e70080fb7690b4c86e` | `26e3c6ede65c0c6caf3b97dc271bc21fb622b9609647cafaba9caf656aba2591` |
| 1407 | `b0ab6745a1bf990b6ee43dba9b8d30a5aa9a69dfec29f029a98da9e35641537f` | `b7e5cc8407dd577c5b7ead81809e28be990814503040d1d31fb3cb4356257fa4` |
| 1408 | `46af1607e889b2ce79f8cd29d6b686d54fdaf85d5bc1f9ada11ee33b4d27759d` | `e452cacaf21166d80b9e9e8916f83e83a4954abbf1c2572ebf4fce85fa8199f4` |

### Reference-only admission and separate controls

**Measured.** All three former class-c checks run as negative controls *after* admission. The table gives minimum absolute differences in linear R or C. Negative controls must fail the regular comparator. Their measured margins are diagnostics.

| Round 7 admission term | Round 8 control with every draw | Result |
|---|---|---|
| Search the middle row for binary16 sensitivity | On the separate fixed net add one RGB sample `0xbf3f49e8` at source (400,n/16) using the same integer selector. Compare exact P and R. Narrow P, the difference, or R separately to nearest-even binary16 then widen to f32. The scalar tie tests remain. | The original 1,940 samples plus two picks and one new address give **1,942 → 1,943** distinct addresses per width. The same 264 requests retain 4,488 exact swatch comparisons. All 264 pick/channel/strength cells at each of three widths separate all three mutations. Minima **0.000110626, 0.000110626, 0.000022292**. |
| Change a small input before testing its R gap | Keep all four compulsory blocks. At source y=n/16, x=floor((444+24i)n/3072), i=0..3, check P and R. Separately clear either fixed sign to zero or snap either odd value to its nearest 1/64. | **432** scalar comparisons per draw, **3,456** total. Smallest gaps **0.045749962** for clearing and **0.002875507** for snapping. |
| Compare the wrong Thumb under the tight crop | Substitute Thumb 512 for Preview 2560 in the centred tight result, including saved restore. Require correct source, producer and C. Inspect red x=6..9 at y=16 on the fixed 0 to 0.25 mask edge. | Across both picks and all 14 baseline strengths the smallest maximum gap is **0.024896145**. The wrong source also fails Capture independently. |

The [RB148 scan](../RB148-lc-review.md) found zero decisions changed in the eight replays and 4,096 additional first attempts. That scan's extra-seed binary16 and grid minima were 0.000100017 and 0.002859592. Those are inherited measurements, separate from the fixed control results above. No claim about unseen seeds follows from the scan.

### Regression and validation

**Measured against Round 7.** The model replays the prior order separately. Its draw and plane output matches the preceding log byte for byte after removing the added Round 8 lines. The maximum C differences by position and class and the old orientation, exposure and Thumb witnesses in [Round 7](#source-and-counterexamples) are unchanged. For example the wrong Thumb on tight O still fails 128/128 of those historical deliveries, smallest maximum gap 1.041988015. All figures reproduced by [RB148](../RB148-lc-review.md) and [RB149](../RB149-lc-review.md) retain their original values on their original subsets. The changed totals above come from added trials and the one extra net address.

The wide right-pick two-step stale restore still fails 408 calls, each O-specific variant 238. The seeded state tests retain list lengths 1–200. The earlier models reproduced their reference, fixed, sweep, Clear, History and conversion logs. Both overlapping fault matrices rejected all cases, **136/136** and **272/272**. All 17 individual negative modes exited 1. All 72 missing-band inputs were rejected. The store probe retains seven U8 and three LUT separating mutations. The previous [limits on Clear](#clear-admission-and-preserved-checks) still apply, including 2,000 surviving three-factor writes among 7,936 tested.

**Reproduction.** The scratch Rust models ran offline with Rust 1.99.1. The plane model checks the printed draw tables against the generator, tests each model schedule and reports per-seed counts. The ablation probe counts trigger states separately from the pixel comparisons. It treats a change between two wide steps as outside both tight triggers. Equal geometry across paths shares reference pixels. Counts are weighted by the applicable paths. The older wide-edge feasibility probe uses algebraically simplified Mitchell weights and reverses the filtered plane for the half turn. The full-plane model turns before filtering and uses the arithmetic above for the reported gaps. No host was run.

| Scratch evidence | SHA-256 |
|---|---|
| [Draw and state model](/home/ash/.cache/p14h-1213/pixels/src/main.rs) | `b1022d38173d9c08bc012a0269af1f8bcfb52b2d0bf5b1355fa9e5ce1a256e6a` |
| [Plane, cache and History model](/home/ash/.cache/p14h-1213/pixels/src/pixels.rs) | `65aba01602744e0e57e1898073c03dfd3df033b8cfa8f1f68e89ea00f209ca81` |
| [Eight draws and controls](/home/ash/.cache/p14h-1213/pixels/round8.log) | `d68158eb26875cc065837f58ff9510b462dd6403b0b35a7ea5dbb087b7449fab` |
| [Ablation probe](/home/ash/.cache/p14h-1213/ablate.rs) | `ac226eb8b50bb06aeb67ebeb90f87c650c872dbc99bd4cae9c8b88f2fa2437b6` |
| [Ablation results](/home/ash/.cache/p14h-1213/ablate.log) | `aa635f500947910b456244e4548bde2aaf1ea4e46ffdbb478010d293afe7c352` |
| [Fixture byte probe](/home/ash/.cache/p14h-1213/digest.rs) | `5042850ce7598fe456afaa239115967b7a8646920811e2309b53744f11db65e7` |
| [Probe sources and result hashes](/home/ash/.cache/p14h-1213/probe.sha256) | `412b0a2d55d12a426ce5abc7277be271c7684ba30e978c8292b1de480f86acfe` |

```sh
cd ~/.cache/p14h-1213/pixels
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline -j 3 --release -- /home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/P14-lightcraft-gates/report.md --pixels
```

**Scratch validation.** The [join difference](/home/ash/.cache/p14h-1213/validation/joins.diff) is one added use each of LC-10, LC-14, LC-15, LC-20, LC-23 and LC-24. [Seams](/home/ash/.cache/p14h-1213/validation/seams.log) verified **780**. In copied joins and gates, `xtask joins docs --gates lightcraft` rejected both [missing reviews](/home/ash/.cache/p14h-1213/validation/gates.no-reviews), [passed](/home/ash/.cache/p14h-1213/validation/gates.with-stands) with two stand-ins containing only `Verdict LC082: accept 0032015abdd54bde` and [rejected again](/home/ash/.cache/p14h-1213/validation/gates.after) after their deletion. No installed join or gate changed. These checks cover the documents and model. Actual guest execution, host cache residency and hits, recorder integrity, first delivery, presentation, codecs, file publication and reimport remain unverified.

## Round 7 · 13 December 2026 UTC

**Paper gate, measured model.** [LC082](lightcraft.tsv#L83) now issues every cached edit class at both tight L512 positions and both full-width positions. [RB142’s stale-exposure host](../RB142-lc-review.md) fails **8/8 draws** and passes **8/8** when the tight edit sessions are removed. The candidate is `ebd51142848ff21c`. Only LC082 changes in the 100-row study. The [manifest](gates-lightcraft.tsv#L2) names RB148 for correctness and RB149 for recomputation. Live proof remains open.

### X71 crop by edit class

The old matrix credited the walk. Its 192 binary edges and 128 third-value comparisons per sink are full-width reference comparisons. The old tight visits covered crop changes, saved steps and Clear. None issued an exposure-only commit while tight. A verified guest reset constrains guest operands, but the host can still return an old view. The corrected [X71](../X71r-review.md#L35) cell uses the following **issued product**. The columns count directed first deliveries per draw. K is an extra pick-only control.

| Starting rectangle | Paths | E | O | S | Y | V | F | K |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Wide centred | 17 | 68 | 68 | 68 | 68 | 68 | 68 | 68 |
| Wide shifted | 17 | 68 | 68 | 68 | 68 | 68 | 68 | 68 |
| Tight centred | 2 | 8 | 8 | 8 | 8 | 8 | 8 | 8 |
| Tight shifted | 2 | 8 | 8 | 8 | 8 | 8 | 8 | 8 |

**Replay.** Use the [full-plane recipe and plate](#full-plane-reference-replay) below. Run memory and disk separately at G128, G256, G384, G512, L512, L2048, L2560 and L3072, plus PNG. Tight uses only L512 memory and disk. For each starting rectangle, path and active item, open a separate cold session and cache root. Both records have F0, baseline S, 0 EV, Normal and that rectangle. The master has the left pick and its virtual copy the right. Verify the starting delivery and repeat.

| Extent | Centred x and y intervals | Shift applied to both y edges | Output |
|---|---|---|---|
| Wide | [0,1] × [1/4,3/4] | 8d/w | w × w/16 px |
| Tight | [1/4,3/4] × [3/8,5/8] | 4d/512 | 512 × 32 px |

Use the draw's signed d in output rows. In binary64 multiply the shift by 2^40, round to integer ticks with ties away from zero, then scale by 2^-40. Tight shifts are exact. At tight the Mitchell intermediate is 1024 × 128 px. Sample at (256+x+0.5, 48+y+0.5), adding d to the second coordinate only for shifted tight.

Issue **E, O, S, Y, V, K, F** in that order. For each action go out and back, restoring the starting operands before the next pair. E commits −1 EV then 0 EV. O commits a half turn then Normal. S commits the edited strength then baseline. Y switches to the other position of the same extent and returns. Only Y changes the rectangle. V selects the other item and returns. K commits the opposite pick on the same item and returns. F rewrites the shared scan to F1 then F0, using the master's Reload each way and checking both records, active first. Make each Develop change as a new native commit on each leg.

On each leg confirm the outgoing hit immediately before acting. Compare the first result to the complete current reference and verify its producer before any repeat. Then require a hit under the same path's rules. On disk wait for the recorded write and evict only rendered memory. PNG needs a kit hit and new file publication. Bind actual source, recipe, item, version, placement, file and plane hashes through the consumer. A later correct repeat cannot repair stale delivery. [RN2 predicates](../RN2-runner-contract.md#L33) `obs.first_delivery@1`, `obs.handoff@1` and `obs.route_trace@1` decide order and producer. `obs.delivered_plane@1` checks the planes and conversion. `obs.native_state@1` checks both records.

Each edit count is paths × two starting items × two legs. This gives **912** class edits and **152** pick-only controls per draw in 76 sessions, excluding initial deliveries, secondary record checks and repeats. Both starting positions issue Y in both directions. The scope covers the listed transitions. Other edit values, the separate fixed geometry probes paired with other edits, and History or Clear at shifted tight remain uncredited by this product. The original Crop tier, Saved crop tier, walk, History and Clear sessions run independently.

### Source and counterexamples

**Source.** A photographer [picks a film border](../../../needs/checks/lightcraft-workflows.md#L152) and adjusts a cropped preview. [`interact@1`](../../../ui.md#L389) sets the pick. [`raster.effect`, `plan`, `Raster::kernels` and `g.kernel`](../../../compute.md#L859) invert supplied pixels before geometry. Guest permission is `none`. A do-nothing entry leaves the negative and film border unchanged. Paths below are relative to `plugins-lightcraft@97d2fe48064c:crates/`. `Session::develop_op` commits settings and a saved step at `engine/src/lib.rs:1560–1592`. `reload_ops` updates the content records for copies sharing the file at `engine/src/cmd/convert.rs:602–649`. `loupe_job` attaches the settings-dependent view key at `engine/src/media/session.rs:350–396`. Sampling and gain are at `pipeline/src/lib.rs:850–872` and `pipeline/src/finish.rs:827–829`.

**Exposure.** The faulty host commits the right recipe and reuses the outgoing producer only for E while centred tight. For seed 1401, left pick, S=0.747 and Normal, red C at (4,16) goes from 0.746999741 to 0.373499870 and back. Both directions fail on both paths at both picks, **64/64** across eight draws. Removing tight edit sessions gives zero triggers. The original two tight crop runs hold 0 EV. Both History blocks and the walk change E only at full width. Clear levels m4 and c4 enter tight last and keep their gain through Clear, Undo and Redo. The remaining new sessions are wide. A fault that includes shifted tight fails an additional 64 deliveries.

**Orientation.** The 180° turn keeps the same source tier. `Orientation::swaps_axes` excludes Rotate180 at `geom/src/lib.rs:308–310`. At either tight position the shown extent is 1536 × 96 px. For a 512 × 512 px box, `source_edge_needed` gives 512 × 3072 / 1536 = 1024 px. `SourceLevel::for_size` therefore selects Preview 2560 before and after the turn. See `engine/src/media/session.rs:47–69`, `engine/src/media/source.rs:65–99` and `pipeline/src/geometry.rs:323–355`. A stale O-only producer fails **64/64** centred and **64/64** shifted. At seed 1401, centred tight and left pick, green C at (453,18) goes from 0 to 0.892645836. A separate fault substitutes Thumb 512 on the requested output grid at O. It fails all 128 tight O deliveries, including both directions, with a minimum whole-plane maximum gap of 1.041988015 linear C units. The wrong source operand itself also fails Capture.

**Measured.** For each directed out or return leg take the maximum absolute channel difference in the complete C plane between the outgoing and requested states. The table gives the smallest such maximum over all eight draws, starting items and applicable paths. K and V have equal pixel changes. Their item and placement checks differ.

| Starting rectangle | E | O | S | Y | V and K | F |
|---|---:|---:|---:|---:|---:|---:|
| Wide centred | 0.617624998 | 1.057288527 | 0.084374905 | 0.907723725 | 0.137250066 | 0.408560306 |
| Wide shifted | 0.617624998 | 1.057288527 | 0.084374905 | 0.907723725 | 0.137250066 | 0.400512815 |
| Tight centred | 0.421754867 | 0.825049639 | 0.056889594 | 0.756835282 | 0.137250185 | 0.713920057 |
| Tight shifted | 0.421754867 | 0.825049639 | 0.056889594 | 0.756835282 | 0.137250185 | 0.725080073 |

The smallest row maximum for Y is 0.301482737. For O the smallest row and column maxima are 0.316249669 and 0.134022146. Each exceeds the 0.00002 admission margin. The reference state and producer model passes **8,512/8,512** directed checks. Substituting each outgoing C in turn fails all 8,512. Equal route grids share arithmetic, with counts weighted by their paths. These are model comparisons. No real cache hit or file write is inferred from those counts.

### Round 7 draw replay

Initialize one unsigned 64-bit state with each seed 1401 through 1408. One draw adds `0x9e3779b97f4a7c15` with wraparound and returns `mix(state)`. In `mix`, apply XOR with a right shift of 30, multiply by `0xbf58476d1ce4e5b9`, apply XOR with a right shift of 27, multiply by `0x94d049bb133111eb`, then apply XOR with a right shift of 31. Both multiplications wrap in u64. `index(n)` uses one draw modulo n.

1. Use two draws for the F0 and F1 salts in that order.
2. In order for i=0,1,2, take j=`index(7)` then k=`index(2)` and set the strength numerator to `[732,812,902][i] + 5j + k`. Convert each numerator divided by 1000 to binary32 once.
3. Take the signed output-row move from `[−3,−2,−1,1,2,3][index(6)]`.
4. Start with `[0,1,2,3,4,5]` = S,E,F,Y,O,V. For j=5 down to 1 take `index(j+1)` and swap that slot with j. If the last entry exceeds 1, reset only the order to identity and continue with the next generator word until the last entry is 0 or 1. Delete F and V from this order to obtain the four History commits for both picks.
5. Derive each file's `Z[c] = 0.75 + ((salt >> (12c)) & 4095)/2^17`. For the two odd blocks at x0=480 and 504 set `j = mix(salt XOR (3x0+c)) >> 45`. The numerators are `(j>>16)×131072 + 32768 + 2(j & 32767) + 1`, divided by `2^23`, with sign minus at 480 and plus at 504.

**Admission order.** Check both plates for the exact swatches, input bands, endpoints, near-zero samples and precision witnesses. Check signed sample extremes, then all 192 binary edges and 128 third-value comparisons per sink. Check isolated edits, walk, Undo, fork, returns, border and tier-pick rewrites, crop tiers and the fine swap. Check all directed edits in the table above, then both History circuits and the Clear substitutions and setup commits, including each other item's actual recipe. Require a C gap above 0.00002 somewhere per changed pair, in every row for Y and in every row and column for O. Apply the specific equalities for unchanged operands. On any reference miss restart at the next two salts from the current generator state. All eight inputs passed the model on their first attempt, with 28 shuffle restarts. Candidate and fault results never filter inputs under [X70(7)](../../README.md#L78).

| Seed | salt0 | salt1 | s | dy | Order | Restarts | Z0 words | Z1 words |
|---|---|---|---|---|---|---|---|---|
| 1401 | `604d77009c9b2fcc` | `45a8d26c21154ea6` | 747, 843, 917 | 1 | Y V O F S E | 2 | `3f47e600 3f44d900 3f404e00` | `3f475300 3f40aa00 3f461080` |
| 1402 | `d516109fbc34ae7f` | `fae4b84c10ea35c8` | 732, 822, 907 | 3 | E V Y O F S | 5 | `3f473f80 3f41a500 3f47de00` | `3f42e400 3f475180 3f460800` |
| 1403 | `fd5e9a83078b9037` | `f910efc03c8b67c4` | 762, 832, 908 | 3 | Y E V O F S | 2 | `3f401b80 3f445c80 3f418380` | `3f43e200 3f445b00 3f401e00` |
| 1404 | `493f4e87b3a8ab2f` | `95376ce629ff6218` | 757, 842, 932 | −2 | S V F O Y E | 0 | `3f459780 3f454500 3f43d980` | `3f410c00 3f47fb00 3f431480` |
| 1405 | `6802d24ee833c803` | `315bf34362d85ca3` | 747, 838, 908 | −3 | S V Y O F E | 5 | `3f440180 3f419e00 3f477400` | `3f465180 3f46c280 3f41b100` |
| 1406 | `2fe1ecace818924a` | `dda6f3bb6482f88d` | 743, 842, 903 | 3 | Y E F V O S | 8 | `3f412500 3f40c480 3f467400` | `3f444680 3f441780 3f45b200` |
| 1407 | `d270744ddd556814` | `eef53aa177d5994e` | 732, 837, 908 | 3 | O V E F Y S | 0 | `3f440a00 3f42ab00 3f46ee80` | `3f44a700 3f46ac80 3f40bb80` |
| 1408 | `1c92c79db3374848` | `b8f9c6d5ed0cf33e` | 762, 812, 912 | −2 | F O V Y S E | 6 | `3f442400 3f41ba00 3f46d980` | `3f419f00 3f406780 3f42f680` |

The four RGB triples give the odd numerators for F0 at 480 and 504 px, then F1 at 480 and 504 px.

| Seed | Numerators |
|---|---|
| 1401 | 596203,855171,606841 · 455545,83609,863779 · 63895,172733,848135 · 469031,971417,963891 |
| 1402 | 81253,229191,331969 · 178239,708749,880667 · 844171,218645,690053 · 1003059,358405,1010775 |
| 1403 | 197113,998393,301929 · 93977,189623,192511 · 867655,621451,741767 · 202745,611435,609293 |
| 1404 | 441593,491041,834059 · 1006783,841481,339807 · 714007,740397,995365 · 870411,724635,825091 |
| 1405 | 732951,836627,876197 · 176499,176963,855881 · 352133,163917,298475 · 46513,747377,835909 |
| 1406 | 470029,170945,833395 · 1013871,164629,695947 · 430413,838351,722029 · 342661,478465,296857 |
| 1407 | 42375,211059,853631 · 76505,53389,431323 · 598339,82427,206475 · 444371,561201,429075 |
| 1408 | 881935,964547,601681 · 597961,848365,340709 · 176629,988607,569347 · 737195,334997,175669 |

Block values per draw. Block order is the History block's commit order. R is f32(f32(B−A) × f32(s/1000)) at the exact A swatch with the right pick. The left-pick fault gives (0,0,0).

| Seed | Block order | Baseline S | R at baseline S (words) | Edited S | R at edited S (words) |
|---|---|---|---|---|---|
| 1401 | Y O S E | 0.747 | `be0f6c8b bd3f3b64 3d3f3b64` | 0.843 | `be21db23 bd57ced9 3d57ced9` |
| 1402 | E Y O S | 0.732 | `be0c8b44 bd3b645a 3d3b645a` | 0.822 | `be1dd2f2 bd526e98 3d526e98` |
| 1403 | Y E O S | 0.762 | `be124dd3 bd43126f 3d43126f` | 0.832 | `be1fbe77 bd54fdf4 3d54fdf4` |
| 1404 | S O Y E | 0.757 | `be115811 bd41cac1 3d41cac1` | 0.842 | `be21a9fc bd578d50 3d578d50` |
| 1405 | S Y O E | 0.747 | `be0f6c8b bd3f3b64 3d3f3b64` | 0.838 | `be20e560 bd56872b 3d56872b` |
| 1406 | Y E O S | 0.743 | `be0ea7ef bd3e353f 3d3e353f` | 0.842 | `be21a9fc bd578d50 3d578d50` |
| 1407 | O E Y S | 0.732 | `be0c8b44 bd3b645a 3d3b645a` | 0.837 | `be20b43a bd5645a2 3d5645a2` |
| 1408 | O Y S E | 0.762 | `be124dd3 bd43126f 3d43126f` | 0.812 | `be1be76c bd4fdf3b 3d4fdf3b` |

The conversion plate has its own stream, independent of the eight draws. Start the same generator at `0x4c43303832555038`. Map an f32 word to an ordered u32 by complementing negative words and toggling the sign bit otherwise. For the inclusive interval from −0.75 to 1.75 let a be the lower code and h the number of codes. Discard generator words at or above `u64::MAX − (u64::MAX mod h)`. Invert the ordering at a plus the word modulo h. In row-major Bayer order take 1,024 words per cell and then 4,096 for the LUT. This reproduces the scalar checks in [Round 3](#pinned-rounding-and-the-two-conversion-plates).

### Retained results and validation

[RB143](../RB143-lc-review.md) reproduced seed 1401 with two permutation restarts. The salts, 747/843/917 strength numerators, +1 row, YVOFSE walk, YOSE block and three A-swatch words above agree. The [History circuit](#crossed-history-block) still issues 20 direct restores per pick per path. That gives 680 per draw and **5,440** over eight draws, or **2,720** without the right block. The right-pick stale two-back model fails on 408 calls. At G512, seed 1401, jump 4→2, blue C at (388,3) is 1.260562420 against stale 0.711281240, a 0.549281180 gap. The O-specific restore faults each fail on 238 calls. [Clear levels](#clear-levels-for-replay) remain 15 × 6 + 2 × 8 = 106 per draw, **848** total. Changing only the item ID leaves C unchanged in all 848 comparisons. Check identity directly at handoff.

**Measured regression checks.** Removing the new product lines from the probe output reproduces the Round 6 log byte for byte. The state model passes at starting lengths 1–200 for both picks. The inherited reference, fixed, round 4, round 5, state and two matrix logs match Round 6. They retain the green, band, forwarding, Undo, Redo, previous, next, restore and Clear controls. Both fault matrices rejected all listed cases (136/136 and 272/272, overlapping sets). The 72 missing-band controls failed as required. The 17 separate fault modes each exited 1. The scalar bypass model still separates seven U8 and three LUT mutations. Previously declared residuals, including three-factor Clear faults, remain as in [Round 6](#clear-admission-and-preserved-checks).

Both scratch models ran offline on Rust 1.99.1 with `-j 3`. The probe checks the printed salts, strengths, move, order, shuffle restarts, Z, odd numerators and right-pick R words against Round 7 alone. The arithmetic and schedule above support replay without the scratch files.

| Scratch evidence | SHA-256 |
|---|---|
| [Draw and state probe](/home/ash/.cache/p14g-1213/pixels/src/main.rs) | `fcddb425a7c6b007e30070867d7d9788a64f9c65af3b99648e1e1a32bb1bdd72` |
| [Plane and producer probe](/home/ash/.cache/p14g-1213/pixels/src/pixels.rs) | `85bbe3e6d7827b1e0c60f9efe7df7e6cbf86734363623133be70543e336f3417` |
| [Eight draws and fault results](/home/ash/.cache/p14g-1213/pixels/round7.log) | `ff3c27e0cec78b5c042906697896fe4839f2e3a328b46b3b14e5b3b4b6a5a28d` |
| [All model source and result hashes](/home/ash/.cache/p14g-1213/probe.sha256) | `821085b01d51f8c8c23aa801807e3d1e391c3193b8efb1ae133d0cc18277e5d7` |

```sh
cd ~/.cache/p14g-1213/pixels
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline -j 3 --release -- /home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/P14-lightcraft-gates/report.md --pixels
```

**Scratch validation.** The [join report difference](/home/ash/.cache/p14g-1213/validation/joins.diff) is one extra use each of LC-10, LC-14, LC-15, LC-20, LC-23 and LC-24. [Seams](/home/ash/.cache/p14g-1213/validation/seams.log) verified **780**. The LightCraft gate rejected both missing reviews, accepted two [stand-ins](/home/ash/.cache/p14g-1213/validation/gates.with-stands) containing only `Verdict LC082: accept ebd51142848ff21c`, and [rejected again](/home/ash/.cache/p14g-1213/validation/gates.after) after both were deleted. RB148 and RB149 are pending. The actual app, guest, recorder, source and rendered caches, first deliveries, codecs, files and reimport remain unverified.

## Round 6 · 13 December 2026 UTC

**Paper proposal and measured reference models.** LC082 crosses film pick with direct restore distance on all 17 sink and cache paths. The Clear admission rule now uses each item's actual recipe and checks item identity at the native handoff. Only LC082 changes in the 100-row study. The candidate is [LG1/LC-R1, `49aeee9bba896ad3`](lightcraft.tsv#L83) and the [manifest](gates-lightcraft.tsv#L2) names RB142 for correctness and RB143 for recomputation. [RB125](../RB125-lc-review.md) · [RB126](../RB126-lc-review.md) · [X71](../X71r-review.md#L35)

**Source.** The user picks a film border and previews or exports the developed scan. The credited SDK route is `interact@1`, `raster.effect`, `plan`, `Raster::kernels` and `g.kernel`, fed by the ordinary raster stage before `Frame::sample` at `plugins-lightcraft@97d2fe48064c:crates/pipeline/src/lib.rs:850–872`. Guest permission is **none** on supplied pixels. A do-nothing guest leaves the negative and film border unchanged. References to app source below use that pin and paths below `crates/`. [Workflow](../../../needs/checks/lightcraft-workflows.md#L152) · [Develop stage](../../../apps/lightcraft.md#L284) · [Compute](../../../compute.md#L859)

### Crossed History block

Each path runs the draw's four S, E, Y and O commits in the same order in two blocks. The left block follows the main walk at F0 baseline and feeds the Clear levels. The right block uses its own cold session and cache root after those levels. Establish the master's right pick in native fixture setup, with baseline S, 0 EV, Normal and the baseline crop. Confirm the live recipe, latest saved step, cursor None and first baseline delivery. Keep one sink and cache path per session. Every recipe in a block keeps the same pick. The calls use the master in both blocks.

From the latest retained index L after the fourth commit, use block-relative indices 0 through 4 for L−4 through L. Step 0 equals the live recipe before the block. Four single-step Undos and four Redos keep cursor None. Four previous actions reach L−1 through L−4, then four next actions reach L−3, L−2, L−1 and None at L. Starting from 4, the 20 direct restore destinations are:

```text
0,1,0,2,0,3,0,4,1,2,1,3,1,4,2,3,2,4,3,4
```

The absolute distances in that order are `[4,1,1,2,2,3,3,4,3,1,1,2,2,3,2,1,1,2,1,1]`. Each directed pair of distinct indices occurs once. After a direct restore to q, the cursor is Some(L−4+q) for q<4 and None at 4. Prime the outgoing state and confirm a warm repeat before every action. Check the complete restored recipe, cursor, and first delivery and producer before any repeat. The named paths are memory and disk for each of G128, G256, G384, G512, L512, L2048, L2560 and L3072, plus PNG. The row's prescribed disk and PNG handling applies to each block. [Pinned History and runner observations](../../../apps/lightcraft.md#L268) · [RN2](../RN2-runner-contract.md#L33)

| Absolute distance, saved steps | Left backward | Left forward | Right backward | Right forward |
|---:|---:|---:|---:|---:|
| 1 | 4 | 4 | 4 | 4 |
| 2 | 3 | 3 | 3 | 3 |
| 3 | 2 | 2 | 2 | 2 |
| 4 | 1 | 1 | 1 | 1 |
| Total per path and draw | 10 | 10 | 10 | 10 |

That is **680** direct restores per draw and **5,440** over eight, half per pick. The right block adds 40 first deliveries per path after setup, or 680 per draw, plus 17 first baseline deliveries. The left block and Clear levels account for 1,263 per draw. These History and Clear instructions account for 1,960 first deliveries per draw including right baseline and the Clear-level selection. Priming repeats are separate.

| History axis pair | X71 coverage |
|---|---|
| Pick × distance | Full product of two picks and distances 1–4, each direction on every path. |
| Pick × path | Both picks on all 17 retained paths. |
| Distance × path | All four distances in both directions on every path. |
| Pick × commit order | Both picks run every sampled order. Orders outside the draw are uncredited because the permutation is drawn once and reused. |
| Distance × commit order | Every distance in both directions for each sampled order, including every contiguous run of commits for that order. Other order-dependent behavior is uncredited because the run order stays fixed inside a draw. |
| Commit order × path | Each sampled order runs on all 17 paths. Independent order enumeration is uncredited because every path reuses the same draw. |

The eight draws use seven distinct S/E/Y/O orders out of the twelve that can end in S or E. Single-step Undo, Redo, previous and next each cross all four edits at both picks and on all paths. Direct restore is the pinned one-command jump (`engine/src/cmd/develop.rs:1648–1660,1702–1712`). The pin exposes single-step Undo and Redo (`engine/src/cmd/edit.rs:7–11`). One-command multi-step Undo and Redo, History of F or V edits, restore endpoints outside the five steps, and distances above four are uncredited. The guest factorisation uses a fresh or verified-reset instance whose only operands are the observed P, strength word, pick point and n. The verified input list and full R comparison enforce that premise. Host-side coverage comes from the scheduled actions.

### Falsifiers

**RB125.** The faulty host applies the right recipe and cursor and delivers the outgoing cached result on a right-pick restore two saved steps back. Every right block issues 2→0, 3→1 and 4→2. All 51 trigger calls per draw differ in C, for 408 over eight draws. The host fails **8/8**. With the right block ablated, the left block still runs. The right-pick direct restores in B and Saved crop tier have distance one, so the model passes **8/8** with no trigger. On G512 for seed 1401, the 4→2 jump reproduces RB125’s blue sample at (388,3). Strength 0.747 and 0 EV produce C=1.260562420, whereas the outgoing 0.843 and −1 EV produce C=0.711281240. The absolute gap is 0.549281180 in linear gain-plane units. Both recipes have edited Y and the half turn. The deciding checks are `obs.first_delivery@1`, `obs.handoff@1` and the consumed producer in `obs.route_trace@1`. [RB125](../RB125-lc-review.md#a-right-pick-two-step-restore-passes-the-gate) · [Runner](../RN2-runner-contract.md#L33)

**Orientation counterexample.** Restrict the fault to right-pick backward distance two crossing the O commit. O lies at position p in 1–4. A jump from a to a−2 crosses it exactly when a−2<p≤a. At least one of a=2,3,4 satisfies this for every p. In the model both reusing the whole outgoing C and using only the outgoing orientation with the target's other fields cause 238 bad deliveries each, across all 17 paths and all eight draws. Both fail **8/8**. At seed 1401, the RB125 4→2 witness keeps O in both recipes. The O-specific witness is 2→0, which crosses O and Y. The replay table below gives the witness per draw for the wrong orientation alone. Other three-factor combinations retain the row's uncredited status, except for the stated fixed-net product. [C model](/home/ash/.cache/p14f-1213/pixels/src/pixels.rs#L284)

**Indices and caches.** The pin reads a zero-based index into the currently retained list, and at capacity each append drains the oldest step. Starting at lengths 1, 197 and 200 yields L=4, 199 and 199 with pre-block indices 0, 195 and 195. At capacity the first previous is Some(198). An absolute lifetime index fails all 20 jumps after the four cap drains. A cache keyed solely on absolute jump distance gives 16 wrong target reuses per circuit. The first pair is 0→1 followed by 1→0. Both picks separate those states. Trimming at the cap remains uncredited. A host delaying trim could keep 204 steps in the model, use L=203, and still pass the relative checks. Reuse keyed only on distance from latest after an intervening append is also uncredited. On an unchanged list each distance from latest denotes a fixed step. For steps 100–104, offset 3 denotes 101 before an append and 102 after it. The block issues its direct restores with the list unchanged. [RB125](../RB125-lc-review.md#history-indices-and-stale-restore-caches) · [RB126](../RB126-lc-review.md#history-indices-and-counterexample) · Source `catalog/src/lib.rs:90,1081–1113`, `catalog/src/model.rs:496–512`, `engine/src/cmd/develop.rs:1702–1712`.

### Clear admission and preserved checks

The ordinary six levels and the eight L512 levels reproduce all 60 and 70 pairs of item, pick, S, E, O and crop. Removing m1 loses master × left pick, edited strength × edited Y, and −1 EV × half turn. There are **106 clears per draw**, **848** in all. The default-left fault changes 53 levels per draw and the lost-tight-crop fault changes four, two on each L512 path. Both fail in every draw. At m4 the expected source request is edge 1024 px, producing Preview 2560. For the full-width substitution the request is edge 512 px and uses Thumb 512. After Clear check the unchanged live recipe, sole saved step, cursor None and first delivery. Undo must recover the previous list and cursor, and Redo must recover the sole step. [Clear levels table](#clear-levels-for-replay) · [RB107](../RB107-lc-review.md) · Source `engine/src/cmd/develop.rs:1641–1647`, `engine/src/media/session.rs:47–69`, `engine/src/media/source.rs:65–99`.

For each level, substitute each other scheduled value of pick, S, E, O and crop one at a time. For item selection compare the other item's actual recipe. Use the copy's c1 from the master and the master's final m3 or m4 from the copy. These are reference comparisons. Require a C gap above 0.00002 somewhere on the grid for each substitution and each clear-level setup commit. The 848 identity-only substitutions in the model give C difference zero. Actual item, source, live version and placement are checked through `obs.native_state@1` and `obs.handoff@1`, including when the result is pixel-identical. The list and first delivery remain required after each Clear, Undo and Redo. [RB125 item finding](../RB125-lc-review.md#clear-admission-and-retained-values) · [RN2](../RN2-runner-contract.md#L36)

| Whole-plane comparison | Count per draw | Smallest maximum gap across all draws, linear C |
|---|---:|---:|
| Other value of one recipe field | 546 | 0.028444827 |
| Clear-level setup commit | 248 | 0.042187452 |
| Pair of scheduled clear states on the same path, diagnostic | 281 | 0.5011159 |
| Directed History jump, left pick | 340 | 0.06125003 |
| Other item's actual current recipe | 106 | 0.5011159 |
| Directed History jump, right pick | 340 | 0.05906248 |
| Identity-only substitution, diagnostic | 106 | 0 |

The 2,096 clear field-write instances with at most one predicate all fail when the separate default 0.750 is included. The two-predicate set still has 2,000 survivors out of 7,936. Restricted to level values there are 1,912 instances with at most one predicate, all rejected, and 2,000 survivors out of 7,232 with two predicates. A right-tight-only write of −1 EV remains uncredited. That clear already uses −1 EV and a harmful write would also require exposure to be 0 EV. A general exposure or orientation reset is distinguished by the scheduled levels. [Clear results](../RB125-lc-review.md#clear-coverage-and-the-hard-counterexample)

The inherited RB108 controls reproduce: **42** drawn-strength choices, **44** net levels, **264** net requests, **4,488** exact swatch comparisons, and **1,496** sweep deliveries. At unit green and pick A the reference is (0.75, −0.046875, 0.65625) at 0.750 and (0.748, −0.04675, 0.6545) at 0.748. Each green pass-through fault fails six cells and survives when the swatches are removed. The red 0.748 band control still gives `0x3f44b959`. The 1,942 addressed samples at each width are distinct. Neither 0.748 nor 0.750 occurs as a drawn strength. In RB88 finding F1 the smallest lower-band magnitude is `8389×2^-23` and its product with stored 0.732 is about `7.320342×10^-4`, above 0.000732. F3 uses exact affine operand words. Its removed early-cast diagnostic stays out of the gate. [RB108](../RB108-lc-review.md#results-against-the-brief)

### Draw replay

Initialize one unsigned 64-bit state with each seed 1401 through 1408. One draw adds `0x9e3779b97f4a7c15` with wraparound and returns `mix(state)`. In `mix`, apply XOR with a right shift of 30, multiply by `0xbf58476d1ce4e5b9`, apply XOR with a right shift of 27, multiply by `0x94d049bb133111eb`, then apply XOR with a right shift of 31. Both multiplications wrap in u64. `index(n)` uses one draw modulo n.

1. Use two draws for the F0 and F1 salts in that order.
2. In order for i=0,1,2, take `index(7)` then `index(2)` and set the strength numerator to `[732,812,902][i] + 5×index(7) + index(2)`. Convert each numerator divided by 1000 to binary32 once.
3. Take the signed output-row move from `[−3,−2,−1,1,2,3][index(6)]`.
4. Start with `[0,1,2,3,4,5]` = S,E,F,Y,O,V. For j=5 down to 1 take `index(j+1)` and swap that slot with j. Restart the shuffle with the same generator state and identity order until the last entry is 0 or 1. Delete F and V from this order to obtain the four History commits for both picks.
5. Derive each file's `Z[c] = 0.75 + ((salt >> (12c)) & 4095)/2^17`. For the two odd blocks at x0=480 and 504 set `j = mix(salt XOR (3x0+c)) >> 45`. The numerators are `(j>>16)×131072 + 32768 + 2(j & 32767) + 1`, divided by `2^23`, with sign minus at 480 and plus at 504.

**Admission order.** Apply the input-side H plate checks first: exact colours, magnitude bands, endpoint and near-zero separation at all specified picks, strengths and source widths. Then check signed sampled endpoints at every sink, the 192 binary edges and 128 third-value comparisons per sink, and the isolated and ordered walk edits, fork and returns. Include the border and isolated tier-pick rewrites, tight and saved crop tier checks, and the fine full-size swap. Apply the row's per-row and per-column geometry conditions. Finally check all History jumps at left and right and the Clear levels substitutions and commits, including the other item's actual recipe. On an input admission miss take the next salts from the same generator and redraw the whole input set in this order. Candidate outcomes and the faulty-host catalogue never govern admission. In the scratch reference runs all eight seed attempts passed the checks modelled, with zero whole-input redraws. The 28 permutation restarts are separate.

| Seed | salt0 | salt1 | s | dy | Order | Restarts | Z0 words | Z1 words |
|---|---|---|---|---|---|---|---|---|
| 1401 | `604d77009c9b2fcc` | `45a8d26c21154ea6` | 747, 843, 917 | 1 | Y V O F S E | 2 | `3f47e600 3f44d900 3f404e00` | `3f475300 3f40aa00 3f461080` |
| 1402 | `d516109fbc34ae7f` | `fae4b84c10ea35c8` | 732, 822, 907 | 3 | E V Y O F S | 5 | `3f473f80 3f41a500 3f47de00` | `3f42e400 3f475180 3f460800` |
| 1403 | `fd5e9a83078b9037` | `f910efc03c8b67c4` | 762, 832, 908 | 3 | Y E V O F S | 2 | `3f401b80 3f445c80 3f418380` | `3f43e200 3f445b00 3f401e00` |
| 1404 | `493f4e87b3a8ab2f` | `95376ce629ff6218` | 757, 842, 932 | −2 | S V F O Y E | 0 | `3f459780 3f454500 3f43d980` | `3f410c00 3f47fb00 3f431480` |
| 1405 | `6802d24ee833c803` | `315bf34362d85ca3` | 747, 838, 908 | −3 | S V Y O F E | 5 | `3f440180 3f419e00 3f477400` | `3f465180 3f46c280 3f41b100` |
| 1406 | `2fe1ecace818924a` | `dda6f3bb6482f88d` | 743, 842, 903 | 3 | Y E F V O S | 8 | `3f412500 3f40c480 3f467400` | `3f444680 3f441780 3f45b200` |
| 1407 | `d270744ddd556814` | `eef53aa177d5994e` | 732, 837, 908 | 3 | O V E F Y S | 0 | `3f440a00 3f42ab00 3f46ee80` | `3f44a700 3f46ac80 3f40bb80` |
| 1408 | `1c92c79db3374848` | `b8f9c6d5ed0cf33e` | 762, 812, 912 | −2 | F O V Y S E | 6 | `3f442400 3f41ba00 3f46d980` | `3f419f00 3f406780 3f42f680` |

Odd numerators, as F0 at x0=480, F0 at 504, F1 at 480, F1 at 504, each RGB:

| Seed | Numerators |
|---|---|
| 1401 | 596203,855171,606841 · 455545,83609,863779 · 63895,172733,848135 · 469031,971417,963891 |
| 1402 | 81253,229191,331969 · 178239,708749,880667 · 844171,218645,690053 · 1003059,358405,1010775 |
| 1403 | 197113,998393,301929 · 93977,189623,192511 · 867655,621451,741767 · 202745,611435,609293 |
| 1404 | 441593,491041,834059 · 1006783,841481,339807 · 714007,740397,995365 · 870411,724635,825091 |
| 1405 | 732951,836627,876197 · 176499,176963,855881 · 352133,163917,298475 · 46513,747377,835909 |
| 1406 | 470029,170945,833395 · 1013871,164629,695947 · 430413,838351,722029 · 342661,478465,296857 |
| 1407 | 42375,211059,853631 · 76505,53389,431323 · 598339,82427,206475 · 444371,561201,429075 |
| 1408 | 881935,964547,601681 · 597961,848365,340709 · 176629,988607,569347 · 737195,334997,175669 |

Block values per draw. Block order is the History block's commit order. R is f32(f32(B−A) × f32(s/1000)) at the exact A swatch with the right pick. The left-pick fault gives (0,0,0).

| Seed | Block order | Baseline S | R at baseline S (words) | Edited S | R at edited S (words) |
|---|---|---|---|---|---|
| 1401 | Y O S E | 0.747 | `be0f6c8b bd3f3b64 3d3f3b64` | 0.843 | `be21db23 bd57ced9 3d57ced9` |
| 1402 | E Y O S | 0.732 | `be0c8b44 bd3b645a 3d3b645a` | 0.822 | `be1dd2f2 bd526e98 3d526e98` |
| 1403 | Y E O S | 0.762 | `be124dd3 bd43126f 3d43126f` | 0.832 | `be1fbe77 bd54fdf4 3d54fdf4` |
| 1404 | S O Y E | 0.757 | `be115811 bd41cac1 3d41cac1` | 0.842 | `be21a9fc bd578d50 3d578d50` |
| 1405 | S Y O E | 0.747 | `be0f6c8b bd3f3b64 3d3f3b64` | 0.838 | `be20e560 bd56872b 3d56872b` |
| 1406 | Y E O S | 0.743 | `be0ea7ef bd3e353f 3d3e353f` | 0.842 | `be21a9fc bd578d50 3d578d50` |
| 1407 | O E Y S | 0.732 | `be0c8b44 bd3b645a 3d3b645a` | 0.837 | `be20b43a bd5645a2 3d5645a2` |
| 1408 | O Y S E | 0.762 | `be124dd3 bd43126f 3d43126f` | 0.812 | `be1be76c bd4fdf3b 3d4fdf3b` |

At both picks every draw uses these relative cursors after previous, next and the circuit:
`L−1 L−2 L−3 L−4 · L−3 L−2 L−1 None · L−4 L−3 L−4 L−2 L−4 L−1 L−4 None L−3 L−2 L−3 L−1 L−3 None L−2 L−1 L−2 None L−1 None`.

The G512 replay below changes only the sampled orientation on the first detected right-pick backward jump of distance two across O. All samples are blue. L and R in the margin columns mean the left and right pick, respectively. The margin is the smallest per-jump maximum C gap for that pick over all paths in that draw.

| Seed | First backward jump across O | Pixel, px | Correct C | With outgoing orientation | Rejecting calls on 17 paths | Min L | Min R |
|---:|---|---|---:|---:|---:|---:|---:|
| 1401 | 2→0 | (101,4) | 1.260562420 | 0.000000000 | 34 | 0.16799998 | 0.16200006 |
| 1402 | 3→1 | (110,4) | 0.617624998 | 0.000000000 | 34 | 0.078750014 | 0.07593751 |
| 1403 | 3→1 | (103,1) | 1.285875082 | 0.000000000 | 34 | 0.06125003 | 0.05906248 |
| 1404 | 2→0 | (102,4) | 1.277437568 | 0.000000000 | 34 | 0.14874995 | 0.1434375 |
| 1405 | 3→1 | (100,4) | 1.414124966 | 0.000000000 | 34 | 0.15925002 | 0.15356255 |
| 1406 | 3→1 | (102,1) | 1.253812432 | 0.000000000 | 34 | 0.08662504 | 0.08353132 |
| 1407 | 2→0 | (102,4) | 1.235249996 | 0.000000000 | 17 | 0.09187502 | 0.08859378 |
| 1408 | 2→0 | (103,4) | 1.285875082 | 0.000000000 | 17 | 0.087499976 | 0.084374905 |

### Clear levels for replay

Level order is top to bottom. b is the wide baseline crop, y is the drawn Y crop and t is the centred tight crop.

| # | Item | Pick | S | E | O | Crop | Paths | Commits to reach it |
|---|---|---|---|---|---|---|---|---|
| m1 | master | left | edited | −1 | half | y | all | none (state after the restores) |
| m2 | master | right | baseline | 0 | half | y | all | pick, S, E |
| m3 | master | right | edited | −1 | Normal | b | all | S, E, O, crop |
| m4 | master | right | edited | −1 | half | t | L512 | O, crop |
| — | select copy (V) | | | | | | all | |
| c1 | copy | right | baseline | 0 | Normal | b | all | none (copy's walk baseline) |
| c2 | copy | left | baseline | −1 | Normal | y | all | pick, E, crop |
| c3 | copy | left | edited | 0 | half | b | all | S, E, O, crop |
| c4 | copy | left | baseline | 0 | Normal | t | L512 | S, O, crop |

### Full-plane reference replay

The C probe uses a 3,072 × 384 px F0 plate with alpha 1. Substitute the F1 salt to obtain F1 for the inherited checks. For each channel c outside the following overrides, use `k = mix(salt XOR (3(3072y+x)+c)) >> 41` and `(floor(5k/2)−6291456)/2^23`. Set A=(1,0.9375,0.875) and B=(0.8125,0.875,0.9375). Grey means the same value in all three channels. Use these overrides in precedence order from top to bottom.

| Pixel region | Value |
|---|---|
| y<12, with `abs(x−768)<24` or `abs(x−2304)<24` | A or B respectively |
| y outside [12,372) and `abs(x−1536)<12`, or x outside [12,3060) and `abs(y−192)<12` | (1.75, −0.75, 1.75) |
| y in [120,264), x in [600,744) or [1872,2016) | Grey −0.75 or 1.75 respectively |
| y in [180,204), 12 successive 24 px blocks from x=240 | Grey −0.75, grey 1.75, A−2^-16, A+2^-16, B−2^-16, B+2^-16, Z−2^-16, Z+2^-16, grey −0.0625, grey +0.0625, then the two drawn odd blocks |
| y in [180,204), eight 24 px blocks from x=768 indexed i=0..7 | Channel c of (0.25,−0.25,0.5) if bit c of i is set, positive zero otherwise |
| y in [180,204), seven 24 px blocks from x=960 indexed i=1..7 | Each channel c is bit c of i as binary32 |
| y in [180,204), three 24 px blocks from x=1128 | A, B and Z |
| (1536,194) and (1537,194) | Grey 0.125 and 0.75 respectively |

For a source width n and height n/8, choose original coordinates `floor((2i+1)×3072/(2n))` on each axis. Pick from column n/4 or 3n/4 at row floor(n/512). At each pixel compute binary32 `R = round32(round32(pick−P)×S)`. Turn 180° when O is half. For output width w, ordinary paths use n=512 for G128/G256/G384/G512/L512, n=2560 for L2048/L2560, and n=3072 for L3072/PNG. The tight L512 crop uses n=2560. The probe shares a C plane between equal route grids and weights comparisons by the memory, disk and export paths using that grid.

Use g=1 for a full-width crop and g=2 for the tight crop. If n/(gw)>1.25, downsample to width m=gw and height m/8 with a separable Mitchell–Netravali prefilter with both parameters 1/3. For each axis and destination index i, the centre in source edge coordinates is `(i+0.5)×scale` where scale is source size divided by destination size. Use source indices from `floor(centre−2×scale)` through `ceil(centre+2×scale)−1`, truncated to the source bounds. Evaluate the kernel at `(j+0.5−centre)/scale`, normalize by the sum of those weights, and accumulate in increasing j, first x then y, in binary32. Otherwise m=n and no prefilter runs.

Use edge x0=0 for wide or m/4 for tight. The baseline top is 1/4, the Y top is `1/4 + round(2^40×8d/w)×2^-40` with halfway values away from zero, and the tight top is 3/8. Set y0=top×m/8. Use binary64 centre coordinates `(x+0.5)m/(gw)+x0` and `(y+0.5)m/(gw)+y0`, then pass them as binary32 to the bilinear sampler. Interpolate horizontally then vertically on pixel centres, clamping indices at the plane edge. Each output has w×w/16 samples. Apply a floor at zero then multiply by 1 at 0 EV or 1/2 at −1 EV. Compare full C by the largest absolute channel gap. For G512 in the tables, x and y count from zero.

### Verification

The state model passed for both picks over eight draws and starting lengths 1–200. Every C admission comparison exceeded the required margin. The state and scalar reruns retain the named Clear faults, the previous/next and second Undo/Redo faults, the plain two-back stale restore, RB87's two green pass-throughs and the band and forwarding faults. The inherited `round5`, `round4`, `fixed`, `reference`, `round3-matrix` and `matrix` logs are byte-identical to P14e's. They include 272 of 272 round-3 model rejections, all 72 required band removals and 136 of 136 initial pixel faults. Seventeen earlier individually runnable fault modes, including the Add, pick-space and placement cases, each exited 1. [Inherited fault exits](/home/ash/.cache/p14f-1213/model/inherited-individual.log) · [Probe and log hashes](/home/ash/.cache/p14f-1213/probe.sha256)

Both probes are dependency-free and were built offline with Rust 1.99.1 and `-j 3`.

```sh
cd ~/.cache/p14f-1213/model
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline -j 3 --release -- round6-state
cd ~/.cache/p14f-1213/pixels
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline -j 3 --release -- /home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/P14-lightcraft-gates/report.md --pixels
```

| File in scratch | SHA-256 |
|---|---|
| [pixels/src/main.rs](/home/ash/.cache/p14f-1213/pixels/src/main.rs) | `cb8e2fbbda0d6d36de8c29a3991add21314f2d7dd1a3388307997635711e6357` |
| [pixels/src/pixels.rs](/home/ash/.cache/p14f-1213/pixels/src/pixels.rs) | `61a5571140f1b38a330f73c2febc6c994e4f94cff8f4aa84024f2dae1fe22b6f` |
| [pixels/round6.log](/home/ash/.cache/p14f-1213/pixels/round6.log) | `ba3982afb9ade2872406aad38315f1e74d31ade42cca2477797ee97de5d09c5b` |
| [model/src/main.rs](/home/ash/.cache/p14f-1213/model/src/main.rs) | `3216dcf4bab8d6526795a38c82e3a360278082c95a4b704c4d78305d3498abdb` |
| [model/src/round5.rs](/home/ash/.cache/p14f-1213/model/src/round5.rs) | `193eb85d01d1722c7ca52b2102b5d2a1ab752120cc0692d7b360ff573ad4c902` |
| [model/round6-state.log](/home/ash/.cache/p14f-1213/model/round6-state.log) | `06c8c66fea3b2b83b4ea4265b4f4836fd446b32daacdb84aeae1f199278458bf` |

**Scratch gate check.** `xtask joins docs` on the copied joins and gates differs from the installed report by one extra use of LC-10, LC-14, LC-15, LC-20, LC-23 and LC-24. `xtask seams` printed **780 verified**. `--gates lightcraft` failed with the two missing reviews and passed with two stand-ins containing only `Verdict LC082: accept 49aeee9bba896ad3`. Both stand-ins were deleted. [Join diff](/home/ash/.cache/p14f-1213/validation/joins.diff) · [Seams](/home/ash/.cache/p14f-1213/validation/seams.log) · [Missing reviews](/home/ash/.cache/p14f-1213/validation/gates.no-reviews) · [Stand-in check](/home/ash/.cache/p14f-1213/validation/gates.with-stands)

**Unverified.** Live verification remains pending for native session behavior, the Wasm adapter and recorder, actual first delivery and producer, item custody, cache I/O, codecs, export, Add and the guard path. RB142 and RB143 are pending.

## Round 5 · 13 December 2026 UTC

**Paper proposal with a measured state model.** LC082 round 5 closes RB107. It adds the clear state as an axis and enumerates it with a strength-2 covering array. The History block now takes its indices after the four commits, so a correct host passes at the 200-step cap. It also enumerates restore distance. Every value RB107 and RB108 reproduced is unchanged. The proposed [row](lightcraft.tsv#L83) is LG1/LC-R1 at `4efbd76a85ff3da9`. The [manifest](gates-lightcraft.tsv#L2) names RB125 (correctness) and RB126 (recomputation). Only LC082 changed in the 100-row study. App paths refer to `plugins-lightcraft@97d2fe48064c:crates/`. [RB107](../RB107-lc-review.md) · [RB108](../RB108-lc-review.md) · [X71](../../LEDGER.md#L579)

The trace is unchanged: `interact@1`, `raster.effect`, `plan`, `Raster::kernels` and `g.kernel` before `Frame::sample` (`pipeline/src/lib.rs:850–872`). Guest permission is **none**. A do-nothing guest leaves the negative and film border unchanged.

### What changed in the row

| RB107 or RB108 finding | Round-5 change |
|---|---|
| Clear resets the film pick to the default left point (0 of 136 clears had the right point) | New **Clear levels** block on every sink and cache path. Pick at the clear is left or right on both items. |
| Clear loses the tight crop (0 tight clears) | Two tight levels on each L512 path, one per item, with the centred rectangle [1/4,3/4] by [3/8,5/8]. |
| History block fails a correct host at the cap (h0 199, row requires 202) | Indices come from L, the latest index after the four commits. Step L−4 is the pre-block recipe at any list length. |
| Direct two-step restore is never issued | 20 restores: every directed jump between the five block steps, distances 1 to 4 each way. |
| Undo of clear can lose the old list | edit.undo and edit.redo after every clear, with the list and cursor compared. |
| F3: casting top early gives `0x41840000` at k=3 minus | **Removed.** 1/4 − 3×2^-26 is exact in binary32, so an early cast changes nothing. RB107 is right. The operand checks and binary64 geometry stay. |
| RB108: the round-4 counterexample paragraph says 8 swatches, 2,112 cells | Correction: the final net has 17 swatches, 17 × 44 × 3 × 2 = **4,488** exact comparisons. The row already said 4,488. The round-4 report text is left as written. |
| RB108: restart count not stated | The permutation rule restarts **28** times over seeds 1401–1408. Per seed: 2, 5, 2, 0, 5, 8, 0, 6. Measured with a separate replay of the generator. |

### Clear levels

At the pin `history.clear` keeps the active photo's current settings as the only step and clears the cursor (`engine/src/cmd/develop.rs:1641–1647`). The live recipe must not change. A plugin-aware host could still rebuild fields on clear. RB107 found two such hosts that every required clear missed.

A level is (item, pick, S, E, O, crop) at the moment of the clear. S is the draw's baseline or edited value. E is 0 or −1 EV. O is Normal or half turn. Crop is H's baseline rectangle (b), the edited Y rectangle (y) or the tight rectangle (t).

| # | Item | Pick | S | E | O | Crop | Paths | Commits to reach it |
|---|---|---|---|---|---|---|---|---|
| m1 | master | left | edited | −1 | half | y | all | none (state after the restores) |
| m2 | master | right | baseline | 0 | half | y | all | pick, S, E |
| m3 | master | right | edited | −1 | Normal | b | all | S, E, O, crop |
| m4 | master | right | edited | −1 | half | t | L512 | O, crop |
| — | select copy (V) | | | | | | all | |
| c1 | copy | right | baseline | 0 | Normal | b | all | none (copy's walk baseline) |
| c2 | copy | left | baseline | −1 | Normal | y | all | pick, E, crop |
| c3 | copy | left | edited | 0 | half | b | all | S, E, O, crop |
| c4 | copy | left | baseline | 0 | Normal | t | L512 | S, O, crop |

Each level is primed and its warm repeat verified, then cleared. After the clear the first delivery must equal the pre-clear result. The live recipe must be unchanged in every field, both picks included. There must be exactly one listed step equal to it and cursor None. Then edit.undo must restore the pre-clear list and cursor with unchanged pixels, and edit.redo must give the single step again. Each commit between levels is one `develop_op` and its first delivery is compared.

**Covering.** Rows m1–m3 and c1–c3 contain all 60 level pairs of the six factors. With m4 and c4 the L512 rows contain all 70 (crop has three levels). The probe checks every pair. A clear that writes any constant into one field, unconditionally or only when one other factor has one level, changes the live recipe at some level. The probe built all 2,096 such hosts; all fail. Hosts conditioned on two other factors are three-factor faults and are uncredited: 2,000 of 7,936 pass.

**Admission.** A draw is admitted only if, at every clear level, setting any one field to each other value it takes among that path's levels changes C by more than 0.00002 at some sample. Every clear-level commit must do the same. The probe models this at the state level and at the exact A swatch below. It does not compute the full sampled C planes for these 14 states (see Not verified).

**Hard counterexample.** A host keeps the right point on clear but resets strength to its default. The after-clear clause catches it. Three levels clear with the right pick: m2 (baseline S), m3 (edited S) and c1 (baseline S). The default is one fixed value, so it differs from at least one of the two drawn values. No draw uses 0.750, so a default of 0.75 differs at all three. The probe confirms both: default 750 fails 8 of 8; a default equal to either drawn S fails 8 of 8 on both path kinds. Without m3, a host whose default equals the baseline S passes 8 of 8. The first delivery catches it at the pixel. The native recipe read catches it even where pixels might agree.

**RB107's falsifying run.** At m3 seed 1401 clears with the master's right pick and edited S 0.843. At the exact A swatch R RGB is (−0.1580625, −0.0526875, 0.0526875), binary32 words `be21db23 bd57ced9 3d57ced9`. The default-pick host gives (0, 0, 0). At m4 on L512 a host that loses the tight crop requests a 512 px edge and Thumb 512 instead of 1024 px and Preview 2560 (`engine/src/media/session.rs:47–69`, `engine/src/media/source.rs:65–99`).

### History block at the cap

`catalog/src/lib.rs:90,1094–1113` caps the list at 200 and drains the oldest entries on each push. Round 4 took h0 before the commits, so at the cap previous gave Some(198) where the row required Some(202). Round 5 reads L after the fourth commit. Steps L−4..L are the five block steps whatever the length. Previous gives Some(L−1) to Some(L−4). Next gives Some(L−3), Some(L−2), Some(L−1), None. The row also requires step L−4 to equal the pre-block live recipe.

The probe ran the reference from starting lengths 1, 2, 5, 100, 196, 197, 198, 199 and 200 on both path kinds in all eight draws. All pass with the same relative cursors. The round-4 rule passes up to length 196 and fails from 197. At 200 it fails with "previous 1: cursor Some(198), row requires Some(202)", in 8 of 8 draws. List length is recorded but not enumerated. Faults specific to trimming at the cap are uncredited.

### Restore distance

`history.restore {index}` moves any number of steps in one command (`engine/src/cmd/develop.rs:1648–1660,1700–1712`), so X71 needs it issued as a multi-step command. After next, the block issues restores to L−4+q for q = 0,1,0,2,0,3,0,4,1,2,1,3,1,4,2,3,2,4,3,4. That is an Eulerian circuit of the complete directed graph on the five steps. It has 20 jumps, distances 1 to 4 in both directions, and it ends at L. Cursors are Some(L−4+q) for q<4 and None for q=4. Restores outside the five steps and longer distances are uncredited.

### X71

**Commands.** Every History command the pin exposes is issued as one command on every sink and cache path.

| Command | Pinned source | Issued in the History block |
|---|---|---|
| `edit.undo`, `edit.redo` | `engine/src/cmd/edit.rs:7–11` | 4 each, then one each after every clear |
| `history.previous`, `history.next` | `engine/src/cmd/develop.rs:1662–1684` | 4 each |
| `history.restore {index}` | `engine/src/cmd/develop.rs:1648–1660,1700–1712` | 20, all directed distances 1–4 |
| `history.clear` | `engine/src/cmd/develop.rs:1641–1647` | 6 levels per path, 8 on L512 |

The pin has no one-command multi-step Undo or Redo; they stay uncredited. History after F or V stays uncredited. B and the saved crop tier are unchanged.

**Axis pairs.** Two axes are added to round 4's nine: restore distance and clear state. Round 4's matrix and codes stand. The new pairs are:

| Pair | How | Evidence |
|---|---|---|
| clear state × sink and cache path | every path runs every level; tight only on L512 | levels table |
| clear state × S, E, O, crop | strength-2 covering array | 60 and 70 pairs checked |
| pick × item at the clear | inside the array (4 pairs) | m1–m3, c1–c3 |
| clear × Undo and Redo | Undo and Redo after every clear | `ClearUndoListLost` |
| restore distance × commit run | every directed jump between the five steps | circuit check |
| restore distance × sink | every path | block on every path |
| clear state or restore distance × guest | factorised by the instance invariant | round 4 |

The instance invariant is round 4's: a fresh or verified-reset instance per dispatch, the runner records every operand and the whole R, so the guest sees only P, the strength word, the pick point and n. Clear state and restore distance reach the guest only through those operands.

**Uncredited.** Three-factor clear faults. Trimming at the 200-step cap. Restores outside the five block steps or longer than 4. Tight crop away from L512. Everything round 4 left uncredited.

**Cost.** Per sink and cache path the block is now 40 actions plus the clear levels: 73 first deliveries on 15 paths and 84 on the two L512 paths, so 1,263 per draw instead of 391.

### Measured

One probe run, state and scalar models. [Round 5 log](/home/ash/.cache/p14e-1213/model/round5.log)

| Fault model | Caught by | Full block | Ablation | Ablated block |
|---|---|---|---|---|
| `ClearPickDefault` (RB107) | first delivery | fails 8/8 | no right-pick clear levels | passes 8/8 |
| `ClearCropLost` (RB107), L512 | first delivery | fails 8/8 | no tight levels | passes 8/8 |
| `ClearStrengthDefault(750)` | first delivery | fails 8/8 at every level | none needed: no draw uses 750 | — |
| `ClearStrengthDefaultRightPick` (hard counterexample) | first delivery | fails 8/8; also with default = either drawn S | no m3, default = baseline S | passes 8/8 |
| `ClearCopyFromMaster`: copy takes the master's pick on clear | first delivery | fails 8/8 | no copy levels | passes 8/8 |
| `ClearUndoListLost`: Undo of clear keeps one step | native state | fails 8/8 | no Undo after clear | passes 8/8 |
| `RestoreTwoBackStale` (RB107's challenge) | first delivery | fails 8/8 | round 4's two restores | passes 8/8 |
| `PreviousNextCropStale`, `SecondUndoStale`, `SecondRedoStale` (round 4) | first delivery | fail 8/8 | — | — |
| 2,096 single-condition clear writes | either | all fail | — | — |
| 7,936 two-condition clear writes | either | 2,000 pass (uncredited) | — | — |

"Fails 8/8" means it fails on an L512 path and on a non-L512 path in every draw. `ClearCropLost` acts only on tight crops, so it is checked on L512. The faulty state is modelled from a 1- and a 200-step list.

**Earlier faults.** The same build reruns round 4's commands. The `round4`, `fixed`, `reference`, `round3-matrix` and `matrix` logs are byte-identical to P14d's. So round 4's seven faults, the 272 of 272 round-3 rejections, all 72 band removals and the 136 of 136 round-1 pixel failures still fail. RB87's guests at 0.750 and 0.748 still fail the extended net.

### Draw replay

The generator, order of draws and admission order are unchanged from round 4. They are restated here so this section replays alone.

**Generator.** The state is one u64, set to the seed. One draw adds `0x9e3779b97f4a7c15` with wrapping and returns `mix(state)`. `mix` is: `z ^= z>>30; z *= 0xbf58476d1ce4e5b9; z ^= z>>27; z *= 0x94d049bb133111eb; z ^= z>>31`, wrapping. `index(n)` is one draw modulo n. Seeds are 1401 to 1408, one generator per seed.

**Order within a draw.** (1) salt0 = draw, salt1 = draw. (2) For i=0,1,2: s[i] = [732,812,902][i] + 5×index(7) + index(2), index(7) first. (3) dy = [−3,−2,−1,1,2,3][index(6)]. (4) Start the order at [0,1,2,3,4,5] = S,E,F,Y,O,V. For j=5 down to 1 take k=index(j+1) and swap positions k and j. If the last entry is not 0 or 1, restart from [0..5] with the same generator. Z[c] = 0.75 + ((salt >> 12c) & 4095)/2^17. For the odd blocks, x0=480 (sign −) and 504 (sign +), and per channel j = mix(salt XOR (3x0+c)) >> 45. The numerator is (j>>16)×131072 + 32768 + 2(j & 32767) + 1 over 2^23. The History block's class order is the draw order with F and V removed. The clear levels use s[0] as baseline S and s[1] as edited S.

**Admission order.** As round 4, then the History block jumps and the clear-level fields and commits. Any failure redraws the whole set. All eight seeds were admitted at the first attempt in the state model.

| Seed | salt0 | salt1 | s | dy | Order | Restarts | Z0 words | Z1 words |
|---|---|---|---|---|---|---|---|---|
| 1401 | `604d77009c9b2fcc` | `45a8d26c21154ea6` | 747, 843, 917 | 1 | Y V O F S E | 2 | `3f47e600 3f44d900 3f404e00` | `3f475300 3f40aa00 3f461080` |
| 1402 | `d516109fbc34ae7f` | `fae4b84c10ea35c8` | 732, 822, 907 | 3 | E V Y O F S | 5 | `3f473f80 3f41a500 3f47de00` | `3f42e400 3f475180 3f460800` |
| 1403 | `fd5e9a83078b9037` | `f910efc03c8b67c4` | 762, 832, 908 | 3 | Y E V O F S | 2 | `3f401b80 3f445c80 3f418380` | `3f43e200 3f445b00 3f401e00` |
| 1404 | `493f4e87b3a8ab2f` | `95376ce629ff6218` | 757, 842, 932 | −2 | S V F O Y E | 0 | `3f459780 3f454500 3f43d980` | `3f410c00 3f47fb00 3f431480` |
| 1405 | `6802d24ee833c803` | `315bf34362d85ca3` | 747, 838, 908 | −3 | S V Y O F E | 5 | `3f440180 3f419e00 3f477400` | `3f465180 3f46c280 3f41b100` |
| 1406 | `2fe1ecace818924a` | `dda6f3bb6482f88d` | 743, 842, 903 | 3 | Y E F V O S | 8 | `3f412500 3f40c480 3f467400` | `3f444680 3f441780 3f45b200` |
| 1407 | `d270744ddd556814` | `eef53aa177d5994e` | 732, 837, 908 | 3 | O V E F Y S | 0 | `3f440a00 3f42ab00 3f46ee80` | `3f44a700 3f46ac80 3f40bb80` |
| 1408 | `1c92c79db3374848` | `b8f9c6d5ed0cf33e` | 762, 812, 912 | −2 | F O V Y S E | 6 | `3f442400 3f41ba00 3f46d980` | `3f419f00 3f406780 3f42f680` |

Odd numerators, as F0 at x0=480, F0 at 504, F1 at 480, F1 at 504, each RGB:

| Seed | Numerators |
|---|---|
| 1401 | 596203,855171,606841 · 455545,83609,863779 · 63895,172733,848135 · 469031,971417,963891 |
| 1402 | 81253,229191,331969 · 178239,708749,880667 · 844171,218645,690053 · 1003059,358405,1010775 |
| 1403 | 197113,998393,301929 · 93977,189623,192511 · 867655,621451,741767 · 202745,611435,609293 |
| 1404 | 441593,491041,834059 · 1006783,841481,339807 · 714007,740397,995365 · 870411,724635,825091 |
| 1405 | 732951,836627,876197 · 176499,176963,855881 · 352133,163917,298475 · 46513,747377,835909 |
| 1406 | 470029,170945,833395 · 1013871,164629,695947 · 430413,838351,722029 · 342661,478465,296857 |
| 1407 | 42375,211059,853631 · 76505,53389,431323 · 598339,82427,206475 · 444371,561201,429075 |
| 1408 | 881935,964547,601681 · 597961,848365,340709 · 176629,988607,569347 · 737195,334997,175669 |

Round-5 values per draw. Block order is the History block's commit order. R is f32(f32(B−A) × f32(s/1000)) at the exact A swatch with the right pick. The left-pick fault gives (0,0,0).

| Seed | Block order | Baseline S | R at baseline S (words) | Edited S | R at edited S (words) |
|---|---|---|---|---|---|
| 1401 | Y O S E | 0.747 | `be0f6c8b bd3f3b64 3d3f3b64` | 0.843 | `be21db23 bd57ced9 3d57ced9` |
| 1402 | E Y O S | 0.732 | `be0c8b44 bd3b645a 3d3b645a` | 0.822 | `be1dd2f2 bd526e98 3d526e98` |
| 1403 | Y E O S | 0.762 | `be124dd3 bd43126f 3d43126f` | 0.832 | `be1fbe77 bd54fdf4 3d54fdf4` |
| 1404 | S O Y E | 0.757 | `be115811 bd41cac1 3d41cac1` | 0.842 | `be21a9fc bd578d50 3d578d50` |
| 1405 | S Y O E | 0.747 | `be0f6c8b bd3f3b64 3d3f3b64` | 0.838 | `be20e560 bd56872b 3d56872b` |
| 1406 | Y E O S | 0.743 | `be0ea7ef bd3e353f 3d3e353f` | 0.842 | `be21a9fc bd578d50 3d578d50` |
| 1407 | O E Y S | 0.732 | `be0c8b44 bd3b645a 3d3b645a` | 0.837 | `be20b43a bd5645a2 3d5645a2` |
| 1408 | O Y S E | 0.762 | `be124dd3 bd43126f 3d43126f` | 0.812 | `be1be76c bd4fdf3b 3d4fdf3b` |

In decimal, seed 1401's two rows are (−0.1400625, −0.0466875, 0.0466875) and (−0.1580625, −0.0526875, 0.0526875). The log prints every draw in decimal. In every draw the relative cursors after previous, next and the 20 restores are: L−1 L−2 L−3 L−4 · L−3 L−2 L−1 None · L−4 L−3 L−4 L−2 L−4 L−1 L−4 None L−3 L−2 L−3 L−1 L−3 None L−2 L−1 L−2 None L−1 None.

### Replay and gate checks

**Measured in scratch.** The round-4 model is copied intact to `~/.cache/p14e-1213/model` (P14d's tree is copied untouched to `p14d-copy/`). Round 5 adds `src/round5.rs` and one `round5` command in `src/main.rs`. Rust 1.99.1, release, offline, `-j 3`. The round5 run takes under 1 s.

```sh
cd ~/.cache/p14e-1213/model
export TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target"
cargo build --release -j 3 --offline
target/release/lc082 round5
target/release/lc082 round4
target/release/lc082 fixed
target/release/lc082 reference
target/release/lc082 round3-matrix
target/release/lc082 matrix
```

| File | SHA-256 |
|---|---|
| `src/round5.rs` | `14b581f2d53172da25deaf94ac26c36cc8c127651ca9626baf2050652a3967b4` |
| `src/main.rs` | `44b2516b17e25c042b36ea1e2b75762eab3ef77aab49aeb2348e55a40ec6b741` |
| `src/round4.rs` | `7906a7eb426bd61d25051009023e9930a729597ee49f8898af2aa53f747a5bc5` (unchanged) |
| `src/round3.rs` | `fbaef13be5ab6538c9ba038b92a23b13a10ea6791528582fce890788d955c521` (unchanged) |
| `src/round2.rs` | `62b1410dc6ce93e7c120849c92f263522d171002af31e6a726169e221562c1d3` (unchanged) |
| `target/release/lc082` | `95a6cdc9d465975a1a50f663a91bde4624a38331200e7156142d38a04739fb6f` |
| `round5.log` | `51ae6865b1f0521f70710c139949c40b904247504f60345cf7700733fac3eeae` |

Reruns of the earlier commands in the same build, each byte-identical to P14d's log of the same command (`cmp`):

| Command | Time | Log SHA-256 |
|---|---|---|
| `round4` | 23 s | `9ff2389761fc43c1f3d921f3f36575ed291d8245b2af97e76e17a10357005476` |
| `fixed` | under 1 s | `bd660be59b827ea88f1a8b98b18840c0efec9db5867f349e2b143cd73d7c836a` |
| `reference` | 55 s | `8d74df4a2dcf38b3d69d2741c66e6321c5625b0b54e8796298aa65b180c1b8e5` |
| `round3-matrix` | 78 s | `e58ee72fad24aa5ffb6e1deafed67c2f7a872c06c4d3391ef7bd7b7260efcf38` |
| `matrix` | 45 s | `a7b25c088f1388b478e5bc9179d2b6bfdeca616fdc657fded91972a0cd626f13` |

**Gate checks.** In `~/.cache/p14e-1213/validation` with copies of `plan/joins` and `plan/gates` and this row and manifest installed. `xtask joins docs` on the copy differs from the installed report only by one added use each for LC-10, LC-14, LC-15, LC-20, LC-23 and LC-24, as in rounds 3 and 4. `xtask seams` printed **780 verified**. `--gates lightcraft` rejected both missing reviews, then passed with two stand-ins holding only `Verdict LC082: accept 4efbd76a85ff3da9`. The stand-ins were deleted. [Join diff](/home/ash/.cache/p14e-1213/validation/joins.diff) · [Seams](/home/ash/.cache/p14e-1213/validation/seams.log) · [Missing reviews](/home/ash/.cache/p14e-1213/validation/gates.no-reviews) · [Stand-in check](/home/ash/.cache/p14e-1213/validation/gates.with-stands)

**Not verified.** The clear and restore faults are state models: a recipe of six fields per item, a History list per item and a session journal. Pixels are represented by the recipe, plus the exact A-swatch R values above. The full-plane admission of the 14 clear states (C separation for each one-field change) was not computed. That a V selection is not an Undo step, and that Undo of clear restores the old list and cursor, are readings of `catalog/src/lib.rs:1081–1113` and `engine/src/cmd/develop.rs:1641–1647`, not runs of the host. The 200-step cap and drain are read from `catalog/src/lib.rs:90,1094–1113` and `catalog/src/model.rs:500–512`. No live Wasm, adapter, History, cache, renderer, codec, Add or guard execution was verified. Runtime credit still requires the named RN2 predicates and destination custody. [RN2](../RN2-runner-contract.md#L25)

## Round 4 · 13 December 2026 UTC

**Paper proposal.** LC082 round 4 closes RB87's colour-by-strength escape by enumeration and applies RB88's wording findings. It adds the X71 History commands and an X71 axis-pair statement. Every value RB88 reproduced is unchanged. The proposed [row](lightcraft.tsv#L83) is LG1/LC-R1 at `4d99a9b7d122b2d8`. The review slots are RB107 and RB108. Only LC082 changed in the 100-row study. App paths refer to `plugins-lightcraft@97d2fe48064c:crates/`. [RB87](../RB87-lc-review.md) · [RB88](../RB88-lc-review.md) · [X71](../../LEDGER.md#L563) · [X71r](../X71r-review.md)

The trace is unchanged. The film-base workflow uses `interact@1`, `raster.effect`, `plan`, `Raster::kernels` and `g.kernel` over supplied pixels. The insertion is before `Frame::sample` at `pipeline/src/lib.rs:850–872` and `pipeline/src/geometry.rs:323–355`. Guest permission is **none**. A do-nothing guest leaves the negative and film border unchanged. [Workflow](../../../needs/checks/lightcraft-workflows.md#L152) · [Compute operation](../../../compute.md#L865)

### Colour by strength

RB87's guest returns P at opaque unit green and binary32 strength 0.75. The colour was in H's strip and the strength in the fixed net, but no request held both. The fixed value net now also holds H's 17 fixed exact swatches as isolated samples. They sit at source row 2 and columns 16+3m, m=0..16: the eight masked triples, the seven nonblack {0,1}³ triples, A and B. The net already runs 264 requests: 44 strengths × 3 source widths × 2 picks. Each request now compares all four R words at every swatch. That is the full product of the 17 fixed colours with strength, width and pick, 4,488 exact comparisons, with no new request.

**Hard counterexample.** 8 swatches × 44 strengths × 3 widths × 2 picks counts 2,112 colour cells, not 2,112 requests. A colour is a pixel, so one request carries every swatch. The whole gate adds no request, and the net is a fixed case that runs once, not per draw. The affine shortcut is dropped. The reference is affine in strength, but the candidate need not be. A guest that returns P only at unit green and s=0.748 is the reference at every other strength. Two strengths per colour plus the endpoints never issue 0.748, so that guest passes them. It is measured below as `Green0748`.

The 42 numerators are the Walk S values `732+5i+j`, `812+5i+j` and `902+5i+j` with i=0..6 and j=0,1. The other two strengths are binary32 0.75 and 0.875. The swatch samples and the existing 1,923 net samples have distinct original addresses, also distinct from both pick addresses, at every n. The probe checked all 1,942. Swatch R is exact: each difference base−colour is exact in binary32, so a binary64 product rounded once gives the same word. A swatch equal to the request's pick gives positive zero.

**Measured.** All rows are scalar value or state models from one probe run. [Round 4 log](/home/ash/.cache/p14d-1213/model/round4.log)

| Fault model | Pair | Round-3 checks | Round-4 checks | Ablation |
|---|---|---|---|---|
| `Green0750` (RB87) | colour × strength | Passes the A, B and ties values, the old net and 576 drawn planes over eight draws | Fails the extended net at all 6 cells (3 widths × 2 picks). First failure n=512, pick A: wanted (0.75, −0.046875, 0.65625), got (0, 1, 0) | Net without swatches: passes |
| `Green0748` | colour × strength | Same | Fails at 6 cells; wanted (0.748, −0.04675, 0.6545) | Net without swatches: passes |
| `BandZero0748`: zero any input in (0.001,0.03) at s=0.748 | band × strength | Passes drawn planes in 8 of 8 draws and the fixed cases | Fails the net at n=512, P red −7/256: wanted 0.7684532, got 0.748 | Net with strengths 0.75 and 0.875 only: passes |
| `Grid0748`: forward 0.75 for recipe 0.748 on G sinks | strength × sink | Passes every sink at the draw strengths, 0.75 and 0.875 in eight draws | Fails the strength sweep at G128 | No sweep: passes |
| `PreviousNextCropStale`: deliver the predecessor on history.previous or history.next across a Y step | edit class × History command | Passes the round-3 History actions in 8 of 8 draws | Fails the History block in 8 of 8 | Block without previous and next: passes 8 of 8 |
| `SecondUndoStale`: stale result on an Undo that follows an Undo | edit class × History command | 8 of 8 pass | Fails 8 of 8 | Block with one Undo: passes 8 of 8 |
| `SecondRedoStale`: stale result on a Redo that follows a Redo | edit class × History command | 8 of 8 pass | Fails 8 of 8 | Block with one Redo: passes 8 of 8 |

The 576 drawn planes are 8 draws × 3 widths × 2 files × 2 bases (plain and Z rewrite) × 2 picks × 3 strengths, each compared in full. No draw uses numerator 748 or 750; the probe asserts this.

**Earlier faults.** The same build reruns the round-3 commands. The reference log, the fixed-control log and the 34-fault matrix are byte-identical to round 3: 272 of 272 rejections and all 72 band removals rejected. The 17 round-1 pixel faults still fail on every draw, 136 of 136. All 17 draw-1401 fixtures regenerate to the round-3 SHA-256 values. RB71's black and saved-crop faults and the RB87 challenge table stay closed by the unchanged clauses. [Reference rerun](/home/ash/.cache/p14d-1213/model/rerun-reference.log) · [Fault matrix rerun](/home/ash/.cache/p14d-1213/model/rerun-round3-matrix.log) · [Fixture check](/home/ash/.cache/p14d-1213/model/fixture-check/fixture.log)

### RB88 findings

| Finding | Row change |
|---|---|
| F1, product bound | The band sentence now says every P value on H's plates is an integer multiple of 2^-23. A lower-band magnitude is then at least 8389×2^-23, and times binary32 0.732 it exceeds 0.000732. RB88 measured 7.320342e-4. |
| F2, binary64 route | The f32-per-operation sentence stays. The row now says a binary64 evaluation rounded once gives `0x3f400001` at the first ties block and fails. |
| F3, binary32 crop top | The row now says casting top to binary32 before the affine gives `0x41840000` at k=3 minus and fails. |
| F4, 2^-20 | No change. The row's k×2^-20 is right; TA1 N3's 2^-18 used the wrong scale. |
| Gap 1, H's crop and stripes | A now spells out the stripes, the four side marks and the centred crop: full width, normalized top 1/4 and bottom 3/4, Walk's Y baseline. |
| Gap 2, the 42 numerators | The net cites Walk's S values and gives the three formulas. |
| Gap 3, "all three strengths" | Both uses now read "the draw's three strengths", defined as its baseline, edited and third S values. |
| Gaps 4 and 5, salt-dependent values | Every draw's salts, Z words and odd numerators are in the replay table below. The binary16 middle-row witness still depends on the draw. |

The tie words, crop ticks, affine bits, centre R values, H strip positions, small-input blocks and net and pick addresses are unchanged.

### X71 History commands

The pin exposes six History commands, each as one command. None moves several Undo or Redo entries at once.

| Command | Pinned source | Issued on |
|---|---|---|
| `edit.undo`, `edit.redo` | `engine/src/cmd/edit.rs:7–11` | History block, four each; B after its restores; saved crop tier; the walk's single Undo |
| `history.previous`, `history.next` | `engine/src/cmd/develop.rs:1662–1684` | History block, four each; B; saved crop tier |
| `history.restore {index}` | `engine/src/cmd/develop.rs:1648–1660,1700–1712` | History block jumps to h0 and h0+4; B; saved crop tier |
| `history.clear` | `engine/src/cmd/develop.rs:1641–1647` | History block, once at the end |

**History block.** On every sink and cache path the master commits the draw's edited S, E, Y and O values one per commit, in permutation order. It then runs four Undo, four Redo, four previous, four next, two restores and clear: 23 actions, each followed by a first-delivery comparison. Each Undo and previous removes one class's commit, and each Redo and next restores one. So every class meets every single-step command. Each step crosses one admitted single-class edge. The two restore jumps are added to admission. For draw 1401 the classes run Y, O, S, E. The modelled cursors are None for the four commits, the Undos and the Redos. They are Some(3), Some(2), Some(1), Some(0) for previous, then Some(1), Some(2), Some(3), None for next. The restores give Some(0) then None, and clear gives None.

**B and saved crop tier.** After B's restore of index 1, previous, next, Undo and Redo give A, B, A, B with cursors Some(0), None, Some(0), None. After the saved crop tier's index 2 they give Preview 2560 tight, Thumb 512 wide, Preview 2560 tight and Thumb 512 wide, with cursors Some(1), None, Some(1), None.

**Unavailable and withdrawn.** The pin has no one-command multi-step Undo or Redo, as X71r found. Multi-step history is uncredited and no closure is claimed for it. The four consecutive Undo and Redo commands count as single-step evidence only. F is an external file rewrite with Reload, and V is a selection. Neither is a History step at the pin. History commands after F or V are uncredited, and F and V claim no History closure. Whether a V selection enters the session journal was not checked.

**Cost.** The block adds 23 first deliveries per sink and cache path per draw, 17×23 = 391 per draw. B adds 4 per sink run and the saved crop tier 4 per pick and path. This is above the ledger's estimate of 204 because previous, next, restore and clear are included.

### X71 axis pairs

**Invariant.** Each entry dispatch runs in a fresh instance of the frozen module or after a verified reset (engine §6.4, compute §7 step 4). The runner records the instance origin and the complete operand list. The guest then sees only P, the strength word, the pick point and n. The runner compares every operand and the whole R, and rejects any other operand or an unverified warm instance. A guest fault at some crop, edit state, History command or sink therefore equals the same fault at the same operands, which the net enumerates. This is the checkable invariant for the factorised pairs. [Engine §6.4](../../../engine.md#L759) · [Compute §7](../../../compute.md#L859)

Axes: colour (C), strength (S), source width (N), film pick (K), magnitude band (M), crop (Y), edit class (E), History command (Hc) and sink with cache path (D).

| | S | N | K | M | Y | E | Hc | D |
|---|---|---|---|---|---|---|---|---|
| **C** | net | net | net | one axis | inv + plates | inv + plates | inv + plates | inv + plates |
| **S** | | net | net | net | inv + req | inv + walk, req | inv + req | inv + sweep |
| **N** | | | net | net | func | func | func | func |
| **K** | | | | net | inv + walk | inv + walk | inv + B, block | inv + all sinks |
| **M** | | | | | inv + plates | inv + plates | inv + plates | inv + plates |
| **Y** | | | | | | [crop product](#x71-crop-by-edit-class) | block | every sink |
| **E** | | | | | | | block | every sink |
| **Hc** | | | | | | | | block |

The codes net, walk, block and every sink mark interacting pairs and how they are enumerated. The codes inv and func mark factorised pairs.

| Code | Meaning and argument |
|---|---|
| net | Interacting in the guest. The fixed value net runs the full product of the 17 fixed colours with 44 strengths, 3 widths and 2 picks. Band × the others uses the in-band net levels: 7 per sign in (0.001,0.03) and 15 per sign in (0.0625,0.125), per channel. The four-way product also covers three- and four-axis faults among C, S, N and K. |
| one axis | Colour and band are both the P value at a pixel. No swatch component lies in either band, so there is no pair. |
| inv | Factorised for the guest by the invariant above. |
| plates | Forwarding outside the guest: H's plates carry all 18 swatches and both bands into every walk state, History action and sink. P is compared exactly at every dispatch. |
| req | Forwarding of the strength word is checked only at the requested strengths: the draw's three, 0.75 and 0.875. Other strength values with that crop, edit state or History command are uncredited. |
| sweep | The strength sweep: each of 44 strengths, both picks, every sink and cache path, 1,496 first deliveries. |
| func | Width is a function of sink and crop (L512 tight takes Preview 2560). Every point of that function is visited. |
| walk | 192 single-edit edges, 128 third-value comparisons and the six tier-pick arrays. The arrays `00000 11001 10101 10010 01111 01110` form a strength-2 covering array over S,E,F,O,V; the probe checked all 10 column pairs. |
| block, B | The History block on every sink and cache path, and B's and the saved crop tier's History commands. F and V are withdrawn as above. |
| every sink | The walk and Y moves run on every sink and cache path. The tight L512 crop is credited on L512 only. |

**Uncredited.** Strength forwarding at unrequested values with a crop, edit state or History command. Multi-step history. History after F or V. Z-specific triggers outside the draw's three strengths. Faults needing three or more axes outside the C, S, N, K product. Any fault that depends on other pixels of the frame, such as a guest that recognises the fixed net plate.

**Strength sweep.** On every sink and cache path, a fresh session on A's scan sets each film pick in turn and commits the 44 strengths in ascending order. Each first delivery is compared, with the dispatched strength word and the whole R. This uses A's fixed scan, so it needs no draw.

### Draw replay

A reviewer can replay every draw from this section and the row.

**Generator.** The state is one u64, set to the seed. One draw adds `0x9e3779b97f4a7c15` with wrapping and returns `mix(state)`. `mix` is the row's splitmix64 finalizer: `z ^= z>>30; z *= 0xbf58476d1ce4e5b9; z ^= z>>27; z *= 0x94d049bb133111eb; z ^= z>>31`, wrapping. `index(n)` is one draw modulo n. The seeds are 1401 to 1408, one generator per seed.

**Order within a draw.** (1) salt0 = draw, salt1 = draw. (2) For i=0,1,2: s[i] = [732,812,902][i] + 5×index(7) + index(2), with index(7) taken first. (3) dy = [−3,−2,−1,1,2,3][index(6)]. (4) Start the order at [0,1,2,3,4,5] = S,E,F,Y,O,V. For j=5 down to 1 take k=index(j+1) and swap positions k and j. If the last entry is not 0 or 1, start again from [0..5] with the same generator. Derived values: Z[c] = 0.75 + ((salt >> 12c) & 4095)/2^17. For the odd blocks, x0=480 (sign −) and 504 (sign +), and per channel j = mix(salt XOR (3x0+c)) >> 45. The numerator is (j>>16)×131072 + 32768 + 2(j & 32767) + 1 over 2^23.

**Admission order.** Per draw the probe runs: small inputs, source ties, rounding, crop reference, saved History, disk origin, PNG colour override and reimport. Then exact colours, band admission and saved crop. Then per sink G128, G256, G384, G512, L512, L2048, L2560, L3072 and PNG: signed sample, tier pick, the binary-state, fixed and walk comparisons, the fine swap at n=3072, the border check and the finite check. Any failure would reject the draw and redraw the whole set. All eight seeds were admitted at the first attempt, with no rejected attempts.

| Seed | salt0 | salt1 | s | dy | Order | Z0 words | Z1 words |
|---|---|---|---|---|---|---|---|
| 1401 | `604d77009c9b2fcc` | `45a8d26c21154ea6` | 747, 843, 917 | 1 | Y V O F S E | `3f47e600 3f44d900 3f404e00` | `3f475300 3f40aa00 3f461080` |
| 1402 | `d516109fbc34ae7f` | `fae4b84c10ea35c8` | 732, 822, 907 | 3 | E V Y O F S | `3f473f80 3f41a500 3f47de00` | `3f42e400 3f475180 3f460800` |
| 1403 | `fd5e9a83078b9037` | `f910efc03c8b67c4` | 762, 832, 908 | 3 | Y E V O F S | `3f401b80 3f445c80 3f418380` | `3f43e200 3f445b00 3f401e00` |
| 1404 | `493f4e87b3a8ab2f` | `95376ce629ff6218` | 757, 842, 932 | −2 | S V F O Y E | `3f459780 3f454500 3f43d980` | `3f410c00 3f47fb00 3f431480` |
| 1405 | `6802d24ee833c803` | `315bf34362d85ca3` | 747, 838, 908 | −3 | S V Y O F E | `3f440180 3f419e00 3f477400` | `3f465180 3f46c280 3f41b100` |
| 1406 | `2fe1ecace818924a` | `dda6f3bb6482f88d` | 743, 842, 903 | 3 | Y E F V O S | `3f412500 3f40c480 3f467400` | `3f444680 3f441780 3f45b200` |
| 1407 | `d270744ddd556814` | `eef53aa177d5994e` | 732, 837, 908 | 3 | O V E F Y S | `3f440a00 3f42ab00 3f46ee80` | `3f44a700 3f46ac80 3f40bb80` |
| 1408 | `1c92c79db3374848` | `b8f9c6d5ed0cf33e` | 762, 812, 912 | −2 | F O V Y S E | `3f442400 3f41ba00 3f46d980` | `3f419f00 3f406780 3f42f680` |

Odd numerators, as F0 at x0=480, F0 at 504, F1 at 480, F1 at 504, each RGB:

| Seed | Numerators |
|---|---|
| 1401 | 596203,855171,606841 · 455545,83609,863779 · 63895,172733,848135 · 469031,971417,963891 |
| 1402 | 81253,229191,331969 · 178239,708749,880667 · 844171,218645,690053 · 1003059,358405,1010775 |
| 1403 | 197113,998393,301929 · 93977,189623,192511 · 867655,621451,741767 · 202745,611435,609293 |
| 1404 | 441593,491041,834059 · 1006783,841481,339807 · 714007,740397,995365 · 870411,724635,825091 |
| 1405 | 732951,836627,876197 · 176499,176963,855881 · 352133,163917,298475 · 46513,747377,835909 |
| 1406 | 470029,170945,833395 · 1013871,164629,695947 · 430413,838351,722029 · 342661,478465,296857 |
| 1407 | 42375,211059,853631 · 76505,53389,431323 · 598339,82427,206475 · 444371,561201,429075 |
| 1408 | 881935,964547,601681 · 597961,848365,340709 · 176629,988607,569347 · 737195,334997,175669 |

### Replay and gate checks

**Measured in scratch.** The round-3 probe is copied intact under `p14c/`. The round-4 model adds `src/round4.rs` and one `round4` command. Rust 1.99.1, release, offline, `-j 3`. The round4 run took 13 s and the reruns 130 s. [Probe hashes](/home/ash/.cache/p14d-1213/model/probe.sha256)

```sh
cd ~/.cache/p14d-1213/model
export TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target"
cargo build --release -j 3 --offline
target/release/lc082 round4
target/release/lc082 fixed
target/release/lc082 reference
target/release/lc082 round3-matrix
target/release/lc082 matrix
```

| File | SHA-256 |
|---|---|
| `src/round4.rs` | `7906a7eb426bd61d25051009023e9930a729597ee49f8898af2aa53f747a5bc5` |
| `src/main.rs` | `8fb1fe7a67d8f0cfb1aa2b5ab9d9ca35f8e08413511eaf7845b120a5561eb139` |
| `src/round3.rs` | `fbaef13be5ab6538c9ba038b92a23b13a10ea6791528582fce890788d955c521` |
| `src/round2.rs` | `62b1410dc6ce93e7c120849c92f263522d171002af31e6a726169e221562c1d3` |
| `target/release/lc082` | `ac5c0735eded46bec605d11a168caac6c9f5fbaac8fe68cbedd3b4d695f49b33` |
| `round4.log` | `9ff2389761fc43c1f3d921f3f36575ed291d8245b2af97e76e17a10357005476` |

The staged join report differs from the installed one only by one added use each for LC-10, LC-14, LC-15, LC-20, LC-23 and LC-24, as in round 3. Seams verified **780**. The gate command rejected both missing review files, then accepted with two temporary stand-ins holding only the verdict line. The stand-ins were removed. [Join diff](/home/ash/.cache/p14d-1213/validation/joins.diff) · [Seams](/home/ash/.cache/p14d-1213/validation/seams.log) · [Missing reviews](/home/ash/.cache/p14d-1213/validation/gates.no-reviews) · [Stand-in check](/home/ash/.cache/p14d-1213/validation/gates.with-stands)

**Not verified.** The fault guests are value models, and the sweep and History block are state models. The cursor values come from reading `go_to_history_step` and the Undo and Redo commands at the pin, not from running the host. That an Undo also removes the History step its edit added is a reading of the journal. The instance invariant is a runner requirement; the clean kit baseline has no plugin host to check it against. No live Wasm, adapter, History, cache, renderer, codec, Add, paint or guard execution was verified. Runtime credit still requires the named RN2 predicates and destination custody. [RN2](../RN2-runner-contract.md#L25)

## Round 3 · 13 December 2026 UTC

**Paper proposal.** LC082 closes the two RB71 escapes in the model and incorporates RB72's independent replay and TA1's precision finding. The proposed [row](lightcraft.tsv#L83) is LG1/LC-R1 at `3ad5f0726d3b4d43`. The two review slots are RB87 and RB88. App paths below refer to `plugins-lightcraft@97d2fe48064c:crates/`. [RB71](../RB71-lc-review.md) · [RB72](../RB72-lc-review.md) · [TA1](../TA1-tie-audit.md)

### Exact colours and small inputs

The supplied-input film-base workflow still uses `interact@1`, `raster.effect`, `plan`, `Raster::kernels` and `g.kernel`. The guest permission family is **none**. The proposed pre-geometry insertion is before `Frame::sample` in `pipeline/src/lib.rs:850–872` and `pipeline/src/geometry.rs:323–355`. A do-nothing guest leaves the negative and film border unchanged. [Workflow](../../../needs/checks/lightcraft-workflows.md#L152) · [LightCraft seam](../../../apps/lightcraft.md#L68) · [Compute operation](../../../compute.md#L865)

Both held scans now contain the exact swatches below at y=[180,204) px. All 18 are required in Thumb, Preview and Full. Compare exact P and exact R at their designated centres, before geometry and the native white-balance floor. Each component outside a swatch remains subject to the existing whole-plane comparison.

| Source x, px | Exact triples | Fault decided |
|---|---|---|
| [768,960) | Eight triples using (0.25, −0.25, 0.5) in the channels selected by the three-bit mask and positive zero elsewhere | Black bypass and all masked zero-channel combinations |
| [960,1128) | Seven nonblack triples of {0,1}³, covering white, the three unit primaries and the three secondary colours | Pass-through or RGB zero substitution at one exact triple |
| [1128,1200) | A, B and that file's Z | Return P at a base swatch, or return zero at a swatch that differs from the current pick |

**Measured.** Every recorded draw produced 972 exact swatch comparisons. Across eight draws all 7,776 pass-through comparisons separate by at least 0.553702354 in one channel. The model rejects 7,344 zero substitutions for nonmatching bases with a minimum difference of 0.091499999. It accepts the 432 matching-base cases. Binary32 subtraction of a finite value from itself yields positive zero here, and multiplying by the positive strength preserves it. Returning opaque zero only for equality with the actual current pick implements the same function. This is a correct shortcut. Other exact-colour triggers, including other primary intensities, can escape. Their exact-trigger coverage is uncredited. The fixed value net samples 641 points per channel at 1/256 intervals with pitch 3 source pixels. The scalar model checked all 44 strengths, the three source widths and two picks at 507,672 named channel samples. [Reference log](/home/ash/.cache/p14c-1213/model/reference.log) · [Fixed controls](/home/ash/.cache/p14c-1213/model/fixed.log)

Admission now requires a sample per sign, channel, file and source width in each open magnitude band (0.001,0.03) and (0.0625,0.125). The verifier records the counts and coordinates before dispatch. Across eight draws the minima were 328 and 327 for the negative and positive lower band and 742 and 721 for the upper band. The smallest reference delta on the inspected signed samples under zeroing was 0.00073724985. The probe independently removed each required band from one channel at a time on each file and source width of draw 1401. All 72 removals failed admission. RB72's F0 green witness still reproduces at original (519,195) px. This is an input constraint. The catalogue of faulty implementations runs as separate negative controls. [Band removals](/home/ash/.cache/p14c-1213/model/matrix.log) · [RB72 signed input replay](../RB72-lc-review.md#signed-input-replay)

### Saved crop and source selection

Keep B's two saved settings. The new L512 run commits three saved settings in a separate virtual copy. They are full width, half width and full width again. It compacts and reopens the exact catalogue with empty rendered caches, then applies saved index 1 before index 2. The 512 × 512 px request yields 512 × 32 px in both states. The source demand changes from 1024 px at index 1 to 512 px at index 2. The actual source must be Preview 2560 then Thumb 512. The saved cursor changes from Some(1) to None, with effective index 2 and all three recipes still present. The original photo and its placement are checked independently. Memory and disk each require the first matching P, R, signed sample, C and full delivery before their own repeat. The run must observe the real decoded source and downstream consumed plane, and the disk path waits for the observed write before evicting memory for a disk repeat. [Saved setting read](../RB71-lc-review.md#2-saved-crop-and-source-tier)

**Source.** `engine/src/cmd/organize.rs:127–136` seeds the virtual copy's first saved step. `engine/src/lib.rs:1559–1591` commits Develop plus one History entry. `engine/src/library.rs:918–922,1633–1644` clears session Undo/Redo on open and provides synchronous compaction. `engine/src/cmd/develop.rs:1648–1660,1700–1712` loads the indexed snapshot. `engine/src/media/session.rs:47–69,390–396` and `engine/src/media/source.rs:65–99` select the source from the live restored crop. The model rejected the box-only History chooser in all 32 tight combinations across the eight draws, two picks and two modeled path labels. The minimum across those checks of the maximum wrong-tier pixel delta in C was 1.041988134. The wide restored step passes with Thumb. These are state and plane models. [Reference log](/home/ash/.cache/p14c-1213/model/reference.log)

### Pinned rounding and the two conversion plates

| Fixed input | Precision and measured result |
|---|---|
| R subtraction and multiply | A and the dyadic q give P by exact binary64 subtraction and exact binary32 storage. Separate binary32 nearest-even subtraction and multiply by exactly 0.75 give `3f400000 3f400000 3f400002 3f400004` for each channel. The probe computed the actual twelve P and R words. |
| Loader centre | The test loader divides unsigned integer `(2i+1)×3072` by `2n`. Thumb uses 3072/1024 and Preview uses 15360/5120, both exact boundaries selecting index 3. Full uses 21504/6144 at the original centre. The source probe also retains both adjacent lower samples in the row contract. |
| Crop tick rule | The fixture forms ±(1/16+2^-41) and scales in binary64. The result is ±68719476736.5 ticks, then ±68719476737 ticks after ties away from zero. Native `CropGeometry.rect` stores all coordinates in binary64 and `bounded` preserves an in-bounds rectangle. See `geom/src/lib.rs:121–126` and `geom/src/crop.rs:53–65`. |
| L512 affine cast | The pinned affine maps the first row centre to exact binary64 16.5±k×2^-20 before the binary32 cast. k=1 gives `41840000` for both signs. k=3 gives `4183fffe` and `41840002`. The row requires the actual binary32 argument at `pipeline/src/geometry.rs:403–411` as well as the sampled plane. |
| Binary16 comparator | The two exact binary32 input magnitudes are 1+2^-11 and 1+3×2^-11. A single nearest-even pack gives `3c00 3c02` and `bc00 bc02` for the two signs. This is a fault comparator control for LC082's binary32 path. |
| U8 test words | Bayer threshold **value** 32 is cell (1,0) mod 8, and value 0 is cell (0,0). Both fixed pairs give exact binary32 pre-store sums 127.5 and 128 and bytes 127 and 128. The guard activates first at T word `3f7fe64c`, whose rounded product is the binary32 literal `437ee666`. See `pipeline/src/finish.rs:544–554,1031–1059`. |

**Measured scalar models.** A separate runner-owned operand plate now specifies neighbours around each U8 byte transition, half-code and guard at all 64 actual Bayer positions, plus endpoints and random values. Another plate specifies the 4,097 exact knots of the pinned SDR LUT, their neighbours and random values. Both compare against the plate's independent input words. The scratch model compared 164,224 U8 positions plus the four fixed words, and 16,390 sRGB scalar lookups against the extracted pinned functions. Seven changed U8 variants, including both half-down faults and removal of the guard, changed bytes. Three changed LUT variants, including a fused interpolation, changed the returned word. Fusing the U8 multiply and add while keeping the original guard agreed at each byte boundary and its predecessor. Both mappings are monotone with the same clamp and guard, so that variant is equivalent for delivered U8 bytes in this profile. Native store bypass and capture still need the runner. [Fixed words](/home/ash/.cache/p14c-1213/model/fixed.log) · [Conversion log](/home/ash/.cache/p14c-1213/model/store.log) · [Extracted pin](/home/ash/.cache/p14c-1213/model/src/round3/conversion/pinned.rs)

### Replay and gate checks

**Measured in scratch.** The old probe is copied intact under `inherited/`. The updated model admitted all eight original draw tuples on nine grids. It ran 23,040 binary and third-value comparisons, 16,992 isolated comparisons and 1,080 walk comparisons, with reported lower bound 0.005726367. All 34 inherited fault models fail on each of the eight draws, 272 of 272. Some are fixed file or state controls repeated per seed. The donor replay tuples are in the earlier rounds below. [Reference](/home/ash/.cache/p14c-1213/model/reference.log) · [Fault matrix](/home/ash/.cache/p14c-1213/model/matrix.log) · [Source hashes](/home/ash/.cache/p14c-1213/model/probe.sha256)

```sh
cd ~/.cache/p14c-1213/model
export TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target"
cargo build --release -j 3 --offline
target/release/lc082 fixed
target/release/lc082 store
target/release/lc082 fixture
target/release/lc082 reference
target/release/lc082 round3-matrix
```

Draw 1401 hashes replace the earlier fixture hashes. The scratch manifest lists all 17 generated artifacts. [SHA-256 manifest](/home/ash/.cache/p14c-1213/model/fixture.sha256)

| Artifact | SHA-256 |
|---|---|
| `F0.tif` | `8f2331c7188cf2023a5a86dcda54495839ac750e64443e6328f4737e9f771200` |
| `F1.tif` | `2bbeda4ede38f3de27ff62d9436666197c127fe265620275912b1e2fcbe02bb1` |
| `fine.tif` | `8510aff472df57413cfe621b81ab4604e39cc27117f31e0dcaa7018d1f12bdb3` |
| `pick0.tif` | `a833cbe21977181104a3d3124958a98ac4fd982c14bdc021b36f11d7246465d3` |
| `pick1.tif` | `dcca0ca9f5a0b0932798b22aebcfde0d9ea1217977255805493d40dded690b7e` |
| `P0-3072.rgba` | `e5ff4e9822f356a2c472b457b5bab97adcbc639210661971575373863e378eab` |
| `R0-3072.rgba` | `6e2be6cc1733d550e010783099c455d6a951e149804621d748b9dceb0533d13e` |

The staged join report differs from the installed one only by one added use for each of LC-10, LC-14, LC-15, LC-20, LC-23 and LC-24. Only LC082's line changed in the 100-row study. Seams verified **780**. The gate command rejected both missing review files, then accepted with two temporary stand-ins that were removed. These are validator controls. [Join diff](/home/ash/.cache/p14c-1213/validation/joins.diff) · [Seams](/home/ash/.cache/p14c-1213/validation/seams.log) · [Missing reviews](/home/ash/.cache/p14c-1213/validation/gates.no-reviews) · [Stand-in check](/home/ash/.cache/p14c-1213/validation/gates.with-stands)

**Proof owed.** The proposal retains the previous signed range, per-tier picks, edits, guarded first delivery, lossy JPEG control, exact PNG fields and Add checks. X70 geometry credit is limited to the stated translations, orientations and crop rectangles. Mirrors, transposition and tile axes outside that profile remain uncredited. No live Wasm, adapter, History, cache, renderer, codec, Add, paint or guard execution was verified. Runtime credit requires the named RN2 predicates, sealed stage and cache operands, a runner-owned destination and observation interval, and rejecting any alternate delivery path. [X70](../README.md#L68) · [RN2](../RN2-runner-contract.md#L25) · [RN2r](../RN2r-review.md#L54)

## Round 2 · 13 December 2026 UTC

**Paper proposal.** The [LC082 row](lightcraft.tsv#L83) binds `7d2306302b60d371` under [LG1/LC-R1](gates-lightcraft.tsv#L2). Round 2 addresses RB50's rejection and RB51's unit finding and pick check. RB51 accepted the round-1 hash. This round has its own two review slots, RB71 and RB72. The dependency-free probe admitted eight draws at nine output grids and rejected 34 deliberate faults. The kit adapter and the live recorder still owe every execution claim. [RB50](../RB50-lc-review.md) · [RB51](../RB51-lc-review.md)

**Scope and trace.** The workflow remains film-base picking, inversion, virtual copies and export of a positive. The proposal uses `raster.effect` and `interact@1`, then `plan`, `Raster::kernels`, `g.kernel`, `Reach::Whole` and `KernelMode::Frame` over the host-supplied source. The guest permission family is **none**. The host owns the catalogue, source and destination. The pinned insertion seam is before `Frame::sample` at `plugins-lightcraft@97d2fe48064c:crates/pipeline/src/lib.rs:810–876` and `crates/pipeline/src/geometry.rs:323–355`. A no-op entry leaves the negative and the film border unchanged. The only credited profile is the proposed opaque, supplied-input CPU/Wasm slice. [Workflow](../../../needs/checks/lightcraft-workflows.md#L152) · [Input stage](../../../apps/lightcraft.md#L68) · [SDK](../../../sdk.md#L952) · [Compute](../../../compute.md#L865)

### Review findings and deciding clauses

Pinned app paths below are relative to `plugins-lightcraft@97d2fe48064c:crates/`. The source paths anchor the proposed measurements.

| Finding | Deciding clause or observable |
|---|---|
| RB50 · RGB zeroed below magnitude 0.125 | H Plate and Oracle add −0.0625 and +0.0625 at x=[432,456) and [456,480), y=[180,204) in both files. Exact P and actual R are checked in each channel at all three source widths, both picks and all three strengths. The new dense body spans both signs and includes values above 1. Signed R remains visible before geometry. |
| RB50 · Stored History can survive while restoring a step drops the placement | Case B closes the process and uses a fresh profile to open the compacted catalogue. It selects the copy, calls `history.restore` at indices 0 and 1, checks Some(0) and None respectively, and compares the first real delivery, whole recipe, placement, ordered saved steps, photo stack and unchanged master at each point. `obs.native_state@1` and `obs.first_delivery@1` decide. `engine/src/cmd/develop.rs:1648–1660,1700–1712` restores settings and sets the cursor. `engine/src/library.rs:918–922` clears session Undo and Redo on open. |
| RB50 · Reused cropped output ignores Y | H Driver primes the same sink, makes each legal crop move in the specified physical units and checks the first result and each output row. A pre-geometry R may be unchanged. `obs.handoff@1` and `obs.delivered_plane@1` bind the fresh geometry work and current delivery to that R. |
| RB50 · Tier selector ignores crop | H Crop tier observes L512 go Thumb 512 → Preview 2560 → Thumb 512 in one session for each pick and cache path. The request remains 512 × 32 px while shown long edge goes 3072 → 1536 → 3072 px, so needed source edge goes 512 → 1024 → 512 px. Noise and endpoint boxes separate C at equal output size. `engine/src/media/session.rs:47–69` and `engine/src/media/source.rs:65–99` select the tier. `engine/src/media/cache.rs:345–369` reuses exact-tier sources first, then permits Thumb derivation if only a bigger decoded source is present. That latter cross-size state is outside the test. |
| RB50 · Native As Shot floor and an early clip | H Oracle independently compares complete R and signed sampled RGB before the floor. At every sink width it requires a stored sampled value below −0.00002 and above 1.00002 in each channel for both picks. The large endpoint boxes survive G128 filtering. C applies the pinned floor and EV gain. The native As Shot result is expected to pass. `pipeline/src/lib.rs:739–746`, `pipeline/src/local.rs:27–45` and `pipeline/src/finish.rs:827–829`. |
| RB50 · Correct disk hit and stale disk replay | Native transfer observes a disk write and real read. The closed bytes equal quality-90 4:2:0 `preview::disk::encode_jpeg(D)`, and actual delivered RGBA8 equals `preview::disk::decode_jpeg` of that file. Fresh and direct memory results compare to D. Handoff binds the current file, P, R, signed sample, C, T and D to their actual producer even if two JPEGs decode to equal bytes. Reload checks both shared-file records on the first result. `preview/src/disk.rs:42,541–557,608–621`, `engine/src/media/render.rs:308–375,539–550` and `engine/src/cmd/reload.rs:89–108`. |
| RB50 · Unchanged RGB with new PNG colour or adopted data | H File checks the closed format and exact CPU control bytes, including the complete ICC, pHYs, EXIF and XMP. It forbids competing cICP, sRGB, gAMA and cHRM. A fresh Add reads the observed file and compares adopted metadata, decode and query results. `obs.file_fields@1` decides closed-file claims and `obs.native_state@1` decides actual adoption. `engine/src/export/encoding.rs:132–155,327–380`, `codecs/src/png_codec.rs:39–59,88–115`, `engine/src/import/job.rs:446–467,514–557` and `engine/src/import/commit.rs:233–245`. |
| RB51 F1 · Y in the row disagreed with the probe | H Walk uses `top=1/4+8d/w` before the stated rounding. Half the normalized height covers `w/16` rows. H Driver therefore divides output-row offsets by `w/8`. Original and current source row offsets divide by 384 and `n/8`. These are the units the round-1 model already used. |
| RB51 F2 · Uniform stripes let a full-resolution pick pass | H Tier pick rewrites the Thumb pixel (a+3,9) and the Preview/Full pixel (a,6) separately, out and back, in addition to the original two-pixel pick edit. On one rewrite the Thumb pick changes while Preview and Full C remain equal. On the other rewrite Preview and Full change while Thumb C stays equal. Compare whole P and R even for invariant C. A full-original shortcut in Thumb fails the numeric check. `obs.handoff@1` and `obs.route_trace@1` also decide whether the actual guest had only P and its point parameter. |
| RB51 F3 · Mitchell prefilter summation order | Oracle keeps the 0.00001 absolute sampled and C comparator and separately binds U8 to the pinned control. The probe filters then reverses for 180° using symmetry. The native path turns then filters. RB51 measured a one-ULP difference for the earlier plate. No bit claim is made for the independent geometry model. |
| RB50 · Source and labels do not establish the live path | Capture names all eight RN1 observables by version. A recorder must read operands from the normal path with independently checked frozen seam bytes. A host label and the guest echo are diagnostic. Compare the actual grid/loupe paint resource, including predecessor paints, with the recorded presented bytes. The native paint anchors include `ui-egui/src/panels/grid.rs:867–890` and `ui-egui/src/panels/detail.rs:1165–1170`. Withhold live credit until the hashes bind the approved recorder and the relevant observable exists. |

The tier controls intentionally include equal results. They require a fresh request and current binding through both directions even when the value stays the same. For two orientations, the main walk still observes every affected row and column. The original fine swap remains on L3072 and PNG. RB51 confirmed that its two full pixels change and both reduced arrays stay identical. [RB51 §4](../RB51-lc-review.md#4-fixed-witnesses-and-the-hard-counterexample)

### The hard counterexample

**Paper and measured.** A guest can return the exact value at every fixed sample, including the new ±0.0625 and midpoint controls, and round all other inputs of magnitude below 0.125 to 1/64. The held blocks at x=[480,504) and [504,528) distinguish it on both signs in both files at all three source widths. The signed odd numerators put every drawn sample at least 1/256 from any 1/64 multiple. Every admitted strength is at least 0.732, so the ideal minimum R difference is 0.002859375 before f32 storage and the allowed error is 0.00001. Admission checks the actual stored difference against 0.00002. The scratch counterexample explicitly preserves the fixed midpoint fixtures. On draw 1401, n=512, left pick, sample for original x=492, red P is about −0.071072936. The wrong R is about 0.805359364 and the reference is about 0.800091445. The ±0.0625 blocks separately expose the dead-zone guest. A finite generator cannot rule out a fault whose trigger it never draws. [Probe](/home/ash/.cache/p14b-1213/src/round2.rs)

### Rounding and storage controls

The fixed tie case uses the same grid and all three source widths. Two P values force the subtraction ties on either side of 1. Two more force the multiply ties on either side of an even retained value. Exact f32 R bits are `3f400000`, `3f400000`, `3f400002`, `3f400004` for each channel. The fixture also makes the two source-centre ties choose the larger index, with different adjacent saved RGB at (2,2), (2,3) and (3,2). Full addresses (3,3) directly.

The crop fixture uses both signs of the half-tick offset and L512's first mapped centre at f32 halfway values. Comparator controls include binary16 midpoints for both signs and parities. The U8 test supplies fixed f32 codes at two Bayer indices and reaches 127.5 and 128 before the truncating store, giving bytes 127 then 128. `pipeline/src/finish.rs:525–555,1010–1059` pins that store plus alpha. `obs.delivered_plane@1` binds the actual sRGB-encoded f32 T to D from that same render. On a disk hit it carries original T and D through the named JPEG encoder and decoder instead of equating lossy bytes with D. On PNG it checks the opaque RGB handoff to `encode_with_metadata` and the actual closed bytes. Native codec function internals use the frozen builds. The probe checked only its scalar models and minimal PNGs.

### Replay and validation

**Measured in scratch.** The dependency-free sources are [main.rs](/home/ash/.cache/p14b-1213/src/main.rs) and [round2.rs](/home/ash/.cache/p14b-1213/src/round2.rs). The original P14 probe is preserved under `~/.cache/p14b-1213/inherited/`. Run the revised probe from `~/.cache/p14b-1213` with `TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --release -j 3 --offline -- reference`. It exits 0. The donor draw and permutation table below still supplies the eight exact salt pairs, strengths, crop offsets and edit orders. The round-2 row supplies the new plate recipe and these hashes supersede the round-1 fixture hashes. [Reference log](/home/ash/.cache/p14b-1213/reference.log) · [Source hashes](/home/ash/.cache/p14b-1213/probe.sha256)

| Draw 1401 artifact | SHA-256 |
|---|---|
| `F0.tif` | `14907537898e253518537c45ed72d3dd1b6726f944422f387c3c161d9359a9b6` |
| `F1.tif` | `a8b184363331220eb6a88ebe47793166f75cad37a4269d9b1da5d2f323835e36` |
| `fine.tif` | `561e47a923f7d4e7b04dcac05eff38039e34020489ca8a1eee45af60a1dada3d` |
| `pick0.tif` | `e7726a3465e4d9d3f4eaa60fc83dc3a6bafe41a6cd5fffed4e76fc34b0fdbb50` |
| `pick1.tif` | `7bc1d01e5fb42422895c899c678afdba854f3d8618f1b36328707d6b59f19c24` |
| `P0-3072.rgba` | `06589a7a9012d4253bbaeda54d974152f8df9a344acbae8a759f6b4a833b8260` |
| `R0-3072.rgba` | `374dbc9207ab6ec4093e44e8bff82dd849b8faade78e4b070bdaa16aedfc352e` |

The model completed **23,040** binary and third-value comparisons, **16,992** isolated comparisons and **1,080** walk comparisons. Their counts use the same nine grids as round 1. The minimum reported linear admission margin, including the pick controls, is over 0.00572636. The four small-input blocks gave **3,456** channel checks across eight draws, two files, three source widths, two picks and three strengths. The tier-pick control gave **288** one-coordinate comparisons across eight draws, nine grids and two picks, half with changed C and half with equal complete C. The tight L512 crop gave **16** paired pick checks, with at least 1.177667 difference in every output row. Its wrong-tier C also diverged on every draw.

All 19 inherited named faults exited 1 individually. The 17 inherited pixel or key faults also failed in all eight draws, **136 of 136**. The added modes cover the two small-input faults, ignored crop in tier selection and cached geometry, history restore that drops the placement, stale disk origin with equal delivered bytes, pre-white-balance clipping, a competing cICP chunk, altered Add metadata, three incorrect pick spaces and three reduced export grids. Each exited 1 individually. The saved-history, disk-origin and Add checks are small state models. The PNG mutation preserves the IDAT and introduces a CRC-valid competing chunk. The pinned JPEG and PNG controls, actual exporter and reader, native recipe actions, Wasm, real cache I/O, presentation and guards remain unverified. [Fault exits](/home/ash/.cache/p14b-1213/faults.log) · [Inherited matrix replay](/home/ash/.cache/p14b-1213/matrix.log)

At 19:50:29 UTC the installed xtask validated the staged copies. Only row 83 changed in the proposed study TSV. The join report only added one seam use each for LC-10, LC-14, LC-15, LC-20, LC-23 and LC-24 relative to the installed baseline. The gates check failed with the two named reviews missing and passed with two temporary matching stand-ins. Both were deleted. Seams printed **780 verified**. These checks validate the proposal and attest to no real review or delivery. [Join diff](/home/ash/.cache/p14b-1213/joins.diff) · [Missing reviews](/home/ash/.cache/p14b-1213/gates.no-reviews) · [Seam log](/home/ash/.cache/p14b-1213/seams.log)

### X67 and MX1 coverage

| X67 amendments | Round-2 obligation |
|---|---|
| (1)–(4) | H admits all required binary, third-value and isolated transitions before dispatch, restores independently by sink, states six cached classes, and replays exact values and input bytes. Invariant tier probes verify their own equality instead. |
| (5)–(8) | Admit every changed band, check first results after restoration, Undo then fork from a saved predecessor, and run all eight draws. |
| (9)–(12) | Keep fixed signed witnesses, both directions and all geometric units, six pair-covering starts, original alpha and RGB endpoints, last-class restriction and reverse return. |
| (13)–(14) | Compare stored R and signed sampled values including both range ends, compare the gain plane with the native floor, and keep the fixed signed near-tolerance pair. State compositor and storage stages explicitly. |
| (15) | Whole entry with zero out-of-grid reads. Guest padding and tiles are outside the claim. Native CPU compositor and delivered storage are decided by `obs.compositor_branch@1` and `obs.delivered_plane@1`. |
| (16)–(17) | Parse closed files and compare adopted native fields. Capture signed and pre-conversion planes and compare actual delivered bytes against pinned conversions on fresh, warm and reopened paths. Transparent leading edges and tile corners are outside the opaque whole-frame profile. |
| (18) | Name pinned U8, JPEG and PNG conversions. Run signed witnesses on both sides at every credited width and exercise the fixed tie samples. |

The revised map uses the order in [MX1](../MX1-finding-classes.md#findings-by-class).

| # | Class | Deciding clause or limit |
|---|---|---|
| 1 | Known fixture | H post-freeze salts and body plus drawn signed blocks on each plate. Finite support remains. |
| 2 | Omitted dependency | Six-class walk, same-stamp F, per-tier pick changes, narrow crop and exact current binding. |
| 3 | Partial refresh | Every crossed row and column, both directions, three physical units and six mixed starts. |
| 4 | Undo collision | One Undo followed by a third value and rejected abandoned Redo, with first delivery at each point. |
| 5 | Lost or collapsed history | B tests live Undo/Redo, compacted history and native saved restore of each step. Guards have a clean retry. |
| 6 | Truncated hit hidden downstream | Capture reads complete R, signed sample, C, T and D from the originating render even when crop or quantization hides the fault. |
| 7 | Blind edit | Independent admission demands more than twice tolerance or explicitly requires an invariant and fresh binding. |
| 8 | Value on rounding grid | Off-grid signed inputs, decimal strength and binary16 controls. Exact midpoint case fixes the float tie contract. |
| 9 | Arithmetic hidden by tolerance | Signed near-zero R, exact midpoint bits, retained endpoint and D comparisons. Smaller errors inside the stated tolerance stay uncredited. |
| 10 | Missing side, boundary or limit | Both RGB range ends, signed strips, paired crop directions, source ties, three levels and the nine delivery widths. No padding or interior tile claim. |
| 11 | Label or inspection substitute | Capture requires runner-owned operand reads, including actual paint and writer. Missing live observables withhold credit. |
| 12 | One ignored guard field | Separate substitutions at the native guard before delivery, including equal pixels with the other record's identity. |
| 13 | Wrong sink, route or reopen | Separate same-sink hits, first delivery and repeats, an actual full export dispatch, and fresh catalogue reopen and Add. |
| 14 | Unchecked file fields | Closed JPEG and PNG bytes, full PNG packets and parser, exact source for Add and adopted state. |
| 15 | Undeclared surface | Supplied-input Wasm reads only P and point. Native host actions use named commands and own the source and destination. |
| 16 | Norm outside reviewed row | H, fixed cases, conversions, guards and null are inline. The real recorder digest must be bound before runtime credit. |
| 17 | Unreplayable joint witness | Eight recorded draws and new round-2 fixture hashes for 1401. Admission checks the same numerical predicates. |
| 18 | Ambiguous units and planes | RB51's 8/w fix, explicit narrow crop source ratio, signed sample before floor, pre-store T and exact D/JPEG/PNG comparators. |
| 19 | Algorithms agree on every prior fixture | Source-tier-specific pick edits, fine pair and fixed and drawn signed blocks distinguish the registered faults. |

## Round 1 · Historical record

The findings, hashes and measured results below refer to round 1. The proposed TSV and manifest above are for round 2.

**13 December 2026 UTC · Paper proposal.** Yes for the input-stage slice of [LC082](lightcraft.tsv#L83). The [proposed gate LG1/LC-R1](gates-lightcraft.tsv#L2) binds `e7a152ea069ef3cf`. RB50 and RB51 are pending. The Rust model admitted eight draws on nine grids and rejected 19 named faults. The real adapter, guest and writer still owe the proof.

**Deciding observation.** Two neighbouring full-resolution pixels can trade places without changing a single byte of either reduced input or any aligned 2 by 2 average. In the fixed draw their returned red values trade 0.653625 and 0.18675. A verifier watching only previews, dimensions, or a hash of a reduced plane could miss the whole edit. A second change rewrites just two film-border pixels outside the crop. It changes the positive inside the crop on all nine grids. The third change rewrites the body under identical settings, path, size and timestamp. These tests separate three ways a stale result can survive.

## Scope and trace

The [study](../../../needs/light.md#L99) and [checked workflow](../../../needs/checks/lightcraft-workflows.md#L152) describe sampling a film border, converting a negative and adjusting density. [LightCraft §§2,4,8,9](../../../apps/lightcraft.md#L508) puts that step at ordinary input. The row specifies an original, bounded arithmetic test for this workflow. It makes no claim about a vendor's inversion algorithm. No new web research.

* The user picks a film base and sees a positive. The proposal uses `raster.effect` and `interact@1` for the source point, then `plan`, `Raster::kernels`, `g.kernel`, `Reach::Whole` and `KernelMode::Frame` for one Wasm pass. See [UI handles](../../../ui.md#L389), [SDK kernel contract](../../../sdk.md#L952) and [compute](../../../compute.md#L865). One 3072 by 384 RGBA32F buffer is 18 MiB. The guest reads supplied pixels with **none**. The host edits its catalogue and writes the destination. The original `job`, `cx.pixels`, `library::develop_patch` and their `document.read`, `media.read`, `document.edit` scopes stay listed for broader analysis. H gives them no credit. In particular [evaluated item reads](../../../document-api.md#L2627) do not establish an uncropped linear input.
* The user can give a virtual copy a different pick without changing the master. B checks both identities even while the pictures agree, then edits only the copy, uses Undo and Redo and reopens the journal. H changes which item is requested. Native paired commits for the four synchronized settings keep the unselected recipe ready with its own pick. A device or backend label alone cannot prove delivery.
* The user reloads the shared original and exports a positive. H tests the first real view, grid read and file. A pass-through leaves the negative and the film-base colours intact. LC-R1 withholds scanner profiles, roll analysis, guest catalogue writes, offline sources, recipe XMP, general sharing between view sizes, GPU and speed. L4–L9 in the app chapter are design work. No release or implementation grade follows.

## Source audit

All app paths below start at `plugins-lightcraft@97d2fe48064c:crates/`. I read them with `git --no-lazy-fetch show`. E means `engine/src/`. These are seams in the pin. The new stage, traces and guards are proposals.

| Workflow | Pinned evidence and consequence |
|---|---|
| Develop, LC-06, LC-07, LC-25 | `develop/src/settings.rs:81–157,182–230,405–406,782–797` defines process, orientation, exposure and rendered defaults. `pipeline/src/lib.rs:1–23,366–375,810–876,895–912` has `StageCache`, `render_cached`, source sampling and later linear work. The input insertion is before `Frame::sample`. `pipeline/src/geometry.rs:66–100,214–248,323–355,403–411` turns first, then samples the crop. Smooth reduction uses Mitchell only above 1.25. See `raster/src/resample.rs:34–42,62–82,123–166` and `raster/src/lib.rs:257–275`. |
| Where signed values survive | `pipeline/src/lib.rs:739–746` calls `local::white_balance`. Even a neutral matrix floors each channel in `pipeline/src/local.rs:27–45`. Check signed R and sampled pixels **before** this floor. Apply it in the reference before `adjust_scene_pixel` multiplies exposure at `pipeline/src/finish.rs:827–829`. The later colour work and U8 dither are at 525–555, 631–675 and 705–788. Use an isolated CPU native control for that transfer. `E/media/render.rs:661–683` can choose GPU, so the runner has to observe the real branch. |
| Source levels, LC-23 | `E/media/source.rs:18–32,58–99,114–120,342–373` distinguishes 512 px Thumb, 2560 px Preview and Full. Requested edges through 520 px choose Thumb, then through 2560 px Preview. Crop affects the choice. H keeps the whole width. `E/media/cache.rs:201–227,345–369` permits a Thumb derived from an already decoded larger source. Use independent sessions and the test `FileLoader` to make the exact input known. This fixture measures adapter reuse and leaves production resampling untested. |
| Rendered caches, LC-08, LC-13 | `E/media/session.rs:13–26,47–118,350–396` supplies `thumb_job` and `loupe_job`. A loupe key omits size. `E/media/render.rs:308–375,539–550,582–596` can fit a larger cached view. `E/cmd/previews.rs:16–17,104–117,574–577,710–713` builds the largest grid bucket plus a standard or 1:1 view. The usual standard starts at 2048 px. It is configurable. These tests sample each source tier, the standard and 1:1 paths, and every grid bucket. |
| Memory versus disk | `preview/src/lib.rs:46–49,98–108,176–213` uses a generation and memory before disk. `preview/src/disk.rs:42,199–210,266–274,541–557,608` stores a quality-90 subsampled JPEG. H compares fresh and memory RGBA8 directly and disk delivery against the pinned JPEG round trip. It needs an observed disk write and real read. A memory hit from a previous decode cannot stand in for one. |
| Reload, LC-01, LC-02, LC-23 | `E/files/probe.rs:161–164,232–280` probes dimensions, metadata and content hash. `E/media/quick.rs:181–186` prefers that hash but can fall back to path and length. `E/cmd/convert.rs:486–499,602–660,785–791` updates content and copies. `E/cmd/reload.rs:89–108` forgets decoded sources for the changed IDs and commits a batch. `E/media/cache.rs:269–274` drops all three levels. A settings-only hit is a counterexample for a future adapter. The pin already includes content in its view and thumbnail keys. |
| Copies and history, LC-01–04 | `catalog/src/model.rs:337–372` stores independent settings, versions and history. `E/cmd/organize.rs:119–136,154–188` clones the record, allocates an ID, clears versions, starts copy history and stacks it. `E/lib.rs:847–885,1197–1213,1253,1559–1592` handles commits, Undo, Redo and `develop_op`. `catalog/src/lib.rs:865–896` allows partial failure. `catalog/src/journal.rs:459` writes the snapshot. The test requires a clean refusal and the subsequent edit to succeed. The proposed local placement remap follows [app §4](../../../apps/lightcraft.md#L357). |
| Export, LC-09, LC-10, LC-13 | `E/export/prepare.rs:21–29,175,214–224,306–320` computes cropped native dimensions and dispatches `export_job` before encoding. `E/media/session.rs:656–699,709–718` increases the requested source size and replaces a reduced source. `E/export/place.rs:5–18` distinguishes ordinary atomic replacement from the synced writer. The reimport fixture deliberately takes `write_file_durable`. A PNG warm hit is on the proposed entry, followed by a new file. |
| PNG and metadata, LC-09, LC-20 | `E/export/encoding.rs:132–155,189–200,327–380` makes opaque RGB, writes a profile and metadata, and bakes orientation. `catalog/src/keywords.rs:616–657` emits both flat and hierarchical paths for an exportable keyword. `codecs/src/encode.rs:147–159` passes DPI, ICC, XMP and EXIF to the shared writer and restores the EXIF packet. `meta/src/exif.rs:25–30` and `meta/src/xmp.rs:71–78` use shared metadata writers. |
| Reimport, LC-14, LC-15, LC-24 | `codecs/src/png_codec.rs:18–64` can prioritize HDR cICP over an ICC profile. `E/files/load.rs:292–297` converts pixels and turns them. `E/files/probe.rs:5–42,136–149,232–280` handles fields, capture time, rating and orientation. `E/import/job.rs:136,446–467,514–557` checks Add and merges embedded and external packets. `E/import/commit.rs:233–245` and `E/sidecar.rs:340–366` apply them. `E/cmd/library/import.rs:115` finishes the batch. `catalog/src/query.rs:21–26,242–254` supports the query checks. A conflicting sidecar can change the result, so the destination must contain only the PNG. |

**Resolution distinction.** The app lock at lines 1925–1927 pins `craft-image-codecs` at `b2d2a1e948c4`. I matched tree entries in `plugins-craft-libs` to blobs in the local Cargo Git database. At that pin `crates/image-codecs/src/codecs/png.rs:733–756,1360–1404` reads density and writes rounded pixels per metre. 254 ppi is 10,000 px/m. `crates/metadata/src/edit/resolution.rs:489–503,766–772` need not add missing XMP density. `crates/metadata/src/exif.rs:966–994` and `xmp.rs:1208–1226` bind orientation, rating and time. The catalogue stores pixel dimensions. I found no catalogue DPI index. Check density and ICC on disk, plus oriented dimensions, indexed metadata and converted pixels on Add. The whole frozen file comparison binds even fields omitted from the explicit parser list.

## Feasibility witness

**Measured in scratch.** The dependency-free Rust probe is `~/.cache/p14-1213/src/main.rs`, SHA-256 `2dadac07a6ecdfcc5bd2d75fdf5112feb252b924c69b09c4e53981e51a351ac3`. I built it there with `cargo build --release -j 3 --offline`. Run `target/release/lc082` with `reference`, `fixture`, `orders`, `matrix` or a fault name below. Files there include `run.log`, `orders.log`, `negatives.log`, `matrix.log` and `witness.sha256`. Replay from the values and H's formulas. The seeds explain how I generated them.

The generator adds hexadecimal `9e3779b97f4a7c15` modulo 2^64 before H's mix, draws the two salts, then uses remainders modulo 7 and 2 for each strength numerator, modulo 6 for d in ascending order, and Fisher–Yates from index 5 down to 1. The exact numerators recover each i,j by division and remainder of the excess over 732, 812, 902 by five. Digits 0 through 5 mean S,E,F,Y,O,V. The last permutation of each sequence is the admitted one. Earlier ones put a class without an eligible third value last. No numerical redraw was needed.

| Seed | F0 salt | F1 salt | S numerators | d in output px | Permutations in order |
|---|---:|---:|---|---:|---|
| 1401 | 6939333445358923724 | 5019493146557763238 | 747,843,917 | +1 | 401532 132045 354201 |
| 1402 | 15354478257809698431 | 18078777441012823496 | 732,822,907 | +3 | 134025 410523 421503 214035 214503 153420 |
| 1403 | 18257199826964549687 | 17947108123999954884 | 762,832,908 | +3 | 104523 351402 315420 |
| 1404 | 5278023633043237679 | 10752182371173229080 | 757,842,932 | −2 | 052431 |
| 1405 | 7494783966242916355 | 3556703801485843619 | 747,838,908 | −3 | 350124 251304 431025 305124 531402 053421 |
| 1406 | 3450299016914965066 | 15971721114686781581 | 743,842,903 | +3 | 210345 104532 034512 135042 103425 124503 501423 054213 312540 |
| 1407 | 15163747823131125780 | 17218733215495592270 | 732,837,908 | +3 | 451230 |
| 1408 | 2058927459792275528 | 13328903194287076158 | 762,812,912 | −2 | 520134 305214 120435 031524 031245 514203 245301 |

### Draw 1401 in full

H fixes all remaining values, including the TIFF directory, plate addressing, viewpoints, date, geometry, packet fields and histories. For this draw Z is exactly (0.780853271484375, 0.7689361572265625, 0.751190185546875). The master pick maps to original (768,6) for Full and Preview and (771,9) for Thumb. The copy adds 1536 to x. The main walk moves down one output pixel, switches to the copy, turns 180 degrees, rewrites F0 to F1, sets strength 0.843, then sets −1 EV. Undo returns to 0 EV. Fork at +1 EV. Restore E, S, F, O, V and Y in that order. The unused strength fork 0.917 is admitted too. All files below were written in scratch and hashed with SHA-256.

| Input or plane | Digest |
|---|---|
| F0, 14,155,946 bytes | `deaf00cfb53dd7ae476a74c12cff2bdc597b93a36724e1bb372bbc7a6d899bc3` |
| F1, same length | `278765bc13b0a383d38b5a839178d7fd68b81e91e185419810265371667f2870` |
| F0 with the fine pair exchanged | `8e0ea68426ff259895953827839afccbaeb1ba1952120509aa63f279d8596ced` |
| F0 with left pick changed | `4b8312b0b396b612dc612de669f6644920f3f10a1db9755cd786da4329155084` |
| F0 with right pick changed | `77b50bf50d18acb8c4ebe60d9940999afe153e8b6d92ef61e71f6e5749892043` |
| Full P0, little-endian RGBA32F | `ced8726c58ee2a29e37885b4277b4615e3e87ce9a3ec4e9d951e1814a1625f59` |
| Full R0, master at 0.747 | `22e8e37129ffbb5d8b92cb164b5eff658fb5596904c9c968ac07b703293dfc6d` |

A separate byte comparison found only the two listed RGB samples changed in each of the three F0 variants. The probe checked the generated F0 and F1 strip samples against all three P grids. Full P0(0,0) is approximately (0.3358963, 0.20026106, 0.4441136) and R0 approximately (0.49608544, 0.5507175, 0.32187212), both opaque. The two grey endpoints give stored RGB (1.30725, 1.2605624, 1.2138749) and (−0.56025, −0.60693747, −0.653625). The first near-zero block returns about 0.000011398315 per channel. Those printed values are illustrations. The integer recipes and byte hashes fix the replay.

| Sink | Source dimensions in px | Delivery in px | Draw 1401 minimum witnessed C separation, rounded down |
|---|---|---|---:|
| G128 | 512 × 64 | 128 × 8 | 0.00135594 |
| G256 | 512 × 64 | 256 × 16 | 0.00521846 |
| G384 | 512 × 64 | 384 × 24 | 0.01144622 |
| G512 | 512 × 64 | 512 × 32 | 0.01533943 |
| L512 | 512 × 64 | 512 × 32 | 0.01533943 |
| L2048 | 2560 × 320 | 2048 × 128 | 0.01502361 |
| L2560 | 2560 × 320 | 2560 × 160 | 0.01508657 |
| L3072 | 3072 × 384 | 3072 × 192 | 0.01506173 |
| PNG | 3072 × 384 | 3072 × 192 | 0.01506173 |

**Admission counts.** The probe builds full P and R, and samples independent C at both ends of every comparison. It also renders complete baseline and all-edited C planes. A search can stop once it finds a difference above 0.015. Otherwise it searches the whole required region. Admission uses the unrounded f32 maximum found and requires more than 0.00002. Thus the numbers bound the change from below. Each Y comparison checks every output row, and O checks every row and column. The smallest witnessed change across all eight draws was over **0.00114554**. A whole-frame equality check on real deliveries remains mandatory.

* For each of 72 draw and grid combinations, 6 × 32 binary edges plus 2 × 32 × 2 third-value contrasts give 320, or **23,040** total. This includes both possible last classes at every binary setting of the others.
* Isolated tests give 6 starts × 3 coordinate systems × 6 moves × 2 directions of traversal, plus 12 orientation and 8 ordinary out-and-back checks, or 236 per combination and **16,992** total. Duplicate physical moves at equal scales count as repeated tests. The six starts cover all four value pairs in each of ten column pairs.
* Six kept edits, Undo, two comparisons for the fork, and six reverse changes give 15 comparisons each, **1,080** total. Setup and companion F transitions are already in the binary set. This counts numerical checks, not application deliveries.
* There are also 144 active pick-only comparisons on C and 32 fine-pair checks on the full return, two records per applicable grid and draw. The opposite traversal has the same absolute difference. The inactive pick edit is outside the crop and its filter support. At full size the fine pair lands at (1536,98) and (1537,98), well above the white-balance floor. Reduced levels omit row 194 and the pair occupies a single aligned box. These invariants explain why the additional controls work.
* Each G and L has two delivery paths. PNG adds one, so H asks for **17 separate walks per draw**, plus the two preview-to-export promotions. The Rust model shares pre-encoding admission across memory and disk. It never counts a disk read as measured.

## Falsification

`reference`, `positive`, `good-file` and `matrix` exited 0. Each named fault below exited 1 on draw 1401. The first 17 also failed all eight draws in `matrix` (136 of 136 comparisons). These are controlled wrong implementations in scratch. They are not reported LightCraft bugs.

| Wrong model | What failed on 1401 |
|---|---|
| `stale-source` | Omit F from a warm L2048 key. The first red at (0,0) stays 0.53061783 instead of 0.35744584. |
| `grid-copy` | Omit V on G128. Red stays 0.51415634 instead of 0.37409383. |
| `stale-edge` | Keep the second output row on a −2 px G256 move. Pixel 256 fails. This is the missed-band fault from P04 and P06. |
| `undo` | Return the abandoned last result at the fork. Red 0.2590436 differs from 1.0361744. |
| `ev`, `orientation` | Drop the native setting or turn from the key. Red 0.5231422 survives where 0.2615711 or 0.53938365 is required. |
| `upscale` | Enlarge L2048 to the export grid by nearest neighbour. The first red is 0.53061783 instead of 0.5231422. The full P and dispatch checks also reject a different resizer hidden by matching dimensions. |
| `reduced-key` | Reuse the old full result after the two-pixel swap. Full entry pixel 597504 fails. |
| `clamp-input`, `floor`, `ceiling` | Clip P or one side of R. The top-border sample at index 1525 exposes all three. |
| `flush` | Clear magnitudes below 0.00002. The 0.000011398315 witness at index 553248 exceeds the tolerance. |
| `half`, `round5`, `round10` | Reduce P to binary16 or round strength to 0.005 or 0.01. Each fails at the first return pixel. |
| `bypass`, `fixed-pick` | Return the negative or use constant A after the border-only rewrite. The latter keeps red 0.49608544 instead of 0.33238283. |
| `ppi`, `rotate` | Write X density 9,999 px/m or EXIF orientation 6 under a valid chunk CRC. Reopening the file fails the density or orientation check. |

`good-file.png`, `ppi.png` and `rotate.png` are real minimal RGB8 PNGs with the same IDAT data. I independently checked chunk CRCs, decompressed all three data streams to 1,769,664 bytes each and verified the IDAT SHA-256 `53ddba4f336d519ce51f68cdbd8b24dc0927e05ab884439bf7c8e117cf98d991` on all three. Their source is quantized C for a field-isolation test. This probe implements stored DEFLATE, CRC and the two field checks. The gate's full ICC, EXIF, XMP, native sRGB conversion, JPEG, actual writer read, Add and query proofs remain unrun.

## MX1 · All 19 classes

Numbers follow the [finding table](../MX1-finding-classes.md#findings-by-class). Clause names refer to the reviewed line.

| # | Risk | Closure or limit |
|---|---|---|
| 1 | Known answers | H Plate draws two dense fields after freeze. The pick-only change replaces even the two known bases. Finite support remains. |
| 2 | Omitted key | Walk covers S,E,F,Y,O,V. Capture binds full bytes and F, including the fine swap. |
| 3 | Partial damage | Driver checks both signs in three units from six starts. Admission tests every row for Y, and both axes for O. |
| 4 | Undo collision | Walk ends only in S or E. Third value must differ from the predecessor and abandoned result. |
| 5 | Collapsed history or poisoned retry | B checks independent history, Undo, Redo, compaction and reopen. Guards checks clean retry. General failed draft recovery is outside the slice. |
| 6 | Hit damage hidden downstream | Oracle and Capture check complete R before crop and white balance, plus sealed origin on reuse. |
| 7 | Blind move | Admission excludes any missed C margin, including isolated controls and returns. Equal initial copies have a separate binding check. |
| 8 | Quantizer grid | Plate and Oracle force distinguishable half rounding of input, difference and result. Every S is off both decimal grids. |
| 9 | Arithmetic under tolerance | Oracle specifies f32 ordering and a signed flush pair. Sign of zero and sub-tolerance errors alone receive no credit. |
| 10 | Missing boundary | Four edge marks, fixed per-channel endpoints, each bucket and all small crop steps. The frame kernel never reads outside P. There is no guest padding choice or interior tile seam. H requires observation of this shape. Native resampling follows its own truncation rule. |
| 11 | Self-attested consumption | Capture observes executing branches and actual buffers through presentation or placement, including U8 storage and JPEG decode. |
| 12 | Ignored guard field | Guards changes one binding or actual payload at a time, including a wrong identity over equal pixels. |
| 13 | Wrong sink or reopen | Routes requires separate hits and first deliveries. B reopens the journal. File imports the placed PNG. |
| 14 | Payload-only success | File binds complete bytes, packets, orientation, colour, density, dimensions, time, catalogue fields, no sidecar, and positive and negative searches. |
| 15 | Undeclared operation | The credited supplied-input Wasm kernel uses declared operations. Only the host performs the edit, Reload, export and Add. |
| 16 | Rules outside the hash | The three cases, H, oracle, controls, file rules, capture and null are inline. The report supplies evidence. |
| 17 | Unreplayable witness | Exact salts, choices, permutation attempts, formula and hashes above. The runner must keep the actual frozen input stream. |
| 18 | Ambiguous units or domain | Routes, Oracle and Native transfer separate n, w, the original grid, signed R, floor, gain, U8 and JPEG. |
| 19 | Indistinguishable algorithms | Border-only and fine-pair edits distinguish constant picks and reduced identities. Probe faults above test additional alternatives. |

## Validation and limits

At 19:16:59 UTC the installed `tools/xtask/target/debug/xtask` ran from plugins-home on copied joins and gates in `~/.cache/p14-1213/`. Only line 83 of 101 in the study changed. It retains all ten prior seams. The six additional existing seams cover file placement, catalogue query and import, keyword export, source cache and Add revalidation.

* `joins docs <copy-of-joins>` exited 0. Only counts for LC-10, LC-14, LC-15, LC-20, LC-23 and LC-24 changed, each by one. LightCraft still has 100 rows, 55 paper, 38 partial, 3 blocked, 4 host-only and zero verified.
* `joins docs --hash lightcraft LC082 <copy-of-joins>` printed `e7a152ea069ef3cf`. With this manifest `joins docs --gates lightcraft <copy-of-joins>` exited 1 naming both missing reviews. Two temporary accepting files made it exit 0 with one LG1/LC-R1 row. I deleted both immediately.
* `seams <copy-of-joins> ..` exited 0 with **780 verified**. No seam definition, installed join, project note or application changed.

**Proof owed.** This establishes a feasible linear witness and a reviewable contract under X66 and X67 (1)–(14). The runner must still observe real app and kit execution, cache provenance, all first deliveries, native transfer and file comparisons, refusal, permissions, persistence and history. For 180 degrees the probe reverses a symmetrically filtered plane. The native path turns before filtering. Summation order can differ. Both use the stated absolute tolerance for that plane. No native bit-parity or performance result is claimed. Reviewers should check actual capture access and deterministic metadata serialization before considering delivery.
