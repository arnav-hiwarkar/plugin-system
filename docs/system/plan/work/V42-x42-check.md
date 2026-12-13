# V42 · Independent check of X42

**Scope.** Read-only review of the current `plugins-home` docs at `2b99c73`, the X42 ledger row, K1, the C2 probe layout, and the file flows in `sdk-examples.md` and `persistence.md`. No kit implementation or host was run. “Holds” below refers to the documented SDK signature, not to a demonstrated exploit of a host.

## Claims

| Claim | Verdict | Evidence |
|---|---|---|
| `apply_preset` type-checks with empty `Access` | **Holds.** The cited range moved slightly. | `sdk.md:718–721` declares `impl<E: Entry> Tx<'_, E>` and `apply_preset` without an `E::Access: Has<common::OwnData, I>` bound. `Entry::Access = ()` is allowed (`sdk.md:271–279`). The API already uses that bound for `set_placement_data` and `placement_blob` (`sdk.md:2917–2924`); the permissions matrix also requires `common::OwnData` for `apply_preset` (`permissions.md:111`). The K1 signature-only probe outcome is consistent with the declaration. |
| `pick_save` returns a readable `Option<FileRef>` | **Holds.** Its cited range moved. | `sdk.md:4257` groups `pick_open` and `pick_save` and returns `Option<FileRef>`. `FileRef::read` remains public at `sdk.md:4228–4234`, especially line 4232. Thus a value supplied as the save result has a `read` method in the public type. The permissions matrix intends file reads to require Open authority (`permissions.md:146–151`), so the signature conflates the directions even though the host is supposed to gate each operation. |

The claims show SDK type gaps. They do not establish that a normal entry can obtain a fabricated `Tx` or that a compliant runtime would serve either operation. K1 says its checks supplied the values directly and were metadata-only (`K1-permissions.md:15`).

## Probe evidence

K1 reports the Rust 1.99.1 outcomes but gives no source path, command, output, or artifact identity (`K1-permissions.md:15`). The ledger and plan README call it a “type-check probe” but do not link a probe artifact (`LEDGER.md:338`; `plan/README.md:36`). The checked-in `docs/system/plan/probes/c2-recipe/` is a different recipe parser probe: its Rust library and `tests/round_trip.rs` test recipe parsing, normalization, and round trips; it contains no `Tx`, `FileRef`, or X42 signatures. I could not reproduce K1's exact probe from a checked-in artifact.

## Fix assessment

**Necessary:** A compile-time bound for the `apply_preset` API and separate input/output SDK types are necessary to make these two invalid safe-Rust call shapes fail at the SDK surface. A registry generator is not necessary to close either hole.

**Sufficient:** The proposed registry plus split is not sufficient alone for the hard counterexamples. `Access` is entry-wide, so an entry declaring `common::OwnData` can still reach a `Tx` from a read-only invocation unless the transaction carries phase in its type. Also, a guest can retain or replay serialized handle bytes regardless of Rust move semantics. The host must check invocation phase and current authority when dispatching `apply_preset`, and must check destination liveness and scope at destination consumption and publication. A move-only, action-scoped `Destination` makes ordinary Rust reuse harder; the host check is the required boundary for a saved or replayed destination.

**Simplest:** Keep the existing operation markers and host gate. Add the missing `Has` bound, split the three file roles, make destination consumption explicit, and test the gate. Generate the bound and exhaustive wire dispatcher from one registry if that mechanism is already an implementation requirement; it is a broader consistency solution, not the minimal fix for X42. It still needs tests proving the generated dispatcher applies the same phase, scope, generation, and revocation rules.

## Recommended `sdk.md` signatures and rules

At `sdk.md:718–721`, change the method to:

```rust
impl<E: Entry> Tx<'_, E> {
    pub fn apply_preset<I>(&mut self, placement: &Placement, preset: &AssetRef<kind::Preset>, mode: PresetMode)
        -> Result<()>
    where
        E::Access: Has<common::OwnData, I>;
}
```

That rejects an empty-access entry at compile time. For a `common::OwnData` entry invoked in a read-only phase, the host must return the documented typed refusal (`Denied` or a specific phase error) and stage no edit. The current entry-wide `Access` model cannot make that second case fail at compile time by itself.

At `sdk.md:4228–4234`, make the live read API belong to `FileInput`; keep `FileRef` as inert identity with no metadata, read, or snapshot methods. At `sdk.md:4257`, separate the rows and return types, with operation bounds matching the existing SDK `Has<Op, I>` convention:

```rust
pick_open(filter) -> Result<Option<FileInput>>
pick_save(filter, name) -> Result<Option<Destination>>
create(destination: Destination) -> Result<Writer>
```

Require `files::Open` for `pick_open` and `FileInput` reads, and `files::Save` for `pick_save` and `create`, using the same `E::Access: Has<Op, I>` pattern. `Destination` has no read or metadata methods and is consumed by `create`. Scope it to the admitted action in the SDK type where possible. At the wire boundary, bind it to one invocation and one publication; recheck live approval, scope, generation, and expiry on use and publication. Revocation or cross-session replay returns a typed `Denied`/`StaleHandle` refusal and writes no bytes. Update the `FileRef` and folder rows at `sdk.md:4240` and `4259–4262` to keep listed/saved references inert and describe opening a listed child through a separate authorized operation.

## Workflow impact and falsifiable checks

- **Save-as:** `sdk-examples.md` has no direct `pick_save`/`create` example. The SDK contract currently makes the save result a `FileRef`; the replacement preserves the flow as picker → `Destination` → consuming `create` → writer → publish. No saved destination is carried into a later session.
- **Export:** SDK export remains a host-staged `Publication`; the exporter writes to its own stage, and the host owns destination selection/publication (`sdk.md:2423–2470`; `persistence.md:906–930`). The split does not change this route. Host export destination approval remains live through publication.
- **Re-open later:** saved document links carry names and saved text, not grants or handles; a user-started refresh resolves a saved `Location` or asks for a new pick (`persistence.md:1240–1247`). Saved locations issue fresh handles for a reviewed run (`sdk.md:4278–4282`). This workflow survives with inert `FileRef` plus fresh `FileInput` acquisition. A previous `Destination` must not survive as authority.
- **Documented bind example:** `sdk-examples.md:1302–1330` lists a picked folder and uses the resulting `FileRef`s as inputs to `tx.bind_streams`; it declares `files::Folder` but not `files::Open` (`sdk-examples.md:1311–1314`). Under the split, preserve the behavior by adding `files::Open` and opening each inert child reference under the held root before binding. Without that migration, the split breaks this example.

Name these tests in the SDK/host gates:

1. `empty_access_cannot_apply_preset`: compile-fail fixture calling `tx.apply_preset` from `Entry<Access = ()>`. Expected: `Has<common::OwnData, _>` is unsatisfied; no callable SDK method.
2. `read_only_command_cannot_apply_preset`: host refusal fixture with `common::OwnData` declared but a read-only invocation. Expected: typed phase refusal and no draft/history change. This is necessary because the entry marker is not phase-specific.
3. `save_destination_has_no_read_api`: compile-fail fixture calling `.read(..)` on the `Destination` returned by `pick_save`. Expected: no method exists.
4. `revoked_destination_replay_is_refused`: host fixture picks a destination, saves/replays its handle in a later session after revocation, then tries to create/publish. Expected: typed stale/denied refusal and no output file. This directly falsifies any claim that move-only Rust typing alone is sufficient.

**Not run:** no new Rust probe or host test was run. No app workflow was executed. The exact K1 probe artifact is unverified because K1 does not identify one in the checked-in plan.
