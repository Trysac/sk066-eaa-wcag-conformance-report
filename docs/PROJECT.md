# Project record

## Objective

Audit HTML and templates against WCAG 2.2 AA and produce a per-criterion conformance report plus an accessibility statement draft for EAA. Not legal advice. Use before EU releases

## Scope

- In scope: the public API documented in [README.md](../README.md), documented and tested.
- Out of scope: anything that needs dependencies or I/O without an accepted ADR.

## Timeline

| Date | Event |
|---|---|
| 2026 | Repository created from the factory utility template. |

## Effort metrics

Measured values only; a value that has not been measured stays "pending measurement".

| Metric | Value |
|---|---|
| Tokens (input / output) | 1195418 / 281483 |
| Hours (human) | pending measurement |
| Cost (USD) | 1.9811 |

## Factory run sk066 (measured from API usage)

| Date (UTC) | Phase | Model | Batch | Input | Output | Cache write | Cache read | Cost (USD) |
|---|---|---|---|---|---|---|---|---|
| 2026-12-03 | generation | claude-sonnet-5-5 | yes | 5157 | 128000 | 0 | 5845 | 0.6454 |
| 2026-12-03 | generation | claude-sonnet-5-5 | yes | 5157 | 111790 | 0 | 5845 | 0.5644 |
| 2026-12-03 | fix-1 | claude-sonnet-5-5 | no | 28 | 11213 | 45102 | 506645 | 0.2756 |
| 2026-12-03 | fix-2 | claude-sonnet-5-5 | no | 16 | 2684 | 11317 | 143641 | 0.0695 |
| 2026-12-03 | fix-3 | claude-sonnet-5-5 | no | 6 | 619 | 9546 | 47471 | 0.0348 |
| 2026-12-03 | audit | claude-sonnet-5-5 | no | 14 | 6034 | 47308 | 205616 | 0.1992 |
| 2026-12-03 | fix-4 | claude-sonnet-5-5 | no | 16 | 8882 | 28035 | 228590 | 0.1818 |
| 2026-12-03 | docs | claude-haiku-5-5 | no | 41371 | 12261 | 0 | 0 | 0.0103 |

Total: $1.9811. Prices: Anthropic list prices. Providers serve the current version of each model id, so the date tells which version answered; versions, launch stages and price sources per line are in the factory's model register (docs/MODELS.md).
