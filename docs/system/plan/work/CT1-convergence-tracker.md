# Candidate gate convergence tracker

Read on 14 Dec 2026 UTC. “New” means a distinct reason the review says a wrong implementation can pass or a correct implementation can fail. Mirrors and duplicate formulations count separately as findings, but are marked as images or duplicates. This is a count of findings in the cited review text, not a claim that the host actually ran. Pixel image/new classifications reuse X70r §1. Unverified execution is marked in the source reports.

## Pixel pair

CV12–CV23 cover PR071 and AE029 together. The hash and verdict pairs below are the exact review endings; per-review finding counts and novelty labels are from X70r §1, with CV file lines providing the local evidence.

| Round | Row | Hash | Reviews and verdicts | Findings counted in these reviews |
|---:|---|---|---|---|
| 1 | PR071 | 662b1913ffc0f1da | CV1 accept; CV2 reject | CV1: 0; CV2: 1 new (CV2:191–192) |
| 1 | AE029 | 6b36db4aa635abf7 | CV1 accept; CV2 reject | CV1: 0; CV2: 1 new (CV2:191–192) |
| 2 | PR071 | faf231b6c3efc2aa | CV4 reject | 1 new (CV4:50) |
| 2 | AE029 | b27ea5eeedc46c1a | CV4 reject | 1 new (CV4:51) |
| 3 | PR071 | c30fcedf9c8d9ff7 | CV5, CV6 reject | 1 new across the round: draw admission; both reviews reject (CV5:132, CV6:151) |
| 3 | AE029 | b8ef3828534c7cb1 | CV5, CV6 reject | 1 new across the round: draw admission; both reviews reject (CV5:133, CV6:152) |
| 4 | PR071 | 3b207cb1d7e2e9d1 | CV7, CV8 reject | 1 new: entry-plane witness (CV7:140, CV8:62) |
| 4 | AE029 | b21247b945ff9a0e | CV7, CV8 reject | 1 new: entry-plane witness (CV7:141, CV8:63) |
| 5 | PR071 | da69cf6136864e80 | CV10 reject | 2 new: direction-blind edge repaint and half-precision/bright-pass gap (CV10:7,40,131) |
| 5 | AE029 | 7bf3958da60c03da | CV10 reject | 1 new: direction-blind edge repaint (CV10:7,132) |
| 6 | PR071 | 8c32ab4b07ba99cc | CV9, CV11 reject | 2 new in CV9; CV11 adds 1 shared out-of-range-input finding (CV9:144, CV11:49–50,150) |
| 6 | AE029 | ff6034b78c9d4766 | CV9, CV11 reject | 2 new in CV9; CV11 adds the shared out-of-range-input finding (CV9:145, CV11:49–50,151) |
| 7 | PR071 | 65859fdeee1b5a42 | CV12, CV13 reject | CV12: 2 new; CV13: 2 counted findings, one an image of CV12’s endpoint issue (CV12:11–15,166; CV13:27–56,144) |
| 7 | AE029 | 7aadbbfcc67f5d3d | CV12, CV13 reject | CV12: 1 new; CV13: 2 counted findings, one duplicate of CV12 writer-floor issue (CV12:19,167; CV13:7–25,43–56,145) |
| 8 | PR071 | dcd0262fe346d2cc | CV14, CV15 reject | CV14: 2 new; CV15: 2 counted, one an image of CV13’s endpoint finding (CV14:13–17,234; CV15:50–67,177) |
| 8 | AE029 | 76e5a5fb9d84a659 | CV14, CV15 reject | CV14: 1 new; CV15: 1 new (CV14:19–27,235; CV15:19–48,178) |
| 9 | PR071 | cdf8ea8d0699b6e3 | CV16, CV17 reject | CV16: 2 (one mirror); CV17: 1 new receipt/plane binding finding (CV16:11–23,171; CV17:5–13,55) |
| 9 | AE029 | 831039c554b7fe4b | CV16, CV17 reject | CV16: 1 image; CV17: 2 counted findings, one new seam case and one feasibility/oracle issue (CV16:11–21,172; CV17:17–23,56) |
| 10 | PR071 | e4cc9784d3425442 | CV18, CV19 reject | CV18: 1 new; CV19: 1 new (CV18:11–17,194; CV19:63–97) |
| 10 | AE029 | 6340a6d39655447b | CV18, CV19 reject | CV18: 1 image; CV19: 1 duplicate seam finding (CV18:37–49,195; CV19:31–45,98) |
| 11 | PR071 | f04a2ee7bcf28a9f | CV20, CV21 reject | CV20: 1 image; CV21: 1 new conversion-oracle finding (CV20:16–18,173; CV21:17–48,121) |
| 11 | AE029 | cca99cf8328988a5 | CV20, CV21 reject | CV20: 1 image; CV21: 2 counted: one image direction gap, one new tie rule (CV20:31–33,174; CV21:52–87,122) |
| 12 | PR071 | e82cbcdaed7ab864 | CV22, CV23 reject | CV22: 1 image with crop interaction; CV23: 1 image family covering other strips (CV22:5–11,158; CV23:26–57,141) |
| 12 | AE029 | 364e9f9bf3450f42 | CV22, CV23 reject | CV22: 1 new tolerance/quantiser interaction; CV23: 2 images (disk tier and next binade) (CV22:24–28,159; CV23:59–88,142) |

### Pixel trend

PR071’s new mechanisms decline overall, but not monotonically: rounds 7–9 add value, compositing and receipt issues; rounds 10–12 shift to strip, crop and conversion coverage. Many later findings are images of earlier ones. AE029 is also uneven: the seam family repeats before later rounds expose writer feasibility, cache tier and conversion cases. The ledger calls the stop condition unmet at rounds 9–12 (LEDGER.md:737,745,752–753); the finite-axis distinctions are X70r §1, lines 9–67.

## Other rows

The row tables list every review file carrying a verdict for that row. Counts are distinct finding statements in that review; where two reviewers found the same fault, it is marked shared and counted once for the round trend. “0 new” means the review confirms earlier coverage or reports no passing wrong implementation. Hash and verdict are verifiable against each cited review’s final line.

| Row | Round | Hash | Reviews; counted new findings |
|---|---:|---|---|
| SC038 | 1 | 3e2e370fb4aaa83b | RB17 reject: 1; RB18 reject: 1 (RB17:11–13,60; RB18:45–78) |
| SC038 | 2 | c43687adfc16cbe6 | RB21 reject: 4; RB22 accept: 0 (RB21:54; RB22:63; LEDGER.md:710) |
| SC038 | 3 | f6278a5547a8a374 | RB27b reject: 1; RB28 accept: 0 (RB27:121; RB28:86; LEDGER.md:728) |
| SC038 | 4 | c6bc4e54bf67e5ae | RB43 accept: 0; RB44 reject: 1 (RB43:41; RB44:77; LEDGER.md:729–730) |
| SC038 | 5 | a0f2cb4d9b7b2ca5 | RB45 reject: 1; RB46 reject: 2; one shared file metadata class (RB45:60; RB46:111; LEDGER.md:732) |
| SC038 | 6 | ad79817586c4d2b6 | RB48, RB49 accept: 0 each (RB48:44; RB49:106; LEDGER.md:735–736) |
| WC002 | 1 | 80af48d69403dabf | RB11, RB12 reject; 11 wrong implementations across the pair, shared count not row-separable in ledger (LEDGER.md:677) |
| WC002 | 2 | 80af48d69403dabf | RB13, RB14 reject: RB13 1 new; RB14 2 counted (one duplicate/fix overlap) (RB13:60–89,237; RB14:13–73,161) |
| WC002 | 3 | 68625c94af828533 | RB15 reject: 2 new; RB16 reject: 3 checker/cache findings (RB15:126–181,301; RB16:18–53,121–124,173) |
| WC002 | 4 | 6fadf82b1c720cc7 | RB25, RB26 reject: 2 new categories in RB25; RB26 confirms (RB25:32–114,233; RB26:186) |
| WC002 | 5 | 9c7ac70b4130b576 | RB37, RB38 reject: 1 new; both findings are fixed witness/oracle statements (RB37:39–83,222; RB38:74, LEDGER.md:734) |
| WC002 | 6 | 8d54c4ba64ff370a | RB58 reject: 1; RB59 accept: 0 (RB58:68; RB59:99) |
| WC002 | 7 | 749be048331b6659 | RB66, RB67 reject: 1 shared U+200B checker finding (RB66:55; RB67:69; LEDGER.md:765,767) |
| DC063 | 1 | 2189aa47b0cc9a6c | RB11, RB12 reject; 11 wrong implementations are shared with WC002 at ledger granularity (LEDGER.md:677) |
| DC063 | 2 | 2189aa47b0cc9a6c | RB13 reject: 4 new; RB14 reject: 2 counted, overlapping oracle/receipt issues (RB13:91–154,238; RB14:29–90,162) |
| DC063 | 3 | d6dbf3fd30465ef7 | RB15 reject: 2 new; RB16 reject: 3 checker/cache findings (RB15:93–180,302; RB16:91–112,124,174) |
| DC063 | 4 | 5dc3418d6756f33f | RB25, RB26 reject: 1 new category in RB25; RB26 confirms (RB25:115–220,234; RB26:187) |
| DC063 | 5 | dd7976186d0733fb | RB37, RB38 reject: 1 new (RB37:84–117,223; RB38:75) |
| DC063 | 6 | 53896155a8ad1fa6 | RB58 reject: 1; RB59 accept: 0 (RB58:69; RB59:100) |
| DC063 | 7 | eba7e47cf1788fcf | RB66, RB67 reject: 0 new; ledger says the round-7 rejection was WC002’s U+200B checker (RB66:56; RB67:70; LEDGER.md:765,767) |
| VC010 | 1 | 72f271a0eabf618f | RB19, RB20 reject: 3 shared/parallel escape classes (RB19:7–44,270; RB20:64; LEDGER.md:717) |
| VC010 | 2 | b25dceb52a0d30ce | RB23, RB24 reject: 2 new escapes; neither overlaps prior round (RB23:64; RB24:41–61; LEDGER.md:719) |
| VC010 | 3 | 8d84b634f61ff3d9 | RB35, RB36 reject: 0 new; fixed witnesses/oracle sentence only (RB35:62; RB36:38–55; LEDGER.md:734) |
| VC010 | 4 | ed1acafae080f10d | RB56 reject: 1; RB57 accept: 0 (RB56:95; RB57:85; LEDGER.md:756–762) |
| VC010 | 5 | acba408cb638692a | RB77 reject: 3 (RB77:9–39,132) |
| PC035 | 1 | 51875d2edb7c58bb | RB29, RB30 reject; count 2 round-level causes, mostly inherited X67 gaps (RB29:49; RB30:5–52; LEDGER.md:725) |
| PC035 | 2 | def0deee96229f14 | RB39 reject: 2; RB40 accept: 0 (RB39:102; RB40:58; LEDGER.md:732,737) |
| PC035 | 3 | 3fec5ccf36d0c9fb | RB60, RB61 reject: 2 shared findings (RB60:62; RB61:65; LEDGER.md:756–757) |
| PC035 | 4 | 7543151c1033c821 | RB75 reject: 2; RB76 accept: 0 (RB75:109; RB76:43; LEDGER.md:765–766) |
| PC035 | 5 | [pending review] | No verdict file counted at this snapshot; LEDGER.md:766 says writer dispatched |
| MN112 | 1 | 830abc3bcf1cc720 | RB31, RB32 reject; count not split in ledger, both reject (RB31:57; RB32:59; LEDGER.md:727) |
| MN112 | 2 | 7c7e194bb258e184 | RB41 reject: 5; RB42 accept: 0 (RB41:9–95; RB42:40; LEDGER.md:732,742) |
| MN112 | 3 | 401d830f1b2cc796 | RB62 reject: 3; RB63 reject: 2, partly overlapping (RB62:54; RB63:48–81; LEDGER.md:770) |
| AC116 | 1 | 559c994cdc1ef01e | RB33 reject: 5 (RB33:99–145,255; LEDGER.md:730) |
| AC116 | 2 | 45e44b06e97b4c23 | RB34 reject: 1; RB47 accept: 0 (RB34:18–66; RB47:51; LEDGER.md:744,748) |
| AC116 | 3 | 95c8649edfbd7d96 | RB64 reject: 1; RB65 accept: 0 (RB64:57; RB65:58; LEDGER.md:759,763) |
| AC116 | 4 | [pending review] | No verdict file counted at this snapshot; writer dispatched (LEDGER.md:764) |
| LC082 | 1 | e7a152ea069ef3cf | RB50 reject: 1; RB51 accept: 0 (RB50:45; RB51:223; LEDGER.md:755) |
| LC082 | 2 | 7d2306302b60d371 | RB71 reject: 1; RB72 accept: 0 (RB71:64; RB72:50; LEDGER.md:769,771) |
| TG174 | 1 | cccb6bbe55ddc9c8 | RB52, RB53 reject: 1 shared Undo finding (RB52:42; RB53:30–40; LEDGER.md:754,758) |
| TG174 | 2 | 4c8fabdc97902290 | RB73 reject: 1; RB74 reject: 1 feasibility/tie finding (RB73:60; RB74:114–153; LEDGER.md:765,769) |
| TG174 | 3 | [pending review] | No verdict file counted at this snapshot; writer dispatched (LEDGER.md:766) |
| FG062 | 1 | 5bcbf5e5ba63c1a3 | RB54 reject: 5; RB55 accept: 0 (RB54:68; RB55:49; LEDGER.md:749–751) |
| FG062 | 2 | 10221cea8a4eb60c | RB68 reject: 1; RB69 accept: 0 (RB68:45; RB69:29–42; LEDGER.md:760,765) |

### Other-row trends

- SC038: counts fall from two early failures to four at round 2, then one or two at rounds 3–5, then zero at the accepted round. Not monotone; the final round has two accepts on one hash.
- WC002: broadly falls after the first densely enumerated round, but remains uneven; rounds 6–7 still surface checker issues. The shared round-1 “11” cannot be allocated per row from the ledger, so the row-specific count is unverified.
- DC063: falls from its early cache and oracle findings to one later warm-state issue, then zero new findings in round 7. The pair’s first-round findings are not separable in the ledger.
- VC010: 3, 2, 0, 1, then 3. Falling through round 4, then rising as the X70 review adds three more cases; no convergence in the observed reviews.
- PC035: 2, 2, 2, then 2; flat in round-level count, though round 3 is shared and round 4 is split. Round 5 pending.
- MN112: count not separately established for round 1; round 2 has five, round 3 has multiple overlapping failures. No verified decline.
- AC116: 5, then 1, then 1; falling then flat. Round 4 pending.
- LC082: one per round, flat.
- TG174: one shared fault, then two distinct issues, rising; round 3 pending.
- FG062: five then one, falling.

## Counting checks and totals

The review files were selected by their exact `Verdict <row>:` endings. The file count is 86 unique review files; those files contain 120 verdict lines because the text-pair reviews each end with verdicts for two rows. Grep reported 19 accept lines. Only SC038 has two accept lines on the same hash (ad79817586c4d2b6), per RB48:44 and RB49:106. The 12 candidate rows are the two pixel rows, SC038, WC002, DC063, PC035, VC010, MN112, AC116, LC082, TG174 and FG062. Rows with at least one accept: 11; rows with two accepts at the same hash: 1; unique review files counted: 86.

11, 1, 86
