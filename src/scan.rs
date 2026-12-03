//! Heuristic tag scanner implementing the eight SK066 rules.

const SEVERITY: &str = "error";

const RULE_IDS: [&str; 8] = [
    "SK066-R01",
    "SK066-R02",
    "SK066-R03",
    "SK066-R04",
    "SK066-R05",
    "SK066-R06",
    "SK066-R07",
    "SK066-R08",
];

const RULE_CRITERIA: [&[&str]; 8] = [
    &["1.1.1"],
    &["1.3.1", "3.3.2"],
    &["3.1.1"],
    &["1.3.1"],
    &["2.4.4", "4.1.2"],
    &["1.4.4"],
    &["2.4.3"],
    &["4.1.2"],
];

const RULE_MESSAGES: [&str; 8] = [
    "image has no alt attribute",
    "form control has no accessible label",
    "html element has no lang attribute",
    "heading level skipped",
    "link or button has no name or vague text",
    "viewport blocks or limits zoom",
    "positive tabindex changes focus order",
    "aria-hidden on a focusable element",
];

const SKIPPED_INPUTS: [&str; 5] = ["hidden", "submit", "button", "reset", "image"];

const VAGUE: [&str; 7] = [
    "click here",
    "here",
    "read more",
    "more",
    "link",
    "learn more",
    "this",
];

const MAX_TAG_BYTES: usize = 4096;
const MAX_INNER_TAGS: usize = 64;

/// One rule violation found in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Rule id, for example `SK066-R01`.
    pub rule: &'static str,
    /// WCAG 2.2 success criteria the rule maps to.
    pub criteria: &'static [&'static str],
    /// File name as shown to the user, with `/` separators.
    pub file: String,
    /// 1-based line where the offending tag starts.
    pub line: usize,
    /// Severity, always `error`.
    pub severity: &'static str,
    /// Short description of the problem.
    pub message: &'static str,
}

struct Tag {
    name: String,
    closing: bool,
    attrs: Vec<(String, String)>,
    line: usize,
    start: usize,
    end: usize,
}

impl Tag {
    fn attr(&self, name: &str) -> Option<&str> {
        let found = self.attrs.iter().find(|(k, _)| k == name);
        found.map(|(_, v)| v.as_str())
    }

    fn filled(&self, name: &str) -> bool {
        self.attr(name).is_some_and(|v| !v.trim().is_empty())
    }

    fn tabindex(&self) -> Option<i32> {
        self.attr("tabindex")?.trim().parse().ok()
    }
}

fn newlines(s: &str) -> usize {
    s.matches('\n').count()
}

fn tag_end(src: &str, start: usize) -> Option<usize> {
    let mut quote = 0u8;
    let mut braces = 0usize;
    let bytes = src.as_bytes();
    let limit = bytes.len().min(start + 1 + MAX_TAG_BYTES);
    let mut i = start + 1;
    while i < limit {
        let b = bytes[i];
        if b == b'<' && bytes.get(i + 1) == Some(&b'%') {
            // Server template block `<% ... %>`: skip it whole.
            let close = src[i..limit].find("%>")?;
            i += close + 2;
            continue;
        }
        if braces > 0 {
            if b == b'{' {
                braces += 1;
            } else if b == b'}' {
                braces -= 1;
            }
        } else if b == b'{' {
            braces = 1;
        } else if quote != 0 {
            if b == quote {
                quote = 0;
            }
        } else if b == b'"' || b == b'\'' {
            quote = b;
        } else if b == b'>' {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn attr_name(raw: &str) -> String {
    let lower = raw.to_ascii_lowercase();
    let name = lower
        .strip_prefix("v-bind:")
        .or_else(|| lower.strip_prefix("bind:"))
        .or_else(|| lower.strip_prefix(':'))
        .unwrap_or(&lower);
    name.trim_start_matches('[')
        .trim_end_matches(']')
        .to_string()
}

fn starts_tag(bytes: &[u8], i: usize) -> bool {
    match bytes.get(i + 1) {
        Some(b'!') => true,
        Some(b'/') => bytes.get(i + 2).is_some_and(u8::is_ascii_alphabetic),
        Some(b) => b.is_ascii_alphabetic(),
        None => false,
    }
}

fn ends_value(ch: char, quoted: bool, quote: char) -> bool {
    (quoted && ch == quote) || (!quoted && ch.is_whitespace())
}

fn parse_attrs(text: &str) -> Vec<(String, String)> {
    let c: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        while i < c.len() && (c[i].is_whitespace() || c[i] == '/') {
            i += 1;
        }
        let begin = i;
        while i < c.len() && !c[i].is_whitespace() && c[i] != '=' && c[i] != '/' {
            i += 1;
        }
        if begin == i {
            i += 1;
            continue;
        }
        let name: String = c[begin..i].iter().collect();
        while i < c.len() && c[i].is_whitespace() {
            i += 1;
        }
        let mut value = String::new();
        if i < c.len() && c[i] == '=' {
            i += 1;
            while i < c.len() && c[i].is_whitespace() {
                i += 1;
            }
            let quoted = i < c.len() && (c[i] == '"' || c[i] == '\'');
            let quote = c.get(i).copied().unwrap_or(' ');
            if quoted {
                i += 1;
            }
            let from = i;
            while i < c.len() && !ends_value(c[i], quoted, quote) {
                i += 1;
            }
            value = c[from..i].iter().collect();
            if quoted {
                i += 1;
            }
        }
        out.push((attr_name(&name), value));
    }
    out
}

fn parse_tag(inner: &str, line: usize, start: usize, end: usize) -> Option<Tag> {
    let closing = inner.starts_with('/');
    let body = inner.trim_start_matches('/').trim_start();
    let stop = |c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == ':' || c == '.');
    let len = body.find(stop).unwrap_or(body.len());
    let name = &body[..len];
    if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let attrs = if closing {
        Vec::new()
    } else {
        parse_attrs(&body[len..])
    };
    Some(Tag {
        name: name.to_ascii_lowercase(),
        closing,
        attrs,
        line,
        start,
        end,
    })
}

fn tokenize(src: &str) -> Vec<Tag> {
    let bytes = src.as_bytes();
    let lower = src.to_ascii_lowercase();
    let mut tags = Vec::new();
    let mut i = 0;
    let mut line = 1;
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            line += 1;
            i += 1;
        } else if bytes[i] != b'<' || !starts_tag(bytes, i) {
            i += 1;
        } else if src[i..].starts_with("<!--") {
            let end = src[i..].find("-->").map_or(bytes.len(), |p| i + p + 3);
            line += newlines(&src[i..end]);
            i = end;
        } else if let Some(end) = tag_end(src, i) {
            let inner = &src[i + 1..end];
            let parsed = parse_tag(inner, line, i, end + 1);
            line += newlines(inner);
            i = end + 1;
            if let Some(tag) = parsed {
                let raw_text = ["script", "style", "textarea"].contains(&tag.name.as_str());
                if raw_text && !tag.closing {
                    let needle = format!("</{}", tag.name);
                    let stop = lower[i..].find(&needle).map_or(bytes.len(), |p| i + p);
                    line += newlines(&src[i..stop]);
                    i = stop;
                }
                tags.push(tag);
            }
        } else {
            i += 1;
        }
    }
    tags
}

fn is_control(tag: &Tag) -> bool {
    match tag.name.as_str() {
        "select" | "textarea" => true,
        "input" => {
            let kind = tag.attr("type").unwrap_or("text");
            let kind = kind.trim().to_ascii_lowercase();
            !SKIPPED_INPUTS.contains(&kind.as_str())
        }
        _ => false,
    }
}

fn labelled(tag: &Tag, label_for: &[&str], depth: usize) -> bool {
    if depth > 0 || tag.filled("aria-label") || tag.filled("aria-labelledby") {
        return true;
    }
    let id = tag.attr("id").unwrap_or("");
    !id.is_empty() && label_for.contains(&id)
}

fn heading_level(name: &str) -> Option<u8> {
    match name.as_bytes() {
        [b'h', d @ b'1'..=b'6'] => Some(d - b'0'),
        _ => None,
    }
}

fn strip_tags(raw: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in raw.chars() {
        if c == '<' {
            inside = true;
        } else if c == '>' {
            inside = false;
        } else if !inside {
            out.push(c);
        }
    }
    out
}

fn normalize_text(text: &str) -> String {
    let text = text.replace("&nbsp;", " ");
    let words: Vec<&str> = text.split_whitespace().collect();
    let joined = words.join(" ").to_lowercase();
    joined.trim_matches(['.', ':', '!']).to_string()
}

fn names_content(tag: &Tag) -> bool {
    tag.filled("aria-label") || (tag.name == "img" && tag.filled("alt"))
}

fn vague_content(inner: &[Tag], raw: &str) -> bool {
    if inner.iter().any(names_content) {
        return false;
    }
    let norm = normalize_text(&strip_tags(raw));
    norm.is_empty() || VAGUE.contains(&norm.as_str())
}

fn unnamed_or_vague(tags: &[Tag], idx: usize, src: &str) -> bool {
    let tag = &tags[idx];
    if tag.filled("aria-label") || tag.filled("aria-labelledby") || tag.filled("title") {
        return false;
    }
    let rest = &tags[idx + 1..];
    let close = rest
        .iter()
        .take(MAX_INNER_TAGS)
        .position(|t| t.closing && t.name == tag.name);
    close.is_some_and(|n| {
        let text = &src[tag.end..rest[n].start];
        vague_content(&rest[..n], text)
    })
}

fn blocks_zoom(part: &str) -> bool {
    let (key, value) = part.split_once('=').unwrap_or(("", ""));
    let value = value.trim();
    match key.trim() {
        "user-scalable" => value == "no" || value == "0",
        "maximum-scale" => value.parse::<f64>().is_ok_and(|n| n < 2.0),
        _ => false,
    }
}

fn bad_viewport(tag: &Tag) -> bool {
    let named = tag.attr("name").unwrap_or("");
    if !named.trim().eq_ignore_ascii_case("viewport") {
        return false;
    }
    let content = tag.attr("content").unwrap_or("").to_ascii_lowercase();
    content.split([',', ';']).any(blocks_zoom)
}

fn focusable(tag: &Tag) -> bool {
    if tag.attr("disabled").is_some() {
        return false;
    }
    let native = match tag.name.as_str() {
        "a" => tag.attr("href").is_some(),
        "button" | "select" | "textarea" | "summary" => true,
        "input" => {
            let kind = tag.attr("type").unwrap_or("");
            !kind.trim().eq_ignore_ascii_case("hidden")
        }
        _ => false,
    };
    native || tag.tabindex().is_some_and(|n| n >= 0)
}

fn finding(file: &str, rule: usize, line: usize) -> Finding {
    Finding {
        rule: RULE_IDS[rule],
        criteria: RULE_CRITERIA[rule],
        file: file.to_string(),
        line,
        severity: SEVERITY,
        message: RULE_MESSAGES[rule],
    }
}

/// Scans one document and returns its findings sorted by line and rule id.
///
/// The scanner is a tolerant tag tokenizer, not a full HTML parser: comments are
/// skipped, tags longer than 4096 bytes are ignored and scripts are never run.
#[must_use]
pub fn scan_source(file: &str, src: &str) -> Vec<Finding> {
    let tags = tokenize(src);
    let mut label_for: Vec<&str> = Vec::new();
    for tag in &tags {
        if tag.name == "label" && !tag.closing {
            label_for.push(tag.attr("for").unwrap_or(""));
        }
    }
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut prev: Option<u8> = None;
    for (idx, tag) in tags.iter().enumerate() {
        if tag.name == "label" {
            depth = if tag.closing {
                depth.saturating_sub(1)
            } else {
                depth + 1
            };
            continue;
        }
        if tag.closing {
            continue;
        }
        let mut hits: Vec<usize> = Vec::new();
        if tag.name == "img" && tag.attr("alt").is_none() {
            hits.push(0);
        }
        if is_control(tag) && !labelled(tag, &label_for, depth) {
            hits.push(1);
        }
        if tag.name == "html" && !tag.filled("lang") {
            hits.push(2);
        }
        if let Some(level) = heading_level(&tag.name) {
            if prev.is_some_and(|p| level > p + 1) {
                hits.push(3);
            }
            prev = Some(level);
        }
        let linkish = tag.name == "button" || (tag.name == "a" && tag.attr("href").is_some());
        if linkish && unnamed_or_vague(&tags, idx, src) {
            hits.push(4);
        }
        if tag.name == "meta" && bad_viewport(tag) {
            hits.push(5);
        }
        if tag.tabindex().is_some_and(|n| n > 0) {
            hits.push(6);
        }
        let hidden = tag.attr("aria-hidden").unwrap_or("");
        if hidden.trim().eq_ignore_ascii_case("true") && focusable(tag) {
            hits.push(7);
        }
        for rule in hits {
            out.push(finding(file, rule, tag.line));
        }
    }
    out.sort_by_key(|f| (f.line, f.rule));
    out
}
