//! Spotify-style "Now playing" right panel with synced lyrics, overlaid artist banner and queue.

use std::time::Duration;

use egui::{Align, Color32, CornerRadius, Layout, RichText, Sense, Stroke, Ui, vec2};
use egui_phosphor::{fill, regular};

use crate::api::{ArtistInfo, Item, Shelf, ShelfStyle};
use crate::i18n::{Locale, Text, tr};
use crate::lyrics::LyricsData;
use crate::translate::LyricsExtras;
use crate::ui::ambient::AmbientPalette;
use crate::ui::theme::{
    ACCENT, ACTIVE, CARD, CARD_RADIUS, DIM, HOVER, MUTED, SURFACE, TEXT, bold_text,
    hairline_stroke, semibold_text,
};
use crate::ui::widgets::{
    artist_banner_overlay, card_frame, cover_with_shadow, equalizer_bars, icon_button, media_card,
    pill_button, synced_lyrics_view, thumb,
};

/// Active tab inside the right panel.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum RightTab {
    #[default]
    NowPlaying,
    UpNext,
    Lyrics,
    Related,
}

pub struct NowPlayingProps<'a> {
    pub tab: &'a mut RightTab,
    pub lyrics_last_active: &'a mut Option<usize>,
    pub context_title: &'a str,
    pub current: Option<&'a Item>,
    pub playing: bool,
    pub position: Duration,
    pub palette: AmbientPalette,
    pub queue: &'a [Item],
    pub current_index: Option<usize>,
    pub upcoming: &'a [(usize, Item)],
    pub artist: Option<&'a ArtistInfo>,
    pub lyrics: Option<&'a LyricsData>,
    pub lyrics_extras: Option<&'a LyricsExtras>,
    pub show_trans: bool,
    pub show_roman: bool,
    pub lyric_offset_ms: i32,
    pub related: Option<&'a [Shelf]>,
    pub related_loading: bool,
    pub details_loading: bool,
    pub liked: bool,
    pub downloaded: bool,
    pub downloading: bool,
    pub autoplay: bool,
    pub locale: Locale,
}

pub enum RightPanelAction {
    Close,
    ExpandFull,
    ToggleLike,
    ToggleDownload,
    Seek(Duration),
    AdjustLyricsOffset(i32),
    ToggleTranslate,
    ToggleRomanize,
    JumpQueue(usize),
    RemoveQueue(usize),
    MoveQueueUp(usize),
    MoveQueueDown(usize),
    ClearQueue,
    OpenQueuePage,
    OpenArtist(String, String),
    PlayItem(Item),
    OpenItem(Item),
    SetAutoplay(bool),
}

pub fn show(ui: &mut Ui, props: NowPlayingProps<'_>) -> Option<RightPanelAction> {
    let mut action = None;
    let locale = props.locale;

    ui.horizontal(|ui| {
        let header = if !props.context_title.is_empty() {
            props.context_title
        } else if let Some(cur) = props.current {
            cur.title.as_str()
        } else {
            tr(locale, Text::PanelNowPlaying)
        };
        let header_w = (ui.available_width() - 74.0).max(80.0);
        ui.allocate_ui_with_layout(
            vec2(header_w, 28.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.set_max_width(header_w);
                ui.add(egui::Label::new(semibold_text(header, 14.0, TEXT)).truncate());
            },
        );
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
            if props.current.is_some()
                && icon_button(
                    ui,
                    regular::CORNERS_OUT,
                    tr(locale, Text::ExpandPlayerTip),
                    15.5,
                    DIM,
                    false,
                )
                .clicked()
            {
                action = Some(RightPanelAction::ExpandFull);
            }
        });
    });
    ui.add_space(6.0);

    segmented_tabs(ui, props.tab, locale);
    ui.add_space(10.0);

    if let Some(a) = action {
        return Some(a);
    }

    match *props.tab {
        RightTab::NowPlaying => show_now_playing_tab(ui, props),
        RightTab::UpNext => show_up_next_tab(
            ui,
            props.context_title,
            props.queue,
            props.current_index,
            props.playing,
            props.autoplay,
            locale,
        ),
        RightTab::Lyrics => show_lyrics_tab(
            ui,
            props.lyrics,
            props.lyrics_extras,
            props.show_trans,
            props.show_roman,
            props.position,
            props.lyric_offset_ms,
            props.details_loading,
            props.lyrics_last_active,
            locale,
        ),
        RightTab::Related => show_related_tab(
            ui,
            props.related,
            props.related_loading,
            props.current.map(|c| c.video_id.as_str()),
            locale,
        ),
    }
}

fn segmented_tabs(ui: &mut Ui, active: &mut RightTab, locale: Locale) {
    let tabs = [
        (RightTab::NowPlaying, tr(locale, Text::PanelNowPlaying)),
        (RightTab::UpNext, tr(locale, Text::PanelUpNext)),
        (RightTab::Lyrics, tr(locale, Text::PanelLyrics)),
        (RightTab::Related, tr(locale, Text::RelatedTitle)),
    ];
    egui::Frame::new()
        .fill(CARD)
        .stroke(hairline_stroke())
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(3))
        .show(ui, |ui| {
            let tab_w = ((ui.available_width() - 12.0) / 4.0).max(40.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (tab, label) in tabs {
                    let selected = *active == tab;
                    let fill_col = if selected {
                        SURFACE
                    } else {
                        Color32::TRANSPARENT
                    };
                    let fg = if selected { TEXT } else { DIM };
                    let btn = egui::Button::new(semibold_text(label, 11.5, fg))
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
        .id_salt("rp_now_playing")
        .auto_shrink(false)
        .show(ui, |ui| {
            let cover_size = (ui.available_width() - 8.0).clamp(160.0, 340.0);
            ui.add_space(4.0);
            let cover_rect = ui
                .vertical_centered(|ui| cover_with_shadow(ui, &cur.thumbnail, cover_size, 10))
                .inner;
            if ui
                .interact(cover_rect, ui.id().with("rp_cover"), Sense::click())
                .on_hover_text(tr(locale, Text::ExpandPlayerTip))
                .clicked()
            {
                action = Some(RightPanelAction::ExpandFull);
            }
            ui.add_space(14.0);

            // Title + clickable Artist + Download + Like heart
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_max_width((ui.available_width() - 80.0).max(80.0));
                    ui.add(egui::Label::new(bold_text(&cur.title, 17.5, TEXT)).truncate());
                    let artist_resp = ui.add(
                        egui::Label::new(RichText::new(&cur.artists).size(13.0).color(DIM))
                            .truncate()
                            .sense(if cur.artist_id.is_empty() {
                                Sense::hover()
                            } else {
                                Sense::click()
                            }),
                    );
                    if !cur.artist_id.is_empty() {
                        if artist_resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if artist_resp.clicked() {
                            action = Some(RightPanelAction::OpenArtist(
                                cur.artist_id.clone(),
                                cur.artists.clone(),
                            ));
                        }
                    }
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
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
                    if props.downloading {
                        ui.add(egui::Spinner::new().size(16.0))
                            .on_hover_text(tr(locale, Text::DownloadingTip));
                    } else {
                        let (dl_glyph, dl_col, dl_tip, dl_fill) = if props.downloaded {
                            (
                                fill::CHECK_CIRCLE,
                                ACCENT,
                                tr(locale, Text::DownloadedTip),
                                true,
                            )
                        } else {
                            (
                                regular::DOWNLOAD_SIMPLE,
                                DIM,
                                tr(locale, Text::DownloadTip),
                                false,
                            )
                        };
                        if icon_button(ui, dl_glyph, dl_tip, 19.0, dl_col, dl_fill).clicked() {
                            action = Some(RightPanelAction::ToggleDownload);
                        }
                    }
                });
            });

            ui.add_space(14.0);

            // Ambient-tinted live Lyrics preview card
            egui::Frame::new()
                .fill(props.palette.card_tint)
                .stroke(hairline_stroke())
                .corner_radius(CornerRadius::same(CARD_RADIUS))
                .inner_margin(egui::Margin::same(14))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(bold_text(
                            tr(locale, Text::PanelLyrics),
                            14.0,
                            Color32::WHITE,
                        ));
                        if props.lyrics.is_some_and(LyricsData::is_synced) {
                            egui::Frame::new()
                                .fill(Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x24))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(egui::Margin::symmetric(6, 2))
                                .show(ui, |ui| {
                                    ui.label(semibold_text(
                                        tr(locale, Text::SyncedLyricsBadge),
                                        10.5,
                                        Color32::WHITE,
                                    ));
                                });
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if props.lyrics.is_some()
                                && pill_button(ui, tr(locale, Text::ShowLyrics), None, false)
                                    .clicked()
                            {
                                *props.tab = RightTab::Lyrics;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    if let Some(lyr) = props.lyrics {
                        let active_idx =
                            lyr.active_index_with_offset(props.position, props.lyric_offset_ms);
                        for (line, is_active) in
                            lyr.preview_lines_with_offset(props.position, props.lyric_offset_ms, 4)
                        {
                            let col = if is_active {
                                Color32::WHITE
                            } else {
                                Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x9c)
                            };
                            let rt = if is_active {
                                bold_text(&line, 14.5, col)
                            } else {
                                semibold_text(&line, 13.5, col)
                            };
                            ui.add(egui::Label::new(rt).wrap());
                            if is_active
                                && let Some(idx) = active_idx
                                && props.show_trans
                                && let Some(t) = props
                                    .lyrics_extras
                                    .and_then(|e| e.trans.get(idx))
                                    .and_then(|o| o.as_deref())
                            {
                                ui.add(
                                    egui::Label::new(RichText::new(t).size(12.5).color(
                                        Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0xc8),
                                    ))
                                    .wrap(),
                                );
                            }
                            ui.add_space(3.0);
                        }
                    } else if props.details_loading {
                        ui.add(egui::Spinner::new().size(20.0));
                    } else {
                        ui.label(
                            RichText::new(tr(locale, Text::NoLyrics))
                                .size(12.5)
                                .color(Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x99)),
                        );
                    }
                });

            ui.add_space(10.0);

            // Spotify-style "About the artist" card with overlaid banner + clickable artist page link
            card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(semibold_text(tr(locale, Text::AboutArtist), 13.5, TEXT));
                    if let Some(art) = props.artist
                        && !art.artist_id.is_empty()
                    {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(semibold_text(
                                        tr(locale, Text::OpenArtistPage),
                                        11.5,
                                        ACCENT,
                                    ))
                                    .frame(false),
                                )
                                .clicked()
                            {
                                action = Some(RightPanelAction::OpenArtist(
                                    art.artist_id.clone(),
                                    art.name.clone(),
                                ));
                            }
                        });
                    }
                });
                ui.add_space(8.0);
                if let Some(art) = props.artist {
                    let banner_w = ui.available_width().max(120.0);
                    let banner_top = ui.cursor().min;
                    artist_banner_overlay(ui, art, banner_w, locale);
                    if !art.artist_id.is_empty() {
                        let banner_h = (banner_w / 2.2).clamp(115.0, 220.0).round();
                        let banner_rect =
                            egui::Rect::from_min_size(banner_top, vec2(banner_w, banner_h));
                        let b_resp = ui
                            .interact(
                                banner_rect,
                                ui.id().with("rp_artist_banner"),
                                Sense::click(),
                            )
                            .on_hover_text(tr(locale, Text::OpenArtistPage));
                        if b_resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if b_resp.clicked() {
                            action = Some(RightPanelAction::OpenArtist(
                                art.artist_id.clone(),
                                art.name.clone(),
                            ));
                        }
                    }
                    if !art.description.is_empty() {
                        ui.add_space(8.0);
                        let snippet = truncate_chars(&art.description, 220);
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
                    ui.label(semibold_text(tr(locale, Text::NextInQueue), 13.5, TEXT));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(semibold_text(
                                    tr(locale, Text::OpenQueue),
                                    12.0,
                                    ACCENT,
                                ))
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
                    for (queue_idx, it) in props.upcoming {
                        if compact_track_row(ui, it, false).clicked() {
                            action = Some(RightPanelAction::JumpQueue(*queue_idx));
                        }
                    }
                }
            });
        });

    action
}

fn show_up_next_tab(
    ui: &mut Ui,
    context_title: &str,
    queue: &[Item],
    current_index: Option<usize>,
    playing: bool,
    autoplay: bool,
    locale: Locale,
) -> Option<RightPanelAction> {
    let mut action = None;
    if !context_title.is_empty() {
        ui.label(
            RichText::new(format!(
                "{}: {}",
                tr(locale, Text::PlayingFromLabel),
                context_title
            ))
            .size(11.5)
            .color(MUTED),
        );
        ui.add_space(4.0);
    }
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
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if queue.len() > 1
                && icon_button(
                    ui,
                    regular::TRASH,
                    tr(locale, Text::ClearQueue),
                    15.0,
                    DIM,
                    false,
                )
                .clicked()
            {
                action = Some(RightPanelAction::ClearQueue);
            }
            if ui
                .add(
                    egui::Button::new(semibold_text(tr(locale, Text::OpenQueue), 11.5, ACCENT))
                        .frame(false),
                )
                .clicked()
            {
                action = Some(RightPanelAction::OpenQueuePage);
            }
        });
    });
    ui.add_space(6.0);
    if queue.is_empty() {
        ui.label(RichText::new(tr(locale, Text::QueueEmpty)).color(DIM));
        return action;
    }
    let len = queue.len();
    let time_secs = ui.ctx().input(|i| i.time);
    egui::ScrollArea::vertical()
        .id_salt("rp_up_next")
        .auto_shrink(false)
        .show(ui, |ui| {
            for (i, it) in queue.iter().enumerate() {
                let active = Some(i) == current_index;
                match compact_track_row_removable(
                    ui,
                    it,
                    active,
                    playing,
                    i > 0,
                    i + 1 < len,
                    time_secs,
                    locale,
                ) {
                    Some(CompactAction::Open) => action = Some(RightPanelAction::JumpQueue(i)),
                    Some(CompactAction::Remove) => action = Some(RightPanelAction::RemoveQueue(i)),
                    Some(CompactAction::MoveUp) => action = Some(RightPanelAction::MoveQueueUp(i)),
                    Some(CompactAction::MoveDown) => {
                        action = Some(RightPanelAction::MoveQueueDown(i));
                    }
                    None => {}
                }
            }
        });
    action
}

#[allow(clippy::too_many_arguments)]
fn show_lyrics_tab(
    ui: &mut Ui,
    lyrics: Option<&LyricsData>,
    extras: Option<&LyricsExtras>,
    show_trans: bool,
    show_roman: bool,
    pos: Duration,
    offset_ms: i32,
    loading: bool,
    last_active: &mut Option<usize>,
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
    let mut action = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if pill_button(ui, tr(locale, Text::TranslateLyrics), None, show_trans).clicked() {
            action = Some(RightPanelAction::ToggleTranslate);
        }
        if pill_button(ui, tr(locale, Text::RomanizeLyrics), None, show_roman).clicked() {
            action = Some(RightPanelAction::ToggleRomanize);
        }
    });
    ui.add_space(4.0);
    if lyr.is_synced() {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tr(locale, Text::LyricsOffsetTip))
                    .size(11.5)
                    .color(MUTED),
            );
            if ui.small_button("-0.2s").clicked() {
                action = Some(RightPanelAction::AdjustLyricsOffset(offset_ms - 200));
            }
            let lbl = if offset_ms == 0 {
                "0.0s".to_owned()
            } else {
                format!("{:+.1}s", offset_ms as f32 / 1000.0)
            };
            if ui.small_button(lbl).clicked() {
                action = Some(RightPanelAction::AdjustLyricsOffset(0));
            }
            if ui.small_button("+0.2s").clicked() {
                action = Some(RightPanelAction::AdjustLyricsOffset(offset_ms + 200));
            }
        });
        ui.add_space(6.0);
    }
    if let Some(to) = synced_lyrics_view(
        ui,
        "rp_lyrics",
        lyr,
        extras,
        show_trans,
        show_roman,
        pos,
        offset_ms,
        false,
        last_active,
    ) {
        action = Some(RightPanelAction::Seek(to));
    }
    action
}

fn show_related_tab(
    ui: &mut Ui,
    shelves: Option<&[Shelf]>,
    loading: bool,
    current_id: Option<&str>,
    locale: Locale,
) -> Option<RightPanelAction> {
    if loading && shelves.is_none() {
        ui.centered_and_justified(|ui| ui.add(egui::Spinner::new().size(24.0)));
        return None;
    }
    let Some(shelves) = shelves.filter(|s| !s.is_empty()) else {
        ui.label(RichText::new(tr(locale, Text::NoRelated)).color(DIM));
        return None;
    };
    let mut action = None;
    egui::ScrollArea::vertical()
        .id_salt("rp_related")
        .auto_shrink(false)
        .show(ui, |ui| {
            for (s_idx, sh) in shelves.iter().enumerate() {
                if sh.items.is_empty() {
                    continue;
                }
                if !sh.title.is_empty() {
                    ui.label(bold_text(&sh.title, 14.5, TEXT));
                    ui.add_space(6.0);
                }
                match sh.style {
                    ShelfStyle::Songs => {
                        for it in &sh.items {
                            let active = it.playable() && Some(it.video_id.as_str()) == current_id;
                            if compact_track_row(ui, it, active).clicked() {
                                action = Some(RightPanelAction::PlayItem(it.clone()));
                            }
                        }
                    }
                    ShelfStyle::Cards => {
                        egui::ScrollArea::horizontal()
                            .id_salt(("rp_rel_cards", s_idx))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 12.0;
                                    for it in &sh.items {
                                        let active = it.playable()
                                            && Some(it.video_id.as_str()) == current_id;
                                        if media_card(ui, it, active).clicked() {
                                            action = Some(RightPanelAction::OpenItem(it.clone()));
                                        }
                                    }
                                });
                            });
                    }
                }
                ui.add_space(14.0);
            }
        });
    action
}

fn compact_track_row(ui: &mut Ui, it: &Item, active: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::click());
    let bg = if active {
        ACTIVE
    } else if resp.hovered() {
        HOVER
    } else {
        Color32::TRANSPARENT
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
                    egui::Label::new(semibold_text(&it.title, 13.0, col))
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
    MoveUp,
    MoveDown,
}

#[allow(clippy::too_many_arguments)]
fn compact_track_row_removable(
    ui: &mut Ui,
    it: &Item,
    active: bool,
    playing: bool,
    can_up: bool,
    can_down: bool,
    time_secs: f64,
    locale: Locale,
) -> Option<CompactAction> {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::click());
    let hovered = resp.hovered() || ui.rect_contains_pointer(rect);
    let bg = if active {
        ACTIVE
    } else if hovered {
        HOVER
    } else {
        Color32::TRANSPARENT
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
            let art_rect = thumb(ui, &it.thumbnail, 38.0, false);
            if active {
                ui.painter().rect_filled(
                    art_rect,
                    CornerRadius::same(5),
                    Color32::from_black_alpha(140),
                );
                equalizer_bars(
                    ui.painter(),
                    art_rect.shrink(9.0),
                    time_secs,
                    playing,
                    ACCENT,
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if hovered {
                    if icon_button(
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
                    if can_down
                        && icon_button(ui, regular::CARET_DOWN, "↓", 13.0, DIM, false).clicked()
                    {
                        action = Some(CompactAction::MoveDown);
                    }
                    if can_up && icon_button(ui, regular::CARET_UP, "↑", 13.0, DIM, false).clicked()
                    {
                        action = Some(CompactAction::MoveUp);
                    }
                }
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    let col = if active { ACCENT } else { TEXT };
                    ui.add(
                        egui::Label::new(semibold_text(&it.title, 13.0, col))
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
