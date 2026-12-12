//! Settings page: account cookie, yt-dlp flags and language preference.

use egui::{CornerRadius, RichText, Ui, vec2};

use crate::config::Config;
use crate::i18n::{
    Language, Locale, Text, format_cookie_help, format_ytdlp_help, tr, tr_language, tr_quality,
};
use crate::player::SleepTimerMode;
use crate::stream::AudioQuality;
use crate::ui::theme::{CARD, DIM, TEXT, bold_text, hairline_stroke, semibold_text};
use crate::ui::widgets::{chip, pill_button};
use egui_phosphor::regular;

const SPEEDS: [f32; 5] = [0.75, 1.0, 1.25, 1.5, 2.0];
const TARGET_LANGS: [(&str, &str); 5] = [
    ("", ""),
    ("vi", "Tiếng Việt"),
    ("en", "English"),
    ("ja", "日本語"),
    ("ko", "한국어"),
];

pub struct SettingsState<'a> {
    pub signed_in: bool,
    pub language: &'a mut Language,
    pub quality: &'a mut AudioQuality,
    pub normalize_volume: &'a mut bool,
    pub playback_speed: &'a mut f32,
    pub show_lyrics_translation: &'a mut bool,
    pub show_lyrics_romanization: &'a mut bool,
    pub lyrics_target_lang: &'a mut String,
    pub sleep_remaining_mins: Option<u64>,
    pub sleep_end_of_track: bool,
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
    NormalizeChanged,
    SpeedChanged,
    LyricsPrefsChanged,
    SetSleepTimer(SleepTimerMode),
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
        if ui
            .checkbox(
                st.normalize_volume,
                semibold_text(tr(locale, Text::NormalizeVolumeLabel), 13.5, TEXT),
            )
            .changed()
        {
            action = Some(SettingsAction::NormalizeChanged);
        }
        ui.label(
            RichText::new(tr(locale, Text::NormalizeVolumeHint))
                .color(DIM)
                .size(12.0),
        );
        ui.add_space(14.0);

        ui.label(semibold_text(
            tr(locale, Text::PlaybackSpeedLabel),
            14.5,
            TEXT,
        ));
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for sp in SPEEDS {
                let selected = (*st.playback_speed - sp).abs() < 0.01;
                let lbl = format!("{sp:.2}x")
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_owned();
                let lbl = if lbl.ends_with('x') {
                    lbl
                } else {
                    format!("{lbl}x")
                };
                if chip(ui, &lbl, selected).clicked() && !selected {
                    *st.playback_speed = sp;
                    action = Some(SettingsAction::SpeedChanged);
                }
            }
        });
        ui.add_space(14.0);

        let sleep_header = match (st.sleep_remaining_mins, st.sleep_end_of_track) {
            (Some(m), _) => format!("{} ({m}m)", tr(locale, Text::SleepTimerLabel)),
            (None, true) => format!(
                "{} ({})",
                tr(locale, Text::SleepTimerLabel),
                tr(locale, Text::SleepTimerEndOfTrack)
            ),
            (None, false) => tr(locale, Text::SleepTimerLabel).to_owned(),
        };
        ui.label(semibold_text(sleep_header, 14.5, TEXT));
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            let is_off = st.sleep_remaining_mins.is_none() && !st.sleep_end_of_track;
            if chip(ui, tr(locale, Text::SleepTimerOff), is_off).clicked() {
                action = Some(SettingsAction::SetSleepTimer(SleepTimerMode::Off));
            }
            for mins in [15u64, 30, 45, 60] {
                let lbl = format!("{mins}m");
                let sel = st
                    .sleep_remaining_mins
                    .is_some_and(|r| r <= mins && r + 15 > mins);
                if chip(ui, &lbl, sel).clicked() {
                    action = Some(SettingsAction::SetSleepTimer(SleepTimerMode::Minutes(mins)));
                }
            }
            if chip(
                ui,
                tr(locale, Text::SleepTimerEndOfTrack),
                st.sleep_end_of_track,
            )
            .clicked()
            {
                action = Some(SettingsAction::SetSleepTimer(SleepTimerMode::EndOfTrack));
            }
        });
        ui.add_space(14.0);

        ui.label(semibold_text(tr(locale, Text::PanelLyrics), 14.5, TEXT));
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if ui
                .checkbox(
                    st.show_lyrics_translation,
                    semibold_text(tr(locale, Text::TranslateLyrics), 13.5, TEXT),
                )
                .changed()
            {
                action = Some(SettingsAction::LyricsPrefsChanged);
            }
            ui.add_space(12.0);
            if ui
                .checkbox(
                    st.show_lyrics_romanization,
                    semibold_text(tr(locale, Text::RomanizeLyrics), 13.5, TEXT),
                )
                .changed()
            {
                action = Some(SettingsAction::LyricsPrefsChanged);
            }
        });
        ui.add_space(6.0);
        ui.label(
            RichText::new(tr(locale, Text::LyricsTargetLang))
                .color(DIM)
                .size(12.5),
        );
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for (code, name) in TARGET_LANGS {
                let lbl = if code.is_empty() {
                    tr(locale, Text::TranslateAuto)
                } else {
                    name
                };
                let selected = st.lyrics_target_lang == code;
                if chip(ui, lbl, selected).clicked() && !selected {
                    *st.lyrics_target_lang = code.to_owned();
                    action = Some(SettingsAction::LyricsPrefsChanged);
                }
            }
        });
        ui.add_space(14.0);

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
