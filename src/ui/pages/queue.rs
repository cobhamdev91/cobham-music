//! Queue page: rich track rows, context header, multi-select removal, and autoplay switch.

use std::collections::BTreeSet;

use egui::{Align, Color32, CornerRadius, Layout, RichText, Sense, Ui, vec2};
use egui_phosphor::regular;

use crate::api::Item;
use crate::i18n::{Locale, Text, format_queue_title, tr};
use crate::ui::theme::{
    ACCENT, ACTIVE, DIM, HOVER, MUTED, ROW_RADIUS, TEXT, bold_text, semibold_text,
};
use crate::ui::widgets::{equalizer_bars, icon_button, pill_button, thumb};

pub struct QueueProps<'a> {
    pub context_title: &'a str,
    pub items: &'a [Item],
    pub current_index: Option<usize>,
    pub playing: bool,
    pub autoplay: bool,
    pub selecting: &'a mut bool,
    pub selected: &'a mut BTreeSet<usize>,
    pub locale: Locale,
}

pub enum QueueAction {
    Clear,
    Jump(usize),
    Remove(usize),
    RemoveBatch(Vec<usize>),
    MoveUp(usize),
    MoveDown(usize),
    SetAutoplay(bool),
}

pub fn show(ui: &mut Ui, props: QueueProps<'_>) -> Option<QueueAction> {
    let mut out = None;
    let locale = props.locale;

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(bold_text(
                format_queue_title(locale, props.items.len()),
                22.0,
                TEXT,
            ));
            if !props.context_title.is_empty() {
                ui.label(
                    RichText::new(format!(
                        "{}: {}",
                        tr(locale, Text::PlayingFromLabel),
                        props.context_title
                    ))
                    .size(12.5)
                    .color(MUTED),
                );
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if !props.items.is_empty() {
                if *props.selecting {
                    if pill_button(ui, tr(locale, Text::DoneBtn), None, false).clicked() {
                        *props.selecting = false;
                        props.selected.clear();
                    }
                    if !props.selected.is_empty() {
                        ui.add_space(6.0);
                        let lbl = format!(
                            "{} ({})",
                            tr(locale, Text::RemoveSelectedBtn),
                            props.selected.len()
                        );
                        if pill_button(ui, &lbl, Some(regular::TRASH), true).clicked() {
                            let rows: Vec<usize> = props.selected.iter().copied().collect();
                            props.selected.clear();
                            *props.selecting = false;
                            out = Some(QueueAction::RemoveBatch(rows));
                        }
                    }
                } else {
                    if pill_button(ui, tr(locale, Text::ClearQueue), None, false).clicked() {
                        out = Some(QueueAction::Clear);
                    }
                    ui.add_space(6.0);
                    if pill_button(
                        ui,
                        tr(locale, Text::SelectModeBtn),
                        Some(regular::CHECK_SQUARE),
                        false,
                    )
                    .clicked()
                    {
                        *props.selecting = true;
                        props.selected.clear();
                    }
                }
                ui.add_space(10.0);
            }
            let mut auto = props.autoplay;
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
    if props.items.is_empty() {
        *props.selecting = false;
        props.selected.clear();
        ui.label(RichText::new(tr(locale, Text::QueueEmpty)).color(DIM));
        return out;
    }

    let len = props.items.len();
    let time_secs = ui.ctx().input(|i| i.time);
    egui::ScrollArea::vertical()
        .id_salt("queue_list")
        .auto_shrink(false)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for (i, it) in props.items.iter().enumerate() {
                let active = Some(i) == props.current_index;
                let (rect, resp) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::click());
                if !ui.is_rect_visible(rect) {
                    continue;
                }
                let hovered = resp.hovered() || ui.rect_contains_pointer(rect);
                let is_picked = *props.selecting && props.selected.contains(&i);
                let bg = if active || is_picked {
                    ACTIVE
                } else if hovered {
                    HOVER
                } else {
                    Color32::TRANSPARENT
                };
                ui.painter()
                    .rect_filled(rect, CornerRadius::same(ROW_RADIUS), bg);

                if resp.clicked() {
                    if *props.selecting {
                        if !props.selected.remove(&i) {
                            props.selected.insert(i);
                        }
                    } else {
                        out = Some(QueueAction::Jump(i));
                    }
                }

                let inner = rect.shrink2(vec2(10.0, 5.0));
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(inner)
                        .layout(Layout::left_to_right(Align::Center)),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        if *props.selecting {
                            let mut checked = is_picked;
                            if ui.checkbox(&mut checked, "").changed() {
                                if checked {
                                    props.selected.insert(i);
                                } else {
                                    props.selected.remove(&i);
                                }
                            }
                        }
                        let art_rect = thumb(ui, &it.thumbnail, 42.0, false);
                        if active {
                            ui.painter().rect_filled(
                                art_rect,
                                CornerRadius::same(5),
                                Color32::from_black_alpha(140),
                            );
                            equalizer_bars(
                                ui.painter(),
                                art_rect.shrink(10.0),
                                time_secs,
                                props.playing,
                                ACCENT,
                            );
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            if !*props.selecting && hovered {
                                if icon_button(
                                    ui,
                                    regular::X,
                                    tr(locale, Text::RemoveTip),
                                    15.0,
                                    DIM,
                                    false,
                                )
                                .clicked()
                                {
                                    out = Some(QueueAction::Remove(i));
                                }
                                if i + 1 < len
                                    && icon_button(ui, regular::CARET_DOWN, "↓", 14.0, DIM, false)
                                        .clicked()
                                {
                                    out = Some(QueueAction::MoveDown(i));
                                }
                                if i > 0
                                    && icon_button(ui, regular::CARET_UP, "↑", 14.0, DIM, false)
                                        .clicked()
                                {
                                    out = Some(QueueAction::MoveUp(i));
                                }
                            }
                            if !it.duration.is_empty() {
                                ui.add_space(6.0);
                                ui.label(RichText::new(&it.duration).color(DIM).size(12.5));
                            }
                            ui.add_space(6.0);
                            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                let title_col = if active { ACCENT } else { TEXT };
                                ui.add(
                                    egui::Label::new(semibold_text(&it.title, 13.5, title_col))
                                        .truncate()
                                        .selectable(false),
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&it.artists).color(DIM).size(12.0),
                                    )
                                    .truncate()
                                    .selectable(false),
                                );
                            });
                        });
                    },
                );
            }
        });
    out
}
