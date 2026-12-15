# D02 · Ranked plugin targets

**15 December 2026 · first pass delivered, not accepted.** Three first-pass lists of 100 products, one per source
app, are in [pass1](pass1/): After Effects ([list](pass1/ae.tsv), [notes](pass1/ae-notes.md)), Premiere Pro
([list](pass1/pr.tsv), [notes](pass1/pr-notes.md)) and Photoshop ([list](pass1/ps.tsv),
[notes](pass1/ps-notes.md)). None passes the checks below yet:

| List | Task | Weakness found by the integrator | Second pass |
|---|---|---|---|
| After Effects | T1 | All 100 slots come from one store's archive, so the list ranks that store, not the field | T1b, running |
| Premiere Pro | T2 | 72 of 100 slots sit at tier T4. The scout could not open pages, only search excerpts | T2b, running on the Mac |
| Photoshop | T3 | 60 of 100 slots sit at tier T4, for the same reason | T3b, running on the Mac |

**Method amendment (Fable, 15 December 2026; Astra's vote owed).** No single adoption source may fill more than
40 of the 100 ranked slots. Each second pass also delivers a separate **long tail** list with no cap: uncommon or
demanding products that expose design gaps, with aliases mapped, an author example and the cause of any
unsupported feature. The accepted lists will sit beside the frozen
[300-case engineering sample](../cases.tsv), which is not a ranking and does not change. Method is from
[PROMPTS · D02](../PROMPTS.md#d02--what-top-100-means). Back to the [queue](../QUEUE.md).

## What a rank means here

A rank orders products by **public evidence that people use them**. It is not a sales figure, a download count or a
bestseller claim. A first search on 15 December 2026 found no survey with usage percentages for any of the three
apps and no public install counts on the vendor marketplace. So most rows will rest on evidence tiers. Where
evidence runs out the list is called a **prioritized shortlist** and the header states how many slots lack
evidence.

| Tier | Evidence | May rank |
|---|---|---|
| T1 | A comparable public figure inside one named source and period: a dated position in a reseller's or marketplace's sorted list, a rating count, an install count | Anywhere. Ordered by that figure within its source |
| T2 | Named by two or more independent practitioner sources in the last 24 months (community thread, training course, studio workflow post), and an active product page for the stated host and edition | Below T1 |
| T3 | One independent practitioner source, or the host vendor's own partner listing | Below T2 |
| T4 | Vendor marketing or an affiliate roundup only | Counted as a slot lacking evidence. Never above a reserve with better evidence |

Order within a tier: the comparable figure, then the number of independent sources, then recency, then name.
Affiliate mentions and bundle membership are recorded and never raise a tier. A suite counts once. A feature the
host app now ships natively is excluded with the reason.

## Columns

`rank` · `id` (existing case ID where the product is already sampled, else a new `T-AE-nnn`, `T-PR-nnn`,
`T-PS-nnn`) · `product` · `publisher` · `type` (plugin, suite, script, panel, integration) · `host_edition` ·
`checked` (date) · `behavior_url` (public page that shows what the artist does) · `adoption_source` ·
`metric` · `period` · `tier` · `rationale` · `uncertain` · `basic` · `advanced` · `edge` (three workflows, each a
case ID or a new ID) · `route` (contract and host patch, or `gap:` with the owner) · `phase`.

Each list also carries: inclusion rules, displaced candidates with reasons, the unanswered search queries, and a
**technical coverage priority** column kept apart from rank, so an uncommon but demanding product is never lost.

## Checks before a list is accepted

1. One hundred distinct products, each verified for the exact host and a current edition.
2. Every T1 figure opens at the cited URL on the cited date.
3. Every new capability claim is tested against one counterexample from another host.
4. An independent reviewer samples ten rows per list and tries to break identity, host and tier.
