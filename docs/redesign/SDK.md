# What an author builds

Draft specification for [ADR 0002](../decisions/0002-portable-plugin-kit.md). API notation and CLI examples show the intended developer experience. They are proposed interfaces. See the [author reference](pair/author-api.md), [panels and replacement](pair/panels.md), [first portability probe](PROBE.md) and [subsequent experiments](pair/experiments.md).

## The shortest useful path

```text
craft-ext new paper-light --template image
craft-ext check --against offers/effectcraft.json --against offers/filmcraft.json
craft-ext test
craft-ext build
craft-ext pack --output paper-light.craftplugin
craft-ext inspect paper-light.craftplugin --against offers/photocraft.json
craft-ext dev --app effectcraft --profile isolated
```

A generated project contains `Craft.toml` for identity and metadata, `Cargo.toml` with a locked guest dependency, `src/lib.rs`, one small behavioral test and optional `assets/`. A kit workspace is unnecessary. Entry descriptors in Rust declare typed dependencies once. The derive emits a bounded custom section. Packing reads the section statically, merges the identity, compares the exported interface with the contract and writes the manifest. Never evaluate guest code to fill an installer screen. A non-Rust author may target the same generated wire specification later. No scripting runtime is required.

```rust
#[craft::effect(id = "soft-light", version = 1)]
fn soft_light(frame: Frame<'_>, strength: UnitInterval) -> Result<ImagePlan> {
    let light = frame.input().highlights(0.7)?.blur(Length::pixels(18))?;
    frame.input().add_scaled(light, strength)
}
```

The SDK derives an animated strength control, stable parameter ID, finite range, default and localization key. Production schemas must supply stable saved IDs explicitly before the first release. The host chooses working-space conversion and executes a bounded graph. No image upload or panel callback per pixel. A custom algorithm instead implements `plan(OutputRequest) → Dependencies` and `run(TileInputs, OutputTile) → Result<()>` with the same border, sample, alpha, color and precision contract. Requesting a mask, an auxiliary plane or neighboring time adds a typed input, an explicit maximum and a dynamic binding check. A simple transform needs no document grant.

```rust
#[craft::observer(id = "repeated-word", version = 1)]
fn repeated_word(change: TextChange<'_>) -> Result<Findings> {
    let mut out = Findings::new();
    for pair in change.words().adjacent_pairs() {
        if pair.same_spelling() && pair.separated_by_space() && change.owns(pair.second()) {
            if let Some(span) = change.authorized_separator_and_second(&pair) {
                out.suggest(span.anchor(), span.text(), "", "Repeated word")?;
            }
        }
    }
    Ok(out)
}
```

This small example illustrates review authority. Assign the finding to the chunk containing the second word. Suppress the action if the separator and second word are not one authorized, locale-safe editable span. Revalidate both words as context at acceptance. A host-rendered change preview shows the exact replacement, including whitespace. Acceptance checks the same anchor and expected content inside an ordinary host edit. A background observer cannot press Accept. No replacement API or write grant is supplied to it. See [the WordCraft design](apps/wordcraft.md) for IME composition, nested fields, comments and tracked changes.

## What is inside a file

`.craftplugin` is one deterministic ZIP, with `manifest.json` at its root, `wasm/<module>.wasm`, optional `native/<target>/<library>` and named `assets/` and `locales/` members. No scripts, post-install steps, automatic dependencies or publisher-provided machine code caches. A data-only package omits executable members. Sort file paths by UTF-8 bytes, use a fixed ZIP timestamp and attributes, a locked toolchain and codec, and remap build paths. Build twice from different directories. Compare raw artifact digests and uncompressed member indexes independently.

Illustrative complete minimum manifest for a package with independent spatial and text entries. The file format, execution ABI, operation versions, execution semantics and saved schemas evolve independently. The new namespace makes this a break from the archived API 3.

```json
{
  "format": 1,
  "api": "craft.turn/1",
  "id": "org.example.paper",
  "version": "1.0.0",
  "name": "Paper",
  "entries": [
    {
      "id": "soft-light",
      "kind": "transform",
      "schedule": "preview-offline",
      "persistence": "live",
      "state": 1,
      "module": { "wasm": "wasm/light.wasm" },
      "requires": ["image.plan@1.0", "image.highlights@1.0", "image.blur@1.0", "image.add@1.0"],
      "optional": [],
      "capabilities": ["image.bound-input"],
      "params": [{"id":"strength","type":"unit","default":0.5,"animate":true}]
    },
    {
      "id": "repeated-word",
      "kind": "observer",
      "schedule": "interactive",
      "persistence": "transient",
      "module": { "wasm": "wasm/words.wasm" },
      "requires": ["text.dirty@1.0", "text.findings@1.0"],
      "optional": ["text.language@1.0"],
      "capabilities": ["text.read.visible-paragraphs", "text.propose"],
      "params": []
    }
  ]
}
```

Each entry's operation set and declared maximum effects are checked against its descriptor. The exact package ID, version and entry names are claims by the author. Local trust binds to a content digest and installation record. Reserved host namespaces are forbidden. Duplicate JSON keys, ambiguous numbers, invalid Unicode, surplus unindexed executables, conflicting file and directory paths, duplicate entries and invalid byte spans fail the entire package. An understood but unsupported operation affects only its entry. Unknown critical format or execution conventions refuse activation. Optional operation absence is visible to the author and user. Data dependencies, if added, reference immutable content hashes and import schemas. No implicit code loading.

Apply the [streaming and path rules](isolation.md). Define the content identity precisely. Use SHA-256 over the literal bytes `craftplugin/1` and one zero byte, then a little-endian u32 count and sorted regular-file records. Each record is path byte count u32, canonical UTF-8 path bytes, file size u64 and 32 raw bytes of SHA-256. Include the manifest, exclude synthetic directory records. The transport digest covers the entire ZIP. Two archives differing only in compression have different transport digests and the same content identity. Repacking never confers publisher trust. Verify the identical content index on load or load from a verified immutable lease.

## Binding and execution

```text
UntrustedFile → VerifiedPackage → Installed(disabled)
Installed × HostOffer → { Entry → Incompatible(reason) | Eligible(binding) }
Eligible × explicit consent × enabled → Active(generation, lease)
Active → Suspended(reason) | Revoking → Disabled
```

A single installation may feed multiple apps. Each app evaluates its own current offer, profile and grants. In the example a host can run either or both entries. A host with neither can inspect and remove the file. First activation cannot run code until approval. Closing the sheet leaves the installation disabled. A development build uses the same resolver and gate. A new digest requires fresh approval. A previously approved digest can be restored only if current policy permits and the user selects it. Running jobs retain immutable releases. Revocation overrides a lease.

The host owns one serial mutation queue per document and independent computation pools. A plugin receives an immutable invocation snapshot and a bounded set of individually authorized additional read projections. Combining documents is itself a disclosed operation. The kit tracks the whole input set and aggregate quotas. One proposal can affect **one destination**. The [cross-app comparison example](portability.md) explains why the additional read set is necessary. A stale projection or revoked input invalidates the derived result. Cross-app transfer carries typed data and an optional fallback into a new user-approved import. It never transmits capabilities.

```text
Host input: Begin(binding, invocation, projection, event, budget)
            Resume(invocation, ticket, bounded-value-or-refusal)
Guest output: Request(ticket, typed-query | form | picker | job)
              Complete(value | findings | proposal | plan | staged-output)
              Fail(code, detail-key, safe-fields)
```

The author can use async syntax. The generated guest yields a request and returns control. The host copies the result, leaves the guest stack, validates the request, and later resumes the same instance. Ticket identity includes binding, invocation, sequence and authority generation. No implicit re-entry. Reject duplicate, cross-entry and post-cancel replies. Limit turns, pending requests, cumulative payload and CPU. A user wait releases the execution slot, holds no app lock, and has a bounded lease. Resume revalidates targets, budget and consent. A pending picker never blocks a save. Transforms and audio blocks cannot request services. All reads for a render pass were resolved during planning. An adaptive algorithm declares the next bounded planning round using an intermediate reduction.

### ABI proposed for a first spike

One non-shared memory32, no start function or imports. Host-generated SDK glue exports `memory`, `craft_abi() → u32`, `craft_reserve(bytes:u32) → u32`, `craft_dispatch(in:u32, len:u32, out:u32, cap:u32) → u32` and `craft_release(base:u32, bytes:u32)`. No pointer crosses a process boundary. A single outstanding arena per call contains disjoint aligned request, reply and bulk spans. All sizes include padding in the aggregate budget. Zero offsets from reserve mean failure. Validate every range using checked widened arithmetic against the current memory after each guest call. Never retain a host slice across guest execution. The returned reply count cannot exceed cap. A trap, impossible count, malformed reply or failure in cleanup discards the instance and its unpublished outputs.

Start with length-bounded UTF-8 JSON control records, closed tagged unions, integer strings for 64-bit IDs and clock values, finite floats and exact byte spans for opaque values. Reject duplicate keys and over-depth data before allocating. Do not put images, text corpora, samples or triangle buffers in JSON. The hot path uses a fixed little-endian descriptor with u32 schema, operation, sequence, number of spans, then records of u32 role, byte offset, byte length and layout index. Layouts refer to the validated binding and pass. Mutable destinations are zero-initialized and nonoverlapping. Preallocate and reuse arenas for prepared blocks, with no dispatch-time allocation or free in an audio callback. The host submits work to a bounded producer, never waits on a guest in the device callback. Measure before introducing another codec.

The native helper uses the same operation IDs and validation over length-delimited messages and host-issued buffer numbers. Its library ABI is private to the helper and independently versioned. It never receives the application's Rust ABI, pointers or host credentials. Refuse a target without demonstrated containment, kill and reaping, resource enforcement and output validation. No platform currently has a proof from this research.

## Permission and recovery contract

A grant key includes profile, app, installation, content digest, entry, execution class, right, scope and generation. The union on the consent sheet is explanatory. It cannot link entries' memories, mutable storage, messages or rights. Even a valid operation needs the intersection of declared effects, host availability, user grants, invocation scope, phase and resource identity. Resolve decoded arguments, nested steps, presets and default destinations before deciding. Recheck actual effects before committing. Reading a document never yields ambient access to its files.

| Intent | Minimum input | Outcome | Must fail |
|---|---|---|---|
| Glow | Bound tile plus declared halo | Private output, checked before publication | Reading an unbound layer or expired resource |
| Proofread | Visible committed text in chosen scope | Anchored suggestions | Accepting automatically, reading hidden revisions, exporting text |
| Relink | User-picked immutable asset handle and separately granted target edit | Document stores asset identity and relink metadata | A path in a parameter, file write inferred from read, device or pipe input |
| Batch export | Explicit snapshot plus picked output slots | Validated staged files and per-slot receipt | Partial writes reported as all complete, publishing after revoke |
| Panel applies a preset | User gesture, scoped parameter edit | Single host undo step | Applying another entry's grant, hidden file/command side effect |
| Remote sync, mail send or hardware transmission | No guest capability | At most prepare a local artifact for separate review | Guest prompting, approving, sending, switching to a native escape path |

On a permission change, advance the generation under the same serialization as commit, invalidate pending outputs, retire stores, cancel queued work, and request helper termination. Report stopping until retirement is confirmed. Already committed edits remain undoable. A helper that fails to stop is a failed containment proof. Publication already accepted by an external system can remain uncertain. Never pretend it was undone. Keep diagnostics local and bounded, redact paths, content, handles and credentials. The UI distinguishes incompatible, missing, disabled, denied, stale, cancelled, timed out, resource exhausted, trapped, invalid output, unknown publication and lost worker.

## Keeping it easy to use

- `craft-ext check` names the first missing operation per entry, its origin in the author's code, and the supported targets. Example: “Feedback requires previous output. PhotoCraft supports only the spatial entry. Split the feedback option into a temporal entry.” It also detects capability expansion relative to a prior artifact.
- `craft-ext test` supplies a fake clock, denial matrices, stale handles, variable tiles, state fixtures, text anchors and a semantic UI driver. A host's conformance binary runs the same fixture against its adapter. No fake-host pass yields an app badge.
- `craft-ext dev` stages an immutable build. Swap on an idle boundary after approval. Restore previous state only through a checked, pure migration. Failure leaves the last viable release selected. Render or export jobs keep the exact original digest unless revoked.
- `craft-ext inspect` works without activation, shows per-app support and consent differences, and explains why an entry cannot run. A machine-readable report carries the same reason codes.
- `craft-ext pack` validates the final file by reopening through the same installer parser. Reproducible packaging, minimal templates, a standalone SDK and stable error codes are release gates.
