//! Home and Explore feed pages: mood chips, song shelves and album/playlist carousels.

use egui::{Align, Layout, RichText, Ui};
use egui_phosphor::{fill, regular};

use crate::api::{Feed, ShelfStyle};
use crate::i18n::{Locale, Text, tr};
use crate::ui::theme::{DIM, ERROR, TEXT};
use crate::ui::widgets::{
    RowAction, card_frame, chip, icon_button, item_row, media_card, pill_button,
};

/// Props required to render a Home or Explore feed.
pub struct FeedProps<'a> {
    pub title: &'a str,
    pub feed: &'a Feed,
    pub loading: bool,
    pub error: Option<&'a str>,
    pub signed_in: bool,
    pub show_sign_in_banner: bool,
    pub current_video_id: Option<&'a str>,
    pub locale: Locale,
}

/// Actions emitted by user interactions on a feed page.
pub enum FeedAction {
    Refresh,
    SelectMood(Option<String>),
    OpenSignIn,
    Shelf { shelf: usize, action: RowAction },
}

pub fn show(ui: &mut Ui, props: FeedProps<'_>) -> Option<FeedAction> {
    let mut out = None;
    let locale = props.locale;

    ui.horizontal(|ui| {
        ui.heading(RichText::new(props.title).strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button(
                ui,
                regular::ARROW_CLOCKWISE,
                tr(locale, Text::RefreshTip),
                18.0,
                DIM,
                false,
            )
            .clicked()
            {
                out = Some(FeedAction::Refresh);
            }
        });
    });
    ui.add_space(8.0);

    if !props.feed.chips.is_empty() {
        egui::ScrollArea::horizontal()
            .id_salt("mood_chips")
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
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
        ui.add_space(10.0);
    }

    if props.loading && props.feed.shelves.is_empty() {
        ui.centered_and_justified(|ui| ui.add(egui::Spinner::new().size(30.0)));
        return out;
    }
    if let Some(err) = props.error {
        ui.colored_label(ERROR, err);
        return out;
    }

    egui::ScrollArea::vertical()
        .id_salt(props.title)
        .auto_shrink(false)
        .show(ui, |ui| {
            if props.show_sign_in_banner && !props.signed_in {
                card_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let text_w = (ui.available_width() - 126.0).max(140.0);
                        ui.vertical(|ui| {
                            ui.set_max_width(text_w);
                            ui.label(
                                RichText::new(tr(locale, Text::SignInBannerTitle))
                                    .strong()
                                    .size(14.5)
                                    .color(TEXT),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(tr(locale, Text::SignInBannerDesc))
                                        .size(12.5)
                                        .color(DIM),
                                )
                                .wrap(),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if pill_button(
                                ui,
                                tr(locale, Text::SignInButton),
                                Some(regular::SIGN_IN),
                                true,
                            )
                            .clicked()
                            {
                                out = Some(FeedAction::OpenSignIn);
                            }
                        });
                    });
                });
                ui.add_space(14.0);
            }

            if props.feed.shelves.is_empty() {
                ui.label(RichText::new(tr(locale, Text::NothingHere)).color(DIM));
                return;
            }

            for (s_idx, shelf) in props.feed.shelves.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&shelf.title).size(18.5).strong().color(TEXT));
                    if shelf.style == ShelfStyle::Songs {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if pill_button(ui, tr(locale, Text::PlayAll), Some(fill::PLAY), true)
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
                ui.add_space(8.0);

                match shelf.style {
                    ShelfStyle::Songs => {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        // Show up to 10 tracks inline per shelf to keep Home scannable.
                        for (i, it) in shelf.items.iter().take(10).enumerate() {
                            let cur = it.playable()
                                && Some(it.video_id.as_str()) == props.current_video_id;
                            if let Some(a) = item_row(ui, i, it, cur, false, locale) {
                                out = Some(FeedAction::Shelf {
                                    shelf: s_idx,
                                    action: a,
                                });
                            }
                        }
                    }
                    ShelfStyle::Cards => {
                        egui::ScrollArea::horizontal()
                            .id_salt(("shelf_cards", props.title, s_idx))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 12.0;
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
                ui.add_space(20.0);
            }
        });

    out
}
