# eaa-wcag-conformance-report

Audit HTML and templates against WCAG 2.2 AA and produce a per-criterion conformance report plus an accessibility statement draft for the European Accessibility Act (EAA).

Not legal advice. Regulation last verified: 2026-12-03 (re-check before each delivery).
The tool never certifies conformity. It reports what eight automated, heuristic rules found and which criteria still need a human review.

## Install

```text
cargo build --release
```

The binary is `eaa-report` (`target/release/eaa-report`). It uses no network, reads no environment variables and never executes the analysed code. The free Lite skill in `skill/eaa-wcag-conformance-report/` works without building it.

## Use it in an agent

The skill is the folder `skill/eaa-wcag-conformance-report/`. Copy it to where your agent looks for skills; for Claude Code:

```sh
git clone --depth 1 https://github.com/Trysac/sk066-eaa-wcag-conformance-report.git
mkdir -p ~/.claude/skills
cp -r sk066-eaa-wcag-conformance-report/skill/eaa-wcag-conformance-report ~/.claude/skills/
```

Start a new session and ask for the task ("Make a WCAG / EAA conformance report.") or call it by name: `/eaa-wcag-conformance-report`.

## Usage

Commands, each with `--format json` (default) or `--format md`:

```text
eaa-report check <path>
eaa-report report <path>
eaa-report statement <path> --scope scope.json
```

Input: `.html`, `.htm`, `.vue`, `.svelte`, `.cshtml`, `.j2`, `.erb`. One run and its output:

```text
$ eaa-report check tests/fixtures/good --format json
{"notice":"Not legal advice.","regulation_verified":"2026-12-03","count":0,"findings":[]}
```

Rules: SK066-R01 image without alt, R02 control without label, R03 html without lang, R04 heading level skip, R05 link or button without name, R06 zoom blocked, R07 positive tabindex, R08 aria-hidden on focusable. `report` marks each of the 55 level A and AA criteria as fail, pass (automated checks only), manual review required or not tested. See `docs/usage.md` and `docs/rules.md`.

## Exit codes

| Code | Meaning |
|---|---|
| `0` | No findings |
| `1` | Findings (severity error) |
| `2` | Usage error, missing path or unreadable input |
