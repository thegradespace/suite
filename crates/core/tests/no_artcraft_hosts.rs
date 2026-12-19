//! Gradespace Suite must not reach ArtCraft's servers or point people at ArtCraft's GitHub
//! organisation. This test reads every non-test Rust source file under `crates/` and `apps/`
//! and fails if any of the hosts below appear outside comments and test code.
//!
//! An exception needs a reason, written as a `// gs-allow: <why>` comment on the same line or the
//! line above, or as `// gs-allow-file: <why>` near the top of a file that a Gradespace switch
//! keeps out of reach as a whole.

use std::fs;
use std::path::{Path, PathBuf};

const BANNED: [&str; 4] = ["getartcraft.com", "craft.ing", "artcraft.build", "storytold/"];

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

fn is_test_file(path: &Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    name == "tests.rs" || name.ends_with("_tests.rs") || name.ends_with("_test.rs")
}

fn rust_sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() {
            if !matches!(name.as_ref(), "tests" | "fixtures" | "target" | "benches") {
                rust_sources(&path, out);
            }
        } else if name.ends_with(".rs") && !is_test_file(&path) {
            out.push(path);
        }
    }
}

/// Lines of `source` that are neither comments nor inside a `#[cfg(test)]` item, with their
/// 1-based line numbers.
fn live_lines(source: &str) -> Vec<(usize, &str)> {
    let lines: Vec<&str> = source.lines().collect();
    let mut live = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let trimmed = lines[i].trim_start();
        if trimmed.starts_with("#[cfg(test)]") || trimmed.starts_with("#[cfg(all(test") {
            // Skip the attribute and the item it guards: up to a `;` before any `{`, or to the
            // brace that closes the item.
            let mut depth = 0i32;
            let mut opened = false;
            let rest_of_attr = trimmed.split_once(']').map_or("", |(_, rest)| rest);
            let mut text = rest_of_attr.to_owned();
            loop {
                for ch in text.chars() {
                    match ch {
                        '{' => {
                            depth += 1;
                            opened = true;
                        }
                        '}' => depth -= 1,
                        ';' if !opened => depth = -1,
                        _ => {}
                    }
                    if depth < 0 || (opened && depth == 0) {
                        break;
                    }
                }
                if depth < 0 || (opened && depth == 0) || i + 1 >= lines.len() {
                    break;
                }
                i += 1;
                text = lines[i].to_owned();
            }
            i += 1;
            continue;
        }
        let is_comment = trimmed.starts_with("//") || trimmed.starts_with("/*") || trimmed.starts_with('*');
        if !is_comment {
            live.push((i + 1, lines[i]));
        }
        i += 1;
    }
    live
}

fn allowed(lines: &[&str], index: usize) -> bool {
    lines[index].contains("gs-allow:") || (index > 0 && lines[index - 1].trim_start().starts_with("// gs-allow:"))
}

#[test]
fn no_artcraft_host_is_reachable_from_shipped_code() {
    let root = workspace_root();
    let mut files = Vec::new();
    rust_sources(&root.join("crates"), &mut files);
    rust_sources(&root.join("apps"), &mut files);
    files.sort();
    assert!(files.len() > 50, "found only {} source files under {}", files.len(), root.display());

    let mut found = Vec::new();
    for file in &files {
        let source = fs::read_to_string(file).unwrap();
        let all: Vec<&str> = source.lines().collect();
        if all.iter().take(40).any(|l| l.trim_start().starts_with("// gs-allow-file:")) {
            continue;
        }
        for (number, line) in live_lines(&source) {
            if BANNED.iter().any(|host| line.contains(host)) && !allowed(&all, number - 1) {
                let shown = file.strip_prefix(&root).unwrap_or(file).display();
                found.push(format!("{shown}:{number}: {}", line.trim()));
            }
        }
    }
    assert!(found.is_empty(), "ArtCraft hosts are still reachable:\n{}", found.join("\n"));
}

#[test]
fn the_scanner_skips_comments_and_test_items_only() {
    let source = "\
const A: &str = \"https://getartcraft.com\";
// https://getartcraft.com in a comment
#[cfg(test)]
mod tests {
    fn f() { let _ = \"craft.ing\"; }
}
#[cfg(test)]
use x::storytold_y;
const B: &str = \"storytold/after\";
";
    let live: Vec<usize> = live_lines(source).into_iter().map(|(n, _)| n).collect();
    assert_eq!(live, vec![1, 9]);
}
