//! Search page: query bar, filter chips and result list.

use egui::{CornerRadius, Key, RichText, Ui, vec2};
use egui_phosphor::regular;

use crate::api::{Filter, Item};
use crate::i18n::{Locale, Text, tr, tr_filter};
use crate::ui::theme::{CARD, DIM, MUTED, border_stroke};
use crate::ui::widgets::{ListProps, RowAction, chip, icon_button, icon_text, list_page};

/// Output produced by rendering the search page for one frame.
pub struct SearchOutcome {
    pub submit: bool,
    pub action: Option<RowAction>,
}

/// Renders the search bar, filter chips and result list.
#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut Ui,
    query: &mut String,
    filter: &mut Filter,
    focus_search: &mut bool,
    has_searched: bool,
    title: &str,
    items: &[Item],
    loading: bool,
    error: Option<&str>,
    current_video_id: Option<&str>,
    locale: Locale,
) -> SearchOutcome {
    let mut submit = false;
    egui::Frame::new()
        .fill(CARD)
        .stroke(border_stroke())
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(icon_text(regular::MAGNIFYING_GLASS, 17.0, MUTED, false));
                let clear_w = if query.is_empty() { 0.0 } else { 32.0 };
                let edit = egui::TextEdit::singleline(query)
                    .hint_text(tr(locale, Text::SearchPlaceholder))
                    .frame(false)
                    .desired_width((ui.available_width() - clear_w - 8.0).max(80.0))
                    .margin(vec2(4.0, 4.0))
                    .font(egui::TextStyle::Body);
                let resp = ui.add(edit);
                if std::mem::take(focus_search) {
                    resp.request_focus();
                }
                if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    submit = true;
                }
                if !query.is_empty()
                    && icon_button(
                        ui,
                        regular::X,
                        tr(locale, Text::SearchButtonTip),
                        15.0,
                        DIM,
                        false,
                    )
                    .clicked()
                {
                    query.clear();
                    *focus_search = true;
                }
            });
        });

    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for f in Filter::ALL {
            if chip(ui, tr_filter(locale, f), *filter == f).clicked() && *filter != f {
                *filter = f;
                submit = true;
            }
        }
    });
    ui.add_space(10.0);

    if !has_searched {
        ui.centered_and_justified(|ui| {
            ui.label(
                RichText::new(tr(locale, Text::SearchEmptyHint))
                    .color(DIM)
                    .size(15.5),
            );
        });
        return SearchOutcome {
            submit,
            action: None,
        };
    }

    let action = list_page(
        ui,
        ListProps {
            title,
            items,
            loading,
            error,
            current_video_id,
            locale,
        },
    );
    SearchOutcome { submit, action }
}
