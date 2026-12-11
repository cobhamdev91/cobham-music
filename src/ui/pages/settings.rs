//! Settings page: account cookie, yt-dlp flags and language preference.

use egui::{CornerRadius, RichText, Ui, vec2};

use crate::config::Config;
use crate::i18n::{
    Language, Locale, Text, format_cookie_help, format_ytdlp_help, tr, tr_language, tr_quality,
};
use crate::stream::AudioQuality;
use crate::ui::theme::{CARD, DIM, TEXT, bold_text, hairline_stroke, semibold_text};
use crate::ui::widgets::{chip, pill_button};
use egui_phosphor::regular;

pub struct SettingsState<'a> {
    pub signed_in: bool,
    pub language: &'a mut Language,
    pub quality: &'a mut AudioQuality,
    pub eq_enabled: bool,
    pub cookie_edit: &'a mut String,
    pub args_edit: &'a mut String,
    pub save_msg: &'a str,
    pub locale: Locale,
}

pub enum SettingsAction {
    Save,
    LanguageChanged,
    QualityChanged,
    OpenEq,
    OpenSignIn,
    SignOut,
}

pub fn show(ui: &mut Ui, st: SettingsState<'_>) -> Option<SettingsAction> {
    let mut action = None;
    let locale = st.locale;

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.label(bold_text(tr(locale, Text::SettingsTitle), 22.0, TEXT));
        ui.add_space(8.0);
        let status = if st.signed_in {
            tr(locale, Text::StatusSignedIn)
        } else {
            tr(locale, Text::StatusSignedOut)
        };
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("{}: {status}", tr(locale, Text::AccountLabel)))
                    .color(DIM)
                    .size(13.5),
            );
            ui.add_space(10.0);
            if st.signed_in {
                if pill_button(ui, tr(locale, Text::SignOutButton), None, false).clicked() {
                    action = Some(SettingsAction::SignOut);
                }
            } else if pill_button(ui, tr(locale, Text::SignInButton), None, true).clicked() {
                action = Some(SettingsAction::OpenSignIn);
            }
        });
        ui.add_space(18.0);

        ui.label(semibold_text(tr(locale, Text::LanguageLabel), 14.5, TEXT));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            for lang in Language::ALL {
                if chip(ui, tr_language(locale, lang), *st.language == lang).clicked()
                    && *st.language != lang
                {
                    *st.language = lang;
                    action = Some(SettingsAction::LanguageChanged);
                }
            }
        });
        ui.add_space(20.0);

        ui.label(semibold_text(
            tr(locale, Text::AudioQualityLabel),
            14.5,
            TEXT,
        ));
        ui.label(
            RichText::new(tr(locale, Text::QualityHint))
                .color(DIM)
                .size(12.5),
        );
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for q in AudioQuality::ALL {
                if chip(ui, tr_quality(locale, q), *st.quality == q).clicked() && *st.quality != q {
                    *st.quality = q;
                    action = Some(SettingsAction::QualityChanged);
                }
            }
        });
        ui.add_space(12.0);
        if pill_button(
            ui,
            tr(locale, Text::OpenEqualizerBtn),
            Some(regular::SLIDERS_HORIZONTAL),
            st.eq_enabled,
        )
        .clicked()
        {
            action = Some(SettingsAction::OpenEq);
        }
        ui.add_space(20.0);

        ui.label(semibold_text(tr(locale, Text::CookieLabel), 14.5, TEXT));
        ui.label(
            RichText::new(format_cookie_help(locale, &Config::path()))
                .color(DIM)
                .size(12.5),
        );
        ui.add_space(4.0);
        styled_input(ui, st.cookie_edit, tr(locale, Text::CookieHint), true);
        ui.add_space(18.0);

        ui.label(semibold_text(tr(locale, Text::YtdlpLabel), 14.5, TEXT));
        ui.label(
            RichText::new(format_ytdlp_help(locale))
                .color(DIM)
                .size(12.5),
        );
        ui.add_space(4.0);
        styled_input(ui, st.args_edit, tr(locale, Text::YtdlpHint), false);
        ui.add_space(20.0);

        ui.horizontal(|ui| {
            if pill_button(ui, tr(locale, Text::SaveButton), None, true).clicked() {
                action = Some(SettingsAction::Save);
            }
            if !st.save_msg.is_empty() {
                ui.add_space(8.0);
                ui.label(RichText::new(st.save_msg).color(DIM));
            }
        });
        ui.add_space(24.0);
        ui.separator();
        ui.add_space(10.0);
        ui.label(
            RichText::new(tr(locale, Text::ShortcutsHint))
                .size(12.0)
                .color(DIM),
        );
    });
    action
}

fn styled_input(ui: &mut Ui, buf: &mut String, hint: &str, secret: bool) {
    egui::Frame::new()
        .fill(CARD)
        .stroke(hairline_stroke())
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::singleline(buf)
                    .password(secret)
                    .frame(false)
                    .hint_text(hint)
                    .desired_width(f32::INFINITY)
                    .margin(vec2(2.0, 2.0)),
            );
        });
}
