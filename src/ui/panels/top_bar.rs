//! Global top bar: navigation back/refresh, translucent pill search bar and account avatar.

use egui::{Align, Color32, CornerRadius, Key, Layout, Sense, Ui, vec2};
use egui_phosphor::regular;

use crate::api::AccountInfo;
use crate::i18n::{Locale, Text, tr};
use crate::ui::theme::{DIM, MUTED, TEXT};
use crate::ui::widgets::{icon_button, icon_text, thumb};

pub struct TopBarProps<'a> {
    pub can_go_back: bool,
    pub query: &'a mut String,
    pub focus_search: &'a mut bool,
    pub signed_in: bool,
    pub account: Option<&'a AccountInfo>,
    pub locale: Locale,
}

pub enum TopBarAction {
    Back,
    Refresh,
    SubmitSearch,
    OpenSignIn,
    OpenSettings,
}

pub fn show(ui: &mut Ui, props: TopBarProps<'_>) -> Option<TopBarAction> {
    let mut action = None;
    let locale = props.locale;

    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;

        let back_col = if props.can_go_back { TEXT } else { MUTED };
        if icon_button(
            ui,
            regular::ARROW_LEFT,
            tr(locale, Text::BackTip),
            17.0,
            back_col,
            false,
        )
        .clicked()
            && props.can_go_back
        {
            action = Some(TopBarAction::Back);
        }

        if icon_button(
            ui,
            regular::ARROW_CLOCKWISE,
            tr(locale, Text::RefreshTip),
            17.0,
            DIM,
            false,
        )
        .clicked()
        {
            action = Some(TopBarAction::Refresh);
        }

        ui.add_space(6.0);

        // Translucent pill search box (max 420px wide, blends over ambient backdrop).
        let search_w = (ui.available_width() - 56.0).clamp(110.0, 420.0);
        egui::Frame::new()
            .fill(Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x12))
            .corner_radius(CornerRadius::same(18))
            .inner_margin(egui::Margin::symmetric(12, 4))
            .show(ui, |ui| {
                ui.set_width(search_w);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(icon_text(regular::MAGNIFYING_GLASS, 15.5, DIM, false));
                    let clear_w = if props.query.is_empty() { 0.0 } else { 26.0 };
                    let edit = egui::TextEdit::singleline(props.query)
                        .hint_text(tr(locale, Text::SearchPlaceholder))
                        .frame(false)
                        .desired_width((search_w - clear_w - 30.0).max(80.0))
                        .margin(vec2(2.0, 4.0))
                        .font(egui::TextStyle::Body);
                    let resp = ui.add(edit);
                    if std::mem::take(props.focus_search) {
                        resp.request_focus();
                    }
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        action = Some(TopBarAction::SubmitSearch);
                    }
                    if !props.query.is_empty()
                        && icon_button(
                            ui,
                            regular::X,
                            tr(locale, Text::PanelCloseTip),
                            13.5,
                            DIM,
                            false,
                        )
                        .clicked()
                    {
                        props.query.clear();
                        *props.focus_search = true;
                    }
                });
            });

        // Far right: circular account avatar or sign-in circle button
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if props.signed_in {
                if let Some(acc) = props.account {
                    let resp = ui
                        .allocate_ui(vec2(32.0, 32.0), |ui| {
                            let r = thumb(ui, &acc.avatar, 32.0, true);
                            ui.interact(r, ui.id().with("top_avatar"), Sense::click())
                        })
                        .inner;
                    if resp.on_hover_text(&acc.name).clicked() {
                        action = Some(TopBarAction::OpenSettings);
                    }
                } else if icon_button(
                    ui,
                    regular::USER_CIRCLE,
                    tr(locale, Text::StatusSignedIn),
                    22.0,
                    TEXT,
                    false,
                )
                .clicked()
                {
                    action = Some(TopBarAction::OpenSettings);
                }
            } else {
                let (rect, resp) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
                let bg = if resp.hovered() {
                    Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x22)
                } else {
                    Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x14)
                };
                ui.painter().circle_filled(rect.center(), 16.0, bg);
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    regular::USER,
                    egui::FontId::proportional(16.0),
                    TEXT,
                );
                if resp.on_hover_text(tr(locale, Text::SignInButton)).clicked() {
                    action = Some(TopBarAction::OpenSignIn);
                }
            }
        });
    });

    action
}
