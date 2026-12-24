//! Gradespace's two sides ([`crate::Surfaces::sides`]): the office apps and the creative apps.
//! The Apps page lists one side at a time.
//!
//! Its text is English only for now: a missing translation shows in English (AGENTS rule 16).

use artcraft_launcher_core::gradespace::Side;
use egui::{Ui, vec2};

use crate::app::LauncherUi;
use crate::widgets;

impl LauncherUi {
    /// The Apps page's Productivity and Creativity tabs.
    pub(crate) fn side_tabs(&mut self, ui: &mut Ui) {
        let options = [(Side::Productivity, tl!("Productivity")), (Side::Creativity, tl!("Creativity"))];
        let cells = options.map(|(side, label)| (side, widgets::Cell { label, tip: label, count: None }));
        let sizes = if ui.available_width() >= 680.0 { [136.0, 120.0] } else { [0.0; 2] }.map(|width| vec2(width, crate::bar::h(ui)));
        widgets::cells_with_focus(ui, &mut self.side, &cells, 0.0, false, &sizes);
    }
}
