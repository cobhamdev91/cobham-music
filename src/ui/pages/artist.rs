//! Rich Artist profile page: hero banner, Play/Shuffle/Radio pills, Top songs,
//! Albums/Singles/Related carousels, and full artist biography.

use egui::{Align, Color32, CornerRadius, Layout, Rect, RichText, Sense, Ui, pos2, vec2};
use egui_phosphor::{fill, regular};

use crate::api::{ArtistPage, Item, ShelfStyle, sized_thumbnail};
use crate::i18n::{Locale, Text, tr};
use crate::ui::theme::{DIM, ERROR, SURFACE, TEXT, bold_text, semibold_text};
use crate::ui::widgets::{RowAction, card_frame, fill_uv, item_row, media_card, pill_button};

pub struct ArtistPageProps<'a> {
    pub page: Option<&'a ArtistPage>,
    pub seed_title: &'a str,
    pub loading: bool,
    pub error: Option<&'a str>,
    pub current_video_id: Option<&'a str>,
    pub locale: Locale,
}

pub enum ArtistPageAction {
    PlayTop(usize),
    ShuffleTop,
    StartRadio,
    ShowAllTop(String),
    TopRow(RowAction),
    OpenItem(Item),
}

pub fn show(ui: &mut Ui, props: ArtistPageProps<'_>) -> Option<ArtistPageAction> {
    let locale = props.locale;
    if props.loading && props.page.is_none() {
        ui.centered_and_justified(|ui| ui.add(egui::Spinner::new().size(28.0)));
        return None;
    }
    if let Some(err) = props.error {
        ui.colored_label(ERROR, err);
        return None;
    }
    let Some(page) = props.page else {
        ui.label(bold_text(props.seed_title, 22.0, TEXT));
        return None;
    };

    let mut action = None;
    egui::ScrollArea::vertical()
        .id_salt(("artist_page", &page.artist_id))
        .auto_shrink(false)
        .show(ui, |ui| {
            // Hero banner with bottom gradient scrim & artist stats.
            let w = ui.available_width().max(240.0);
            let hero_h = (w * 0.30).clamp(180.0, 310.0).round();
            let (hero, _) = ui.allocate_exact_size(vec2(w, hero_h), Sense::hover());
            ui.painter()
                .rect_filled(hero, CornerRadius::same(12), SURFACE);
            if !page.banner.is_empty() {
                let ppp = ui.ctx().pixels_per_point().max(1.0);
                let req_w = (w * ppp).round().clamp(720.0, 1440.0) as u32;
                let req_h = (hero_h * ppp).round().clamp(320.0, 640.0) as u32;
                let sized = sized_thumbnail(&page.banner, req_w, req_h);
                if let Ok(egui::load::TexturePoll::Ready { texture }) =
                    egui::Image::new(&sized).load_for_size(ui.ctx(), hero.size())
                {
                    let uv = fill_uv(texture.size.x, texture.size.y, w / hero_h.max(1.0));
                    egui::Image::from_texture(texture)
                        .uv(uv)
                        .corner_radius(CornerRadius::same(12))
                        .paint_at(ui, hero);
                }
            }

            paint_bottom_scrim(ui, hero);
            let text_rect = Rect::from_min_max(
                pos2(hero.min.x + 22.0, hero.max.y - 110.0),
                pos2(hero.max.x - 22.0, hero.max.y - 16.0),
            );
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(text_rect)
                    .layout(Layout::bottom_up(Align::Min)),
                |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    let stats = match (
                        page.monthly_audience.is_empty(),
                        page.subscribers.is_empty(),
                    ) {
                        (false, false) => format!(
                            "{} · {} {}",
                            page.monthly_audience,
                            page.subscribers,
                            tr(locale, Text::SubscribersLabel)
                        ),
                        (false, true) => page.monthly_audience.clone(),
                        (true, false) => format!(
                            "{} {}",
                            page.subscribers,
                            tr(locale, Text::SubscribersLabel)
                        ),
                        (true, true) => String::new(),
                    };
                    if !stats.is_empty() {
                        ui.label(
                            RichText::new(stats)
                                .size(13.5)
                                .color(Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0xd4)),
                        );
                    }
                    let title = if page.name.is_empty() {
                        props.seed_title
                    } else {
                        page.name.as_str()
                    };
                    ui.add(egui::Label::new(bold_text(title, 34.0, Color32::WHITE)).truncate());
                },
            );

            ui.add_space(14.0);

            // Action pills: Play, Shuffle, Radio
            if !page.top_songs.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    if pill_button(ui, tr(locale, Text::PlayAll), Some(fill::PLAY), true).clicked()
                    {
                        action = Some(ArtistPageAction::PlayTop(0));
                    }
                    if pill_button(
                        ui,
                        tr(locale, Text::ShuffleBtn),
                        Some(regular::SHUFFLE),
                        false,
                    )
                    .clicked()
                    {
                        action = Some(ArtistPageAction::ShuffleTop);
                    }
                    if pill_button(
                        ui,
                        tr(locale, Text::StartRadioBtn),
                        Some(regular::RADIO),
                        false,
                    )
                    .clicked()
                    {
                        action = Some(ArtistPageAction::StartRadio);
                    }
                });
                ui.add_space(20.0);

                // Top songs section
                ui.horizontal(|ui| {
                    ui.label(bold_text(tr(locale, Text::ArtistTopSongs), 20.0, TEXT));
                    if !page.top_songs_browse_id.is_empty() {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if pill_button(ui, tr(locale, Text::ShowAllBtn), None, false).clicked()
                            {
                                action = Some(ArtistPageAction::ShowAllTop(
                                    page.top_songs_browse_id.clone(),
                                ));
                            }
                        });
                    }
                });
                ui.add_space(8.0);
                for (i, it) in page.top_songs.iter().enumerate().take(10) {
                    let cur = it.playable() && Some(it.video_id.as_str()) == props.current_video_id;
                    if let Some(a) = item_row(ui, i, it, cur, false, locale) {
                        action = Some(ArtistPageAction::TopRow(a));
                    }
                }
                ui.add_space(22.0);
            }

            // Albums, Singles & EPs, Videos, Fans might also like
            for (s_idx, shelf) in page.shelves.iter().enumerate() {
                if shelf.items.is_empty() {
                    continue;
                }
                ui.label(bold_text(&shelf.title, 20.0, TEXT));
                ui.add_space(10.0);
                match shelf.style {
                    ShelfStyle::Cards => {
                        egui::ScrollArea::horizontal()
                            .id_salt(("artist_shelf", &page.artist_id, s_idx))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 16.0;
                                    for it in &shelf.items {
                                        let active = it.playable()
                                            && Some(it.video_id.as_str()) == props.current_video_id;
                                        if media_card(ui, it, active).clicked() {
                                            action = Some(ArtistPageAction::OpenItem(it.clone()));
                                        }
                                    }
                                });
                            });
                    }
                    ShelfStyle::Songs => {
                        for (i, it) in shelf.items.iter().enumerate() {
                            let cur = it.playable()
                                && Some(it.video_id.as_str()) == props.current_video_id;
                            if let Some(RowAction::Open(_)) =
                                item_row(ui, i, it, cur, false, locale)
                            {
                                action = Some(ArtistPageAction::OpenItem(it.clone()));
                            }
                        }
                    }
                }
                ui.add_space(22.0);
            }

            // Full biography
            if !page.description.is_empty() {
                card_frame().show(ui, |ui| {
                    ui.label(semibold_text(tr(locale, Text::AboutArtist), 15.0, TEXT));
                    ui.add_space(8.0);
                    ui.add(
                        egui::Label::new(RichText::new(&page.description).size(13.5).color(DIM))
                            .wrap(),
                    );
                });
                ui.add_space(16.0);
            }
        });

    action
}

fn paint_bottom_scrim(ui: &Ui, rect: Rect) {
    let scrim_h = rect.height() * 0.65;
    let mut mesh = egui::epaint::Mesh::default();
    let v = |x, y, color| egui::epaint::Vertex {
        pos: pos2(x, y),
        uv: egui::epaint::WHITE_UV,
        color,
    };
    let y_top = rect.max.y - scrim_h;
    mesh.vertices
        .push(v(rect.min.x, y_top, Color32::TRANSPARENT));
    mesh.vertices
        .push(v(rect.max.x, y_top, Color32::TRANSPARENT));
    mesh.vertices
        .push(v(rect.min.x, rect.max.y, Color32::from_black_alpha(225)));
    mesh.vertices
        .push(v(rect.max.x, rect.max.y, Color32::from_black_alpha(225)));
    mesh.indices.extend_from_slice(&[0, 1, 2, 1, 3, 2]);
    ui.painter().add(egui::Shape::mesh(mesh));
}
