# LD1-CARRIER · 15 December 2026 · First private picture · Design only

## 1. Recommendation [P] · For Fable, Astra and the kit owner
1. Emit a local `.craftpkg` file containing one Stored ZIP member named `craft.v1`.
2. Use one byte representation per logical package, including a fixed ZIP date and no optional metadata.
3. Put identity and the entire closed Glow1 declaration in that member. Give the reader no extraction API.
4. Cap the file at 65,650 bytes and the declaration at 65,536. Require exact consumption of both.
5. Encode the Strength schema as the literal ASCII name `craft.glow.strength.1` in the declaration.
6. Validate framing, identity, every operation header, structure and types, then values in that order.
7. Bind SHA-256 of every file byte to that schema outside the file. Preserve the held bytes through Test.
8. Replay frozen Build inputs at Pack, compare all bytes, then copy the committed Test object unchanged.
9. Inspect and all three editors validate the same format. Match compares both independent fields while Off.
10. Vote only on this ordinary private profile. Strict twin qualification stays HELD.

## 2. Exact proposed addition to G1 [P] · Ordinary private carrier v1
[O] D04-contract-r5c-candidate.md:26–31 incorporates PK-KIT-RECIPE-r2:63–86,287–294 (K below).
[O] ZIP [APPNOTE §§4.3.7, 4.3.12, 4.3.16, 4.4](https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT).
[P] All sizes and offsets count bytes. All integers unsigned little-endian, no padding. Strings are exact ASCII,
no terminator. The suffix is a picker hint only. Accept exactly the concatenation below. Numbers are decimal
unless prefixed by 0x. In the ZIP table every integer is u16 except those marked /32 (u32).
Let D be the sole member, n its length and c its ZIP CRC-32 over D (reflected polynomial 0xedb88320,
initial register 0xffffffff, final XOR 0xffffffff). Z is the common sequence of fields in both headers.

|Region|Ordered fields [P]|
|---|---|
|Z, 26 bytes|10, 0, 0, 0, 0x0021, c/32, n/32, n/32, 8, 0|
|Local, offset 0|0x04034b50/32, Z, ASCII `craft.v1`|
|Data, offset 38|D, 1 ≤ n ≤ 65,536|
|Central, offset 38+n|0x02014b50/32, 10, Z, 0, 0, 0, 0/32, 0/32, ASCII `craft.v1`|
|End, offset 92+n|0x06054b50/32, 0, 0, 1, 1, 54/32, (38+n)/32, 0, then EOF|

[P] One disk, exactly one 8-byte regular member name. No other records, comments, extras, descriptors,
compression or prefix. Bound the read with a fixed 65,650-byte buffer and one overflow probe. Hold one
immutable copy. Derive n from checked file length minus 114. Compare both header templates and the end at
those offsets, including CRC, lengths and counts. Never seek by an unchecked field or scan for signatures.
[P] D is flat. N(x) is u8 length then 1–64 bytes matching ASCII `[A-Za-z0-9_.-]+`. Each name in D uses N.
All unmarked scalars in D are u8. Fixed fields occur once. Last three rows expand the Operations row.

|D region|Encoding [P]|
|---|---|
|Shape and ID|N(Glow1), N(owned ID). Apply ExtensionId::new and reject in_first_party_namespace. Ownership is an author precondition.|
|Package version and pin|Three u32 components major, minor, patch. Render shortest dotted decimal. Then exactly 40 ASCII lowercase hex digits of the full SDK Git revision, with no length. Require an exact supported template pin in the local kit table.|
|Entry and parameter|N(glow), N(S), type 1 (binary32), min 0x00000000/u32, max 0x3f800000/u32, default 0x3f800000/u32. S names the single strength field.|
|Finishes|F:u8 then F bytes. Strictly increasing nonempty subset of 1 exact, 2 EC255, 3 PC255. Reference A has all three.|
|Operations|R:u8 then R records, each N(name), version:u32, L:u32, L raw operand bytes. EOF at end of D. No recursion.|
|Record 1|bright, 1, 6, then 0, 1, 0x3f4ccccd/u32 (original source, white binary32, threshold).|
|Record 2|blur, 1, 6, then 1, 2, 0x41c00000/u32 (bright result, stored pixels binary32, sigma 24 on both axes).|
|Record 3|light, 1, 6, then 0, 2, 3, 0, 4, 1 (original source, spread, slot tag, strength slot, mode tag, Halo).|

[P] Input bytes are fixed wiring checks, never indices for graph traversal. Shape fixes one current same-grid
associated Image in, light result out. No other ports. Float words compare bitwise. The slot carries no live value.
S is exactly `craft.glow.strength.1` (21 bytes, N prefix 0x15). Kit assigns a new suffix and shape for changed
input meaning. The suffix is a positive u32 in shortest decimal. Package version, SDK revision, finish subset,
operation version and ZIP profile are independent of S. No aliases, normalization, nearest version or locale.
[P] First failing step wins. Use checked remaining-length comparisons before each slice. Bound every count
before allocating from it. Retain raw bounded spans until validation, including extras and unrecognized tags.
1. Check file cap, outer framing and integrity, then complete D framing. Check every N, F span (0–255),
   R ≤ 32, L ≤ 65,536 and within remaining bytes, all record boundaries and EOF. Skip operand spans.
   An unframed tail fails here. A well-framed extra operand waits for step 4. No early typed deserialization.
2. Check shape, ID and supported SDK pin, then any expected Build ID, package version, pin and full
   digest. Never feed the pasted expectation into static validation. No expected digest on standalone Inspect.
3. Walk all R headers in file order. For each, require a known literal name first, then version exactly 1.
   Unknown names and unsupported versions stop immediately, even on extra records or at zero gain.
4. Require entry glow, binary32 parameter type, R = 3, exact record order, six bytes per span, fixed wiring
   and operand tags (bright byte 1, blur byte 1, light bytes 2 and 4, zero-based). No other fields.
5. Require S, any expected Build schema equality and exact range/default words, then threshold, sigma,
   strength slot and Halo, then finishes.
   For a wrong threshold use “Expected bright threshold 0.8.” Recheck live finite strength in [0,1] on Try.

[P] No registration, approval, lookup, grants, decode, dispatch, writes or preview during these checks.
The host repeats them on the held object. Seal emits D and the fixed wrapper, then subjects it to the same Read.
Only a successful whole-object check can yield verified bytes and identity. Never accept a caller's detached slice.
[O] VB2-vote-batch-2.md:13–18, VB3-vote-batch-3.md:13–17, E01-r5c-walkthrough-erratum.md:24–40,
CLI:53–88,142–161,186–201 and H:108–152,184–195 govern custody, output and approval.
[P] Compute lowercase hex SHA-256 over [0,114+n), including all ZIP metadata. Keep the digest detached.
Build silently binds the untested object to its capture and tool pin. Test verifies against Build, compares
independent reference words and durably commits that same object, pair and frozen inputs before printing
64 lowercase hex digits, ASCII space, S, LF (87 bytes). Pack under exclusion rechecks grammar through EOF
and re-lowers only frozen inputs with the recorded pin. Missing inputs or unequal declaration or bytes refuse.
Verify a copy of the committed object before atomic publication. Never publish the replay or use live inputs.
Inspect prints CLI:69–72 verbatim with actual fields and ordered subset, UNBOUND, no project state.
For paste accept exactly one pair with at most one terminal LF, no trimming. Parse schema syntax as the above
prefix through the final dot plus a valid decimal suffix, even if unsupported. Compare both fields bytewise.
Malformed or blank input withholds Enable. A well-formed difference is Mismatch. Match grants nothing.

## 3. Data only by construction
[O] Kit paths below start at crates/. ext-core/src/manifest.rs:16–20,43,153–165,205–234 defines
Manifest::parse and validate_files. Kind::Plugin requires plugin.wasm. ext-store/src/unpack.rs:88–134,164
shows unpack_into opening ZIP, calling that parser and writing files. ext-store/src/store.rs:141–163,176–202
shows Store::install_file → install_zip → install_staged, ID/version replacement and automatic enablement.
Store::set_enabled is a separate switch at :236–252.
[P] Call none of those functions. Give ext-store/src/glow.rs a bounded byte input and pure ext-core validation,
no Store, destination, installer callback, loader fallback or enable handle. Return an immutable verified object
or failure. The editor alone creates a fresh Off review after success (H:26–33, Sdk:67–76).
[I] A legacy ZIP fails the sole name/count template. Appending code fails EOF, another member fails framing,
and replacing D with code fails the closed grammar. No field can designate an executable, path or callback.
Even incidental instruction-like bytes have only their prescribed data meaning. No guest, network or extra grant.

## 4. Reversibility and growth
[P] Freeze v1 bytes, limits, comparison, order and meanings for private interoperability across the kit and
EC, FC and PC. Keep storage layout, Rust types, capture encoding, template selection and staging private.
A later carrier uses a distinct first name such as `craft.v2`, its own cap, decoder and explicit member table.
An old reader refuses unknown framing or a higher cap before access. No downgrade by ignoring members.
A new reader retains v1 and its pins unchanged or explicitly refuses unsupported pins. Never rewrite on read.
A new operation meaning needs a new operation version. Wiring, signal or input schema changes need a new shape.
[P] A later table can bind one Wasmtime guest and optional typed assets by unique role, length and digest,
with the declaration first and an exact ordered inventory. Validate before use. Never send them to v1.
Negotiate features separately from digest Match. Require compatible core, wire, kind and port offers, same
feature major and sufficient minor for needs. Absent uses stay off with declared consequences. Check scoped
permissions at use. No guest during negotiation, ambient file access or network. No v2 bytes reserved today.
[O] D04:29,105–106,190,205, D35-common-foundation.md:187–221,239–249, D13b-runtime-permissions-r3.md:265–272
and D28-authoring-ladder-r2.md:20–30 separate the later proposals from A.

## 5. Decisive fixtures [P] · Slice:19–30,113–119, Sdk:119, K:287–294
[P] Smallest three-finish A assumes a fixture-owned `a.a`, version 0.1.0 and a test-only supported pin of
40 ASCII ones in an isolated table. Production uses the actual supported SDK commit. No live pin inferred.
[I] Half-open file offsets give n = 6+4+12+40+5+22+13+4+1+21+19+20 = 167 bytes, total 281.
A legal single-finish subset saves two bytes but cannot complete the three-editor reference walk.

|File interval|Contents [P]|
|---|---|
|0–38|Local header, n = 167, CRC from D, name|
|38–44, 44–48, 48–60, 60–100|Shape, ID, version, pin|
|100–105, 105–127, 127–140|Entry, N(S), type and three words|
|140–144, 144–145|03 01 02 03, then 03|
|145–166, 166–185, 185–205|bright, blur, light with §2 payloads|
|205–259, 259–281|Central record, end pointing to 205, EOF|

[P] Start each row fresh. One logical edit per row. For D mutations regenerate dependent ZIP fields and CRC,
then hash the actual file independently unless testing stale integrity or an explicit expected identity.
Use ordinary Inspect and independent host validation. Require zero access on refusal. Numbers denote §2 steps.

|Single change to A|First refusal|Wrong reader exposed|
|---|---|---|
|Append one zero after end|1 trailing byte|Ignores suffix|
|Local uncompressed length at 22 becomes 65,537|1 bounds|Allocates from header|
|Duplicate sole member with consistent directory|1 count|Last entry wins|
|Replace sole name with `other.v1` in both headers|1 framing|Takes first file|
|Replace entire input with legacy manifest + plugin.wasm ZIP|1 framing|Falls back to install|
|Change ID byte 45 without repairing CRC|1 integrity|Trusts both matching header CRCs|
|Remove final D byte, keep light L = 6|1 truncated operand|Reads into directory|
|Change shape to Glow2|2 unsupported shape|Guesses by entry|
|Change pin to 40 twos outside fixture table|2 identity|Accepts any hex|
|Change blur version at 171 to 0|3 unsupported blur@0|Defaults zero to current|
|Insert fourth framed smear@2 with empty payload, update R|3 unknown smear@2|Checks arity first|
|Swap complete bright and blur records|4 order|Sorts headers|
|Change light base at 199 to 1|4 wiring|Ignores original source|
|Change bright type at 161 to 2|4 type|Treats all numbers alike|
|Change actual schema suffix at 126 to 2|5 schema|Trusts a matching full digest|
|Set threshold at 162 to 0x3f666666|5 expected 0.8|Accepts later .9 recipe|
|Change last finish to 2|5 duplicate finish|Deduplicates|
|Change only pasted suffix to 2 with correct digest|Mismatch while Off|Compares digest alone|

[P] Combine truncation, blur@0, wrong light base and .9 at zero gain. Repair in that order and require
1 → 3 → 4 → 5 → success. Re-encode checked A byte-for-byte, compare independent full hash and S, then
require identical frozen replay and repeated Pack copies. Missing frozen pin refuses despite identical live inputs.
[P] Make valid B by removing PC255 and updating F. Keep ID, version, pin and S. Independently admit B,
verify different bytes and full digest. Substituting B under A's Build record fails step 2 before Test output.
Separately import B Off with no expected digest. A's retained line must give Mismatch even with a local B pass.
B lacks a reference finish, so this tests comparison only where reached. No installed Enable credit by inference.
With independent custody, version-only Y (0.1.1) retains S but must mismatch A. R0 rebuilt from identical
inputs must equal A byte-for-byte and match its independent line while Off. Blank proof still blocks Enable.
Queue Enable after A/A, reimport identical A or edit and restore the proof. Reject the old request at grant.
A path swap after copy leaves held A unchanged. Cancellation before handoff discards late work.
[O] E01:227–240, H:186–192,206–210 and Options:90–118 specify these distinctions.

## 6. Tradeoffs and compatibility
[I] This is the smallest ZIP profile in member count. Ordinary tools can list, extract and CRC-check D.
Inspect supplies semantics. Fixed templates avoid a general ZIP parser, but cost 114 bytes and duplicate
sizes, offsets and CRC. A general ZIP writer's timestamps or attributes can silently spoil canonical replay.
[I] Strongest dissent is a custom magic, version, length, D and checksum. It removes directory agreement,
reduces parser surface and fits this one tiny payload better. It loses ordinary archive inspection and needs
new framing for later members. I favor ZIP for that tooling and the lead's direction (START.md:155).
A text manifest improves casual reading but needs additional duplicate-key, number and canonical spelling rules.
The kit writes all framing. A future owner-approved handoff could carry the independent
pair unchanged. It must still detect a substituted import and cannot use Inspect to supply expected values.
[O] Options:18–36,43–56,160–166 and VB3:15–16 distinguish ordinary acceptance from strict qualification.
[I] Fixed bytes exclude option 1's dates. Option 2's replacement gate stays unadopted. Option 3 can be drafted
but cannot produce distinct valid equal-member twins here. A date change fails step 1. No QA-only exception.
Widening ordinary acceptance needs a separate normative vote. Y and R0 retain only V3-4's limited scope.

## 7. Decision boundary and evidence
[I] No signed contradiction found. D04:3–4 leaves format open. E01:24–40 controls the older walkthrough.
VB3:13–17 keeps replay, independent QA, strict hold, limited fixtures and scoped generation copy intact.
[P] Both leads should vote on §2 as a private bucket-A normative G1 annex with kit concurrence. Leave signed
bytes intact. No replacement gate, public format freeze, distribution, signing, interpreter or installed approval.
O1 paste versus handoff, O2 installed checks and O3 remain open (START.md:141–149). Actual SDK pin and
independent oracle remain kit and QA inputs (H:223–229). This is a design proposal with no delivery credit.
[O] plugins-home f02ca22312b5, docs/system/plan/design, packets under packets/DEV. Kit 7c9c70be34e1,
ext-core/src/id.rs:31–75 and ext-core/src/version.rs:6–11,24–50. Both supplied shasum prefixes match.
[O] observed, [I] inferred, [P] proposed.

|Source key|SHA-256 prefixes|
|---|---|
|D04 / E01 / VB2 / VB3|e461c227e64b79f4 / daa9f3c162b51ecb / d491510046a5bee0 / a6e8f7376e9f3558|
|K = w5 PK-KIT-RECIPE-r2 final per D04:14,18–20|707165d68e72a840|
|Options = PK-GLOW1-FORMAT-OPTIONS-r2 / Slice = DEV-KIT-SLICE|b66c662663cb16f5 / 7b1de68b44217e0c|
|CLI = PK-KIT-CLI-DESIGN-r2 / H = PK-HANDOFF-KIT-CLI-r3 / Sdk = PK-HANDOFF-SDK-GLOW-r3|73191a88be67c013 / 540663296e082aa9 / a9a3585e73bbb984|
