# V07 · The lead's rulings on the first-picture recheck

**15 December 2026 · written 09:18 UTC by the lead (Opus 5.5 High).** Paper rulings on the sixteen findings of
[PK-CHAIN-GLOW](packets/FIRST/PK-CHAIN-GLOW.md), which compared the merged contract candidate, Astra's PhotoCraft
clause ([A13](A11-astra-amendments-r3.md) follow-up, M2b) and the first-picture closing set revision 2 on exact
bytes. Nothing was built or run. Astra countersigns or answers in the next co-lead task. The edits go into one
revision of each text, made after R04d returns, and the same comparison is repeated on those bytes.

The rule that decides each split: the host owns every colour and storage decision, the artist sees what changes,
nothing the artist cannot see is destroyed, and no text promises more than the pinned editor can do.

| # | Finding | Ruling | Text that yields |
|---|---|---|---|
| 1 | A tagged document's preview goes stale when an unrelated working RGB changes | **Compare what was resolved, not the setting.** The binding holds the resolved profile digest and its source (embedded or working RGB). A tagged document stays valid when working RGB changes; an untagged one goes stale | Contract §8.3 and M2b |
| 2 | Only the closing set checks at Apply; the others say every transfer | **Every transfer**: lookup, before work, warm hit, queued Apply, adoption | Closing set |
| 3 | The pinned session resolver falls back silently on a malformed tag or failed working profile (`color_cmds.rs:442-453, 508-523, 976-989`) | **No fallback.** A malformed tag or a working profile that fails to load blocks by name. This needs a small PhotoCraft change; it is listed as such, not assumed | Contract and M2b gain the closing set's sentence |
| 4 | Under transparency lock, an alpha change from 0 to .001 still stores as code 0 | **Compare after the mask, before storing**: every alpha under the lock equals its input exactly, else refuse. Stored-code equality alone is not enough | Contract §8.3 and M2b |
| 5 | Hidden colour at stored alpha zero: the contract keeps red 200; the closing set blackens changed pixels whose alpha stores at zero | **Keep it.** A pixel whose stored alpha is zero before and after keeps its native colour words (contract line 498, the signal review's sentence, both leads' V04 row B3). Nothing visible changes and nothing the user painted is lost | Closing set |
| 6 | When to stage a sample | The closing set's rule: only on an explicit "Try Glow with sample" and only with no raster target | Contract and M2b |
| 7, 8 | `inspect` length and literals | Four lines first, details on request; literals for a changed or invalid embedded tag; profile names as the editor prints them (`fields.rs:382`); show the position lock | Contract §8.3 |
| 9 | The guide says Convert to Profile makes a copy. At the pin it edits the active document (`color_cmds.rs:1834-1876`) | **Fix the guide**: "To keep the original, duplicate the document first." Glow gets no conversion or copy authority | Closing set |
| 10 | Adobe RGB positive path | The first offer is the built-in sRGB 8-bit finish only; any other profile blocks by name until a pair is qualified. The clipped rounding is shown | M2b |
| 11 | EffectCraft gamma | Show Working Gamma beside the offer; at 2.4 refuse without a matching offer; a gamma change makes the preview stale | Closing set |
| 12 | FilmCraft preview input | Full source, never the reduced fetch at `render/src/lib.rs:615-652` | M2b links the common clause |
| 13 | Costs | Printed counts are estimates and say so; no count is a measured cost; no implied file grant | All three |
| 14 | Concepts | One count method across contract, scaffold and guide (V06, conflict 12). Scaffold generates `Craft.toml` with no colour key | Contract §8.4 and closing set |
| 15 | How often the artist confirms | **Owner question**, already on the sheet. Until decided, the first walk confirms once per placement | — |
| 16 | Release gates | One fixture reference carried through P1 EffectCraft F4, P2 FilmCraft X14 and F4, P4 PhotoCraft F4 and F9, P5 F7, with the tagged twin, invalid tag and queued-Apply race added | Contract §12 and §13 |

After these edits the first picture goes to a two-lead vote on one set of bytes. Proof still waits for an
installed editor: warm and cold races, the sub-code alpha case, hidden-colour round trip, and a fresh author's walk.
