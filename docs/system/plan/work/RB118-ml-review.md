# RB118 · MA119 independent recomputation

## Scope and result

I read the MA119 row before the writer report, then wrote and ran a dependency-free Rust probe under `~/.cache/rb118-1213/`. It is saved at `src/main.rs`; its SHA-256 is `c1125725f733f0fdbb77cf61c80eee00b4434c503b24e59eaeabd1189f29b0e5`. It ran with Rust edition 2024, offline, `-j 3`, and both `TMPDIR` and Cargo target under that cache. The command was:

```text
TMPDIR=/home/ash/.cache/rb118-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb118-1213/target cargo run --manifest-path /home/ash/.cache/rb118-1213/Cargo.toml -j 3 --offline
```

Its output is `~/.cache/rb118-1213/run.txt`, SHA-256 `214d2e424f447f93d84583675e58e2dc1fd5b9501f81c3370789cba54f6f91c3`. The report's study hash command prints `8778da42bba353bd` for MA119.

I found no mismatch in the figures checked. The writer report's probe is explicitly a paper model of the pinned host, and the required runner observations are not available yet; I treat those as limits, not evidence against the row.

## K6 · 32 address combinations

The row defines bit 0 as local-part case swap, bit 1 as domain case, bit 2 as EMAIL position, bit 3 as group prefix, and bit 4 as a duplicate mailbox. It is the full product `k = 0..31`. Under the stated match rule, the result for every combination is:

- **Missing:** every odd `k` (bit 0 is set), including combinations that also have the duplicate bit.
- **Ambiguous:** `16, 18, 20, 22, 24, 26, 28, 30` (bit 0 clear and bit 4 set).
- **One match and accept:** `0, 2, 4, 6, 8, 10, 12, 14` (both bits clear). The other three axes do not change the matching result.

This reproduces the row's stated precedence: exact local part first; if it matches, exactly one card accepts and two matching cards refuse as ambiguous. The report's examples agree: k=0 accepts Tess0 Lund, k=30 refuses ambiguous, and k=31 refuses missing. My probe printed `K6 full address product: 32/32 combinations`.

## K7 · byte witness and values

The report's Card W bytes reproduce the witness. In escaped byte notation, its complete record is:

```text
BEGIN:VCARD\r\nVERSION:4.0\r\nFN:W\xC3\r\n\t\xA9n \xC3\x98y\r\nTITLE:\xC3\r\n \xBC-\xE4\r\n \xB8\xAD-\xF0\r\n \x9F\x98\x80-a\r\n b-\\\r\n \\-\\\r\n n-\\\r\n N-\\\r\n ,-\\\r\n ;-\xC3\r\n\t\xBC-\xE4\r\n\t\xB8\xAD-\xF0\r\n\t\x9F\x98\x80-a\r\n\tb-\\\r\n\t\\-\\\r\n\tn-\\\r\n\tN-\\\r\n\t,-\\\r\n\t;-\r\nORG:W\\\r\n ,x\\\r\n\t;y;Unit\r\nEMAIL;TYPE=work:wen.w@wit.example\r\nEND:VCARD\r\n
```

The title's continuation offsets in the unfolded physical line are `7S, 10S, 14S, 19S, 22S, 25S, 28S, 31S, 34S, 37T, 40T, 44T, 49T, 52T, 55T, 58T, 61T, 64T` (`S` = space, `T` = tab). They are nine piece splits under each fold character. The ORG continuation offsets are `6S, 9T`.

Unfolding bytes before UTF-8 decoding gives FN `Wén Øy`. Its first differing value under the pinned-reader order is the FN: decoding each physical line first makes the split `é` read as `Ã©`, so the value starts `WÃ©n` instead of `Wén`. This is the requested counterexample to physical-line decode before unfolding.

The unfolded TITLE, after vCard unescaping, is `ü-中-😀-ab-\\-\n-\n-,-;-ü-中-😀-ab-\\-\n-\n-,-;-`, with each `\n` and `\N` becoming a newline, `\\` becoming a backslash, `\,` a comma, and `\;` a semicolon. The unfolded ORG text is `ORG:W\\,x\\;y;Unit`; its company is `W,x;y` and its unit is `Unit`. EMAIL is `wen.w@wit.example`. The witness therefore covers 2-, 3- and 4-byte UTF-8, an ASCII pair, both fold characters and each listed escape.

The probe's falsifiable comparison passes with byte unfolding and fails with its split-escape/physical-line mutant. Its output includes `K7 present: mismatch detected` and identifies the split-escape TITLE mismatch. The no-K7 counterfactual has no assertion over this witness, so that fault passes the remaining modeled checks, consistent with the report's measured K7 ablation.

## Frozen quote for fixture F

The row fixes the quote's original text before guest execution as `Pat wrote: order for Hello and Pát B. (Sales)`. The writer report uses the same quote construction: `"Pat wrote: order for Hello and " + To display name` (`report.md:248-249`). My probe prints that exact string as the frozen fixture quote. The report compares each saved HTML and text part against the pinned writers with this fixture quote, rather than taking a quote from guest output (`report.md:34-38, 65-82`).

My probe's expected inserted greeting is `Pát Byrne, <img src="https://px.example/t.png"> Lead & "Ops" 'EU' > a\\nb, ünits north at Zephyr, Hält Ltd; Co`; its newline is normalized to one space in the inserted run. Card A's expected greeting is `Ada Acorn, Buyer <img src="https://px.example/a.png" width="40"> & co at Acorn` (`~/.cache/rb118-1213/run.txt`, `expect_b` and `expect_a`).

## Two held draws and replay

The reported generator is SplitMix64: `s += 0x9e3779b97f4a7c15`; then `(z ^ z>>30) * 0xbf58476d1ce4e5b9`, `(z ^ z>>27) * 0x94d049bb133111eb`, and output `z ^ z>>31`, all wrapping at 64 bits. `below(n)` is output modulo n, `word(n)` draws n lowercase letters with `below(26)`, and `pick` uses `below(list.len())`. Its character lists are `á é ø ß Ж 中 — ñ` and `😀 𝔘 🜁`. Base seed `0x19132026` produces draw seeds as outputs 0–7, each then used as the start of its own generator. The per-draw calls are: given=`Pat`+word(2), family=word(5); B email then A email; target B host word(5), path word(4), title pieces word(3), picked non-ASCII, host/path text, word(4), word(3), word(2), word(6), word(5), then FN suffix picks, company word(4)+pick+word(3)+word(2), unit word(5); stale B0 by that target recipe; A name word(4)+word(5), title word(5)+host word(5)+word(4), company word(6), unit word(3); decoy-before email then A recipe with B name; decoy-after email then A recipe with B name; V0 position and serialization; V1 position and serialization; mixed-case B domain then A domain; absent address. Each `to_*` chooses one forced lowercase domain-letter index, then draws `below(2)` for each other letter in order. Serialization escapes backslash, comma, semicolon and newline as shown in `report.md:251-260`; the target title's property/ALTID draws and byte-fold algorithm are in `report.md:253-260`. There is no admission filtering (`report.md:221-263`).

My independent probe recomputed the eight seed outputs, all matching the report:

```text
0xfdd94e74aebb26e5 0xe6a51aacca7e9fc8 0xd1d4dec504aa0e9c 0x201170d9bd185494
0x4c0bb386b9c0e940 0x541c38b36dde34cf 0xbc7c58be36e909b4 0x9e47f91a509fe28b
```

I independently reimplemented the printed generator and call order in my Rust probe, then regenerated these two V0/V1 pairs. Every printed value for each checked draw is reproduced below; Rust debug notation is retained (`\\n` is literal backslash+n and the line break inside each title is LF).

```text
draw 0: seed=0xfdd94e74aebb26e5 | fn_b=Patai gafiné😀 | title_b="hluß <img src=\"https://dllyf.example/gejz.png\"> hcle & \"aew\" 'st' > a\\nb, hybumr\nvjskt" | company_b=ugjoß, faz Ltd; ui | unit_b=sudeq | email_b=odf.b@egsthe.example | title_b0="tohø <img src=\"https://kggfk.example/oasr.png\"> kvyf & \"xhu\" 'ly' > a\\nb, krykku\nycvgz" | fn_b0=Patai gafin中🜁 | company_b0=weqgø, eoz Ltd; mu | fn_a=rhtk ugbkd | title_a="okarj <img src=\"https://ftxhh.example/a.png\" width=\"40\"> kocd" | company_a=qipeyt | unit_a=nst | email_a=bjx.a@xyiasf.example | decoy_before=rby.x@ibjbum.example title="nnvxq <img src=\"https://ajwon.example/a.png\" width=\"40\"> vtqt" company=chxmza unit=jvz | decoy_after=pan.y@pnusiy.example title="behpn <img src=\"https://kwapd.example/a.png\" width=\"40\"> ihim" company=kqvytv unit=try | to_b=odf.b@EGstHE.ExaMple | to_b_name=Patai B. (Sales) | to_a=bjx.a@XYIASF.ExAMPlE | absent=tap.z@srnniq.example | V0: card A at index 1 of 0..3; V1: card A at index 3 of 0..3 | v0_len=798 v1_len=797
V0 folds: Title@[34T,64S]; V1 folds: title@[34T,84S]
expect_b="Patai gafiné😀, hluß <img src=\"https://dllyf.example/gejz.png\"> hcle & \"aew\" 'st' > a\\nb, hybumr vjskt at ugjoß, faz Ltd; ui"
expect_a="rhtk ugbkd, okarj <img src=\"https://ftxhh.example/a.png\" width=\"40\"> kocd at qipeyt"
SHA-256 V0 eecedecbf6afc609def57b942b8996350dcb599ccd29e137a19716c0988bb3b2
SHA-256 V1 670092c04994472f63ace1e65fb679bf6ccc67126f0b60f36be842e57a67dddc

draw 1: seed=0xe6a51aacca7e9fc8 | fn_b=Patyq vcvgbß😀 | title_b="zwyñ <img src=\"https://tjvdb.example/upkx.png\"> krvm & \"fgs\" 'xq' > a\\nb, snvgab\nngyvo" | company_b=iutd—, hfe Ltd; ue | unit_b=ucmbx | email_b=ukl.b@pjvqyp.example | title_b0="wpfß <img src=\"https://dgufx.example/joto.png\"> qasc & \"ooz\" 'tt' > a\\nb, ucivok\nefshk" | fn_b0=Patyq vcvgb—𝔘 | company_b0=wffaá, vcc Ltd; th | fn_a=ickp zzmuh | title_a="iaytd <img src=\"https://nayoj.example/a.png\" width=\"40\"> hvfv" | company_a=odywvr | unit_a=zox | email_a=brt.a@llpxbh.example | decoy_before=nve.x@umdsgh.example title="slbxf <img src=\"https://dvawm.example/a.png\" width=\"40\"> bvbq" company=niakhb unit=ums | decoy_after=bal.y@jdhtbf.example title="qjirz <img src=\"https://affhn.example/a.png\" width=\"40\"> bjvx" company=milxxm unit=oax | to_b=ukl.b@PjVqyp.ExAMPLe | to_b_name=Patyq B. (Sales) | to_a=brt.a@LlpxBH.eXAMPlE | absent=saw.z@jdnkim.example | V0: card A at index 3 of 0..3; V1: card A at index 0 of 0..3 | v0_len=798 v1_len=798
V0 folds: TiTlE@[34T,82T]; V1 folds: TiTlE@[34T,58T]
expect_b="Patyq vcvgbß😀, zwyñ <img src=\"https://tjvdb.example/upkx.png\"> krvm & \"fgs\" 'xq' > a\\nb, snvgab ngyvo at iutd—, hfe Ltd; ue"
expect_a="ickp zzmuh, iaytd <img src=\"https://nayoj.example/a.png\" width=\"40\"> hvfv at odywvr"
SHA-256 V0 3266c2a6d231d23c3f1f3766ff3276743907fe4c2fef9ea40ce1fde996f1e675
SHA-256 V1 369095e4929160a434580ab9b6f72771c322d285e03633ed6e2e95a4f6fbe267
```

The four files from my independent replay match the report's file hashes exactly (`report.md:330-343`). They are under `~/.cache/rb118-1213/replayed-own/`. The probe output is `~/.cache/rb118-1213/run.txt`.

## Limits

I did not independently run the full host paper model, enumerate the report's 47 mutant implementations, or regenerate all eight draws. I checked the K6 rule and examples, the full K7 witness shape and decoded values, the frozen fixture quote, the seed derivation, and two draws including every printed value and both file hashes. MailCraft host behavior and the runner observables remain unverified by the report's own account (`report.md:147-150, 360-374`).

Verdict MA119: accept 8778da42bba353bd
