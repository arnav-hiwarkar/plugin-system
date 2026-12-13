# AM2 · applied API 4 amendments

Applied only X3, X4, X9, X10, X23, X30, X32, X33, X35 and X41. The 146 distinct rows were matched by exact current text and applied bottom-up within each file. Their per-decision counts sum to 161 because some rows carry more than one decision tag. All 18 chapter files with selected rows were updated.

## Counts

| Decision | Applied | Held | Reason |
|---|---:|---:|---|
| X3 | 11 | 0 | Applied as authorized |
| X4 | 23 | 0 | Applied as authorized |
| X9 | 6 | 0 | Applied as authorized |
| X10 | 24 | 0 | Applied as authorized |
| X23 | 25 | 0 | Applied as authorized |
| X30 | 25 | 0 | Applied as authorized |
| X32 | 14 | 0 | Applied as authorized |
| X33 | 11 | 0 | Applied as authorized |
| X35 | 1 | 0 | Applied as authorized |
| X41 | 21 | 0 | Applied as authorized |
| X42 | 0 | 47 | Owner-pending proposals; explicitly excluded |
| D1/S2 | 0 | 9 | Owner-pending proposals; explicitly excluded |
| Q1A | 0 | 16 | Not in the authorized decision groups |

Distinct rows: 146 applied, 71 held. No rows were shared between the selected and held groups.

## Conflicts and remaining open points

- No exact-current mismatches or contradictory decided replacements were found; every selected current passage matched exactly once in the pre-edit chapters.
- X32, `document-api.md` line 532: the exact current sentence remains as a substring at the start of its replacement. The replacement extends that sentence with the settled action context; I preserved the supplied replacement verbatim. This makes the literal “no current text remains” grep condition false for this one row, even though the current passage was replaced in place.
- X4: any separate change to the bounded pure migration converter’s engine and its proofs remains outside the capture-replay amendments.
- X9: Q17’s decision on whether native graph assets need a shared Recipe remains open.
- X23: qualification of a fused or custom path against the same writer contract remains a proof obligation.
- X30: the immutable compiled-code cache keeps its separate provenance contract.
- X32: ordinary dependency-based adoption keeps its existing preconditions; the move-only SDK token is an alternative expression of the obligation, not applied here.
- X33: the unobscured host decision surface and exclusive input still need qualification across the listed viewports.
- X41: hard live-audio claims remain open pending real-time target evidence.
- X42 and D1/S2 remain owner-pending and untouched, as required. Q1A was outside the authorized groups and untouched.

## Validation

`cargo build --offline --manifest-path tools/xtask/Cargo.toml -j 3` succeeded. `xtask joins docs` passed before and after. The TSV outputs are byte-identical: 209 lines each, SHA-256 `bc5159323cb07cb8b5a40f2e6718ffc3513f3268d6a00e6aa6798312a1fc603f`.

Replacement exact-once check: 146 of 146 applied replacements occur exactly once in their file. Current-text absence check: 145 of 146 applied current passages are absent; the one remaining match is the X32 substring described above.

`xtask --help` lists no `links` subcommand, so `xtask links docs` was unavailable and not run.

## Before validator output

```text
study	rows	paper	partial	blocked	host-only	verified	missing_operations	acceptance_without_null	distinct_shapes	repeated_nulls
anicraft	pending
cadcraft	100	0	94	6	0	0	6	0	7	94
craft-anything	100	0	99	1	0	0	34	0	6	98
deckcraft	100	100	0	0	0	0	9	0	22	99
designcraft	100	0	98	2	0	0	47	0	95	10
effectcraft	100	41	54	5	0	0	74	0	93	0
figcraft	pending
filmcraft	pending
gridcraft	100	0	87	13	0	0	15	0	12	86
lightcraft	pending
loopcraft	100	100	0	0	0	0	8	0	15	96
mailcraft	100	0	64	36	0	0	38	0	6	64
materialcraft	pending
notecraft	100	0	99	1	0	0	21	0	8	99
pdfcraft	100	100	0	0	0	0	13	0	23	95
photocraft	pending
solidcraft	100	0	92	8	0	0	23	0	10	92
solidcraft-fusion	100	0	93	7	0	0	10	0	9	92
soundcraft	100	0	99	1	0	0	10	0	17	95
soundcraft-protools	100	0	94	6	0	0	17	0	16	94
stencilcraft	pending
texturecraft	pending
vectorcraft	pending
wordcraft	100	0	95	0	5	0	26	0	79	10
seam	cases
SO-03	200
SC-16	187
SO-06	172
SO-05	156
SO-02	155
SO-08	154
SC-03	146
SC-08	140
SC-02	127
SO-09	103
CA-01	100
CA-08	100
CC-01	100
E-01	100
E-02	100
GC-02	100
GC-09	100
MA-01	100
NC-03	100
CA-03	99
MA-08	98
CC-09	96
E-04	96
E-05	96
NC-01	96
SO-01	96
NC-04	91
CC-04	87
E-06	87
CA-02	84
NC-02	84
DC-02	79
SC-07	78
MA-03	75
WC-01	75
E-15	74
SC-01	74
CA-04	71
CC-05	69
CC-10	69
SC-12	68
SO-04	68
GC-07	65
WC-03	65
E-03	61
GC-08	60
MA-04	59
E-09	54
CC-06	53
E-08	53
E-13	53
E-14	53
DC-01	52
DC-06	52
E-11	52
E-18	51
E-23	51
SC-09	51
E-10	49
E-12	49
SC-14	46
GC-05	44
SO-12	42
GC-04	41
MA-05	39
SC-05	38
DC-03	37
SC-04	37
CA-06	36
CA-07	36
SO-11	36
SC-06	35
WC-09	34
E-16	33
CC-07	31
DC-04	31
MA-07	31
NC-08	30
WC-02	30
WC-04	30
CC-03	29
E-32	28
E-07	27
MA-02	27
SC-11	27
SO-13	26
CC-08	25
DC-05	25
MA-06	25
DC-17	24
E-20	24
GC-01	24
SC-15	24
WC-07	24
DC-14	22
WC-08	22
DC-07	20
E-19	20
GC-12	20
DC-13	19
E-21	19
E-25	19
CA-05	18
E-37	18
DC-20	17
SC-13	17
WC-24	17
CC-02	16
DC-16	16
WC-06	16
DC-11	15
WC-10	15
DC-15	14
DC-18	14
E-24	14
E-33	14
WC-15	14
WC-16	14
DC-12	13
GC-10	13
DC-10	12
DC-21	12
E-22	12
E-34	12
E-38	12
DC-09	11
WC-05	11
WC-14	11
WC-17	11
WC-21	11
E-17	10
E-27	10
GC-14	10
E-35	9
E-36	9
GC-03	9
GC-06	9
GC-13	9
NC-05	9
SC-10	8
DC-22	7
E-30	7
SO-07	7
WC-18	7
DC-24	6
DC-26	6
E-39	6
E-40	6
SO-10	6
SO-14	6
WC-11	6
WC-23	6
DC-19	5
DC-25	5
DC-27	5
DC-31	5
E-28	5
E-31	5
DC-30	4
NC-06	4
NC-07	4
WC-12	4
DC-29	3
E-26	3
E-29	3
WC-13	3
WC-19	3
WC-20	3
WC-22	3
DC-23	2
DC-28	2
E-41	2
CA-09	1
DC-08	1
DK-01	1
DK-02	1
DK-03	1
E-42	1
PD-01	1
PD-02	1
PD-03	1
PD-04	1
PD-05	1
```

## After validator output

```text
study	rows	paper	partial	blocked	host-only	verified	missing_operations	acceptance_without_null	distinct_shapes	repeated_nulls
anicraft	pending
cadcraft	100	0	94	6	0	0	6	0	7	94
craft-anything	100	0	99	1	0	0	34	0	6	98
deckcraft	100	100	0	0	0	0	9	0	22	99
designcraft	100	0	98	2	0	0	47	0	95	10
effectcraft	100	41	54	5	0	0	74	0	93	0
figcraft	pending
filmcraft	pending
gridcraft	100	0	87	13	0	0	15	0	12	86
lightcraft	pending
loopcraft	100	100	0	0	0	0	8	0	15	96
mailcraft	100	0	64	36	0	0	38	0	6	64
materialcraft	pending
notecraft	100	0	99	1	0	0	21	0	8	99
pdfcraft	100	100	0	0	0	0	13	0	23	95
photocraft	pending
solidcraft	100	0	92	8	0	0	23	0	10	92
solidcraft-fusion	100	0	93	7	0	0	10	0	9	92
soundcraft	100	0	99	1	0	0	10	0	17	95
soundcraft-protools	100	0	94	6	0	0	17	0	16	94
stencilcraft	pending
texturecraft	pending
vectorcraft	pending
wordcraft	100	0	95	0	5	0	26	0	79	10
seam	cases
SO-03	200
SC-16	187
SO-06	172
SO-05	156
SO-02	155
SO-08	154
SC-03	146
SC-08	140
SC-02	127
SO-09	103
CA-01	100
CA-08	100
CC-01	100
E-01	100
E-02	100
GC-02	100
GC-09	100
MA-01	100
NC-03	100
CA-03	99
MA-08	98
CC-09	96
E-04	96
E-05	96
NC-01	96
SO-01	96
NC-04	91
CC-04	87
E-06	87
CA-02	84
NC-02	84
DC-02	79
SC-07	78
MA-03	75
WC-01	75
E-15	74
SC-01	74
CA-04	71
CC-05	69
CC-10	69
SC-12	68
SO-04	68
GC-07	65
WC-03	65
E-03	61
GC-08	60
MA-04	59
E-09	54
CC-06	53
E-08	53
E-13	53
E-14	53
DC-01	52
DC-06	52
E-11	52
E-18	51
E-23	51
SC-09	51
E-10	49
E-12	49
SC-14	46
GC-05	44
SO-12	42
GC-04	41
MA-05	39
SC-05	38
DC-03	37
SC-04	37
CA-06	36
CA-07	36
SO-11	36
SC-06	35
WC-09	34
E-16	33
CC-07	31
DC-04	31
MA-07	31
NC-08	30
WC-02	30
WC-04	30
CC-03	29
E-32	28
E-07	27
MA-02	27
SC-11	27
SO-13	26
CC-08	25
DC-05	25
MA-06	25
DC-17	24
E-20	24
GC-01	24
SC-15	24
WC-07	24
DC-14	22
WC-08	22
DC-07	20
E-19	20
GC-12	20
DC-13	19
E-21	19
E-25	19
CA-05	18
E-37	18
DC-20	17
SC-13	17
WC-24	17
CC-02	16
DC-16	16
WC-06	16
DC-11	15
WC-10	15
DC-15	14
DC-18	14
E-24	14
E-33	14
WC-15	14
WC-16	14
DC-12	13
GC-10	13
DC-10	12
DC-21	12
E-22	12
E-34	12
E-38	12
DC-09	11
WC-05	11
WC-14	11
WC-17	11
WC-21	11
E-17	10
E-27	10
GC-14	10
E-35	9
E-36	9
GC-03	9
GC-06	9
GC-13	9
NC-05	9
SC-10	8
DC-22	7
E-30	7
SO-07	7
WC-18	7
DC-24	6
DC-26	6
E-39	6
E-40	6
SO-10	6
SO-14	6
WC-11	6
WC-23	6
DC-19	5
DC-25	5
DC-27	5
DC-31	5
E-28	5
E-31	5
DC-30	4
NC-06	4
NC-07	4
WC-12	4
DC-29	3
E-26	3
E-29	3
WC-13	3
WC-19	3
WC-20	3
WC-22	3
DC-23	2
DC-28	2
E-41	2
CA-09	1
DC-08	1
DK-01	1
DK-02	1
DK-03	1
E-42	1
PD-01	1
PD-02	1
PD-03	1
PD-04	1
PD-05	1
```
