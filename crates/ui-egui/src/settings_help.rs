//! Settings > Help and privacy: where to get help, what stays on this computer and what goes
//! online, the licences of the open source work inside, and what changed in this version. The
//! same words as the page of that name in the other Gradespace apps. Not part of upstream's
//! interface ([`crate::Surfaces::help`]).

use artcraft_launcher_core::gradespace;
use egui::{RichText, Ui};

use crate::app::{Host, LauncherUi};
use crate::settings_dialog::context_card;
use crate::theme::Tokens;
use crate::widgets::{self, Kind};

/// Where the program came from.
// gs-allow: credits upstream by name, as its licence asks.
const ORIGIN: &str = "Gradespace Suite is based on ArtCraft Launcher by the ArtCraft Team and its contributors.";

fn line(ui: &mut Ui, text: impl Into<String>) {
    let t = Tokens::get(ui.ctx());
    ui.add(egui::Label::new(RichText::new(text).color(t.ink)).wrap());
    ui.add_space(4.0);
}

fn card(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    let t = Tokens::get(ui.ctx());
    crate::boxes::surface(&t).inner_margin(egui::Margin::symmetric(20, 16)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(widgets::heading(title, crate::settings_dialog::scaled(ui, 15.0), t.ink));
        ui.add_space(8.0);
        body(ui);
    });
    ui.add_space(14.0);
}

impl LauncherUi {
    pub(crate) fn settings_help(&mut self, ui: &mut Ui, host: &mut dyn Host) {
        let mut outside = None;
        card(ui, tl!("Get help"), |ui| {
            line(ui, format!("Write to {}. Say what you were doing and what you saw.", gradespace::SUPPORT_EMAIL));
            if widgets::button(ui, tl!("Email support"), Kind::Secondary, 0.0).clicked() {
                outside = Some(format!("mailto:{}", gradespace::SUPPORT_EMAIL));
            }
        });
        card(ui, tl!("Privacy"), |ui| {
            line(ui, tl!("Files you open or convert here stay on this computer. There is no account and no tracking."));
            line(ui, tl!("These are the only things that go online:"));
            line(
                ui,
                tl!("•  While Suite is open it asks GitHub for the newest version of each app and of itself. You can turn this off in Updates."),
            );
            line(ui, tl!("•  Apps you install or update are downloaded from GitHub."));
            line(ui, tl!("•  Links you press open in your browser."));
            line(ui, tl!("GitHub sees your internet address and the version of Suite you have, and nothing about your files."));
        });
        card(ui, tl!("Licences"), |ui| {
            line(ui, ORIGIN);
            line(ui, tl!("It is built on open source work by many people. Their licences are inside this app in full."));
            if let Some(folder) = licences_folder()
                && widgets::button(ui, tl!("Show the licences"), Kind::Secondary, 0.0).clicked()
            {
                outside = Some(folder.to_string());
            }
        });
        card(ui, tl!("What's new"), |ui| {
            line(ui, tl!("The changes in each version are listed on our releases page."));
            if widgets::button(ui, tl!("See what changed"), Kind::Secondary, 0.0).clicked() {
                widgets::open_external_link(ui.ctx(), &format!("https://github.com/{}/releases", gradespace::LAUNCHER_REPO));
            }
        });
        if let Some(target) = outside
            && let Err(error) = host.open_outside(&target)
        {
            log::warn!("couldn't open {target}: {error}");
            let text = match target.strip_prefix("mailto:") {
                Some(address) => format!("Your mail program didn't open. Write to {address}."),
                None => "The licences folder didn't open.".to_owned(),
            };
            self.toast_from_ui(text, true);
        }
    }

    pub(crate) fn settings_help_card(&self, ui: &mut Ui) {
        context_card(ui, gradespace::PRODUCT, 0.0, |ui| {
            line(ui, format!("Version {}", env!("CARGO_PKG_VERSION")));
            line(ui, format!("Early access. Made by {}.", gradespace::COMPANY));
        });
    }
}

/// The `Licences` folder packed inside the app (`scripts/gs-licences.py`), when this is a packed
/// copy: `Contents/Resources/Licences` in a Mac app, `Licences` beside the program elsewhere.
#[cfg(not(target_arch = "wasm32"))]
fn licences_folder() -> Option<&'static str> {
    static FOLDER: std::sync::LazyLock<Option<String>> = std::sync::LazyLock::new(|| {
        let program = std::env::current_exe().ok()?;
        let beside = program.parent()?;
        [beside.parent().map(|contents| contents.join("Resources/Licences")), Some(beside.join("Licences"))]
            .into_iter()
            .flatten()
            .find(|p| p.is_dir())
            .map(|p| p.to_string_lossy().into_owned())
    });
    FOLDER.as_deref()
}

#[cfg(target_arch = "wasm32")]
fn licences_folder() -> Option<&'static str> {
    None
}
