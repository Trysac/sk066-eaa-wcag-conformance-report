//! Per-criterion matrix, findings output and accessibility statement draft.

use crate::Error;
use crate::scan::Finding;

/// Fixed legal notice carried by every output.
pub const NOTICE: &str = "Not legal advice.";
/// Date the regulation was last verified; re-check before each delivery.
pub const VERIFIED: &str = "2026-12-03";
/// Largest accepted scope file, in bytes.
pub const MAX_SCOPE_BYTES: usize = 65536;

const MAX_VALUE: usize = 1000;
const MAX_FIELDS: usize = 32;
const COVERAGE: &str = "Only automated, heuristic checks ran; manual review is still required.";
const FIELDS: [&str; 5] = ["product", "organisation", "date", "scope", "contact"];

const LIMITATIONS: [&str; 5] = [
    "Eight heuristic checks run; they do not cover every WCAG 2.2 AA criterion.",
    "Keyboard, focus, screen reader and zoom behaviour need manual review.",
    "Contrast on compiled CSS and real browsers are not tested.",
    "Static markup only: scripts and rendered state are never executed.",
    "This draft is not a certification and is not legal advice.",
];

const AUTO: &str = "1.1.1 1.3.1 1.4.4 2.4.3 2.4.4 3.1.1 3.3.2 4.1.2";
const MANUAL_A: &str = "1.3.2 1.3.4 1.4.1 1.4.3 1.4.10 1.4.11 1.4.12 1.4.13";
const MANUAL_B: &str = "2.1.1 2.1.2 2.4.1 2.4.2 2.4.5 2.4.6 2.4.7 2.4.11 2.5.8";
const MANUAL_C: &str = "3.2.1 3.2.2 3.3.1";

/// All WCAG 2.2 level A and AA success criteria as (id, name).
pub const CRITERIA: [(&str, &str); 55] = [
    ("1.1.1", "Non-text Content"),
    ("1.2.1", "Audio-only and Video-only (Prerecorded)"),
    ("1.2.2", "Captions (Prerecorded)"),
    ("1.2.3", "Audio Description or Media Alternative"),
    ("1.2.4", "Captions (Live)"),
    ("1.2.5", "Audio Description (Prerecorded)"),
    ("1.3.1", "Info and Relationships"),
    ("1.3.2", "Meaningful Sequence"),
    ("1.3.3", "Sensory Characteristics"),
    ("1.3.4", "Orientation"),
    ("1.3.5", "Identify Input Purpose"),
    ("1.4.1", "Use of Color"),
    ("1.4.2", "Audio Control"),
    ("1.4.3", "Contrast (Minimum)"),
    ("1.4.4", "Resize Text"),
    ("1.4.5", "Images of Text"),
    ("1.4.10", "Reflow"),
    ("1.4.11", "Non-text Contrast"),
    ("1.4.12", "Text Spacing"),
    ("1.4.13", "Content on Hover or Focus"),
    ("2.1.1", "Keyboard"),
    ("2.1.2", "No Keyboard Trap"),
    ("2.1.4", "Character Key Shortcuts"),
    ("2.2.1", "Timing Adjustable"),
    ("2.2.2", "Pause, Stop, Hide"),
    ("2.3.1", "Three Flashes or Below Threshold"),
    ("2.4.1", "Bypass Blocks"),
    ("2.4.2", "Page Titled"),
    ("2.4.3", "Focus Order"),
    ("2.4.4", "Link Purpose (In Context)"),
    ("2.4.5", "Multiple Ways"),
    ("2.4.6", "Headings and Labels"),
    ("2.4.7", "Focus Visible"),
    ("2.4.11", "Focus Not Obscured (Minimum)"),
    ("2.5.1", "Pointer Gestures"),
    ("2.5.2", "Pointer Cancellation"),
    ("2.5.3", "Label in Name"),
    ("2.5.4", "Motion Actuation"),
    ("2.5.7", "Dragging Movements"),
    ("2.5.8", "Target Size (Minimum)"),
    ("3.1.1", "Language of Page"),
    ("3.1.2", "Language of Parts"),
    ("3.2.1", "On Focus"),
    ("3.2.2", "On Input"),
    ("3.2.3", "Consistent Navigation"),
    ("3.2.4", "Consistent Identification"),
    ("3.2.6", "Consistent Help"),
    ("3.3.1", "Error Identification"),
    ("3.3.2", "Labels or Instructions"),
    ("3.3.3", "Error Suggestion"),
    ("3.3.4", "Error Prevention (Legal, Financial, Data)"),
    ("3.3.7", "Redundant Entry"),
    ("3.3.8", "Accessible Authentication (Minimum)"),
    ("4.1.2", "Name, Role, Value"),
    ("4.1.3", "Status Messages"),
];

/// Output format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// Compact JSON followed by a newline.
    Json,
    /// Markdown.
    Md,
}

/// Status of one criterion in the matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// At least one automated rule failed for this criterion.
    Fail,
    /// An automated rule covers it and found nothing; this is not a full pass.
    PassAutomated,
    /// No automated rule decides it; a human must review it.
    ManualReview,
    /// Nothing in this tool looks at it.
    NotTested,
}

impl Status {
    /// Stable text used in both output formats.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Fail => "fail",
            Self::PassAutomated => "pass (automated checks only)",
            Self::ManualReview => "manual review required",
            Self::NotTested => "not tested",
        }
    }

    /// Short explanation shown next to the status.
    #[must_use]
    pub fn note(self) -> &'static str {
        match self {
            Self::Fail => "see findings",
            Self::PassAutomated => "no automated finding; manual review still required",
            Self::ManualReview => "needs human review (keyboard, focus, screen reader, zoom)",
            Self::NotTested => "not covered by this tool",
        }
    }
}

fn listed(list: &str, id: &str) -> bool {
    list.split(' ').any(|x| x == id)
}

/// Status of the criterion `id` given the findings of a run.
#[must_use]
pub fn status_for(id: &str, findings: &[Finding]) -> Status {
    if findings.iter().any(|f| f.criteria.contains(&id)) {
        Status::Fail
    } else if listed(AUTO, id) {
        Status::PassAutomated
    } else if listed(MANUAL_A, id) || listed(MANUAL_B, id) || listed(MANUAL_C, id) {
        Status::ManualReview
    } else {
        Status::NotTested
    }
}

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if u32::from(c) < 0x20 => put(&mut o, format_args!("\\u{:04x}", u32::from(c))),
            c => o.push(c),
        }
    }
    o
}

fn put(out: &mut String, args: std::fmt::Arguments<'_>) {
    std::fmt::Write::write_fmt(out, args).unwrap_or_default();
}

fn banner() -> String {
    format!("{NOTICE} Regulation last verified: {VERIFIED} (re-check before each delivery).")
}

fn md_head(title: &str) -> String {
    format!("# {title}\n\n{}\n\n{COVERAGE}\n\n", banner())
}

fn finding_json(f: &Finding) -> String {
    let crit: Vec<String> = f.criteria.iter().map(|c| format!(r#""{c}""#)).collect();
    let mut out = String::from("{");
    put(&mut out, format_args!(r#""rule":"{}","#, f.rule));
    put(
        &mut out,
        format_args!(r#""criteria":[{}],"#, crit.join(",")),
    );
    put(&mut out, format_args!(r#""file":"{}","#, esc(&f.file)));
    put(&mut out, format_args!(r#""line":{},"#, f.line));
    put(&mut out, format_args!(r#""severity":"{}","#, f.severity));
    put(&mut out, format_args!(r#""message":"{}"}}"#, f.message));
    out
}

fn finding_md(f: &Finding) -> String {
    let mut out = format!("- {}:{}: ", f.file, f.line);
    put(
        &mut out,
        format_args!("{} ({}) ", f.rule, f.criteria.join(", ")),
    );
    put(&mut out, format_args!("[{}] {}", f.severity, f.message));
    out
}

fn findings_md(findings: &[Finding]) -> String {
    let mut out = format!("Findings: {}\n\n", findings.len());
    for f in findings {
        out.push_str(&finding_md(f));
        out.push('\n');
    }
    if findings.is_empty() {
        out.push_str("No findings from the automated rules.\n");
    }
    out
}

fn envelope(findings: &[Finding], extra: &str) -> String {
    let items: Vec<String> = findings.iter().map(finding_json).collect();
    let mut out = String::from("{");
    put(&mut out, format_args!(r#""notice":"{NOTICE}","#));
    put(
        &mut out,
        format_args!(r#""regulation_verified":"{VERIFIED}","#),
    );
    put(&mut out, format_args!(r#""count":{},"#, findings.len()));
    out.push_str(extra);
    put(
        &mut out,
        format_args!(r#""findings":[{}]}}"#, items.join(",")),
    );
    out.push('\n');
    out
}

fn criteria_json(findings: &[Finding]) -> String {
    let mut rows: Vec<String> = Vec::new();
    for (id, name) in CRITERIA {
        let status = status_for(id, findings);
        let mut row = format!(r#"{{"id":"{id}","name":"{}","#, esc(name));
        put(&mut row, format_args!(r#""status":"{}","#, status.label()));
        put(&mut row, format_args!(r#""note":"{}"}}"#, status.note()));
        rows.push(row);
    }
    format!(r#""criteria":[{}],"#, rows.join(","))
}

/// Renders the findings of a run (the `check` command).
#[must_use]
pub fn render_findings(findings: &[Finding], format: Format) -> String {
    if format == Format::Json {
        return envelope(findings, "");
    }
    let mut out = md_head("EAA / WCAG 2.2 AA automated check");
    out.push_str(&findings_md(findings));
    out
}

/// Renders the per-criterion matrix plus the findings (the `report` command).
#[must_use]
pub fn render_report(findings: &[Finding], format: Format) -> String {
    if format == Format::Json {
        return envelope(findings, &criteria_json(findings));
    }
    let mut out = md_head("EAA / WCAG 2.2 AA conformance report");
    out.push_str("| Criterion | Name | Status | Note |\n");
    out.push_str("|---|---|---|---|\n");
    for (id, name) in CRITERIA {
        let status = status_for(id, findings);
        let (label, note) = (status.label(), status.note());
        put(
            &mut out,
            format_args!("| {id} | {name} | {label} | {note} |\n"),
        );
    }
    out.push('\n');
    out.push_str(&findings_md(findings));
    out
}

/// Values read from a scope file; unknown keys are kept but never printed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scope {
    fields: Vec<(String, String)>,
}

fn clean(c: char) -> char {
    if c.is_control() { ' ' } else { c }
}

impl Scope {
    /// Value of `key` with control characters replaced, or a placeholder to complete.
    #[must_use]
    pub fn value(&self, key: &str) -> String {
        let found = self.fields.iter().find(|(k, _)| k == key);
        match found {
            Some((_, v)) => v.chars().map(clean).collect(),
            None => format!("[{key} to complete]"),
        }
    }
}

struct Parser {
    c: Vec<char>,
    i: usize,
}

impl Parser {
    fn ws(&mut self) {
        while self.c.get(self.i).is_some_and(|c| c.is_whitespace()) {
            self.i += 1;
        }
    }

    fn eat(&mut self, want: char) -> bool {
        self.ws();
        let hit = self.c.get(self.i) == Some(&want);
        if hit {
            self.i += 1;
        }
        hit
    }

    fn next_char(&mut self) -> Result<char, Error> {
        let ch = self.c.get(self.i).copied();
        self.i += 1;
        ch.ok_or(Error::Scope("unterminated string"))
    }

    fn escape(&mut self) -> Result<char, Error> {
        match self.next_char()? {
            c @ ('"' | '\\' | '/') => Ok(c),
            'n' => Ok('\n'),
            't' => Ok('\t'),
            _ => Err(Error::Scope("unsupported escape")),
        }
    }

    fn string(&mut self) -> Result<String, Error> {
        if !self.eat('"') {
            return Err(Error::Scope("expected a string"));
        }
        let mut s = String::new();
        loop {
            match self.next_char()? {
                '"' => return Ok(s),
                '\\' => s.push(self.escape()?),
                c if c.is_control() => return Err(Error::Scope("control character")),
                c => s.push(c),
            }
            if s.len() > MAX_VALUE {
                return Err(Error::Limit("scope value too long"));
            }
        }
    }
}

/// Parses a scope file: one JSON object whose values are all strings.
///
/// Known keys are `product`, `organisation`, `date`, `scope` and `contact`.
/// Only the escapes `\"`, `\\`, `\/`, `\n` and `\t` are supported.
///
/// # Errors
///
/// Returns [`Error::Scope`] for malformed input and [`Error::Limit`] when the text is
/// over 64 KiB, a value is over 1000 bytes or there are more than 32 fields.
pub fn parse_scope(text: &str) -> Result<Scope, Error> {
    if text.len() > MAX_SCOPE_BYTES {
        return Err(Error::Limit("scope file exceeds 64 KiB"));
    }
    let mut p = Parser {
        c: text.chars().collect(),
        i: 0,
    };
    if !p.eat('{') {
        return Err(Error::Scope("scope must be a JSON object"));
    }
    let mut fields = Vec::new();
    if !p.eat('}') {
        loop {
            let key = p.string()?;
            if !p.eat(':') {
                return Err(Error::Scope("expected a colon"));
            }
            let value = p.string()?;
            if fields.len() >= MAX_FIELDS {
                return Err(Error::Limit("too many scope fields"));
            }
            fields.push((key, value));
            if p.eat('}') {
                break;
            }
            if !p.eat(',') {
                return Err(Error::Scope("expected a comma or a closing brace"));
            }
        }
    }
    p.ws();
    if p.i != p.c.len() {
        return Err(Error::Scope("trailing data after the object"));
    }
    Ok(Scope { fields })
}

fn status_text(findings: &[Finding]) -> String {
    if findings.is_empty() {
        return String::from("No automated findings; manual review is still required.");
    }
    let n = findings.len();
    format!("{n} automated finding(s); not conformant until fixed.")
}

fn issue_json(f: &Finding) -> String {
    let plain = format!("{}:{}: {} ", f.file, f.line, f.rule);
    format!(r#""{}""#, esc(&format!("{plain}{}", f.message)))
}

fn statement_json(findings: &[Finding], scope: &Scope) -> String {
    let mut out = String::from("{");
    put(&mut out, format_args!(r#""notice":"{NOTICE}","#));
    put(
        &mut out,
        format_args!(r#""regulation_verified":"{VERIFIED}","#),
    );
    for key in FIELDS {
        put(
            &mut out,
            format_args!(r#""{key}":"{}","#, esc(&scope.value(key))),
        );
    }
    let status = esc(&status_text(findings));
    put(&mut out, format_args!(r#""status":"{status}","#));
    let issues: Vec<String> = findings.iter().map(issue_json).collect();
    put(
        &mut out,
        format_args!(r#""known_issues":[{}],"#, issues.join(",")),
    );
    let items: Vec<String> = LIMITATIONS.iter().map(|l| format!(r#""{l}""#)).collect();
    put(
        &mut out,
        format_args!(r#""limitations":[{}]}}"#, items.join(",")),
    );
    out.push('\n');
    out
}

/// Renders the accessibility statement draft (the `statement` command).
///
/// Missing scope values become placeholders; the draft never claims conformity.
#[must_use]
pub fn render_statement(findings: &[Finding], scope: &Scope, format: Format) -> String {
    if format == Format::Json {
        return statement_json(findings, scope);
    }
    let mut out = md_head("Accessibility statement (draft)");
    for key in FIELDS {
        put(&mut out, format_args!("- {key}: {}\n", scope.value(key)));
    }
    out.push_str("\n## Conformance status\n\n");
    out.push_str(&status_text(findings));
    out.push_str("\n\n## Known issues\n\n");
    out.push_str(&findings_md(findings));
    out.push_str("\n## Limitations\n\n");
    for item in LIMITATIONS {
        put(&mut out, format_args!("- {item}\n"));
    }
    out
}
