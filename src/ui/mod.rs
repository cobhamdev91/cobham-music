//! The window: sidebar, pages and the player bar.

mod theme;
mod widgets;

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use egui::{Align, Key, Layout, RichText, Sense, vec2};

use crate::api::{Client, Filter, Item};
use crate::config::Config;
use crate::player::Player;
use theme::{ACCENT, BAR, DIM, ERROR, SIDE};
use widgets::{RowAction, fmt_duration, icon_button, item_list};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Nav {
    Search,
    Liked,
    Queue,
    Settings,
}

/// A list page whose contents come from a background request.
#[derive(Default)]
struct ListView {
    title: String,
    items: Vec<Item>,
    loading: bool,
    error: Option<String>,
    /// Matches responses to the request that is still wanted.
    ticket: u64,
}

struct Reply {
    ticket: u64,
    result: Result<(String, Vec<Item>), String>,
}

pub struct App {
    cfg: Config,
    api: Client,
    player: Player,
    tx: Sender<Reply>,
    rx: Receiver<Reply>,
    next_ticket: u64,

    nav: Nav,
    query: String,
    filter: Filter,
    focus_search: bool,
    pending_search: bool,
    play_on_results: bool,
    search: ListView,
    liked: ListView,
    /// Albums / artists / playlists opened on top of the current page.
    pages: Vec<ListView>,

    seek_drag: Option<f32>,
    cookie_edit: String,
    args_edit: String,
    save_msg: String,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let cfg = Config::load();
        let api = Client::new(&cfg.cookie);
        let ctx = cc.egui_ctx.clone();
        let player = Player::new(
            api.clone(),
            cfg.ytdlp_args(),
            cfg.volume,
            cfg.autoplay,
            Arc::new(move || ctx.request_repaint()),
        );
        let (tx, rx) = mpsc::channel();
        // `cobham-music --search "query"` runs a search at startup.
        let args: Vec<String> = std::env::args().collect();
        let startup_query = args
            .iter()
            .position(|a| a == "--search")
            .and_then(|i| args.get(i + 1))
            .cloned();
        Self {
            play_on_results: args.iter().any(|a| a == "--play"),
            pending_search: startup_query.is_some(),
            query: startup_query.unwrap_or_default(),
            cookie_edit: cfg.cookie.clone(),
            args_edit: cfg.ytdlp_args.clone(),
            cfg,
            api,
            player,
            tx,
            rx,
            next_ticket: 0,
            nav: Nav::Search,
            filter: Filter::default(),
            focus_search: true,
            search: ListView::default(),
            liked: ListView::default(),
            pages: Vec::new(),
            seek_drag: None,
            save_msg: String::new(),
        }
    }

    /// Starts `f` on a worker thread; its result lands in `view`.
    fn request(
        &mut self,
        ctx: &egui::Context,
        view: fn(&mut Self) -> &mut ListView,
        f: impl FnOnce() -> anyhow::Result<(String, Vec<Item>)> + Send + 'static,
    ) {
        self.next_ticket += 1;
        let ticket = self.next_ticket;
        let v = view(self);
        v.ticket = ticket;
        v.loading = true;
        v.error = None;
        v.items.clear();
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        thread::spawn(move || {
            let result = f().map_err(|e| format!("{e:#}"));
            let _ = tx.send(Reply { ticket, result });
            ctx.request_repaint();
        });
    }

    fn receive(&mut self, ctx: &egui::Context) {
        while let Ok(reply) = self.rx.try_recv() {
            let view = std::iter::once(&mut self.search)
                .chain(std::iter::once(&mut self.liked))
                .chain(self.pages.iter_mut())
                .find(|v| v.ticket == reply.ticket && v.loading);
            let Some(v) = view else { continue };
            v.loading = false;
            match reply.result {
                Ok((title, items)) => {
                    theme::ensure_glyphs(
                        ctx,
                        items
                            .iter()
                            .flat_map(|i| [i.title.as_str(), i.artists.as_str()]),
                    );
                    if !title.is_empty() {
                        v.title = title;
                    }
                    v.items = items;
                }
                Err(e) => v.error = Some(e),
            }
        }
    }

    fn run_search(&mut self, ctx: &egui::Context) {
        let q = self.query.trim().to_owned();
        if q.is_empty() {
            return;
        }
        self.nav = Nav::Search;
        self.pages.clear();
        let (api, filter) = (self.api.clone(), self.filter);
        self.request(
            ctx,
            |s| &mut s.search,
            move || {
                let items = api.search(&q, filter)?;
                Ok((format!("{} for “{q}”", filter.label()), items))
            },
        );
    }

    fn open_page(&mut self, ctx: &egui::Context, item: &Item) {
        self.pages.push(ListView {
            title: item.title.clone(),
            ..ListView::default()
        });
        let (api, id) = (self.api.clone(), item.browse_id.clone());
        self.request(
            ctx,
            |s| s.pages.last_mut().unwrap(),
            move || {
                let page = api.browse(&id)?;
                Ok((page.title, page.items))
            },
        );
    }

    fn load_liked(&mut self, ctx: &egui::Context) {
        let api = self.api.clone();
        self.request(
            ctx,
            |s| &mut s.liked,
            move || {
                let page = api.liked_songs()?;
                Ok((page.title, page.items))
            },
        );
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let typing = ctx.wants_keyboard_input();
        ctx.input_mut(|i| {
            if i.consume_key(egui::Modifiers::COMMAND, Key::F) {
                self.nav = Nav::Search;
                self.pages.clear();
                self.focus_search = true;
            }
            if typing {
                return;
            }
            if i.consume_key(egui::Modifiers::NONE, Key::Space) {
                self.player.toggle_pause();
            }
            let pos = self.player.position();
            if i.consume_key(egui::Modifiers::NONE, Key::ArrowRight) {
                self.player.seek(pos + Duration::from_secs(5));
            }
            if i.consume_key(egui::Modifiers::NONE, Key::ArrowLeft) {
                self.player.seek(pos.saturating_sub(Duration::from_secs(5)));
            }
            if i.consume_key(egui::Modifiers::SHIFT, Key::ArrowRight) {
                self.player.next();
            }
            if i.consume_key(egui::Modifiers::SHIFT, Key::ArrowLeft) {
                self.player.prev();
            }
        });
    }

    fn save_settings(&mut self) {
        self.cfg.cookie = self.cookie_edit.trim().to_owned();
        self.cfg.ytdlp_args = self.args_edit.trim().to_owned();
        self.api = Client::new(&self.cfg.cookie);
        self.player.set_api(self.api.clone(), self.cfg.ytdlp_args());
        self.liked = ListView::default();
        self.save_msg = match self.cfg.save() {
            Err(e) => format!("Could not save: {e}"),
            Ok(()) if self.api.signed_in() => "Saved. Signed in with your cookie.".into(),
            Ok(()) if !self.cfg.cookie.is_empty() => {
                "Saved, but the cookie has no SAPISID, so you are not signed in.".into()
            }
            Ok(()) => "Saved. Using YouTube Music without an account.".into(),
        };
    }

    /// Persists volume/autoplay if they changed.
    fn sync_prefs(&mut self) {
        let (v, a) = (self.player.volume(), self.player.autoplay());
        if (self.cfg.volume - v).abs() > f32::EPSILON || self.cfg.autoplay != a {
            self.cfg.volume = v;
            self.cfg.autoplay = a;
            let _ = self.cfg.save();
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.player.update();
        self.receive(ctx);
        if std::mem::take(&mut self.pending_search) {
            self.run_search(ctx);
        }
        if self.play_on_results && !self.search.loading && !self.search.items.is_empty() {
            self.play_on_results = false;
            let items = self.search.items.clone();
            self.player.play_list(&items, 0);
        }
        self.shortcuts(ctx);

        egui::TopBottomPanel::bottom("player")
            .exact_height(88.0)
            .frame(
                egui::Frame::new()
                    .fill(BAR)
                    .inner_margin(egui::Margin::symmetric(16, 10)),
            )
            .show(ctx, |ui| self.player_bar(ui));

        egui::SidePanel::left("nav")
            .exact_width(210.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(SIDE)
                    .inner_margin(egui::Margin::same(10)),
            )
            .show(ctx, |ui| self.sidebar(ui));

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin {
                        left: 24,
                        right: 24,
                        top: 16,
                        bottom: 0,
                    }),
            )
            .show(ctx, |ui| {
                if let Some(err) = self.player.audio_error() {
                    ui.colored_label(ERROR, format!("Audio unavailable: {err}"));
                }
                if !self.pages.is_empty() {
                    self.page_view(ui);
                    return;
                }
                match self.nav {
                    Nav::Search => self.search_view(ui),
                    Nav::Liked => {
                        if self.liked.ticket == 0 {
                            self.load_liked(ui.ctx());
                        }
                        let action = list_page(ui, &self.liked, self.player.current());
                        self.apply(ui.ctx(), ListRef::Liked, action);
                    }
                    Nav::Queue => self.queue_view(ui),
                    Nav::Settings => self.settings_view(ui),
                }
            });

        if self.player.playing() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        if log::log_enabled!(log::Level::Debug) {
            use std::sync::atomic::{AtomicU64, Ordering};
            static FRAMES: AtomicU64 = AtomicU64::new(0);
            let n = FRAMES.fetch_add(1, Ordering::Relaxed);
            if n % 20 == 0 {
                log::debug!("frame {n} at {:.1}s, repaint causes: {:?}", ctx.input(|i| i.time), ctx.repaint_causes());
            }
        }
        self.sync_prefs();
    }
}

#[derive(Clone, Copy)]
enum ListRef {
    Search,
    Liked,
    Page,
}

impl App {
    fn list(&self, which: ListRef) -> &ListView {
        match which {
            ListRef::Search => &self.search,
            ListRef::Liked => &self.liked,
            ListRef::Page => self.pages.last().unwrap(),
        }
    }

    fn apply(&mut self, ctx: &egui::Context, which: ListRef, action: Option<RowAction>) {
        let Some(action) = action else { return };
        let items = &self.list(which).items;
        match action {
            RowAction::PlayAll => {
                let items = items.clone();
                self.player.play_list(&items, 0);
            }
            RowAction::Open(i) => {
                let item = items[i].clone();
                if item.playable() {
                    let items = items.clone();
                    self.player.play_list(&items, i);
                } else if !item.browse_id.is_empty() {
                    self.open_page(ctx, &item);
                }
            }
            RowAction::PlayNext(i) => {
                let item = items[i].clone();
                self.player.play_next(item);
            }
            RowAction::Enqueue(i) => {
                let item = items[i].clone();
                self.player.enqueue(item);
            }
            RowAction::Remove(_) => {}
        }
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            ui.label(RichText::new("♫").size(26.0).color(ACCENT));
            ui.label(RichText::new("Cobham Music").size(19.0).strong());
        });
        ui.add_space(18.0);
        let entries = [
            (Nav::Search, "🔍", "Search"),
            (Nav::Liked, "👍", "Liked songs"),
            (Nav::Queue, "☰", "Queue"),
            (Nav::Settings, "⚙", "Settings"),
        ];
        for (nav, icon, name) in entries {
            let label = if nav == Nav::Queue && !self.player.queue().is_empty() {
                format!("{name}  ({})", self.player.queue().len())
            } else {
                name.to_owned()
            };
            if widgets::nav_item(ui, icon, &label, self.nav == nav && self.pages.is_empty())
                .clicked()
            {
                self.nav = nav;
                self.pages.clear();
                if nav == Nav::Search {
                    self.focus_search = true;
                }
            }
        }
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(4.0);
            let hint = "Space  play / pause\nLeft / Right  seek 5 s\nShift + Left / Right  prev / next\nCtrl + F  search";
            ui.label(RichText::new(hint).size(11.5).color(DIM));
        });
    }

    fn search_view(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut submit = false;
        ui.horizontal(|ui| {
            let edit = egui::TextEdit::singleline(&mut self.query)
                .hint_text("Search songs, albums, artists…")
                .desired_width(ui.available_width() - 48.0)
                .margin(vec2(12.0, 9.0))
                .font(egui::TextStyle::Body);
            let resp = ui.add(edit);
            if std::mem::take(&mut self.focus_search) {
                resp.request_focus();
            }
            if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                submit = true;
            }
            if icon_button(ui, "🔍", "Search", 18.0).clicked() {
                submit = true;
            }
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            for f in Filter::ALL {
                if widgets::chip(ui, f.label(), self.filter == f).clicked() && self.filter != f {
                    self.filter = f;
                    submit = true;
                }
            }
        });
        ui.add_space(6.0);
        if submit {
            self.run_search(&ctx);
        }
        if self.search.ticket == 0 {
            ui.centered_and_justified(|ui| {
                ui.label(
                    RichText::new("Search YouTube Music to start listening")
                        .color(DIM)
                        .size(16.0),
                );
            });
            return;
        }
        let action = list_page(ui, &self.search, self.player.current());
        self.apply(&ctx, ListRef::Search, action);
    }

    fn page_view(&mut self, ui: &mut egui::Ui) {
        if icon_button(ui, "⬅", "Back", 18.0).clicked() {
            self.pages.pop();
            return;
        }
        let action = list_page(ui, self.pages.last().unwrap(), self.player.current());
        self.apply(ui.ctx(), ListRef::Page, action);
    }

    fn queue_view(&mut self, ui: &mut egui::Ui) {
        let q = self.player.queue();
        let mut clear = false;
        ui.horizontal(|ui| {
            ui.heading(format!("Queue ({})", q.len()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !q.is_empty() && widgets::pill_button(ui, "Clear", false).clicked() {
                    clear = true;
                }
            });
        });
        ui.add_space(8.0);
        if q.is_empty() {
            ui.label(RichText::new("The queue is empty. Add songs from search.").color(DIM));
            return;
        }
        let current = q.current_index();
        let action = item_list(ui, q.items(), |i, _| Some(i) == current, true);
        if clear {
            self.player.clear();
        }
        match action {
            Some(RowAction::Open(i)) => self.player.jump(i),
            Some(RowAction::Remove(i)) => self.player.remove(i),
            _ => {}
        }
    }

    fn settings_view(&mut self, ui: &mut egui::Ui) {
        ui.heading("Settings");
        ui.add_space(12.0);
        let status = if self.api.signed_in() {
            "Signed in (cookie)"
        } else {
            "Not signed in"
        };
        ui.label(RichText::new(format!("Account: {status}")).color(DIM));
        ui.add_space(16.0);

        ui.label(RichText::new("YouTube Music cookie").strong());
        ui.label(
            RichText::new(format!(
                "Open music.youtube.com signed in, press F12 › Network, select any request to \
                 music.youtube.com and copy its whole “Cookie” request header here. \
                 It is stored only in {}.",
                Config::path().display()
            ))
            .color(DIM)
            .size(13.0),
        );
        ui.add(
            egui::TextEdit::singleline(&mut self.cookie_edit)
                .password(true)
                .hint_text("SAPISID=…; __Secure-3PAPISID=…; …")
                .desired_width(f32::INFINITY)
                .margin(vec2(10.0, 8.0)),
        );
        ui.add_space(18.0);

        ui.label(RichText::new("Extra yt-dlp arguments").strong());
        ui.label(
            RichText::new(
                "Optional, e.g. --cookies-from-browser firefox (helps with age-restricted songs).",
            )
            .color(DIM)
            .size(13.0),
        );
        ui.add(
            egui::TextEdit::singleline(&mut self.args_edit)
                .hint_text("--cookies-from-browser firefox")
                .desired_width(f32::INFINITY)
                .margin(vec2(10.0, 8.0)),
        );
        ui.add_space(18.0);
        ui.horizontal(|ui| {
            if widgets::pill_button(ui, "Save", true).clicked() {
                self.save_settings();
            }
            ui.label(RichText::new(&self.save_msg).color(DIM));
        });
    }

    fn player_bar(&mut self, ui: &mut egui::Ui) {
        let full = ui.available_rect_before_wrap();
        let w = full.width();
        let (left_w, mid_w) = (w * 0.30, w * 0.42);
        let right_w = w - left_w - mid_w;
        let h = full.height();

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            // Now playing
            ui.allocate_ui_with_layout(
                vec2(left_w, h),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    let Some(cur) = self.player.current().cloned() else {
                        ui.label(RichText::new("Nothing playing").color(DIM));
                        return;
                    };
                    widgets::thumb(ui, &cur.thumbnail, 58.0, false);
                    ui.vertical(|ui| {
                        ui.add_space(6.0);
                        ui.add(
                            egui::Label::new(RichText::new(&cur.title).strong().size(15.0))
                                .truncate(),
                        );
                        let (text, color) = match (self.player.error(), self.player.loading()) {
                            (Some(e), _) => (e.to_owned(), ERROR),
                            (None, true) => ("Loading…".to_owned(), DIM),
                            _ => (cur.artists.clone(), DIM),
                        };
                        ui.add(
                            egui::Label::new(RichText::new(text).color(color).size(13.0))
                                .truncate(),
                        );
                    });
                },
            );

            // Transport + seek bar
            ui.allocate_ui_with_layout(vec2(mid_w, h), Layout::top_down(Align::Center), |ui| {
                ui.horizontal(|ui| {
                    let bw = 3.0 * 40.0 + 2.0 * 12.0;
                    ui.add_space((ui.available_width() - bw) / 2.0);
                    ui.spacing_mut().item_spacing.x = 12.0;
                    if icon_button(ui, "⏮", "Previous (Shift+←)", 20.0).clicked() {
                        self.player.prev();
                    }
                    let (icon, tip) = if self.player.playing() {
                        ("⏸", "Pause (Space)")
                    } else {
                        ("▶", "Play (Space)")
                    };
                    if widgets::play_button(ui, icon).on_hover_text(tip).clicked() {
                        self.player.toggle_pause();
                    }
                    if icon_button(ui, "⏭", "Next (Shift+→)", 20.0).clicked() {
                        self.player.next();
                    }
                });
                ui.horizontal(|ui| {
                    let dur = self.player.duration().as_secs_f32();
                    let pos = self.player.position().as_secs_f32();
                    let mut v = self.seek_drag.unwrap_or(pos);
                    ui.add_sized(
                        [44.0, 16.0],
                        egui::Label::new(RichText::new(fmt_duration(v)).size(12.0).color(DIM)),
                    );
                    ui.spacing_mut().slider_width = (ui.available_width() - 52.0).max(40.0);
                    let resp = ui.add_enabled(
                        dur > 0.0,
                        egui::Slider::new(&mut v, 0.0..=dur.max(1.0)).show_value(false),
                    );
                    if resp.dragged() {
                        self.seek_drag = Some(v);
                    } else if resp.drag_stopped() || resp.changed() {
                        self.seek_drag = None;
                        self.player.seek(Duration::from_secs_f32(v));
                    }
                    ui.add_sized(
                        [44.0, 16.0],
                        egui::Label::new(RichText::new(fmt_duration(dur)).size(12.0).color(DIM)),
                    );
                });
            });

            // Volume + autoplay
            ui.allocate_ui_with_layout(
                vec2(right_w, h),
                Layout::right_to_left(Align::Center),
                |ui| {
                    let mut vol = self.player.volume();
                    ui.spacing_mut().slider_width = 100.0;
                    if ui
                        .add(egui::Slider::new(&mut vol, 0.0..=1.0).show_value(false))
                        .changed()
                    {
                        self.player.set_volume(vol);
                    }
                    let speaker = if vol == 0.0 { "🔇" } else { "🔊" };
                    ui.label(RichText::new(speaker).color(DIM));
                    ui.add_space(16.0);
                    let mut auto = self.player.autoplay();
                    if ui
                        .checkbox(&mut auto, RichText::new("Autoplay").color(DIM).size(13.0))
                        .on_hover_text("When the queue ends, keep playing similar songs")
                        .changed()
                    {
                        self.player.set_autoplay(auto);
                    }
                },
            );
        });
        let _ = ui.interact(full, ui.id().with("bar"), Sense::hover());
    }
}

/// Title row, loading/error states and the list itself.
fn list_page(ui: &mut egui::Ui, view: &ListView, current: Option<&Item>) -> Option<RowAction> {
    let mut action = None;
    let playable = view.items.iter().any(Item::playable);
    ui.horizontal(|ui| {
        ui.add(egui::Label::new(RichText::new(&view.title).heading()).truncate());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if playable && widgets::pill_button(ui, "▶  Play all", true).clicked() {
                action = Some(RowAction::PlayAll);
            }
        });
    });
    ui.add_space(8.0);
    if view.loading {
        ui.centered_and_justified(|ui| ui.add(egui::Spinner::new().size(32.0)));
        return None;
    }
    if let Some(e) = &view.error {
        ui.colored_label(ERROR, e);
        return None;
    }
    if view.items.is_empty() {
        ui.label(RichText::new("Nothing here.").color(DIM));
        return None;
    }
    let cur = current.map(|c| c.video_id.as_str());
    item_list(
        ui,
        &view.items,
        |_, it| it.playable() && Some(it.video_id.as_str()) == cur,
        false,
    )
    .or(action)
}
