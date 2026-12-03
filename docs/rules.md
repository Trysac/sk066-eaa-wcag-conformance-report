# Rules

All rules are heuristic, line-aware tag checks on static markup. Severity is always `error`. Not legal advice. Regulation last verified: 2026-12-03.

## SK066-R01

What: an `img` without an `alt` attribute (1.1.1). Why: screen reader users get no text alternative. Fix: add `alt` text, or `alt=""` for decorative images. Caveat: the quality of the text is not judged.

## SK066-R02

What: `input`, `select` or `textarea` without an accessible label (1.3.1, 3.3.2). Why: the control has no name. Fix: a `label for`, a wrapping `label`, `aria-label` or `aria-labelledby`. Caveat: hidden, submit, button, reset and image inputs are skipped; a `for` is matched by text only.

## SK066-R03

What: an `html` element without a non-empty `lang` (3.1.1). Why: screen readers pick the wrong pronunciation. Fix: `<html lang="en">`. Caveat: fragments without an `html` tag are not flagged.

## SK066-R04

What: a heading level that jumps down by more than one, such as h1 then h4 (1.3.1). Fix: use consecutive levels. Caveat: order is per file, so included partials can raise false positives.

## SK066-R05

What: a link with `href` or a button with no name, or only vague text such as click here or read more (2.4.4, 4.1.2). Fix: descriptive text, `aria-label` or an image with `alt`. Caveat: text from template expressions counts as a name.

## SK066-R06

What: a viewport meta with `user-scalable=no` (or 0) or `maximum-scale` below 2 (1.4.4). Fix: remove the restriction.

## SK066-R07

What: a `tabindex` greater than 0 (2.4.3). Fix: use 0 or -1 and a natural DOM order.

## SK066-R08

What: `aria-hidden="true"` on a focusable element: a link with `href`, button, select, textarea, summary, non-hidden input, or any element with `tabindex` 0 or more (4.1.2). Disabled elements are skipped. Fix: remove `aria-hidden` or make the element unfocusable. Caveat: focusable descendants of a hidden container are not detected.
