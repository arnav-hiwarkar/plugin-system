# R6 independent review of ten installed join rewrites

**Return all ten studies.** In the sample, **58 of 100 rows (58%) are wrong**. Every study exceeded the allowed maximum of 1 wrong row out of 10. Twenty additional rows are doubtful and 22 passed the paper review. These are sample counts. The other 900 rows remain unsampled.

The [worksheet](R6-rewrite-review.tsv) gives the reason and a proposed correction for every wrong row. A study's IDs appear below in sample order.

### NoteCraft · W2 · 4 of 10 wrong

| Verdict | Count | IDs |
|---|---:|---|
| Wrong | 4 | NC086 NC099 NC006 NC057 |
| Doubtful | 3 | NC065 NC119 NC047 |
| Ok | 3 | NC105 NC046 NC056 |

### Craft Anything · W2 · 5 of 10 wrong

| Verdict | Count | IDs |
|---|---:|---|
| Wrong | 5 | CA126 CA039 CA123 CA036 CA102 |
| Doubtful | 2 | CA064 CA017 |
| Ok | 3 | CA003 CA035 CA082 |

### WordCraft · T3a · 5 of 10 wrong

| Verdict | Count | IDs |
|---|---:|---|
| Wrong | 5 | WC047 WC126 WC120 WC124 WC090 |
| Doubtful | 3 | WC008 WC085 WC101 |
| Ok | 2 | WC130 WC109 |

### DesignCraft · T3a · 6 of 10 wrong

| Verdict | Count | IDs |
|---|---:|---|
| Wrong | 6 | DC001 DC017 DC006 DC033 DC089 DC105 |
| Doubtful | 0 | — |
| Ok | 4 | DC054 DC078 DC035 DC086 |

### LoopCraft · W4 · 4 of 10 wrong

| Verdict | Count | IDs |
|---|---:|---|
| Wrong | 4 | LP058 LP166 LP116 LP143 |
| Doubtful | 4 | LP090 LP123 LP109 LP145 |
| Ok | 2 | LP161 LP117 |

### SoundCraft · W4 · 4 of 10 wrong

| Verdict | Count | IDs |
|---|---:|---|
| Wrong | 4 | SC051 SC038 SC127 SC123 |
| Doubtful | 2 | SC076 SC067 |
| Ok | 4 | SC081 SC063 SC138 SC111 |

### SoundCraft Pro Tools · W4 · 5 of 10 wrong

| Verdict | Count | IDs |
|---|---:|---|
| Wrong | 5 | PT121 PT050 PT031 PT129 PT018 |
| Doubtful | 4 | PT014 PT136 PT072 PT119 |
| Ok | 1 | PT019 |

### CADCraft · W1 · 9 of 10 wrong

| Verdict | Count | IDs |
|---|---:|---|
| Wrong | 9 | CC058 CC098 CC131 CC096 CC151 CC059 CC108 CC130 CC077 |
| Doubtful | 0 | — |
| Ok | 1 | CC048 |

### SolidCraft · W1 · 9 of 10 wrong

| Verdict | Count | IDs |
|---|---:|---|
| Wrong | 9 | SO166 SO119 SO147 SO053 SO103 SO038 SO111 SO064 SO054 |
| Doubtful | 1 | SO058 |
| Ok | 0 | — |

### SolidCraft Fusion · W1 · 7 of 10 wrong

| Verdict | Count | IDs |
|---|---:|---|
| Wrong | 7 | FU138 SO003 FU102 FU140 FU157 FU141 SO011 |
| Doubtful | 1 | SO016 |
| Ok | 2 | SO009 SO024 |

## Evidence that changes the decision

- **A unique null can be false.** WC120 expects two bibliography entries before the repair. Two native citation fields can share a source tag and keep different locators. The pinned WordCraft bibliography walks source tags, so a native refresh can already yield one entry. Seed two native tags with a common external identifier and verify the initial two-entry output. WordCraft `286aa1442625`, `crates/engine/src/cmd/citations/sources.rs:135–164,205–230`.
- **Positive tests reach missing operations.** Twenty-seven wrong rows have class b. CADCraft supplies native purge and draw-order controls but the corresponding guest operations are explicitly missing in CC096 and CC130, and only the full write is tested. DC017's alternate fixture of six pages with two end blanks also passes the native booklet's default pairing. Use an available read or refusal for the current slice and gate the missing write as a future proof. [CC096](../joins/cadcraft.tsv#L46) · [CC130](../joins/cadcraft.tsv#L78) · [DC017](../joins/designcraft.tsv#L13)
- **The operation name can validate in an incompatible entry.** CA126, CA123, CA036 and CA102 put `workspace@1` on `ui.panel` alone. The extension requires a supported provider, Command or Job. A Command or Job can consume the sealed member set and share the result with its panel. LP058 similarly names the note-read operation while requiring a note edit. [Kind and extension catalogue](../../kinds.md#uipanel1) · [Craft Anything offers](../../apps/craft-anything.md#extension-offers) · [Note operation mapping](../../document-api.md#14-wire-and-negotiation)
- **A pin can directly contradict a fixture.** NC086 expects native rule colour `#88aaff`. The native store's appearance function holds paper and background colour. The `page.paper` command accepts only a named rule colour. The proposed positive therefore fails before persistence. NoteCraft `544156880190`, `crates/store/src/page.rs:777–805`, `crates/engine/src/commands.rs:1001–1019`, `crates/model/src/color.rs:20–40,77–80`.

## Audio fixture checks

I checked all 30 audio rows on paper and ran scratch arithmetic and signal probes. **Thirteen are wrong, ten are doubtful and seven pass on paper.** The probes used synthetic arrays and analytic filters. The proposed app fixtures still lack measured readback.

| Case | Result |
|---|---|
| PT018 · separated stems | For orthogonal zero-mean unit vectors `u, v1, v2, v3`, take each stem as `0.5u + 0.02vi`. Return one third of the mixture on every branch. All three correlations are **0.99946738** against a 0.9 minimum, with zero reconstruction residual. The row needs separate seeded markers or explicit leakage limits. |
| SC038 · phase and EQ | The asserted latency relation admits 0 measured and 0 reported samples. A fixed +9 dB Q=1.5 peaking filter gives +0.322, +8.618 and +0.268 dB in the written pink-noise band checks at 500, 2,000 and 8,000 Hz at 48 kHz. It ignores both Q=2 and the phase switch. The same analytic model at Q=2 gives +8.379 dB for the 2 kHz band and falls outside the proposed +8.5 to +9.5 dB interval. Pin the reference response and prepare two modes with known different impulse delays. |
| SC067 · drive/THD | A coherent 1 kHz sine at 48 kHz measured about `2.8 × 10⁻¹²%` THD for a copied float64 buffer, from numerical roundoff. The exact analytic harmonic numerator is zero. An absolute harmonic floor is needed before taking a ratio with a second potentially zero result. The row remains doubtful. |
| PT014, LP117, LP166 · sample positions | At 48 kHz the PT014 source samples are 24,000 and 72,000 and the targets are 28,800 and 67,200. LP117's quarter note at 128 BPM is 22,500 samples. LP166's sixteenth at 120 BPM is 6,000 samples. Correct timing arithmetic leaves the independent hold/release and source-binding checks to prove. |

W4's `−9 LUFS` MasterCheck example, PT056, falls outside the sample. Its value is a designed input condition. To qualify that condition, record the exact PCM digest, rate, channel layout and integration interval and measure the decoded dry file before checking either preview. A copy preserves the samples. Measured loudness also needs the same measurement method and admitted interval. [W4 fixture notes](W4-audio.md#falsifiable-test)

## Sampling and verification

I used the installed rows after W1, W2, W4 and T3a at plugins-home `5407c90062ec77e63b3931e5be26db7bb424a2cf`. I matched the 100 selected IDs to the cached selected-product export. Concurrent additions left all sampled rows byte-identical when checked again. The Pro Tools change to PT132 was outside the sample.

For each study, hash the UTF-8 bytes of `R6:<study>:<id>` with no trailing newline, using the lowercase filename stem for `study`. Sort all 100 lowercase hex digests in ascending byte order and take the first ten. The TSV records the exact input, digest and installed join line for each selection. Python SHA-256 and a separate `sha256sum` and `LC_ALL=C sort` pass matched all 100 IDs, inputs and digests. Use the same procedure for one study from the workspace root.

```sh
study=soundcraft-protools
tail -n +2 "plugins-home/docs/system/plan/joins/$study.tsv" | cut -f1 |
  while IFS= read -r id; do
    input="R6:$study:$id"
    digest=$(printf '%s' "$input" | sha256sum | cut -d ' ' -f1)
    printf '%s\t%s\t%s\n' "$digest" "$id" "$input"
  done | LC_ALL=C sort | sed -n '1,10p'
```

I checked every selected row against the schema, the appropriate API 4 chapters and the inherited product workflow and review evidence. Classes on wrong rows overlap.

| Class | Wrong rows | Criterion |
|---|---:|---|
| a | 21 | A do-nothing or material-input-ignoring implementation can pass, including a native default that already meets the claimed positive. |
| b | 27 | The only passing case demands a declared missing capability. A paper or host-only grade still needs an explicit current bounded or refusal case under this review rule. |
| c | 15 | The declared operation or entry contradicts API 4. |
| d | 2 | A status, scope or saved-output claim contradicts the pinned seam. |

A possible weakness without a decisive contradiction is doubtful. Those rows stay out of the wrong count. An `ok` verdict is a paper judgment for the stated subset.

I read **141 distinct cited seams across 112 pinned source files** with `git --no-lazy-fetch show`. Each cited symbol resolved. The pins were NoteCraft `544156880190`, Craft Anything `b8be97a8ce47`, WordCraft `286aa1442625`, DesignCraft `3352c3c78dcb`, SoundCraft `6d26c3317e52`, CADCraft `8273ef22d617` and SolidCraft `fbbba21c490a`. LoopCraft has no cited pinned source in its ten rows. The installed validators passed. Each sampled study still reports `repeated_nulls = 0`, and the full seam register reported 738 symbol matches at the validation snapshot. [Schema](../joins/README.md) · [Seam register](../joins/seams.tsv)

All 100 sampled IDs were checked. Product workflow evidence comes from the existing inventories and reviews. App execution, receipt readback and real vendor fixture levels remain unverified.

[R3](R3-audio-records-review.md) · [R4](R4-notes-cad-review.md) · [R5](R5-text-rereview.md) · [W1](W1-cad.md) · [W2](W2-notes-anything.md) · [W4](W4-audio.md) · [T3a](T3-repair.md)
