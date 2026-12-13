# K3 · S5 replacements applied to W7

13 December 2026 UTC · Source: S5-w7-check.md and W7-applied.md. Paper changes only.

## Seven fixes

1. **X60 and X57 — applied in permitted chapters.** `permissions.md:1341–1347` replaces
   W7 `permissions.md:1341–1346` with the shared durable close ordering, peer fencing,
   retained projection retirement, restart reconciliation and receipt rule. `roadmap.md:137–142`
   extends W7 `roadmap.md:120–134`: a peer rereads the shared durable block and policy
   generation before admission, cache reads or fills, and final handoff. Its cached local
   approval cannot authorize work or output while the fence is pending. `roadmap.md:144–149`
   retains the expiry-only and block-order controls. `native.md:317` adds offline platform
   load qualification and keeps the route unavailable when certificate expiry can disable
   an installed digest. X57 expiry still leaves approval, grant and free behavior intact;
   X60 still survives removal and reinstall. **Reported:** S5 also targets `ui.md:1419–1425,1438`,
   but `ui.md` is outside this worker's authorized edit list. Its Blocked state and Versions
   action are still needed. The hard counterexample is represented in E2: after durable
   closure each process must read the shared blocked digest and policy generation before
   any admission, cache read/fill or final handoff; its stale local approval is insufficient.

2. **X61 — applied in permitted chapters.** `engine.md:1186–1188` replaces W7's cast-based
   byte-layout explanation at `engine.md:1184–1186` with checked wire reads. `adapter.md:805`
   restricts offered codec and package-font paths to the decoder registry. `roadmap.md:113–125`
   covers sniffing, lazy lookup and reparse, hardware/native recipients, fallback calls,
   the qualified-install second parse and the known advance. **Reported:** S5 also targets
   `compute.md:1061–1065,1071`, outside the authorized edit list; the codec-worker, hardware
   and font-resolver rows there still need the qualification condition.

3. **X56 — applied.** `engine.md:82,1083,1089–1096` freezes fixed layouts and open prefixes,
   makes canonical output minor-specific, marks eligible records in the registry from first
   release and normalizes decoded values for semantic keys. `roadmap.md:92–100` replaces
   W7 `roadmap.md:92–97` with the named `ViewTurn` open-event fixture, omission/default,
   explicit false/true, following-event, padding and suffix cases, plus the fixed
   `raster.effect@1` refusal. `kinds.md:2102–2103` already marks eligible records open in
   the registry, so no edit was needed there.

4. **R07 — applied.** `engine.md:181–189` replaces W7 `engine.md:181–185` with package
   integrity and reader checks before slot comparison, typed refusal, data-only handling
   and separate static readability/qualification. `adapter.md:1614–1623` replaces W7
   `adapter.md:1614–1619` with the public binder, one-field offer mutations, data-only,
   Wasm/native alternatives, positive slots and null-binder control.

5. **R15 — applied.** `permissions.md:1488–1496,1527–1534` replaces W7
   `permissions.md:1487–1499,1524–1529` with the shared format-1 codec, frozen field
   encodings and signed fixture, exact pack/host/inspector cases and prior-format
   compatibility. `tooling.md:770–773` extends W7's licence pack description at
   `tooling.md:762–768,802` to use the shared codec and compare output to the frozen fixture.

6. **R08 — applied.** `tooling.md:606–614` replaces W7 `tooling.md:606–617` with an
   archive-derived supported-release inventory, paired package/offer inputs, missing-input
   failure and the all-pairs baseline. `roadmap.md:106–110` extends W7 `roadmap.md:103–106`
   to remove one supported prior package and require missing evidence, then restore inputs
   and path for a clean pass.

7. **R14 — applied in permitted chapters.** `persistence.md:1377–1387` replaces W7
   `persistence.md:1377–1388` with exact-pair-only access, `Unsupported` and `Conflict`
   behavior, separately authorized conversion and the atomic private fixture switch,
   rollback and expiry checks. **Reported:** S5 also requires `sdk.md:4549–4552` to expose
   `Unsupported` on index and vector operations; `sdk.md` is outside the authorized edit
   list, so that API gap remains. Existing `permissions.md:1091–1092` already requires the
   schema and generation checks before retained access. Existing engine/tooling schema-pair
   declarations were reviewed and did not need edits.

## Validation and limits

The required joins command exited 0 before and after. The before snapshot was made from
`HEAD:docs` in `~/.cache/K3-1213/base/docs`; its output and the working docs output are
byte-identical, SHA-256 `c405713a09521b6d2f74abed6e6079146f7b29fae96e8fc00be71f775a16f73d`.
No output diff lines. Fixed-string checks found each of the seven representative replacement
sentences once.

No implementation or app behavior was run. Platform trust/expiry, peer fencing, decoder
registration and lazy parsing, public binder behavior, licence signing, archived release
inventory, store conversion and the SDK error surface remain unverified. The requested UI,
compute and SDK edits could not be made because those files are outside the authorized list.
