//! Tests of the public API, from outside the crate.

use proptest::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};

// Its own import group: the crate name varies per repository.
use eaa_wcag_conformance_report::{
    CRITERIA, Error, Format, Status, collect_files, parse_scope, render_findings, render_report,
    render_statement, run, scan_path, scan_source, status_for,
};

const DESC_A: &str = "Audit HTML and templates against WCAG 2.2 AA ";
const DESC_B: &str = "and produce a per-criterion conformance report ";
const DESC_C: &str = "plus an accessibility statement draft for EAA. ";
const DESC_D: &str = "Not legal advice. Use when preparing an EU release ";
const DESC_E: &str = "that falls under the European Accessibility Act.";

fn rules(src: &str) -> Vec<&'static str> {
    let found = scan_source("t.html", src);
    found.iter().map(|f| f.rule).collect()
}

fn quiet(src: &str) -> bool {
    rules(src).is_empty()
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| String::from(*s)).collect()
}

fn fixture(name: &str) -> String {
    format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
}

fn temp(name: &str) -> PathBuf {
    let pid = std::process::id();
    let base = std::env::temp_dir();
    let dir = base.join(format!("eaa-{pid}-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn put(dir: &Path, rel: &str) {
    fs::write(dir.join(rel), "<p>x</p>").expect("write file");
}

#[test]
fn r01_image_alt() {
    assert_eq!(rules(r#"<img src="a.png">"#), ["SK066-R01"]);
    assert!(quiet(r#"<img src="a.png" alt="Logo">"#));
    assert!(quiet(r#"<img src="a.png" alt="">"#));
}

#[test]
fn r02_form_control_label() {
    assert_eq!(rules(r#"<input type="text" name="q">"#), ["SK066-R02"]);
    assert_eq!(rules("<select></select><textarea></textarea>").len(), 2);
    assert!(quiet(r#"<input type="text" aria-label="Search">"#));
    assert!(quiet(r#"<label for="q">Q</label><input id="q">"#));
    assert!(quiet(r#"<label>Q <input type="text"></label>"#));
    assert!(quiet(r#"<input type="hidden" name="t">"#));
    assert!(quiet(r#"<input type="submit">"#));
}

#[test]
fn r03_html_lang() {
    assert_eq!(rules("<html>"), ["SK066-R03"]);
    assert_eq!(rules(r#"<html lang="">"#), ["SK066-R03"]);
    assert!(quiet(r#"<html lang="en">"#));
    assert!(quiet("<p>fragment</p>"));
}

#[test]
fn r04_heading_levels() {
    assert_eq!(rules("<h1>A</h1><h4>B</h4>"), ["SK066-R04"]);
    assert!(quiet("<h1>A</h1><h2>B</h2><h3>C</h3><h2>D</h2>"));
    assert!(quiet("<h3>A</h3>"));
    assert!(quiet("<h4>A</h4><h1>B</h1>"));
}

#[test]
fn r05_link_and_button_names() {
    let bad = [
        r#"<a href="/x"></a>"#,
        r#"<a href="/x">click here</a>"#,
        r#"<a href="/x">Read more.</a>"#,
        "<button> </button>",
    ];
    for src in bad {
        assert_eq!(rules(src), ["SK066-R05"], "{src}");
    }
    assert!(quiet(r#"<a href="/x">Pricing</a>"#));
    assert!(quiet(r#"<button aria-label="Close"></button>"#));
    assert!(quiet(r#"<a href="/x"><img src="a" alt="Home"></a>"#));
    assert!(quiet(r#"<a name="top"></a>"#));
}

#[test]
fn r06_viewport_zoom() {
    let bad = [
        r#"<meta name="viewport" content="user-scalable=no">"#,
        r#"<meta name="viewport" content="width=device-width, maximum-scale=1">"#,
    ];
    for src in bad {
        assert_eq!(rules(src), ["SK066-R06"], "{src}");
    }
    let good = r#"<meta name="viewport" content="user-scalable=yes, maximum-scale=5">"#;
    assert!(quiet(good));
    assert!(quiet(
        r#"<meta name="description" content="user-scalable=no">"#
    ));
}

#[test]
fn r07_positive_tabindex() {
    assert_eq!(rules(r#"<div tabindex="1">x</div>"#), ["SK066-R07"]);
    assert!(quiet(r#"<div tabindex="0">x</div>"#));
    assert!(quiet(r#"<div tabindex="-1">x</div>"#));
}

#[test]
fn r08_aria_hidden_focusable() {
    assert_eq!(
        rules(r#"<button aria-hidden="true">x</button>"#),
        ["SK066-R08"]
    );
    assert_eq!(
        rules(r#"<a href="/x" aria-hidden="true">Home</a>"#),
        ["SK066-R08"]
    );
    assert_eq!(
        rules(r#"<div aria-hidden="true" tabindex="0">x</div>"#),
        ["SK066-R08"]
    );
    assert!(quiet(r#"<div aria-hidden="true">x</div>"#));
    assert!(quiet(r#"<button aria-hidden="true" disabled>x</button>"#));
    assert!(quiet(r#"<button aria-hidden="false">x</button>"#));
    assert!(quiet(r#"<input type="hidden" aria-hidden="true">"#));
}

#[test]
fn scanner_adversarial_inputs() {
    assert!(quiet("<imgx>"));
    assert!(quiet("<!-- <img> -->"));
    assert!(quiet(r#"<img alt="a>b">"#));
    assert!(quiet("<img src=\"a"));
    assert!(quiet("<<<<"));
    assert_eq!(rules("<p>\u{e9}</p><img>"), ["SK066-R01"]);
    assert_eq!(rules("<IMG SRC=a.png>"), ["SK066-R01"]);
    assert_eq!(rules("<img src=a.png alt=x>").len(), 0);
}

#[test]
fn lines_are_one_based_and_count_multiline_tags() {
    let found = scan_source("t.html", "<p>\n<img\n src=\"a\">\n<img>");
    let lines: Vec<usize> = found.iter().map(|f| f.line).collect();
    assert_eq!(lines, [2, 4]);
    let after_comment = scan_source("t.html", "<!-- a\nb -->\n<img>");
    assert_eq!(after_comment[0].line, 3);
}

#[test]
fn bad_fixture_yields_every_rule_once() {
    let found = scan_path(&PathBuf::from(fixture("bad"))).expect("scan");
    let got: Vec<(&str, usize)> = found.iter().map(|f| (f.rule, f.line)).collect();
    let want = [
        ("SK066-R03", 2),
        ("SK066-R06", 3),
        ("SK066-R04", 6),
        ("SK066-R01", 7),
        ("SK066-R02", 8),
        ("SK066-R05", 9),
        ("SK066-R08", 10),
        ("SK066-R07", 11),
    ];
    assert_eq!(got, want);
    assert_eq!(found[0].file, "index.html");
    assert_eq!(found[0].severity, "error");
}

#[test]
fn good_fixture_has_no_findings() {
    let found = scan_path(&PathBuf::from(fixture("good"))).expect("scan");
    assert_eq!(found.len(), 0);
}

#[test]
fn status_matrix() {
    assert_eq!(CRITERIA.len(), 55);
    assert_eq!(status_for("1.1.1", &[]), Status::PassAutomated);
    assert_eq!(status_for("2.1.1", &[]), Status::ManualReview);
    assert_eq!(status_for("1.2.1", &[]), Status::NotTested);
    let found = scan_source("t.html", "<img>");
    assert_eq!(status_for("1.1.1", &found), Status::Fail);
    assert_eq!(
        status_for("1.1.1", &[]).label(),
        "pass (automated checks only)"
    );
    assert_eq!(Status::Fail.label(), "fail");
    assert_eq!(Status::NotTested.label(), "not tested");
    assert!(Status::Fail.note().contains("findings"));
    assert!(Status::NotTested.note().contains("not covered"));
}

#[test]
fn renders_findings() {
    let json = render_findings(&[], Format::Json);
    assert!(json.starts_with(r#"{"notice":"Not legal advice.""#));
    assert!(json.ends_with('\n'));
    assert!(json.contains(r#""count":0,"findings":[]}"#));
    let md = render_findings(&[], Format::Md);
    assert!(md.contains("No findings from the automated rules."));
    let found = scan_source("a\"b.html", "<img>");
    let json = render_findings(&found, Format::Json);
    assert!(json.contains(r#""rule":"SK066-R01","criteria":["1.1.1"]"#));
    assert!(json.contains(r#""file":"a\"b.html""#));
    let md = render_findings(&found, Format::Md);
    assert!(md.contains("- a\"b.html:1: SK066-R01 (1.1.1) [error] image has no alt attribute"));
}

#[test]
fn renders_report_matrix() {
    let md = render_report(&[], Format::Md);
    assert!(md.contains("manual review required"));
    assert!(md.contains("pass (automated checks only)"));
    assert!(md.contains("Not legal advice."));
    assert!(md.contains("2026-12-03"));
    assert!(md.contains("| 4.1.3 | Status Messages | not tested |"));
    let json = render_report(&scan_source("t.html", "<img>"), Format::Json);
    assert!(json.contains(r#"{"id":"1.1.1","name":"Non-text Content","status":"fail""#));
    for (id, _) in CRITERIA {
        assert!(json.contains(&format!(r#""id":"{id}""#)), "{id}");
    }
}

#[test]
fn parses_scope() {
    let scope = parse_scope(r#"{"product": "A \"B\" \\ \/ \n \t", "date":"2026-12-10"}"#);
    let scope = scope.expect("valid scope");
    assert_eq!(scope.value("date"), "2026-12-10");
    assert_eq!(scope.value("product"), "A \"B\" \\ / \u{20} \u{20}");
    assert_eq!(scope.value("contact"), "[contact to complete]");
    assert!(parse_scope("{}").is_ok());
    assert!(parse_scope(" { } ").is_ok());
}

#[test]
fn rejects_bad_scope() {
    let cases = [
        "[]",
        "",
        r#"{"a":1}"#,
        r#"{"a":"b""#,
        r#"{"a" "b"}"#,
        r#"{"a":"b"} x"#,
        r#"{"a":"\u0041"}"#,
        r#"{"a":"b" "c":"d"}"#,
        "{\"a\":\"b\nc\"}",
        r#"{"a":"unterminated"#,
    ];
    for text in cases {
        let err = parse_scope(text).expect_err(text);
        assert_eq!(err.code(), "scope", "{text}");
    }
}

#[test]
fn scope_limits() {
    let long = format!(r#"{{"a":"{}"}}"#, "x".repeat(1001));
    assert_eq!(parse_scope(&long).expect_err("long").code(), "limit");
    let big = " ".repeat(65537);
    assert_eq!(parse_scope(&big).expect_err("big").code(), "limit");
    let mut many = String::from("{");
    for n in 0..33 {
        std::fmt::Write::write_fmt(&mut many, format_args!(r#""k{n}":"v","#)).expect("write");
    }
    many.push_str(r#""z":"v"}"#);
    assert_eq!(parse_scope(&many).expect_err("many").code(), "limit");
}

#[test]
fn renders_statement() {
    let scope = parse_scope(r#"{"product":"Example Shop","date":"2026-12-10"}"#).expect("scope");
    let md = render_statement(&[], &scope, Format::Md);
    assert!(md.contains("- product: Example Shop"));
    assert!(md.contains("- date: 2026-12-10"));
    assert!(md.contains("- contact: [contact to complete]"));
    assert!(md.contains("Not legal advice."));
    assert!(md.contains("2026-12-03"));
    assert!(md.contains("No automated findings; manual review is still required."));
    assert!(md.contains("## Limitations"));
    let found = scan_source("t.html", "<img>");
    let json = render_statement(&found, &scope, Format::Json);
    assert!(json.contains(r#""product":"Example Shop""#));
    assert!(json.contains(r#""known_issues":["t.html:1: SK066-R01 image has no alt attribute"]"#));
    assert!(json.contains("1 automated finding(s); not conformant until fixed."));
    assert!(json.ends_with("}\n"));
}

#[test]
fn run_check_exit_codes() {
    let bad = run(&args(&["check", &fixture("bad")]));
    assert_eq!(bad.code, 1);
    assert!(bad.stdout.contains(r#""count":8"#));
    let good = run(&args(&["check", &fixture("good"), "--format", "md"]));
    assert_eq!(good.code, 0);
    assert!(good.stdout.contains("No findings"));
    let file = format!("{}/index.html", fixture("bad"));
    assert_eq!(run(&args(&["check", &file])).code, 1);
}

#[test]
fn run_output_is_identical_across_runs() {
    let a = run(&args(&["report", &fixture("bad"), "--format", "md"]));
    let b = run(&args(&["report", &fixture("bad"), "--format", "md"]));
    assert_eq!(a, b);
    let c = run(&args(&["check", &fixture("bad")]));
    let d = run(&args(&["check", &fixture("bad")]));
    assert_eq!(c, d);
}

#[test]
fn run_report_and_statement() {
    let report = run(&args(&["report", &fixture("good"), "--format", "md"]));
    assert_eq!(report.code, 0);
    assert!(report.stdout.contains("manual review required"));
    let scope = fixture("scope.json");
    let list = [
        "statement",
        &fixture("good"),
        "--scope",
        &scope,
        "--format",
        "md",
    ];
    let statement = run(&args(&list));
    assert_eq!(statement.code, 0);
    assert!(statement.stdout.contains("2026-12-10"));
    assert!(statement.stdout.contains("Not legal advice."));
    assert!(statement.stdout.contains("2026-12-03"));
    let bare = run(&args(&["statement", &fixture("bad")]));
    assert_eq!(bare.code, 1);
    assert!(bare.stdout.contains("[organisation to complete]"));
}

#[test]
fn run_usage_errors() {
    let cases: [&[&str]; 9] = [
        &[],
        &["nope", "x"],
        &["check"],
        &["check", "a", "b"],
        &["check", "a", "--format"],
        &["check", "a", "--format", "xml"],
        &["check", "a", "--scope", "s.json"],
        &["statement", "a", "--scope"],
        &["check", "a", "--wat"],
    ];
    for case in cases {
        let out = run(&args(case));
        assert_eq!(out.code, 2, "{case:?}");
        assert!(out.stderr.contains("error[usage]"), "{case:?}");
        assert_eq!(out.stdout, "");
    }
    let help = run(&args(&["--help"]));
    assert_eq!(help.code, 0);
    assert!(help.stdout.contains("usage:"));
}

#[test]
fn run_input_errors() {
    let missing = run(&args(&["check", "tests/fixtures/does-not-exist"]));
    assert_eq!(missing.code, 2);
    assert!(missing.stderr.contains("error[not_found]"));
    let good = fixture("good");
    let no_scope = run(&args(&[
        "statement",
        &good,
        "--scope",
        "missing-scope.json",
    ]));
    assert_eq!(no_scope.code, 2);
    assert!(no_scope.stderr.contains("error[io]"));
    let dir = temp("scope");
    let path = dir.join("scope.json");
    fs::write(&path, r#"{"a":1}"#).expect("write");
    let shown = path.to_string_lossy().into_owned();
    let bad_scope = run(&args(&["statement", &good, "--scope", &shown]));
    assert_eq!(bad_scope.code, 2);
    assert!(bad_scope.stderr.contains("error[scope]"));
    fs::write(&path, " ".repeat(65537)).expect("write");
    let big_scope = run(&args(&["statement", &good, "--scope", &shown]));
    assert!(big_scope.stderr.contains("error[limit]"));
}

#[test]
fn walks_directories_in_sorted_order() {
    let dir = temp("walk");
    fs::create_dir_all(dir.join("b")).expect("mkdir");
    fs::create_dir_all(dir.join(".hidden")).expect("mkdir");
    fs::create_dir_all(dir.join("node_modules")).expect("mkdir");
    put(&dir, "z.html");
    put(&dir, "a.vue");
    put(&dir, "b/c.j2");
    put(&dir, "notes.txt");
    put(&dir, ".hidden/x.html");
    put(&dir, "node_modules/y.html");
    let files = collect_files(&dir).expect("collect");
    let names: Vec<&str> = files.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["a.vue", "b/c.j2", "z.html"]);
    let single = collect_files(&dir.join("z.html")).expect("single");
    assert_eq!(single.len(), 1);
}

#[test]
fn directory_errors_and_limits() {
    let dir = temp("limits");
    assert_eq!(scan_path(&dir).expect("empty dir").len(), 0);
    assert_eq!(collect_files(&dir.join("nope")), Err(Error::NotFound));
    fs::write(dir.join("big.html"), vec![b'a'; 2 * 1024 * 1024 + 1]).expect("write");
    assert_eq!(scan_path(&dir).expect_err("big").code(), "limit");
    let other = temp("binary");
    fs::write(other.join("x.html"), [0xff, 0xfe]).expect("write");
    assert_eq!(scan_path(&other).expect_err("utf8").code(), "io");
    let mut deep = temp("deep");
    let root = deep.clone();
    for _ in 0..35 {
        deep = deep.join("d");
    }
    fs::create_dir_all(&deep).expect("mkdir");
    assert_eq!(collect_files(&root).expect_err("deep").code(), "limit");
}

#[test]
fn error_display_and_codes() {
    assert_eq!(Error::NotFound.to_string(), "path does not exist");
    assert_eq!(Error::NotFound.code(), "not_found");
    assert_eq!(Error::Io("x").to_string(), "x");
    assert_eq!(Error::Limit("y").code(), "limit");
    assert_eq!(Error::Scope("z").code(), "scope");
    assert_eq!(Error::Usage("u".to_string()).to_string(), "u");
}

#[test]
fn lite_skill_and_readme_carry_the_notice() {
    let root = env!("CARGO_MANIFEST_DIR");
    let skill = fs::read_to_string(format!("{root}/skill/eaa-wcag-conformance-report/SKILL.md"));
    let skill = skill.expect("lite skill");
    let want = format!("{DESC_A}{DESC_B}{DESC_C}{DESC_D}{DESC_E}");
    assert!(skill.contains(&want));
    assert!(skill.contains("name: eaa-wcag-conformance-report"));
    assert!(skill.contains("Not legal advice."));
    assert!(skill.contains("2026-12-03"));
    let readme = fs::read_to_string(format!("{root}/README.md")).expect("readme");
    assert!(readme.lines().count() <= 70);
    for heading in ["## Install", "## Usage", "## Exit codes"] {
        assert!(readme.contains(heading), "{heading}");
    }
    assert!(readme.contains("Not legal advice."));
    assert!(readme.contains("2026-12-03"));
}

proptest! {
    #[test]
    fn scanning_never_panics_and_is_sorted(src in "\\PC*") {
        let found = scan_source("p.html", &src);
        let lines: Vec<usize> = found.iter().map(|f| f.line).collect();
        let mut sorted = lines.clone();
        sorted.sort_unstable();
        prop_assert_eq!(lines, sorted);
    }

    #[test]
    fn scanning_is_deterministic(src in "[<>a-z=/ 0-9\"-]{0,200}") {
        prop_assert_eq!(scan_source("p.html", &src), scan_source("p.html", &src));
    }
}
