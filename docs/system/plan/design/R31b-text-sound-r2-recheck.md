# R31b · Recheck of the text and sound chapters, revision 2

> **Integrator note (Fable, 15 December 2026).** Task R31b, returned by 08:20 UTC. Independent recheck of [D31
> revision 2](D31-text-type-r2.md) and [D32 revision 2](D32-sound-timed-data-r2.md). Of the twelve earlier breaks:
> eight closed, one open, three closed in words only. It counts 48 text or sound target cases, 7 with a whole-task
> route on paper. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task R31b · pins verified: plugins-effectcraft `212e73e0a0af`, plugins-filmcraft
`9a5b06ca4b9f`, plugins-photocraft `f488dbacd4bb`, plugins-soundcraft `5497ed5a0b3b`, wordcraft
`26fd9123a6e3`; case census at `design/three-editor/medium-ed2af48`.
Sol Medium independent review; source reading and arithmetic only.

## The twelve R31 breaks replayed

“Closed” means the revision determines a disposition for the original failure. “Closed in words only” means the
revision states the required outcome but the route still lacks deciding evidence. All fixtures remain unrun.

| R31 break | Status | Replay against r2 |
|---|---|---|
| B1 · Marks, emoji, common body | Closed in words only | D31 removes substitution, counts whole graphemes for fallback and refuses coloured outlines. Its same-body claim has a concrete adapter route, but no demonstrated shared placed-group output. EC selects the face per scalar at `plugins-effectcraft/crates/text/src/layout.rs:1265`; FC currently paints cues via plain lines at `plugins-filmcraft/crates/captions/src/burn.rs:116` and `:126`. F-D/F-I are the gates. PC's shared body is a fixed pose, even when reveal at zero hides everything. |
| B2 · Edit during a held request | Still open | D31:88–115 fixes first-scalar deletion, fresh paste and the old `Hello` range failure. D31:201–212 gives a stale write strict Conflict and a separate undo checkpoint. Semantic casing replaces the destructive string rewrite by contract, but D31:113–121 leaves scoped contextual mapping and validation unresolved. See the crossing-scope example below. |
| B3 · Reopen with a missing font | Closed | D31:168–175 holds the PC binding and original file pixels pending authorized resolution. EC/FC label substitute faces. Face rights attach to the actual face and intended use at D31:263–279. PC's current pixel preservation and refresh paths are `plugins-photocraft/crates/doc/src/lib.rs:497` and `plugins-photocraft/crates/engine-core/src/cmd/type_cmds.rs:755`. |
| B4 · RTL and vertical order | Closed | D31:146–167 gives logical ordinals, physical inline order, a vertical column progression and atomic tate-chu-yoko, with ties in logical order. F-D still needs to establish parity with native drawing. |
| B5 · Convert to shapes or pixels | Closed | D31:221–241 pins the checked pose, preserves EC's hidden source and keys, retires PC's editable placement on replacement and refuses unrepresentable paint. It specifies logical spans for EC group names. The current glyph-index bug is still visible at `plugins-effectcraft/crates/engine/src/interchange/vector.rs:638` and `:659`. |
| B6 · Undo across typing and plugin apply | Closed | D31:115 and :206–212 restore exact snapshots and split PC typing, successful plugin apply and subsequent typing into separate steps. An equal-text undo still changes live revision. Native PC typing coalescing starts at `plugins-photocraft/crates/engine-core/src/cmd/type_edit_steps.rs:1`; F-F exercises that boundary. |
| C1 · EC limiter drifts against picture | Closed in words only | D32:123–159 puts the 240-frame compensation in the shared EC audio plan and requires F1 before positive-latency wet. Native per-pull history at `plugins-effectcraft/crates/render/src/audio.rs:293` does not supply it. A declaration that disagrees with the DSP still escapes the proposed gate for that package. |
| C2 · Carried state on seek and loop | Closed | D32:71–89 requires exact declared replay, canonical resets and prerender/refusal when the wrap cannot keep up. The old 1.2 s trace still exceeds 168 ms of usable lead. The existing FC cap at `plugins-filmcraft/crates/render/src/mixer.rs:505` cannot silently trim guest history. F2 separates long history from tail. |
| C3 · Rate change | Closed | D32:54–56, :92–97 and :142–145 fence old-rate work, reprepare with new delays and key wet storage by canonical rate. A native FC mixer keys by rate at `plugins-filmcraft/crates/render/src/mixer.rs:929`; native export changes the mix rate at `plugins-filmcraft/crates/export/src/audio_out.rs:66`. D32 explicitly changes the latter for plugin parity. High-rate worker geometry still requires qualification. |
| C4 · Sidechain absent | Closed | D32:178–191 explicitly refuses required external keys or additional buses even for prerender. F9 checks refusal. Later stem evaluation must retain an authorized inaudible key and refuse cycles (D36a §6 F5). |
| C5 · Cue split during translation | Closed | D32:195–222 and D31:248–256 conflict the stale whole ticket even when the left ID survives, preserve markup, and reject 12/15 coverage without mutation. FC native split/merge are at `plugins-filmcraft/crates/edit/src/captions.rs:57` and `:91`. The fresh adoption has one undo step. |
| C6 · Retimed sound drives picture | Closed in words only | D32:239–269 separates source, rendered and mix taps, so a source feature cannot claim the limiter response. At 1 s, a 50% varispeed source tap reads sample 24,000 at 48 kHz. Pitch-kept output has separate support. The EC doubled-remap source/renderer disagreement remains 23,040 versus 46,080 (D13a §Beyond pictures), with refusal pending D24. This resolves the mislabel but supplies no qualified rendered mix route. |

**Count:** 8 closed, 1 still open, 3 closed in words only.

## D31 · Eight edit traces

Brackets delimit one extended grapheme and subscripts are written as `{key}` suffixes. A, B, C and D are old
keys. N1 and higher stand for distinct newly allocated keys. Uniqueness means ownership and freshness, with the
opaque numeric identities left to the allocator. The Unicode segmentation, normalization, casing and bidi
behaviors in these traces are **to verify against the standard**. Assume default extended graphemes, NFD where
specified, default full uppercase for ß and explicit LTR paragraph direction for the paste.

| Trace and input keys | Edit, segmentation and nominations | Result keys, determinism and author expectation |
|---|---|---|
| 1 · `[e U+0323 U+0302]{A}` | Delete only `e` at the start of an isolated text value. The two Extend marks stay together as one leading cluster. Both scalars came from A, so it nominates that cluster. | `[U+0323 U+0302]{A}`. Defined and unique for this splice. The override stays with the marks. Composed appearance may disappear or draw as a standalone mark cluster. |
| 2 · `[RI-U RI-S]{A}` (🇺🇸) | Delete the first regional indicator through a scalar-capable edit. Re-segment the remaining single RI. It is A's surviving contribution. | `[RI-S]{A}`. Defined and unique. An author gets the old override on a lone regional indicator, even though the flag appearance is gone. |
| 3 · `[👨 ZWJ 👩 ZWJ 👧 ZWJ 👦]{A}` | Insert ASCII `x` after 👩 and before the second ZWJ. Pictographic + ZWJ + pictographic joins; Extend/ZWJ attaches to the preceding cluster. The x prevents a pictographic join through the second ZWJ. Fresh segmentation gives `[👨 ZWJ 👩]`, `[x ZWJ]`, `[👧 ZWJ 👦]`. A has surviving scalars in all three and nominates only the first. | `[👨 ZWJ 👩]{A} [x ZWJ]{N1} [👧 ZWJ 👦]{N2}`. Unique once this exact interior splice is admitted. The x cluster contains an old scalar yet starts fresh, as does the right family fragment. A UI restricted to grapheme-boundary carets may refuse the interior edit; D31 leaves admission of the gesture to the native adapter. |
| 4 · `[각 U+AC01]{A}` (one scalar) | NFD emits Hangul `U+1100 U+1161 U+11A8`, each with origin A. The L/V/T sequence forms one extended grapheme. A nominates that single result. | `[ᄀ ᅡ ᆨ]{A}`. Defined and unique for typed NFD with provenance. An animator gets one unit and the same value despite different byte offsets and potentially different shaping. |
| 5 · `[f]{A} [i]{B}` in a font with the fi ligature | Before the edit A leads one draw group, so A's delta paints both. Insert `x` between f and i. The original scalars stay in their respective clusters and nominate those clusters; x has no old origin. | `[f]{A} [x]{N1} [i]{B}`. Defined and unique. In a font with no matching fxi group, B's saved delta now becomes visible independently. Shape grouping is font-specific; the identity outcome is independent of it. |
| 6 · Replace all `a` by `aa` in `[a]{A} [b]{B} [a]{C}` | Freeze matches for A and C at the base. Replace both simultaneously. Each one-to-two literal replacement is fresh, so neither A nor C nominates an output. b retains B. | `[a]{N1} [a]{N2} [b]{B} [a]{N3} [a]{N4}`. Defined and unique. Both overrides retire, including on the first a of each replacement. This can surprise an author who expects literal expansion to behave like ß. A plain rewrite to the same result instead keeps A and C at the identical outer prefix and suffix. |
| 7 · Uppercase `[ß]{A}` | The named full uppercase operation emits `SS` with origin A on both scalars. They segment as separate clusters. A nominates the logical first. | `[S]{A} [S]{N1}`. Defined and unique for the explicit operation and language policy. Only the first S inherits the override; the second enters an ordinal effect as its own unit. A string-only rewrite has no matching outer runs and loses A too. |
| 8 · Paste Hebrew ALEF/BET at the bar in `[A]{A} [space]{B} \| [space]{C} [Z]{D}` | Ignore any identities in the pasted payload. Both incoming letters are standalone. After logical segmentation run bidi in the LTR paragraph. Read visual positions from physical left to right. | Logical keys `A B N1 N2 C D` (N1 ALEF, N2 BET). Visual keys `A B N2 N1 C D` for these spaces and strong letters. Defined and unique with these bidi inputs. An ordinal-based reveal selects ALEF first even though BET sits farther left. Existing overrides stay put. |

A split and merge together exposes a harder surprise. Start with four regional indicators in pairs
`[RI-A RI-B]{A} [RI-C RI-D]{B}`. Delete RI-A. Result segmentation is `[RI-B RI-C] [RI-D]`. Both A and B
nominate the first result. A wins and B retires, so RI-D starts fresh even though it also came from B. This is
unique under the nominate-once rule. Amend the wording “if the unit still contributes text, its key follows”
at D31:108 to state the collision exception directly and test it. RI pairing is **to verify against the standard**.

## D31 · Semantic correspondence at native apply

The proposed host text-edit primitive must produce the output and origin relation together under the captured
ticket. It needs the exact source and operation scope, old grapheme boundaries and keys, pinned Unicode
data and mode, contextual projected scalars, locale resolution, and native style/protection boundaries.
For a cue it also needs the decoded scalar-to-payload map and the editable markup boundaries. The guest chooses
the typed operation and scope. Verification needs a host recomputation or a trusted native result with checked
source and destination coverage, explicit inserted and removed scalars, and revision-bound origin sets.

Case emits output scalars with source origins, including all scalars of an expansion. Normalization threads
origins through decomposition and reordering, and unions them when composing. After segmentation, each old
grapheme nominates one earliest logical result through either surviving scalars or mapped origins, then the
logical-first collision rule applies. Neither case nor NFD can reconstruct general origins from two output
strings. The origin map also has to drive effective styling/markup, or refuse an unrepresentable result
atomically.

One incomplete scope rule matters even if the map is known. Select only U+0049 from `I U+0307` in a Turkish
lowercase edit. The contextual result may require removing the following dot, which is outside the scalar
selection. Likewise, reordering or composing across a range or markup boundary may move an unselected
contributor. Contextual Turkish casing and normalization-boundary behavior are **to verify against the standard**.
D31 needs a defined capture unit, a fixed context boundary, a language precedence for mixed runs, and atomic
refusal for out-of-scope dependent changes. Running the transform on a selected substring changes meaning.
Expanding a partial selection to a grapheme also requires the widened edit authority to have been captured.

| Editor | What exists at the pin |
|---|---|
| EC | `plugins-effectcraft/crates/keyframe/src/text_doc.rs:418` stores a text value and style data. `plugins-effectcraft/crates/engine/src/cmd/text_edit.rs:476` and `:500` have native edit ranges. `plugins-effectcraft/crates/text/src/lib.rs:293` has a display mapping that takes one uppercase scalar. These give raw text, coordinates and splice facts, with no contextual case/NFD origin relation. |
| FC | `plugins-filmcraft/crates/project/src/caption.rs:122` and `:148` give the cue, raw string and plain lines. `plugins-filmcraft/crates/edit/src/captions.rs:57` implements the cue split. `plugins-filmcraft/crates/text/src/layout.rs:342` maps display caps. No full projected cue origin table or authored semantic transform map here. |
| PC | `plugins-photocraft/crates/engine-core/src/cmd/type_cmds.rs:666` finds a scalar prefix/suffix splice and `:673` performs range replacement and style remapping. `plugins-photocraft/crates/text/src/layout/shaping.rs:164` maps caps for rendering with a byte-length guard. No semantic origin map for authored case or NFD. |
| WordCraft | `wordcraft/crates/engine/src/cmd/format.rs:673`, `:677` and `:861` already have scalar offsets, language decisions and per-scalar case strings before grouping, including data sufficient to attribute a simple expansion. At `:776` the command coalesces strings per style run and at `:800` remaps offsets by length. The result is not a persisted grapheme relation, and its selected-context/adjacent-letter handling cannot establish a full Unicode transform. No equivalent normalization provenance was found at the native edit seams reviewed. |

Thus there is reusable partial case data in WordCraft. None of the three target editors currently exposes the
required host case/normalization relation. D36b §3.1 supplies the edit admission shape, not that relation.

## D32 · Six scheduling sessions

Inputs for comparisons, all illustrative. Four stereo tracks, three instances each, all twelve calls counted on
one serial worker. Given processing rates of 48,000 and 96,000 frames/s and blocks of 128, use D32:273–277's
50 µs fixed plus 0.10 µs/frame. Charge 62.8 µs even on short cuts for the examples. Reserve half of each period
for native mix, jitter and fallback. A 128-frame period is 2.667 ms at 48 kHz and 1.333 ms at 96 kHz, with
wet work budgets of 1.333 and 0.667 ms respectively. At either rate twelve calls cost 753.6 µs per block.
Unless specified, assume no extra latency, warm-up, queue, transport, I/O or hand-off time in the compute
estimate. Each sample count is per channel. Prerender waits depend on the admitted horizon and reset anchor.
The chapter sets neither a first-wet horizon nor a parameter-to-audible response bound.

| Session and inputs | What plays and what is rendered | Parameter edit, arithmetic and user feedback |
|---|---|---|
| 1 · Twelve stateful plugins, four tracks, 48 kHz, 128 frames | First-release block functions prerender all affected wet chains for the sealed mix. Until current wet is ready, use aligned dry for the invalid branch, or the prepared mix substitute/silence if it cannot be isolated. Eleven unchanged placements can remain wet only if their sealed dependencies are still exact and separable. A later guest route fits the illustrative steady budget of 21 calls, with no qualification credit. | If all twelve must rerender one second from an exact reset, 375 blocks × 753.6 µs = 282.6 ms of exclusive compute or 565.2 ms at half worker duty. Add queue, prime and hand-off. Show Rendering audio, a marked bypass/mute span while transport continues, then Rendered playback. A continuous control drag can keep every result stale. |
| 2 · Half-second loop, two-second reverb | Assume a 48 kHz, single-insert reverb and the supported loop reset. A current rendition plays repeated reset rounds; 24,000 in-range frames require 187 × 128 plus 64, assuming legal cuts. No previous-round tail crosses the cut. Each round reuses PCM only with identical canonical inputs/events and a fresh hand-off identity. Otherwise render separately or refuse. | Tail declaration alone gives no replay cost. If the profile also requires and can read two seconds of preceding history, one new round costs (750 + 188) × 62.8 µs = 58.9064 ms exclusive, or 117.8128 ms at half duty, plus admission and upload. For a new revision the old wet cannot stand in. The pending/bypass badge does not explain why a user hears the reverb cut at the wrap. If history/cut is illegal, show refusal, no finite wet wait. |
| 3 · Scrub to unrelated positions | If exact approved scrub coverage exists, play its requested snippet. Otherwise the chapter permits refusal or marked dry/silence, with no synchronous guest on a scrub callback. Prerender only an admitted scrub span plus its replay support. FC native scrub mixes directly on the callback at `plugins-filmcraft/crates/ui-egui/src/audio.rs:52`; EC has its own snippet path at `plugins-effectcraft/crates/ui-egui/src/audio.rs:482`. Neither path grants an automatic wet scrub offer. | Assume one plugin, 100 ms snippet and two seconds of legal 48 kHz history. (38 + 750) × 62.8 µs = 49.4864 ms exclusive, 98.9728 ms at half duty. A new position may cancel the demand before it can be wet. A cached eligible hit avoids guest compute. Current spec has no maximum wet scrub wait, and does not select a separate reason for an unsupported scrub versus a cold rendition. |
| 4 · 48→96 kHz processing-rate change | Old 48 kHz PCM is eligible up to the fenced boundary only. At 96 kHz align dry/silence with freshly computed delays, reprepare and rebuild current wet at the new rate. A device-only change with canonical processing still 48 kHz is a different arm and conversion problem. At the new rate 12 × 62.8 µs exceeds the illustrative future live budget of 666.7 µs. | For a simultaneous parameter edit and one new-rate second rendered from reset, 750 × 753.6 µs = 565.2 ms exclusive, or 1.1304 s at half duty, before setup, history and conversion. Unsupported geometry refuses with a reason. The chapter names new wet eligibility and unsupported-rate feedback, but promises no recovery bound for the first-release render. |
| 5 · Wrong declared latency | Suppose a package declares 0 and delays a passthrough impulse by 240 frames at 48 kHz. Host checks can accept finite, correctly shaped samples. Wet playback and bounce can both put the transient 5 ms late against another track and picture; aligned dry uses the declared 0 and switches 5 ms earlier. D32's deadline monitor detects neither. | Two 128-frame calls span frame 240 from frame zero and cost 125.6 µs for one insert on this toy fixture. A normal one-second revision render is 375 × 62.8 µs = 23.55 ms exclusive. It does not fix or reveal the lie. A false Rendered playback success is possible. A known violation needs closed wet publication, a delay-contract diagnostic and failure of required-wet bounce. |
| 6 · Export while playing | Exact eligible canonical PCM can be reused. Otherwise start an independent offline instance with a sealed export revision and its own events, resources and acceptance. Playback stays on its own snapshot and never borrows export state. It can still miss if they contend; D32 has no explicit preview/export resource arbitration or supported queue behavior. Failed required wet fails export instead of certifying dry. | Assume a 60 s uncached export of the same twelve instances. 22,500 × 753.6 µs = 16.956 s of exclusive wet compute. If preview uses 753.6 of 1,333.333 µs per period, only 579.733 µs per period remains in that budget. Export takes about 78.0 s at that spare throughput, assuming bounded scheduling across periods. Playback edits need their own first-wet latency as in session 1 and must leave the captured export stable. User sees export progress and playback's separate rendering or miss status. |

A9-1's accepted-prefix rule means queued work can also be ineligible after a miss, even if resampling or mix
already completed. It supports the D32:110–118 fence. It does not make an old wet revision suitable for a
parameter drag or establish priority between concurrent consumers. The budget test must include retiring work.

A finite black-box impulse suite cannot certify arbitrary DSP latency on every input/state. D32 §4 should state
what evidence is accepted for package-level delay, how mismatches are handled, and the admitted boundary for
unverified code. One defensible first wet offer uses host-owned/provable delay semantics and otherwise declines
sync-critical wet use until a defined qualification route exists. An implementation test of the host's known
limiter still guards FC/EC compensation independently.

## D32 · Sweeping an EQ by ear

Rendered guest blocks cannot offer a reliable continuous sweep. Each control move may invalidate the future
wet rendition, with dry gaps or a render after release. It is acceptable for a custom EQ when the UX offers a
rendered audition of committed settings and discloses that live sweep is unavailable before placement.

The release can offer a qualified standard host EQ graph with parameter events on its earliest eligible
content sample. It needs an explicit coalescer, click-safe smoothing where appropriate, and a measured
control-to-device response bound under admitted load. Example only: if a 48 kHz / 128-frame graph cannot replace
a 200 ms immutable queue, next-grid eligibility can take about 200–202.667 ms before additional device delay.
If all but one already-submitted block can be replaced, the queue component can be at most one 2.667 ms block
under that assumption, plus preparation and device delay. Lead is not itself an interaction specification.

D32:29–35 does tell the author that standard EQ has a host graph and tells the user the route via §§1–2.
It does not explicitly tell either audience that a guest block lacks live sweep or state what response a
qualified graph promises. The 20 and 15 columns sum as printed (4+7+4+5 and 2+7+2+4). The measurement
comparison substitutes a host meter for a custom algorithm, even though the stated count excludes the DSP
algorithm. Separate same-body-count comparisons from using a new built-in and count obligations consistently.

## Case coverage against the committed census

Loaded 300 distinct case IDs as a set. Every ID below is a member. Inclusion means the task explicitly uses
authored text, a text-specific visual input, speech/audio, or a named text/audio deliverable, including
compound tasks. A clip, a generic marker or stock asset alone does not qualify. Transcript review (PR076)
and graphic/sound application (PR020) count in both categories. A phrase-index task (PR075) counts as text;
the task does not require an audio route by name.

| Category | IDs counted |
|---|---|
| Text · 29 | AE020 AE028 AE069 AE070 AE071 AE072 AE073 AE074 AE075 AE097 AE100 PR019 PR020 PR022 PR024 PR025 PR026 PR027 PR028 PR029 PR030 PR032 PR062 PR070 PR075 PR076 PR103 PC014 PC102 |
| Sound · 21 | AE017 AE090 AE095 PR011 PR015 PR016 PR017 PR018 PR020 PR023 PR076 PR077 PR078 PR079 PR080 PR081 PR084 PR085 PR090 PR092 PR093 |
| Deduplicated total · 48 | Compared with R31's 20 text + 12 sound = 32 distinct intended targets. Added text AE073 AE100 PR022 PR028 PR032 PR062 PR070 PR075 PR076. Added sound AE095 PR020 PR023 PR081 PR084 PR085 PR090 PR092 PR093. |

D31's case walks name 10 distinct cases. D32's case boundaries name 15, expanding its adjacent-ID ranges.
The overlap is three (PR019, PR024, PR103), for 22 distinct cases named. Neither revision supplies an
end-to-end coverage count. D31:342–343 claims membership verification; D32:404–405 explicitly denies
capability credit for a paper route. The counts below grade paper routes separately from capability.

| Judgment | Count and assignment |
|---|---|
| Whole task has a conditional paper route | **7** · AE028 (outline or authorized raster evaluation), AE073 (timed formatted text source), PR011 (analysis plus typed marker Change), PR024 (native cue import plus checked burn-in), PR028 (native title and local-time translation), PR030 (timed styled source), PC014 (raster coverage). PR024 import seams are evidenced at `plugins-filmcraft/crates/engine/src/captions/tests.rs:519` and `plugins-filmcraft/crates/engine/src/export_tests.rs:1305`. |
| Text or audio component routed, whole task still missing a binding, sink or requirement | **33** · AE020 AE069 AE070 AE071 AE072 AE074 AE075 AE097 AE100 PR019 PR020 PR022 PR025 PR026 PR027 PR029 PR032 PR062 PR070 PR075 PR076 PR103 PC102 AE017 PR015 PR016 PR017 PR018 PR077 PR078 PR079 PR080 PR081. Examples: AE072's first profile keeps graphemes but not the requested word/line motion; PR019 and PR103 require editable graphics and refresh, not only burn-in; PR078 needs stem separation and custody; PR081 explicitly needs real-time custom processing. |
| No case-specific route in these chapters | **8** · AE090 (sound library/audition and cue placement), AE095 and PR085 (custom writer/audio delivery), PR023 (paired look and cut-placement of sound), PR084 (codec/multi-stream ingest), PR090 PR092 PR093 (licensed catalogue and preview/stem/replace workflow). |
| Qualified plugin capability from this review | **0** · 40 of 48 have at least a partial paper route; 7 of 48 have a conditional whole-task route. |

## Section verdicts

| D31 section | Verdict | Exact change or missing evidence |
|---|---|---|
| Author surface, including entry kinds | Revise | Keep graphically qualified common motion body and caption fit refusal. Surface PC static time and FC per-cue reset at bind, and name delivery sinks. Keep the author body unchanged across burn-in and Program. |
| Edit identity and saved data | Block | Provide a host transform/origin contract with context, scope, style and markup behavior, and package-independent tests for crossing scope, one-to-many and the split/merge collision. |
| Layout and visible results | Revise | Require the complete placed-group/paint evidence per qualified consumer, including long ZWJ, color, RTL, vertical and an explicit static PC outcome. Assert rendered output as well as logical keys. |
| Changes, fit and undo | Accept | Strict whole-ticket conflict, finite private fit and native typing checkpoints specify the required behavior. Qualify acceptance and refusal with F-F. |
| Conversion and native owners | Revise | Specify which display, cache and output routes share the admitted checked pose. Require conversion to cite the exact snapshot and stage it consumed. Keep Upgrade Caption to Graphic transfer refused pending proof. |
| Fonts and permissions | Block outline offer | Missing format-neutral exact-face rights implementation/evidence, including CFF/CFF2 and malformed metadata. Keep installed bytes unavailable. Qualify raster and outline independently. |
| R31 disposition | Revise | Separate normative decisions from open source/qualification evidence for B1, B2 and F-H. Count classified case routes. |
| Case walks and prospective fixtures | Revise | Add the eight explicit inputs above, the RI collision and crossed-scope Turkish case. Make F-I compare checked placed groups through every claimed consumer, plus explicit plain-track delivery choice. |
| Propagation | Revise | Require single reconciliation for native writers and prove the common route through Program, cache hits, nests, burn-in and still rendering before enabling that sink. |

| D32 section | Verdict | Exact change or missing evidence |
|---|---|---|
| §1 What an author writes | Revise | Use matched recipes and an explicit per-concept rule. State graph EQ live eligibility and custom guest EQ's rendered-audition limit directly. |
| §2 Host scheduling | Revise | Define first-release edit supersession, wet chunk/horizon, fallback timeline and scrub choice, plus a response budget and preview/export contention rules. |
| §3 Stateful contract | Block live blocks | I-1 and F1–F6 unrun. Supply bounded re-arm and recovery, legal short-cut/padding or refusal, and a demonstrable final device fence under simultaneous rate/edit/revoke. |
| §4 Latency and adapter work | Block positive-latency wet | Missing EC/FC compensation evidence and a package-level delay trust/admission rule. Include a misdeclared delay on parallel audio and picture. |
| §5 Sidechain and multiple buses | Accept | Explicit pre-bind refusal covers every entry route. |
| §6 Captions, markers, timed records | Accept | Whole scoped diff and strict revision conflict close the split race. Keep broadcast output excluded until native representation qualifies. |
| §7 Reading sound at picture time | Block rendered or mix tap offer | D24 must settle map, support and pitch policy, then F8 must discriminate source from rendered/mix data. Source-only offers have distinct evidence requirements. |
| §8 Arithmetic and qualification | Revise | Add preview/export concurrent loads, render invalidation/user wait, and a wrong-delay adversary to the qualification matrix. Report first audible response as well as throughput. |
| §9 Disposition | Revise | Mark C1/C6 evidence pending and distinguish equivalent host scheduling from instance-level DSP accuracy. |
| §10 Fixtures | Revise | Add bad latency, effect edit during an uncached concurrent export, and rapid successive parameter edits with a timed first-wet oracle. F3 must admit the 32-frame final cut or test the bounded pad/crop or refusal explicitly. |
| §11 Chapter and release impact | Revise | Tie every release label to a measured, admitted route and mark full versus partial case coverage. Keep custom EQ live control gated independently of first render. |

## Required changes before freeze

**D31**

1. Specify and test one revision-bound host semantic transform with scalar origins and a checked grapheme
   reducer. Pin language, normalization form, context and boundary policy. Include expanding case, reordered
   marks, an RI split/merge collision and an atomic refusal when a dependent edit crosses scope.
2. Gate the common placement by per-consumer group and paint evidence. Test identical bodies and keys through
   EC title, FC graphic, caption Program/cache/nesting/burn-in and PC static output. Surface the actual time
   model and the caption fit refusal at bind.
3. Gate appearance adoption and outline access by the checked rendered stage, actual face rights and output
   representation. Exercise PC preserved original pixels, EC retained source, PC undo and CFF/CFF2 parity.

**D32**

1. Publish a parameter-to-audible contract for live host graphs and a rendered-audition contract for guests.
   Define demanded wet horizon, invalidation and marked scrub/loop substitutes. Preserve playback's resource
   reservation during independent export, and establish the edit/sweep response under load.
2. Require evidence for reported processing delay and EC/FC content alignment before enabling affected wet
   offers. Add a misreported-delay fixture and failure outcome. Keep deferred live blocks gated on signed
   runner, exact reset/replay and acceptance at the device under induced faults and conflicting generations.
3. Require named tap and sink parity for the claims the chapter credits. Resolve D24 before rendered/mix taps,
   and test separate canonical PCM, consumer tickets and rate conversion for preview and export. Credit
   refused or deferred requirements explicitly, including sidechain and required wet delivery.
