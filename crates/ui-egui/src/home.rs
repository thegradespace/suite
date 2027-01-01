//! Gradespace's Home page ([`crate::Surfaces::home`]): a new document in each app, the files the
//! Suite opened or made lately, and a place to drop a file to convert it (`convert_panel.rs`).
//!
//! Its text is English only for now: a missing translation shows in English (AGENTS rule 16).

use std::path::Path;

use artcraft_launcher_core::convert::Tool;
use artcraft_launcher_core::gradespace;
use artcraft_launcher_core::protocol::{Command, JobPhase};
use egui::{Rect, RichText, Sense, Stroke, Ui, vec2};

use crate::app::{LauncherUi, PagePlace, UiAction};
use crate::i18n::fmt;
use crate::theme::{self, Tokens};
use crate::widgets::{self, Kind};

/// The header tab's label and tip.
/// Today's date in the UK order, "3 Dec 2026", as the Home page's heading shows it.
fn day_text(secs: i64) -> String {
    let (y, m, d) = crate::local_time::civil(secs);
    let month = crate::i18n::tr_ctx(crate::i18n::current(), "month", artcraft_launcher_core::time::month_short_en(m));
    fmt(tl!("{day} {month} {year}"), &[("day", &d.to_string()), ("month", month), ("year", &y.to_string())])
}

pub(crate) fn tab() -> (&'static str, &'static str) {
    (tl!("Home"), tl!("New documents, recent files and converting"))
}

/// Where a tip is left: the same page every Gradespace app opens.
const TIP_URL: &str = "https://thegradespace.com/suite/support";

/// How often the recent list looks again at which of its files are still there.
const RECHECK_SECS: f64 = 3.0;

/// The New button for each app.
fn new_label(tool: Tool) -> &'static str {
    match tool {
        Tool::Write => tl!("New document"),
        Tool::Sheets => tl!("New spreadsheet"),
        Tool::Slides => tl!("New presentation"),
        Tool::Pdf => tl!("Open a PDF"),
    }
}

/// What a creative app's card on the Create row says it starts.
fn create_label(id: &str, name: &'static str) -> &'static str {
    match id {
        "video" | "filmcraft" => tl!("New video"),
        _ => name,
    }
}

/// What the app is for, on the card of one that isn't installed.
fn about(id: &str) -> &'static str {
    match id {
        "write" | "wordcraft" => tl!("Letters, reports, handwriting"),
        "sheets" | "gridcraft" => tl!("Budgets, lists, charts"),
        "slides" | "deckcraft" => tl!("Presentations and live polls"),
        "pdf" | "pdfcraft" => tl!("Read, sign, redact"),
        "video" | "filmcraft" => tl!("Edit films. Early preview"),
        _ => "",
    }
}

/// A card's height: one that starts an installed app, and one with an Install button.
const CARD_H: f32 = 118.0;
const INSTALL_CARD_H: f32 = 154.0;

/// The app's name when the catalog doesn't list it.
fn fallback_name(tool: Tool) -> &'static str {
    match tool {
        Tool::Write => "Gradespace Write",
        Tool::Sheets => "Gradespace Sheets",
        Tool::Slides => "Gradespace Slides",
        Tool::Pdf => "Gradespace PDF",
    }
}

/// What an installed app's card says while it is being updated.
fn job_text(phase: JobPhase, name: &str) -> String {
    match phase {
        JobPhase::AppOpen => crate::views::app_open_text(name),
        JobPhase::Removing => tl!("Removing…").to_owned(),
        JobPhase::Moving => tl!("Moving…").to_owned(),
        _ => tl!("Updating…").to_owned(),
    }
}

/// The name of `path`'s folder (the whole path is in the row's tooltip), or `~` for the home folder.
fn folder_text(path: &Path) -> String {
    let Some(folder) = path.parent() else { return String::new() };
    if std::env::var_os("HOME").is_some_and(|home| folder == Path::new(&home)) {
        return "~".into();
    }
    folder.file_name().map_or_else(|| folder.display().to_string(), |name| name.to_string_lossy().into_owned())
}

pub(crate) fn file_name(path: &str) -> String {
    Path::new(path).file_name().map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned())
}

/// Text laid out to fit `width`, ready to paint.
pub(crate) fn galley(ui: &Ui, text: &str, size: f32, family: egui::FontFamily, color: egui::Color32, width: f32) -> std::sync::Arc<egui::Galley> {
    ui.painter().layout(text.to_owned(), egui::FontId::new(size, family), color, width)
}

impl LauncherUi {
    /// The catalog id the Home page uses for `tool`'s app.
    pub(crate) fn home_app(&self, tool: Tool) -> &'static str {
        let at = Tool::ALL.iter().position(|t| *t == tool).unwrap_or(0);
        self.home_apps[at]
    }

    /// The app's name as the catalog has it.
    pub(crate) fn home_app_name(&self, tool: Tool) -> &'static str {
        self.entry(self.home_app(tool)).map_or(fallback_name(tool), |e| e.app.name)
    }

    /// Which catalog ids the Home page uses for Write, Sheets, Slides and PDF, in that order: the
    /// Gradespace apps unless a test runs on another app list.
    pub fn set_home_apps(&mut self, ids: [&'static str; 4]) {
        self.home_apps = ids;
    }

    /// The app that opens files like `path`, as the Home page's catalog id.
    pub(crate) fn owner_of(&self, path: &str) -> Option<(Tool, &'static str)> {
        let tool = Tool::for_input(&artcraft_launcher_core::convert::file_type(Path::new(path))?)?;
        Some((tool, self.home_app(tool)))
    }

    pub(crate) fn home_page(&mut self, ui: &mut Ui, place: PagePlace, host: &mut dyn crate::Host) {
        self.scrolling_page(ui, place, egui::ScrollArea::vertical(), "home-page", Self::home_heading, |this, ui| this.home_body(ui, host));
    }

    /// The greeting and today's date, in the toolbar's place.
    fn home_heading(&mut self, ui: &mut Ui) {
        let t = Tokens::get(ui.ctx());
        let now = self.backend.now();
        let (hour, _) = crate::local_time::clock(now);
        let greeting = match hour {
            5..=11 => tl!("Good morning"),
            12..=17 => tl!("Good afternoon"),
            _ => tl!("Good evening"),
        };
        if let Some(r) = self.launcher_update.clone() {
            self.launcher_update_banner(ui, &t, &r);
            ui.add_space(16.0);
        }
        let (waiting, bytes) = self.not_installed();
        ui.horizontal(|ui| {
            ui.label(RichText::new(greeting).size(26.0).family(theme::display()).color(t.ink_strong));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if waiting.len() < 2 {
                    ui.label(RichText::new(day_text(now)).size(14.0).color(t.muted));
                    return;
                }
                let label = match bytes {
                    Some(bytes) => fmt(tl!("Install all, {size}"), &[("size", &widgets::human_bytes(bytes))]),
                    None => tl!("Install all").to_owned(),
                };
                if widgets::button(ui, &label, Kind::Primary, 0.0).clicked() {
                    self.act_command(Command::InstallAll { apps: waiting.iter().map(|id| (*id).to_owned()).collect() });
                }
            });
        });
        if self.surfaces.installs && self.home_ids().iter().any(|id| !self.is_installed(id)) {
            ui.label(RichText::new(tl!("Pick what you need. Everything is free, with no account.")).size(14.0).color(t.muted));
        }
    }

    /// The apps on the Home page, in its order.
    fn home_ids(&self) -> Vec<&'static str> {
        use artcraft_launcher_core::gradespace::{Side, side};
        let creative = self.entries.iter().map(|e| e.app.id).filter(|id| self.surfaces.sides && side(id) == Side::Creativity);
        self.home_apps.into_iter().chain(creative).collect()
    }

    /// The Home page's apps that could be installed now, and how much they download together when
    /// every size is known.
    fn not_installed(&self) -> (Vec<&'static str>, Option<u64>) {
        if !self.surfaces.installs || !self.caps.manage_apps {
            return (Vec::new(), None);
        }
        let ready = |id: &&'static str| {
            self.entry(id).is_some_and(|e| {
                e.job.is_none() && e.paused.is_none() && e.status(self.platform, true) == artcraft_launcher_core::status::AppStatus::Available
            })
        };
        let ids: Vec<_> = self.home_ids().into_iter().filter(ready).collect();
        let bytes = ids.iter().map(|id| self.backend.download_size(id).map(|(_, bytes)| bytes)).sum();
        (ids, bytes)
    }

    /// The height of a row of cards for `ids`: taller when one of them has a button to show.
    fn cards_height(&self, ids: &[&str]) -> f32 {
        if self.surfaces.installs && ids.iter().any(|id| !self.is_installed(id)) { INSTALL_CARD_H } else { CARD_H }
    }

    fn home_body(&mut self, ui: &mut Ui, host: &mut dyn crate::Host) {
        self.new_row(ui, host);
        if self.surfaces.sides {
            ui.add_space(24.0);
            self.create_row(ui);
        }
        ui.add_space(32.0);
        self.recent_files(ui);
        ui.add_space(28.0);
        self.drop_strip(ui, host);
        ui.add_space(12.0);
        self.support_strip(ui);
        ui.add_space(28.0);
    }

    /// New document, New spreadsheet, New presentation and Open a PDF.
    fn new_row(&mut self, ui: &mut Ui, host: &mut dyn crate::Host) {
        let t = Tokens::get(ui.ctx());
        widgets::hud(ui, if self.surfaces.sides { tl!("Work") } else { tl!("Start something new") }, t.faint);
        ui.add_space(12.0);
        let gap = 16.0;
        let width = ui.available_width();
        let cols = if width >= 720.0 { 4 } else { 2 };
        let card_w = (width - gap * (cols as f32 - 1.0)) / cols as f32;
        let card_h = self.cards_height(&self.home_apps);
        let rows = Tool::ALL.len().div_ceil(cols);
        let (area, _) = ui.allocate_exact_size(vec2(width, rows as f32 * card_h + (rows as f32 - 1.0) * gap), Sense::hover());
        for (at, tool) in Tool::ALL.into_iter().enumerate() {
            let (row, col) = (at / cols, at % cols);
            let min = area.min + vec2(col as f32 * (card_w + gap), row as f32 * (card_h + gap));
            self.new_card(ui, Rect::from_min_size(min, vec2(card_w, card_h)), tool, host);
        }
    }

    /// The creative side's row: a card for each creative app in the catalog.
    fn create_row(&mut self, ui: &mut Ui) {
        use artcraft_launcher_core::gradespace::{Side, side};
        let apps: Vec<_> = self.entries.iter().map(|e| (e.app.id, e.app.name)).filter(|(id, _)| side(id) == Side::Creativity).collect();
        if apps.is_empty() {
            return;
        }
        let t = Tokens::get(ui.ctx());
        widgets::hud(ui, tl!("Create"), t.faint);
        ui.add_space(12.0);
        let gap = 16.0;
        let width = ui.available_width();
        let cols = if width >= 720.0 { 4 } else { 2 };
        let card_w = (width - gap * (cols as f32 - 1.0)) / cols as f32;
        let card_h = self.cards_height(&apps.iter().map(|(id, _)| *id).collect::<Vec<_>>());
        let rows = apps.len().div_ceil(cols);
        let (area, _) = ui.allocate_exact_size(vec2(width, rows as f32 * card_h + (rows as f32 - 1.0) * gap), Sense::hover());
        for (at, (id, name)) in apps.into_iter().enumerate() {
            let min = area.min + vec2((at % cols) as f32 * (card_w + gap), (at / cols) as f32 * (card_h + gap));
            if self.start_card(ui, Rect::from_min_size(min, vec2(card_w, card_h)), id, name, create_label(id, name)) {
                self.act(UiAction::Launch(id.to_owned()));
            }
        }
    }

    /// A card that starts something in the app `id`: its icon, `label` and the app's name, or that
    /// it isn't installed. True when it was clicked.
    fn start_card(&mut self, ui: &mut Ui, rect: Rect, id: &str, name: &str, label: &str) -> bool {
        let t = Tokens::get(ui.ctx());
        let installed = self.is_installed(id);
        if !installed && self.surfaces.installs {
            self.install_card(ui, rect, id, name);
            return false;
        }
        let updating = self.entry(id).and_then(|e| e.job).map(|phase| job_text(phase, name));
        let detail = if let Some(updating) = updating {
            updating
        } else if installed {
            name.to_owned()
        } else {
            fmt(tl!("{app} isn't installed on this computer"), &[("app", name)])
        };
        // Not installed: still reachable by keyboard, so the reason can be heard, but not a button
        // that does anything.
        let sense = if installed { Sense::click() } else { Sense::focusable_noninteractive() };
        let response = ui.interact(rect, ui.scope_id().with(("home-new", id)), sense);
        let spoken = format!("{label}, {detail}");
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, installed, &spoken));
        let hovered = installed && response.hovered();
        let painter = ui.painter();
        painter.rect(
            rect,
            8.0,
            if hovered { t.hover } else { t.surface },
            Stroke::new(1.0, if hovered { t.hover_border } else { t.line }),
            egui::StrokeKind::Inside,
        );
        let pad = 16.0;
        let icon = Rect::from_min_size(rect.min + vec2(pad, pad), egui::Vec2::splat(36.0));
        if let Some(image) = crate::icons::app_image(ui.ctx(), id, installed) {
            image.paint_at(ui, icon);
        }
        let text_w = rect.width() - pad * 2.0;
        let title = galley(ui, label, 15.0, theme::semibold(), if installed { t.ink_strong } else { t.muted }, text_w);
        let title_pos = egui::pos2(rect.left() + pad, icon.bottom() + 12.0);
        let title_h = title.size().y;
        ui.painter().galley(title_pos, title, t.ink_strong);
        let sub = galley(ui, &detail, 12.5, egui::FontFamily::Proportional, t.muted, text_w);
        ui.painter().galley(title_pos + vec2(0.0, title_h + 3.0), sub, t.muted);
        if response.has_focus() {
            widgets::paint_focus_ring(ui, rect, &t);
        }
        response.clicked()
    }

    /// The card of an app that isn't on this computer: what it is for, the size of its download and
    /// Install, then the download's progress, or why the last try failed.
    fn install_card(&mut self, ui: &mut Ui, rect: Rect, id: &str, name: &str) {
        use artcraft_launcher_core::status::AppStatus;
        let t = Tokens::get(ui.ctx());
        ui.painter().rect(rect, 8.0, t.surface, Stroke::new(1.0, t.line), egui::StrokeKind::Inside);
        let pad = 16.0;
        let icon = Rect::from_min_size(rect.min + vec2(pad, pad), egui::Vec2::splat(36.0));
        if let Some(image) = crate::icons::app_image(ui.ctx(), id, true) {
            image.paint_at(ui, icon);
        }
        let short = name.strip_prefix("Gradespace ").unwrap_or(name);
        let entry = self.entry(id).cloned();
        let failed = entry.as_ref().and_then(|e| e.failed.clone());
        let title = Rect::from_min_max(egui::pos2(icon.right() + 12.0, icon.top()), egui::pos2(rect.right() - pad, icon.bottom()));
        let mut line = ui.new_child(
            egui::UiBuilder::new().id_salt(("home-install-name", id)).max_rect(title).layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        line.add(egui::Label::new(RichText::new(short).size(16.0).family(theme::semibold()).color(t.ink_strong)).truncate().selectable(false));
        let foot_h = 34.0;
        let foot = Rect::from_min_max(egui::pos2(rect.left() + pad, rect.bottom() - pad - foot_h), rect.max - vec2(pad, pad));
        let words = Rect::from_min_max(egui::pos2(rect.left() + pad, icon.bottom() + 8.0), egui::pos2(rect.right() - pad, foot.top() - 4.0));
        let mut text =
            ui.new_child(egui::UiBuilder::new().id_salt(("home-install-about", id)).max_rect(words).layout(egui::Layout::top_down(egui::Align::Min)));
        let (what, color) = match &failed {
            Some(why) => (why.as_str(), t.warn),
            None => (about(id), t.muted),
        };
        let shown = text.add(egui::Label::new(RichText::new(what).size(12.5).color(color)).truncate().selectable(false));
        if failed.is_some() {
            shown.on_hover_text(what);
        }
        let mut row = ui
            .new_child(egui::UiBuilder::new().id_salt(("home-install", id)).max_rect(foot).layout(egui::Layout::left_to_right(egui::Align::Center)));
        row.spacing_mut().interact_size.y = foot_h;
        row.spacing_mut().item_spacing.x = 8.0;
        let Some(entry) = entry else { return };
        let status = entry.status(self.platform, self.caps.manage_apps);
        let width = foot.width();
        if entry.job.is_some() {
            self.job_actions(&mut row, &entry, id, width - 42.0, width);
            return;
        }
        if entry.paused.is_some() {
            self.home_paused(&mut row, &entry, width);
            return;
        }
        let (left, button) = match status {
            AppStatus::Available => {
                let size = self.backend.download_size(id).filter(|(_, bytes)| *bytes > 0).map(|(_, bytes)| widgets::human_bytes(bytes));
                (size.unwrap_or_default(), Some(if failed.is_some() || entry.ready { tl!("Try again") } else { tl!("Install") }))
            }
            AppStatus::Checking => (tl!("Checking…").to_owned(), None),
            AppStatus::Unavailable if entry.failure().is_some() => (tl!("Can't check right now").to_owned(), Some(tl!("Try again"))),
            _ => (tl!("Not ready to download yet").to_owned(), None),
        };
        row.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(words) = button {
                let label = format!("{words} {name}");
                if widgets::labelled_button(ui, words, &label, Kind::Secondary, 78.0).clicked() {
                    if status == AppStatus::Available {
                        self.home_install(id);
                    } else {
                        self.act_command(Command::CheckForUpdates { force: true });
                    }
                }
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.add(egui::Label::new(RichText::new(left).size(12.5).color(t.muted)).truncate().selectable(false));
            });
        });
    }

    /// Installs in the usual place, in one press: choosing a folder is on the Apps page.
    fn home_install(&mut self, id: &str) {
        self.keep_version_choice(id);
        self.act_command(Command::Install { app: id.to_string() });
    }

    /// A download that stopped: how far it got, and Resume.
    fn home_paused(&mut self, ui: &mut Ui, entry: &crate::model::AppEntry, width: f32) {
        let t = Tokens::get(ui.ctx());
        let Some(p) = entry.paused else { return };
        ui.set_width(width);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::labelled_button(ui, tl!("Resume"), &format!("{} {}", tl!("Resume"), entry.app.name), Kind::Secondary, 78.0).clicked() {
                self.home_install(entry.app.id);
            }
            let far = if p.total > 0 {
                fmt(tl!("{done} of {total}"), &[("done", &widgets::human_bytes(p.done)), ("total", &widgets::human_bytes(p.total))])
            } else {
                widgets::human_bytes(p.done)
            };
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.add(egui::Label::new(RichText::new(far).size(12.5).color(t.muted)).truncate().selectable(false));
            });
        });
    }

    fn new_card(&mut self, ui: &mut Ui, rect: Rect, tool: Tool, host: &mut dyn crate::Host) {
        let id = self.home_app(tool);
        let name = self.home_app_name(tool);
        if !self.start_card(ui, rect, id, name, new_label(tool)) {
            return;
        }
        match tool {
            Tool::Pdf => {
                if let Some(path) = host.pick_file(tl!("Open a PDF"), &["pdf"]) {
                    self.act(UiAction::OpenFile { app: Some(id.to_owned()), path });
                }
            }
            _ => self.act(UiAction::Launch(id.to_owned())),
        }
    }

    /// Which recent files are no longer there, looked at again every few seconds.
    fn missing_files(&mut self, now: f64) -> std::collections::HashSet<String> {
        if now - self.recent_missing.0 >= RECHECK_SECS || now < self.recent_missing.0 {
            let missing = self.settings.recent_files.iter().filter(|f| !Path::new(&f.path).exists()).map(|f| f.path.clone()).collect();
            self.recent_missing = (now, missing);
        }
        self.recent_missing.1.clone()
    }

    /// The files the Suite opened or made, newest first.
    fn recent_files(&mut self, ui: &mut Ui) {
        let t = Tokens::get(ui.ctx());
        let filter_id = ui.scope_id().with("recent-filter");
        let mut filter: Option<Tool> = ui.data(|d| d.get_temp(filter_id)).unwrap_or(None);
        ui.horizontal(|ui| {
            widgets::hud(ui, tl!("Recent files"), t.faint);
            if self.settings.recent_files.is_empty() {
                return;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::button(ui, tl!("Clear list"), Kind::Secondary, 0.0)
                    .on_hover_text(tl!("Forget every file listed here. The files stay where they are."))
                    .clicked()
                {
                    self.settings.recent_files.clear();
                }
                ui.add_space(12.0);
                let names = [
                    (None, tl!("All")),
                    (Some(Tool::Write), "Write"),
                    (Some(Tool::Sheets), "Sheets"),
                    (Some(Tool::Slides), "Slides"),
                    (Some(Tool::Pdf), "PDF"),
                ];
                let cells: Vec<_> = names.iter().map(|(tool, label)| (*tool, widgets::Cell { label, tip: label, count: None })).collect();
                let sizes = vec![vec2(0.0, crate::bar::h(ui)); cells.len()];
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add_space((ui.available_width() - 320.0).max(0.0));
                    widgets::cells_with_focus(ui, &mut filter, &cells, 0.0, false, &sizes);
                });
            });
        });
        ui.data_mut(|d| d.insert_temp(filter_id, filter));
        ui.add_space(10.0);
        if self.settings.recent_files.is_empty() {
            ui.label(RichText::new(tl!("Files you open or convert here will be listed here.")).color(t.muted));
            return;
        }
        let missing = self.missing_files(ui.input(|i| i.time));
        let now = self.backend.now();
        let files: Vec<_> = self.settings.recent_files.iter().filter(|f| filter.is_none_or(|tool| self.home_app(tool) == f.app)).cloned().collect();
        if files.is_empty() {
            ui.label(RichText::new(tl!("No recent files from this app.")).color(t.muted));
        }
        let width = ui.available_width();
        let row_h = 46.0;
        let (head, _) = ui.allocate_exact_size(vec2(width, 28.0), Sense::hover());
        for (text, x) in [(tl!("Name"), 12.0), (tl!("Opened"), width * 0.5), (tl!("Folder"), width * 0.68)] {
            let g = widgets::hud_galley(ui, text, t.table_heading());
            ui.painter().galley(egui::pos2(head.left() + x, head.center().y - g.size().y / 2.0), g, t.table_heading());
        }
        ui.painter().hline(head.x_range(), head.bottom(), Stroke::new(1.0, t.line));
        let mut remove = None;
        for file in files {
            let gone = missing.contains(&file.path);
            let name = file_name(&file.path);
            let (rect, _) = ui.allocate_exact_size(vec2(width, row_h), Sense::hover());
            let when = crate::views::ago_text(file.at, now);
            let folder = folder_text(Path::new(&file.path));
            let spoken = if gone {
                fmt(tl!("{name}, missing, was in {folder}"), &[("name", &name), ("folder", &folder)])
            } else {
                fmt(tl!("{name}, opened {when}, in {folder}"), &[("name", &name), ("when", &when), ("folder", &folder)])
            };
            // The row opens the file; a missing one only says so, with Remove beside it.
            let row =
                ui.interact(rect, ui.scope_id().with(("recent", &file.path)), if gone { Sense::focusable_noninteractive() } else { Sense::click() });
            row.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, !gone, &spoken));
            if row.hovered() && !gone {
                ui.painter().rect_filled(rect, 4.0, t.table_row_hover);
            }
            let painter = ui.painter();
            let icon = Rect::from_center_size(egui::pos2(rect.left() + 20.0, rect.center().y), egui::Vec2::splat(22.0));
            if let Some(image) = crate::icons::app_image(ui.ctx(), &file.app, !gone) {
                image.paint_at(ui, icon);
            }
            let name_w = width * 0.5 - 44.0;
            let name_galley = galley(ui, &name, 14.0, theme::medium(), if gone { t.muted } else { t.ink_strong }, f32::INFINITY);
            let name_galley = if name_galley.size().x > name_w {
                let mut job = egui::text::LayoutJob::simple_singleline(name.clone(), egui::FontId::new(14.0, theme::medium()), t.ink_strong);
                job.wrap = egui::text::TextWrapping::truncate_at_width(name_w);
                ui.painter().layout_job(job)
            } else {
                name_galley
            };
            painter.galley(egui::pos2(icon.right() + 12.0, rect.center().y - name_galley.size().y / 2.0), name_galley, t.ink_strong);
            let small = |text: &str, x: f32, color, max: f32| {
                let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), egui::FontId::proportional(13.0), color);
                job.wrap = egui::text::TextWrapping::truncate_at_width(max);
                let g = ui.painter().layout_job(job);
                ui.painter().galley(egui::pos2(rect.left() + x, rect.center().y - g.size().y / 2.0), g, color);
            };
            small(&when, width * 0.5, t.muted, width * 0.17);
            small(&folder, width * 0.68, t.muted, if gone { width * 0.14 } else { width * 0.3 });
            if gone {
                let slot = Rect::from_min_max(egui::pos2(rect.right() - 190.0, rect.top()), rect.right_bottom());
                let mut actions = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt(("recent-actions", &file.path))
                        .max_rect(slot)
                        .layout(egui::Layout::right_to_left(egui::Align::Center)),
                );
                if widgets::button(&mut actions, tl!("Remove"), Kind::Secondary, 0.0).on_hover_text(tl!("Take it off this list")).clicked() {
                    remove = Some(file.path.clone());
                }
                actions.add_space(8.0);
                widgets::badge(&mut actions, tl!("Missing"), t.warn);
            }
            if row.has_focus() {
                widgets::paint_focus_ring(ui, rect.shrink(1.0), &t);
            }
            if row.clicked() {
                if file.app.is_empty() {
                    // A type none of the apps opens (a picture made from slides): the system's app.
                    self.act(UiAction::OpenFile { app: None, path: file.path.clone() });
                } else if self.is_installed(&file.app) {
                    self.act(UiAction::OpenFile { app: Some(file.app.clone()), path: file.path.clone() });
                } else {
                    let app = self.entry(&file.app).map_or(file.app.as_str(), |e| e.app.name).to_owned();
                    self.toast_from_ui(fmt(tl!("{app} isn't installed on this computer"), &[("app", &app)]), true);
                }
            }
            if row.hovered() {
                row.on_hover_text(&file.path);
            }
            ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, t.line));
        }
        if let Some(path) = remove {
            self.settings.recent_files.retain(|f| f.path != path);
            self.recent_missing.1.remove(&path);
        }
    }

    /// A star on GitHub, or a tip: the two ways to support the apps, which are all free.
    fn support_strip(&mut self, ui: &mut Ui) {
        let t = Tokens::get(ui.ctx());
        egui::Frame::new().fill(t.surface).stroke(Stroke::new(1.0, t.line)).corner_radius(8.0).inner_margin(egui::Margin::symmetric(18, 14)).show(
            ui,
            |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    if let Some(icon) = crate::icons::glyph("star") {
                        ui.add(egui::Image::new(icon).fit_to_exact_size(egui::Vec2::splat(16.0)).tint(t.accent_ink));
                        ui.add_space(6.0);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::button(ui, tl!("Leave a tip"), Kind::Secondary, 0.0).clicked() {
                            widgets::open_external_link(ui.ctx(), TIP_URL);
                        }
                        if widgets::button(ui, tl!("Star on GitHub"), Kind::Secondary, 0.0).clicked() {
                            widgets::open_external_link(ui.ctx(), &format!("https://github.com/{}", gradespace::LAUNCHER_REPO));
                        }
                        ui.add_space(8.0);
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.label(RichText::new(tl!("Support Gradespace")).family(theme::semibold()).color(t.ink_strong));
                            let words = tl!("Every app here is free. A star or a tip helps us keep improving them.");
                            ui.add(egui::Label::new(RichText::new(words).color(t.muted)).truncate());
                        });
                    });
                });
            },
        );
    }

    /// The strip at the foot of the page: drop a file anywhere, or choose one.
    fn drop_strip(&mut self, ui: &mut Ui, host: &mut dyn crate::Host) {
        let t = Tokens::get(ui.ctx());
        egui::Frame::new().fill(t.surface).stroke(Stroke::new(1.0, t.line)).corner_radius(8.0).inner_margin(egui::Margin::symmetric(18, 14)).show(
            ui,
            |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    if let Some(icon) = crate::icons::glyph("download") {
                        ui.add(egui::Image::new(icon).fit_to_exact_size(egui::Vec2::splat(16.0)).tint(t.accent_ink));
                        ui.add_space(6.0);
                    }
                    ui.label(RichText::new(tl!("Drop a file anywhere")).family(theme::semibold()).color(t.ink_strong));
                    ui.label(RichText::new(tl!("to open it or turn it into something else")).color(t.muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::button(ui, tl!("Convert a file…"), Kind::Secondary, 0.0).clicked()
                            && let Some(path) = host.pick_file(tl!("Choose a file to convert"), &[])
                        {
                            self.open_convert(path);
                        }
                        ui.add_space(8.0);
                        for ext in [".xlsx", ".pptx", ".pdf", ".docx"] {
                            egui::Frame::new().fill(t.sunken).corner_radius(4.0).inner_margin(egui::Margin::symmetric(6, 2)).show(ui, |ui| {
                                ui.label(RichText::new(ext).size(12.0).color(t.muted));
                            });
                        }
                    });
                });
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_date_reads_day_month_year() {
        crate::i18n::set_test_lang(crate::i18n::Lang::EN);
        // Midday UTC on 3 December 2026: the same day in every time zone within 11 hours.
        assert_eq!(day_text(1_796_299_200), "3 Dec 2026");
    }

    #[test]
    fn the_folder_is_named_by_its_last_part_and_home_as_a_tilde() {
        let Some(home) = std::env::var_os("HOME").map(std::path::PathBuf::from) else { return };
        assert_eq!(folder_text(&home.join("Documents").join("a.docx")), "Documents");
        assert_eq!(folder_text(&home.join("a.docx")), "~");
        assert_eq!(folder_text(Path::new("/a.docx")), "/");
    }
}
