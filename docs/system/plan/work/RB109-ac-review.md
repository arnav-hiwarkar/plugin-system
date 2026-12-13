# RB109 · AC116 round 5 correctness review

**Reject. A guest can silently cap variation at 999.** It passes the fixed cases and the eight replay draws. A legal admitted draw at variation 1,000 changes the contour by 22.1643 units. The clock and APNG corrections close RB81's arithmetic examples. The delete test still permits an index-derived seed on restoration when the first ID is zero.

**Source, 13 December 2026 UTC.** The prebuilt `xtask joins docs --hash anicraft AC116 docs/system/plan/work/P13-anicraft-gates` printed `95dca5d03e4b446a` for [AC116](P13-anicraft-gates/anicraft.tsv#L65). Both [gate entries](P13-anicraft-gates/gates-anicraft.tsv#L2) agree. I recorded my [initial findings](/home/ash/.cache/rb109-1213/independent.md) before reading [Round 5](P13-anicraft-gates/report.md#L5). Case numbers below count the row's 18 cases in order.

**Paper scope.** An animator scrubs and exports a keyed Boiler contour through [`vector.effect@1`](../../kinds.md#L517) and `anim@1`. The proposed adapter consumes the post-tween path before flattening at AniCraft `3466648aa806`, `crates/doc/src/eval.rs:1096–1142`, `eval_element` ([adapter plan](../../apps/anicraft.md#L287)). E below means `crates/engine/src` at that pin. Guest permission is `none`. History, file operations and duplication use native commands. A no-op leaves the original path P.

## A single variation value decides the result

**Measured.** Keep the host, receipts, seed, saved fields, cache and all other guest arithmetic correct. Build the stream ID using `min(v,999)` in decimal. This models a three-digit upper limit. The held clause draws v from **[0,1000]** and requires the exact decimal suffix. The condition depends on v alone. It needs no interaction with rate, history, geometry, another input or a specific route. The row excludes untested interactions with variation. It never excludes the upper endpoint itself. See [X67 (14) and amended X70 (2), (7)](../README.md#L68).

- **Pass.** Fixed variations are 0 and 7. The history control uses 402, 718 and 415. None of the eight replay draws uses 1,000 even among the unused third values. The [modified guest](/home/ash/.cache/rb109-1213/replay/src/main.rs:726) passed the model's fixed suite and all eight walks. Below 1,000 its bytes are identical to the reference on every invocation. This also covers the extra scalar, file, identity, history and unmasked pair checks and every null, independently of what the model simulates.
- **Pass probability above 0.05.** I drew fresh independent little-endian u64 candidate seeds from OS random bytes and ran P13e's unchanged admission until 32 draws passed, with no filtering on variation. [All 32](/home/ash/.cache/rb109-1213/sample.txt) missed 1,000 in all three choices, after 91,652 candidates. If p is the probability that one admitted draw misses it, observing 32 misses gives the one-sided 95% lower confidence bound `p ≥ 0.05^(1/32)`. For eight independent draws the corresponding lower bound is **0.47287**. This is a sampling bound, with no assumption that v stays uniform after admission.
- **Fail when exercised.** In a separate [reachability search](/home/ash/.cache/rb109-1213/replay/src/main.rs:2114), candidate **6,631,613** admits with baseline v = 1,000, placement seed `0x9d9825dbde8024ea`, K₁ = 10, K₂ = 18, 13 fps and R = 3,599 milli-steps/s. The reference passes. The mutant fails the cold past-end scrub at logical frame 22, where the stage paints frame 21. The [measured error](/home/ash/.cache/rb109-1213/endpoint.txt) is 22.1643 units against 0.001 allowed.
- **Fixed discriminator.** Keep case 1 and set only v to 1,000. The correct stream is `0x81add1f7`. The clamp gives `0x56a20305`. At frame 9 the x offset of anchor 0 changes from 2.151078224 to 3.496680260 units. Compare B at both endpoints outside admission. For general variation-only coverage the domain is just 1,001 suffixes. Run them through the same guest with the case 1 input or limit interior credit explicitly. Observing a correct incoming v alone cannot detect this error.

## Clock and stored-rate search

**Source and measured.** E/cmds_file.rs:158–163,1164–1168 admits stored binary32 rates from 1 to 240 fps. I used the pin's E/anim.rs:77–95,99–102,106–131. My independent scan of reduced tie candidates found **4,133 ratios, 39,716 renderable ties and 7,615 last-index parity representatives**. In each bucket a fixed wrong direction after a correct prefix is wrong at the last index if it is wrong anywhere. This does not imply coverage of arbitrary switches inside the bucket. The [replayed sweep](/home/ash/.cache/rb109-1213/round5.txt) also reproduced 40,262 ties through index 36 and 26 cached-period misses.

**Envelope challenge passed.** For each ratio I swept the entire positive f32 bit interval from 1 through 240 fps. I screened independently for a rounded `f64(fps) × q` equal to p within the pin's relative tolerance, or a rounded thousandth reducing to p/q. I ran the original first-match loop on all candidates and on every encoding in the proposed envelope plus eight on either side. No returned encoding lay outside. The table gives inclusive hexadecimal bounds and extrema. Extrema need not describe a continuous set.

| p/q | Round 5 envelope | First and last match | Matches | Fallback only |
|---|---|---|---:|---:|
| 11264/87 | 43017893–430178b7 | 4301789d–430178a7 | 11 | 0 |
| 66000/461 | 430f2aaf–430f2ad6 | 430f2ab9–430f2ab9 | 1 | 0 |
| 1024/25 | 4223d686–4223d78f | 4223d700–4223d714 | 21 | 0 |
| 64512/671 | 42c04926–42c0495b | 42c04934–42c04934 | 1 | 0 |
| 1001/1000 | 3f801059–3f803130 | 3f801063–3f803118 | 4,225 | 4,217 |

The nearest f32 to 66000/461 selects 47961/335. The one true match explains RB81's missed tie. The last row exercises the fallback widening. The [generator](P13-anicraft-gates/report.md#L17) retains one witness per ratio. Alias-specific faults are explicitly uncredited.

| Wrong implementation | Deciding clause and result |
|---|---|
| Cached f32 period, direct f64 of stored fps, or u32 numerator wrap | **Fail case 6.** At 40.96 fps frame 5 these give 86,132,808, 86,132,814 and 2,246,732 ticks against 86,132,812. The product q × k alone fits u32, at most 35,035. Multiplication by 705,600,000 is the overflow risk. |
| Cached binary64 rational period or late half-direction change | **Fail case 7.** At `430178a5`, frame 11 gives 59,948,437 instead of 59,948,438 ticks. At frame 35 the required answers for `43124925` and `42c04934` are 168,820,312 and 256,867,188. Opposite directions miss by one tick. The actual operand needs [RN2 #25](RN2-runner-contract.md#L121), `obs.handoff@1` and `obs.first_delivery@1`. |
| Correct ties, wrong one binary64 ulp from a half tick | **No reachable trigger.** For x = 705600000kq/p a non-tie is at least 1/(2p) tick away. One binary64 ulp is at most x/2⁵². Their ratio is bounded by 2 × 705600000 × 35 × 1001 / 2⁵² < 0.011. A neighboring stored f32 encoding is a different question. Untested aliases and untied pairs outside fixed samples are excluded. A wrong tick at an exercised point fails exact comparison. |

## APNG, identity and history

- **APNG interior rounding fails cases 15–16 and held** when a distinct picture starts at the wrong time. At 239.001 fps the pin gives 191918/803. Three individually rounded 4 ms delays reach 12 ms instead of 13 ms. Fixing the final delay cannot repair that interval. The pin compares consecutive images, then computes delays from the start and count (E/anim.rs:375–424). All 13 end ties reproduced in both isolated and single-hold arithmetic. Any merge that changes the end fails the exact closed-file sum through `obs.file_fields@1`. At 66000/461 the 33-frame end is 231 ms, against 230 ms for half even or down. A hidden interior boundary of an equal merged picture is excluded. The inherited loop counts 0, 1 and 3, independent default image and static adoption checks remain.
- **Same-layer duplicate alias fails case 12.** E/cmds_draw.rs:961–979 appends the copies to the same editable key. Distinct placement IDs and an unchanged original are required at first use and after reopen. A defect confined to clipboard Paste passes and is expressly uncredited. Reorder is now correctly blocked on `missing:placement.reorder`.
- **Fresh ID on restoration fails case 11. Index-derived restoration can pass.** With document-local IDs allocated from zero, the sole ordinary owner has p = 0 and slot 0. Recompute D(e,slot) only when restoring an absent owner. Single Undo and panel Back still restore the exact tuple, and so do save and reopen. The other walks undo surviving placements. This host passes for every draw. At e = 3 the two seeds D(3,0) and D(3,1) are `0x3aac1d5c9619888b` and `0x144b15a70c4c7200`. At p = 1 in slot 0, restoring by index changes anchor 0's x offset by 6.970431 units at variation 7. Even at p = 0 the case 1 forced seed changes that offset by 4.051006 units on the same delete/Undo sequence. Check a saved seed unequal to D(e,slot) through deletion and first restored use. This tests [preservation](../../persistence.md#L64) independently of [owner question 14](../README.md#L203). I give no credit for untested seed × history combinations and rely on variation alone for rejection.
- **Stale after Undo then Redo fails case 17.** In replay 6479 at frame 4 the baseline, walk and third boil rates give steps 1, 0 and 2. At frame 17 the three stage rates give 5, 3 and 2. Returning the Undo result on Redo gives the wrong anchor 0 x offset in both cases. The registered commands move one entry (E/cmds_file.rs:123–124). A panel click calls `travel_to` once for two entries (`src/panels.rs:789–795,832–837`, E/lib.rs:1123–1137,1153–1196). All 144 modeled comparisons reproduced. The model uses the discriminating frame on all four routes. A real export can begin on frame 0 where changing fps leaves the tick at zero. Require the actual origin under [RN2](RN2-runner-contract.md#L33) and the whole writer sequence. The four route labels alone cannot prove the actual first return.

**RB82 retained, measured.** The 1024/25 tie gives steps 0 and 3 at frames 5 and 15 with R = 8,192. Wrong directions change x by up to 9.095582 and 13.342139 units. I checked the two placement hashes, the 450 centers across all 26,329 integer-origin half-open windows, all four settings of all 36 binary class pairs and the replay transcript, including the first two stream seeds. The transcript matches [lines 119–198](P13-anicraft-gates/report.md#L119) byte for byte, SHA-256 `0ac310cf06df895da8eb9c94eefe5cf7bb1f582cb1c540c1c455ce868c6ca6f2`.

## Reproduction and limits

**Measured.** [Independent probe](/home/ash/.cache/rb109-1213/src/main.rs) · [results](/home/ash/.cache/rb109-1213/results.txt) · [P13e replay with guest substitution](/home/ash/.cache/rb109-1213/replay/src/main.rs) · [sample](/home/ash/.cache/rb109-1213/sample.txt). Both builds are dependency-free. The independent probe reuses P13e's SHA-256 primitive. It packs its own inputs. The replay retains P13e's draw and admission functions. I separately checked the dropped-divisor separation on all 40 admitted samples. Its minimum was 14.623714 units. The 32 fresh draws test trigger frequency. The eight printed draws ran the mutant through the model.

```sh
cd ~/.cache/rb109-1213
export TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target"
cargo run --release --offline -j 3
cargo build --manifest-path replay/Cargo.toml --release --offline -j 3
target/release/p13dprobe witness
target/release/p13dprobe round5
target/release/p13dprobe ClampVariation
target/release/p13dprobe sample
target/release/p13dprobe endpoint
```

The saved `candidates.bin` replays the fresh sample. SHA-256 of `src/main.rs` is `d6b5dce25c02c0c8a97c95b822cb0a545ba0a168ef3f723c043b2500ec61d56c`. The replay driver is `a68cc8952ec00049eff2bc6fb7df417554731e84483530796f182b7e029107d0`.

**Unverified.** No live app, adapter, guest, runner, renderer, history interaction, file encoding or import ran. All numerical checks are paper-model evidence. Playback, tile and producer-plane custody remain outside this verdict.

Verdict AC116: reject 95dca5d03e4b446a
