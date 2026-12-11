//! In-app Sign-in modal: one-click import from an installed browser or manual cookie paste.

use egui::{Align, CornerRadius, Layout, RichText, Stroke, Ui, vec2};
use egui_phosphor::regular;

use crate::auth::BrowserOption;
use crate::config::Config;
use crate::i18n::{Locale, Text, format_cookie_help, tr};
use crate::ui::theme::{ACCENT, CARD, CARD_RADIUS, DIM, ERROR, SURFACE, TEXT, border_stroke};
use crate::ui::widgets::{icon_button, icon_text, pill_button};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum SignInTab {
    #[default]
    Browser,
    Manual,
}

pub struct SignInModalProps<'a> {
    pub tab: &'a mut SignInTab,
    pub browsers: &'a [BrowserOption],
    pub importing: bool,
    pub error: Option<&'a str>,
    pub cookie_edit: &'a mut String,
    pub locale: Locale,
}

pub enum SignInModalAction {
    Close,
    ImportBrowser(String),
    SaveCookie,
}

pub fn show(ctx: &egui::Context, props: SignInModalProps<'_>) -> Option<SignInModalAction> {
    let mut action = None;
    let locale = props.locale;

    // Subtle dark scrim behind the modal.
    let screen = ctx.input(|i| i.content_rect());
    egui::Area::new(egui::Id::new("sign_in_scrim"))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let resp = ui.allocate_response(screen.size(), egui::Sense::click());
            ui.painter()
                .rect_filled(screen, 0.0, egui::Color32::from_black_alpha(150));
            if resp.clicked() && !props.importing {
                action = Some(SignInModalAction::Close);
            }
        });

    egui::Window::new(tr(locale, Text::SignInDialogTitle))
        .id(egui::Id::new("sign_in_modal"))
        .order(egui::Order::Foreground)
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .fixed_size(vec2(460.0, 360.0))
        .frame(
            egui::Frame::new()
                .fill(CARD)
                .stroke(border_stroke())
                .corner_radius(CornerRadius::same(CARD_RADIUS))
                .inner_margin(egui::Margin::same(20)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tr(locale, Text::SignInDialogTitle))
                        .size(18.0)
                        .strong()
                        .color(TEXT),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !props.importing
                        && icon_button(
                            ui,
                            regular::X,
                            tr(locale, Text::PanelCloseTip),
                            16.0,
                            DIM,
                            false,
                        )
                        .clicked()
                    {
                        action = Some(SignInModalAction::Close);
                    }
                });
            });
            ui.add_space(12.0);

            // Segmented mode tabs
            egui::Frame::new()
                .fill(crate::ui::theme::BG)
                .stroke(border_stroke())
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::same(3))
                .show(ui, |ui| {
                    let w = ((ui.available_width() - 4.0) / 2.0).max(80.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        for (tab, label) in [
                            (SignInTab::Browser, tr(locale, Text::SignInFromBrowser)),
                            (SignInTab::Manual, tr(locale, Text::SignInManualCookie)),
                        ] {
                            let sel = *props.tab == tab;
                            let btn = egui::Button::new(
                                RichText::new(label).size(13.0).strong().color(if sel {
                                    TEXT
                                } else {
                                    DIM
                                }),
                            )
                            .fill(if sel {
                                SURFACE
                            } else {
                                egui::Color32::TRANSPARENT
                            })
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(7))
                            .min_size(vec2(w, 30.0));
                            if ui.add_enabled(!props.importing, btn).clicked() {
                                *props.tab = tab;
                            }
                        }
                    });
                });

            ui.add_space(14.0);

            match *props.tab {
                SignInTab::Browser => {
                    show_browser_tab(
                        ui,
                        props.browsers,
                        props.importing,
                        props.error,
                        locale,
                        &mut action,
                    );
                }
                SignInTab::Manual => {
                    show_manual_tab(ui, props.cookie_edit, props.error, locale, &mut action);
                }
            }
        });

    action
}

fn show_browser_tab(
    ui: &mut Ui,
    browsers: &[BrowserOption],
    importing: bool,
    error: Option<&str>,
    locale: Locale,
    action: &mut Option<SignInModalAction>,
) {
    ui.label(
        RichText::new(tr(locale, Text::SignInBrowserHint))
            .size(13.0)
            .color(DIM),
    );
    ui.add_space(10.0);

    if importing {
        ui.horizontal(|ui| {
            ui.add(egui::Spinner::new().size(20.0));
            ui.label(RichText::new(tr(locale, Text::SignInImporting)).color(TEXT));
        });
        return;
    }

    egui::ScrollArea::vertical()
        .max_height(180.0)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            for b in browsers {
                let fill_col = if b.detected {
                    SURFACE
                } else {
                    crate::ui::theme::BG
                };
                let btn = egui::Button::new(
                    RichText::new(format!("{}   {}", regular::BROWSER, b.label))
                        .size(14.0)
                        .color(if b.detected { TEXT } else { DIM }),
                )
                .fill(fill_col)
                .stroke(border_stroke())
                .corner_radius(CornerRadius::same(8))
                .min_size(vec2(ui.available_width(), 38.0));
                if ui.add(btn).clicked() {
                    *action = Some(SignInModalAction::ImportBrowser(b.spec.clone()));
                }
            }
        });

    if let Some(err) = error {
        ui.add_space(10.0);
        ui.colored_label(ERROR, err);
    }

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(icon_text(regular::GLOBE, 14.0, ACCENT, false));
        ui.hyperlink_to(
            RichText::new(tr(locale, Text::OpenYtmTip)).size(12.5),
            "https://music.youtube.com",
        );
    });
}

fn show_manual_tab(
    ui: &mut Ui,
    cookie_edit: &mut String,
    error: Option<&str>,
    locale: Locale,
    action: &mut Option<SignInModalAction>,
) {
    ui.label(
        RichText::new(format_cookie_help(locale, &Config::path()))
            .size(12.5)
            .color(DIM),
    );
    ui.add_space(10.0);
    egui::Frame::new()
        .fill(crate::ui::theme::BG)
        .stroke(border_stroke())
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::singleline(cookie_edit)
                    .password(true)
                    .frame(false)
                    .hint_text(tr(locale, Text::CookieHint))
                    .desired_width(f32::INFINITY)
                    .margin(vec2(2.0, 2.0)),
            );
        });
    if let Some(err) = error {
        ui.add_space(8.0);
        ui.colored_label(ERROR, err);
    }
    ui.add_space(14.0);
    if pill_button(ui, tr(locale, Text::SaveButton), None, true).clicked() {
        *action = Some(SignInModalAction::SaveCookie);
    }
}
