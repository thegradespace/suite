//! Several files dropped at once (or a folder): one type is chosen for all of them, and each is
//! made in turn with its own app's tool, exactly as one dropped file is. A file that can't become
//! that type is left out and named; one that fails doesn't stop the rest. Cancel stops after the
//! file being made, which is not saved.

use std::path::Path;

use artcraft_launcher_core::convert;
use artcraft_launcher_core::protocol::{CANCELLED, Command};
use egui::RichText;

use crate::app::{LauncherUi, UiAction};
use crate::convert_panel::{Panel, State, type_name};
use crate::home::file_name;
use crate::i18n::fmt;
use crate::theme::{self, Tokens};
use crate::widgets::{self, Kind};

/// The most files one drop converts; more are left for another drop.
pub(crate) const MAX_FILES: usize = 200;

/// The types offered before "More types".
const OFFERED: usize = 6;

/// The names shown before "and N more".
const LISTED: usize = 5;

/// Several files and what has become of them.
#[derive(Clone, Debug, Default)]
pub(crate) struct Batch {
    /// Every dropped file, in the order dropped (a folder's files sorted by name).
    pub(crate) inputs: Vec<String>,
    /// The type they are being made into, once chosen.
    pub(crate) to: Option<String>,
    /// The files to make, with the app that makes each.
    work: Vec<(String, String)>,
    /// How many of `work` have been sent.
    next: usize,
    pub(crate) saved: Vec<String>,
    /// A file that wasn't made, and why.
    pub(crate) failed: Vec<(String, String)>,
    /// Files that can't become the chosen type.
    pub(crate) skipped: Vec<String>,
    /// How many of `failed` were never sent: their app isn't installed.
    unavailable: usize,
    /// "More types" was pressed: every type is offered.
    show_all: bool,
    /// Cancel was pressed: nothing more is sent.
    pub(crate) stopped: bool,
    pub(crate) finished: bool,
}

impl Batch {
    pub(crate) fn new(inputs: Vec<String>) -> Self {
        Self { inputs, ..Self::default() }
    }

    /// The files that no Gradespace app opens.
    fn unknown(&self) -> Vec<&str> {
        self.inputs.iter().filter(|i| convert::choices(Path::new(i)).is_none()).map(String::as_str).collect()
    }

    /// The types at least one file can become, each with how many of the files can become it:
    /// PDF first, then the types most of them can become, ties in the order they first come up.
    pub(crate) fn targets(&self) -> Vec<(&'static str, usize)> {
        let mut out: Vec<(&'static str, usize)> = Vec::new();
        for input in &self.inputs {
            let Some((_, outputs)) = convert::choices(Path::new(input)) else { continue };
            for ext in outputs {
                match out.iter_mut().find(|(e, _)| *e == ext) {
                    Some((_, n)) => *n += 1,
                    None => out.push((ext, 1)),
                }
            }
        }
        out.sort_by_key(|(ext, n)| (*ext != "pdf", std::cmp::Reverse(*n)));
        out
    }

    /// Choose `to`: the files that can become it are queued with their app, the rest left out.
    fn choose(&mut self, to: &str, app_of: impl Fn(convert::Tool) -> &'static str) {
        self.to = Some(to.to_owned());
        for input in &self.inputs {
            let from = convert::file_type(Path::new(input)).unwrap_or_default();
            match convert::choices(Path::new(input)) {
                Some((tool, outputs)) if outputs.contains(&to) => {
                    self.work.push((app_of(convert::tool_for(&from, to).unwrap_or(tool)).to_owned(), input.clone()));
                }
                _ => self.skipped.push(input.clone()),
            }
        }
    }

    /// How many of the files being made are done, and how many are being made.
    pub(crate) fn progress(&self) -> (usize, usize) {
        (self.saved.len() + self.failed.len() - self.unavailable, self.work.len())
    }

    /// Every file that could become the chosen type, made or not.
    fn wanted(&self) -> usize {
        self.work.len() + self.unavailable
    }

    /// For tests: the step and its counts.
    pub(crate) fn describe(&self, running: bool) -> String {
        let (done, total) = self.progress();
        if self.finished {
            format!("batch:done:saved={},failed={},skipped={}", self.saved.len(), self.failed.len(), self.skipped.len())
        } else if running {
            format!("batch:running:{done}/{total}:{}", self.to.as_deref().unwrap_or(""))
        } else {
            format!("batch:choose:{}", self.inputs.len())
        }
    }
}

/// The dropped paths as files: a folder gives the files directly inside it (not hidden ones, and
/// not those in its folders), sorted by name. At most [`MAX_FILES`]; the second value is whether
/// any were left out.
pub(crate) fn expand(paths: &[String]) -> (Vec<String>, bool) {
    let mut files = Vec::new();
    for path in paths {
        let p = Path::new(path);
        if p.is_dir() {
            let mut inside: Vec<String> = std::fs::read_dir(p)
                .map(|entries| {
                    entries
                        .filter_map(Result::ok)
                        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
                        .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
                        .map(|e| e.path().to_string_lossy().into_owned())
                        .collect()
                })
                .unwrap_or_default();
            inside.sort_by_key(|f| file_name(f).to_lowercase());
            files.extend(inside);
        } else {
            files.push(path.clone());
        }
    }
    let more = files.len() > MAX_FILES;
    files.truncate(MAX_FILES);
    (files, more)
}

impl LauncherUi {
    /// Opens the panel for several files, unless a conversion is running.
    pub(crate) fn open_convert_many(&mut self, inputs: Vec<String>) {
        if self.convert.as_ref().is_some_and(Panel::running) {
            self.toast(tl!("Wait for the conversion to finish, or cancel it, before dropping more files."), true);
            return;
        }
        self.convert = Some(Panel::many(inputs));
    }

    /// Sends the next file of the batch, or ends the batch when none is left or Cancel was pressed.
    pub(crate) fn batch_next(&mut self) {
        let Some(panel) = self.convert.as_mut() else { return };
        let Some(batch) = panel.batch.as_mut() else { return };
        let to = batch.to.clone().unwrap_or_default();
        if !batch.stopped
            && let Some((app, input)) = batch.work.get(batch.next).cloned()
        {
            batch.next += 1;
            self.act(UiAction::Convert { app, input, to });
            return;
        }
        batch.finished = true;
        panel.set(State::Choose);
    }

    /// One file of the batch is done (`ours` already checked): note it and go on.
    pub(crate) fn on_batch_converted(&mut self, result: Result<String, String>) {
        let Some(batch) = self.convert.as_mut().and_then(|p| p.batch.as_mut()) else { return };
        let input = batch.work.get(batch.next.saturating_sub(1)).map(|(_, input)| input.clone()).unwrap_or_default();
        match result {
            Ok(output) => batch.saved.push(output),
            Err(e) if e == CANCELLED => batch.stopped = true,
            Err(why) => batch.failed.push((input, why)),
        }
        self.batch_next();
    }

    /// The panel for several files. Returns whether it should close.
    pub(crate) fn batch_body(&mut self, ui: &mut egui::Ui, panel: &mut Panel, focus: bool) -> bool {
        let t = Tokens::get(ui.ctx());
        let Some(batch) = panel.batch.as_mut() else { return true };
        let mut close = false;
        let focus_first = |response: &egui::Response| {
            if focus {
                response.request_focus();
            }
        };
        let names = |list: &[String]| -> String {
            let mut shown: Vec<String> = list.iter().take(LISTED).map(|f| file_name(f)).collect();
            if list.len() > LISTED {
                shown.push(fmt(tl!("and {n} more"), &[("n", &(list.len() - LISTED).to_string())]));
            }
            shown.join(", ")
        };
        let muted = |ui: &mut egui::Ui, text: String| {
            ui.add(egui::Label::new(RichText::new(text).size(12.5).color(t.muted)).wrap());
        };
        let heading = fmt(tl!("{n} files"), &[("n", &batch.inputs.len().to_string())]);
        ui.label(RichText::new(heading).size(18.0).family(theme::semibold()).color(t.ink_strong));
        muted(ui, names(&batch.inputs));
        ui.add_space(16.0);

        if batch.finished {
            let total = batch.wanted();
            let to = batch.to.clone().unwrap_or_default();
            let line = if batch.stopped {
                fmt(
                    tl!("Stopped. {saved} of {total} .{ext} copies were saved."),
                    &[("saved", &batch.saved.len().to_string()), ("total", &total.to_string()), ("ext", &to)],
                )
            } else {
                fmt(
                    tl!("Saved {saved} of {total} as .{ext}, each beside its original."),
                    &[("saved", &batch.saved.len().to_string()), ("total", &total.to_string()), ("ext", &to)],
                )
            };
            ui.label(RichText::new(line).color(t.ink_strong));
            if !batch.failed.is_empty() {
                ui.add_space(8.0);
                egui::Frame::new().fill(t.sunken).corner_radius(6.0).inner_margin(10).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    for (input, why) in batch.failed.iter().take(8) {
                        ui.add(egui::Label::new(RichText::new(format!("{}: {why}", file_name(input))).color(t.ink)).wrap().selectable(true));
                    }
                    if batch.failed.len() > 8 {
                        muted(ui, fmt(tl!("and {n} more"), &[("n", &(batch.failed.len() - 8).to_string())]));
                    }
                });
            }
            if !batch.skipped.is_empty() {
                ui.add_space(8.0);
                muted(ui, fmt(tl!("Left out, as they can't become .{ext}: {files}"), &[("ext", &to), ("files", &names(&batch.skipped))]));
            }
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if let Some(first) = batch.saved.first().cloned()
                    && widgets::button(ui, crate::i18n::t(self.caps.reveal_label), Kind::Secondary, 0.0).clicked()
                {
                    self.act_command(Command::RevealFile { path: first });
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let done = widgets::button(ui, tl!("Done"), Kind::Primary, 90.0);
                    focus_first(&done);
                    close = done.clicked();
                });
            });
            return close;
        }

        if let State::Running { job, to } = panel.state.clone() {
            let (done, total) = batch.progress();
            let current = batch.work.get(batch.next.saturating_sub(1)).map(|(_, input)| file_name(input)).unwrap_or_default();
            ui.horizontal(|ui| {
                ui.spinner();
                ui.add_space(6.0);
                let line = fmt(
                    tl!("Making {n} of {total} .{ext} copies…"),
                    &[("n", &(done + 1).min(total).to_string()), ("total", &total.to_string()), ("ext", &to)],
                );
                let said = ui.label(RichText::new(line).color(t.ink));
                ui.ctx().accesskit_node_builder(said.id, |node| node.set_live(egui::accesskit::Live::Polite));
            });
            muted(ui, current);
            ui.add_space(8.0);
            ui.add(egui::ProgressBar::new(if total == 0 { 0.0 } else { done as f32 / total as f32 }).desired_height(6.0));
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let cancel = widgets::button(ui, tl!("Cancel"), Kind::Secondary, 90.0)
                        .on_hover_text(tl!("Stop after this file. The one being made is not saved."));
                    focus_first(&cancel);
                    if cancel.clicked() && !batch.stopped {
                        batch.stopped = true;
                        self.act_command(Command::CancelConvert { job });
                    }
                });
            });
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
            return false;
        }

        // Choose one type for all of them.
        let unknown = batch.unknown();
        if !unknown.is_empty() {
            let list: Vec<String> = unknown.iter().map(|s| (*s).to_owned()).collect();
            muted(ui, fmt(tl!("None of the Gradespace apps opens these, so they will be left out: {files}"), &[("files", &names(&list))]));
            ui.add_space(8.0);
        }
        let targets = batch.targets();
        let mut chosen: Option<&'static str> = None;
        if targets.is_empty() {
            ui.label(RichText::new(tl!("None of these files can be converted.")).color(t.ink));
        } else {
            ui.label(RichText::new(tl!("Make them all into:")).family(theme::semibold()).color(t.ink_strong));
            ui.add_space(8.0);
            let convertible = batch.inputs.len() - unknown.len();
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                let hidden = if batch.show_all { 0 } else { targets.len().saturating_sub(OFFERED) };
                for (i, (ext, n)) in targets.iter().take(targets.len() - hidden).enumerate() {
                    let mut label = format!("{} (.{ext})", type_name(ext));
                    if *n == 1 && convertible > 1 {
                        label = fmt(tl!("{type} · 1 file"), &[("type", &label)]);
                    } else if *n < convertible {
                        label = fmt(tl!("{type} · {n} files"), &[("type", &label), ("n", &n.to_string())]);
                    }
                    let kind = if i == 0 { Kind::Primary } else { Kind::Secondary };
                    let button = widgets::button(ui, &label, kind, 0.0)
                        .on_hover_text(fmt(tl!("Save a .{ext} copy of each beside its original"), &[("ext", ext)]));
                    if i == 0 {
                        focus_first(&button);
                    }
                    if button.clicked() {
                        chosen = Some(ext);
                    }
                }
                if hidden > 0 && ui.link(fmt(tl!("More types ({n})"), &[("n", &hidden.to_string())])).clicked() {
                    batch.show_all = true;
                }
            });
        }
        ui.add_space(18.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(tl!("Converted on this computer. Nothing is uploaded.")).size(12.5).color(t.muted));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                close |= widgets::button(ui, tl!("Cancel"), Kind::Secondary, 90.0).clicked();
            });
        });
        if let Some(to) = chosen {
            // Each app as this Suite names it, whether it is installed, and its name.
            let apps: Vec<(convert::Tool, &'static str, bool, &'static str)> = convert::Tool::ALL
                .into_iter()
                .map(|tool| {
                    let app = self.home_app(tool);
                    (tool, app, self.is_installed(app), self.home_app_name(tool))
                })
                .collect();
            batch.choose(to, |tool| apps.iter().find(|(t, ..)| *t == tool).map_or("", |(_, app, ..)| app));
            // A file whose app isn't on this computer fails at once, with the reason.
            let (ready, missing): (Vec<_>, Vec<_>) =
                std::mem::take(&mut batch.work).into_iter().partition(|(app, _)| apps.iter().any(|(_, a, installed, _)| a == app && *installed));
            for (app, input) in missing {
                let name = apps.iter().find(|(_, a, ..)| *a == app).map_or("", |(.., name)| name);
                batch.failed.push((input, fmt(tl!("{app} isn't installed on this computer."), &[("app", name)])));
                batch.unavailable += 1;
            }
            batch.work = ready;
            // Started through the stored panel once this pass writes it back.
            self.convert = Some(panel.clone());
            self.batch_next();
            if let Some(stored) = &self.convert {
                *panel = stored.clone();
            }
        }
        close
    }
}
