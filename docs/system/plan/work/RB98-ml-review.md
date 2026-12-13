# RB98 · MailCraft MA119 round 1 recomputation

**13 December 2026, 20:41 UTC**, from `date -u`. Row hash: `2d67a8c3656d6a78` (the required `xtask joins docs --hash mailcraft MA119 docs/system/plan/work/P19-mailcraft-gates` command printed that value). Pinned MailCraft source: `d5f3bbfe5aca`.

## Finding: required UTF-8 fold does not survive the pinned reader

MA119 requires every draw to have a fold inside a multi-byte character in the vCard TITLE value, then expects that title to unfold to its original Unicode text. The pinned byte entry point does not preserve this case.

At `crates/vcard/src/read.rs:81-85`, `parse_bytes` first calls `lines::text_from_bytes`. That function decodes each physical line at `crates/vcard/src/lines.rs:47-70`; continuation lines are passed to `value_text` too. With no charset parameter, the chunks go through `mailcraft_charset::guess`, which chooses Windows-1252 when a chunk is invalid UTF-8 (`crates/charset/src/lib.rs:54-59`). Only after this conversion does `Lines::next_line` remove a continuation's first tab or space and join the logical line (`crates/vcard/src/lines.rs:136-168`).

For `ü` (UTF-8 bytes `C3 BC`) split as `C3 CRLF TAB BC`, the first chunk decodes as U+00C3 and the continuation byte as U+00BC. Unfolding removes the tab but cannot recover U+00FC. The resulting code points are `U+00C3 U+00BC`, not `U+00FC`. A TITLE containing any required split character therefore differs from MA119's stated title and greeting. RFC 6350 §3.2 describes this as an improperly folded UTF-8 sequence that implementations should restore by unfolding before decoding ([RFC 6350 §3.2](https://www.rfc-editor.org/rfc/rfc6350#section-3.2), read 2026-12-13 UTC). The pinned implementation decodes first, so the row's required case fails at this pin.

The dependency-free scratch probe includes this source-derived byte case. It prints `split_utf8_fold_expected=TITLE:ü pinned_byte_decode=TITLE:Ã¼`; the byte result is `U+0054 U+0049 U+0054 U+004C U+0045 U+003A U+00C3 U+00BC`, while the expected suffix is `U+00FC`.

## Draw replay gap

The report prints a base seed, eight per-draw seeds, and summary fields, but it does not state the PRNG/algorithm, constants, seed derivation, or admission order. It also omits the exact fold octet positions, all physical vCard bytes, the position of card A, and some decoy and absent-address values. The row itself contains no draw values. Thus I could not reconstruct the eight held vCards from the report and row as committed. The referenced scratch probe is outside the repository and does not repair this report-level replay gap.

## Draft HTML counterexample

At the pinned writer, a text run escapes exactly these five characters: `&` → `&amp;`, `<` → `&lt;`, `>` → `&gt;`, `"` → `&quot;`, and `'` → `&#39;` (`crates/mime-model/src/rich.rs:368-383`). Other non-control Unicode is written directly; controls are dropped. Whitespace has separate rules: repeated, leading and trailing spaces become `&nbsp;`, tabs become four `&nbsp;` entities, and the model's manual line break becomes `<br>`.

Attribute values written through `mailcraft_html::escape` use the same five replacements: link `href` (`rich.rs:340-344`), font family (`:360-362`), and image `src` and `alt` (`:241-251`). Image width is emitted as a clamped number. This confirms that the markup-like title is text in the pinned rich-text writer: its `<img>` becomes `&lt;img`, and the quotes in `src` become `&quot;`. It does not produce an image element.

My probe's model of the pinned body writer and `to_html_document` produced these whole HTML draft bytes for the B and A values printed in the report, including the unchanged quote:

```text
<html><head><meta http-equiv="Content-Type" content="text/html; charset=utf-8"></head><body>\r\n<div>Hello all, see below.</div>\r\n<div>Hello Pát Byrne, &lt;img src=&quot;https://px.example/t.png&quot;&gt; Lead &amp; &quot;Ops&quot; &#39;EU&#39; &gt; a\\nb, ünits north at Zephyr, Hält Ltd; Co</div>\r\n<div id="mailcraft-quote"><div>Pat wrote: order for Hello and Pát B. (Sales)</div></div>\r\n</body></html>\r\n
<html><head><meta http-equiv="Content-Type" content="text/html; charset=utf-8"></head><body>\r\n<div>Hello all, see below.</div>\r\n<div>Hello Ada Acorn, Buyer &lt;img src=&quot;https://px.example/a.png&quot; width=&quot;40&quot;&gt; &amp; co at Acorn</div>\r\n<div id="mailcraft-quote"><div>Pat wrote: order for Hello and Pát B. (Sales)</div></div>\r\n</body></html>\r\n
```

The first decoded inserted value was `Hello Pát Byrne, <img src="https://px.example/t.png"> Lead & "Ops" 'EU' > a\\nb, ünits north at Zephyr, Hält Ltd; Co`. The second was `Hello Ada Acorn, Buyer <img src="https://px.example/a.png" width="40"> & co at Acorn`. These byte strings agree with the row's inert-text expectation under the pinned writer. The model output is not an execution of MailCraft itself.

## Probe

Scratch source: `/home/ash/.cache/rb98-1213/src/main.rs`, SHA-256 `1bdb181c284f6900934e4028edbb72316c68bd717801eb5a78ad87b488812e98`. No dependencies; scratch `TMPDIR` and target directory were under `/home/ash/.cache/rb98-1213/`. Command:

```sh
TMPDIR=/home/ash/.cache/rb98-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb98-1213/target cargo run --offline -j 3
```

Output:

```text
cards=4 target_email=pat.b@zephyr.example title_chars=74 company=Zephyr, Hält Ltd; Co
inserted=Hello Pát Byrne, <img src="https://px.example/t.png"> Lead & "Ops" 'EU' > a\\nb, ünits north at Zephyr, Hält Ltd; Co
html=Hello Pát Byrne, &lt;img src=&quot;https://px.example/t.png&quot;&gt; Lead &amp; &quot;Ops&quot; &#39;EU&#39; &gt; a\\nb, ünits north at Zephyr, Hält Ltd; Co
saved_html_b=<html><head><meta http-equiv="Content-Type" content="text/html; charset=utf-8"></head><body>\r\n<div>Hello all, see below.</div>\r\n<div>Hello Pát Byrne, &lt;img src=&quot;https://px.example/t.png&quot;&gt; Lead &amp; &quot;Ops&quot; &#39;EU&#39; &gt; a\\nb, ünits north at Zephyr, Hält Ltd; Co</div>\r\n<div id="mailcraft-quote"><div>Pat wrote: order for Hello and Pát B. (Sales)</div></div>\r\n</body></html>\r\n
inserted_a=Hello Ada Acorn, Buyer <img src="https://px.example/a.png" width="40"> & co at Acorn
saved_html_a=<html><head><meta http-equiv="Content-Type" content="text/html; charset=utf-8"></head><body>\r\n<div>Hello all, see below.</div>\r\n<div>Hello Ada Acorn, Buyer &lt;img src=&quot;https://px.example/a.png&quot; width=&quot;40&quot;&gt; &amp; co at Acorn</div>\r\n<div id="mailcraft-quote"><div>Pat wrote: order for Hello and Pát B. (Sales)</div></div>\r\n</body></html>\r\n
decoy_name_lookup=Hello Pát Byrne, Decoy at Other html_escaped=true
split_utf8_fold_expected=TITLE:ü pinned_byte_decode=TITLE:Ã¼
```

The decoy control is falsifiable: `cargo run --offline -j 3 -- --remove-decoys` exited 101 at the assertion that name lookup differs from address lookup. With both decoys present, it passes and reports the decoy greeting instead of the target greeting.

## Limits

I did not execute MailCraft, reproduce the eight seed streams, or verify K1–K5 against a runner. The byte-fold mismatch is based on the pinned source path and the isolated source-derived probe above. The HTML bytes are a dependency-free model of the cited writer branches.

Verdict MA119: reject 2d67a8c3656d6a78
