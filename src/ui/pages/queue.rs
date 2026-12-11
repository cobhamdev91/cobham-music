//! Queue page: displays the full upcoming playback queue and autoplay switch.

use egui::{Align, Layout, RichText, Ui};

use crate::api::Item;
use crate::i18n::{Locale, Text, format_queue_title, tr};
use crate::ui::theme::{DIM, TEXT, bold_text};
use crate::ui::widgets::pill_button;

pub enum QueueAction {
    Clear,
    Jump(usize),
    Remove(usize),
    MoveUp(usize),
    MoveDown(usize),
    SetAutoplay(bool),
}

pub fn show(
    ui: &mut Ui,
    items: &[Item],
    current_index: Option<usize>,
    autoplay: bool,
    locale: Locale,
) -> Option<QueueAction> {
    let mut out = None;
    ui.horizontal(|ui| {
        ui.label(bold_text(
            format_queue_title(locale, items.len()),
            22.0,
            TEXT,
        ));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if !items.is_empty()
                && pill_button(ui, tr(locale, Text::ClearQueue), None, false).clicked()
            {
                out = Some(QueueAction::Clear);
            }
            ui.add_space(10.0);
            let mut auto = autoplay;
            if ui
                .checkbox(
                    &mut auto,
                    RichText::new(tr(locale, Text::Autoplay))
                        .color(DIM)
                        .size(13.0),
                )
                .on_hover_text(tr(locale, Text::AutoplayTip))
                .changed()
            {
                out = Some(QueueAction::SetAutoplay(auto));
            }
        });
    });
    ui.add_space(12.0);
    if items.is_empty() {
        ui.label(RichText::new(tr(locale, Text::QueueEmpty)).color(DIM));
        return out;
    }
    let len = items.len();
    egui::ScrollArea::vertical()
        .id_salt("queue_list")
        .auto_shrink(false)
        .show(ui, |ui| {
            for (i, it) in items.iter().enumerate() {
                let active = Some(i) == current_index;
                ui.horizontal(|ui| {
                    if i > 0 && ui.small_button("↑").clicked() {
                        out = Some(QueueAction::MoveUp(i));
                    }
                    if i + 1 < len && ui.small_button("↓").clicked() {
                        out = Some(QueueAction::MoveDown(i));
                    }
                    let label_col = if active {
                        crate::ui::theme::ACCENT
                    } else {
                        TEXT
                    };
                    let title = if it.artists.is_empty() {
                        it.title.clone()
                    } else {
                        format!("{} — {}", it.title, it.artists)
                    };
                    if ui
                        .add(
                            egui::Label::new(RichText::new(title).color(label_col).size(13.5))
                                .truncate()
                                .sense(egui::Sense::click()),
                        )
                        .clicked()
                    {
                        out = Some(QueueAction::Jump(i));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("×").clicked() {
                            out = Some(QueueAction::Remove(i));
                        }
                        if !it.duration.is_empty() {
                            ui.label(RichText::new(&it.duration).color(DIM).size(12.0));
                        }
                    });
                });
            }
        });
    out
}
