//! Left navigation sidebar: pages, user playlists and account controls.

use egui::{Align, CornerRadius, Layout, RichText, Sense, Ui, vec2};
use egui_phosphor::{fill, regular};

use crate::api::{AccountInfo, Item};
use crate::i18n::{Locale, Text, format_queue_title, tr};
use crate::ui::theme::{ACCENT, CARD, DIM, HOVER, MUTED, ROW_RADIUS, TEXT, border_stroke};
use crate::ui::widgets::{icon_button, icon_text, nav_item, thumb};

/// Top-level navigation destinations.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    Home,
    Explore,
    Search,
    Liked,
    Queue,
    Settings,
}

pub struct SidebarProps<'a> {
    pub active: Nav,
    pub in_subpage: bool,
    pub queue_len: usize,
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

    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        ui.label(icon_text(fill::MUSIC_NOTES, 22.0, ACCENT, true));
        ui.add_space(4.0);
        ui.label(
            RichText::new(tr(locale, Text::AppTitle))
                .size(18.0)
                .strong(),
        );
    });
    ui.add_space(14.0);

    let queue_label = if props.queue_len > 0 {
        format_queue_title(locale, props.queue_len)
    } else {
        tr(locale, Text::NavQueue).to_owned()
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
            Nav::Search,
            regular::MAGNIFYING_GLASS,
            tr(locale, Text::NavSearch).to_owned(),
        ),
        (
            Nav::Liked,
            regular::HEART,
            tr(locale, Text::NavLiked).to_owned(),
        ),
        (Nav::Queue, regular::QUEUE, queue_label),
        (
            Nav::Settings,
            regular::GEAR,
            tr(locale, Text::NavSettings).to_owned(),
        ),
    ];
    for (nav, glyph, label) in entries {
        let is_active = props.active == nav && !props.in_subpage;
        if nav_item(ui, glyph, &label, is_active).clicked() {
            action = Some(SidebarAction::Navigate(nav));
        }
    }

    // Account card + shortcut footer anchored at the bottom; playlists fill the middle.
    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
        ui.add_space(4.0);
        ui.label(
            RichText::new(tr(locale, Text::ShortcutsHint))
                .size(11.0)
                .color(MUTED),
        );
        ui.add_space(8.0);

        account_footer(ui, props.signed_in, props.account, locale, &mut action);
        ui.add_space(10.0);

        // Middle area: "Your playlists" (shown when signed in and loaded)
        if !props.playlists.is_empty() {
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                ui.separator();
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(tr(locale, Text::YourPlaylists))
                            .size(11.0)
                            .strong()
                            .color(MUTED),
                    );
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
            });
        }
    });

    action
}

fn account_footer(
    ui: &mut Ui,
    signed_in: bool,
    account: Option<&AccountInfo>,
    locale: Locale,
    action: &mut Option<SidebarAction>,
) {
    if !signed_in {
        ui.horizontal(|ui| {
            let w = ui.available_width();
            let btn = egui::Button::new(
                RichText::new(format!(
                    "{}  {}",
                    regular::SIGN_IN,
                    tr(locale, Text::SignInButton)
                ))
                .color(egui::Color32::WHITE)
                .strong()
                .size(13.5),
            )
            .fill(ACCENT)
            .corner_radius(CornerRadius::same(18))
            .min_size(vec2(w, 36.0));
            if ui.add(btn).clicked() {
                *action = Some(SidebarAction::OpenSignIn);
            }
        });
        return;
    }

    egui::Frame::new()
        .fill(CARD)
        .stroke(border_stroke())
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(8, 7))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if let Some(acc) = account {
                    thumb(ui, &acc.avatar, 30.0, true);
                    ui.vertical(|ui| {
                        ui.set_max_width((ui.available_width() - 36.0).max(50.0));
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.add(
                            egui::Label::new(RichText::new(&acc.name).strong().size(13.0))
                                .truncate(),
                        );
                        if !acc.handle.is_empty() {
                            ui.add(
                                egui::Label::new(RichText::new(&acc.handle).size(11.5).color(DIM))
                                    .truncate(),
                            );
                        }
                    });
                } else {
                    ui.label(icon_text(regular::USER_CIRCLE, 24.0, DIM, false));
                    ui.label(
                        RichText::new(tr(locale, Text::StatusSignedIn))
                            .size(12.5)
                            .color(TEXT),
                    );
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(
                        ui,
                        regular::SIGN_OUT,
                        tr(locale, Text::SignOutTip),
                        16.0,
                        DIM,
                        false,
                    )
                    .clicked()
                    {
                        *action = Some(SidebarAction::SignOut);
                    }
                });
            });
        });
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
