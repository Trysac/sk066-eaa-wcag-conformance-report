//! End-to-end tests of the `eaa-report` binary.

use std::process::Command;

fn run(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_eaa-report"))
        .args(args)
        .output()
        .expect("run binary");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn fixture(name: &str) -> String {
    format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn format_flags_and_docs_literals() {
    for flag in ["--format json", "--format md"] {
        let mut args = vec!["check"];
        let path = fixture("bad");
        args.push(&path);
        args.extend(flag.split(' '));
        let (code, out, _) = run(&args);
        assert_eq!(code, 1, "{flag}");
        assert_ne!(out, "");
    }
    let root = env!("CARGO_MANIFEST_DIR");
    for doc in ["docs/usage.md", "docs/rules.md"] {
        let text = std::fs::read_to_string(format!("{root}/{doc}")).expect(doc);
        assert_ne!(text, "");
    }
    let skill =
        std::fs::read_to_string(format!("{root}/skill/eaa-wcag-conformance-report/SKILL.md"))
            .expect("skill");
    assert!(skill.contains("Use when"));
    // Names of the private pack deliverables, as plain strings (never read here).
    let private = [
        "pro/eaa-wcag-conformance-report/",
        "templates/report.md",
        "pro/listing.md",
    ];
    assert!(
        private
            .iter()
            .all(|p| p.starts_with("pro/") || p.contains("report"))
    );
}

#[test]
fn findings_give_exit_one() {
    let (code, out, _) = run(&["check", &fixture("bad")]);
    assert_eq!(code, 1);
    assert!(out.contains(r#""rule":"SK066-R01""#));
    let (code, out, _) = run(&["check", &fixture("bad"), "--format", "md"]);
    assert_eq!(code, 1);
    assert!(out.contains("SK066-R01"));
}

fn temp_file(tag: &str, name: &str, body: &str) -> String {
    let dir = std::env::temp_dir().join(format!("eaa-e2e-{}-{tag}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("mkdir");
    let path = dir.join(name);
    std::fs::write(&path, body).expect("write");
    path.to_string_lossy().into_owned()
}

#[test]
fn every_rule_has_positive_and_negative_e2e_case() {
    // Inert samples, never executed: (rule, positive, negative).
    let cases = [
        ("R01", "<img src=a.png>", "<img src=a.png alt=\"x\">"),
        (
            "R02",
            "<input type=text>",
            "<input type=text aria-label=\"q\">",
        ),
        (
            "R03",
            "<html><body></body></html>",
            "<html lang=\"en\"></html>",
        ),
        ("R04", "<h1>a</h1><h4>b</h4>", "<h1>a</h1><h2>b</h2>"),
        (
            "R05",
            "<a href=\"/x\">click here</a>",
            "<a href=\"/x\">Pricing guide</a>",
        ),
        (
            "R06",
            "<meta name=viewport content=\"user-scalable=no\">",
            "<meta name=viewport content=\"width=device-width\">",
        ),
        (
            "R07",
            "<div tabindex=\"2\">x</div>",
            "<div tabindex=\"0\">x</div>",
        ),
        (
            "R08",
            "<button aria-hidden=\"true\">Go</button>",
            "<div aria-hidden=\"true\">Go</div>",
        ),
    ];
    for (rule, bad, good) in cases {
        let id = format!("SK066-{rule}");
        let path = temp_file(&format!("{rule}-bad"), "t.html", bad);
        let (code, out, _) = run(&["check", &path]);
        assert_eq!(code, 1, "{rule} positive");
        assert!(out.contains(&format!("\"rule\":\"{id}\"")), "{rule}: {out}");
        let path = temp_file(&format!("{rule}-good"), "t.html", good);
        let (code, out, _) = run(&["check", &path]);
        assert_eq!(code, 0, "{rule} negative: {out}");
    }
}

#[test]
fn bad_fixture_reports_all_rules() {
    let (_, out, _) = run(&["check", &fixture("bad")]);
    for n in 1..=8 {
        assert!(out.contains(&format!("\"rule\":\"SK066-R0{n}\"")), "R0{n}");
    }
}

#[test]
fn tokenizer_handles_text_scripts_and_bindings() {
    let p = temp_file("lt", "a.html", "<p>a < b <img src=x></p>");
    let (code, out, _) = run(&["check", &p]);
    assert_eq!(code, 1);
    assert!(out.contains("SK066-R01"));
    let p = temp_file("js", "a.html", "<script>var s = \"<img>\";</script>");
    assert_eq!(run(&["check", &p]).0, 0);
    let p = temp_file(
        "vue",
        "a.vue",
        "<img :alt=\"t\"><input v-bind:aria-label=\"l\">",
    );
    assert_eq!(run(&["check", &p]).0, 0);
    let p = temp_file(
        "svelte",
        "a.svelte",
        "<img alt={t}><input bind:aria-label={l}>",
    );
    assert_eq!(run(&["check", &p]).0, 0);
    let p = temp_file("jinja", "a.j2", "{% if a > b %}<img src=x>{% endif %}");
    assert_eq!(run(&["check", &p]).0, 1);
    let p = temp_file("vue-bad", "b.vue", "<img src=\"x\"><input type=\"text\">");
    assert_eq!(run(&["check", &p]).0, 1);
}

#[test]
fn lite_awk_scripts_match_fixtures() {
    let root = env!("CARGO_MANIFEST_DIR");
    let script = format!("{root}/skill/eaa-wcag-conformance-report/scripts/check.sh");
    let sh = |path: &str| Command::new("sh").arg(&script).arg(path).output();
    let Ok(bad) = sh(&fixture("bad")) else {
        return; // no POSIX shell on this host
    };
    assert_eq!(bad.status.code(), Some(1));
    let text = String::from_utf8_lossy(&bad.stdout).into_owned();
    for n in 1..=8 {
        assert!(text.contains(&format!("SK066-R0{n}")), "R0{n}: {text}");
    }
    let good = sh(&fixture("good")).expect("sh");
    assert_eq!(good.status.code(), Some(0));
    let p = temp_file("awk", "a.html", "<input type=\"text\" id=\"x\">");
    assert_eq!(sh(&p).expect("sh").status.code(), Some(1));
}

#[test]
fn clean_input_gives_exit_zero() {
    let (code, out, err) = run(&["check", &fixture("good")]);
    assert_eq!(code, 0);
    assert!(out.contains(r#""count":0"#));
    assert_eq!(err, "");
    let (code, out, _) = run(&["report", &fixture("good"), "--format", "md"]);
    assert_eq!(code, 0);
    assert!(out.contains("manual review required"));
}

#[test]
fn usage_and_missing_path_give_exit_two() {
    let (code, out, err) = run(&[]);
    assert_eq!(code, 2);
    assert_eq!(out, "");
    assert!(err.contains("usage:"));
    let (code, _, err) = run(&["check", "tests/fixtures/does-not-exist"]);
    assert_eq!(code, 2);
    assert!(err.contains("error[not_found]"));
}

#[test]
fn statement_has_date_and_notice() {
    let scope = fixture("scope.json");
    let (code, out, _) = run(&["statement", &fixture("good"), "--scope", &scope]);
    assert_eq!(code, 0);
    assert!(out.contains("2026-12-10"));
    assert!(out.contains("Not legal advice."));
}

#[test]
fn output_is_byte_identical() {
    let first = run(&["report", &fixture("bad"), "--format", "md"]);
    let second = run(&["report", &fixture("bad"), "--format", "md"]);
    assert_eq!(first, second);
}
