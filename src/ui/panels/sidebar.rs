//! Left navigation sidebar.

use egui::{Align, Layout, RichText, Ui};
use egui_phosphor::{fill, regular};

use crate::i18n::{Locale, Text, format_queue_title, tr};
use crate::ui::theme::{ACCENT, DIM};
use crate::ui::widgets::{icon_text, nav_item};

/// Top-level navigation destinations.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    Search,
    Liked,
    Queue,
    Settings,
}

pub fn show(
    ui: &mut Ui,
    active: Nav,
    in_subpage: bool,
    queue_len: usize,
    locale: Locale,
) -> Option<Nav> {
    let mut picked = None;
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        ui.label(icon_text(fill::MUSIC_NOTES, 22.0, ACCENT, true));
        ui.add_space(4.0);
        ui.label(
            RichText::new(tr(locale, Text::AppTitle))
                .size(18.0)
                .strong(),
        );
    });
    ui.add_space(18.0);

    let queue_label = if queue_len > 0 {
        format_queue_title(locale, queue_len)
    } else {
        tr(locale, Text::NavQueue).to_owned()
    };

    let entries = [
        (
            Nav::Search,
            regular::MAGNIFYING_GLASS,
            tr(locale, Text::NavSearch).to_owned(),
        ),
        (
            Nav::Liked,
            regular::HEART,
            tr(locale, Text::NavLiked).to_owned(),
        ),
        (Nav::Queue, regular::QUEUE, queue_label),
        (
            Nav::Settings,
            regular::GEAR,
            tr(locale, Text::NavSettings).to_owned(),
        ),
    ];
    for (nav, glyph, label) in entries {
        let is_active = active == nav && !in_subpage;
        if nav_item(ui, glyph, &label, is_active).clicked() {
            picked = Some(nav);
        }
    }

    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
        ui.add_space(6.0);
        ui.label(
            RichText::new(tr(locale, Text::ShortcutsHint))
                .size(11.5)
                .color(DIM),
        );
    });
    picked
}
