# D02 · Premiere Pro plugin targets, prioritised shortlist (checked 2026-12-15)

Companion to `pr.tsv` (100 rows). Method: plugins-home `919f5175d62d:docs/system/plan/design/targets/README.md` and PROMPTS D02.
Case IDs were reused from `cases.tsv` at the same commit where the product is the same.

**Status: prioritised shortlist, not a ranking.** 72 of the 100 slots lack evidence (T4). Tier counts: T1 2, T2 4, T3 22, T4 72.

**Retrieval limit.** All evidence came from web-search result excerpts (20 queries). No page was opened directly: the brief allowed no child agents and this session had no direct page fetcher. So README acceptance check 1 (host and edition verified per row) and check 2 (each T1 figure opens at its URL) are **not met**. A fetch pass must confirm both T1 figures and the Premiere 26 support of every row before the list is accepted. `host_edition` holds the vendor's claim, never a verified fact.

## Inclusion rules applied
- Eligible: a third-party product a Premiere Pro user installs and runs inside Premiere or drives Premiere from: effect or transition plugin, importer or exporter, CEP or UXP panel, VST3 or AU audio plugin hosted by Premiere, or a control-surface or service integration with a Premiere profile or extension. Each row has an active product page.
- Excluded: standalone apps that only exchange XML or EDL, template-only packs with no extension (MOGRT or project files), LUT packs, discontinued products, and features Premiere now ships natively.
- A suite counts once. Magic Bullet Suite is one row, using PR035 (its Looks component is the sampled case). Boris FX Sapphire, Continuum and Mocha Pro are separate products and get separate rows. Bundle membership (Maxon One, Red Giant Complete, FxFactory store, Ultimate Toolkit) did not merge or raise rows.
- Affiliate and vendor-blog mentions are recorded and never counted toward a tier. These include Premiere Copilot, Cutback, Soundstripe, Storyblocks, Epidemic, Motion Array, PremiumBeat and Pixflow roundups, Boris FX comparison blogs, and the Editors Keys retailer blog. A competitor's test (Cutback) counts as one third-party mention at most.
- Adobe's own third-party plug-ins page is a host-vendor partner listing, so it gives T3. An Adobe Exchange listing alone is a self-serve marketplace entry and does not raise a tier. The same goes for an Adobe blog post: Dropbox Replay is the one exception, kept at T3 as host-vendor publicity, and it can be challenged.
- T1 rows come from two incomparable sources, Capterra rating count and Videohive sales count. They are ordered by name only and must not be read as a cross-source order.
- Order within T3: number of independent sources, then recency, then name. Within T4: product name (A–Z).
- FxFactory-hosted products are marked macOS only. Cinegy and CyberLink are marked Windows only.

## Native-feature exclusions (Premiere 25.x–26.x)
- Film Impact transitions and effects: integrated into Premiere from 25.5 after Adobe's acquisition (Videomaker and the Adobe video partner page). Excluded.
- Frame.io panel: ships with Premiere. Excluded.
- Speech to Text, captions and Text-Based Editing: native. This displaced pure-transcription panels (see Transcriptive below).
- Enhance Speech, Auto Ducking and Remix: native. The audio rows kept are ones that tests show go beyond Enhance Speech.
- Generative Extend (Firefly), Auto Reframe, Scene Edit Detection, Morph Cut, Warp Stabilizer, Synchronize by audio and Multi-Camera: native. The PluralEyes use case is now native.
- Native OpenEXR import has replaced fnord ProEXR for Premiere, and only older ProEXR Premiere builds shipped. Excluded.
- Overlap noted but kept: native object masking vs FxFactory Background Remover (PR055). Native media-intelligence search vs Jumper (PR075, which adds offline and visual search). Native Warp Stabilizer vs Mercalli (PR044, which adds rolling-shutter repair).

## Displaced candidates and reasons
- Red Giant PluralEyes (PR018): discontinued by Maxon, and sync is native.
- Synthetic Aperture Color Finesse (PR039) and NewBlue Transitions 3 Ultimate (PR069): historical listings, no current edition.
- Loupedeck CT and Live: hardware discontinued in 2025, and the plugin marketplace ended on 2026-03-30 (Fstoppers 2026 guide). Its successor is row T-PR-004.
- Digital Anarchy Transcriptive Rough Cutter: marked discontinued on aescripts. Text-Based Editing is native.
- Film Impact (all packs): now native.
- fnord ProEXR: native EXR import, and no current Premiere build.
- Accusonus ERA and GoPro ReelSteady: discontinued.
- Danimotions Premiere PRO Pack (Videohive, 2,094 sales per search excerpt): a template pack with no extension, so not eligible. It is the highest Videohive figure seen.
- RoyalPixels Glitch Transitions & Titles, ionestudio 1500+ Transitions (ATOMX panel) and Premiumilk Vertical Transitions (PremiumBuilder panel): eligible Videohive panel packs, but no sales figure was captured. Each would be T4, and one MYFX row already covers the pattern.
- Cutback Premiere Assistant: vendor-only evidence, and its test is self-serving.
- Knights Chronicler (PR005), Arrow (PR007) and Compass (PR009); FxFactory Photo Montage (PR060) and Auto Balancer (PR061); Accentize DialogueEnhance (PR080): vendor-only evidence, ranked below kept T4 rows on spread. Arrow is host-only. DialogueEnhance is a sibling of DeRoom.
- Free Transitions Plug-in for Adobe Premiere Pro (Exchange, 23 ratings at 2.7): publisher unidentified.
- aescripts Premiere tools (Ultimate Toolkit bundle, Markers Pro, Sequence Hub, One Click Export, Permanent Markers, AI Color Match Pro): seen only on aescripts storefront tabs. Possible T4 reserves.
- Simon Says, Quickture, Pond5 add-on, Envato Elements extension, Kollaborate, ftrack and Postlab: searches returned nothing on them, so they are unverified reserves.

## Search queries that returned nothing useful
- `aescripts Premiere Pro plugins bestsellers`: storefront tabs only, no sorted best-seller list.
- `exchange.adobe.com Premiere Pro plugin ratings installs most popular`: no install counts, and one rating count for an unknown publisher.
- `site:reddit.com premiere plugins you can't live without Excalibur Neat Video Beauty Box`: no Reddit threads returned.
- `reddit r/editors must have Premiere Pro plugins 2025`: no Reddit threads, vendor blogs only.
- `toolfarm best sellers Premiere Pro plugins`: no dated sorted list, only an undated best-seller post and a 2018 reader vote.
- `aescripts BeatEdit for Premiere Pro reviews ratings Easify Drag Zoom Pro SubMachine`: "No reviews yet", and no data on the others.
- `Premiere Pro panel transcription Simon Says Transcriptive Quickture AI rough cut review`: nothing on Simon Says or Quickture.
- `Film Impact ... Envato Elements extension Pond5 add-on Premiere`: nothing on Envato or Pond5.
- `Premiere Pro review approval panel extension Dropbox Replay Wipster Postlab ftrack Kollaborate`: nothing on Postlab, ftrack or Kollaborate.
- `creativebloq best plugins for Premiere Pro list` and the Jonny Elwyn toolbox: only the opening entries came back.

## Sources that failed to open
No page was opened, by design (see the retrieval limit). The following were seen only as truncated excerpts and should be fetched first:
- the Capterra AutoCut reviews page;
- Videohive comments/27583997 (MYFX);
- the Creative Bloq 10-best article;
- jonnyelwyn.co.uk toolbox;
- Adobe helpx third-party plug-ins (full list);
- ProVideo Coalition RX 11, RX 12, Clarity Vx and Goyo/dxRevive shootouts;
- Fstoppers 2026 console guide;
- the Toolfarm top-5-under-$100 post;
- Adobe Video Partner Finder.

## Slots lacking evidence
72 (all T4). Another 13 T3 rows rest only on the Adobe host listing or a single source.

## Ten rows I am least sure of
1. T-PR-001 MYFX Transitions: item identity, author and the 1,651 figure are from an excerpt, and buyers report a broken panel.
2. PR017 AutoCut T1: the Capterra count is not Premiere-specific and was not opened.
3. T-PR-005 TourBox: may be keystroke mapping, not a Premiere plugin, so eligibility is contestable.
4. T-PR-009 Stream Deck: an official Premiere plugin is unconfirmed.
5. T-PR-004 MX Creative Console: the reviewer could not find the plugin in Premiere's control-surface menu.
6. T-PR-006 Voukoder: current Premiere 26 support and project status are unknown, and its sources are old.
7. PR086 Drastic MediaReactor and PR087 Cinegy: the host listing may be historical.
8. PR041 Neat Video at T3: probably under-ranked, because only old independent sources were seen.
9. PR035 Magic Bullet Suite: suite-vs-Looks identity for the reused ID.
10. PR040, PR057 and PR058 (Frischluft): current Premiere support is unclear.

## Workflows that look hard for any sandboxed plugin system
- AutoCut, AutoPod, FireCut and PrimCut rewrite the whole timeline with ripple edits across linked audio, captions and music from one analysis pass.
- AutoPod picks a multicam angle from several mic tracks while one continuous mix survives every cut.
- Twixtor, RSMB, DE:Noise and Neat Video need source frames outside the trimmed range for optical flow or temporal radius.
- Wipology, RE:Match, Lenscare and Sapphire transitions need a third track or another clip as an extra input the host never passes.
- Mocha Pro, Continuum, Magic Bullet Looks, Titler Pro and Heroglyph open their own full editor window and write results back into effect parameters.
- Drag Zoom Pro and Cinema Grade take drawing and click gestures directly on the host program monitor.
- Gyroflow reads sidecar gyro or flight logs next to the media and uses only the trimmed range.
- iZotope RX spectral repair round-trips to a standalone editor and replaces the clip audio.
- Dropbox Replay, iconik, Curator, LucidLink and the music libraries need account auth, background upload or download, file-system cache control and marker sync both ways.
- Runway, Higgsfield and Topaz send clip frames to a cloud service, wait minutes, and place a duration-matched result on the track above.
