# Heuristic tag tokenizer and a four-state criterion matrix

Status: accepted (generated, pending human review)

## Context

The tool must audit HTML and several template dialects (Vue, Svelte, Razor, Jinja, ERB) with no network, no environment reads and no dependencies, and its report must never overstate conformance. A full HTML parser would fail on template syntax and add a dependency.

## Decision

Use a small tolerant tag tokenizer in the standard library (comments skipped, tag length and nesting capped, quoted attribute values respected) and eight rules over the resulting tags. Report all 55 WCAG 2.2 A and AA criteria in a four-state matrix: fail, pass (automated checks only), manual review required, not tested. Scope files use a minimal strict JSON-object parser with size limits. The binary is `eaa-report` from `src/bin/eaa-report.rs`, since Cargo.toml is factory-owned.

## Consequences

Template syntax never aborts a scan and output is deterministic. Rules are heuristic: false positives and negatives are possible, which docs/rules.md states per rule. A pass is always labelled as covering only the automated checks, so the report cannot read as a conformity claim. Adding rules means extending the rule tables and the status lists.
