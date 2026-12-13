# FigCraft workflow checks

12 December 2026 · Pass 09 · [FigCraft](../../apps/figcraft.md) · [Operation census](../figma-ops.md)

These are proposed checks for all 100 [inventory tasks](../../../redesign/apps/figcraft.tsv), including the
access and recreation requirements behind each [earlier group](../../../redesign/pair/studio.md).
Keep the IDs and tasks distinct from the 311 editor operations and the
[17 product assessments](../../apps/figcraft.md#82-the-checked-rows).
An operation ID points to a related requirement or a useful boundary test. It never establishes that a named
product performs the task through that route. No runtime or full product has been verified.

## Evidence and limits

The additional manual checks below concern specific outcomes. All other product-specific behavior remains
an inventory assumption unless separately supported in the [earlier check](vector-fig.md). FG006 and FG072
retain the inventory’s provenance caveat. Treat the local versions of hosted tasks as intentionally narrower.

- FG001. The [icon guide](https://iconify.design/docs/design/figma/) describes keyword search,
  component or frame import and colour choice for suitable glyphs. Test those separately from obtaining
  a catalogue. A successful offline lookup says nothing about live search.
- FG021. [Export by token set](https://docs.tokens.studio/figma/export/token-sets) creates a collection
  per exported set. It cannot create modes within a collection on this path. Missing collection creation
  already matters without adding a theme requirement. S59 tests the separate native mode import route.
- FG080. The [contrast guide](https://www.getstark.co/support/getting-started/using-the-contrast-checker/)
  prioritizes text in the foreground. Compare text against its button as well as a selection where the
  user explicitly chooses two other colours. The guide alone cannot prove our sample or annotation APIs.
- FG092–095. The [widget guide](https://help.figma.com/hc/en-us/articles/4410047809431-Use-widgets-in-files)
  establishes visibility and edit access. The
  [meeting board](https://help.figma.com/hc/en-us/articles/14942424871575-Create-your-first-meeting-board-in-FigJam)
  supplies the portrait case. Neither establishes the poll’s confidentiality, a shared deadline or the
  timeline’s merge behavior.
  [Native voting](https://help.figma.com/hc/en-us/articles/9359912208663-Run-voting-sessions-in-FigJam)
  tests a different requirement.
- FG098–100. The [issue workflow](https://help.figma.com/hc/en-us/articles/360039827834-Jira-and-Figma)
  converts notes to issues. The [project widget](https://help.figma.com/hc/en-us/articles/360061900153-Asana-and-Figma)
  can sync edits back to a service. Neither is satisfied by a local card. The cited
  [meeting guide](https://help.figma.com/hc/en-us/articles/8538436879767-Run-meetings-in-FigJam)
  did not substantiate the specific FG100 integration in this review.

## How to run the proposed checks

Use the [SDK](../../sdk.md), [host offer](../../apps/figcraft.md#2-the-offer) and
[census assumptions](../figma-ops.md#shared-assumptions). The route column names required entries and access,
including missing operations. Apply permissions separately to each call. R reads the scoped document,
E edits it, P proposes a reviewed change, M reads authorized media, F uses a picked file or approved location
and C writes plain clipboard text on a gesture. W denotes the acting editor’s own widget record under
`shared@1`. It is **not a permission**. A declared insert or general edit needs its own authority.

Source means `asset.source`, connector means `data.connector`, import and export mean `io.importer` and
`io.exporter`. These receive only approved streams or sinks. A separate file operation requires its own
grant. Object, chart, field and widget use their respective Element kinds. Tool means `tool.pointer`,
panel and lane use the corresponding UI slots. Checker means `doc.checker` unless marked text.
Effect and generator here are raster kinds. Timer means `hook.timer`. Verify required operations on both
targets before offering a route. A native binding in another app carries no weight.

For each write check one grouped undo, locked and stale targets and a reopen with the entry disabled.
Keep committed native edits visible. Elements need readable fallbacks. Preserve the original on rejected
import or failed migration. For every output require either the chosen publication and receipt or an explicit
failure. A declined review changes nothing. For every selection read check an inaccessible sibling with the
same display name. Enforce the [limits](../../limits.md) at the input, draft, render and output boundaries.
Run the [concurrent vote and tuple tests](../figma-ops.md#what-to-challenge-first) as separate controls.

## Where the checks overlap

Split the Related operations cell on spaces. The 100 rows contain 195 references to 100 distinct operations.
Count a workflow once per initial letter. A single row can cross several areas. These are selected links,
so the counts describe test scope only. They cannot measure how many products a change would unblock.

| Area | Workflow IDs | Distinct operations | First comparison |
|---|---:|---:|---|
| A · Authoring | 37 | 24 | Static placement versus reflow after a width change |
| S · Design systems | 30 | 27 | A new value versus removing an override and inheriting again |
| H · Handoff | 24 | 15 | Visible pixels versus editable structure and declared output losses |
| W · Boards | 19 | 25 | Merged records versus the picture on a peer without the package |
| F · Prototypes | 9 | 7 | A drawn edge versus playback and timed capture |
| O · Collaboration | 2 | 2 | File identity versus imported content or a local navigation target |

The small O overlap is intentional. Many collaboration operations stay with the host. Run O06–08 and
O13–21 as cross-cutting controls for shared edits even when a row lists only its particular object operation.

## Individual checks

### Content, selection and repair

| Inventory task | Route | Related operations | Required result or gap |
|---|---|---|---|
| FG001 Iconify · Search icon families and insert an editable vector | source command EF | A35 | Search a local index and decode one icon into editable paths inside a transformed frame. A reparent during preview cancels insertion. No live catalogue. |
| FG002 Unsplash · Fill selected image slots with stock photographs | source command REF | A63 A64 | Pick approved photographs and stage attribution with each fill. Verify crop retention or flag that loss before replacement. No stock search. |
| FG003 Content Reel · Populate mockups with reusable strings images and icons | source command REF | A35 A49 A63 | Map ordered text, icon and image slots to one local collection. Reject a missing image before changing any text. Team collections stay unavailable. |
| FG004 Lorem Ipsum by divRIOTS · Fill selected text boxes with dummy copy | command RE | A49 | Replace only the chosen ranges with generated text. Check mixed emphasis and a grapheme crossing the requested boundary. |
| FG005 User Profile · Fill profile mockups with generated avatars | command RE | A64 | Seed assignments from stable slot keys and packaged portraits. Reorder siblings and check the same assignments and crop preview. |
| FG006 UI Faces · Fill multiple avatar placeholders with portraits | source command REF | A63 A64 | Bound thumbnail decoding before placing chosen portraits. Reject an oversized final item atomically. Crop preservation remains open. |
| FG007 Faker · Populate mockups with generated fake values | command RE | A12 | Generate typed sample values from a seed in the recorded order. Change the live selection mid-preview and reject retargeting. |
| FG008 SPELLL · Find spelling issues in design copy | text checker RP | A49 | Scan visible text against a local dictionary. A peer insertion invalidates a stale correction without touching adjacent runs. |
| FG009 Font Replacer · Replace a font used across selected designs | command RE | A49 | Resolve requested family and weight through font handles. Report missing faces before replacing any matching run. Never enumerate paths. |
| FG010 Typescales · Build a type scale from a base size and ratio | command RE | S34 | Create local styles from a finite, positive ratio and an available face. Verify the preview still matches the resolved face on commit. |
| FG011 Text Styles Generator · Generate reusable text styles from text layers | command RE | S34 S40 | Read each distinct run and preview name collisions. A conflicting style added by a peer prevents silent overwrite. |
| FG012 Better Font Picker · Compare font options with previews before applying a face | panel command RE | A49 | Preview the same shaped text across resolved faces. A missing face or unsupported shaping trial must be visible before applying. |
| FG013 Similayer · Select layers matching chosen properties of a seed layer | command RE | A10 A11 | Filter a granted page by the seed’s projected fields. Reject stale matches on selection. No document history or unrelated page access. |
| FG014 Rename It · Bulk rename frames in canvas or layer order | command RE | A12 A13 | Compare page-space order with tree order on overlapping frames. Freeze the chosen order and commit 1,001 names in one list. |
| FG015 Design Lint · Find design layers with missing or inconsistent styles | checker RP | S11 S35 | Resolve linked and inline styles separately. Retire stale findings on commit. Reject an accepted repair if its target was rebound. |
| FG016 Find and Replace Colors · Replace matching colors across a selection | command RE | A59 S36 | Match tagged colour and opacity independently. Replace selected uses only. Never edit an unselected source style through an instance. |

### Design systems

| Inventory task | Route | Related operations | Required result or gap |
|---|---|---|---|
| FG017 Styler · Promote layer properties into reusable named styles | command RE | S33 S35 | Create and apply a checked style in one draft. Require a usable draft definition reference and an explicit collision result. |
| FG018 Batch Styler · Update multiple color or typography styles together | command RE | S39 | Count dependent bindings without widening the grant. Missing in-place style update blocks atomic multi-style editing. Recreating IDs is lossy. |
| FG019 Design System Organizer · Audit and swap styles variables and components in bulk | panel command RE | S15 S16 S70 | Plan against admitted definitions. Require a complete override map for nested swaps. Equal display names and removed keys must halt review. |
| FG020 Styles & Variables Organizer · Organize local variables and styles with consistent names | command RE | S38 S41 | Preview local collection and style renames with identity intact. Picker hierarchy edits remain unspecified. Check collisions after normalization. |
| FG021 Tokens Studio for Figma · Map token sets and themes into editable components and variables | connector command REF | S41 S43 S54 S59 | Diff picked token sets. Reject a cycle before writes. Creating a collection per set and importing multiple modes are separate gaps. No repository sync. |
| FG022 Styles to Variables · Turn existing styles into variables and bind corresponding properties | command RE | S33 S42 S49 | Reuse a like-typed local token only after comparing resolved mode values. Missing field bindings must leave the original style applied. |
| FG023 Export/Import Variables · Move variables between files via a saved representation | export import REF | O12 S59 S60 | Round-trip selected local collections via a chosen file. Require an old-to-new alias map and collection constructor. No access to the other live file. |
| FG024 variables2css · Export design variables as CSS custom properties | export R | S44 S60 | Stage named CSS properties for the chosen modes. Detect collisions after escaping two distinct names. Leave the destination unchanged on failure. |
| FG025 Color Variables Style Guide · Generate a canvas guide for color variables | command RE | A59 S47 S56 | Resolve colours by mode into a new guide frame. Check labels and swatches after a mode rename. A static swatch loses its token link. |
| FG026 Kigen · Apply or transfer design tokens across variable collections | import command REF | S43 S54 | Map picked collections by stable ID and type. Refuse a missing destination mode and cycles across existing aliases before rebinding. |
| FG027 Master · Relink instances to a shared component definition | command RE | S15 S16 S28 | Freeze expected definitions and overrides. Reject a non-existent variant combination before relinking. Report each incompatible override. |
| FG028 Instance Finder · Find instances of a component across a design | panel R | S06 S11 | Page instances by definition identity on opted-in pages. Reveal a checked match locally. Do not follow an imported source into another file. |
| FG029 Specs Classic · Generate a component specification sheet for handoff | command RE | H01 H04 S11 | Generate a labelled frame from granted definitions. Flag inaccessible variants instead of inferring their properties from sibling names. |
| FG030 Storybook Connect · Associate a component with its implemented story | command RE | S03 | Keep a user-entered story link inert. Missing component documentation fields prevent native association. A private bag cannot substitute for it. |

### Data and charts

| Inventory task | Route | Related operations | Required result or gap |
|---|---|---|---|
| FG031 Google Sheets Sync · Refresh repeating layouts from a spreadsheet keyed by columns | connector command REF | W39 S27 | Diff a picked CSV by row key and named slot. Reject duplicate keys. A later refresh requires a valid location or a new pick. |
| FG032 data.to.design · Populate design templates with structured product rows | connector command REF | A63 S28 S31 | Resolve each imported row’s text, image and variant targets together. A missing image or unmatched variant leaves the previous row intact. |
| FG033 Data Lab · Populate selections with real or generated data values | command REF | A12 S42 | Validate field types before mapping selected data or seeded samples. A numeric string and an absent field must stay distinguishable. |
| FG034 Table Creator by Gavin McFarland · Build a resizable editable table aligned to a design system | object command RE | A32 A33 S31 | Generate keyed native cell children from a granted definition. Resize and reorder. Refuse deletion of an edited slot. Native slot and span edits remain open. |
| FG035 Table Generator & Creator · Lay out a tabular grid on a shared board | object command RE | W39 W41 W42 | Fit entered rows within the board view. Check independent cell edits after concurrent reorder. FigCraft’s read projection cannot write table structure. |
| FG036 CSV Populate · Drive text fills directly from a CSV file | command REF | A49 | Validate delimiter, encoding and quoted newlines before the range edit. A malformed final record leaves earlier layers unchanged. |
| FG037 JSON to Figma · Use JSON fields as data in a design | command REF | S27 | Check depth and field paths in picked JSON. Preview null and missing values separately. Reject a type mismatch before patching. |
| FG038 Chart by Chart Plugin · Create or update editable charts from tabular data | connector chart REF | W39 W42 | Persist the mapping and last validated rows. A reordered refresh preserves mapped native overrides. Duplicate keys leave the old snapshot intact. Guest mark editing and chart creation are gaps. |
| FG039 FigmaCharts · Visualize data using chart presets and token palettes | chart export REF | S56 H20 | Bind series roles to a local preset and palette. Change colour mode before export and compare every mark to the new resolved palette. |
| FG040 Datavizer · Generate charts from data for a design deliverable | chart RE | W39 | Preview typed columns and axis labels from entered data. Require confirmation on mixed units. The saved fallback must still show the approved range. |
| FG041 Map Chart · Build a map chart for geographic data | command REF | A59 | Join chosen geographic keys to bundled outlines. Flag ambiguous place names before applying paint. No background tile requests. |

### Connectors and prototypes

| Inventory task | Route | Related operations | Required result or gap |
|---|---|---|---|
| FG042 Autoflow · Route flow arrows between frames and refresh on moves | object tool RE | W33 W37 | After moving an endpoint, reroute against scoped obstacles. Host anchor following alone does not prove obstacle routing after a remote move. |
| FG043 Arrow Connector · Draw connectors between selected objects | object tool RE | W33 W34 | Snap to two selected node anchors. Delete and recreate one with a matching name. Keep the broken end visible without reconnecting. |
| FG044 Simpleflow · Link screens to describe a user flow | object command RE | W33 F05 | Save a labelled edge between frame references. It must follow layout and remain editable. A drawn arrow establishes no playback action. |
| FG045 Mermaid in Figma · Turn diagram text into an editable diagram | import E | W38 | Parse bounded diagram text into keyed nodes and editable edges. Reject unknown syntax with a location. Verify a later label change preserves both incident links. |
| FG046 Visual Sitemap · Lay out a hierarchy of pages as a sitemap | import EF | W33 | Validate a chosen hierarchy before creating the subtree. Refuse a cycle and keep node labels editable after reopen. |
| FG047 ProtoPie · Transfer design layers to an interactive prototype project | export RM | F05 F09 | Write selected frame geometry, text and authorized assets. Enumerate missing interactive states in the artifact. No direct project transfer. |
| FG048 Axure · Bring design layers into a separate prototyping workflow | export R | A03 A14 | Serialize local and page transforms of a nested selection. Native project adoption remains unproved. Do not replace the hierarchy with a screenshot. |
| FG049 Prototyper · Add behavior to a static screen prototype | command RE | F05 F29 F30 | Patch an ordered action list and start a fresh preview twice. Change the condition in only one run. Neither assignment may survive exit. D135 excludes device, media and overlay actions. |
| FG050 Interactive Input Fields · Prototype a screen with text inputs | field RE | F08 | Place a labelled field with a readable fallback. Verify validation and focus in presentation. Typed text must disappear on exit. No system keyboard capture. |

### Handoff and import

| Inventory task | Route | Related operations | Required result or gap |
|---|---|---|---|
| FG051 html.to.design · Import a web capture as editable frames text and assets | import EF | A23 A49 S03 | Map a picked inert capture to frames, text and local assets. Report unsupported flow and missing fonts. Never resolve a remote reference or execute captured content. |
| FG052 Figma to Code · Generate implementation code from a selected design | export R | A24 H02 H03 | Emit a versioned local code artifact. Compare nested fixed and wrapped layouts at a second width. Mark absent layout policies in the loss report. |
| FG053 Anima · Turn UI designs into a handoff code bundle | export RM | A25 F05 H18 | Bundle scoped assets and responsive rules together. Missing interactions and reflow policies must be declared. No remote generator. |
| FG054 Builder.io · Turn a design into frontend implementation | export R | S11 S24 | Map selected component properties through a reviewed local table. Refuse ambiguous mappings. Nested property exposure and hosted conversion remain outside the route. |
| FG055 Zeplin · Deliver organized designs assets and specs to engineers | export RM | H01 H15 H18 | Group specs and rendered assets by checked frame identity. Report unavailable settings instead of assuming one size for all frames. |
| FG056 DesignDoc [Spectral] · Create measurements and annotations for developer handoff | object command RE | H04 H06 | Anchor dimensions to two granted layers. Change layout after measurement and compare the saved label. Private preview cancellation creates no object. |
| FG057 Inspect Styles · Inspect selected style values as CSS and SVG | panel RC | H02 H03 H26 | Show computed CSS and serialized vector markup. Copy only plain text on the invoking gesture. A linked library paint cannot expose the source document. |
| FG058 Figma Exporter · Export design assets at platform-specific sizes and formats | export RM | H20 H21 H22 | Stage two scales of a clipped frame together. Cancel while staging the second, before handoff, and check that neither becomes visible. Keep profile and trim in the render request. |
| FG059 TinyImage Compressor · Compress and export selected visual assets | export RM | H16 H23 | Encode a bounded pixel source, then compare the decoded output with the preview. Reject a missing profile or codec before publishing. |
| FG060 pdf.to.design · Convert a PDF page to editable design layers | import EF | A35 A49 A63 | Decode one chosen page into editable paths, glyphs and images. Report unsupported fonts and raster substitutions. No active document behavior. |

### Artwork and motion

| Inventory task | Route | Related operations | Required result or gap |
|---|---|---|---|
| FG061 To Path · Arrange objects or text along an editable curve | tool command RE | A37 H27 | Measure arc length and place scoped objects on the contour. Recheck changed topology. Missing positioned glyph runs limit editable curved text. |
| FG062 Blobs · Generate organic shapes as editable vectors | command E | A35 A38 | Generate a seeded closed contour at a granted insertion point. Repeat at the same seed, check equal handles, cancel without leaving a shape. |
| FG063 Skew · Preview and apply a skew to selected shapes | command RE | A16 A41 | Preview skew in the local basis. Replace supported path geometry only after a revision check. Reject unsupported non-path transforms. |
| FG064 Easing Gradients · Create smooth customized gradient transitions | command RE | A62 | Generate a bounded gradient from interpolation controls. Compare endpoints and intermediate colours. In-place stop editing remains unspecified. |
| FG065 Noise & Texture · Add generated textures to a design | generator E | A65 | Bind a seeded generated fill. Compare a whole render with a tiled render across the seam. Keep the preview separate from saved pixels. |
| FG066 Color Palettes · Choose a coordinated palette and apply colors to designs | source command RE | A59 S36 | Resolve local palette colours in the target space. Verify alpha across two differently tagged fills. No catalogue requests. |
| FG067 Supa Palette · Build and manage reusable color scales | command RE | S33 S39 | Create a named scale and swatches. Rename and refresh without breaking references. Updating a shared local style in place is still missing. |
| FG068 Brandfetch · Place brand logos and use their color references | source command EF | A35 S33 | Validate the selected logo pack and associated colours before placement. Keep an unsupported logo out of the draft. No brand lookup. |
| FG069 Phosphor Icons · Insert a consistent icon family by style and weight | source command E | A35 A59 | Choose a packaged style and weight by key. Insert editable paths in the chosen parent and verify current-colour mapping after reopen. |
| FG070 Material Symbols · Choose variable icons by fill weight and grade | source command E | A35 H27 | Request outlines of the chosen bundled glyph. Verify independent fill, grade and weight coordinates. Missing variable-axis selection cannot be approximated silently. |
| FG071 3dicons by Vijay Verma · Place rendered 3D illustrations into interface screens | source command EF | A63 | Decode one local render into the selected parent. Check transparency and bounds without creating a live 3D scene. |
| FG072 Remove BG · Isolate a subject from its background for a mockup | job command RME | A68 | Bind only the selected image to a qualified offline model. Review its mask beside the unchanged source. No model qualification or service access is established. |
| FG073 Artboard Mockups and Animations · Place selected artwork into device and branding mockups | effect command RMEF | H20 | Warp an approved frame snapshot into four template corners. Refuse a degenerate map and keep the previous preview. No live link or hosted templates. |
| FG074 Mockuuups Studio · Preview a screen inside a presentation mockup | panel RM | H16 H20 | Place a read-only frame preview in the chosen local mockup. Close the panel and compare the original document revision. No hidden copy. |
| FG075 Figmotion · Animate design layers with editable keyframes | command lane RE | F22 | Edit two keys through stable motion targets at mapped times. Move one across a neighbour and verify easing after reopen. A prototype edge is a separate binding. |
| FG076 LottieFiles · Bring a motion asset into a design and export motion | import export REF | F09 | Read a local motion subset, report unsupported interactions and round-trip keyed time. Refuse an unsupported required feature before replacing output. |
| FG077 Jitter · Hand layers off for motion graphics work | export RM | H02 H18 | Stage paths, type, authorized images and explicit time units. Verify transform and duration after reimport. A live external session is outside the offer. |
| FG078 Bannerify Banner Studio · Generate multi-size animated banners for delivery | export job RM | A24 H21 | Sample two banner sizes at the same mapped instants. Flag clipped text after resize. One publication must include both sizes or neither. |
| FG079 Export to GIF/Video · Record a prototype flow to GIF or video | export job RM | F04 F30 | Record a chosen flow at deterministic times with no editor chrome. A codec cannot supply the missing replayable interaction trace. |

### Accessibility

| Inventory task | Route | Related operations | Required result or gap |
|---|---|---|---|
| FG080 Stark · Audit contrast and document intended accessibility semantics | checker RPM | H01 H06 | Use admitted statistics for composited contrast. Test text on a button over a third colour. Review semantic marks separately from visual findings. No checker pixel read. |
| FG081 Contrast by Roman Nurik · Check contrast of text and overlapping backgrounds | panel RM | H02 | Resolve the foreground and actual overlapping backdrop. Use admitted statistics. If the backdrop lies outside the grant, report unavailable. |
| FG082 Focus Orderer by Tiffany Chen · Annotate and reorder intended keyboard navigation stops | object command RE | H04 H06 | Store intended focus order as owned links. Move one stop and delete another. Flag dangling targets. Do not change the host’s own keyboard order. |
| FG083 Able · Compare selected colors while changing selections | panel R | S36 H02 | Coalesce selection changes and compare two resolved colours. Drop an old preview after a selection generation changes. |
| FG084 Color Blind by Sam Mason · Preview how color-vision differences affect the selected design | panel RM | H20 | Simulate colour perception on the admitted frame buffer. Label each view and discard it on close. Confirm no saved layer or automatic export. |
| FG085 Include by eBay · Annotate designs with reading order headings and touch targets | object command RE | H06 H07 | Generate visible reading-order, heading and target markers bound to their layers. Check a moved layer on a peer without the package. Native semantics remain unproved. |
| FG086 axe for Designers · Find accessible contrast target-size and structure issues in designs | checker RPM | H01 H02 | Report undersized targets and missing structure alongside contrast. Accept only reviewed in-scope marks. Report unprojected semantics as unknown. |
| FG087 Accessibility Design Tools (Second Edition) by SAP · Specify intended landmarks headings and navigation order | object export RE | H06 H26 | Validate an ordered landmark graph. Reject cycles. Verify labels and order in the printed rendition without claiming native accessibility tags. |
| FG088 Text Resizer · Check whether enlarged text fits an interface layout | checker RP | A25 A56 | Request a private enlarged-type layout trial. Measure actual clipping after reflow. A scaled screenshot fails. Withhold the result without a host trial. |
| FG089 Adee Comprehensive Accessibility Tool · Inspect visual accessibility using contrast and simulation | checker RPM, transform | H02 H20 | Require M for picture statistics. A separate transform simulates appearance. Declining measurement leaves only supported findings. Persist marks only after review. |

### Shared board workflows

| Inventory task | Route | Related operations | Required result or gap |
|---|---|---|---|
| FG090 FigJenda · Run a workshop agenda with timed steps on a shared board | widget timer W | W28 W29 W30 | Require a shared deadline and facilitator rule. Exercise an offline pause and an old expiry after deletion. No admitted shared clock contract yet. |
| FG091 Rock Paper Scissors by Alex Einarsson · Play a small shared game to choose who goes first | widget W | W20 W23 | Try to inspect a committed choice before the other actor replies. D112 rules out blind simultaneous reveal. Keep this entry unavailable. |
| FG092 lil poll · Gather team choices on an embedded poll | widget W | W16 W24 | Test two concurrent authors, a retry, conditional undo and a peer without the entry. Require a current or visibly stale total. No evidence of a private ballot. |
| FG093 Alignment Scale · Collect team sentiment along a visible scale | widget W | W03 W25 | Bind a choice to an option key. Reorder the scale during keyboard activation. Preserve actor identity and reject a removed option. |
| FG094 Photo Booth · Add personal portraits for an on-board roll call | widget command WEF | W13 | Accept only an explicitly picked photo with a separate preview and affirmative placement. No camera permission or capture route. |
| FG095 Timeline widget · Plan a team's timeline on the meeting board | widget W | W17 W25 | Edit separate dated items concurrently, then edit the same item from two accounts. Per-author records alone cannot establish a shared task owner or conflict rule. |
| FG096 RAG Status by Edward Battistini · Show a team-visible status indicator in a design | widget W | W02 W03 | Choose a labelled status and show it on an inert peer. Two simultaneous authors need one defined winning status. Per-actor choices alone do not decide it. |
| FG097 Navigate by Emin Sinani · Give reviewers buttons to navigate design destinations | widget command WR | O22 F05 | Resolve an admitted local destination on activation. A deleted target cancels focus. No guest navigation from an unbound widget or external URL. |
| FG098 Jira widget · Turn notes into issue cards or review existing issues on board | widget command WREF | W40 W46 | Materialize cards from a chosen issue export. Missing sticky targets block native conversion. Reject live issue creation and preserve notes on failure. |
| FG099 Asana widget · Review a task or project card on a shared canvas | widget command WEF | W45 W47 W48 | Display an explicitly imported task snapshot with an inert link and source date. Editing the card cannot sync an assignee or fetch changes. |
| FG100 Coda widget · Turn workshop outcomes into task-management entries | widget export WREF | W39 W43 | Serialize chosen task rows and show a saved card. No account action or automatic refresh. Mark unavailable board note projections explicitly. |
