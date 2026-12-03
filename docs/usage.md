# Usage

Not legal advice. Regulation last verified: 2026-12-03 (re-check before each delivery).

## Commands

- `eaa-report check <path> [--format json|md]`: findings only.
- `eaa-report report <path> [--format json|md]`: the per-criterion matrix plus the findings.
- `eaa-report statement <path> [--scope scope.json] [--format json|md]`: accessibility statement draft.

`<path>` is a file or a directory. Directories are walked in sorted order; hidden entries, `node_modules` and symbolic links are skipped. Supported extensions: `.html`, `.htm`, `.vue`, `.svelte`, `.cshtml`, `.j2`, `.erb`.

## Scope file

One JSON object with string values: `product`, `organisation`, `date`, `scope`, `contact`. Missing keys become placeholders such as `[contact to complete]`. Limits: 64 KiB file, 1000 bytes per value, 32 fields. Supported escapes: `\"`, `\\`, `\/`, `\n`, `\t`.

## Limits

Files over 2 MiB, more than 5000 files, directory nesting over 32 levels and tags over 4096 bytes are rejected or ignored with a typed error code (`limit`).

## Statuses in the matrix

- `fail`: an automated rule found a problem.
- `pass (automated checks only)`: no automated finding; manual review is still required.
- `manual review required`: keyboard, focus, screen reader, zoom and similar checks.
- `not tested`: nothing in this tool looks at it.

## Exit codes

`0` no findings, `1` findings, `2` usage or input error. Errors print `error[code]: message` on standard error, with the codes `usage`, `not_found`, `io`, `limit` and `scope`.
