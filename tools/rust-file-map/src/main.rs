//! `rust-file-map` — build a navigable item map, statistics and refactoring hints for
//! one or more large Rust source files.
//!
//! The map is produced from the parsed syntax tree (`syn`), never from the text: every
//! line number comes from a token span, so nothing is missed by a regex that did not
//! anticipate a construct.

mod graph;
mod metrics;
mod model;
mod parse;
mod pretty;
mod render;
#[cfg(test)]
mod tests;

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "\
rust-file-map — build a navigable map of one or more large Rust source files.

USAGE:
    rust-file-map [OPTIONS] <FILE.rs> [<FILE.rs> ...]

OPTIONS:
    -o, --out <FILE>     Write the document to FILE instead of stdout
        --title <TEXT>   Document title (default: \"Rust file map\")
        --max-rows <N>   Row cap for the ranking/analysis tables; 0 = unlimited (default: 40)
        --docs           Append the full doc comments of every documented item
        --no-graph       Skip the call-graph and extraction-cluster sections
        --as <COMMAND>   Record COMMAND in the document's \"how to regenerate\" section
                         instead of this process's own argv
    -h, --help           Print this help
    -V, --version        Print the version

The structural tables (impls, free functions, types, modules, members, constants, the
line-range map and the index) are always complete; --max-rows only shortens the ranked
analysis tables.

The document is generated from the parsed syntax tree, so every item is found and every
line number is exact. Nothing is inferred about types or runtime behaviour: the call
graph is name-level, and says so where it is used.
";

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().collect();
    match run(&argv) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(argv: &[String]) -> Result<ExitCode, String> {
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut out: Option<PathBuf> = None;
    let mut title = "Rust file map".to_owned();
    let mut opts = render::Options::default();
    let mut recorded: Option<String> = None;

    let mut index = 1;
    while index < argv.len() {
        let arg = argv[index].as_str();
        match arg {
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(ExitCode::SUCCESS);
            }
            "-V" | "--version" => {
                println!("rust-file-map {}", env!("CARGO_PKG_VERSION"));
                return Ok(ExitCode::SUCCESS);
            }
            "-o" | "--out" => {
                index += 1;
                out = Some(PathBuf::from(
                    argv.get(index)
                        .ok_or_else(|| "--out needs a path".to_string())?,
                ));
            }
            "--title" => {
                index += 1;
                title = argv
                    .get(index)
                    .ok_or_else(|| "--title needs a value".to_string())?
                    .clone();
            }
            "--max-rows" => {
                index += 1;
                let value = argv
                    .get(index)
                    .ok_or_else(|| "--max-rows needs a number".to_string())?;
                opts.max_rows = value
                    .parse()
                    .map_err(|_| format!("--max-rows needs a number, got `{value}`"))?;
            }
            "--docs" => opts.docs = true,
            "--no-graph" => opts.graph = false,
            "--as" => {
                index += 1;
                recorded = Some(
                    argv.get(index)
                        .ok_or_else(|| "--as needs a command".to_string())?
                        .clone(),
                );
            }
            other if other.starts_with('-') && other != "-" => {
                return Err(format!("unknown option `{other}`\n\n{USAGE}"));
            }
            other => paths.push(PathBuf::from(other)),
        }
        index += 1;
    }

    if paths.is_empty() {
        return Err(format!("no input file given\n\n{USAGE}"));
    }

    let mut maps = Vec::new();
    let mut failures = Vec::new();
    for path in &paths {
        let source = match std::fs::read_to_string(path) {
            Ok(source) => source,
            Err(error) => {
                failures.push(format!("{}: {error}", path.display()));
                continue;
            }
        };
        match parse::build(&path.display().to_string(), &source) {
            Ok(mut map) => {
                let (commit, dirty) = git_stamp(path);
                map.commit = commit;
                map.dirty = dirty;
                maps.push(map);
            }
            Err(error) => failures.push(format!("{}: {error}", path.display())),
        }
    }

    if maps.is_empty() {
        for failure in &failures {
            eprintln!("error: {failure}");
        }
        return Ok(ExitCode::from(1));
    }

    let command = recorded.unwrap_or_else(|| shell_line(argv));
    let document = render::render(&maps, &opts, &command, &title);

    match &out {
        Some(path) => {
            std::fs::write(path, document.as_bytes())
                .map_err(|error| format!("{}: {error}", path.display()))?;
            eprintln!(
                "wrote {} — {} lines, {} bytes",
                path.display(),
                document.lines().count(),
                document.len()
            );
        }
        None => {
            print!("{document}");
            std::io::stdout().flush().ok();
        }
    }

    for failure in &failures {
        eprintln!("error: {failure}");
    }

    Ok(if failures.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

/// The command line, quoted well enough to paste back into a shell.
fn shell_line(argv: &[String]) -> String {
    argv.iter()
        .map(|arg| {
            if arg.is_empty() || arg.contains([' ', '\t', '\'', '"', '$']) {
                format!("'{}'", arg.replace('\'', "'\\''"))
            } else {
                arg.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The commit the file was parsed at, and whether the file differs from it.
fn git_stamp(path: &Path) -> (String, bool) {
    let dir = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let commit =
        run_git(dir, &["rev-parse", "--short", "HEAD"]).unwrap_or_else(|| "unknown".into());
    let dirty = match path.file_name() {
        Some(name) => {
            let name = name.to_string_lossy().to_string();
            run_git(dir, &["status", "--porcelain", "--", &name])
                .map(|status| !status.trim().is_empty())
                .unwrap_or(false)
        }
        None => false,
    };
    (commit, dirty)
}

fn run_git(dir: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}
