# RB190 · MailCraft MA119 round 5 · recomputation

## Scope and identity

I read the MA119 row at `docs/system/plan/work/P19-mailcraft-gates/mailcraft.tsv:84`, the Round 5 section of its committed `report.md`, and the gate manifest. The required command printed `19438bc30d6fa603`, matching the manifest. A diff against `docs/system/plan/joins/mailcraft.tsv` contains one changed line only: MA119; no row IDs changed.

I read MailCraft `crates/model/src/address.rs` at pinned revision `d5f3bbfe5aca` using `git --no-lazy-fetch show`. Its `parse_list` splits commas and semicolons only outside quotes and angle brackets, suppressing quote toggles after a backslash. `parse` strips only the leading quote from the quoted-local-part counterexample, while `is_valid_email` accepts the resulting string. The report's declared uncredited reason for `"pat,b"@zephyr.example` is therefore accurate.

## Probe and reproduced figures

Dependency-free Rust probes ran under `~/.cache/rb190-1213/`, edition 2024, `--offline -j 3`, with `TMPDIR` and the Cargo target there. No app checkout was built. The round-four replay probe source SHA-256 is `4f32ca578286fcfb5c3c5502c91f2c926c214875223e137843d29b841a19abf8`; output SHA-256 is `d6c65afd5fd1cdff02b003fce7feffa4e8f98140945d7a349f7259a85ed20b99`. The round-five case probe source SHA-256 is `a292f9e5f816d11f4c3195ce6033c64bfeac57a79589b1cb123b5c23a583ebd6`; output SHA-256 is `e3a8b14f7bef591b30ca24bfa71083f2f792b18cbd09cf50965ffbe87a945ea4`.

| Check | Independent result |
|---|---|
| K15 `Address::parse_list` cases | 1 entry for p=0,1,2,3,5; 2 for p=4. Outcomes reproduce: Pát greeting for 0–2, Ada greeting for 3, `several` for 4, `missing` for 5. |
| K16 local-part case twins | c=0 `missing`; c=1–5 `several`. The modeled `GCaseMergeHit` changes c=1,2,4 to a greeting; c=3 remains `several` because two target copies remain; c=5 remains `several` because neither entry hits. This matches the report's ablation. |
| K17 PREF examples | j0, j1, j2, j3 and j5 resolve to the listed Kai cards; j4 is `ambiguous`. This follows the row's any-EMAIL matching rule and the report's listed EMAILs. |
| K18 encoded-word-shaped literal text | The two expected greeting strings retain the `=?...?=` text literally, as required by the vCard text policy. |
| K19 cross-compose cache | With the same path and a changed file value, the current read is `New role`; a path-only cached value remains `Old role`. The listed expected first delivery is therefore discriminating. |
| Draw replay | All eight seeds and all eight `words` traces match the report. All eight printed value, fold and expected-output lines reproduce; the V0/V1 lengths and file hashes match the report's replay material. No draw is filtered: admission is stated as none, with constraints constructed into every draw. |
| Round-four spot checks carried forward | K10: 121 rows, 33 missing, 48 ambiguous, 40 greetings. K12: 115 lists. K13: 128 groups, 32 missing, 32 greetings, 64 ambiguous, 224 cards; `match.vcf` is 58,966 bytes with SHA-256 `ac6121daad1f3139485c42d7bcd5fb24058c1d78121501924bed719e4a4ab3da`. K14's ten addresses are all valid under the pinned `is_valid_email`; `alpha.vcf` is 1,139 bytes with SHA-256 `4d503cfb63ca1a2857c8af35dab7222347388d1aa3a7adb93dd86c8247b80c0a`. |

The generator replay uses the report's SplitMix64 step, modulo `below(n)`, word and pick definitions, base seed `0x19132026`, per-draw seed derivation, and ordered calls. The probe prints words for every attempt before the draw values. The eight draws reproduce without mismatch. The report's stated admission rule reads no additional acceptance criterion; all draws are admitted.

## Limits

I checked the printed draw material and selected carried-forward figures, not every one of the 79 guest failures, all 20 file hashes, every round-four enumeration, or the real MailCraft runner and host observations. The K17–K19 probe checks the listed finite outcomes and cache discriminator; it does not execute MailCraft's vCard parser or compose workflow. These are unchecked areas, not observed mismatches.

Verdict MA119: accept 19438bc30d6fa603
