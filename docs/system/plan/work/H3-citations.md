**Falsification result: nothing triggered.** 0 of 25 seam refs missing (threshold 10%); 0 of 25 trace refs missing; X15–X21 all supported by their cited lines. Details below.

# H3 citation check: FilmCraft study at 05825bc05f5a

Scope: read-only check of `plugins-filmcraft` at `05825bc05f5a` via `git --no-lazy-fetch show` and `grep`. No builds, no network, no commits. Scratch in `~/.cache/h3-1213`. Per-reference rows are in [H3-citations.tsv](H3-citations.tsv).

## Counts

| Sample | Source | Refs | match | drift | missing |
|---|---|---:|---:|---:|---:|
| Seam sample | [W06-filmcraft-seams.tsv](W06-filmcraft-seams.tsv), every 7th of 179 anchors, starting at the first | 25 | 25 | 0 | 0 |
| Trace sample | [W06-filmcraft.md](W06-filmcraft.md) writer trace, first 25 `path:symbol` pairs in table order | 25 | 25 | 0 | 0 |
| Objections | X15–X21 cited code (not in either sample) | 7 claims, 26 locations | 7 | 0 | 0 |

- **Seam sample.** Every cited line falls on the named symbol, checked by line. Hits span `settings/schema.rs`, `project/track.rs`, `render/*`, `engine/*`, `export/*`, `format/*` and `ui-egui/*`.
- **Trace sample.** The writer trace gives symbols without line numbers. Each name was checked for a definition (`fn`, `struct`, `enum`, `type` and similar) in the cited file. `PoolProvider::source` resolves to `impl SourceProvider for PoolProvider` (l.1028–1029), so it matches the trace's intent. This is a weaker check than the seam sample.
- **Run note.** A first pass used a repo path relative to the wrong working directory and reported every path as missing. That was a harness bug, not a finding. The valid run is the one recorded here.

## Verdicts per objection

| ID | Claim (short) | Verdict | Evidence |
|---|---|---|---|
| X15 | Captions can enter before the export stage; `Pipeline::frame` can bypass `finish` | **supports** | `seq_canvas` (l.331) and `plan_frame` (l.294) both draw captions. The `rgba8_direct` branch returns from `frame` (l.297–304) without calling `finish`. |
| X16 | Placements with no definition vanish from routing and execution | **supports** | `has_standard_effects`, `gpu_chain` and `item_layer_ex` (l.655) all filter on `e.def().is_some_and(...)`. |
| X17 | Failed transition sides go blank, first picture kept, neighbour substitution | **supports** (contract half unclear) | Blank sides via `unwrap_or_else(Image::new)`, `media_image` keeps `img` when the second frame fails, and `video_frame` searches earlier then later frames. `set_span` checks locks and geometry only. The "contract distinguishes empty/missing/pending/denied" half is a design statement these lines cannot test. |
| X18 | `layers@1` offered, but `ItemEnv::track` takes a track position and frame excludes temporal predecessors | **supports** | `ItemEnv::track(index: usize)` (l.153). `ItemEnv::frame` skips `is_temporal` effects (l.122–145). The `layers@1` offer is in `apps/filmcraft.md`, outside these lines. |
| X19 | Sidecar written before encoder start; `create_path` truncates; web `flush` can submit last bytes twice | **supports** | `write_sidecar` (l.565) runs before the job is created. `create_path` uses `truncate(true)` (l.50). `Saves::flush` reads `mem_bytes` at flush time (l.41), so duplicate queue entries submit the same latest bytes. |
| X20 | `extract` skips locked tracks; ripple undo has no ex-ante authorization | **supports** | `extract` skips locked tracks (l.420). `edit` applies the closure and pushes undo, with only self-nesting and orphan checks (l.1238–1250). |
| X21 | One program audio track for MP4/MOV; numbered EXR takes RGBA8; format names don't prove stems | **supports** | `open_mux` MP4 path builds one audio track (l.28–33). `MxfMux::write_audio` splits channels in atom mode (l.199–205). `raster::exr` takes `rgba: &[u8]` (l.51). `execute` transcodes trimmed copies (l.354). |

## Caveats

- The seam check verifies that the cited symbol is on the cited line. It does not verify the behavioural claims in the seam TSV (`current_behavior`, `api4_contract`).
- The trace sample is symbol-level because the markdown does not cite lines. Re-run it with line numbers if the writer trace is ever cited by line.
- For X17 and X18 the "supports" column covers the source-side claim. The contract and offer halves are documentary and remain unverified here.
