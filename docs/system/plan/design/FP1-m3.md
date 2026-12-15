## Native changes by editor owner

Observed seams below use repo-relative paths under crates/ at the named pin. Rows are proposed work units.
Rollback first fences new requests, drains leases and discards private state. Retain originals and isolate
new saves. Re-enable native-only behavior on clean documents. Never send an affected file through a blind reader.

### EC · plugins-effectcraft 212e73e0a0af

|ID and observed seam|Change and prerequisite|Rollback|Pass only if|
|---|---|---|---|
|A E1 render/src/pipeline.rs:795–806|After EC.G, bind source frame before padding, comp below for adjustments, independent of effect bounds|Detach adapter, native rebase|Smaller layer crops Halo at source, adjustment at comp edge|
|A E2 project/src/settings.rs:235–240,254–269, render/src/pipeline.rs:948–967, raster/src/lib.rs:45–53|E1 plus approved unmanaged Bpc8, linearize and blend off. Show Working Gamma 2.2 and stored value if different. Explicit sRGB D65, unassociate/decode/reassociate, EC255 encoded associated finish once, alpha rounded first, RGB capped. Skip legacy GPU and second quantizer|Restore native stack for native effects|Effective gamma change stales. Unmatched 2.4 blocks. Next read sees finished words|
|C E3 engine/src/cmd/effect.rs:11–32, engine/src/history.rs:4–12|After carrier proof bind exact build and strength to a native group with independent occurrence and one snapshot|Disable inserts, preserve inert groups|Duplicate changes independently, undo and reopen restore the right pin|
|C E4 export/src/encode.rs:424–425 → export/src/pipeline.rs:1006–1024 → export/src/out.rs:26|P0 native sentinel first. File::create truncates and cleanup may unlink. Stage privately from open through cleanup. P5 kit needs guarded switch|Disable affected writer, keep seeded original, never restore destructive open for kit|Cancel after staging keeps old bytes, commit first exposes one complete movie|

### FC · plugins-filmcraft 9a5b06ca4b9f

|ID and observed seam|Change and prerequisite|Rollback|Pass only if|
|---|---|---|---|
|A F1 render/src/lib.rs:615–617,648–681|After FC.G require full CPU fetch on both branches before Motion, observed timestamp and indexed occurrence. Reject proxies|Restore native scaled fetch|Half white/black checker gives .5 before threshold, no bloom. Wrong equal-size frame refuses|
|A F2 color/src/spaces.rs:415–424, render/src/image.rs:1, render/src/mask.rs:189–201|F1 plus plain SDR 709. Return exact associated float, prevent double effect mask. Hold wide/HDR pending registered rounded 2020 pair|Native mask path only|.5 stays .5 pre-display, wide blocks, no second mix|
|C F3 project/src/effect.rs:1–5,30–39,130–145|After typed carrier proof add per-clip occurrence and pin beside native scalar lane. Hold unknown definitions before render/src/lib.rs:673 can skip them|Disable new placements, keep records inert|Older sibling edit preserves pin or writable route stays closed. Missing build never renders clean|

### PC · plugins-photocraft f488dbacd4bb

|ID and observed seam|Change and prerequisite|Rollback|Pass only if|
|---|---|---|---|
|A P1 engine-core/src/cmd/color_cmds.rs:442–453,508–523,976–989,2052–2058, engine-core/src/cmd/adjust_cmds/replace_color_range.rs:111–116|After PC.G add strict session sibling. Untagged RGB/Gray consumes working space, tagged consumes embedded. Validate presence before parse. Refuse malformed, mismatched or failed working lookup by name. Never use free helper. Bind source, digest, format and recipe|Remove Glow resolver, leave native preferences alone|Gray still unsupported. Invalid tag never becomes working sRGB. Tagged twin test below passes|
|A P2 plugins/src/apply.rs:12–16,194–217, doc/src/lib.rs:1200–1211, engine-core/src/cmd/extra_cmds.rs:109–114,141–144|P1 plus qualified built-in sRGB RGB U8 canvas only. Straight decode and associate, then divide, encode and PC255 clip/round without dither. Reject pixels/full lock, hold partial selections. Check transparency before store and after reload. Never repair alpha or remix stored channels|Drop scratch, retain legacy filter path for native edits|One opaque Background stays alpha 255 with position and transparency locked. Both alpha probes below pass|
|C P3 engine-core/src/session/execute.rs:334–340, engine-core/src/cmd/file_cmds/save.rs:315–326|P2 plus reader and save proof. Guard before edit_with history hook. Swap raster, caches and history together. Stage save separately|Disable Apply, native undo or original copy, existing bakes remain pixels|Queued stale Apply adds no dirty or undo state. Accepted edit reopens as one unchanged-size layer|

## One guide fixture FP1-G · G:145–185, H:26–41, A13-m2b-pc-default.md:19–40 corrected by V

|Setup|Action|Required observation|LIMITS.md|
|---|---|---|---|
|Matched embedded and untagged sRGB RGB8 twins, same pixels, warm and cold|Queue Apply, change working RGB to Adobe RGB (1998) compatible without editing|Only untagged goes STALE, no write. Fresh Try blocks by name. Embedded stays valid. Replace tag and stale it too. Invalid tag or broken working lookup blocks on fresh Try|L-046:113, O-012:203|
|Transparency locked, alpha zero, full mask, injected post-mask .001|Try then Apply if reachable|Refuse whole result before store even though .001×255=.255 rounds to zero. No history. Quarter-alpha changing twin also refuses|O-012:203, L-046:113|
|Unlocked straight hidden red 200 at alpha code 0, white impulse 20 px away|Apply positive tail, reopen and reveal native RGB|Alpha ≈.00019624 → code 0, red stays 200. Image reads clear. Separate synthetic code 1→0 finish stores black|O-012:203, L-046:113|

V08-a15-countersign.md:31–40 specifies binary32 exp and left fold of rounded weights −72…72,
D=60.00752258300781 (quoted, independent D28-O1 still open). Compare independent catalogue words
before native returns at equal demand, two tile splits and worker counts, 2:1 PAR and half input.
Reject nonblack associated clear before shortcuts. The .001 injection tests the finish independently.

