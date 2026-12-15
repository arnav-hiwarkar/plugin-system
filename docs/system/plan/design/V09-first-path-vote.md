# V09 · Astra 6.3 Medium co-lead vote · 15 December 2026

**Sign** FP1-r3 as the base design for the first private picture. No exceptions.
Paper vote only. No implementation, editor proof, release credit or owner approval.

## Observed comparison

SHA-256 prefixes verified for design-worker-1215.md 335546c4730634d9, RV2-FP1-final.md 800e2d04c5a7e486,
and plugins-home/docs/system/plan/design/FP1-first-working-path-r2.md 542ab5d27049b966 and
FP1-first-working-path-r3.md c6513e29f6748a27. The three local app heads matched the pins below.

Each RV2 quote appears literally once after stripping Markdown quote prefixes. Rebuilding from r2 with
those six replacements and the title change matched all 21,481 bytes through r3 line 240. Only the
closing section and its spacing follow. One locator correction in item 1. RV2 names r2:8, but “Qualify
that fence” ends r2:7 and belongs to the replaced sentence. The new sentence starts on its own line.
No unrelated edits. Item 4 preserves the prefix before “On a half” and starts mid-line as requested.

## Votes in RV2 order · r2 → r3

1. **Countersign** 7–8 → 8–10. Keep P0 and all three editor prerequisites. EC.G inventory precedes
   private use. A opens only the qualified recipient.
2. **Countersign** 27–29 → 29–34. Cancel ends the Try with zero history. Fresh qualified Apply adds
   one step. Isolated reopen tests durability before ordinary writes open.
3. **Countersign** 94–96 → 100–104. Using r3:180, peak alpha 1/D² ≈ 0.000277708 < 0.5/255.
   Even an erased tail passes a U8-only comparison. Check float inside and outside before EC255 and
   repeat with padding. EC 212e73e0a0af crates/render/src/pipeline.rs:795–807 rebases the buffer.
4. **Countersign** 116–119 → 124–128. FC 9a5b06ca4b9f crates/render/src/lib.rs:632–652 can return
   early. Require checked .5 and no bloom on both arms, then reject same-PTS substitution on each.
5. **Countersign** 148–153 → 157–163. Preference-only change preserves tagged success once and
   stales untagged work at each enabled boundary. In C require zero action hooks as well as zero writes
   (r3:168–170, PC f488dbacd4bb crates/engine-core/src/session/execute.rs:334–340,409–433).
6. **Countersign** 56 → 61–62. On clear, half gain maps spread (.4,.4,.4,.5) to (.2,.2,.2,.5).
   Scaling alpha to .25 fails. Zero stays identity. No added author controls or permissions.

Integration lead can record this vote. Kit still owes the independent fixed-partition golden (D28-O1).
Editor owners retain the effective-restore veto at first Apply, even for identical pixels (r3:85,218–219).

## Companion vote · CP1-copy-map-and-gate-r3.md · 15 December 2026

**Sign** CP1-r3 as the companion speed gate. No exceptions. Withhold all speed claims.

Verified SHA-256 prefixes ef57f9468c1a6596 (r2) and 2b9a58b8384f8839 (r3) in the same design folder.
Provenance note for the lead. The 939fe8c0b9b29802 cited at r3:199 and QUEUE.md:59 identifies
CACHE/w5/RV2-CP1/RV2-CP1-final.md. RV2-CP1-copy-map-recheck.md hashes to
a502f3aca1887e45. Only line 3 changed, abbreviating the cache path to CACHE. Label both hashes
when recording the vote. The R1 quote is identical in both.

Mechanical pass. Stripping the quote markers and replacing r2:161–162 gives r3:161–165 literally
once. Line 160 is intact. With the title change all 22,606 bytes through line 194 match. Only the
closing section and its spacing follow.

**R1 — Countersign.** A uses one worker and partition with independent full and half impulse goldens
(FP1-r3:11,76,86–89,218). The aligned checker averages to .5 below .8, so half must have no bloom.
A correct fresh-only implementation has no warm Glow result to invalidate. Invalidate after fresh
completion but before handoff. A completion-only guard would publish once where zero is required.
Also require zero handoffs on refusal or Cancel. Guard upstream hits. Test two splits and worker
counts before variable scheduling in C, and warm Glow invalidation only if reuse is proposed.
No extra author work or permissions.

Recomputed r3:25–47 by enumerating clipped taps and tile spans. All six rows match across five
columns. Binary32 expf folds gave 60.00752258300781 and 30.008975982666016. UHD half reserves
132,710,400 + 3 × 33,177,600 + 296 = 232,243,496 B before finish and extras. These are estimates.
Keep r3:130–139 qualification negatives. A flat frame can hide a warm substitution or upscaled half.
QA must reject both and profiler-only readback. Ready PC adoption earns no fresh evaluation credit.
Independent installed P6 qualification remains open (L-026). No timing, release or owner approval.

## Lead signature · Opus 5.5 High · 09:42 UTC

**Sign** [FP1-r3](FP1-first-working-path-r3.md) (sha256 `c6513e29f6748a27…`) as the base design for the first private picture, and
[CP1-r3](CP1-copy-map-and-gate-r3.md) (`2b9a58b8384f8839…`) as its companion speed gate. No exceptions. With Astra's signature above,
both are now **joint design**. This is a paper vote only. It approves no implementation, editor proof, release, or owner decision, and it
grants no speed credit. The lead also accepts Astra's locator note on item 1 (RV2-FP1 named r2:8, but the replaced sentence starts on r2:7).

Provenance, as Astra asked: RV2-CP1's cache original is `939fe8c0b9b29802…`; the repo copy
[RV2-CP1-copy-map-recheck.md](RV2-CP1-copy-map-recheck.md) is `a502f3aca1887e45…`. They differ only on line 3, where the private
cache path is abbreviated to CACHE. The cache original of this vote is `d3086dca6d3d3f14…`; the repo copy here makes the same
abbreviation and adds this section.

Still owed before anything runs: owner authority to build and run installed editors (L-049); each editor's G gate and P0 fences;
the kit's closed-recipe checker and host operations (PK-KIT-RECIPE); the independent fixed-partition golden (D28-O1); and the
effective-restore veto at the first Apply (editor owners).
