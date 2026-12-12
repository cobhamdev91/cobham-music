//! Offline Downloads library page with live active download progress, cancel/retry, and saved tracks.

use egui::{Align, Color32, CornerRadius, Layout, RichText, Sense, Ui, vec2};
use egui_phosphor::{fill, regular};

use crate::api::Item;
use crate::downloads::{DownloadedTrack, format_bytes, total_bytes};
use crate::i18n::{Locale, Text, format_downloads_summary, tr};
use crate::ui::theme::{
    ACCENT, ACTIVE, DIM, ERROR, HOVER, MUTED, ROW_RADIUS, SURFACE, TEXT, bold_text, semibold_text,
};
use crate::ui::widgets::{card_frame, icon_button, pill_button, thumb};

/// An in-flight or failed download tracked with byte-level progress.
pub struct ActiveDownloadView<'a> {
    pub item: &'a Item,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub error: Option<&'a str>,
}

pub enum DownloadsAction {
    PlayAll,
    PlayAt(usize),
    PlayNext(usize),
    Enqueue(usize),
    Remove(String),
    CancelActive(String),
    RetryActive(String),
}

pub fn show(
    ui: &mut Ui,
    active_downloads: &[ActiveDownloadView<'_>],
    tracks: &[DownloadedTrack],
    playing_id: Option<&str>,
    locale: Locale,
) -> Option<DownloadsAction> {
    let mut action = None;

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.label(bold_text(tr(locale, Text::DownloadsTitle), 22.0, TEXT));
            if !tracks.is_empty() {
                let size = format_bytes(total_bytes(tracks));
                ui.label(
                    RichText::new(format_downloads_summary(locale, tracks.len(), &size))
                        .size(13.0)
                        .color(DIM),
                );
            }
        });
        if !tracks.is_empty() {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if pill_button(ui, tr(locale, Text::PlayAll), Some(fill::PLAY), true).clicked() {
                    action = Some(DownloadsAction::PlayAll);
                }
            });
        }
    });
    ui.add_space(14.0);

    if active_downloads.is_empty() && tracks.is_empty() {
        ui.centered_and_justified(|ui| {
            ui.label(
                RichText::new(tr(locale, Text::DownloadsEmpty))
                    .color(DIM)
                    .size(14.0),
            );
        });
        return action;
    }

    egui::ScrollArea::vertical()
        .id_salt("downloads_list")
        .auto_shrink(false)
        .show(ui, |ui| {
            if !active_downloads.is_empty() {
                ui.label(semibold_text(
                    format!(
                        "{} ({})",
                        tr(locale, Text::DownloadingSection),
                        active_downloads.len()
                    ),
                    15.0,
                    TEXT,
                ));
                ui.add_space(8.0);
                for dl in active_downloads {
                    card_frame().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 12.0;
                            thumb(ui, &dl.item.thumbnail, 42.0, false);

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                if icon_button(
                                    ui,
                                    regular::X,
                                    tr(locale, Text::CancelDownloadTip),
                                    16.0,
                                    DIM,
                                    false,
                                )
                                .clicked()
                                {
                                    action = Some(DownloadsAction::CancelActive(
                                        dl.item.video_id.clone(),
                                    ));
                                }
                                if dl.error.is_some()
                                    && icon_button(
                                        ui,
                                        regular::ARROW_CLOCKWISE,
                                        tr(locale, Text::RetryBtn),
                                        16.0,
                                        ACCENT,
                                        false,
                                    )
                                    .clicked()
                                {
                                    action = Some(DownloadsAction::RetryActive(
                                        dl.item.video_id.clone(),
                                    ));
                                }

                                ui.vertical(|ui| {
                                    ui.set_max_width(ui.available_width().max(100.0));
                                    ui.spacing_mut().item_spacing.y = 4.0;
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            egui::Label::new(semibold_text(
                                                &dl.item.title,
                                                13.5,
                                                TEXT,
                                            ))
                                            .truncate(),
                                        );
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                let status_txt = if dl.error.is_some() {
                                                    tr(locale, Text::RetryBtn).to_owned()
                                                } else if let Some(tot) =
                                                    dl.total_bytes.filter(|&t| t > 0)
                                                {
                                                    let pct = ((dl.downloaded_bytes as f64
                                                        / tot as f64)
                                                        * 100.0)
                                                        .clamp(0.0, 100.0);
                                                    format!(
                                                        "{pct:.0}% · {} / {}",
                                                        format_bytes(dl.downloaded_bytes),
                                                        format_bytes(tot)
                                                    )
                                                } else if dl.downloaded_bytes > 0 {
                                                    format_bytes(dl.downloaded_bytes)
                                                } else {
                                                    tr(locale, Text::Loading).to_owned()
                                                };
                                                ui.label(
                                                    RichText::new(status_txt).size(11.5).color(
                                                        if dl.error.is_some() {
                                                            ERROR
                                                        } else {
                                                            DIM
                                                        },
                                                    ),
                                                );
                                            },
                                        );
                                    });

                                    if let Some(err) = dl.error {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(err).size(11.5).color(ERROR),
                                            )
                                            .truncate(),
                                        );
                                    } else {
                                        let frac = dl.total_bytes.filter(|&t| t > 0).map(|t| {
                                            (dl.downloaded_bytes as f32 / t as f32).clamp(0.02, 1.0)
                                        });
                                        paint_progress_bar(ui, frac);
                                    }
                                });
                            });
                        });
                    });
                    ui.add_space(6.0);
                }
                ui.add_space(12.0);
            }

            ui.spacing_mut().item_spacing.y = 2.0;
            for (i, entry) in tracks.iter().enumerate() {
                let it = &entry.item;
                let active = playing_id == Some(it.video_id.as_str());
                let (rect, resp) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::click());
                let hovered = resp.hovered() || ui.rect_contains_pointer(rect);
                let bg = if active {
                    ACTIVE
                } else if hovered {
                    HOVER
                } else {
                    Color32::TRANSPARENT
                };
                ui.painter()
                    .rect_filled(rect, CornerRadius::same(ROW_RADIUS), bg);
                if resp.clicked() {
                    action = Some(DownloadsAction::PlayAt(i));
                }

                let inner = rect.shrink2(vec2(10.0, 5.0));
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(inner)
                        .layout(Layout::left_to_right(Align::Center)),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        thumb(ui, &it.thumbnail, 44.0, false);

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            if hovered {
                                if icon_button(
                                    ui,
                                    regular::TRASH,
                                    tr(locale, Text::RemoveDownloadTip),
                                    16.0,
                                    DIM,
                                    false,
                                )
                                .clicked()
                                {
                                    action = Some(DownloadsAction::Remove(it.video_id.clone()));
                                }
                                if icon_button(
                                    ui,
                                    regular::PLUS,
                                    tr(locale, Text::EnqueueTip),
                                    16.0,
                                    DIM,
                                    false,
                                )
                                .clicked()
                                {
                                    action = Some(DownloadsAction::Enqueue(i));
                                }
                                if icon_button(
                                    ui,
                                    regular::QUEUE,
                                    tr(locale, Text::PlayNextTip),
                                    16.0,
                                    DIM,
                                    false,
                                )
                                .clicked()
                                {
                                    action = Some(DownloadsAction::PlayNext(i));
                                }
                            }

                            if !it.duration.is_empty() {
                                ui.add_space(4.0);
                                ui.label(RichText::new(&it.duration).size(12.5).color(MUTED));
                            }
                            ui.label(
                                RichText::new(format_bytes(entry.size_bytes))
                                    .size(11.5)
                                    .color(MUTED),
                            );
                            egui::Frame::new()
                                .fill(Color32::from_rgba_unmultiplied(
                                    ACCENT.r(),
                                    ACCENT.g(),
                                    ACCENT.b(),
                                    0x24,
                                ))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(egui::Margin::symmetric(7, 2))
                                .show(ui, |ui| {
                                    ui.label(semibold_text(
                                        tr(locale, Text::OfflineBadge),
                                        10.5,
                                        ACCENT,
                                    ));
                                });

                            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                let title_col = if active { ACCENT } else { TEXT };
                                ui.add(
                                    egui::Label::new(semibold_text(&it.title, 14.0, title_col))
                                        .truncate()
                                        .selectable(false),
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&it.artists).size(12.5).color(DIM),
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

    action
}

fn paint_progress_bar(ui: &mut Ui, fraction: Option<f32>) {
    let w = ui.available_width().max(60.0);
    let (rect, _) = ui.allocate_exact_size(vec2(w, 5.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(3), SURFACE);
    if let Some(f) = fraction {
        let filled = egui::Rect::from_min_size(rect.min, vec2(rect.width() * f, rect.height()));
        p.rect_filled(filled, CornerRadius::same(3), ACCENT);
    } else {
        let t = (ui.ctx().input(|i| i.time) as f32 * 0.9) % 1.3;
        let seg_w = rect.width() * 0.30;
        let x0 = (rect.min.x + (t - 0.30) * rect.width()).max(rect.min.x);
        let x1 = (x0 + seg_w).min(rect.max.x);
        if x1 > x0 {
            p.rect_filled(
                egui::Rect::from_min_max(egui::pos2(x0, rect.min.y), egui::pos2(x1, rect.max.y)),
                CornerRadius::same(3),
                ACCENT,
            );
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(33));
    }
}
