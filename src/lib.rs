#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

mod report;
mod scan;

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

pub use report::{
    CRITERIA, Format, MAX_SCOPE_BYTES, NOTICE, Scope, Status, VERIFIED, parse_scope,
    render_findings, render_report, render_statement, status_for,
};
pub use scan::{Finding, scan_source};

/// Largest file the scanner reads, in bytes.
pub const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;
/// Largest number of files scanned in one run.
pub const MAX_FILES: usize = 5000;
/// Deepest directory nesting the walker follows.
pub const MAX_DEPTH: usize = 32;

const EXTENSIONS: [&str; 7] = ["html", "htm", "vue", "svelte", "cshtml", "j2", "erb"];

const USAGE: &str = "usage:
  eaa-report check <path> [--format json|md]
  eaa-report report <path> [--format json|md]
  eaa-report statement <path> [--scope scope.json] [--format json|md]
";

/// Errors returned by the library; each has a stable machine-readable code.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The path does not exist.
    NotFound,
    /// A file or directory could not be read.
    Io(&'static str),
    /// A size, count or depth limit was exceeded.
    Limit(&'static str),
    /// The scope file is not valid.
    Scope(&'static str),
    /// The command line is invalid.
    Usage(String),
}

impl Error {
    /// Stable machine-readable code: `not_found`, `io`, `limit`, `scope` or `usage`.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotFound => "not_found",
            Self::Io(_) => "io",
            Self::Limit(_) => "limit",
            Self::Scope(_) => "scope",
            Self::Usage(_) => "usage",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("path does not exist"),
            Self::Io(m) | Self::Limit(m) | Self::Scope(m) => f.write_str(m),
            Self::Usage(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for Error {}

fn usage(msg: &str) -> Error {
    Error::Usage(msg.chars().take(120).collect())
}

fn io_err(_: std::io::Error) -> Error {
    Error::Io("cannot read path")
}

/// Lists the files to scan below `root` as (display name, path) pairs, sorted.
///
/// A file path is returned as is; a directory is walked recursively, skipping
/// hidden entries, `node_modules` and symbolic links.
///
/// # Errors
///
/// Returns [`Error::NotFound`] for a missing path, [`Error::Io`] when a directory
/// cannot be read and [`Error::Limit`] past the depth or file-count limit.
pub fn collect_files(root: &Path) -> Result<Vec<(String, PathBuf)>, Error> {
    let meta = fs::metadata(root).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            Error::NotFound
        } else {
            io_err(e)
        }
    })?;
    let mut out = Vec::new();
    if meta.is_file() {
        let shown = root.to_string_lossy().replace('\\', "/");
        out.push((shown, root.to_path_buf()));
        return Ok(out);
    }
    walk(root, "", 0, &mut out)?;
    Ok(out)
}

fn has_extension(path: &Path) -> bool {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    EXTENSIONS.iter().any(|x| x.eq_ignore_ascii_case(ext))
}

fn walk(
    dir: &Path,
    rel: &str,
    depth: usize,
    out: &mut Vec<(String, PathBuf)>,
) -> Result<(), Error> {
    if depth > MAX_DEPTH {
        return Err(Error::Limit("directory nesting too deep"));
    }
    let reader = fs::read_dir(dir).map_err(io_err)?;
    let mut entries = reader.collect::<Result<Vec<_>, _>>().map_err(io_err)?;
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "node_modules" {
            continue;
        }
        let kind = entry.file_type().map_err(io_err)?;
        let shown = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        if kind.is_dir() {
            walk(&entry.path(), &shown, depth + 1, out)?;
        } else if kind.is_file() && has_extension(&entry.path()) {
            if out.len() >= MAX_FILES {
                return Err(Error::Limit("too many files"));
            }
            out.push((shown, entry.path()));
        }
    }
    Ok(())
}

/// Scans every supported file below `root` and returns the findings in a stable order.
///
/// # Errors
///
/// Propagates the errors of [`collect_files`], plus [`Error::Limit`] for a file over
/// [`MAX_FILE_BYTES`] and [`Error::Io`] for a file that is not valid UTF-8.
pub fn scan_path(root: &Path) -> Result<Vec<Finding>, Error> {
    let mut all = Vec::new();
    for (shown, path) in collect_files(root)? {
        let meta = fs::metadata(&path).map_err(io_err)?;
        if meta.len() > MAX_FILE_BYTES {
            return Err(Error::Limit("file exceeds 2 MiB"));
        }
        let text = fs::read_to_string(&path).map_err(io_err)?;
        all.extend(scan_source(&shown, &text));
    }
    Ok(all)
}

/// Result of one command line run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// Process exit code: 0 no findings, 1 findings, 2 usage or input error.
    pub code: i32,
    /// Text for standard output.
    pub stdout: String,
    /// Text for standard error.
    pub stderr: String,
}

struct Opts<'a> {
    command: &'a str,
    path: &'a str,
    format: Format,
    scope: Option<&'a str>,
}

fn value_of<'a>(value: Option<&'a String>, flag: &str) -> Result<&'a str, Error> {
    match value {
        Some(v) => Ok(v.as_str()),
        None => Err(usage(&format!("{flag} needs a value"))),
    }
}

fn parse_format(value: &str) -> Result<Format, Error> {
    match value {
        "json" => Ok(Format::Json),
        "md" => Ok(Format::Md),
        _ => Err(usage("--format must be json or md")),
    }
}

fn parse_args(args: &[String]) -> Result<Opts<'_>, Error> {
    let command = args.first().ok_or_else(|| usage("missing command"))?;
    if !["check", "report", "statement"].contains(&command.as_str()) {
        return Err(usage(&format!("unknown command: {command}")));
    }
    let mut path = None;
    let mut scope = None;
    let mut format = Format::Json;
    let mut rest = args[1..].iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--format" => {
                let value = value_of(rest.next(), "--format")?;
                format = parse_format(value)?;
            }
            "--scope" if command == "statement" => {
                scope = Some(value_of(rest.next(), "--scope")?);
            }
            flag if flag.starts_with("--") => {
                return Err(usage(&format!("unknown or misplaced flag: {flag}")));
            }
            _ => {
                if path.is_some() {
                    return Err(usage("only one path is accepted"));
                }
                path = Some(arg.as_str());
            }
        }
    }
    let path = path.ok_or_else(|| usage("missing path"))?;
    Ok(Opts {
        command: command.as_str(),
        path,
        format,
        scope,
    })
}

fn read_scope(path: &str) -> Result<Scope, Error> {
    let meta = fs::metadata(path).map_err(io_err)?;
    let size = usize::try_from(meta.len()).unwrap_or(usize::MAX);
    if size > MAX_SCOPE_BYTES {
        return Err(Error::Limit("scope file exceeds 64 KiB"));
    }
    let text = fs::read_to_string(path).map_err(io_err)?;
    parse_scope(&text)
}

fn execute(args: &[String]) -> Result<Outcome, Error> {
    if args.first().is_some_and(|a| a == "-h" || a == "--help") {
        return Ok(Outcome {
            code: 0,
            stdout: USAGE.to_string(),
            stderr: String::new(),
        });
    }
    let opts = parse_args(args)?;
    let findings = scan_path(Path::new(opts.path))?;
    let body = match opts.command {
        "check" => render_findings(&findings, opts.format),
        "report" => render_report(&findings, opts.format),
        _ => {
            let scope = match opts.scope {
                Some(p) => read_scope(p)?,
                None => Scope::default(),
            };
            render_statement(&findings, &scope, opts.format)
        }
    };
    Ok(Outcome {
        code: i32::from(!findings.is_empty()),
        stdout: body,
        stderr: String::new(),
    })
}

/// Runs the command line (arguments without the program name) and returns the outcome.
///
/// Exit code 0 means no findings, 1 findings, 2 a usage or input error. The result
/// depends only on the arguments and the files they name.
#[must_use]
pub fn run(args: &[String]) -> Outcome {
    match execute(args) {
        Ok(outcome) => outcome,
        Err(err) => Outcome {
            code: 2,
            stdout: String::new(),
            stderr: format!("error[{}]: {err}\n{USAGE}", err.code()),
        },
    }
}
