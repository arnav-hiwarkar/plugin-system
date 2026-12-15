# RV-CP1 m2 · 2026-12-15 · independent arithmetic on CP1-final 8bb15c31d545c1f3
All byte figures reproduce under the specified schedule. Destination bytes, excluding hardware traffic.
P=16WH and U=4WH. At 1920×1080 P=33,177,600 and U=8,294,400. At 4000×3000 P=192,000,000 and U=48,000,000.

## L87–108, full fresh evaluation
- EC pad ceil(24×1.5)+2=38. Ppad=16×1996×1156=36,918,016.
  Δ=−(16×1920×1080+36,918,016)=−70,095,616. One padded quantization → decode and finish, Δ+1 sweep.
- FC Δ=−(1 highlight+3 parts+3×2 transposes+3×2×3 row sweeps)×33,177,600=−928,972,800.
  Subtotals −331,776,000 and −597,196,800. No representation sweep added. Threshold scalar conditional.
- PC x=ceil(W/256), y=ceil(H/256). Independently summed partial tiles w,h with min(256,remaining).
  Rows sum 16(w+12)(h+12) over all tiles. Border sums 16(w+14)(h+14) once per crossing tile.
  Equivalent border formula subtracts interior full 270² windows. COW counts entire existing backing.
  12 MP grid 16×12=192. Border 192−14×10=52.
  Rows=16(4000+12×16)(3000+12×12)=210,874,368.
  Border=16[(4000+14×16)(3000+14×12)−140×270²]=50,810,112.
  Seed=192×256²×4=50,331,648. Δ=−(210,874,368+50,810,112+50,331,648)=−312,016,128.
  1080p grid 8×5=40. Border 40−6×3=22.
  Rows=16(1920+12×8)(1080+12×5)=36,771,840.
  Border=16[(1920+14×8)(1080+14×5)−18×270²]=16,393,600.
  Seed=40×256²×4=10,485,760. Δ=−(36,771,840+16,393,600+10,485,760)=−63,651,200.
  Normalize, associate, divide, store → two fused conversions, Δ=2−4=−2. Different sample counts.
  Locked repair L82–83 per read=192×256²×16=201,326,592, rewrite=192×256²×4=50,331,648.
- Preview and committed miss double EC/FC to −140,191,232 and −1,857,945,600 respectively.
  PC ready reuse Δ=−2×312,016,128=−624,032,256 and 2−2×4=−6 conversion sweeps.
  Assumes no selective preservation traffic in the subtotal. Equal full uploads Δ=U−U=0, waits 0−0.
  Hypothetical 4P=4×33,177,600=132,710,400 or 4×192,000,000=768,000,000, outside this graph.

## L110–127 and CP1-m2
- Unit impulse denominator (2×16+1)²=1089. At 17 test inside writer beyond support or check absence of write.
- Grown 1080p=16×1952×1112=34,729,984. Increment=34,729,984−33,177,600=1,552,384.
- Grown 12 MP=16×4032×3032=195,600,384. Increment=195,600,384−192,000,000=3,600,384.
- Materialized tile slots above original=16[(1920+32×8)(1080+32×5)−1920×1080]=9,994,240.
- Likewise 16[(4000+32×16)(3000+32×12)−4000×3000]=52,297,728.
- These exclude concurrent X storage, original, finish and staging. Growth assumes no clipping.
