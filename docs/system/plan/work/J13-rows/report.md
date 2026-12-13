# J13 · X13 join proposals

**18 new rows** across NoteCraft (3), StencilCraft (4) and Craft Anything (11). The 300 installed rows are byte-identical. Five rows record policy refusals. Four more are blocked by missing host routes. Seven are paper and two are partial. The app behavior remains unverified. [X13](../../README.md) · [S13](../S13-samples.tsv) · [S13V](../S13V-blind-map.tsv)

| Row | Operation | Seam | Status | Source case |
|---|---|---|---|---|
| NC144 | Note link completion | NC-04, NC-23, NC-25 | paper | [Quick Links][quick] |
| NC145 | Editor view options | NC-04, NC-17 | paper | [Extra Markdown editor settings][settings] |
| NC146 | External VCS history and restore | NC-32 | blocked (refused) | [Version Control][vcs] |
| ST163 | Spatial toolpath | ST-08, ST-09 | blocked | [Keyhole Toolpath][keyhole] |
| ST164 | Editable job setup report | ST-08, ST-07 | paper | [Job Setup Sheet Editor][sheet] |
| ST165 | Live lettering rewrite | ST-20, ST-01 | partial | [Autoquote][scribus] |
| ST166 | Named document colours and CSV | ST-06, ST-03, ST-11 | blocked | [ColorChart, csv2color, color2csv][scribus] |
| CA134 | Visual comparison with masks | CA-13, CA-14, CA-26, CA-11, CA-10 | paper | [Playwright][playwright], [BackstopJS][backstop] |
| CA135 | Accessibility on supplied capture | CA-15, CA-13, CA-11, CA-10, CA-25 | paper | [Pa11y][pa11y] |
| CA136 | Accessibility with live browser or fetch | CA-15, CA-13, CA-09 | blocked (refused) | [Pa11y][pa11y] |
| CA137 | Compare supplied console runs | CA-17, CA-11, CA-18, CA-25 | paper | [neotest output][neotest] |
| CA138 | Judge supplied game self-test | CA-23, CA-11, CA-18, CA-25 | paper | [neotest summary][neotest] |
| CA139 | Live source caret expansion | CA-19, CA-29 | blocked | [Emmet][emmet] |
| CA140 | Reviewed expansion of a selected byte range | CA-20, CA-24, CA-05 | partial | [Emmet][emmet] |
| CA141 | Move and delete project members | CA-20, CA-24, CA-05 | blocked | [SideBarEnhancements][sidebar] |
| CA142 | Upload activity | CA-07, CA-12 | blocked (refused) | [WakaTime][wakatime] |
| CA143 | Launch external linter | CA-09, CA-11 | blocked (refused) | [SublimeLinter][linter] |
| CA144 | Launch a test runner | CA-09, CA-17, CA-23 | blocked (refused) | [neotest run][neotest] |

**Five merged groups, six redundant labels or cases combined.** Editor view options/settings, VCS repository transaction/history and restore, job sheet report/setup sheet edit, swatch library/document colour enumeration/named-colour CSV round trip, and the two visual evidence cases. The native execution rule covers external VCS, browser, linter and test-runner launch. RULES 16 covers the network refusals.

**Existing coverage.** NC125 already models editable TeX source. NoteCraft renders it locally (`preview.rs:1725`), and `element.object` defines the editable equation with a saved rendition (`kinds.md:1834`). The public example's external renderer is refused. NC102 models editable Code insertion. Native highlighting and numbering use `pageedit.rs:3305–3349`. NC074 covers explicit link insertion. Its per-keystroke counterpart still needs NC144 because `inline@1` is offered only to WC and MA. [Equation Editor][equation] · [Source View][code] · [Quick Links][quick]

**Host limits.** ST111 and ST112 use `cad::toolpath`, which can represent spatial curves. ST-08 stores a planar `BezPath` and lacks a depth route. ST127 produces outlines. ST165 uses `text::rewriterange` with the live lettering edit instead. ST-06 holds display RGB and lacks a named ink collection. CA002 covers reviewed replacement. `patch::stage` accepts Create and Replace, leaving move/delete blocked. CA-19 displays read-only tool output. CA140 uses an explicit file range and the existing approval path.

**Source pins and checks.** App checkout HEADs were `8174be764a94` (NC), `8d34572e4c9f` (ST), and `bdcc20430428` (CA). All 31 used seam symbols occur at these HEADs. The stock `seams` command verified 780 registered pins. Stock `joins` passed the installed baseline and rejected all three supplements at their first new IDs. The product sample caps each study at 100 IDs (`tools/xtask/src/products.rs:267`), and `joins.rs:427` enforces membership. The same binary passed the 18 new row bodies under temporary sample IDs in a scratch copy. The final files retain their new IDs. The requested gates directory was absent. Checks ran on 2026-12-13 at 16:03 UTC.

[quick]: https://joplinapp.org/plugins/plugin/com.whatever.quick-links/
[settings]: https://joplinapp.org/plugins/plugin/io.github.personalizedrefrigerator.codemirror6-settings/
[vcs]: https://zim-wiki.org/manual/Plugins/Version_Control.html
[equation]: https://zim-wiki.org/manual/Plugins/Equation_Editor.html
[code]: https://zim-wiki.org/manual/Plugins/Source_View.html
[keyhole]: https://docs.vectric.com/docs/V12.0/Aspire/ENU/Help/form/keyhole-toolpath/index.html
[sheet]: https://docs.vectric.com/docs/V12.0/Aspire/ENU/Help/form/job-setup-sheet-editor/index.html
[scribus]: https://raw.githubusercontent.com/scribusproject/scribus/master/doc/en/scripter2.html
[playwright]: https://playwright.dev/docs/test-snapshots
[backstop]: https://github.com/garris/BackstopJS
[pa11y]: https://github.com/pa11y/pa11y
[neotest]: https://github.com/nvim-neotest/neotest
[emmet]: https://packagecontrol.io/packages/Emmet
[sidebar]: https://packagecontrol.io/packages/SideBarEnhancements
[wakatime]: https://packagecontrol.io/packages/WakaTime
[linter]: https://packagecontrol.io/packages/SublimeLinter
