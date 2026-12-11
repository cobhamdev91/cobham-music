//! Search results page: filter chips and results (search input lives in the global top bar).

use egui::{RichText, Ui};

use crate::api::{Filter, Item};
use crate::i18n::{Locale, Text, tr, tr_filter};
use crate::ui::theme::DIM;
use crate::ui::widgets::{ListProps, RowAction, chip, list_page};

pub struct SearchOutcome {
    pub filter_changed: bool,
    pub action: Option<RowAction>,
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut Ui,
    filter: &mut Filter,
    has_searched: bool,
    title: &str,
    items: &[Item],
    loading: bool,
    error: Option<&str>,
    current_video_id: Option<&str>,
    locale: Locale,
) -> SearchOutcome {
    let mut filter_changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for f in Filter::ALL {
            if chip(ui, tr_filter(locale, f), *filter == f).clicked() && *filter != f {
                *filter = f;
                filter_changed = true;
            }
        }
    });
    ui.add_space(14.0);

    if !has_searched {
        ui.centered_and_justified(|ui| {
            ui.label(
                RichText::new(tr(locale, Text::SearchEmptyHint))
                    .color(DIM)
                    .size(15.0),
            );
        });
        return SearchOutcome {
            filter_changed,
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
    SearchOutcome {
        filter_changed,
        action,
    }
}
