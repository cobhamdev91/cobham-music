//! Home and Explore feed pages: mood chips, 4-row Quick Picks grid and borderless cover carousels.

use egui::{Align, Layout, RichText, Ui};
use egui_phosphor::fill;

use crate::api::{Feed, ShelfStyle};
use crate::i18n::{Locale, Text, tr};
use crate::ui::theme::{DIM, ERROR, TEXT, bold_text};
use crate::ui::widgets::{RowAction, chip, media_card, pill_button, quick_pick_cell};

/// Props required to render a Home or Explore feed.
pub struct FeedProps<'a> {
    pub id: &'a str,
    pub feed: &'a Feed,
    pub loading: bool,
    pub error: Option<&'a str>,
    pub current_video_id: Option<&'a str>,
    pub locale: Locale,
}

/// Actions emitted by user interactions on a feed page.
pub enum FeedAction {
    SelectMood(Option<String>),
    Shelf { shelf: usize, action: RowAction },
}

pub fn show(ui: &mut Ui, props: FeedProps<'_>) -> Option<FeedAction> {
    let mut out = None;
    let locale = props.locale;

    if !props.feed.chips.is_empty() {
        egui::ScrollArea::horizontal()
            .id_salt((props.id, "mood_chips"))
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for c in &props.feed.chips {
                        if chip(ui, &c.title, c.selected).clicked() {
                            let next = if c.selected {
                                None
                            } else {
                                Some(c.params.clone())
                            };
                            out = Some(FeedAction::SelectMood(next));
                        }
                    }
                });
            });
        ui.add_space(16.0);
    }

    if props.loading && props.feed.shelves.is_empty() {
        ui.centered_and_justified(|ui| ui.add(egui::Spinner::new().size(28.0)));
        return out;
    }
    if let Some(err) = props.error {
        ui.colored_label(ERROR, err);
        return out;
    }

    egui::ScrollArea::vertical()
        .id_salt(props.id)
        .auto_shrink(false)
        .show(ui, |ui| {
            if props.feed.shelves.is_empty() {
                ui.label(RichText::new(tr(locale, Text::NothingHere)).color(DIM));
                return;
            }

            for (s_idx, shelf) in props.feed.shelves.iter().enumerate() {
                ui.horizontal(|ui| {
                    let title_max = if shelf.style == ShelfStyle::Songs {
                        (ui.available_width() - 116.0).max(120.0)
                    } else {
                        ui.available_width()
                    };
                    ui.allocate_ui_with_layout(
                        egui::vec2(title_max, 28.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.set_max_width(title_max);
                            ui.add(
                                egui::Label::new(bold_text(&shelf.title, 20.0, TEXT)).truncate(),
                            );
                        },
                    );
                    if shelf.style == ShelfStyle::Songs {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if pill_button(ui, tr(locale, Text::PlayAll), Some(fill::PLAY), false)
                                .clicked()
                            {
                                out = Some(FeedAction::Shelf {
                                    shelf: s_idx,
                                    action: RowAction::PlayAll,
                                });
                            }
                        });
                    }
                });
                ui.add_space(10.0);

                match shelf.style {
                    ShelfStyle::Songs => {
                        // 4-row multi-column Quick Picks grid (matches YouTube Music / ytm-rs).
                        let avail_w = ui.available_width();
                        let cols = if avail_w >= 860.0 {
                            3
                        } else if avail_w >= 540.0 {
                            2
                        } else {
                            1
                        };
                        let rows_per_col = 4usize;
                        let col_gap = 14.0;
                        let col_w =
                            ((avail_w - col_gap * (cols as f32 - 1.0)) / cols as f32).max(180.0);
                        let visible = (cols * rows_per_col).min(shelf.items.len());

                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = col_gap;
                            for col in 0..cols {
                                let start = col * rows_per_col;
                                if start >= visible {
                                    break;
                                }
                                let end = (start + rows_per_col).min(visible);
                                ui.vertical(|ui| {
                                    ui.set_width(col_w);
                                    ui.spacing_mut().item_spacing.y = 4.0;
                                    for (i, it) in
                                        shelf.items.iter().enumerate().take(end).skip(start)
                                    {
                                        let cur = it.playable()
                                            && Some(it.video_id.as_str()) == props.current_video_id;
                                        if let Some(a) =
                                            quick_pick_cell(ui, i, col_w, it, cur, locale)
                                        {
                                            out = Some(FeedAction::Shelf {
                                                shelf: s_idx,
                                                action: a,
                                            });
                                        }
                                    }
                                });
                            }
                        });
                    }
                    ShelfStyle::Cards => {
                        egui::ScrollArea::horizontal()
                            .id_salt(("shelf_cards", props.id, s_idx))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 16.0;
                                    for (i, it) in shelf.items.iter().enumerate() {
                                        let active = it.playable()
                                            && Some(it.video_id.as_str()) == props.current_video_id;
                                        if media_card(ui, it, active).clicked() {
                                            out = Some(FeedAction::Shelf {
                                                shelf: s_idx,
                                                action: RowAction::Open(i),
                                            });
                                        }
                                    }
                                });
                            });
                    }
                }
                ui.add_space(24.0);
            }
        });

    out
}
