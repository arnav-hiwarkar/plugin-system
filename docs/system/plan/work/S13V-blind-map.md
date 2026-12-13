# S13V blind map

2026-12-13 15:52 UTC. Mapped all 30 entries from the supplied blind case list against the host join tables. Full/excerpt labels reflect that list; I did not independently reopen case URLs, so those details remain unverified beyond the supplied text.

| Host | Mapped | New operation | Refused |
|---|---:|---:|---:|
| notecraft | 6 | 4 | 0 |
| stencilcraft | 6 | 4 | 0 |
| craft-anything | 5 | 1 | 4 |

Notecraft and StencilCraft land in the 6–7 band: add rows for the missing operations. Craft-Anything is below 6 and needs replacement rows for its missing caret edit surface. Refusals are excluded from mapped counts.

The hard counterexamples are SublimeLinter and neotest, which require process launch, and WakaTime, which sends activity over the network. Pa11y is also marked refused because browser/process launch and remote-page checks exceed the allowed native and network access. RULES 16 forbids network; the native rule forbids process launch.

Every new case and missing operation is listed in the TSV: notecraft `editor-view-settings`, `vcs-history-and-restore`, `equation-source-object`, `code-block-view`; stencilcraft `job-setup-sheet-edit`, `document-colour-enumeration`, `named-colour-csv-roundtrip`; craft-anything `caret-edit-surface`.
