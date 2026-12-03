# Criteria checklist

Not legal advice. Regulation last verified: 2026-12-03.

## Covered by the scanner (automated, heuristic)

| Rule | Criteria | Check |
|---|---|---|
| SK066-R01 | 1.1.1 | img has alt |
| SK066-R02 | 1.3.1, 3.3.2 | form control has a label |
| SK066-R03 | 3.1.1 | html has lang |
| SK066-R04 | 1.3.1 | no heading level skipped |
| SK066-R05 | 2.4.4, 4.1.2 | links and buttons have a clear name |
| SK066-R06 | 1.4.4 | zoom is not blocked |
| SK066-R07 | 2.4.3 | no positive tabindex |
| SK066-R08 | 4.1.2 | no aria-hidden on focusable elements |

## Manual review required

- Keyboard: every function works with the keyboard only (2.1.1), no trap (2.1.2).
- Focus: visible (2.4.7), not obscured (2.4.11), logical order (2.4.3).
- Screen reader: names, roles and states make sense (4.1.2), reading order (1.3.2).
- Zoom: 200 percent text and 320 px reflow (1.4.4, 1.4.10).
- Contrast: text 4.5:1 (1.4.3), controls 3:1 (1.4.11).
- Forms: errors identified and suggested (3.3.1, 3.3.3), no redundant entry (3.3.7).
- Targets: at least 24 by 24 CSS px (2.5.8).

Mark each criterion as fail, pass (automated checks only), manual review required or not tested.
