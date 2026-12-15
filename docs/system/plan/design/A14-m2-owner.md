# A14 M2 · Owner sheet · 15 December 2026

The seven V05 rows from V06:51–55,58,66,69–71. Numbers refer to VR1/VR1-final.md.
The last two rows share a technical recommendation. Neither lead has approved the product tradeoff.

| Source | Question | Opus | Astra | Blocks | Reversible later? |
|---|---|---|---|---|---|
| 162 · PSD | Should PhotoCraft export plugin layers to Photoshop as fixed pixels? | Bake with a plain origin note. Reopening gives no plugin rights. | Refuse affected exports, even with effects bypassed. | Affected PSD export | Can add later. A baked file loses editability. |
| 192 · PC 8 / S5 | Should soft selection edges match PhotoCraft’s built-in filters or the shared linear blend? | Match built-ins. | Blend once in linear light with opacity included. | Selection Apply and saved recipe | Only with a new recipe. Existing images could change. |
| 206 · PC 9 | When should PhotoCraft check everything inside a nested layer? | Check when using its pixels. | Check before showing them and again at use. | Nested preview timing and open cost | Yes for future displays. Already shown pixels cannot be recalled. |
| 220 · PC 10 | With no outer filter, what appears while the nested picture is unverified? | Show the cached picture normally. | Show a placeholder until verified. | Empty outer stack display | Yes for future displays only. |
| 234 · PC 13 | May PhotoCraft flatten or pass through layers whose plugin dependencies are unknown? | Restrict only known plugin placements. | Allow fallback only when the whole layer tree is proved plugin-free. | Rasterize and pass-through compatibility | Future policy can change. Saved flattening can lose data. |
| 280 · FC | May FilmCraft disable GPU export throughout projects containing a plugin, even in an inactive sequence? | Offer software H.264 and measure the slowdown. | Hold unsafe routes across the session. Offer software H.264 pending owner acceptance. | FilmCraft launch export scope | Yes after GPU output passes the same checks. |
| 366 · REL | Should compiled plugins get a separately signed process, extra app permissions, or wait? | Use the interpreter for first proof. Measure compiled options before choosing. | Keep compiled execution off pending measurements and owner approval. | Compiled interactive execution and signing | Can add later. Changing shipped permissions requires a new signed build. |

PC 9 decides when the check runs. PC 10 decides what is visible while it is pending.
V06:41 also refers AM1 V1 outside these seven. Both abstain on support duration.
