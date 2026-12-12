//! Full-window / Fullscreen immersive Now Playing stage inspired by ytm-rs.

use std::time::Duration;

use egui::{Align, Color32, CornerRadius, Layout, RichText, Sense, Stroke, Ui, vec2};
use egui_phosphor::{fill, regular};

use crate::api::{ArtistInfo, Item, Shelf, ShelfStyle};
use crate::i18n::{Locale, Text, tr};
use crate::lyrics::LyricsData;
use crate::translate::LyricsExtras;
use crate::ui::theme::{ACCENT, ACTIVE, DIM, HOVER, TEXT, bold_text, semibold_text};
use crate::ui::widgets::{
    artist_banner_overlay, cover_with_shadow, equalizer_bars, icon_button, media_card, pill_button,
    synced_lyrics_view, thumb,
};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum FullTab {
    #[default]
    Lyrics,
    UpNext,
    Artist,
    Related,
}

pub struct FullNowPlayingProps<'a> {
    pub tab: &'a mut FullTab,
    pub lyrics_last_active: &'a mut Option<usize>,
    pub context_title: &'a str,
    pub current: &'a Item,
    pub playing: bool,
    pub position: Duration,
    pub is_fullscreen: bool,
    pub liked: bool,
    pub downloaded: bool,
    pub downloading: bool,
    pub autoplay: bool,
    pub queue: &'a [Item],
    pub current_index: Option<usize>,
    pub artist: Option<&'a ArtistInfo>,
    pub lyrics: Option<&'a LyricsData>,
    pub lyrics_extras: Option<&'a LyricsExtras>,
    pub show_trans: bool,
    pub show_roman: bool,
    pub lyric_offset_ms: i32,
    pub related: Option<&'a [Shelf]>,
    pub related_loading: bool,
    pub details_loading: bool,
    pub locale: Locale,
}

pub enum FullNowPlayingAction {
    Collapse,
    ToggleFullscreen,
    ToggleLike,
    ToggleDownload,
    Seek(Duration),
    AdjustLyricsOffset(i32),
    ToggleTranslate,
    ToggleRomanize,
    JumpQueue(usize),
    RemoveQueue(usize),
    SetAutoplay(bool),
    OpenArtist(String, String),
    PlayItem(Item),
    OpenItem(Item),
}

pub fn show(ui: &mut Ui, props: FullNowPlayingProps<'_>) -> Option<FullNowPlayingAction> {
    let mut action = None;
    let locale = props.locale;

    // Top bar: collapse chevron, centered "Playing from ...", fullscreen toggle
    ui.horizontal(|ui| {
        if icon_button(
            ui,
            regular::CARET_DOWN,
            tr(locale, Text::CollapsePlayerTip),
            20.0,
            Color32::WHITE,
            false,
        )
        .clicked()
        {
            action = Some(FullNowPlayingAction::Collapse);
        }

        let ctx_label = if !props.context_title.is_empty() {
            format!(
                "{} {}",
                tr(locale, Text::PlayingFromPrefix),
                props.context_title
            )
        } else {
            tr(locale, Text::PanelNowPlaying).to_owned()
        };

        let center_w = (ui.available_width() - 40.0).max(100.0);
        ui.allocate_ui_with_layout(
            vec2(center_w, 32.0),
            Layout::centered_and_justified(egui::Direction::LeftToRight),
            |ui| {
                ui.add(
                    egui::Label::new(semibold_text(
                        ctx_label,
                        13.0,
                        Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0xb8),
                    ))
                    .truncate(),
                );
            },
        );

        let (fs_glyph, fs_tip) = if props.is_fullscreen {
            (regular::CORNERS_IN, tr(locale, Text::ExitFullscreenTip))
        } else {
            (regular::CORNERS_OUT, tr(locale, Text::FullscreenTip))
        };
        if icon_button(ui, fs_glyph, fs_tip, 19.0, Color32::WHITE, false).clicked() {
            action = Some(FullNowPlayingAction::ToggleFullscreen);
        }
    });

    ui.add_space(14.0);

    let avail_rect = ui.available_rect_before_wrap();
    ui.allocate_rect(avail_rect, Sense::hover());
    let stage_w = avail_rect.width().min(1320.0);
    let stage_x = avail_rect.min.x + ((avail_rect.width() - stage_w) * 0.5).max(0.0);
    let left_w = (stage_w * 0.44).clamp(280.0, 480.0);
    let gap = 56.0_f32.min(stage_w * 0.06);
    let right_w = (stage_w - left_w - gap).max(260.0);
    let h = avail_rect.height();

    let left_rect =
        egui::Rect::from_min_size(egui::pos2(stage_x, avail_rect.min.y), vec2(left_w, h));
    let right_rect = egui::Rect::from_min_size(
        egui::pos2(stage_x + left_w + gap, avail_rect.min.y),
        vec2(right_w, h),
    );

    // Left column: oversized shadowed cover art + title / artist / heart
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(left_rect)
            .layout(Layout::top_down(Align::Center)),
        |ui| {
            let art_size = (left_w - 20.0).min(h - 130.0).clamp(220.0, 430.0);
            let top_pad = ((h - art_size - 110.0) * 0.42).max(12.0);
            ui.add_space(top_pad);

            cover_with_shadow(ui, &props.current.thumbnail, art_size, 14);
            ui.add_space(22.0);

            ui.allocate_ui(vec2(art_size, 64.0), |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_max_width((art_size - 84.0).max(120.0));
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.add(
                            egui::Label::new(bold_text(&props.current.title, 23.0, Color32::WHITE))
                                .truncate(),
                        );
                        let mut sub = props.current.artists.clone();
                        if !props.current.album.is_empty()
                            && props.current.album != props.current.title
                        {
                            sub.push_str(" • ");
                            sub.push_str(&props.current.album);
                        }
                        let artist_resp =
                            ui.add(
                                egui::Label::new(RichText::new(sub).size(14.5).color(
                                    Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0xb8),
                                ))
                                .truncate()
                                .sense(
                                    if props.current.artist_id.is_empty() {
                                        Sense::hover()
                                    } else {
                                        Sense::click()
                                    },
                                ),
                            );
                        if !props.current.artist_id.is_empty() {
                            if artist_resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if artist_resp.clicked() {
                                action = Some(FullNowPlayingAction::OpenArtist(
                                    props.current.artist_id.clone(),
                                    props.current.artists.clone(),
                                ));
                            }
                        }
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let (col, tip) = if props.liked {
                            (ACCENT, tr(locale, Text::UnlikeTip))
                        } else {
                            (
                                Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0xc8),
                                tr(locale, Text::LikeTip),
                            )
                        };
                        let glyph = if props.liked {
                            fill::HEART
                        } else {
                            regular::HEART
                        };
                        if icon_button(ui, glyph, tip, 22.0, col, props.liked).clicked() {
                            action = Some(FullNowPlayingAction::ToggleLike);
                        }
                        if props.downloading {
                            ui.add(egui::Spinner::new().size(18.0))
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
                                    Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0xc8),
                                    tr(locale, Text::DownloadTip),
                                    false,
                                )
                            };
                            if icon_button(ui, dl_glyph, dl_tip, 20.5, dl_col, dl_fill).clicked() {
                                action = Some(FullNowPlayingAction::ToggleDownload);
                            }
                        }
                    });
                });
            });
        },
    );

    // Right column: tabs + expressive synced lyrics / up next / artist bio
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(right_rect)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                for (tab, label) in [
                    (FullTab::Lyrics, tr(locale, Text::PanelLyrics)),
                    (FullTab::UpNext, tr(locale, Text::PanelUpNext)),
                    (FullTab::Artist, tr(locale, Text::AboutArtist)),
                    (FullTab::Related, tr(locale, Text::RelatedTitle)),
                ] {
                    let sel = *props.tab == tab;
                    let bg = if sel {
                        Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x22)
                    } else {
                        Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x0b)
                    };
                    let fg = if sel {
                        Color32::WHITE
                    } else {
                        Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0xa8)
                    };
                    let btn = egui::Button::new(semibold_text(label, 13.5, fg))
                        .fill(bg)
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::same(16))
                        .min_size(vec2(0.0, 32.0));
                    if ui.add(btn).clicked() {
                        *props.tab = tab;
                    }
                }
                if *props.tab == FullTab::Lyrics && props.lyrics.is_some() {
                    if pill_button(
                        ui,
                        tr(locale, Text::TranslateLyrics),
                        None,
                        props.show_trans,
                    )
                    .clicked()
                    {
                        action = Some(FullNowPlayingAction::ToggleTranslate);
                    }
                    if pill_button(ui, tr(locale, Text::RomanizeLyrics), None, props.show_roman)
                        .clicked()
                    {
                        action = Some(FullNowPlayingAction::ToggleRomanize);
                    }
                }
                if *props.tab == FullTab::Lyrics && props.lyrics.is_some_and(LyricsData::is_synced)
                {
                    ui.add_space(6.0);
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x18))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(egui::Margin::symmetric(8, 3))
                        .show(ui, |ui| {
                            ui.label(semibold_text(
                                tr(locale, Text::SyncedLyricsBadge),
                                11.0,
                                Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0xd0),
                            ));
                        });
                    ui.add_space(6.0);
                    if ui.small_button("-0.2s").clicked() {
                        action = Some(FullNowPlayingAction::AdjustLyricsOffset(
                            props.lyric_offset_ms - 200,
                        ));
                    }
                    let off_lbl = if props.lyric_offset_ms == 0 {
                        "0.0s".to_owned()
                    } else {
                        format!("{:+.1}s", props.lyric_offset_ms as f32 / 1000.0)
                    };
                    if ui.small_button(off_lbl).clicked() {
                        action = Some(FullNowPlayingAction::AdjustLyricsOffset(0));
                    }
                    if ui.small_button("+0.2s").clicked() {
                        action = Some(FullNowPlayingAction::AdjustLyricsOffset(
                            props.lyric_offset_ms + 200,
                        ));
                    }
                }
            });
            ui.add_space(12.0);

            match *props.tab {
                FullTab::Lyrics => {
                    if props.details_loading && props.lyrics.is_none() {
                        ui.centered_and_justified(|ui| ui.add(egui::Spinner::new().size(30.0)));
                    } else if let Some(lyr) = props.lyrics {
                        if let Some(to) = synced_lyrics_view(
                            ui,
                            "full_lyrics",
                            lyr,
                            props.lyrics_extras,
                            props.show_trans,
                            props.show_roman,
                            props.position,
                            props.lyric_offset_ms,
                            true,
                            props.lyrics_last_active,
                        ) {
                            action = Some(FullNowPlayingAction::Seek(to));
                        }
                    } else {
                        ui.centered_and_justified(|ui| {
                            ui.label(
                                RichText::new(tr(locale, Text::NoLyrics))
                                    .size(16.0)
                                    .color(Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x90)),
                            );
                        });
                    }
                }
                FullTab::UpNext => {
                    ui.horizontal(|ui| {
                        let mut auto = props.autoplay;
                        if ui
                            .checkbox(
                                &mut auto,
                                RichText::new(tr(locale, Text::Autoplay))
                                    .color(Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0xcc))
                                    .size(13.0),
                            )
                            .on_hover_text(tr(locale, Text::AutoplayTip))
                            .changed()
                        {
                            action = Some(FullNowPlayingAction::SetAutoplay(auto));
                        }
                    });
                    ui.add_space(8.0);
                    let time_secs = ui.ctx().input(|i| i.time);
                    egui::ScrollArea::vertical()
                        .id_salt("full_up_next")
                        .auto_shrink(false)
                        .show(ui, |ui| {
                            for (i, it) in props.queue.iter().enumerate() {
                                let active = Some(i) == props.current_index;
                                match queue_row(ui, it, active, props.playing, time_secs, locale) {
                                    Some(true) => {
                                        action = Some(FullNowPlayingAction::JumpQueue(i));
                                    }
                                    Some(false) => {
                                        action = Some(FullNowPlayingAction::RemoveQueue(i));
                                    }
                                    None => {}
                                }
                            }
                        });
                }
                FullTab::Artist => {
                    egui::ScrollArea::vertical()
                        .id_salt("full_artist")
                        .auto_shrink(false)
                        .show(ui, |ui| {
                            if let Some(art) = props.artist {
                                let bw = ui.available_width().clamp(240.0, 560.0);
                                artist_banner_overlay(ui, art, bw, locale);
                                if !art.artist_id.is_empty() {
                                    ui.add_space(12.0);
                                    if pill_button(
                                        ui,
                                        tr(locale, Text::OpenArtistPage),
                                        Some(regular::USER),
                                        true,
                                    )
                                    .clicked()
                                    {
                                        action = Some(FullNowPlayingAction::OpenArtist(
                                            art.artist_id.clone(),
                                            art.name.clone(),
                                        ));
                                    }
                                }
                                if !art.description.is_empty() {
                                    ui.add_space(14.0);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(&art.description).size(14.5).color(
                                                Color32::from_rgba_unmultiplied(
                                                    0xff, 0xff, 0xff, 0xd0,
                                                ),
                                            ),
                                        )
                                        .wrap(),
                                    );
                                }
                            } else if props.details_loading {
                                ui.add(egui::Spinner::new().size(26.0));
                            } else {
                                ui.label(
                                    RichText::new(tr(locale, Text::NoArtistInfo))
                                        .size(15.0)
                                        .color(DIM),
                                );
                            }
                        });
                }
                FullTab::Related => {
                    if props.related_loading && props.related.is_none() {
                        ui.centered_and_justified(|ui| ui.add(egui::Spinner::new().size(28.0)));
                    } else if let Some(shelves) = props.related.filter(|s| !s.is_empty()) {
                        let time_secs = ui.ctx().input(|i| i.time);
                        egui::ScrollArea::vertical()
                            .id_salt("full_related")
                            .auto_shrink(false)
                            .show(ui, |ui| {
                                for (s_idx, sh) in shelves.iter().enumerate() {
                                    if sh.items.is_empty() {
                                        continue;
                                    }
                                    if !sh.title.is_empty() {
                                        ui.label(bold_text(&sh.title, 18.0, Color32::WHITE));
                                        ui.add_space(8.0);
                                    }
                                    match sh.style {
                                        ShelfStyle::Songs => {
                                            for it in &sh.items {
                                                let active = it.video_id == props.current.video_id;
                                                if matches!(
                                                    queue_row(
                                                        ui,
                                                        it,
                                                        active,
                                                        props.playing,
                                                        time_secs,
                                                        locale
                                                    ),
                                                    Some(true)
                                                ) {
                                                    action = Some(FullNowPlayingAction::PlayItem(
                                                        it.clone(),
                                                    ));
                                                }
                                            }
                                        }
                                        ShelfStyle::Cards => {
                                            egui::ScrollArea::horizontal()
                                                .id_salt(("full_rel_cards", s_idx))
                                                .show(ui, |ui| {
                                                    ui.horizontal(|ui| {
                                                        ui.spacing_mut().item_spacing.x = 14.0;
                                                        for it in &sh.items {
                                                            let active = it.playable()
                                                                && it.video_id
                                                                    == props.current.video_id;
                                                            if media_card(ui, it, active).clicked()
                                                            {
                                                                action = Some(
                                                                    FullNowPlayingAction::OpenItem(
                                                                        it.clone(),
                                                                    ),
                                                                );
                                                            }
                                                        }
                                                    });
                                                });
                                        }
                                    }
                                    ui.add_space(16.0);
                                }
                            });
                    } else {
                        ui.centered_and_justified(|ui| {
                            ui.label(RichText::new(tr(locale, Text::NoRelated)).color(DIM));
                        });
                    }
                }
            }
        },
    );

    action
}

/// Returns `Some(true)` on click (jump) and `Some(false)` on remove.
fn queue_row(
    ui: &mut Ui,
    it: &Item,
    active: bool,
    playing: bool,
    time_secs: f64,
    locale: Locale,
) -> Option<bool> {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::click());
    let hovered = resp.hovered() || ui.rect_contains_pointer(rect);
    let bg = if active {
        ACTIVE
    } else if hovered {
        HOVER
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, CornerRadius::same(8), bg);
    let mut out = resp.clicked().then_some(true);
    let inner = rect.shrink2(vec2(8.0, 5.0));
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let art_rect = thumb(ui, &it.thumbnail, 42.0, false);
            if active {
                ui.painter().rect_filled(
                    art_rect,
                    CornerRadius::same(5),
                    Color32::from_black_alpha(145),
                );
                equalizer_bars(
                    ui.painter(),
                    art_rect.shrink(10.0),
                    time_secs,
                    playing,
                    ACCENT,
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if hovered
                    && icon_button(
                        ui,
                        regular::X,
                        tr(locale, Text::RemoveTip),
                        15.0,
                        DIM,
                        false,
                    )
                    .clicked()
                {
                    out = Some(false);
                }
                if !it.duration.is_empty() {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(&it.duration)
                            .size(12.5)
                            .color(Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x99)),
                    );
                }
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    let col = if active { Color32::WHITE } else { TEXT };
                    ui.add(
                        egui::Label::new(semibold_text(&it.title, 14.0, col))
                            .truncate()
                            .selectable(false),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(&it.artists)
                                .size(12.5)
                                .color(Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0xa0)),
                        )
                        .truncate()
                        .selectable(false),
                    );
                });
            });
        },
    );
    out
}
