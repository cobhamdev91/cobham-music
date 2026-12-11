//! Queue page: displays the full upcoming playback queue.

use egui::{Align, Layout, RichText, Ui};

use crate::api::Item;
use crate::i18n::{Locale, Text, format_queue_title, tr};
use crate::ui::theme::DIM;
use crate::ui::widgets::{RowAction, item_list, pill_button};

pub enum QueueAction {
    Clear,
    Jump(usize),
    Remove(usize),
}

pub fn show(
    ui: &mut Ui,
    items: &[Item],
    current_index: Option<usize>,
    locale: Locale,
) -> Option<QueueAction> {
    let mut out = None;
    ui.horizontal(|ui| {
        ui.heading(RichText::new(format_queue_title(locale, items.len())).strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if !items.is_empty()
                && pill_button(ui, tr(locale, Text::ClearQueue), None, false).clicked()
            {
                out = Some(QueueAction::Clear);
            }
        });
    });
    ui.add_space(10.0);
    if items.is_empty() {
        ui.label(RichText::new(tr(locale, Text::QueueEmpty)).color(DIM));
        return out;
    }
    match item_list(ui, items, |i, _| Some(i) == current_index, true, locale) {
        Some(RowAction::Open(i)) => Some(QueueAction::Jump(i)),
        Some(RowAction::Remove(i)) => Some(QueueAction::Remove(i)),
        _ => out,
    }
}
