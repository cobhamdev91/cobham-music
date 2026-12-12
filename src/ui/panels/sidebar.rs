//! Left navigation sidebar inspired by ytm-rs: brand, nav, playlists and pinned Settings.

use egui::{Align, Color32, CornerRadius, FontId, Layout, RichText, Sense, Ui, vec2};
use egui_phosphor::{fill, regular};

use crate::api::{AccountInfo, Item};
use crate::i18n::{Locale, Text, format_queue_title, tr};
use crate::ui::theme::{
    ACCENT, DIM, HOVER, MUTED, ROW_RADIUS, SURFACE, TEXT, bold_text, icon_fill_family,
    semibold_text,
};
use crate::ui::widgets::{icon_button, nav_item, thumb};

/// Top-level navigation destinations.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    Home,
    Explore,
    Search,
    Library,
    Downloads,
    Queue,
    Settings,
}

pub struct SidebarProps<'a> {
    pub active: Nav,
    pub in_subpage: bool,
    pub queue_len: usize,
    pub downloads_len: usize,
    pub active_downloads_len: usize,
    pub signed_in: bool,
    pub account: Option<&'a AccountInfo>,
    pub playlists: &'a [Item],
    pub locale: Locale,
}

pub enum SidebarAction {
    Navigate(Nav),
    OpenPlaylist(usize),
    OpenSignIn,
    SignOut,
}

pub fn show(ui: &mut Ui, props: SidebarProps<'_>) -> Option<SidebarAction> {
    let mut action = None;
    let locale = props.locale;

    // Brand mark: circular coral icon + bold wordmark
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        let (rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 13.0, ACCENT);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            fill::MUSIC_NOTES,
            FontId::new(14.5, icon_fill_family()),
            Color32::WHITE,
        );
        ui.add_space(4.0);
        ui.label(bold_text(tr(locale, Text::AppTitle), 16.5, TEXT));
    });
    ui.add_space(14.0);

    let queue_label = if props.queue_len > 0 {
        format_queue_title(locale, props.queue_len)
    } else {
        tr(locale, Text::NavQueue).to_owned()
    };
    let dl_label = match (props.downloads_len, props.active_downloads_len) {
        (0, 0) => tr(locale, Text::NavDownloads).to_owned(),
        (d, 0) => format!("{} ({d})", tr(locale, Text::NavDownloads)),
        (0, a) => format!("{} (↓{a})", tr(locale, Text::NavDownloads)),
        (d, a) => format!("{} ({d} · ↓{a})", tr(locale, Text::NavDownloads)),
    };

    let entries = [
        (
            Nav::Home,
            regular::HOUSE,
            tr(locale, Text::NavHome).to_owned(),
        ),
        (
            Nav::Explore,
            regular::COMPASS,
            tr(locale, Text::NavExplore).to_owned(),
        ),
        (
            Nav::Library,
            regular::BOOKS,
            tr(locale, Text::NavLibrary).to_owned(),
        ),
        (Nav::Downloads, regular::DOWNLOAD_SIMPLE, dl_label),
        (Nav::Queue, regular::QUEUE, queue_label),
    ];
    for (nav, glyph, label) in entries {
        let is_active = props.active == nav && !props.in_subpage;
        if nav_item(ui, glyph, &label, is_active).clicked() {
            action = Some(SidebarAction::Navigate(nav));
        }
    }

    ui.add_space(10.0);

    // Settings pinned cleanly to the bottom; playlists / subtle sign-in fill the middle.
    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
        ui.add_space(4.0);
        let settings_active = props.active == Nav::Settings && !props.in_subpage;
        if nav_item(
            ui,
            regular::GEAR,
            tr(locale, Text::NavSettings),
            settings_active,
        )
        .clicked()
        {
            action = Some(SidebarAction::Navigate(Nav::Settings));
        }
        if props.signed_in
            && let Some(acc) = props.account
        {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                thumb(ui, &acc.avatar, 24.0, true);
                ui.vertical(|ui| {
                    ui.set_max_width((ui.available_width() - 36.0).max(50.0));
                    ui.add(egui::Label::new(semibold_text(&acc.name, 12.5, TEXT)).truncate());
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(
                        ui,
                        regular::SIGN_OUT,
                        tr(locale, Text::SignOutTip),
                        15.0,
                        DIM,
                        false,
                    )
                    .clicked()
                    {
                        action = Some(SidebarAction::SignOut);
                    }
                });
            });
        }
        ui.add_space(6.0);

        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            ui.separator();
            ui.add_space(10.0);
            if !props.signed_in {
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(tr(locale, Text::SignInToSeePlaylists))
                            .size(12.0)
                            .color(DIM),
                    );
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    let btn = egui::Button::new(semibold_text(
                        format!(
                            "{}  {}",
                            regular::USER_CIRCLE,
                            tr(locale, Text::SignInButton)
                        ),
                        12.5,
                        TEXT,
                    ))
                    .fill(SURFACE)
                    .stroke(egui::Stroke::NONE)
                    .corner_radius(CornerRadius::same(16))
                    .min_size(vec2(96.0, 32.0));
                    if ui.add(btn).clicked() {
                        action = Some(SidebarAction::OpenSignIn);
                    }
                });
            } else if !props.playlists.is_empty() {
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.label(semibold_text(tr(locale, Text::YourPlaylists), 11.0, MUTED));
                });
                ui.add_space(4.0);
                egui::ScrollArea::vertical()
                    .id_salt("sidebar_playlists")
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        for (i, pl) in props.playlists.iter().enumerate() {
                            if playlist_row(ui, pl).clicked() {
                                action = Some(SidebarAction::OpenPlaylist(i));
                            }
                        }
                    });
            }
        });
    });

    action
}

fn playlist_row(ui: &mut Ui, pl: &Item) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(ROW_RADIUS), HOVER);
    }
    let inner = rect.shrink2(vec2(8.0, 4.0));
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            thumb(ui, &pl.thumbnail, 26.0, false);
            ui.add(
                egui::Label::new(RichText::new(&pl.title).size(13.0).color(DIM))
                    .truncate()
                    .selectable(false),
            );
        },
    );
    resp
}
