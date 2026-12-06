---
name: eaa-wcag-conformance-report
description: "Audit HTML and templates against WCAG 2.2 AA and produce a per-criterion conformance report plus an accessibility statement draft for EAA. Not legal advice. Use when preparing an EU release that falls under the European Accessibility Act."
metadata:
  version: "1.0.0"
---

# EAA / WCAG 2.2 AA conformance report (Lite)

Not legal advice. Regulation last verified: 2026-12-03 (re-check before each delivery). This skill never certifies conformity; it lists what eight heuristic checks found and what a human must still review.

## When to use

Use when preparing an EU release that needs a WCAG 2.2 AA review.

- "Make a WCAG / EAA conformance report."
- "Prepare the accessibility statement."
- Review of HTML, Vue, Svelte, Razor or Jinja templates before an EU launch.

## When NOT to use

- A full conformance claim from the static scan alone: many WCAG criteria need manual and assistive technology testing.
- Native mobile apps: use android-compose-review, swiftui-ios-review or flutter-app-review for their accessibility checks.
- Translation readiness: use i18n-extraction-audit.
- Legal advice on EAA scope: the statement is a draft, not legal advice.
- Runtime audits of a live site: use axe or Lighthouse in a browser; this skill reads HTML and templates.

## Agent flow

1. Find the static HTML and templates of the project.
2. Run `sh scripts/check.sh <path>` and read the `file:line: RULE message` lines.
3. Review each finding in context; fix the minimum needed.
4. Walk through `references/checklist.md` for keyboard, focus, screen reader and zoom checks.
5. Write the report: per criterion, one of fail, pass (automated checks only), manual review required, not tested.
6. Write a statement draft with date, scope and limitations, and the line "Not legal advice."

## Scripts

`scripts/check.sh <path>` runs `scripts/scan.awk` with POSIX sh and awk only, on a file or a directory. Exit codes: 0 no findings, 1 findings, 2 usage error. It covers the same eight rules as the CLI, but line by line: a tag split over several lines is not analysed.

## Limits

No legal advice, no certification, no real screen readers, no contrast on compiled CSS, no browsers. A pass here means only that the automated checks found nothing.
