//! Drop to convert: a file dropped anywhere on the window (or chosen from the Home page) opens a
//! panel that offers to open it in its app or turn it into another type, with that app's own
//! command-line tool ([`artcraft_launcher_core::convert`]). The result is saved beside the file.
//!
//! Its text is English only for now: a missing translation shows in English (AGENTS rule 16).

use std::path::Path;

use artcraft_launcher_core::convert;
use artcraft_launcher_core::protocol::{CANCELLED, Command};
use egui::{RichText, Stroke, vec2};

use crate::app::{LauncherUi, UiAction};
use crate::home::file_name;
use crate::i18n::fmt;
use crate::theme::{self, Tokens};
use crate::widgets::{self, Kind};

/// What the panel shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum State {
    /// What the file can become.
    Choose,
    /// Conversion `job` is making a `.to` file.
    Running { job: u64, to: String },
    /// The file it wrote.
    Saved { output: String },
    /// Why no `.to` file was made.
    Failed { to: String, message: String },
}

/// The drop-to-convert panel.
#[derive(Clone, Debug)]
pub(crate) struct Panel {
    /// The dropped file's full path.
    pub(crate) input: String,
    pub(crate) state: State,
    /// Several files: one type for all of them ([`crate::convert_batch`]).
    pub(crate) batch: Option<crate::convert_batch::Batch>,
    /// Keyboard focus goes to the panel's first control on the next pass: it opened or changed.
    focus: bool,
}

impl Panel {
    fn new(input: String) -> Self {
        Self { input, state: State::Choose, batch: None, focus: true }
    }

    /// The panel for several files; `input` is the first.
    pub(crate) fn many(inputs: Vec<String>) -> Self {
        let first = inputs.first().cloned().unwrap_or_default();
        Self { input: first, state: State::Choose, batch: Some(crate::convert_batch::Batch::new(inputs)), focus: true }
    }

    pub(crate) fn set(&mut self, state: State) {
        self.state = state;
        self.focus = true;
    }

    /// The conversion asked for was sent as `job`.
    pub(crate) fn started(&mut self, job: u64, to: &str) {
        self.set(State::Running { job, to: to.to_owned() });
    }

    pub(crate) fn running(&self) -> bool {
        matches!(self.state, State::Running { .. })
    }
}

/// What a file type is called on its button. Plain descriptions, not product names.
pub(crate) fn type_name(ext: &str) -> &'static str {
    match ext {
        "pdf" => "PDF",
        "docx" | "odt" => tl!("Document"),
        "rtf" => tl!("Rich text"),
        "html" => tl!("Web page"),
        "md" => "Markdown",
        "txt" => tl!("Plain text"),
        "tex" => "LaTeX",
        "png" | "jpg" => tl!("Picture"),
        "gif" => tl!("Animated picture"),
        "pptx" => tl!("Presentation"),
        "xlsx" => tl!("Spreadsheet"),
        "csv" | "tsv" => tl!("Table as text"),
        _ => tl!("File"),
    }
}

impl LauncherUi {
    /// Opens the panel for `path`, unless a conversion is running: that one is seen through first.
    pub(crate) fn open_convert(&mut self, path: String) {
        if self.convert.as_ref().is_some_and(Panel::running) {
            self.toast(tl!("Wait for the conversion to finish, or cancel it, before dropping another file."), true);
            return;
        }
        self.convert = Some(Panel::new(path));
    }

    /// The panel the person sees: whether it is open, and on which step. For tests.
    pub fn convert_panel_state(&self) -> Option<(String, String)> {
        self.convert.as_ref().map(|panel| {
            if let Some(batch) = &panel.batch {
                return (panel.input.clone(), batch.describe(panel.running()));
            }
            let step = match &panel.state {
                State::Choose => "choose".to_owned(),
                State::Running { to, .. } => format!("running:{to}"),
                State::Saved { output } => format!("saved:{output}"),
                State::Failed { message, .. } => format!("failed:{message}"),
            };
            (panel.input.clone(), step)
        })
    }

    /// [`artcraft_launcher_core::protocol::Event::ConvertFinished`].
    pub(crate) fn on_converted(&mut self, job: u64, result: Result<String, String>) {
        let ours = self.convert.as_ref().is_some_and(|p| matches!(&p.state, State::Running { job: j, .. } if *j == job));
        if let Ok(output) = &result {
            let app = self.owner_of(output).map_or("", |(_, app)| app);
            self.settings.remember_file(output, app, self.backend.now());
            if !ours {
                // The panel was closed while it ran: say where the file went.
                self.toast(fmt(tl!("Saved {file}"), &[("file", &file_name(output))]), false);
            }
        }
        if ours && self.convert.as_ref().is_some_and(|p| p.batch.is_some()) {
            self.on_batch_converted(result);
            return;
        }
        let Some(panel) = self.convert.as_mut().filter(|_| ours) else { return };
        let to = match &panel.state {
            State::Running { to, .. } => to.clone(),
            _ => return,
        };
        match result {
            Ok(output) => panel.set(State::Saved { output }),
            Err(e) if e == CANCELLED => panel.set(State::Choose),
            Err(message) => panel.set(State::Failed { to, message }),
        }
    }

    /// Files held over or dropped on the window, and the panel.
    pub(crate) fn file_drop(&mut self, ctx: &egui::Context) {
        let (hovered, dropped) = ctx.input(|i| {
            let hovered: Option<String> =
                i.raw.hovered_files.first().map(|f| f.path.as_ref().map(|p| file_name(&p.to_string_lossy())).unwrap_or_default());
            let dropped: Vec<String> =
                i.raw.dropped_files.iter().map(|f| f.path().to_string_lossy().into_owned()).filter(|p| !p.is_empty()).collect();
            (hovered, dropped)
        });
        if !dropped.is_empty() {
            let (files, more) = crate::convert_batch::expand(&dropped);
            if more {
                let max = crate::convert_batch::MAX_FILES.to_string();
                self.toast(fmt(tl!("The first {n} files are used. Drop the rest afterwards."), &[("n", &max)]), false);
            }
            match files.as_slice() {
                [] => self.toast(tl!("That folder has no files in it."), false),
                [one] => self.open_convert(one.clone()),
                _ => self.open_convert_many(files),
            }
        }
        self.convert_panel(ctx);
        if let Some(name) = hovered.or_else(|| self.preview_drop.clone()) {
            drop_overlay(ctx, &name);
            ctx.request_repaint();
        }
    }

    fn convert_panel(&mut self, ctx: &egui::Context) {
        let Some(mut panel) = self.convert.clone() else { return };
        let t = Tokens::get(ctx);
        let modal = crate::sheet::modal(egui::Id::unique("convert-panel")).frame(crate::sheet::frame(&t).inner_margin(theme::PAD as i8));
        let mut close = false;
        let response = modal.show(ctx, |ui| {
            ui.set_width(560.0f32.min(ctx.content_rect().width() - 80.0));
            close = self.convert_panel_body(ui, &mut panel);
        });
        // Escape or a click outside closes it, except while it runs: Cancel stops that first.
        if close || (response.should_close() && !panel.running()) {
            self.convert = None;
        } else if self.convert.is_some() {
            self.convert = Some(panel);
        }
    }

    /// The panel's content. Returns whether it should close.
    fn convert_panel_body(&mut self, ui: &mut egui::Ui, panel: &mut Panel) -> bool {
        if panel.batch.is_some() {
            let focus = std::mem::take(&mut panel.focus);
            return self.batch_body(ui, panel, focus);
        }
        let t = Tokens::get(ui.ctx());
        let name = file_name(&panel.input);
        let owner = convert::choices(Path::new(&panel.input));
        let mut close = false;
        let focus = std::mem::take(&mut panel.focus);
        let focus_first = |response: &egui::Response| {
            if focus {
                response.request_focus();
            }
        };
        // The file, and the app that opens it.
        ui.horizontal(|ui| {
            if let Some((tool, _)) = &owner
                && let Some(image) = crate::icons::app_image(ui.ctx(), self.home_app(*tool), true)
            {
                ui.add(image.fit_to_exact_size(egui::Vec2::splat(36.0)));
                ui.add_space(10.0);
            }
            ui.vertical(|ui| {
                ui.label(RichText::new(&name).size(18.0).family(theme::semibold()).color(t.ink_strong));
                if let Some((tool, _)) = &owner {
                    ui.label(RichText::new(fmt(tl!("Opens in {app}"), &[("app", self.home_app_name(*tool))])).color(t.muted));
                }
            });
        });
        ui.add_space(16.0);
        let status = |ui: &mut egui::Ui, text: &str, color| {
            let said = ui.add(egui::Label::new(RichText::new(text).color(color)).wrap());
            ui.ctx().accesskit_node_builder(said.id, |node| node.set_live(egui::accesskit::Live::Polite));
        };
        match panel.state.clone() {
            State::Choose => {
                let Some((tool, outputs)) = owner else {
                    let ext = convert::file_type(Path::new(&panel.input));
                    let why = match ext {
                        Some(ext) => fmt(tl!("None of the Gradespace apps opens .{ext} files, so this file can't be converted."), &[("ext", &ext)]),
                        None => tl!("This file's name has no ending such as .docx or .pdf, so its type isn't known.").to_owned(),
                    };
                    status(ui, &why, t.ink);
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        let done = widgets::button(ui, tl!("Close"), Kind::Primary, 90.0);
                        focus_first(&done);
                        close = done.clicked();
                    });
                    return close;
                };
                let app = self.home_app(tool);
                let app_name = self.home_app_name(tool);
                if !self.is_installed(app) {
                    let why = fmt(tl!("{app} isn't installed on this computer. It's needed to open or convert this file."), &[("app", app_name)]);
                    status(ui, &why, t.ink);
                    ui.add_space(4.0);
                    let how =
                        if self.surfaces.installs { tl!("You can install it from the Apps page.") } else { tl!("Ask Gradespace for the installer.") };
                    ui.label(RichText::new(how).color(t.muted));
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        let done = widgets::button(ui, tl!("Close"), Kind::Primary, 90.0);
                        focus_first(&done);
                        close = done.clicked();
                    });
                    return close;
                }
                let open = widgets::button(ui, &fmt(tl!("Open in {app}"), &[("app", app_name)]), Kind::Primary, 0.0);
                focus_first(&open);
                if open.clicked() {
                    self.act(UiAction::OpenFile { app: Some(app.to_owned()), path: panel.input.clone() });
                    close = true;
                }
                ui.add_space(16.0);
                ui.label(RichText::new(tl!("Make it into:")).family(theme::semibold()).color(t.ink_strong));
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                    let from = convert::file_type(Path::new(&panel.input)).unwrap_or_default();
                    for ext in outputs {
                        // Another app may make this type (Markdown to PowerPoint is Slides).
                        let maker = convert::tool_for(&from, ext).unwrap_or(tool);
                        let maker_app = self.home_app(maker);
                        let label = format!("{} (.{ext})", type_name(ext));
                        let ready = self.is_installed(maker_app);
                        let hover = if ready {
                            fmt(tl!("Save a .{ext} copy beside the original"), &[("ext", ext)])
                        } else {
                            fmt(tl!("{app} makes .{ext} files. Install it to make one."), &[("app", self.home_app_name(maker)), ("ext", ext)])
                        };
                        let button = if ready {
                            widgets::button(ui, &label, Kind::Secondary, 0.0)
                        } else {
                            // Greyed out in a slot of the button's own size, so the row keeps its width.
                            let size = vec2(widgets::button_width(ui, &label, 0.0), crate::density::control_h(ui).max(ui.spacing().interact_size.y));
                            ui.allocate_ui(size, |ui| {
                                ui.disable();
                                widgets::button(ui, &label, Kind::Secondary, 0.0)
                            })
                            .inner
                        }
                        .on_hover_text(hover);
                        if button.clicked() {
                            self.act(UiAction::Convert { app: maker_app.to_owned(), input: panel.input.clone(), to: ext.to_owned() });
                        }
                    }
                });
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tl!("Converted on this computer. Nothing is uploaded.")).size(12.5).color(t.muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        close |= widgets::button(ui, tl!("Cancel"), Kind::Secondary, 90.0).clicked();
                    });
                });
            }
            State::Running { job, to } => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.add_space(6.0);
                    status(ui, &fmt(tl!("Making a .{ext} copy…"), &[("ext", &to)]), t.ink);
                });
                ui.add_space(16.0);
                // Cancel stays where it was before the conversion started: on the right.
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let cancel =
                            widgets::button(ui, tl!("Cancel"), Kind::Secondary, 90.0).on_hover_text(tl!("Stop converting. Nothing is saved."));
                        focus_first(&cancel);
                        if cancel.clicked() {
                            self.act_command(Command::CancelConvert { job });
                        }
                    });
                });
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
            }
            State::Saved { output } => {
                status(ui, &fmt(tl!("Saved {file}"), &[("file", &file_name(&output))]), t.ink_strong);
                if let Some(folder) = Path::new(&output).parent() {
                    ui.label(RichText::new(folder.display().to_string()).size(12.5).color(t.muted));
                }
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let open = widgets::button(ui, tl!("Open"), Kind::Primary, 90.0);
                    focus_first(&open);
                    if open.clicked() {
                        let app = self.owner_of(&output).map(|(_, app)| app).filter(|app| self.is_installed(app)).map(str::to_owned);
                        self.act(UiAction::OpenFile { app, path: output.clone() });
                        close = true;
                    }
                    if widgets::button(ui, crate::i18n::t(self.caps.reveal_label), Kind::Secondary, 0.0).clicked() {
                        self.act_command(Command::RevealFile { path: output.clone() });
                    }
                    if widgets::button(ui, tl!("Make another"), Kind::Secondary, 0.0).clicked() {
                        panel.set(State::Choose);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        close |= widgets::button(ui, tl!("Done"), Kind::Secondary, 90.0).clicked();
                    });
                });
            }
            State::Failed { to, message } => {
                status(ui, &fmt(tl!("The .{ext} copy wasn't made."), &[("ext", &to)]), t.ink_strong);
                ui.add_space(6.0);
                egui::Frame::new().fill(t.sunken).corner_radius(6.0).inner_margin(10).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(egui::Label::new(RichText::new(&message).color(t.ink)).wrap().selectable(true));
                });
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    let again = widgets::button(ui, tl!("Try something else"), Kind::Primary, 0.0);
                    focus_first(&again);
                    if again.clicked() {
                        panel.set(State::Choose);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        close |= widgets::button(ui, tl!("Close"), Kind::Secondary, 90.0).clicked();
                    });
                });
            }
        }
        close
    }
}

/// The overlay while a file is held over the window: a dashed frame and what dropping does.
fn drop_overlay(ctx: &egui::Context, name: &str) {
    let t = Tokens::get(ctx);
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("drop-overlay")));
    let screen = ctx.content_rect();
    let frame = screen.shrink2(vec2(12.0, 12.0)).with_min_y(screen.top() + crate::views::HEADER_H + 8.0);
    painter.rect_filled(screen, 0.0, t.bg.gamma_multiply(0.92));
    painter.rect_filled(frame, 12.0, theme::tint(t.accent, 0.06));
    let corners = [frame.left_top(), frame.right_top(), frame.right_bottom(), frame.left_bottom(), frame.left_top()];
    painter.extend(egui::Shape::dashed_line(&corners, Stroke::new(2.0, t.accent_ink), 8.0, 6.0));
    let centre = frame.center();
    painter.text(
        centre - vec2(0.0, 16.0),
        egui::Align2::CENTER_CENTER,
        tl!("Drop to open or convert"),
        egui::FontId::new(24.0, theme::semibold()),
        t.ink_strong,
    );
    painter.text(centre + vec2(0.0, 18.0), egui::Align2::CENTER_CENTER, name, egui::FontId::proportional(15.0), t.muted);
    painter.text(
        centre + vec2(0.0, 48.0),
        egui::Align2::CENTER_CENTER,
        tl!("Converted on this computer. Nothing is uploaded."),
        egui::FontId::proportional(13.0),
        t.muted,
    );
}
