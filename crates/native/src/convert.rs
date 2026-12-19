//! Runs a conversion with an installed app's command-line tool ([`artcraft_launcher_core::convert`]
//! decides which tool and what command line). It runs on a worker thread and can be stopped.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use artcraft_launcher_core::convert::{self, Tool};
use artcraft_launcher_core::protocol::CANCELLED;

/// The folder an installed app keeps its command-line tools in: `Contents/MacOS` inside a Mac
/// bundle, otherwise the folder of the app's program.
pub fn tools_dir(location: &Path) -> PathBuf {
    if location.extension().is_some_and(|ext| ext == "app") {
        location.join("Contents").join("MacOS")
    } else if location.is_dir() {
        location.to_path_buf()
    } else {
        location.parent().map(Path::to_path_buf).unwrap_or_default()
    }
}

/// A file name for this run's PDF script that no other run uses.
fn script_path() -> PathBuf {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    std::env::temp_dir().join(format!("gradespace-suite-convert-{}-{stamp}.json", std::process::id()))
}

/// Turns `input` into type `to` with `tool`, found in `tools`, and returns the file it wrote,
/// beside `input` under a name nothing had ([`convert::output_path`]). `app_name` names the app in
/// messages. Setting `stop` kills the tool and removes what it had written; the run then ends with
/// [`CANCELLED`]. Every other failure is a sentence that can be shown as it is.
pub fn run(tool: Tool, app_name: &str, tools: &Path, input: &Path, to: &str, stop: &AtomicBool) -> Result<PathBuf, String> {
    let name = input.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if !input.is_file() {
        return Err(format!("{name} isn't there any more."));
    }
    if !tool.writes().contains(&to) || convert::file_type(input).and_then(|from| Tool::for_input(&from)) != Some(tool) {
        return Err(format!("{app_name} can't turn {name} into a .{to} file."));
    }
    let program = tools.join(tool.program());
    if !program.is_file() {
        return Err(format!("{app_name} isn't installed on this computer, or its converter is missing."));
    }
    let output = convert::output_path(input, to, |p| p.exists() || p.symlink_metadata().is_ok())
        .ok_or_else(|| format!("There's no free name for the .{to} file beside {name}."))?;
    let script = script_path();
    let call = convert::invocation(tool, tools, input, &output, &script);
    if let Some(steps) = &call.script {
        // A new file only: never write through a name something else put there.
        use std::io::Write as _;
        let mut file =
            std::fs::OpenOptions::new().write(true).create_new(true).open(&script).map_err(|e| format!("Couldn't prepare the conversion ({e})."))?;
        file.write_all(steps.as_bytes()).map_err(|e| format!("Couldn't prepare the conversion ({e})."))?;
    }
    let result = run_tool(&call, stop);
    if call.script.is_some() {
        let _ = std::fs::remove_file(&script);
    }
    let discard = || {
        let _ = std::fs::remove_file(&output);
    };
    match result {
        Err(error) => {
            discard();
            Err(if error == CANCELLED { error } else { format!("{app_name} couldn't convert {name}: {error}") })
        }
        Ok(()) => match std::fs::metadata(&output) {
            Ok(meta) if meta.is_file() && meta.len() > 0 => Ok(output),
            _ => {
                discard();
                Err(format!("{app_name} finished but wrote nothing."))
            }
        },
    }
}

/// Runs the command and waits for it, checking `stop` while it runs. `Err` holds the tool's last
/// line of output when it failed, or [`CANCELLED`].
fn run_tool(call: &convert::Invocation, stop: &AtomicBool) -> Result<(), String> {
    let mut child = crate::process::command(&call.program)
        .args(&call.args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("it didn't start ({e})"))?;
    // Read both pipes on their own threads, so a tool that writes a lot never waits on a full pipe.
    let drain = |pipe: Option<Box<dyn std::io::Read + Send>>| {
        std::thread::spawn(move || {
            let mut out = Vec::new();
            if let Some(mut pipe) = pipe {
                let _ = std::io::Read::read_to_end(&mut pipe, &mut out);
            }
            out
        })
    };
    let stdout = drain(child.stdout.take().map(|p| Box::new(p) as Box<dyn std::io::Read + Send>));
    let stderr = drain(child.stderr.take().map(|p| Box::new(p) as Box<dyn std::io::Read + Send>));
    let status = loop {
        if stop.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(CANCELLED.into());
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => std::thread::sleep(Duration::from_millis(40)),
            Err(e) => return Err(e.to_string()),
        }
    };
    let stdout = stdout.join().unwrap_or_default();
    let stderr = stderr.join().unwrap_or_default();
    if status.success() {
        return Ok(());
    }
    Err(convert::last_line(&stderr).or_else(|| convert::last_line(&stdout)).unwrap_or_else(|| format!("it stopped with {status}")))
}

#[cfg(all(test, unix))]
#[allow(clippy::unwrap_used)] // Fixture setup only; production policy is unchanged.
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// A fake tool: a shell script under the tool's name in `dir`.
    fn fake(dir: &Path, tool: Tool, body: &str) {
        let path = dir.join(tool.program());
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// The Write, Slides and Sheets tools: `convert IN OUT`. This one copies the input over.
    const COPY: &str = r#"[ "$1" = convert ] || exit 9; cp "$2" "$3""#;

    #[test]
    fn a_conversion_writes_beside_the_input_and_never_over_a_file() {
        let dir = tempfile::tempdir().unwrap();
        fake(dir.path(), Tool::Write, COPY);
        let input = dir.path().join("Trip letter.docx");
        std::fs::write(&input, b"letter").unwrap();
        let stop = AtomicBool::new(false);
        let first = run(Tool::Write, "Gradespace Write", dir.path(), &input, "pdf", &stop).unwrap();
        assert_eq!(first, dir.path().join("Trip letter.pdf"));
        std::fs::write(&first, b"kept").unwrap();
        let second = run(Tool::Write, "Gradespace Write", dir.path(), &input, "pdf", &stop).unwrap();
        assert_eq!(second, dir.path().join("Trip letter (2).pdf"));
        assert_eq!(std::fs::read(&first).unwrap(), b"kept", "the first result is left as it was");
        assert_eq!(std::fs::read(&second).unwrap(), b"letter");
    }

    #[test]
    fn the_pdf_tool_gets_its_steps_as_a_script() {
        let dir = tempfile::tempdir().unwrap();
        // Writes the script's text as the output, so the test can see what it was given.
        fake(
            dir.path(),
            Tool::Pdf,
            r#"[ "$1" = run ] && [ "$2" = --script ] || exit 9; out=$(grep -o '"path":"[^"]*"' "$3" | tail -1 | sed 's/^"path":"//; s/"$//'); cp "$3" "$out""#,
        );
        let input = dir.path().join("scan.pdf");
        std::fs::write(&input, b"%PDF").unwrap();
        let out = run(Tool::Pdf, "Gradespace PDF", dir.path(), &input, "docx", &AtomicBool::new(false)).unwrap();
        assert_eq!(out, dir.path().join("scan.docx"));
        let script = std::fs::read_to_string(&out).unwrap();
        assert!(script.contains("doc_open") && script.contains("doc_export_office"), "{script}");
    }

    #[test]
    fn a_failure_reports_the_tools_last_line_and_leaves_nothing() {
        let dir = tempfile::tempdir().unwrap();
        fake(
            dir.path(),
            Tool::Sheets,
            r#"echo "reading" ; echo "half" > "$3"; echo "warning: old format" >&2; echo "error: sheet 2 is damaged" >&2; exit 3"#,
        );
        let input = dir.path().join("budget.xlsx");
        std::fs::write(&input, b"x").unwrap();
        let error = run(Tool::Sheets, "Gradespace Sheets", dir.path(), &input, "pdf", &AtomicBool::new(false)).unwrap_err();
        assert!(error.contains("Gradespace Sheets") && error.ends_with("error: sheet 2 is damaged"), "{error}");
        assert!(!dir.path().join("budget.pdf").exists(), "a half-written result is removed");
    }

    #[test]
    fn a_tool_that_writes_nothing_is_not_a_success() {
        let dir = tempfile::tempdir().unwrap();
        fake(dir.path(), Tool::Slides, "exit 0");
        let input = dir.path().join("deck.pptx");
        std::fs::write(&input, b"x").unwrap();
        let error = run(Tool::Slides, "Gradespace Slides", dir.path(), &input, "pdf", &AtomicBool::new(false)).unwrap_err();
        assert!(error.contains("wrote nothing"), "{error}");
    }

    #[test]
    fn a_missing_app_or_input_or_impossible_type_is_said_plainly() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("letter.docx");
        std::fs::write(&input, b"x").unwrap();
        let stop = AtomicBool::new(false);
        let error = run(Tool::Write, "Gradespace Write", dir.path(), &input, "pdf", &stop).unwrap_err();
        assert!(error.contains("Gradespace Write isn't installed"), "{error}");
        fake(dir.path(), Tool::Write, COPY);
        let error = run(Tool::Write, "Gradespace Write", dir.path(), &dir.path().join("gone.docx"), "pdf", &stop).unwrap_err();
        assert!(error.contains("isn't there"), "{error}");
        let error = run(Tool::Write, "Gradespace Write", dir.path(), &input, "xlsx", &stop).unwrap_err();
        assert!(error.contains("can't turn"), "{error}");
        assert!(!dir.path().join("letter.xlsx").exists());
    }

    #[test]
    fn stopping_kills_the_tool_and_removes_its_output() {
        let dir = tempfile::tempdir().unwrap();
        fake(dir.path(), Tool::Write, r#"echo part > "$3"; sleep 30; cp "$2" "$3""#);
        let input = dir.path().join("long.docx");
        std::fs::write(&input, b"x").unwrap();
        let stop = std::sync::Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let started = std::time::Instant::now();
        let worker = {
            let (dir, input) = (dir.path().to_path_buf(), input.clone());
            std::thread::spawn(move || run(Tool::Write, "Gradespace Write", &dir, &input, "pdf", &flag))
        };
        std::thread::sleep(Duration::from_millis(300));
        stop.store(true, Ordering::Relaxed);
        assert_eq!(worker.join().unwrap().unwrap_err(), CANCELLED);
        assert!(started.elapsed() < Duration::from_secs(10), "the tool was not left to finish");
        assert!(!dir.path().join("long.pdf").exists());
    }

    #[test]
    fn a_mac_bundle_keeps_its_tools_in_contents_macos() {
        assert_eq!(tools_dir(Path::new("/Applications/Gradespace Write.app")), Path::new("/Applications/Gradespace Write.app/Contents/MacOS"));
        assert_eq!(tools_dir(Path::new("/opt/gradespace/write/write")), Path::new("/opt/gradespace/write"));
    }
}
