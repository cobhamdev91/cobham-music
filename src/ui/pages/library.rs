//! Library hub page: Liked songs, Saved albums, Subscribed artists, and Listening history.

use egui::{Align, CornerRadius, Layout, RichText, Ui, vec2};
use egui_phosphor::{fill, regular};

use crate::api::Item;
use crate::i18n::{Locale, Text, tr};
use crate::ui::theme::{CARD, DIM, ERROR, TEXT, bold_text, hairline_stroke};
use crate::ui::widgets::{RowAction, chip, item_row, media_card, pill_button};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum LibraryTab {
    #[default]
    Liked,
    Albums,
    Artists,
    History,
}

pub struct LibraryProps<'a> {
    pub active_tab: LibraryTab,
    pub signed_in: bool,
    pub items: &'a [Item],
    pub loading: bool,
    pub error: Option<&'a str>,
    pub filter_query: &'a mut String,
    pub current_video_id: Option<&'a str>,
    pub locale: Locale,
}

pub enum LibraryAction {
    SelectTab(LibraryTab),
    OpenSignIn,
    PlayAll(Vec<Item>),
    DownloadAll(Vec<Item>),
    OpenItem(Item),
    OpenArtist(Item),
    PlayNext(Item),
    Enqueue(Item),
    Download(Item),
}

pub fn show(ui: &mut Ui, props: LibraryProps<'_>) -> Option<LibraryAction> {
    let locale = props.locale;
    let mut action = None;

    ui.horizontal(|ui| {
        ui.label(bold_text(tr(locale, Text::NavLibrary), 22.0, TEXT));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let playable: Vec<Item> = props
                .items
                .iter()
                .filter(|it| it.playable())
                .cloned()
                .collect();
            if !playable.is_empty() {
                if pill_button(ui, tr(locale, Text::PlayAll), Some(fill::PLAY), true).clicked() {
                    action = Some(LibraryAction::PlayAll(playable.clone()));
                }
                ui.add_space(6.0);
                if pill_button(
                    ui,
                    tr(locale, Text::DownloadAllBtn),
                    Some(regular::DOWNLOAD_SIMPLE),
                    false,
                )
                .clicked()
                {
                    action = Some(LibraryAction::DownloadAll(playable));
                }
            }
        });
    });
    ui.add_space(10.0);

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for (tab, label) in [
            (LibraryTab::Liked, tr(locale, Text::NavLiked)),
            (LibraryTab::Albums, tr(locale, Text::TabAlbums)),
            (LibraryTab::Artists, tr(locale, Text::TabArtists)),
            (LibraryTab::History, tr(locale, Text::TabHistory)),
        ] {
            if chip(ui, label, props.active_tab == tab).clicked() && props.active_tab != tab {
                action = Some(LibraryAction::SelectTab(tab));
            }
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            egui::Frame::new()
                .fill(CARD)
                .stroke(hairline_stroke())
                .corner_radius(CornerRadius::same(14))
                .inner_margin(egui::Margin::symmetric(10, 4))
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(props.filter_query)
                            .desired_width(170.0)
                            .frame(false)
                            .hint_text(tr(locale, Text::FilterInListHint)),
                    );
                });
        });
    });
    ui.add_space(12.0);

    if !props.signed_in {
        ui.vertical_centered(|ui| {
            ui.add_space(40.0);
            ui.label(
                RichText::new(tr(locale, Text::SignInToSeePlaylists))
                    .size(14.0)
                    .color(DIM),
            );
            ui.add_space(12.0);
            if pill_button(
                ui,
                tr(locale, Text::SignInButton),
                Some(regular::USER_CIRCLE),
                true,
            )
            .clicked()
            {
                action = Some(LibraryAction::OpenSignIn);
            }
        });
        return action;
    }

    if props.loading && props.items.is_empty() {
        ui.centered_and_justified(|ui| ui.add(egui::Spinner::new().size(28.0)));
        return action;
    }
    if let Some(err) = props.error {
        ui.colored_label(ERROR, err);
        return action;
    }

    let q = props.filter_query.trim().to_ascii_lowercase();
    let filtered: Vec<&Item> = props
        .items
        .iter()
        .filter(|it| {
            q.is_empty()
                || it.title.to_ascii_lowercase().contains(&q)
                || it.artists.to_ascii_lowercase().contains(&q)
                || it.album.to_ascii_lowercase().contains(&q)
        })
        .collect();

    if filtered.is_empty() {
        ui.label(RichText::new(tr(locale, Text::NothingHere)).color(DIM));
        return action;
    }

    if matches!(props.active_tab, LibraryTab::Albums | LibraryTab::Artists) {
        egui::ScrollArea::vertical()
            .id_salt(("library_grid", props.active_tab as u8))
            .auto_shrink(false)
            .show(ui, |ui| {
                let avail_w = ui.available_width();
                let card_w = 156.0;
                let gap = 16.0;
                let cols = ((avail_w + gap) / (card_w + gap)).floor().max(1.0) as usize;
                for chunk in filtered.chunks(cols) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = vec2(gap, 16.0);
                        for it in chunk {
                            if media_card(ui, it, false).clicked() {
                                action = Some(LibraryAction::OpenItem((*it).clone()));
                            }
                        }
                    });
                    ui.add_space(16.0);
                }
            });
        return action;
    }

    egui::ScrollArea::vertical()
        .id_salt(("library_list", props.active_tab as u8))
        .auto_shrink(false)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for (i, it) in filtered.iter().enumerate() {
                let cur = it.playable() && Some(it.video_id.as_str()) == props.current_video_id;
                if let Some(act) = item_row(ui, i, it, cur, false, locale) {
                    match act {
                        RowAction::Open(_) => action = Some(LibraryAction::OpenItem((*it).clone())),
                        RowAction::OpenArtist(_) => {
                            action = Some(LibraryAction::OpenArtist((*it).clone()));
                        }
                        RowAction::PlayNext(_) => {
                            action = Some(LibraryAction::PlayNext((*it).clone()));
                        }
                        RowAction::Enqueue(_) => {
                            action = Some(LibraryAction::Enqueue((*it).clone()));
                        }
                        RowAction::Download(_) => {
                            action = Some(LibraryAction::Download((*it).clone()));
                        }
                        RowAction::PlayAll | RowAction::DownloadAll | RowAction::Remove(_) => {}
                    }
                }
            }
        });

    action
}
