//! Gradespace's two sides ([`crate::Surfaces::sides`]): the office apps and the creative apps.
//! The Apps page lists one side at a time, and an app that is announced but not published yet
//! ([`artcraft_launcher_core::gradespace::COMING`]) is shown as a card that says so.
//!
//! Its text is English only for now: a missing translation shows in English (AGENTS rule 16).

use artcraft_launcher_core::gradespace::{COMING, ComingApp, Side, side};
use egui::{Color32, Rect, Sense, Stroke, Ui, vec2};

use crate::app::LauncherUi;
use crate::theme::{self, Tokens};
use crate::widgets;

/// What a coming app's card says under its name.
pub(crate) fn coming_soon() -> &'static str {
    tl!("Coming soon")
}

/// The stand-in for a coming app's icon: a rounded tile in its colour with a camera on it.
fn stand_in(ui: &Ui, rect: Rect, app: &ComingApp) {
    let [r, g, b] = app.color;
    let painter = ui.painter();
    painter.rect_filled(rect, rect.width() * 0.22, Color32::from_rgb(r, g, b));
    let u = rect.width() / 24.0;
    let at = |x: f32, y: f32| rect.min + vec2(x * u, y * u);
    let stroke = Stroke::new(1.6 * u.max(0.6), Color32::WHITE);
    let body = Rect::from_min_max(at(5.0, 8.0), at(15.0, 16.0));
    painter.rect(body, 1.5 * u, Color32::from_white_alpha(76), stroke, egui::StrokeKind::Middle);
    painter.add(egui::Shape::closed_line(vec![at(15.0, 11.0), at(19.5, 8.8), at(19.5, 15.2), at(15.0, 13.0)], stroke));
}

/// One coming app as a card in `rect`: the stand-in icon, `title`, `detail` and "Coming soon".
/// It can be reached by keyboard, so the reason is heard, and does nothing.
pub(crate) fn coming_card(ui: &mut Ui, rect: Rect, app: &ComingApp, title: &str, detail: &str) {
    let t = Tokens::get(ui.ctx());
    let response = ui.interact(rect, ui.scope_id().with(("coming", app.id, title)), Sense::focusable_noninteractive());
    let spoken = format!("{title}, {detail}, {}", coming_soon());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, false, &spoken));
    ui.painter().rect(rect, 8.0, t.surface, Stroke::new(1.0, t.line), egui::StrokeKind::Inside);
    let pad = 16.0;
    let icon = Rect::from_min_size(rect.min + vec2(pad, pad), egui::Vec2::splat(36.0));
    stand_in(ui, icon, app);
    let text_w = rect.width() - pad * 2.0;
    let title_galley = crate::home::galley(ui, title, 15.0, theme::semibold(), t.muted, text_w);
    let title_pos = egui::pos2(rect.left() + pad, icon.bottom() + 12.0);
    let title_h = title_galley.size().y;
    ui.painter().galley(title_pos, title_galley, t.muted);
    let sub = crate::home::galley(ui, detail, 12.5, egui::FontFamily::Proportional, t.muted, text_w);
    ui.painter().galley(title_pos + vec2(0.0, title_h + 3.0), sub, t.muted);
    // The badge sits at the card's top right, level with the icon.
    let width = widgets::badge_width(ui, coming_soon());
    let badge = Rect::from_min_size(egui::pos2(rect.right() - pad - width, rect.top() + pad), vec2(width, 20.0));
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(("coming-badge", app.id, title)).max_rect(badge));
    widgets::badge(&mut child, coming_soon(), t.warn);
    if response.has_focus() {
        widgets::paint_focus_ring(ui, rect, &t);
    }
}

impl LauncherUi {
    /// The coming apps of the side the Apps page lists: none while a search or a filter narrows
    /// the list, since they are not apps a search can find or a filter can hold.
    pub(crate) fn coming_here(&self) -> Vec<&'static ComingApp> {
        if !self.surfaces.sides || !self.search.is_empty() || self.settings.filter != crate::settings::Filter::All {
            return Vec::new();
        }
        COMING.iter().filter(|app| side(app.id) == self.side).collect()
    }

    /// The coming apps as a row of cards, under a line that says what they are.
    pub(crate) fn coming_cards(&mut self, ui: &mut Ui, coming: &[&'static ComingApp]) {
        if coming.is_empty() {
            return;
        }
        let t = Tokens::get(ui.ctx());
        ui.add_space(8.0);
        widgets::hud(ui, tl!("On the way"), t.faint);
        ui.add_space(12.0);
        let gap = 16.0;
        let width = ui.available_width();
        let cols = if width >= 720.0 { 4 } else { 2 };
        let card_w = (width - gap * (cols as f32 - 1.0)) / cols as f32;
        let card_h = 118.0;
        let rows = coming.len().div_ceil(cols);
        let (area, _) = ui.allocate_exact_size(vec2(width, rows as f32 * card_h + (rows as f32 - 1.0) * gap), Sense::hover());
        for (at, app) in coming.iter().enumerate() {
            let min = area.min + vec2((at % cols) as f32 * (card_w + gap), (at / cols) as f32 * (card_h + gap));
            coming_card(ui, Rect::from_min_size(min, vec2(card_w, card_h)), app, app.name, app.tagline);
        }
    }

    /// The Apps page's Productivity and Creativity tabs.
    pub(crate) fn side_tabs(&mut self, ui: &mut Ui) {
        let options = [(Side::Productivity, tl!("Productivity")), (Side::Creativity, tl!("Creativity"))];
        let cells = options.map(|(side, label)| (side, widgets::Cell { label, tip: label, count: None }));
        let sizes = if ui.available_width() >= 680.0 { [136.0, 120.0] } else { [0.0; 2] }.map(|width| vec2(width, crate::bar::h(ui)));
        widgets::cells_with_focus(ui, &mut self.side, &cells, 0.0, false, &sizes);
    }
}
