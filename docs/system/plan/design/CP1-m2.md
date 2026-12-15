# CP1 milestone 2 · Offset box blur and the first three eliminated moves

2026-12-15 · Proposed host-only graph. Start with a 16 stored-pixel radius, transparent exterior,
33×33 fixed denominator, immutable original extent E and one output writer. Glow already has a
neighbourhood, so merely switching to box arithmetic does not expand the authority. Use a stronger
second case. Request an output rectangle E inflated by 16, clipped to the approved destination;
bright on an outer pixel must actually paint into the allowed apron. This is a new offer beyond
first-picture fixed extent. Keep read and write domains distinct and expose E and the output rectangle.
Outside E is clear even when the adjacent canvas has unrelated pixels. Locks still apply.

- Change the bind, dimensions, admission and finish rows. Read E, derive dependency windows backward
  from each output interior and freeze the produced extent before allocating. X needs expanded width and
  original rows. Y reads those intermediates and writes expanded height. No threshold/light rows.
  Same input conversion on E. Same return recipe on the produced region. EC stores the signed layer offset
  in placement, FC needs qualified Motion support for origin/extent or refuses, PC needs a qualified
  same-layer canvas-bounded patch and rejects changed alpha under transparency lock. No unrelated layer reads.
- 1920×1080 RGBA32F becomes 1952×1112, 34,729,984 B (+1,552,384). 4000×3000 would become 4032×3032,
  195,600,384 B (+3,600,384) if destination admits it. A same-size PC canvas clips the apron; use a larger
  canvas or a smaller offset layer for the positive witness. Do not materialize a transparent padded input.
- Radius-16 output tiles 256² on the original grid would request (W+32×nx)(H+32×ny) padded sample slots.
  This is extra traffic, not a second permission. Charge 16 B per float slot if it is materialized,
  repeated real reads, horizontal halo dependencies and concurrent live scratch separately. Use virtual
  clear exterior and bounded rolling scratch only if the independent sample oracle still matches.
- Small witness: one associated white impulse at a layer corner, interior tile cut through adjacent
  samples, coloured neighbour outside E. A point in the apron 16 away on one axis has 1/1089 in every
  RGBA channel before finish; at 17 it is clear. Repeat with a smaller offset layer, PAR 2:1 where available,
  and tile origins shifted. Crop at the destination, cancel before last completion, confirm a fresh attempt
  writes all areas once. Reject writes on old stamps or a locked alpha change even if U8 rounds it away.
  Edge repeat, clipped denominator, halo omission, wrong origin and writing from the composited canvas fail.

First three moves to target, all host rules with runtime receipts:
1. Immutable source plus virtual clear exterior removes whole-plane pad copy; EC radius-24 control moves
   33,177,600 B into physical padding. Observe no padded-plane handle, exact corner impulse and cropped Glow.
2. The completing producer lends a private immutable FC/EC output by ownership through guarded consumer
   hand-off. Removes one 33,177,600 B copy if an owned result is currently materialized again.
   Prove one backing id through transfer and zero alias writes, then revoke after a cache hit.
3. PC fills every word in new native tiles directly, including original unchanged and off-rectangle words
   where applicable, then adopts the private set once. A complete changed dense grid avoids seeding
   50,331,648 B. Trace zero full-tile seed clones, test hidden red, edge padding, Undo and cancelled adoption.
   Charge any selective original-word reads/writes. Sparse or partly edited tiles can require copying.
