# R05b · REVISE · 7 residual edits

15 December 2026 · second independent paper review, Sol 6.2 Medium, Mac.
Reviewed r5b cd4903269f0af863, r5 035f85da602b618e and R05 b2bf2ecb09344983.
Brief 335546c4730634d9 matched. D04 r2 still governs. L-049, P0, native G, D28-O1 and L-026 stay open.
Kit and editor owners own the A corrections. The leads own the later-phase imports and the guide.

| R05 item | Application in r5b |
|---|---|
| H1 | Literal full grid and impulse at 69, 74; 51 aligns. Cap witness partly applied at 69. |
| H2 | Literal additions at 89, 91, 100. The replacement drops the actual first-read observation; 52, 90–91 need alignment. |
| H3 | Literal at 31; 28 agrees. K:80 diagnostic still offers .9. |
| G2 / G3 | Literal at 37, 45–47 / 58. The G3 claim also needs the actual-reader check in G6. |
| r5:95–100 addition | Literal at 101. Wider EC backing, both FC negatives in both arms, PC fixed revision and hidden words, detached controls. |
| r5:36,208 addition | Literal at 36, 210–211. |
| Later preface | Literal at 118–122, partly implemented at 181–188. Eight summaries omit signed text. |
| Moves | Wire 193, restore/retention 106, taxonomy 194, rights 38, device 195, PC code 1 at 196 and A guide 207–261. X moved at 262–268 but lost the r5:118 index. |

Recount at 125–180 against F:224–225: **21 B and 35 C**, all 56 primary IDs once, none lost.
186 and 197 refer again to A75 and A24–26 respectively. Mark these as cross-references.
No reversible design choice became a durable commitment. The first accepted present remains the sole
irreversible A observation. Keep saved-sigma instructions at D28. They are unnecessary for this preview.

## Exact residual edits

1. **H1, 69.** Replace “Reserve 16N” with “For the dense positive-gain schedule reserve 16N”.
   Replace the final sentence with “For the reservation witness hold every other offer fixed and ample,
   including separately accounted extras. At the listed subtotal minus 1 B refuse before fetch.”
2. **H2/G3, 89–91.** Replace “Until first accepted present all work remains private.” with “Keep all
   Glow output and staging private until first accepted present. Guard any ordinary native upstream
   cache insertion under H1. Count no Glow transfer to a shared cache or closed consumer.”
   Append at 89: “Observe the actual recipient’s first read of the checked storage and view before
   display transforms. Compare those decoded words against the independent expectation, then check
   the registered display cut.” At 90 replace “At terminal decision” with “While the Try is pending”.
   At 91 replace the loss sentence with “On loss fence at once, clear and stop dependents. Before reuse
   or release require both completion of readers and device work and either an ordered clear
   acknowledgement or proven teardown.” At 100 append “Hold a reader across a clear acknowledgement
   and refuse reuse until completion. Inject an early clamp in the actual recipient read where the
   final display clamps to the same code. Reject it even when an observer reread and display agree.”
3. **H3, 31.** Append after the .9 sentence: “For this A threshold failure replace the K:80
   diagnostic with ‘Expected bright threshold 0.8.’”
4. **Later imports, 119, 181–188, 197, 268.** Replace “Each F:191–198 row carries the signed wording
   in full.” with “Each F:191–198 row imports the complete corresponding row of the pinned F text
   verbatim by reference. Its label is an index and the signed wording controls. A75 on the F:196 row
   and A24–26 on the D32 row are cross-references to their primary ballot rows.” Restore the r5:118
   appendix row unchanged. A free metadata probe could otherwise pass the summary at 181 and fail F:191.
5. **Device limit, 70.** Replace the source label with “r2:126–129,134–139; device visits at 195”.
   Append “Charge actual A presentation resources against all applicable host offers. Item 195 retains
   the device-kernel visit limit when that route applies.”
6. **Author guide, 211, 234–235, 242, 258.** Move the saved-sigma sentence to the later guide at 190.
   Use “Blur uses sigma 24 full-grid stored px, or 12 evaluation px at even half, with clear exterior
   and the full denominator. Halo crops to the frozen frame. At zero strength the full grid preserves
   original words and half returns the validated reduction.” At 242 add “Inspect prints the generated
   finish list. For this identical three-editor reference package verify exact, EC255 and PC255 are
   present. The editor still offers only a registered, approved finish.” An exact-only legal artifact
   otherwise follows the guide and fails both integer hosts. At 258 use “Cancel while pending yields
   no picture. After success, dismissing the preview clears the view and leaves that Try settled.
   The document and Undo remain untouched. A changed build starts Off.”
7. **Provenance, 5.** Cite “R05-contract-r5-review.md b2bf2ecb09344983” for the repo bytes.

## Independent recomputation

Let f be nearest-even binary32; fold_f adds from +0 in ascending offset order, rounding after each add.
z=f(f(1)×24)=24; r=ceil(f(3z))=72; b=f(f(2z)z)=1152; w[i]=f(exp(f(−f(i²)/b))).
D=fold_f(w[−72]…w[72])=60.00752258300781 (0x427007b4).
q[0]=f(1/D)=0.016664577648043633; q[1]=f(f(exp(f(−1/1152)))/D)=0.016650117933750153.
At (80,80) on clear the unit-strength off-view impulse gives f(q[1]×q[0])=0.0002774671884253621,
or 0x39917904, in RGBA. The centre term f(q[0]²)=0.0002777081390377134.
f(4/5)=13,421,773/2²⁴=0.800000011920929, or 0x3f4ccccd.
Half z=f(f(1/2)×24)=12; r=36; k=2r+1=73; same fold yields D=30.008975982666016 (0x41f01262).
H=fold_f(q) and V=fold_f(f(q×H)) give full 0x3f800001 / 0x3f800002, half 0x3f800001 / 0x3f800001.
N=3840×2160; M=1920×1080; P=16M. Half subtotal 16N+P+2P+4(k+1)
=132,710,400+3×33,177,600+296=232,243,496 B before extras.

Pinned source evidence: EC 212e73e0a0af crates/render/src/pipeline.rs:795–807 rebases around effects.
FC 9a5b06ca4b9f crates/render/src/lib.rs:615–653,714–718 has a scaled request and a region early return.
PC f488dbacd4bb crates/engine-core/src/cmd/color_cmds.rs:508–523 falls back, and
crates/plugins/src/apply.rs:194–217 repairs and remixes. No installed or timing evidence.
