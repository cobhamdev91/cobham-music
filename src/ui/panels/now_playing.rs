//! Spotify-style "Now playing" right panel with Now playing, Up next and Lyrics tabs.

use egui::{Align, CornerRadius, Layout, RichText, Sense, Stroke, Ui, vec2};
use egui_phosphor::{fill, regular};

use crate::api::{ArtistInfo, Item, Lyrics};
use crate::i18n::{Locale, Text, tr};
use crate::ui::theme::{
    ACCENT, ACTIVE, CARD, DIM, HOVER, MUTED, SURFACE, TEXT, bold_text, hairline_stroke,
    semibold_text,
};
use crate::ui::widgets::{banner_image, card_frame, icon_button, pill_button, thumb};

/// Active tab inside the right panel.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum RightTab {
    #[default]
    NowPlaying,
    UpNext,
    Lyrics,
}

pub struct NowPlayingProps<'a> {
    pub tab: &'a mut RightTab,
    pub context_title: &'a str,
    pub current: Option<&'a Item>,
    pub queue: &'a [Item],
    pub current_index: Option<usize>,
    pub upcoming: &'a [Item],
    pub artist: Option<&'a ArtistInfo>,
    pub lyrics: Option<&'a Lyrics>,
    pub details_loading: bool,
    pub liked: bool,
    pub autoplay: bool,
    pub locale: Locale,
}

pub enum RightPanelAction {
    Close,
    ToggleLike,
    JumpQueue(usize),
    RemoveQueue(usize),
    OpenQueuePage,
    SetAutoplay(bool),
}

pub fn show(ui: &mut Ui, props: NowPlayingProps<'_>) -> Option<RightPanelAction> {
    let mut action = None;
    let locale = props.locale;

    // Header row: context name + close button
    ui.horizontal(|ui| {
        let header = if !props.context_title.is_empty() {
            props.context_title
        } else if let Some(cur) = props.current {
            cur.title.as_str()
        } else {
            tr(locale, Text::PanelNowPlaying)
        };
        ui.add(egui::Label::new(semibold_text(header, 14.0, TEXT)).truncate());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button(
                ui,
                regular::X,
                tr(locale, Text::PanelCloseTip),
                16.0,
                DIM,
                false,
            )
            .clicked()
            {
                action = Some(RightPanelAction::Close);
            }
        });
    });
    ui.add_space(6.0);

    // Segmented tabs: Now playing | Up next | Lyrics
    segmented_tabs(ui, props.tab, locale);
    ui.add_space(10.0);

    if let Some(a) = action {
        return Some(a);
    }

    match *props.tab {
        RightTab::NowPlaying => show_now_playing_tab(ui, props),
        RightTab::UpNext => {
            show_up_next_tab(ui, props.queue, props.current_index, props.autoplay, locale)
        }
        RightTab::Lyrics => show_lyrics_tab(ui, props.lyrics, props.details_loading, locale),
    }
}

fn segmented_tabs(ui: &mut Ui, active: &mut RightTab, locale: Locale) {
    let tabs = [
        (RightTab::NowPlaying, tr(locale, Text::PanelNowPlaying)),
        (RightTab::UpNext, tr(locale, Text::PanelUpNext)),
        (RightTab::Lyrics, tr(locale, Text::PanelLyrics)),
    ];
    egui::Frame::new()
        .fill(CARD)
        .stroke(hairline_stroke())
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(3))
        .show(ui, |ui| {
            let tab_w = ((ui.available_width() - 8.0) / 3.0).max(50.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (tab, label) in tabs {
                    let selected = *active == tab;
                    let fill_col = if selected {
                        SURFACE
                    } else {
                        egui::Color32::TRANSPARENT
                    };
                    let fg = if selected { TEXT } else { DIM };
                    let btn = egui::Button::new(RichText::new(label).size(12.5).color(fg).strong())
                        .fill(fill_col)
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::same(7))
                        .min_size(vec2(tab_w, 28.0));
                    if ui.add(btn).clicked() {
                        *active = tab;
                    }
                }
            });
        });
}

fn show_now_playing_tab(ui: &mut Ui, props: NowPlayingProps<'_>) -> Option<RightPanelAction> {
    let locale = props.locale;
    let Some(cur) = props.current else {
        ui.centered_and_justified(|ui| {
            ui.label(RichText::new(tr(locale, Text::NothingPlaying)).color(DIM));
        });
        return None;
    };

    let mut action = None;
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            let cover_size = ui.available_width().clamp(160.0, 360.0);
            ui.vertical_centered(|ui| {
                thumb(ui, &cur.thumbnail, cover_size, false);
            });
            ui.add_space(12.0);

            // Title + Artist + Like heart
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_max_width((ui.available_width() - 42.0).max(80.0));
                    ui.add(egui::Label::new(bold_text(&cur.title, 17.5, TEXT)).truncate());
                    ui.add(
                        egui::Label::new(RichText::new(&cur.artists).size(13.5).color(DIM))
                            .truncate(),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (col, tip) = if props.liked {
                        (ACCENT, tr(locale, Text::UnlikeTip))
                    } else {
                        (DIM, tr(locale, Text::LikeTip))
                    };
                    let glyph = if props.liked {
                        fill::HEART
                    } else {
                        regular::HEART
                    };
                    if icon_button(ui, glyph, tip, 20.0, col, props.liked).clicked() {
                        action = Some(RightPanelAction::ToggleLike);
                    }
                });
            });

            ui.add_space(14.0);

            // About the artist card
            card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new(tr(locale, Text::AboutArtist))
                        .strong()
                        .size(14.0),
                );
                ui.add_space(8.0);
                if let Some(art) = props.artist {
                    let banner_w = ui.available_width().max(120.0);
                    banner_image(ui, &art.banner, banner_w);
                    ui.add_space(8.0);
                    ui.label(RichText::new(&art.name).strong().size(15.5));
                    if !art.monthly_audience.is_empty() || !art.subscribers.is_empty() {
                        let meta =
                            match (art.monthly_audience.is_empty(), art.subscribers.is_empty()) {
                                (false, false) => format!(
                                    "{} · {} {}",
                                    art.monthly_audience,
                                    art.subscribers,
                                    tr(locale, Text::SubscribersLabel)
                                ),
                                (false, true) => art.monthly_audience.clone(),
                                (true, false) => {
                                    format!(
                                        "{} {}",
                                        art.subscribers,
                                        tr(locale, Text::SubscribersLabel)
                                    )
                                }
                                (true, true) => String::new(),
                            };
                        ui.label(RichText::new(meta).size(12.5).color(DIM));
                    }
                    if !art.description.is_empty() {
                        ui.add_space(4.0);
                        let snippet = truncate_chars(&art.description, 160);
                        ui.add(
                            egui::Label::new(RichText::new(snippet).size(12.5).color(DIM)).wrap(),
                        );
                    }
                } else if props.details_loading {
                    ui.add(egui::Spinner::new().size(20.0));
                } else {
                    ui.label(
                        RichText::new(tr(locale, Text::NoArtistInfo))
                            .size(12.5)
                            .color(MUTED),
                    );
                }
            });

            ui.add_space(10.0);

            // Next in queue card
            card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr(locale, Text::NextInQueue))
                            .strong()
                            .size(14.0),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(tr(locale, Text::OpenQueue))
                                        .size(12.5)
                                        .color(ACCENT),
                                )
                                .frame(false),
                            )
                            .clicked()
                        {
                            action = Some(RightPanelAction::OpenQueuePage);
                        }
                    });
                });
                ui.add_space(6.0);
                if props.upcoming.is_empty() {
                    ui.label(
                        RichText::new(tr(locale, Text::NoUpcoming))
                            .size(12.5)
                            .color(MUTED),
                    );
                } else {
                    let base = props.current_index.map_or(0, |i| i + 1);
                    for (offset, it) in props.upcoming.iter().enumerate() {
                        if compact_track_row(ui, it, false).clicked() {
                            action = Some(RightPanelAction::JumpQueue(base + offset));
                        }
                    }
                }
            });

            ui.add_space(10.0);

            // Lyrics preview card
            card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr(locale, Text::PanelLyrics))
                            .strong()
                            .size(14.0),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if props.lyrics.is_some()
                            && pill_button(ui, tr(locale, Text::ShowLyrics), None, false).clicked()
                        {
                            *props.tab = RightTab::Lyrics;
                        }
                    });
                });
                ui.add_space(6.0);
                if let Some(lyr) = props.lyrics {
                    let preview: String = lyr
                        .text
                        .lines()
                        .filter(|l| !l.trim().is_empty())
                        .take(4)
                        .collect::<Vec<_>>()
                        .join("\n");
                    ui.add(egui::Label::new(RichText::new(preview).size(13.5).color(DIM)).wrap());
                } else if props.details_loading {
                    ui.add(egui::Spinner::new().size(20.0));
                } else {
                    ui.label(
                        RichText::new(tr(locale, Text::NoLyrics))
                            .size(12.5)
                            .color(MUTED),
                    );
                }
            });
        });

    action
}

fn show_up_next_tab(
    ui: &mut Ui,
    queue: &[Item],
    current_index: Option<usize>,
    autoplay: bool,
    locale: Locale,
) -> Option<RightPanelAction> {
    let mut action = None;
    ui.horizontal(|ui| {
        let mut auto = autoplay;
        if ui
            .checkbox(
                &mut auto,
                RichText::new(tr(locale, Text::Autoplay))
                    .color(DIM)
                    .size(12.5),
            )
            .on_hover_text(tr(locale, Text::AutoplayTip))
            .changed()
        {
            action = Some(RightPanelAction::SetAutoplay(auto));
        }
    });
    ui.add_space(6.0);
    if queue.is_empty() {
        ui.label(RichText::new(tr(locale, Text::QueueEmpty)).color(DIM));
        return action;
    }
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            for (i, it) in queue.iter().enumerate() {
                let active = Some(i) == current_index;
                let row = compact_track_row_removable(ui, it, active, locale);
                match row {
                    Some(CompactAction::Open) => action = Some(RightPanelAction::JumpQueue(i)),
                    Some(CompactAction::Remove) => action = Some(RightPanelAction::RemoveQueue(i)),
                    None => {}
                }
            }
        });
    action
}

fn show_lyrics_tab(
    ui: &mut Ui,
    lyrics: Option<&Lyrics>,
    loading: bool,
    locale: Locale,
) -> Option<RightPanelAction> {
    if loading && lyrics.is_none() {
        ui.centered_and_justified(|ui| ui.add(egui::Spinner::new().size(28.0)));
        return None;
    }
    let Some(lyr) = lyrics else {
        ui.label(RichText::new(tr(locale, Text::NoLyrics)).color(DIM));
        return None;
    };
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(RichText::new(&lyr.text).size(15.0).color(TEXT))
                    .wrap()
                    .selectable(true),
            );
            if !lyr.source.is_empty() {
                ui.add_space(16.0);
                ui.label(RichText::new(&lyr.source).size(12.0).color(MUTED));
            }
        });
    None
}

fn compact_track_row(ui: &mut Ui, it: &Item, active: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::click());
    let bg = if active {
        ACTIVE
    } else if resp.hovered() {
        HOVER
    } else {
        egui::Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, CornerRadius::same(8), bg);
    let inner = rect.shrink2(vec2(6.0, 4.0));
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            thumb(ui, &it.thumbnail, 38.0, false);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                let col = if active { ACCENT } else { TEXT };
                ui.add(
                    egui::Label::new(RichText::new(&it.title).size(13.5).color(col).strong())
                        .truncate()
                        .selectable(false),
                );
                ui.add(
                    egui::Label::new(RichText::new(&it.artists).size(12.0).color(DIM))
                        .truncate()
                        .selectable(false),
                );
            });
        },
    );
    resp
}

enum CompactAction {
    Open,
    Remove,
}

fn compact_track_row_removable(
    ui: &mut Ui,
    it: &Item,
    active: bool,
    locale: Locale,
) -> Option<CompactAction> {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::click());
    let hovered = resp.hovered() || ui.rect_contains_pointer(rect);
    let bg = if active {
        ACTIVE
    } else if hovered {
        HOVER
    } else {
        egui::Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, CornerRadius::same(8), bg);
    let mut action = resp.clicked().then_some(CompactAction::Open);
    let inner = rect.shrink2(vec2(6.0, 4.0));
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            thumb(ui, &it.thumbnail, 38.0, false);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if hovered
                    && icon_button(
                        ui,
                        regular::X,
                        tr(locale, Text::RemoveTip),
                        14.0,
                        DIM,
                        false,
                    )
                    .clicked()
                {
                    action = Some(CompactAction::Remove);
                }
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    let col = if active { ACCENT } else { TEXT };
                    ui.add(
                        egui::Label::new(RichText::new(&it.title).size(13.5).color(col).strong())
                            .truncate()
                            .selectable(false),
                    );
                    ui.add(
                        egui::Label::new(RichText::new(&it.artists).size(12.0).color(DIM))
                            .truncate()
                            .selectable(false),
                    );
                });
            });
        },
    );
    action
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let mut it = s.chars();
    let head: String = it.by_ref().take(max_chars).collect();
    if it.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}
