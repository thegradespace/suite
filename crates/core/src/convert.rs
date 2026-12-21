//! Which Gradespace app opens a file, and what that app can turn it into.
//!
//! Nothing is converted here. Each app (Write, PDF, Slides, Sheets) carries a command-line tool in
//! its bundle that reads and writes its own file types. This module decides which app owns a file
//! ([`Tool::for_input`]), which output types it can make ([`choices`]), where the result goes
//! ([`output_path`]), and the exact command line ([`invocation`]). It follows Write's
//! `gradespace-convert` (`write/crates/convert`), so both make the same calls. The desktop
//! backend runs the command.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The app whose command-line tool converts a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tool {
    Write,
    Sheets,
    Slides,
    Pdf,
}

impl Tool {
    /// In the order the Suite shows them. A type two apps open (`txt`, `html`) goes to the first
    /// that opens it, Write.
    pub const ALL: [Tool; 4] = [Tool::Write, Tool::Sheets, Tool::Slides, Tool::Pdf];

    /// The app's id in the Suite's catalog.
    pub fn app_id(self) -> &'static str {
        match self {
            Tool::Write => "write",
            Tool::Sheets => "sheets",
            Tool::Slides => "slides",
            Tool::Pdf => "pdf",
        }
    }

    /// The tool for the app with catalog id `id`.
    pub fn for_app(id: &str) -> Option<Tool> {
        Tool::ALL.into_iter().find(|tool| tool.app_id() == id)
    }

    /// The command-line tool's file name, inside the app's bundle (`Contents/MacOS`).
    pub fn program(self) -> &'static str {
        match self {
            Tool::Write => "wordcraft-cli",
            Tool::Pdf => "pdfcraft-cli",
            Tool::Slides => "deckcraft-cli",
            Tool::Sheets => "gridcraft-cli",
        }
    }

    /// The file types the app opens.
    pub fn reads(self) -> &'static [&'static str] {
        match self {
            Tool::Write => &["docx", "doc", "odt", "rtf", "html", "htm", "md", "txt", "tex"],
            Tool::Pdf => &["pdf"],
            Tool::Slides => &["pptx", "ppsx", "potx"],
            Tool::Sheets => &["xlsx", "xlsm", "xls", "xlsb", "ods", "csv", "tsv"],
        }
    }

    /// The file types the app writes.
    pub fn writes(self) -> &'static [&'static str] {
        match self {
            Tool::Write => &["pdf", "docx", "odt", "rtf", "html", "md", "txt", "tex", "png"],
            Tool::Pdf => &["docx", "pptx", "html", "rtf", "md", "txt"],
            Tool::Slides => &["pdf", "pptx", "png", "jpg", "gif", "txt", "md", "rtf"],
            Tool::Sheets => &["pdf", "xlsx", "csv", "tsv", "html"],
        }
    }

    /// The app that opens files of type `ext` (lower case, no dot).
    pub fn for_input(ext: &str) -> Option<Tool> {
        Tool::ALL.into_iter().find(|tool| tool.reads().contains(&ext))
    }
}

/// A file's type: its ending, in lower case, without the dot. `None` when the name has none.
pub fn file_type(path: &Path) -> Option<String> {
    path.extension().and_then(|e| e.to_str()).filter(|e| !e.is_empty()).map(str::to_ascii_lowercase)
}

/// Conversions another app makes from a file its owner opens: (from, to, app). Markdown is
/// Write's, but Slides reads it as a presentation (each `#` heading a slide, its bullets the text).
/// A web page is Write's too, but Sheets reads its tables as a workbook, one sheet for each.
const ALSO: &[(&str, &str, Tool)] = &[("md", "pptx", Tool::Slides), ("html", "xlsx", Tool::Sheets), ("htm", "xlsx", Tool::Sheets)];

/// The app that opens `input`, and the types it can turn it into, in the app's own order, then any
/// another app makes from it ([`tool_for`] says which). The input's own type is left out:
/// "converting" a .docx to .docx would only copy it.
pub fn choices(input: &Path) -> Option<(Tool, Vec<&'static str>)> {
    let from = file_type(input)?;
    let tool = Tool::for_input(&from)?;
    let mut out: Vec<&'static str> = tool.writes().iter().copied().filter(|to| *to != from).collect();
    for (f, to, _) in ALSO {
        if *f == from && !out.contains(to) {
            out.push(to);
        }
    }
    Some((tool, out))
}

/// The app that turns a file of type `from` into type `to`: the owner, unless another app makes
/// that type from it (Markdown to PowerPoint is Slides). `None` when no app does.
pub fn tool_for(from: &str, to: &str) -> Option<Tool> {
    if let Some((_, _, tool)) = ALSO.iter().find(|(f, t, _)| *f == from && *t == to) {
        return Some(*tool);
    }
    Tool::for_input(from).filter(|tool| tool.writes().contains(&to))
}

/// The most "(n)" copies tried before giving up on a free name.
const MAX_COPIES: u32 = 999;

/// Where the result of turning `input` into type `ext` goes: beside it, as `<name>.<ext>`, or
/// `<name> (2).<ext>`, `<name> (3).<ext>` and so on when that name is `taken`. Never a name that
/// is taken, so nothing is written over. `None` when `input` has no folder or name, or every name
/// up to `(999)` is taken.
pub fn output_path(input: &Path, ext: &str, taken: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    let stem = input.file_stem()?.to_string_lossy().into_owned();
    let folder = input.parent()?;
    (1..=MAX_COPIES)
        .map(|n| if n == 1 { folder.join(format!("{stem}.{ext}")) } else { folder.join(format!("{stem} ({n}).{ext}")) })
        .find(|candidate| candidate != input && !taken(candidate))
}

/// A command line, ready to run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invocation {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    /// The PDF tool takes its steps as a script file: when this is `Some`, write it to the script
    /// path given to [`invocation`] before running the command, and remove it afterwards.
    pub script: Option<String>,
}

/// The command that has `tool`, found in the folder `tools`, turn `input` into `output`. The
/// same command lines as Write's `gradespace-convert`. `script` is where the PDF tool's steps go.
pub fn invocation(tool: Tool, tools: &Path, input: &Path, output: &Path, script: &Path) -> Invocation {
    let program = tools.join(tool.program());
    match tool {
        Tool::Write | Tool::Slides | Tool::Sheets => {
            Invocation { program, args: vec!["convert".into(), input.as_os_str().to_owned(), output.as_os_str().to_owned()], script: None }
        }
        Tool::Pdf => {
            let export = if file_type(output).as_deref() == Some("txt") { "doc_export_text" } else { "doc_export_office" };
            let steps = serde_json::json!([
                {"tool": "doc_open", "args": {"path": input}},
                {"tool": export, "args": {"doc": 1, "path": output}},
            ]);
            Invocation { program, args: vec!["run".into(), "--script".into(), script.as_os_str().to_owned()], script: Some(steps.to_string()) }
        }
    }
}

/// The last line of a tool's output that says something: what a failed tool last complained of.
pub fn last_line(text: &[u8]) -> Option<String> {
    String::from_utf8_lossy(text).lines().rev().map(str::trim).find(|line| !line.is_empty()).map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn types(name: &str) -> Option<(Tool, Vec<&'static str>)> {
        choices(Path::new(name))
    }

    #[test]
    fn each_input_type_offers_what_its_app_writes_except_itself() {
        let (tool, to) = types("letter.docx").unwrap();
        assert_eq!(tool, Tool::Write);
        assert!(to.contains(&"pdf") && to.contains(&"md") && !to.contains(&"docx"), "{to:?}");
        let (tool, to) = types("Scan.PDF").unwrap();
        assert_eq!(tool, Tool::Pdf);
        assert!(to.contains(&"docx") && !to.contains(&"pdf"), "{to:?}");
        let (tool, to) = types("pitch.pptx").unwrap();
        assert_eq!(tool, Tool::Slides);
        assert!(to.contains(&"pdf") && to.contains(&"png") && !to.contains(&"pptx"), "{to:?}");
        let (tool, to) = types("budget.csv").unwrap();
        assert_eq!(tool, Tool::Sheets);
        assert!(to.contains(&"xlsx") && !to.contains(&"csv"), "{to:?}");
        // A type the app opens but doesn't write still offers everything the app writes.
        let (_, to) = types("old.doc").unwrap();
        assert_eq!(to.len(), Tool::Write.writes().len());
    }

    #[test]
    fn a_type_no_app_opens_offers_nothing() {
        assert!(types("song.mp3").is_none());
        assert!(types("README").is_none());
        assert!(types("photo.").is_none());
    }

    #[test]
    fn every_readable_type_has_exactly_one_owner() {
        for tool in Tool::ALL {
            for ext in tool.reads() {
                assert_eq!(Tool::for_input(ext), Some(tool), ".{ext}");
            }
            assert_eq!(Tool::for_app(tool.app_id()), Some(tool));
        }
        assert_eq!(Tool::for_input("txt"), Some(Tool::Write));
    }

    #[test]
    fn the_output_goes_beside_the_input_and_never_over_a_file() {
        let input = Path::new("/docs/Trip letter.docx");
        assert_eq!(output_path(input, "pdf", |_| false).unwrap(), Path::new("/docs/Trip letter.pdf"));
        let taken = [PathBuf::from("/docs/Trip letter.pdf"), PathBuf::from("/docs/Trip letter (2).pdf")];
        let next = output_path(input, "pdf", |p| taken.iter().any(|t| t == p)).unwrap();
        assert_eq!(next, Path::new("/docs/Trip letter (3).pdf"));
        assert!(output_path(input, "pdf", |_| true).is_none(), "with every name taken, nothing is written");
    }

    #[test]
    fn the_commands_match_gradespace_convert() {
        let tools = Path::new("/Apps/Gradespace Write.app/Contents/MacOS");
        let call = invocation(Tool::Write, tools, Path::new("/a/b.docx"), Path::new("/a/b.pdf"), Path::new("/tmp/s.json"));
        assert_eq!(call.program, tools.join("wordcraft-cli"));
        assert_eq!(call.args, ["convert", "/a/b.docx", "/a/b.pdf"]);
        assert!(call.script.is_none());
        let call = invocation(Tool::Pdf, tools, Path::new("in dir/a.pdf"), Path::new("out/a.docx"), Path::new("/tmp/s.json"));
        assert!(call.program.ends_with("pdfcraft-cli"));
        assert_eq!(call.args, ["run", "--script", "/tmp/s.json"]);
        let steps: serde_json::Value = serde_json::from_str(call.script.as_deref().unwrap()).unwrap();
        assert_eq!(steps[0]["args"]["path"], "in dir/a.pdf");
        assert_eq!(steps[1]["tool"], "doc_export_office");
        assert_eq!(steps[1]["args"]["path"], "out/a.docx");
        let text = invocation(Tool::Pdf, tools, Path::new("a.pdf"), Path::new("a.txt"), Path::new("s"));
        assert!(text.script.unwrap().contains("doc_export_text"));
    }

    #[test]
    fn the_last_line_that_says_something_is_the_error() {
        assert_eq!(last_line(b"reading...\nerror: the file is damaged\n\n  \n").as_deref(), Some("error: the file is damaged"));
        assert_eq!(last_line(b"\n \n"), None);
    }

    #[test]
    fn markdown_can_become_a_presentation_through_slides() {
        let (tool, to) = choices(Path::new("notes.md")).unwrap();
        assert_eq!(tool, Tool::Write, "Write still opens it");
        assert!(to.contains(&"pptx") && to.contains(&"pdf") && !to.contains(&"md"), "{to:?}");
        assert_eq!(tool_for("md", "pptx"), Some(Tool::Slides));
        assert_eq!(tool_for("md", "docx"), Some(Tool::Write));
        assert_eq!(tool_for("html", "pptx"), None);
        assert!(!choices(Path::new("page.html")).unwrap().1.contains(&"pptx"));
        assert_eq!(tool_for("docx", "pptx"), None);
    }

    #[test]
    fn a_web_page_can_become_a_workbook_through_sheets() {
        for name in ["prices.html", "prices.htm"] {
            let (tool, to) = choices(Path::new(name)).unwrap();
            assert_eq!(tool, Tool::Write, "Write still opens it");
            assert!(to.contains(&"xlsx") && to.contains(&"docx"), "{to:?}");
        }
        assert_eq!(tool_for("html", "xlsx"), Some(Tool::Sheets));
        assert_eq!(tool_for("htm", "xlsx"), Some(Tool::Sheets));
        assert_eq!(tool_for("html", "docx"), Some(Tool::Write));
        assert_eq!(tool_for("md", "xlsx"), None);
    }
}
