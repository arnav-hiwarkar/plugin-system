# Plugin ecosystem failures

13 December 2026

This is research for the design, not a plan of record. See [the spine](../00-spine.md).

## Scope and evidence

The census has 55 public incidents and documented failure patterns across eight ecosystems. It is a selected
sample of failure mechanisms. There is no denominator for estimating how often they happen. A download, an
install, an exposed user and a confirmed victim are different measures. Where a source gives no scale, the entry
leaves it unknown. Where a vendor gives recovery instructions without a product fix, the entry says so.

Each entry gives its evidence type, the classes it bears on and the public page read. An advisory can establish
an exposed behavior without establishing exploitation. A vendor's disclosed data transfer establishes that path
and leaves misuse unverified. A lack of published response means that the cited material gave none.

Design grades apply to the written API 4 contract. Later [lead decisions](../decisions.md) supersede earlier ones.
The live [plan](../plan/README.md) and [ledger](../plan/LEDGER.md) distinguish source traces, measured probes and
open objections. Each grade below names the protection it covers and the loss it leaves. An existing app's old
path can violate a new rule on paper. An isolated probe can disprove a timing claim without qualifying a host.

## Public failure census

### Audio hosts

- **AU01 · Ableton Live scan crash (pattern, C02/C03).** Selecting a directory with unrelated Windows libraries
  can crash startup. File type alone is an inadequate plugin boundary. Ableton documents a launch mode that
  skips scanning and asks users to narrow the directory. That launch leaves their plugins unavailable.
  [Ableton support](https://help.ableton.com/hc/en-us/articles/209773245-Live-crashes-during-startup-after-selecting-a-custom-VST-folder-Windows) (read 13 December 2026).

- **AU02 · Steinberg slow scans (pattern, C03/C13).** Cubase, Nuendo, Dorico or WaveLab can spend a long time
  starting even with a scan cache. Steinberg found Windows Security can slow the scanner's file access. Its
  support page offers a narrowly scoped exclusion as a workaround. It gives no population or startup timings.
  [Steinberg support](https://helpcenter.steinberg.de/hc/en-us/articles/18208450029330-Slow-VST-plug-in-scanning-on-Windows) (read 13 December 2026).

- **AU03 · Bitwig crash domains (pattern, C02/C16).** One plug-in can take down the audio engine in the shared
  mode, or its peers in a joint plug-in process. Bitwig offers isolation per vendor, plug-in or instance and a
  reload control at the failed device. The choice trades resource use for how much playback a fault interrupts.
  [Bitwig Studio guide](https://www.bitwig.com/userguide/latest/vst_plug-in_handling_and_options/) (read 13 December 2026).

- **AU04 · Cubase blocklist (pattern, C02/C03).** Some installed binaries destabilize or crash the host. Cubase
  keeps such plugins off a load path with a visible blocklist. The user can reactivate an entry, taking on the
  risk again. The manual gives neither a set of affected titles nor counts.
  [Cubase manual](https://www.steinberg.help/r/cubase-pro/16.0/en/cubase_nuendo/topics/settings_dialog/settings_dialog_plug_ins_blocklist_tab_r.html) (read 13 December 2026).

- **AU05 · Live signal dropouts (pattern, C04/C13).** A device period can expire before the processing finishes.
  Ableton documents clicks, lost audio and the buffering tradeoff. The host exposes buffer controls and a CPU
  meter, and documents track Freeze to reduce repeated device work. This applies to recording as well as playback.
  [Ableton dropout guide](https://help.ableton.com/hc/en-us/articles/209070329-How-to-avoid-crackles-and-audio-dropouts) and [Live manual](https://www.ableton.com/en/manual/computer-audio-resources-and-strategies/) (read 13 December 2026).

- **AU06 · PACE iLok transition, 2013 (incident, C14).** A licence service migration blocked activation and
  transfer for Pro Tools and multiple plugin lines. Some licences appeared invalid to users. CDM reported
  trouble over weeks and a PACE recovery procedure, with problems still reported after it appeared. The report
  gives no reliable count of users or permanently lost licences.
  [CDM reporting](https://cdm.link/ilok-issues-plague-pro-tools-plug-in-users-for-weeks-anti-piracy-solutions-remain-mixed/) (read 13 December 2026).

- **AU07 · Waves purchase-policy reversal, 2023 (incident, C14).** Waves stopped offering new perpetual
  purchases when it switched to subscriptions. It restored perpetual sales and updates alongside the subscription
  option after complaints. This changed acquisition and update terms. The announcement gives no count of affected
  buyers and does not report a mass invalidation of existing perpetual licences.
  [Waves announcement](https://www.waves.com/news/perpetual-waves-licenses-are-back) (read 13 December 2026).

- **AU08 · Live on Apple silicon (pattern, C09/C10).** Intel-only VST binaries fail to appear in native Live,
  so sessions that require them lose those devices. Ableton documents a Rosetta launch as an interim route.
  Some older Audio Units can use a platform compatibility service. Coverage depends on the exact format and build.
  [Ableton compatibility guide](https://help.ableton.com/hc/en-us/articles/4410323149074-Plug-ins-on-Mac-in-Live-11-1-and-later) (read 13 December 2026).

### Video and motion hosts

- **VI01 · Premiere crashes at launch or project open (pattern, C02/C03/C09).** Outdated third-party video
  plugins can break the load path. Adobe supplies a startup switch that suppresses all third-party plugins and
  a manager to disable the offender selectively. The workaround can make the source project accessible again.
  [Adobe support](https://helpx.adobe.com/se/premiere/desktop/troubleshooting/limitations-and-known-issues/third-party-plugins-cause-premiere-to-crash.html) (read 13 December 2026).

- **VI02 · Premiere stalls during final output (pattern, C02/C03/C10).** Adobe includes third-party transitions
  and plugins in its checklist for frozen or failed renders. Its diagnostic path includes removing the effect and
  retrying. GPU/encoder alternatives are documented separately. This is a failure pattern with several causes.
  [Adobe export troubleshooting](https://helpx.adobe.com/premiere/desktop/troubleshooting/export-issues/unable-to-render-or-export-premiere-project.html) (read 13 December 2026).

- **VI03 · Empty adjustment-layer crash (incident, C02/C11).** After Effects could crash when some third-party
  effects were applied to an adjustment layer with no rendering layers below it. Adobe lists a host fix. The
  release notes establish the triggering scene, with no diagnosis of the failing component or affected user count.
  [After Effects fixed issues](https://helpx.adobe.com/after-effects/desktop/troubleshooting/fixed-and-known-issues/fixed-issues.html) (read 13 December 2026).

- **VI04 · After Effects and accelerated plugins (pattern, C02/C12/C16).** Adobe documents a crash when certain
  accelerated plugins use the GPU while hardware acceleration for composition panels is on. Affected examples
  include Optical Flares and Element 3D. Adobe recommends disabling that panel setting. A specific driver defect
  is unverified. The documented fault is an interaction in the host's accelerated path.
  [Adobe OpenGL troubleshooting](https://helpx.adobe.com/fi/after-effects/desktop/kb/OpenGL-plug-ins-crash.html) (read 13 December 2026).

- **VI05 · Element 3D stale frames (incident, C10/C15).** Cached frames could outlive the change that should have
  invalidated them. Adobe describes stale frames being stored and reused. It points to fixes in updates to both
  Element 3D and After Effects. The guide gives no estimate of wrong renders delivered to users.
  [Adobe Element 3D troubleshooting](https://helpx.adobe.com/after-effects/desktop/troubleshooting/fixed-and-known-issues/how-to-avoid-crashes-and-caching-problems-with-video-copilot-ele.html) (read 13 December 2026).

- **VI06 · Slow parallel previews (pattern, C03/C10/C13).** Effects without Multi-Frame Rendering support can
  constrain the benefit of multicore preview and render. After Effects marks unsupported effects in the controls
  and exposes an effect cost view for diagnosis. The aggregate preview gain depends on project and effect mix.
  [Adobe Multi-Frame Rendering guide](https://helpx.adobe.com/after-effects/desktop/render-and-export/multi-frame-rendering/multi-frame-rendering.html) (read 13 December 2026).

- **VI07 · Tao output differed on the encoder route (incident, C10).** Maxon's release notes fix Tao rendering
  incorrectly through Adobe Media Encoder. The notes name the differing sink and a vendor fix. They give no
  description of the underlying defect and no number of jobs affected.
  [Maxon Red Giant 2027.1 release notes](https://support.maxon.net/hc/en-us/articles/13764887933596-Red-Giant-2027-1-0-December-9-2026) (read 13 December 2026).

- **VI08 · After Effects render-farm mismatch (pattern, C09/C10/C14).** Remote render engines depend on matching
  fonts and plugins and sufficient third-party licences. Adobe's documented response is to collect the project
  files and provision the same plugins on each worker. The guide establishes the dependency and workflow.
  [Adobe network rendering guide](https://helpx.adobe.com/after-effects/desktop/render-and-export/automate-rendering/automated-rendering-network-rendering.html) (read 13 December 2026).

- **VI09 · After Effects driver compatibility (pattern, C02/C10/C12).** Adobe associates incompatible GPU
  configurations with intermittent crashes and possible data loss. Its response is to qualify drivers, check
  compatibility and guide users to supported driver versions. This is a host GPU control case, with no identified
  third-party effect or disclosed number of lost projects.
  [Adobe GPU compatibility requirements](https://helpx.adobe.com/after-effects/desktop/get-started/technical-requirements/basics-gpu-after-effects.html) (read 13 December 2026).

### Image and design hosts

- **IM01 · Photoshop startup and interaction slowdowns (pattern, C03/C16).** Adobe documents that optional and
  third-party plugins can delay launch and slow editing. Its isolation procedure skips third-party loading and
  then tests suspect plugins separately. There is no per-panel timing or named panel in the report.
  [Adobe Photoshop performance guide](https://helpx.adobe.com/photoshop/desktop/troubleshoot/performance-stability-issues/fix-lag-freeze-slow-performance.html) (read 13 December 2026).

- **IM02 · Photoshop legacy panels on Apple silicon (pattern, C09/C10).** The native app cannot load legacy CEP
  extensions. Adobe documents running in Rosetta for legacy panels or updating to a native-compatible extension.
  Existing panel behavior depends on the runtime and architecture of the user's host.
  [Adobe compatibility guide](https://helpx.adobe.com/photoshop/desktop/troubleshoot/tool-feature-issues/photoshop-features-not-working-on-apple-silicon.html) (read 13 December 2026).

- **IM03 · Photoshop third-party crash isolation (pattern, C02/C16).** Adobe documents launch and use problems
  caused by optional or third-party plugins. It supplies a skip-load option and a procedure to isolate and
  remove one offender and contact its publisher. A temporary skip disables other optional plugins too.
  [Adobe Photoshop plugin troubleshooting](https://helpx.adobe.com/photoshop/desktop/troubleshoot/tool-feature-issues/troubleshoot-plug-in-issues-in-photoshop.html) (read 13 December 2026).

- **IM04 · Figma Community sandbox exposure, 2019 (advisory, C08/C12).** Vulnerabilities in a shared sandbox
  library could let plugins bypass intended restrictions. Figma froze Community publishing and updates, patched,
  switched runtimes and audited published plugins. Its audit found no evidence of exploitation. A malicious
  published Community plugin using this exposure remains unverified.
  [Figma incident account](https://www.figma.com/blog/an-update-on-plugin-security/) (read 13 December 2026).

- **IM05 · Figma third-party page resources (pattern, C05/C07/C17).** Figma documents that a plugin's declared
  domain limits do not constrain resource requests made inside a displayed website. Users can see declarations and
  report suspicious plugins. Domain labels alone cover a narrower path than the displayed page's actual traffic.
  The source reports a permitted path, with no reported breach or victim count.
  [Figma plugin help](https://help.figma.com/hc/en-us/articles/360042532714-Use-plugins-in-files) (read 13 December 2026).

- **IM06 · Design content leaves the editor during export (disclosed exposure, C07/C17).** Ptengine says its
  Figma plugin sends selected layer structure and text to its service and uploads images to publicly readable
  storage for landing pages. It describes user-started export, a 24-hour cache and separate retention for
  saved pages and images. The disclosed transfer is verified. Access by an unintended party, a
  victim count and a separate Figma incident response were unverified.
  [Ptengine plugin privacy disclosure](https://www.ptengine.com/figma-plugin-privacy/) (read 13 December 2026).

- **IM07 · Malicious design-tool package name (advisory, C08).** GitHub's advisory identifies an npm package named
  `figma-plugins-and-widgets` as malware. The advisory calls for removal and replacement of exposed credentials.
  This concerns an authoring dependency distributed through npm. A Figma Community listing, actual document
  exfiltration and a Figma host response were unverified.
  [GitHub advisory](https://github.com/advisories/GHSA-jm77-wfqf-2qmc) (read 13 December 2026).

- **IM08 · Lottie web player through design plugins, 2024 (incident, C07/C08/C17).** A publishing account was
  taken over and three malicious player versions reached consumers who automatically pulled the latest version.
  Users reported unwanted wallet prompts in Bubble, where plugins and HTML could load the same library.
  LottieFiles shipped a clean build and worked with npm and CDNs to remove the affected versions. The victim
  count and any compromise of the Figma editor plugin were unverified.
  [LottieFiles incident report](https://lottiefiles.com/blog/inside-lottiefiles/resolution-of-security-incident-with-lottiefiles-lottie-player-package) and [Bubble public discussion](https://forum.bubble.io/t/megathread-lottiefiles-plugin-canvasui-compromised-crypto-popups-in-apps/346293?page=6) (read 13 December 2026).

### Office add-ins and macros

- **OF01 · Excel opens a blank window (pattern, C03/C16).** Excel can launch without loading a workbook when an
  add-in interferes. Microsoft has a COM and Excel add-in isolation procedure and recommends an updated version
  or disabling the offender. Its guide also lists unrelated causes, so an empty window alone identifies no culprit.
  [Microsoft Excel support](https://learn.microsoft.com/en-us/troubleshoot/microsoft-365-apps/excel/excel-opens-blank) (read 13 December 2026).

- **OF02 · Outlook slow shutdown (pattern, C03/C13/C16).** Microsoft's example shows a COM add-in delaying
  shutdown. Outlook records the reason and may disable the add-in. Users can override the disablement and
  restore the same performance cost. The example gives no incidence data.
  [Microsoft Outlook resiliency note](https://learn.microsoft.com/en-us/troubleshoot/outlook/performance/add-ins-are-user-re-enabled-after-being-disabled) (read 13 December 2026).

- **OF03 · Qakbot spreadsheet campaigns (incident, C01/C17).** Microsoft observed campaigns that used Excel 4.0
  macros with documents that told recipients to enable execution to read the contents. Microsoft documents
  signals used to detect the campaigns and records that Excel 4.0 macros became disabled by default.
  [Microsoft threat analysis](https://www.microsoft.com/en-us/security/blog/2021/12/09/a-closer-look-at-qakbots-latest-building-blocks-and-how-to-knock-them-down/) (read 13 December 2026).

- **OF04 · Internet Office macros (pattern, C01/C17).** Microsoft records repeated use of VBA documents to
  spread malware and ransomware. On covered Windows apps it changed the default to block macros on files
  marked as internet downloads. Trusted publishers and locations remain distinct administrative choices.
  [Microsoft macro policy](https://learn.microsoft.com/en-us/microsoft-365-apps/security/internet-macros-blocked) (read 13 December 2026).

- **OF05 · Internet XLL files (pattern, C01/C05/C08).** Microsoft documents attackers inducing users to allow
  native Excel add-ins obtained as downloads. Excel blocks untrusted internet XLLs by default and documents
  trusted locations and other controlled exceptions. The notice reports no exposure total.
  [Microsoft XLL policy](https://support.microsoft.com/en-us/excel/excel-is-blocking-untrusted-xll-add-ins-by-default) (read 13 December 2026).

- **OF06 · Outlook send held on an add-in (pattern, C03/C16).** If a compliance check times out, some modes hold
  the send until a later attempt succeeds. Outlook documents a prompt-user mode that can send after timeout and
  policy-controlled behavior when it starts offline. Holding a draft can be an intended policy outcome.
  [Microsoft Smart Alerts guide](https://learn.microsoft.com/en-us/office/dev/add-ins/outlook/onmessagesend-onappointmentsend-events?tabs=windows) (read 13 December 2026).

### Code editors

- **ED01 · VS Code extension performance (pattern, C03/C13/C16).** Extension activity can make editing slow
  even when the work runs in an extension host. Microsoft's guide recommends profiling and supplies Extension
  Bisect to narrow a reproducible issue by disabling groups. The procedure can require repeated window reloads.
  [VS Code performance guide](https://github.com/Microsoft/vscode/wiki/Performance-Issues) (read 13 December 2026).

- **ED02 · Fake Prettier alternative, 2025 (incident, C05/C08/C17).** A lookalike formatter appeared on the
  VS Code Marketplace and could deliver a stealer. Checkmarx reported its removal within four hours, with six
  downloads and three installs observed before removal. The report did not establish three successful thefts.
  [Checkmarx investigation](https://checkmarx.com/zero-post/checkmarx-zero-takes-down-malicious-prettier-alternative-found-in-vscode-marketplace/) (read 13 December 2026).

- **ED03 · TigerJack and C++ source (incident, C05/C07/C08/C13).** Reporting describes an extension that sent
  edited source to external endpoints and a related extension with mining behavior. Two extensions had about
  17,000 downloads before removal from Microsoft's registry and were still available on Open VSX at report time.
  These are download counts across those two extensions.
  [BleepingComputer reporting](https://www.bleepingcomputer.com/news/security/malicious-crypto-stealing-vscode-extensions-resurface-on-openvsx/amp/) (read 13 December 2026).

- **ED04 · Hidden malware in marketplace bundles (incident, C05/C08).** ReversingLabs identified 19 VS Code
  Marketplace extensions in a campaign whose bundled dependencies concealed malware. Microsoft removed the
  reported listings. The source gives a package count. It does not establish a count of compromised users.
  [BleepingComputer reporting](https://www.bleepingcomputer.com/news/security/malicious-vscode-marketplace-extensions-hid-trojan-in-fake-png-file/) (read 13 December 2026).

- **ED05 · Material Theme false positive, 2025 (incident, C08/C09).** Microsoft removed two themes and blocked
  the publisher after a mistaken security finding. Reporting puts combined installs above nine million.
  Microsoft acknowledged the error and restored the publisher and listings. Installs measure reach.
  [BleepingComputer reporting](https://www.bleepingcomputer.com/news/microsoft/microsoft-apologizes-for-removing-vscode-extensions-used-by-millions/) (read 13 December 2026).

- **ED06 · Open VSX credential compromise, 2025 (incident, C05/C08).** Leaked developer tokens were used to
  publish malicious extensions. Open VSX removed known malicious packages and rotated or revoked associated
  tokens. The Foundation disputed an estimate of 35,800 downloads as a measure of affected users and disputed
  autonomous propagation. It declared the incident contained on 21 October 2025.
  [Eclipse Foundation incident update](https://blogs.eclipse.org/post/mika%C3%ABl-barbero/open-vsx-security-update-october-2025) (read 13 December 2026).

- **ED07 · Extension name reuse (documented test, C06/C08/C17).** ReversingLabs demonstrated that a removed
  listing's short name can be reused. It also saw a malicious publisher reuse a name under a different account.
  The latter listing became unavailable. The study did not show silent replacement of an installed extension
  with a different publisher identity or confirm a platform-wide fix.
  [ReversingLabs study](https://www.reversinglabs.com/blog/malware-vs-code-extension-names) (read 13 December 2026).

### Browser extensions

- **BR01 · Nano Adblocker and Nano Defender, 2020 (incident, C07/C08).** New owners shipped code that collected
  browsing data and acted on users' social accounts. Reporting put the extensions at more than 300,000 active
  users. Google removed them from its store and issued a warning. The count covers reach across both listings.
  [Ars Technica reporting](https://arstechnica.com/information-technology/2020/10/popular-chromium-ad-blockers-caught-stealing-user-data-and-accessing-accounts/) (read 13 December 2026).

- **BR02 · DataSpii, 2019 (incident, C05/C07).** Extensions collected browsing URLs, titles and sometimes
  in-page links. Some links exposed tax or corporate documents. Reporting put the extension population at up
  to 4.1 million users. Several listings disappeared after disclosure to Google. A URL can carry sensitive
  information even when the extension never uploads the document itself.
  [Ars Technica investigation](https://arstechnica.com/information-technology/2019/07/dataspii-inside-the-debacle-that-dished-private-data-from-apple-tesla-blue-origin-and-4m-people/) (read 13 December 2026).

- **BR03 · Avast and Jumpshot (enforcement, C05/C07/C17).** The FTC alleged that extensions and antivirus
  products collected detailed browsing data which Avast's subsidiary sold to over 100 third parties while the
  products made privacy claims. The settlement required $16.5 million and restricted future data sales. The
  dollar figure is a settlement across the products.
  [FTC announcement](https://www.ftc.gov/news-events/news/press-releases/2024/02/ftc-order-will-ban-avast-selling-browsing-data-advertising-purposes-require-it-pay-165-million-over) (read 13 December 2026).

- **BR04 · The Great Suspender lost tabs, 2021 (incident, C08/C09/C15).** Chrome removed and disabled the
  extension over malware. Suspended tabs disappeared because their displayed state depended on the extension.
  The community found a way to recover some URLs from browser history. No tab-loss count is established.
  [9to5Google reporting](https://9to5google.com/2021/02/04/the-great-suspender-extension-has-been-removed-from-chrome-web-store-for-containing-malware/) (read 13 December 2026).

- **BR05 · Cyberhaven and other Chrome extensions, December 2024 (incident, C07/C08).** A publishing-account
  campaign inserted malicious updates into legitimate extensions. A public alert estimates about 2.6 million
  users potentially exposed across at least 36 extensions. Cyberhaven released a clean build after the bad
  version was removed. The alert advises users to rotate affected credentials.
  [TechCrunch reporting](https://techcrunch.com/2024/12/27/cyberhaven-says-it-was-hacked-to-publish-a-malicious-update-to-its-chrome-extension/) and [UAE Cyber Security Council alert](https://assets.adgm.com/download/assets/20250102-%2BUpdate-Chrome%2BExtension%2BSupply%2BChain%2BAttack.pdf/7671232ac99711ef90919ab6d1c64af0#page=2) (read 13 December 2026).

- **BR06 · Chrome malvertising cluster, 2020 (incident, C05/C07/C08).** Researchers linked 71 extensions
  with more than 1.7 million installs to a wider surveillance and advertising-fraud scheme. Google found
  over 430 additional extensions and removed all those known. The 1.7 million figure covers the initial set.
  [Ars Technica reporting](https://arstechnica.com/information-technology/2020/02/500-chrome-extensions-secretly-uploaded-private-data-from-millions-of-users/) (read 13 December 2026).

- **BR07 · Arcanum content-flow study, 2024 (measured pattern, C05/C07).** Researchers examined Chrome Web Store
  extensions against seven sensitive sites. They observed hundreds automatically extracting page content. The
  paper describes reach in the millions and does not establish a count of victims of theft. The cited abstract
  gives no host takedown response.
  [USENIX paper and abstract](https://www.usenix.org/conference/usenixsecurity24/presentation/xie-qinge) (read 13 December 2026).

- **BR08 · Chrome warning-dependent updates (pattern, C06/C17).** Chrome disables an updated extension that
  adds a warning-triggering permission until a user accepts it. Some permissions carry no warning and some
  combinations suppress a warning. The documented boundary is warning behavior. This establishes no specific
  breach or number of silent expansions.
  [Chrome permission guidelines](https://developer.chrome.com/docs/extensions/develop/concepts/permission-warnings) (read 13 December 2026).

### 3D and CAD hosts

- **CA01 · 3ds Max ALC scene infection (incident, C01/C15).** Autodesk documents a script that corrupts settings
  and spreads from opened scenes to other scene files. Scene Security Tools detects and cleans known infected
  startup scripts and scenes. Autodesk's page gives no case count and no repair guarantee for lost user data.
  [Autodesk ALC note](https://help.autodesk.com/cloudhelp/2020/ENU/3DSMax-Getting-Started/files/GUID-FE14C40D-9BA0-470E-93B4-2207CA65B16F.htm) (read 13 December 2026).

- **CA02 · 3ds Max MSCPROP (incident, C01/C15).** Autodesk lists this separate malicious script among those that
  can corrupt the application environment and scenes and spread through shared files. It added detection and
  removal in Scene Security Tools 2.1.0. No affected-user count or exact loss is given for this script.
  [Autodesk Scene Security Tools release notes](https://help.autodesk.com/cloudhelp/2020/ENU/3DSMax-Getting-Started/files/GUID-C8FEC566-7747-4C35-A7DE-6B8233C9ACB0.htm) (read 13 December 2026).

- **CA03 · AutoCAD drawing-adjacent startup code (pattern, C01/C05).** Autodesk documents the hazard of
  automatically loading executable customizations from a drawing's starting directory. It recommends trusted
  paths and restrictions on where startup scripts can load. This is a documented class with no attack total.
  [AutoCAD security guide](https://help.autodesk.com/view/ACD/2027/ENU/?guid=GUID-9C7E997D-28F8-4605-8583-09606610F26D) (read 13 December 2026).

- **CA04 · AutoCAD custom object without its authoring add-on (pattern, C09).** AutoCAD displays a proxy for
  a custom object when the defining application is missing. Editability varies with what the producer exposed.
  Autodesk describes Object Enablers that recover viewing or standard editing for supported entities. A proxy
  can retain the drawing while important operations remain unavailable.
  [Autodesk custom and proxy objects guide](https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-Core/files/GUID-6515268E-3D71-4CBC-8D3C-2059CFAA4E38.htm) (read 13 December 2026).

- **CA05 · Blender and malicious shared models, 2025 (incident, C01/C08).** Morphisec reported blocking campaigns
  that distributed projects carrying hidden scripts through third-party 3D model markets including CGTrader.
  Opening a project under an execution-permitting setup could expose browser and application data. The report
  gives neither a victim total nor a Blender patch. A malicious add-on in Blender's official registry was unverified.
  [The Record reporting](https://therecord.media/hackers-blender-software-malware) (read 13 December 2026).

### Active document formats and readers

- **DO01 · Reader and Acrobat embedded Flash, 2010 (incident, C01/C11/C12).** Adobe reported in-the-wild
  exploitation of a vulnerability in Flash and the component shipped in Reader and Acrobat. An affected
  reader could crash or give an attacker control. Adobe shipped updates for both product families. Counts
  and the share delivered through PDF were unreported in the advisory.
  [Adobe APSA10-01](https://www.adobe.com/support/security/advisories/apsa10-01.html) (read 13 December 2026).

- **DO02 · Office Equation Editor, CVE-2017-11882 (incident, C11/C12).** CISA reports continued exploitation
  of memory corruption in Office's embedded equation handling, including a campaign delivering LokiBot.
  Microsoft made a patch available. CISA also documents disabling the component where patching was unavailable.
  This route could affect readers of apparently ordinary documents.
  [CISA joint advisory](https://www.cisa.gov/sites/default/files/publications/AA21-209A_Joint_CSA%20Top%20Routinely%20Exploited%20Vulnerabilities.pdf#page=11) (read 13 December 2026).

- **DO03 · Follina, CVE-2022-30190 (incident, C01/C07/C11).** A Word document could drive a Windows diagnostic
  protocol outside the document's surface and run code with the calling application's privileges. Microsoft
  shipped Windows fixes and detection guidance. The advisory does not quantify people or machines affected.
  [Microsoft response](https://www.microsoft.com/en-us/msrc/blog/2022/05/guidance-for-cve-2022-30190-microsoft-support-diagnostic-tool-vulnerability) (read 13 December 2026).

- **DO04 · Ghostscript SAFER bypass, CVE-2024-29510 (advisory, C11/C12).** A vulnerable PostScript interpreter
  could lose its intended restrictions on hostile input. A processor that looked isolated at interpreter level
  could expose filesystem and process capabilities. Upstream lists the fix in 10.03.1 and downstream trackers
  list patched builds. The cited sources give no confirmed victim count.
  [Ghostscript security list](https://ghostscript.com/releases/cve/index.html) and [Debian tracker](https://security-tracker.debian.org/tracker/CVE-2024-29510) (read 13 December 2026).

## Design assessment by root cause

**Prevented** means a written mechanism rules out the stated path if implemented. **Contained** means a written
mechanism bounds harm and leaves a real loss. **Open** means the relevant path lacks an enforcing mechanism or
the claimed property is beyond the written boundary. Where two paths differ, the class heading names the scope.
For example, digest verification is effective against substitution, while a genuine signer can ship harmful code.

### C01 · Executing plugin code on document open — Prevented

D24 and D168 keep documents inert through open. The host reads a validated native carrier and shows its saved
record or rendition. A document cannot install, enable or grant a package. It cannot start a suspended Job.
Package install and `inspect` also read declarations without executing guest code. The first evaluation is
separate and uses an already enabled binding. Imported active content still needs the reader boundary in C11.
[Persistence §§1, 13, 15](../persistence.md#1-the-rules-in-one-page), [engine §§3–4](../engine.md#3-the-package),
[tooling §3 Inspect](../tooling.md#inspect).

### C02 · Crash, trap or hang takes down work — Contained

Guarded Wasm traps fail the call and drop its draft. Cancellation closes delivery before retirement, and a
thread that fails to unwind stays charged. Native uses a child process with a single authority context, and
quarantine counts process losses once. The failure memo applies only to attributable repeatable failures
under a complete request, dependency, budget and authority identity. Retry rules distinguish a helper's single
idempotent preview retry from a failed export or Job unit. The user can lose a preview, a stream, a current
Job unit or an execution domain. A trusted host/runtime or shared driver crash can still end the app.
[Engine §§10.4–10.6, 16](../engine.md#104-interruption-and-retirement),
[native §4](../native.md#authority-and-placement).

### C03 · Startup and interaction blocked by extension work — Contained

Static registration, lazy instances, background compilation, asynchronous session calls, safe mode and live
per-call and aggregate check deadlines replace synchronous scan and panel startup. Phase, offer and status
distinguish waiting from failed. The user can still wait on cold first use or a policy-held operation, and a
fleet of valid panels or old cache entries can make host-owned startup work expensive. B2 G2 measures cold
compile and verified load on specific artifacts. It does not measure time to first usable editor or panel.
[Engine §§4–5, 10–11](../engine.md#4-lifecycle), [UI §§1.2, 9](../ui.md#12-mount-lifecycle),
[limits §3](../limits.md#3-one-call-by-shape),
[B2 G2](../plan/work/B2-runtime.md#g2--cold-compile-and-in-memory-authenticated-load).

### C04 · Glitch-free live audio on an ordinary desktop — Open

D109 and D120 replace D85's automatic bypass on repeated lateness. A wall device period is advisory. A
separate thread CPU stop counts as a trap. A valid result can still play if its slot is open. A missed helper
slot uses time-aligned dry audio, silence or unchanged note events as appropriate. One trap bypasses a
placement and native adds a fixed quantum. These mechanisms limit damage. They cannot prevent a device underrun,
silenced instrument, altered monitor mix or lost performance during scheduling delays. Withhold live where
qualification fails and keep the offline route explicit. Offline rendering never publishes a live substitute.

B2 G3 used a Linux desktop probe with sibling glow work, three one-minute traces and 64 frames at 48 kHz.
It coalesced 1,269 of 135,000 scheduled slots. Maximum measured guarded call time was about 2.87 ms against a
100 µs call bound used by the probe. The nominal 64-frame device period was about 1.33 ms. These are three
different numbers. The simulated wake trace disproves a tight per-block assumption on that setup. It supplies
neither a production device underrun count nor a hard real-time qualification.
[Engine §§11.6–11.7](../engine.md#116-live-audio-timing), [native §8](../native.md#8-real-time-audio),
[B2 G3](../plan/work/B2-runtime.md#g3--epochs-under-audio-and-glow-load),
[ledger X41](../plan/LEDGER.md#outstanding-objections).

### C05 · Over-broad authority and accidental authority at call sites — Contained

The per-operation gate checks the active entry, version, phase, effect and exact object scope on each call.
Sensitive projections have separate lines. Read handles are leased, and saved locations confer no authority
through a document. A deliberately broad grant still exposes the whole authorized projection to the entry.
The host cannot undo the fact of a read. X42 found SDK shapes that could express an unauthorized preset edit
and a read through a save-picker result. The written wire gate and distinct handle kinds are protections.
The proposed registry-generated SDK restrictions need their own proof.
[Permissions §§2, 4–6](../permissions.md#4-one-gate), [ledger X42](../plan/LEDGER.md#outstanding-objections).

### C06 · Silent permission widening on update — Prevented

Continuity needs a verified source slot or signer for the same installation and package. Compare normalized
effective operation scopes, including recipients and release routes, against an exact predecessor generation.
Only the intersection carries. A new entry, wider or incomparable request, lost continuity or changed pin
requires review. Off, denials and suspension survive, and prior live pickers and action tokens expire.
Changing behavior entirely within the grant is the separate C08 risk.
[Permissions §§7–8, 10](../permissions.md#10-identity-and-trust-without-a-marketplace),
[engine §4.3](../engine.md#43-update).

### C07 · Indirect egress from authorized data — Contained

No core network, local-service or device broker, ambient Wasm import, generic webview or automatic guest
telemetry. The gate checks typed release sinks. Known sensitive derivations inherit scope through cache and
store. Shared resource availability stays in trusted UI. The host cannot infer the meaning of arbitrary guest
bytes. An authorized guest can encode private facts into otherwise valid pixels, geometry or text. A user who
publishes that result can release those facts. Timing through shared host work is a residual and there is no
claim of timing noninterference. Already published results also survive revocation.
[Permissions §§6, 8–9, 12–13](../permissions.md#who-can-observe-a-result),
[persistence §§6, 12](../persistence.md#plugin-store), [limits §1](../limits.md#1-rules).

### C08 · Compromised publisher, signed harmful update or delayed withdrawal — Open

Digest pinning, explicit install, provenance UI and locked predecessors stop silent file substitution. A
same-key or same-slot update can still carry valid existing grants for harmful new behavior. Local revoke
needs a user or host decision that knows what to withdraw. The store explicitly drops revocation lists. The file
distribution model supplies no authenticated way to flag a known bad digest for all affected installations,
reverse a false block or recover trust after signer compromise. A signature authenticates bytes and identity.
[Engine §§3.5, 4.3](../engine.md#35-install-layout-and-the-local-store),
[permissions §§8, 10](../permissions.md#10-identity-and-trust-without-a-marketplace).

### C09 · Opaque saved data, missing providers and incompatible updates — Contained

Stable occurrence and digest pins, native public lanes, retained opaque records and typed fallbacks preserve
the saved occurrence. Older incompatible readers must refuse the carrier before projection or cleanup. Upgrade
is a reviewed direct conversion on a private copy with exact undo. Per-kind fallbacks separate viewing from
export. Native authored state, rendered pixels and the old private meaning have different lifetimes. An opaque
effect can lose custom editing or exact output when the old digest or licensed target is unavailable, even if
all retained bytes survive. The proposed Q16 probe proves a representation in isolation. X16, X24, X29 and X34
still find missing occurrence, identity or layout retention in old adapters.
[Persistence §§2–5, 7–8, 15](../persistence.md#7-pins-updates-and-replay),
[ledger objections](../plan/LEDGER.md#outstanding-objections).

### C10 · Preview, final and render-farm results diverge — Contained

Final output seals digest, inputs, execution variant, authority and semantics. D191 requires actual sample and
plane consumption at the writer. The farm preflights qualified paths and cannot choose a newer package just
because it is installed. Fresh Wasmtime and fixed copy-on-write are part of strict replay. GPU and native
outputs have recorded provenance and qualified tolerances. A user can lose a remote render or the ability to
match an old GPU output exactly. X6 leaves shader-only work blocked on workers without a qualified device or
admissible rendition. X14, X17, X21 and X24 show old dispatch or output routes still need adapter work.

B2 G1 measured a 1.71× tiled graph against its fused native loop in one probe. The deliberately insufficient
halo produced 1,039 wrong pixels. W09 M2 found the clean per-tile case meets its overhead threshold only
with pooling in the tested setup, and dirty instances miss it with either allocator. B2 G5 found a change of
65,538 fuel units at instantiation when changing copy-on-write on its test. The shipping claims need paired
semantic controls and real sinks. A fast plan, a matching digest and valid output layout alone prove little.
[Compute §§10–12, 14](../compute.md#12-preview-and-final),
[persistence §§6–7](../persistence.md#6-export-and-final-output),
[B2 probes](../plan/work/B2-runtime.md), [W09 M2](../plan/work/W09-runtime.md#m2--fresh-instance-per-tile-x3).

### C11 · Host parser, importer or service on untrusted input — Open

The package has checked framing, archive validation, bounded decode and authenticated cache handling. Native
plugin codecs can run in helpers. The record reader has explicit admission and version checks. No equivalent
containment requirement covers every host-owned legacy document parser, decoder or embedded action dispatcher
that an adapter exposes on open, import or preview. A timeout after an in-process parser faults cannot protect
the host. This stays open for those trusted paths. It does not imply a specific vulnerable parser exists.
[Engine §§3, 5, 8.6](../engine.md#3-the-package),
[persistence §§13–15](../persistence.md#13-autosave-recovery-collaboration-and-web),
[adapter §7](../adapter.md#7-conformance).

### C12 · Native escape or shared driver failure — Contained

There is no in-process native tier. Verified helper closure, exact distribution and platform policy, OS
resource and worker limits, no ambient handles and a pre-load admission barrier cover documented helper routes.
The helper has no device. Validated shader work can still reach a shared trusted GPU driver, and an OS, loader
or driver defect can cross the boundary. Device loss can invalidate unrelated previews and a hard OS fault can
stop the machine. There is no general hard interruption guarantee for submitted GPU work. A platform without a
proved helper policy stays unavailable.
[Native §§6–7, 13](../native.md#7-containment-and-qualification), [compute §13](../compute.md#13-failure),
[engine §§10.4, 12](../engine.md#104-interruption-and-retirement).

### C13 · Resource exhaustion across many legal requests — Contained

Enforced pools and quotas cover shape, memory, device, Jobs, documents, store and disk. Demand and aging choose
ready work. Retirement keeps reservations until resources are actually free. Caps and per-unit checkpoints
limit any one indivisible request. Users can still lose interactivity or admission when multiple scopes or
programs compete, a legal long Job keeps checkpointing, storage fills or a shared device response stalls.
The caps give several hard boundaries. They do not prove a foreground service share against many admitted
packages on a target.
[Limits §§1–10](../limits.md#1-rules), [engine §§10–11](../engine.md#11-scheduling),
[permissions §13](../permissions.md#13-resource-limits).

### C14 · Licence service, expiry or hardware replacement — Contained

An already installed offline signed entitlement keeps working without a server or dongle while its local proof
is valid. D195 verifies signed feature names and inclusive UTC date, orders use and delivery by generation,
and keeps a valid licence when a replacement import is invalid. This removes the runtime iLok-style dependency.
Term expiry, a lost per-installation binding, a lost publisher or an unavailable farm licence can still block
exact evaluation. The entry may also choose how to react to entitlement loss. A store renderer cannot make a
commercial purchase portable on its own.
[Permissions §10 Licence files](../permissions.md#licence-files), [UI §9](../ui.md#9-the-plugins-window),
[persistence §7](../persistence.md#7-pins-updates-and-replay).

### C15 · Lost commits, corrupt projects and partial publication — Contained

Edits stage against checked dependencies. Accepted-write identities fence grouped undo. D169 separates save
visibility and durability, reconciles a lost switch reply and preserves prior candidates. Files stage by
destination identity with guarded backups and D192 recovery. Job units and a separate publication have separate
outcomes. The user can lose in-flight work, have to reconcile a conflict, or keep earlier committed units and
separately published files. There is no atomic promise spanning a document commit and file publication.
X19, X26 and X28 expose old writer, undo and autosave paths that can lose or replace data before these gates.
[Persistence §§6, 13, 16](../persistence.md#13-autosave-recovery-collaboration-and-web),
[permissions §§6, 8](../permissions.md#output), [ledger objections](../plan/LEDGER.md#outstanding-objections).

### C16 · Plugin conflicts in UI, checks and document actions — Contained

The host arbitrates the keymap, owns placement order, admits checks by slot, and restores built-in panels on
failure or disablement. Write dependencies and authorized reads decide whether queued work can still apply.
Two valid extensions can still compete for a gesture, issue competing edits or keep a policy-controlled action
held when a check is unavailable. X32 records a delayed-action hazard. The written generation fencing and
trusted routing help. X43 leaves the cross-host IME undo behavior and proposed Rule K unresolved.
[UI §§7, 10–11](../ui.md#7-extending-and-replacing-built-in-panels), [limits §3](../limits.md#3-one-call-by-shape),
[ledger X32, X43](../plan/LEDGER.md#outstanding-objections).

### C17 · Misleading consent and false trust cues — Contained

Host-owned decisions are attributed, non-overlappable across windows and accessible, with exclusive input,
current facts and a single-use action. Host text describes effects. Author reasons render as plain text. The
user can still believe a false purpose claim in a clear prompt or authorize more than they need. Some bound
own-data and own-frame actions can be described by a plain line without a sheet. Developer-controlled
appearance and familiar branding can mislead outside the trusted surface. X33's adopted rule covers the
trusted decision surface and does not establish that human readers understand what an approval releases.
[UI §10](../ui.md#10-consent-sheets-and-trusted-ui), [permissions §§2, 7, 10](../permissions.md#7-consent-and-review),
[ledger X33](../plan/LEDGER.md#outstanding-objections).

## Ranked fixes and acceptance tests

Rank is harm × likelihood, with ties ordered by irreversible loss, then size of exposure. Harm 4 covers lost
work, sensitive disclosure or a failed live take. Harm 3 covers major lost access, output or time. Harm 2 covers
recoverable friction. Likelihood scores are qualitative judgments for a shipped host with a mixed workload.
A 4 means expected in ordinary use, 3 recurring under plausible loads or updates, and
2 dependent on a more specific grant, backend or workflow. Native and live scores assume the feature is offered.
Use synthetic fixtures and pair refusal with a positive result at the real sink. `check` catches declared
incompatibilities and `inspect` verifies inert facts. Real adapter trials exercise scheduling, recovery and
delivery. [Tooling §3 Check](../tooling.md#check), [Tooling §3 Inspect](../tooling.md#inspect).

1. **C15 · Prove durable recovery on every writer (4 × 4 = 16).** Use the same guarded save and broker recovery
   for manual save, autosave and final export. Require a conformance check before an adapter advertises any new
   writer. Cost is writer plumbing, durable journal IO and disk for backups. A fixture commits one Job unit,
   pauses, lets the user save an unrelated edit and faults after each guarded move or lost reply. Reopen to
   exactly the old or complete new file set, with the saved edit present. Undo removes only the Job unit. Retrying the
   operation reports the established result and does not publish twice.
   [Persistence §§6, 13, 16](../persistence.md#13-autosave-recovery-collaboration-and-web).

2. **C08 · Withdraw known bad digests through a host-owned signed notice (4 × 3 = 12).** Accept an ordered,
   host-trusted deny and supersession file through the operator's ordinary update or offline import. Apply it
   at admission and delivery, independently of publisher keys. Cost is trust-root maintenance, appeals and
   residual exposure until an offline host imports a notice. Two same-key fixture versions share an approved
   scope. Withdraw one while it runs. Existing pins keep bytes but cannot execute or deliver that digest. The
   clean digest stays eligible. Replaying an older notice cannot undo the block.
   [Permissions §§8, 10](../permissions.md#10-identity-and-trust-without-a-marketplace).

3. **C11 · Register every external-format opener with an execution class (4 × 3 = 12).** Withhold active
   formats or run their legacy readers in a confined worker with an explicit inert result format. Apply this to
   host and guest import, thumbnail and preview paths. Cost is process setup, copied pages and qualification
   per risky decoder. A probe entry supplies an inert unsupported-action marker and inputs handled by a decoder
   stub that faults or stalls. Open, thumbnail and preview leave the editor alive, start zero external actions
   and leave the existing document revision unchanged. [Adapter §§5, 7](../adapter.md#7-conformance).

4. **C07 · Carry protected-source history through guest-derived sinks (4 × 3 = 12).** Extend the store's
   lifetime-based sensitivity rule to scratch output, then file, clipboard, transfer and portable-document
   review. Keep that class across retained state and derivatives. Cost is more review for
   ambiguous outputs and provenance storage. An entry reads a synthetic sensitive field and emits the marker in
   a fallback label, a streamed file and a delayed cache hit. None becomes public before matching release;
   clearing the grant fences cached delivery, and a normal non-sensitive export succeeds.
   [Permissions §6](../permissions.md#who-can-observe-a-result).

5. **C10 · Require consumed coverage evidence per sink (3 × 4 = 12).** Wire the existing D191 record through
   UI, CLI, encoder and farm. Reject a worker before opening a destination if backend or dependencies differ.
   Cost is preflight and one independently decoded output probe per sink. A fixture draws a distinct pixel and
   alpha mark per time and plane. A skipped occurrence, wrong digest, GPU-less worker or deliberately short
   halo trips a refusal or comparison before destination replacement. A qualified worker yields all expected
   marks and timestamps within its stated agreement profile. [Adapter §§5, 7](../adapter.md#5-the-render-contract).

6. **C03 · Gate time to a usable editor under a cold package fleet (3 × 4 = 12).** Open first from bounded
   metadata and placeholders. Defer low-priority compilation and mounts until first usable frame. Cost is cold
   first-panel latency and a target-specific startup suite. Fill the fixture with active packages with absent
   caches and one mount waiting on a broker. The first host edit completes before the first mount reply. A
   startup deadline breach against the qualified native control withholds the target.
   [Engine §§4–5, 17](../engine.md#17-test-plan).

7. **C13 · Reserve service for foreground work across installations (3 × 4 = 12).** Apply a shared reservation
   to calls, staging and retirement, with bounded handoffs for background work. Cost is lower batch throughput
   under load and counters for shared host/device queues. Several fixtures repeatedly ask for legal maxima,
   including members in retirement. A foreground edit that fits its reservation commits within the advertised
   target window. The excess background request is refused. Peak reservations stay within the configured caps.
   [Engine §11](../engine.md#11-scheduling).

8. **C09 · Block conversion until the no-plugin round trip passes (3 × 3 = 9).** Make unchanged use of the native
   slot's persistent ID, public lanes and original opaque bytes the default for an unavailable occurrence.
   Cost is per-format carrier work and storage for rendered fallbacks. Create a keyed effect with a detached
   asset and a moved panel. Remove its package, open, edit a neighboring item and save. The missing occurrence,
   placement ID, lanes and asset digest survive. An incompatible older reader refuses the revision and an
   unsupported final request cannot drop the effect silently.
   [Persistence §§2, 4, 15–16](../persistence.md#15-old-documents).

9. **C05 · Generate SDK permissions and dispatch from the gate registry (4 × 2 = 8).** Give file inputs and
   publication destinations different capabilities and require the preset operation at the type boundary.
   Cost is generator and source changes for authors. Compile the X42 fixtures. An empty-access draft cannot
   build a preset edit and an output destination cannot be used as an input. The matching malformed wire calls
   return typed refusal before any file read or draft change.
   [Permissions §§3–5](../permissions.md#3-manifest-and-the-sdk).

10. **C04 · Qualify live on the actual device callback or withhold it (4 × 2 = 8).** Treat audio availability
    as a target claim separate from offline. Cost is device labs and the lost live workflow on unsupported targets.
    A stateful instrument and effect run beside GPU and disk contention, then a test peer misses a slot and a
    DSP fixture exceeds its CPU allowance. Assert aligned substitution once, stable sequence and note ownership,
    zero callback work that can block, and no late or retired output in a later block. Report device underruns
    separately and refuse a hard live claim after a failing target run.
    [Engine §§11.6–11.7](../engine.md#116-live-audio-timing).

11. **C12 · Qualify device-loss containment separately from native execution (4 × 2 = 8).** Require a bounded
    stop and recovery path per shader backend. Withhold a backend that can only recover by restarting the app.
    Cost is hardware tests and possible device-worker isolation on a target. Inject device loss during a benign
    pending shader and faults during native bootstrap. No unrestricted helper runs, no partial pixels reach a
    sink and ordinary save and cancel still work after device loss.
    [Compute §§5, 13, 15](../compute.md#completion-loss-and-software-execution).

12. **C02 · Make a stalled domain easy to recover without auto-replaying side effects (3 × 2 = 6).** Keep one
    host recovery action to reopen with that domain suspended, preserving committed work across restart. Cost is
    restart latency and a small recovery record. A fixture traps or leaves a test broker unable to unwind. Its
    draft never lands, the unrelated editor responds, no replacement worker exceeds the pool and the next open
    shows why the entry is suspended before any plugin call.
    [Engine §§10.4–10.6](../engine.md#104-interruption-and-retirement).

13. **C14 · Preflight licences for queued and portable final work (3 × 2 = 6).** Report feature and validity per
    target before queueing, and offer a user-approved rendition for the exact request when policy permits. Cost
    is queued eligibility checks and optional rendition storage. An offline feature fixture loses the selected
    entitlement after enqueue, or moves to a new installation. It yields an explicit blocked item and zero new
    files until a valid licence or admissible rendition exists.
    [Persistence §§6–8](../persistence.md#7-pins-updates-and-replay).

14. **C17 · Add a decision check with misleading author copy (3 × 2 = 6).** Put the host's action, object and
    destination before the author's reason and offer the smallest scope first. Cost is host copy and usability
    tests by locale, including assistive access. Use a fixture whose reason contradicts its requested scope and
    whose layer mimics a trusted sheet. The accessible decision exposes the actual scope and recipient. A click
    or forwarded activation in the guest tree writes zero approvals.
    [UI §10](../ui.md#10-consent-sheets-and-trusted-ui).

15. **C16 · Bind delayed UI edits to the initiating action (2 × 3 = 6).** Use a host-issued action generation
    invalidated by undo, redo, selection change, cancel or composition reset. Cost is wiring focus and edit
    lifetimes in each host, with a first-layer restriction on unqualified text fields. Two fixtures compete
    for one focus and an IME draft completes after host undo and redo. The stale reply makes no edit, undo
    reaches the host once and only one accepted action gets a transaction.
    [UI §§10–11](../ui.md#10-consent-sheets-and-trusted-ui).

## Workflows the rules would block

- **In-editor stock search and other connected design tools.** Unsplash documents searching its remote library
  and inserting into Figma. Independent tracking shows a large Community audience. O1/O12 and X36 block a
  direct equivalent in core. An explicit host picker can send the search terms, state the provider and import
  the chosen result as a scoped asset. Local design imports can use selected files. Fetching a private site or
  continuously syncing a source remains unavailable without a separate owner-approved contract.
  [Unsplash launch account](https://unsplash.com/blog/unsplash-figma/), [Community adoption tracker](https://fig-stats.com/plugins/738454987945972471), [ledger X36](../plan/LEDGER.md#outstanding-objections).

- **Recall and monitoring in music sessions.** AU03, AU05 and AU08 show live third-party instruments, effect
  chains and old binary formats matter in normal sessions. D163 forbids discovery or wrapping of those binaries.
  The initial offline scope and unqualified live profiles also preclude some interactive recording. Preserve
  old pins and freeze coverage, offer a new qualified implementation where its author supplies one, and import
  dry stems, wet stems and MIDI as native data. A stem preserves sound, with less control over the original patch.
  [Ableton audio commitment guide](https://help.ableton.com/hc/en-us/articles/22998838817820-Committing-Audio-in-Live),
  [Logic input monitoring guide](https://support.apple.com/en-ug/105040), [persistence §§8, 15](../persistence.md#8-bake-and-freeze).

- **Hardware and cloud copy protection across studios and farms.** AU06 and VI08 show projects depend on
  commercial authorization. The core forbids guest access to licensing daemons, dongles and remote activation.
  A publisher can issue offline signed named features, optionally unbound for authorized render accounts.
  A render manifest can preflight those accounts or carry an allowed locked rendition. Restoring an old
  purchase without a willing publisher remains open.
  [Persistence §7](../persistence.md#7-pins-updates-and-replay), [native §2](../native.md#offline-licences).

- **Document templates with startup macros or custom objects.** OF04 and CA03 show trusted locations used for
  automatic Office and CAD workflows. CA04 shows what viewing without the authoring extension costs. D24 and
  D168 bar work initiated by the document. Keep passive template data and editable host lanes, then offer an
  explicit host command or reviewed Job that starts for the open document. Preserve a preview or native proxy
  for a missing custom object. Automated open-time side effects stay unavailable.
  [Decisions D24, D168](../decisions.md), [persistence §§4, 15](../persistence.md#4-fallbacks-by-kind).

- **Shader-only effects and 3D compositing in a farm.** VI04 and VI08 show hardware-assisted effects and worker
  installation are established workflows. A shader-only package needs a qualified device even on a headless
  node. X39 also withholds scene camera and light reads. Offer qualified software where available, or bake the
  exact requested range with provenance at an authorized workstation. Neither route recreates a missing
  editable scene-input contract.
  [Compute §5](../compute.md#5-plugin-shaders), [ledger X6 and X39](../plan/LEDGER.md#outstanding-objections).
