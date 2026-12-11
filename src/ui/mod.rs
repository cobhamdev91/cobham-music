//! Application shell: coordinates ambient backdrop, pages, panels, fullscreen player and background tasks.

mod ambient;
mod input_filter;
mod pages;
mod panels;
mod theme;
mod widgets;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use egui::{Color32, Key};
use egui_phosphor::regular;

use crate::api::{AccountInfo, Client, Feed, Filter, Item, TrackDetails, sized_thumbnail};
use crate::auth::{self, BrowserOption};
use crate::config::Config;
use crate::downloads::{DownloadStore, DownloadedTrack};
use crate::error::{ApiError, AuthError};
use crate::i18n::{
    Locale, Text, format_search_title, tr, tr_api_error, tr_audio_error, tr_auth_error,
    tr_player_error,
};
use crate::mpris::{MediaCommand, MediaController, MediaSnapshot};
use crate::player::{Player, PlayerPrefs};
use crate::session::SessionSnapshot;
use crate::stream;
use ambient::AmbientPalette;
use input_filter::ImeDedup;
use pages::downloads::DownloadsAction;
use pages::feed::{FeedAction, FeedProps};
use pages::mini_player::{MiniPlayerAction, MiniPlayerProps};
use pages::now_playing_full::{FullNowPlayingAction, FullNowPlayingProps, FullTab};
use pages::queue::QueueAction;
use pages::settings::{SettingsAction, SettingsState};
use panels::eq_modal::EqModalAction;
use panels::now_playing::{NowPlayingProps, RightPanelAction, RightTab};
use panels::player_bar::{PlayerBarAction, PlayerBarProps};
use panels::sidebar::{Nav, SidebarAction, SidebarProps};
use panels::sign_in_modal::{SignInModalAction, SignInModalProps, SignInTab};
use panels::top_bar::{TopBarAction, TopBarProps};
use theme::{
    BAR, ERROR, PLAYER_BAR_HEIGHT, RIGHT_PANEL_AUTO_HIDE_BELOW, RIGHT_PANEL_MAX_WIDTH,
    RIGHT_PANEL_MIN_WIDTH, SIDE, SIDEBAR_WIDTH, TOP_BAR_HEIGHT, hairline_stroke,
};
use widgets::{ListProps, RowAction, icon_button, list_page};

#[derive(Default)]
struct ListView {
    title: String,
    items: Vec<Item>,
    loading: bool,
    error: Option<ApiError>,
    ticket: u64,
}

#[derive(Default)]
struct FeedView {
    feed: Feed,
    loading: bool,
    error: Option<ApiError>,
    ticket: u64,
}

enum Reply {
    List {
        ticket: u64,
        result: Result<(String, Vec<Item>), ApiError>,
    },
    Feed {
        ticket: u64,
        result: Result<Feed, ApiError>,
    },
    Account {
        result: Result<Option<AccountInfo>, ApiError>,
    },
    Playlists {
        result: Result<Vec<Item>, ApiError>,
    },
    TrackDetails {
        video_id: String,
        details: TrackDetails,
    },
    AmbientPalette {
        video_id: String,
        palette: AmbientPalette,
    },
    Liked {
        video_id: String,
        liked: bool,
        result: Result<(), ApiError>,
    },
    BrowserImport {
        spec: String,
        result: Result<String, AuthError>,
    },
    Downloaded {
        video_id: String,
        result: Result<DownloadedTrack, String>,
    },
}

#[derive(Clone, Copy)]
enum ListRef {
    Search,
    Liked,
    Page,
}

pub struct App {
    cfg: Config,
    locale: Locale,
    api: Client,
    player: Player,
    mpris: MediaController,
    download_store: DownloadStore,
    downloads: Vec<DownloadedTrack>,
    downloading_ids: HashSet<String>,
    http_thumb: reqwest::blocking::Client,
    tx: Sender<Reply>,
    rx: Receiver<Reply>,
    next_ticket: u64,

    nav: Nav,
    query: String,
    filter: Filter,
    focus_search: bool,
    pending_startup: bool,
    pending_search: bool,
    play_on_results: bool,
    expand_on_play: bool,
    mini_on_play: bool,
    eq_open: bool,
    mini_player: bool,
    pending_mini_resize: u8,
    saved_window_size: egui::Vec2,
    saved_maximized: bool,

    home: FeedView,
    explore: FeedView,
    search: ListView,
    liked: ListView,
    pages: Vec<ListView>,

    account: Option<AccountInfo>,
    playlists: Vec<Item>,

    sign_in_open: bool,
    sign_in_tab: SignInTab,
    browsers: Vec<BrowserOption>,
    sign_in_busy: bool,
    sign_in_err: Option<String>,

    expanded_player: bool,
    is_fullscreen: bool,
    full_tab: FullTab,
    right_tab: RightTab,
    lyrics_last_active: Option<usize>,
    last_track_id: String,
    pre_mute_volume: f32,

    details_cache: HashMap<String, TrackDetails>,
    details_loading: Option<String>,
    palette_cache: HashMap<String, AmbientPalette>,
    palette_loading: Option<String>,
    liked_ids: HashSet<String>,

    ime_dedup: ImeDedup,
    seek_drag: Option<f32>,
    cookie_edit: String,
    args_edit: String,
    save_msg: Option<Text>,
    save_err: Option<String>,
    notice: Option<String>,
    last_session_sig: (usize, Option<usize>, String),
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, cfg: Config) -> Self {
        theme::apply(&cc.egui_ctx);
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let locale = cfg.language.resolve();
        let api = Client::with_lang(&cfg.cookie, locale.hl_code());
        let ctx = cc.egui_ctx.clone();
        let download_store = DownloadStore::default();
        let downloads = download_store.list();
        let prefs = PlayerPrefs {
            volume: cfg.volume,
            autoplay: cfg.autoplay,
            shuffle: cfg.shuffle,
            repeat: cfg.repeat,
            quality: cfg.audio_quality,
            eq: cfg.eq.clone(),
            normalize_volume: cfg.normalize_volume,
            playback_speed: cfg.playback_speed,
        };
        let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(move || ctx.request_repaint());
        let mut player = Player::new(
            api.clone(),
            cfg.cookie.clone(),
            cfg.ytdlp_args(),
            download_store.clone(),
            prefs,
            wake.clone(),
        );
        let mpris = MediaController::new(wake);
        let http_thumb = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("http client");
        let (tx, rx) = mpsc::channel();
        let args: Vec<String> = std::env::args().collect();
        let startup_query = args
            .iter()
            .position(|a| a == "--search")
            .and_then(|i| args.get(i + 1))
            .cloned();
        let play_on_results = args.iter().any(|a| a == "--play");
        if startup_query.is_none()
            && let Some(snap) = SessionSnapshot::load()
        {
            player.restore_session(snap);
        }
        let last_session_sig = (
            player.queue().len(),
            player.queue().current_index(),
            player
                .current()
                .map(|c| c.video_id.clone())
                .unwrap_or_default(),
        );
        let expand_on_play = args.iter().any(|a| a == "--expanded");
        let mini_on_play = args.iter().any(|a| a == "--mini");
        let eq_open = args.iter().any(|a| a == "--eq");
        let start_nav = if startup_query.is_some() {
            Nav::Search
        } else {
            Nav::Home
        };

        Self {
            cookie_edit: cfg.cookie.clone(),
            args_edit: cfg.ytdlp_args.clone(),
            pre_mute_volume: cfg.volume.max(0.5),
            locale,
            cfg,
            api,
            player,
            mpris,
            download_store,
            downloads,
            downloading_ids: HashSet::new(),
            http_thumb,
            tx,
            rx,
            next_ticket: 0,
            nav: start_nav,
            pending_startup: true,
            pending_search: startup_query.is_some(),
            play_on_results,
            expand_on_play,
            mini_on_play,
            eq_open,
            mini_player: false,
            pending_mini_resize: 0,
            saved_window_size: egui::vec2(1240.0, 760.0),
            saved_maximized: false,
            query: startup_query.unwrap_or_default(),
            filter: Filter::default(),
            focus_search: false,
            home: FeedView::default(),
            explore: FeedView::default(),
            search: ListView::default(),
            liked: ListView::default(),
            pages: Vec::new(),
            account: None,
            playlists: Vec::new(),
            sign_in_open: false,
            sign_in_tab: SignInTab::Browser,
            browsers: auth::detect_browsers(),
            sign_in_busy: false,
            sign_in_err: None,
            expanded_player: false,
            is_fullscreen: false,
            full_tab: FullTab::Lyrics,
            right_tab: RightTab::NowPlaying,
            lyrics_last_active: None,
            last_track_id: String::new(),
            details_cache: HashMap::new(),
            details_loading: None,
            palette_cache: HashMap::new(),
            palette_loading: None,
            liked_ids: HashSet::new(),
            ime_dedup: ImeDedup::default(),
            seek_drag: None,
            save_msg: None,
            save_err: None,
            notice: None,
            last_session_sig,
        }
    }

    fn set_fullscreen(&mut self, ctx: &egui::Context, on: bool) {
        self.is_fullscreen = on;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(on));
    }

    fn set_mini_player(&mut self, ctx: &egui::Context, on: bool) {
        if self.mini_player == on {
            return;
        }
        if on {
            let (cur_size, maximized) = ctx.input(|i| {
                (
                    i.content_rect().size(),
                    i.viewport().maximized.unwrap_or(false),
                )
            });
            self.saved_maximized = maximized;
            if !maximized && cur_size.x >= 500.0 && cur_size.y >= 300.0 {
                self.saved_window_size = cur_size;
            }
            if self.is_fullscreen {
                self.set_fullscreen(ctx, false);
            }
            self.expanded_player = false;
            self.eq_open = false;
            self.mini_player = true;
            self.pending_mini_resize = 4;
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                egui::WindowLevel::AlwaysOnTop,
            ));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(410.0, 156.0)));
        } else {
            self.mini_player = false;
            self.pending_mini_resize = 0;
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                egui::WindowLevel::Normal,
            ));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(self.saved_window_size));
            if self.saved_maximized {
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
            }
        }
    }

    fn collapse_expanded(&mut self, ctx: &egui::Context) {
        self.expanded_player = false;
        if self.is_fullscreen {
            self.set_fullscreen(ctx, false);
        }
    }

    fn update_player_api(&mut self) {
        self.player.set_api(
            self.api.clone(),
            self.cfg.cookie.clone(),
            self.cfg.ytdlp_args(),
            self.cfg.audio_quality,
            self.download_store.clone(),
        );
    }

    fn current_lyric_offset(&self) -> i32 {
        self.player
            .current()
            .and_then(|c| self.cfg.lyric_offsets.get(&c.video_id))
            .copied()
            .unwrap_or(0)
    }

    fn set_current_lyric_offset(&mut self, offset_ms: i32) {
        let Some(id) = self.player.current().map(|c| c.video_id.clone()) else {
            return;
        };
        let clamped = offset_ms.clamp(-10_000, 10_000);
        if clamped == 0 {
            self.cfg.lyric_offsets.remove(&id);
        } else {
            self.cfg.lyric_offsets.insert(id, clamped);
        }
        self.save_cfg_quiet();
    }

    fn toggle_download_current(&mut self, ctx: &egui::Context) {
        let Some(item) = self.player.current().cloned() else {
            return;
        };
        let id = item.video_id.clone();
        if self.downloading_ids.contains(&id) {
            return;
        }
        if self.download_store.contains(&id) {
            self.remove_download(&id);
            return;
        }
        self.downloading_ids.insert(id.clone());
        let cached = self.player.cached_track(&id);
        let store = self.download_store.clone();
        let ytdlp_args = self.cfg.ytdlp_args();
        let quality = self.cfg.audio_quality;
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        thread::spawn(move || {
            let track_res = match cached {
                Some(t) => Ok(t),
                None => stream::fetch(&stream::http_client(), &id, &ytdlp_args, quality)
                    .map_err(|e| e.to_string()),
            };
            let result = track_res.and_then(|t| store.save(&item, &t).map_err(|e| e.to_string()));
            let _ = tx.send(Reply::Downloaded {
                video_id: id,
                result,
            });
            ctx.request_repaint();
        });
    }

    fn remove_download(&mut self, video_id: &str) {
        if let Err(e) = self.download_store.remove(video_id) {
            log::warn!("removing download {video_id}: {e}");
        }
        self.downloads = self.download_store.list();
    }

    fn handle_mpris(&mut self, ctx: &egui::Context) {
        for cmd in self.mpris.poll() {
            match cmd {
                MediaCommand::Play => self.player.set_playing(true),
                MediaCommand::Pause => self.player.set_playing(false),
                MediaCommand::PlayPause => self.player.toggle_pause(),
                MediaCommand::Stop => self.player.stop(),
                MediaCommand::Next => self.player.next(),
                MediaCommand::Previous => self.player.prev(),
                MediaCommand::SeekOffset(us) => {
                    let cur = self.player.position().as_micros() as i64;
                    let target = (cur + us).max(0) as u64;
                    self.player.seek(Duration::from_micros(target));
                }
                MediaCommand::SetPosition(to) => self.player.seek(to),
                MediaCommand::SetVolume(v) => self.player.set_volume(v),
                MediaCommand::SetShuffle(on) => self.player.set_shuffle(on),
                MediaCommand::SetLoop(mode) => self.player.set_repeat(mode),
                MediaCommand::Raise => ctx.send_viewport_cmd(egui::ViewportCommand::Focus),
                MediaCommand::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            }
        }
    }

    fn sync_mpris(&mut self) {
        let cur = self.player.current();
        let snap = MediaSnapshot {
            video_id: cur.map(|c| c.video_id.clone()).unwrap_or_default(),
            title: cur.map(|c| c.title.clone()).unwrap_or_default(),
            artists: cur.map(|c| c.artists.clone()).unwrap_or_default(),
            album: cur.map(|c| c.album.clone()).unwrap_or_default(),
            art_url: cur
                .filter(|c| !c.thumbnail.is_empty())
                .map(|c| sized_thumbnail(&c.thumbnail, 512, 512))
                .unwrap_or_default(),
            playing: self.player.playing(),
            has_track: cur.is_some(),
            position: self.player.position(),
            duration: self.player.duration(),
            volume: self.player.volume(),
            shuffle: self.player.shuffle(),
            repeat: self.player.repeat(),
        };
        self.mpris.sync(snap);
    }

    fn request(
        &mut self,
        ctx: &egui::Context,
        view: fn(&mut Self) -> &mut ListView,
        f: impl FnOnce() -> Result<(String, Vec<Item>), ApiError> + Send + 'static,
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
            let result = f();
            let _ = tx.send(Reply::List { ticket, result });
            ctx.request_repaint();
        });
    }

    fn request_feed(
        &mut self,
        ctx: &egui::Context,
        view: fn(&mut Self) -> &mut FeedView,
        f: impl FnOnce() -> Result<Feed, ApiError> + Send + 'static,
    ) {
        self.next_ticket += 1;
        let ticket = self.next_ticket;
        let v = view(self);
        v.ticket = ticket;
        v.loading = true;
        v.error = None;
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        thread::spawn(move || {
            let result = f();
            let _ = tx.send(Reply::Feed { ticket, result });
            ctx.request_repaint();
        });
    }

    fn load_home(&mut self, ctx: &egui::Context, mood_params: Option<String>) {
        let api = self.api.clone();
        self.request_feed(
            ctx,
            |s| &mut s.home,
            move || api.home(mood_params.as_deref()),
        );
    }

    fn load_explore(&mut self, ctx: &egui::Context) {
        let api = self.api.clone();
        self.request_feed(ctx, |s| &mut s.explore, move || api.explore());
    }

    fn refresh_active_page(&mut self, ctx: &egui::Context) {
        if !self.pages.is_empty() {
            return;
        }
        match self.nav {
            Nav::Home => self.load_home(ctx, None),
            Nav::Explore => self.load_explore(ctx),
            Nav::Search => self.run_search(ctx),
            Nav::Liked => self.load_liked(ctx),
            Nav::Downloads => self.downloads = self.download_store.list(),
            Nav::Queue | Nav::Settings => {}
        }
    }

    fn load_account_and_playlists(&mut self, ctx: &egui::Context) {
        if !self.api.signed_in() {
            self.account = None;
            self.playlists.clear();
            return;
        }
        let (api, tx, ctx1) = (self.api.clone(), self.tx.clone(), ctx.clone());
        thread::spawn(move || {
            let result = api.account();
            let _ = tx.send(Reply::Account { result });
            ctx1.request_repaint();
        });
        let (api, tx, ctx2) = (self.api.clone(), self.tx.clone(), ctx.clone());
        thread::spawn(move || {
            let result = api.library_playlists();
            let _ = tx.send(Reply::Playlists { result });
            ctx2.request_repaint();
        });
    }

    fn start_browser_import(&mut self, ctx: &egui::Context, spec: String) {
        self.sign_in_busy = true;
        self.sign_in_err = None;
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        thread::spawn(move || {
            let result = auth::import_from_browser(&spec);
            let _ = tx.send(Reply::BrowserImport { spec, result });
            ctx.request_repaint();
        });
    }

    fn apply_signed_in_session(
        &mut self,
        ctx: &egui::Context,
        cookie: String,
        browser_spec: Option<&str>,
    ) {
        self.cfg.cookie = cookie.trim().to_owned();
        self.cookie_edit.clone_from(&self.cfg.cookie);
        if let Some(spec) = browser_spec {
            self.cfg.ytdlp_args = format!("--cookies-from-browser {spec}");
            self.args_edit.clone_from(&self.cfg.ytdlp_args);
        }
        self.api = Client::with_lang(&self.cfg.cookie, self.locale.hl_code());
        self.update_player_api();
        self.liked = ListView::default();
        self.details_cache.clear();
        self.liked_ids.clear();
        self.save_cfg_quiet();
        self.load_account_and_playlists(ctx);
        self.load_home(ctx, None);
    }

    fn sign_out(&mut self, ctx: &egui::Context) {
        self.cfg.cookie.clear();
        self.cookie_edit.clear();
        if self.cfg.ytdlp_args.starts_with("--cookies-from-browser ") {
            self.cfg.ytdlp_args.clear();
            self.args_edit.clear();
        }
        self.api = Client::with_lang("", self.locale.hl_code());
        self.update_player_api();
        self.account = None;
        self.playlists.clear();
        self.liked = ListView::default();
        self.details_cache.clear();
        self.liked_ids.clear();
        self.save_cfg_quiet();
        self.load_home(ctx, None);
    }

    fn receive(&mut self, ctx: &egui::Context) {
        while let Ok(reply) = self.rx.try_recv() {
            match reply {
                Reply::List { ticket, result } => {
                    let is_liked = self.liked.ticket == ticket && self.liked.loading;
                    let view = std::iter::once(&mut self.search)
                        .chain(std::iter::once(&mut self.liked))
                        .chain(self.pages.iter_mut())
                        .find(|v| v.ticket == ticket && v.loading);
                    let Some(v) = view else { continue };
                    v.loading = false;
                    match result {
                        Ok((title, items)) => {
                            theme::ensure_glyphs(
                                ctx,
                                items
                                    .iter()
                                    .flat_map(|i| [i.title.as_str(), i.artists.as_str()]),
                            );
                            if is_liked {
                                for it in &items {
                                    if !it.video_id.is_empty() {
                                        self.liked_ids.insert(it.video_id.clone());
                                    }
                                }
                            }
                            if !title.is_empty() {
                                v.title = title;
                            }
                            v.items = items;
                        }
                        Err(e) => v.error = Some(e),
                    }
                }
                Reply::Feed { ticket, result } => {
                    let view = [&mut self.home, &mut self.explore]
                        .into_iter()
                        .find(|v| v.ticket == ticket && v.loading);
                    let Some(v) = view else { continue };
                    v.loading = false;
                    match result {
                        Ok(feed) => {
                            theme::ensure_glyphs(
                                ctx,
                                feed.shelves.iter().flat_map(|sh| {
                                    std::iter::once(sh.title.as_str()).chain(
                                        sh.items
                                            .iter()
                                            .flat_map(|i| [i.title.as_str(), i.artists.as_str()]),
                                    )
                                }),
                            );
                            v.feed = feed;
                        }
                        Err(e) => v.error = Some(e),
                    }
                }
                Reply::Account { result } => match result {
                    Ok(acc) => self.account = acc,
                    Err(e) => log::warn!("loading account info: {e}"),
                },
                Reply::Playlists { result } => match result {
                    Ok(list) => {
                        theme::ensure_glyphs(ctx, list.iter().map(|p| p.title.as_str()));
                        self.playlists = list;
                    }
                    Err(e) => log::warn!("loading library playlists: {e}"),
                },
                Reply::TrackDetails { video_id, details } => {
                    if self.details_loading.as_deref() == Some(video_id.as_str()) {
                        self.details_loading = None;
                    }
                    if let Some(liked) = details.liked {
                        if liked {
                            self.liked_ids.insert(video_id.clone());
                        } else {
                            self.liked_ids.remove(&video_id);
                        }
                    }
                    let mut text_samples = Vec::new();
                    if let Some(art) = &details.artist {
                        text_samples.push(art.name.as_str());
                        text_samples.push(art.description.as_str());
                    }
                    if let Some(lyr) = &details.lyrics {
                        text_samples.push(lyr.plain.as_str());
                    }
                    theme::ensure_glyphs(ctx, text_samples);
                    self.details_cache.insert(video_id, details);
                }
                Reply::AmbientPalette { video_id, palette } => {
                    if self.palette_loading.as_deref() == Some(video_id.as_str()) {
                        self.palette_loading = None;
                    }
                    self.palette_cache.insert(video_id, palette);
                }
                Reply::Liked {
                    video_id,
                    liked,
                    result,
                } => match result {
                    Ok(()) => {
                        if liked {
                            self.liked_ids.insert(video_id);
                        } else {
                            self.liked_ids.remove(&video_id);
                        }
                        self.liked.ticket = 0;
                    }
                    Err(e) => {
                        if liked {
                            self.liked_ids.remove(&video_id);
                        } else {
                            self.liked_ids.insert(video_id);
                        }
                        self.notice = Some(tr_api_error(self.locale, &e));
                    }
                },
                Reply::BrowserImport { spec, result } => {
                    self.sign_in_busy = false;
                    match result {
                        Ok(cookie) => {
                            self.sign_in_open = false;
                            self.sign_in_err = None;
                            self.apply_signed_in_session(ctx, cookie, Some(&spec));
                        }
                        Err(e) => {
                            self.sign_in_err = Some(tr_auth_error(self.locale, &e));
                        }
                    }
                }
                Reply::Downloaded { video_id, result } => {
                    self.downloading_ids.remove(&video_id);
                    match result {
                        Ok(_) => {
                            self.downloads = self.download_store.list();
                            self.notice =
                                Some(tr(self.locale, Text::DownloadSavedNotice).to_owned());
                        }
                        Err(e) => {
                            self.notice = Some(format!(
                                "{}: {e}",
                                tr(self.locale, Text::DownloadFailedPrefix)
                            ));
                        }
                    }
                }
            }
        }
    }

    fn ensure_current_details(&mut self, ctx: &egui::Context) {
        let Some(cur) = self.player.current().cloned() else {
            return;
        };
        if self.last_track_id != cur.video_id {
            self.last_track_id.clone_from(&cur.video_id);
            self.lyrics_last_active = None;
        }
        let id = cur.video_id.clone();
        if !self.details_cache.contains_key(&id) && self.details_loading.as_deref() != Some(&id) {
            self.details_loading = Some(id.clone());
            let (api, tx, ctx1) = (self.api.clone(), self.tx.clone(), ctx.clone());
            let item = cur.clone();
            let id1 = id.clone();
            thread::spawn(move || {
                let details = api.track_details(&item);
                let _ = tx.send(Reply::TrackDetails {
                    video_id: id1,
                    details,
                });
                ctx1.request_repaint();
            });
        }
        if !self.palette_cache.contains_key(&id)
            && self.palette_loading.as_deref() != Some(&id)
            && !cur.thumbnail.is_empty()
        {
            self.palette_loading = Some(id.clone());
            let url = sized_thumbnail(&cur.thumbnail, 64, 64);
            let (http, tx, ctx2) = (self.http_thumb.clone(), self.tx.clone(), ctx.clone());
            thread::spawn(move || {
                let palette = http
                    .get(&url)
                    .send()
                    .ok()
                    .and_then(|r| r.bytes().ok())
                    .and_then(|b| ambient::extract_palette_from_bytes(&b))
                    .unwrap_or_default();
                let _ = tx.send(Reply::AmbientPalette {
                    video_id: id,
                    palette,
                });
                ctx2.request_repaint();
            });
        }
    }

    fn toggle_like_current(&mut self, ctx: &egui::Context) {
        let Some(cur) = self.player.current() else {
            return;
        };
        if !self.api.signed_in() {
            self.notice = Some(tr(self.locale, Text::LikeNeedSignIn).to_owned());
            return;
        }
        let video_id = cur.video_id.clone();
        let target = !self.liked_ids.contains(&video_id);
        if target {
            self.liked_ids.insert(video_id.clone());
        } else {
            self.liked_ids.remove(&video_id);
        }
        let (api, tx, ctx) = (self.api.clone(), self.tx.clone(), ctx.clone());
        thread::spawn(move || {
            let result = api.set_like(&video_id, target);
            let _ = tx.send(Reply::Liked {
                video_id,
                liked: target,
                result,
            });
            ctx.request_repaint();
        });
    }

    fn toggle_mute(&mut self) {
        let cur = self.player.volume();
        if cur > 0.01 {
            self.pre_mute_volume = cur;
            self.player.set_volume(0.0);
        } else {
            self.player.set_volume(self.pre_mute_volume.max(0.4));
        }
    }

    fn run_search(&mut self, ctx: &egui::Context) {
        let q = self.query.trim().to_owned();
        if q.is_empty() {
            return;
        }
        self.collapse_expanded(ctx);
        self.nav = Nav::Search;
        self.pages.clear();
        let (api, filter, locale) = (self.api.clone(), self.filter, self.locale);
        self.request(
            ctx,
            |s| &mut s.search,
            move || {
                let items = api.search(&q, filter)?;
                Ok((format_search_title(locale, filter, &q), items))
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
        let (api, title) = (
            self.api.clone(),
            tr(self.locale, Text::LikedTitle).to_owned(),
        );
        self.request(
            ctx,
            |s| &mut s.liked,
            move || {
                let page = api.liked_songs()?;
                Ok((title, page.items))
            },
        );
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let typing = ctx.wants_keyboard_input();
        let mut toggle_fs = false;
        let mut toggle_mini = false;
        let mut esc = false;
        ctx.input_mut(|i| {
            if i.consume_key(egui::Modifiers::COMMAND, Key::F) {
                self.expanded_player = false;
                self.focus_search = true;
            }
            if i.consume_key(egui::Modifiers::COMMAND, Key::M) {
                toggle_mini = true;
            }
            if i.consume_key(egui::Modifiers::NONE, Key::F11) {
                toggle_fs = true;
            }
            if i.consume_key(egui::Modifiers::NONE, Key::Escape) {
                esc = true;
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
        if toggle_mini {
            self.set_mini_player(ctx, !self.mini_player);
        }
        if toggle_fs && !self.mini_player {
            let next = !self.is_fullscreen;
            if next && self.player.current().is_some() {
                self.expanded_player = true;
            }
            self.set_fullscreen(ctx, next);
        }
        if esc {
            if self.eq_open {
                self.eq_open = false;
            } else if self.sign_in_open && !self.sign_in_busy {
                self.sign_in_open = false;
            } else if self.mini_player {
                self.set_mini_player(ctx, false);
            } else if self.is_fullscreen {
                self.set_fullscreen(ctx, false);
            } else if self.expanded_player {
                self.expanded_player = false;
            }
        }
    }

    fn save_settings(&mut self, ctx: &egui::Context) {
        self.cfg.cookie = self.cookie_edit.trim().to_owned();
        self.cfg.ytdlp_args = self.args_edit.trim().to_owned();
        self.api = Client::with_lang(&self.cfg.cookie, self.locale.hl_code());
        self.update_player_api();
        self.liked = ListView::default();
        self.details_cache.clear();
        self.liked_ids.clear();
        self.save_err = None;
        self.save_msg = match self.cfg.save() {
            Err(e) => {
                log::warn!("saving config: {e}");
                self.save_err = Some(e.to_string());
                None
            }
            Ok(()) if self.api.signed_in() => Some(Text::SavedSignedIn),
            Ok(()) if !self.cfg.cookie.is_empty() => Some(Text::SavedNoSapisid),
            Ok(()) => Some(Text::SavedSignedOut),
        };
        self.load_account_and_playlists(ctx);
        self.load_home(ctx, None);
    }

    fn persist_prefs(&mut self) {
        let v = self.player.volume();
        let a = self.player.autoplay();
        let s = self.player.shuffle();
        let r = self.player.repeat();
        let changed = (self.cfg.volume - v).abs() > f32::EPSILON
            || self.cfg.autoplay != a
            || self.cfg.shuffle != s
            || self.cfg.repeat != r;
        if changed {
            self.cfg.volume = v;
            self.cfg.autoplay = a;
            self.cfg.shuffle = s;
            self.cfg.repeat = r;
            self.save_cfg_quiet();
        }
        let session_sig = (
            self.player.queue().len(),
            self.player.queue().current_index(),
            self.player
                .current()
                .map(|c| c.video_id.clone())
                .unwrap_or_default(),
        );
        if session_sig != self.last_session_sig {
            self.last_session_sig = session_sig;
            let _ = self.player.session_snapshot().save();
        }
    }

    fn save_cfg_quiet(&self) {
        if let Err(e) = self.cfg.save() {
            log::warn!("saving config: {e}");
        }
    }

    fn list(&self, which: ListRef) -> &ListView {
        match which {
            ListRef::Search => &self.search,
            ListRef::Liked => &self.liked,
            ListRef::Page => self.pages.last().unwrap(),
        }
    }

    fn apply_items_action(
        &mut self,
        ctx: &egui::Context,
        items: Vec<Item>,
        title: String,
        action: RowAction,
    ) {
        match action {
            RowAction::PlayAll => self.player.play_list(&items, 0, title),
            RowAction::Open(i) => {
                let item = &items[i];
                if item.playable() {
                    self.player.play_list(&items, i, title);
                } else if !item.browse_id.is_empty() {
                    self.open_page(ctx, item);
                }
            }
            RowAction::PlayNext(i) => self.player.play_next(items[i].clone()),
            RowAction::Enqueue(i) => self.player.enqueue(items[i].clone()),
            RowAction::Remove(_) => {}
        }
    }

    fn apply_list_action(
        &mut self,
        ctx: &egui::Context,
        which: ListRef,
        action: Option<RowAction>,
    ) {
        let Some(action) = action else { return };
        let (items, title) = {
            let v = self.list(which);
            (v.items.clone(), v.title.clone())
        };
        self.apply_items_action(ctx, items, title, action);
    }

    fn handle_feed_action(&mut self, ctx: &egui::Context, is_home: bool, action: FeedAction) {
        match action {
            FeedAction::SelectMood(params) => {
                if is_home {
                    self.load_home(ctx, params);
                }
            }
            FeedAction::Shelf { shelf, action } => {
                let feed = if is_home {
                    &self.home.feed
                } else {
                    &self.explore.feed
                };
                if let Some(sh) = feed.shelves.get(shelf) {
                    let (items, title) = (sh.items.clone(), sh.title.clone());
                    self.apply_items_action(ctx, items, title, action);
                }
            }
        }
    }

    fn handle_player_bar_actions(&mut self, ctx: &egui::Context, actions: Vec<PlayerBarAction>) {
        for act in actions {
            match act {
                PlayerBarAction::TogglePause => self.player.toggle_pause(),
                PlayerBarAction::Prev => self.player.prev(),
                PlayerBarAction::Next => self.player.next(),
                PlayerBarAction::Seek(to) => self.player.seek(to),
                PlayerBarAction::SetVolume(v) => self.player.set_volume(v),
                PlayerBarAction::ToggleMute => self.toggle_mute(),
                PlayerBarAction::ToggleShuffle => self.player.toggle_shuffle(),
                PlayerBarAction::CycleRepeat => self.player.cycle_repeat(),
                PlayerBarAction::ToggleLike => self.toggle_like_current(ctx),
                PlayerBarAction::OpenEq => self.eq_open = !self.eq_open,
                PlayerBarAction::OpenLyrics => {
                    if self.expanded_player {
                        self.full_tab = FullTab::Lyrics;
                    } else if self.player.current().is_some() {
                        self.expanded_player = true;
                        self.full_tab = FullTab::Lyrics;
                    }
                }
                PlayerBarAction::OpenQueue => {
                    if self.expanded_player {
                        self.full_tab = FullTab::UpNext;
                    } else {
                        self.cfg.right_panel_open = true;
                        self.right_tab = RightTab::UpNext;
                        self.save_cfg_quiet();
                    }
                }
                PlayerBarAction::ToggleRightPanel => {
                    self.cfg.right_panel_open = !self.cfg.right_panel_open;
                    self.save_cfg_quiet();
                }
                PlayerBarAction::ToggleMiniPlayer => self.set_mini_player(ctx, !self.mini_player),
                PlayerBarAction::ToggleExpanded => {
                    if self.expanded_player {
                        self.collapse_expanded(ctx);
                    } else if self.player.current().is_some() {
                        self.expanded_player = true;
                    }
                }
            }
        }
    }
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        self.ime_dedup.filter(raw_input);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_mpris(ctx);
        self.player.update();
        self.receive(ctx);
        if std::mem::take(&mut self.pending_startup) {
            self.load_home(ctx, None);
            self.load_account_and_playlists(ctx);
        }
        if std::mem::take(&mut self.pending_search) {
            self.run_search(ctx);
        }
        if self.play_on_results && !self.search.loading && !self.search.items.is_empty() {
            self.play_on_results = false;
            let items = self.search.items.clone();
            let title = self.search.title.clone();
            self.player.play_list(&items, 0, title);
            if self.mini_on_play {
                self.set_mini_player(ctx, true);
            } else if self.expand_on_play {
                self.expanded_player = true;
                self.full_tab = FullTab::Lyrics;
            }
        }
        self.ensure_current_details(ctx);
        self.sync_mpris();
        self.shortcuts(ctx);

        let locale = self.locale;
        let current_id = self.player.current().map(|c| c.video_id.clone());
        let current_liked = current_id
            .as_deref()
            .is_some_and(|id| self.liked_ids.contains(id));
        let current_downloaded = current_id
            .as_deref()
            .is_some_and(|id| self.download_store.contains(id));
        let current_downloading = current_id
            .as_deref()
            .is_some_and(|id| self.downloading_ids.contains(id));
        let player_err = self.player.error().map(|e| tr_player_error(locale, e));
        let screen_rect = ctx.input(|i| i.content_rect());
        let window_wide = screen_rect.width() >= RIGHT_PANEL_AUTO_HIDE_BELOW;
        let has_current = self.player.current().is_some();
        if !has_current && self.expanded_player {
            self.collapse_expanded(ctx);
        }
        let show_expanded = !self.mini_player && self.expanded_player && has_current;
        let show_right = !self.mini_player
            && !show_expanded
            && self.cfg.right_panel_open
            && window_wide
            && has_current;

        let palette = current_id
            .as_deref()
            .and_then(|id| self.palette_cache.get(id).copied())
            .unwrap_or_default();

        // Background layer: rich dual-tone gradient for expanded/mini player, subtle top wash otherwise.
        let bg_painter = ctx.layer_painter(egui::LayerId::background());
        if show_expanded || self.mini_player {
            ambient::paint_immersive_backdrop(&bg_painter, screen_rect, palette);
        } else {
            ambient::paint_backdrop(&bg_painter, screen_rect, palette.primary);
        }

        if self.mini_player {
            if self.pending_mini_resize > 0 {
                self.pending_mini_resize -= 1;
                if screen_rect.width() > 460.0 || screen_rect.height() > 210.0 {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                        410.0, 156.0,
                    )));
                }
            }
            let lyrics = current_id
                .as_deref()
                .and_then(|id| self.details_cache.get(id))
                .and_then(|d| d.lyrics.as_ref());
            let mini_actions = egui::CentralPanel::default()
                .frame(
                    egui::Frame::new()
                        .fill(Color32::TRANSPARENT)
                        .inner_margin(egui::Margin::symmetric(14, 12)),
                )
                .show(ctx, |ui| {
                    pages::mini_player::show(
                        ui,
                        MiniPlayerProps {
                            area_rect: screen_rect,
                            current: self.player.current(),
                            playing: self.player.playing(),
                            loading: self.player.loading(),
                            liked: current_liked,
                            eq_enabled: self.cfg.eq.enabled,
                            position: self.player.position(),
                            duration: self.player.duration(),
                            lyrics,
                            seek_drag: &mut self.seek_drag,
                            locale,
                        },
                    )
                })
                .inner;
            for act in mini_actions {
                match act {
                    MiniPlayerAction::TogglePause => self.player.toggle_pause(),
                    MiniPlayerAction::Prev => self.player.prev(),
                    MiniPlayerAction::Next => self.player.next(),
                    MiniPlayerAction::Seek(to) => self.player.seek(to),
                    MiniPlayerAction::ToggleLike => self.toggle_like_current(ctx),
                    MiniPlayerAction::OpenEq => {
                        self.set_mini_player(ctx, false);
                        self.eq_open = true;
                    }
                    MiniPlayerAction::ExitMini => self.set_mini_player(ctx, false),
                }
            }
            if self.player.playing() {
                ctx.request_repaint_after(Duration::from_millis(160));
            }
            self.persist_prefs();
            return;
        }

        // Bottom player bar tinted subtly with the playing track's ambient hue.
        let bar_fill = if has_current {
            ambient::blend(BAR, palette.primary, 0.16)
        } else {
            BAR
        };
        let bar_actions = egui::TopBottomPanel::bottom("player")
            .exact_height(PLAYER_BAR_HEIGHT)
            .frame(
                egui::Frame::new()
                    .fill(bar_fill)
                    .inner_margin(egui::Margin {
                        left: 16,
                        right: 16,
                        top: 10,
                        bottom: 8,
                    }),
            )
            .show(ctx, |ui| {
                let bar_rect = ui.max_rect().expand2(egui::vec2(16.0, 10.0));
                panels::player_bar::show(
                    ui,
                    PlayerBarProps {
                        bar_rect,
                        current: self.player.current(),
                        playing: self.player.playing(),
                        loading: self.player.loading(),
                        error: player_err.as_deref(),
                        position: self.player.position(),
                        duration: self.player.duration(),
                        volume: self.player.volume(),
                        shuffle: self.player.shuffle(),
                        repeat: self.player.repeat(),
                        liked: current_liked,
                        eq_enabled: self.cfg.eq.enabled,
                        right_panel_open: show_right,
                        expanded_open: show_expanded,
                        seek_drag: &mut self.seek_drag,
                        locale,
                    },
                )
            })
            .inner;
        self.handle_player_bar_actions(ctx, bar_actions);

        if show_expanded {
            let cur = self.player.current().unwrap().clone();
            let details = self.details_cache.get(&cur.video_id);
            let loading_details = self.details_loading.as_deref() == Some(cur.video_id.as_str());
            let lyric_offset_ms = self.current_lyric_offset();
            let full_action = egui::CentralPanel::default()
                .frame(
                    egui::Frame::new()
                        .fill(Color32::TRANSPARENT)
                        .inner_margin(egui::Margin::symmetric(32, 18)),
                )
                .show(ctx, |ui| {
                    pages::now_playing_full::show(
                        ui,
                        FullNowPlayingProps {
                            tab: &mut self.full_tab,
                            lyrics_last_active: &mut self.lyrics_last_active,
                            context_title: self.player.context_title(),
                            current: &cur,
                            playing: self.player.playing(),
                            position: self.player.position(),
                            is_fullscreen: self.is_fullscreen,
                            liked: current_liked,
                            downloaded: current_downloaded,
                            downloading: current_downloading,
                            autoplay: self.player.autoplay(),
                            queue: self.player.queue().items(),
                            current_index: self.player.queue().current_index(),
                            artist: details.and_then(|d| d.artist.as_ref()),
                            lyrics: details.and_then(|d| d.lyrics.as_ref()),
                            lyric_offset_ms,
                            details_loading: loading_details,
                            locale,
                        },
                    )
                })
                .inner;
            if let Some(act) = full_action {
                match act {
                    FullNowPlayingAction::Collapse => self.collapse_expanded(ctx),
                    FullNowPlayingAction::ToggleFullscreen => {
                        self.set_fullscreen(ctx, !self.is_fullscreen);
                    }
                    FullNowPlayingAction::ToggleLike => self.toggle_like_current(ctx),
                    FullNowPlayingAction::ToggleDownload => self.toggle_download_current(ctx),
                    FullNowPlayingAction::Seek(to) => self.player.seek(to),
                    FullNowPlayingAction::AdjustLyricsOffset(ms) => {
                        self.set_current_lyric_offset(ms);
                    }
                    FullNowPlayingAction::JumpQueue(i) => self.player.jump(i),
                    FullNowPlayingAction::RemoveQueue(i) => self.player.remove(i),
                    FullNowPlayingAction::SetAutoplay(on) => self.player.set_autoplay(on),
                }
            }
        } else {
            let sidebar_action = egui::SidePanel::left("nav")
                .exact_width(SIDEBAR_WIDTH)
                .resizable(false)
                .frame(
                    egui::Frame::new()
                        .fill(SIDE)
                        .stroke(hairline_stroke())
                        .inner_margin(egui::Margin::same(10)),
                )
                .show(ctx, |ui| {
                    panels::sidebar::show(
                        ui,
                        SidebarProps {
                            active: self.nav,
                            in_subpage: !self.pages.is_empty(),
                            queue_len: self.player.queue().len(),
                            downloads_len: self.downloads.len(),
                            signed_in: self.api.signed_in(),
                            account: self.account.as_ref(),
                            playlists: &self.playlists,
                            locale,
                        },
                    )
                })
                .inner;
            if let Some(act) = sidebar_action {
                match act {
                    SidebarAction::Navigate(nav) => {
                        self.nav = nav;
                        self.pages.clear();
                        if nav == Nav::Explore && self.explore.ticket == 0 {
                            self.load_explore(ctx);
                        }
                    }
                    SidebarAction::OpenPlaylist(idx) => {
                        if let Some(pl) = self.playlists.get(idx).cloned() {
                            self.pages.clear();
                            self.open_page(ctx, &pl);
                        }
                    }
                    SidebarAction::OpenSignIn => {
                        self.sign_in_open = true;
                        self.sign_in_err = None;
                    }
                    SidebarAction::SignOut => self.sign_out(ctx),
                }
            }

            if show_right {
                let cur_id = self.player.current().map(|c| c.video_id.clone());
                let details = cur_id.as_deref().and_then(|id| self.details_cache.get(id));
                let loading_details = cur_id.as_deref().is_some()
                    && cur_id.as_deref() == self.details_loading.as_deref();
                let upcoming = self.player.queue().upcoming(3);
                let lyric_offset_ms = self.current_lyric_offset();
                let resp = egui::SidePanel::right("now_playing")
                    .default_width(self.cfg.right_panel_width)
                    .width_range(RIGHT_PANEL_MIN_WIDTH..=RIGHT_PANEL_MAX_WIDTH)
                    .resizable(true)
                    .frame(
                        egui::Frame::new()
                            .fill(SIDE)
                            .stroke(hairline_stroke())
                            .inner_margin(egui::Margin::same(14)),
                    )
                    .show(ctx, |ui| {
                        panels::now_playing::show(
                            ui,
                            NowPlayingProps {
                                tab: &mut self.right_tab,
                                lyrics_last_active: &mut self.lyrics_last_active,
                                context_title: self.player.context_title(),
                                current: self.player.current(),
                                playing: self.player.playing(),
                                position: self.player.position(),
                                palette,
                                queue: self.player.queue().items(),
                                current_index: self.player.queue().current_index(),
                                upcoming: &upcoming,
                                artist: details.and_then(|d| d.artist.as_ref()),
                                lyrics: details.and_then(|d| d.lyrics.as_ref()),
                                lyric_offset_ms,
                                details_loading: loading_details,
                                liked: current_liked,
                                downloaded: current_downloaded,
                                downloading: current_downloading,
                                autoplay: self.player.autoplay(),
                                locale,
                            },
                        )
                    });
                let new_w = resp.response.rect.width();
                if (new_w - self.cfg.right_panel_width).abs() > 1.0 {
                    self.cfg.right_panel_width = new_w;
                }
                if let Some(act) = resp.inner {
                    match act {
                        RightPanelAction::Close => {
                            self.cfg.right_panel_open = false;
                            self.save_cfg_quiet();
                        }
                        RightPanelAction::ExpandFull => {
                            self.expanded_player = true;
                        }
                        RightPanelAction::ToggleLike => self.toggle_like_current(ctx),
                        RightPanelAction::ToggleDownload => self.toggle_download_current(ctx),
                        RightPanelAction::Seek(to) => self.player.seek(to),
                        RightPanelAction::AdjustLyricsOffset(ms) => {
                            self.set_current_lyric_offset(ms);
                        }
                        RightPanelAction::JumpQueue(i) => self.player.jump(i),
                        RightPanelAction::RemoveQueue(i) => self.player.remove(i),
                        RightPanelAction::OpenQueuePage => {
                            self.nav = Nav::Queue;
                            self.pages.clear();
                        }
                        RightPanelAction::SetAutoplay(on) => self.player.set_autoplay(on),
                    }
                }
            }

            egui::CentralPanel::default()
                .frame(
                    egui::Frame::new()
                        .fill(Color32::TRANSPARENT)
                        .inner_margin(egui::Margin {
                            left: 24,
                            right: 24,
                            top: 8,
                            bottom: 0,
                        }),
                )
                .show(ctx, |ui| {
                    let top_action = ui
                        .allocate_ui(egui::vec2(ui.available_width(), TOP_BAR_HEIGHT), |ui| {
                            panels::top_bar::show(
                                ui,
                                TopBarProps {
                                    can_go_back: !self.pages.is_empty(),
                                    query: &mut self.query,
                                    focus_search: &mut self.focus_search,
                                    signed_in: self.api.signed_in(),
                                    account: self.account.as_ref(),
                                    locale,
                                },
                            )
                        })
                        .inner;
                    if let Some(act) = top_action {
                        match act {
                            TopBarAction::Back => {
                                self.pages.pop();
                            }
                            TopBarAction::Refresh => self.refresh_active_page(ctx),
                            TopBarAction::SubmitSearch => self.run_search(ctx),
                            TopBarAction::OpenSignIn => {
                                self.sign_in_open = true;
                                self.sign_in_err = None;
                            }
                            TopBarAction::OpenSettings => {
                                self.nav = Nav::Settings;
                                self.pages.clear();
                            }
                        }
                    }
                    ui.add_space(6.0);

                    if let Some(err) = self.player.audio_error() {
                        let msg = format!(
                            "{}: {}",
                            tr(locale, Text::AudioUnavailablePrefix),
                            tr_audio_error(locale, err)
                        );
                        ui.colored_label(ERROR, msg);
                    }
                    if let Some(notice) = &self.notice {
                        let mut dismiss = false;
                        ui.horizontal(|ui| {
                            ui.colored_label(ERROR, notice);
                            if icon_button(
                                ui,
                                regular::X,
                                tr(locale, Text::PanelCloseTip),
                                13.0,
                                ERROR,
                                false,
                            )
                            .clicked()
                            {
                                dismiss = true;
                            }
                        });
                        if dismiss {
                            self.notice = None;
                        }
                    }
                    if !self.pages.is_empty() {
                        let page = self.pages.last().unwrap();
                        let err_txt = page.error.as_ref().map(|e| tr_api_error(locale, e));
                        let action = list_page(
                            ui,
                            ListProps {
                                title: &page.title,
                                items: &page.items,
                                loading: page.loading,
                                error: err_txt.as_deref(),
                                current_video_id: self
                                    .player
                                    .current()
                                    .map(|c| c.video_id.as_str()),
                                locale,
                            },
                        );
                        self.apply_list_action(ctx, ListRef::Page, action);
                        return;
                    }

                    match self.nav {
                        Nav::Home => {
                            let err_txt = self.home.error.as_ref().map(|e| tr_api_error(locale, e));
                            let action = pages::feed::show(
                                ui,
                                FeedProps {
                                    id: "home_feed",
                                    feed: &self.home.feed,
                                    loading: self.home.loading,
                                    error: err_txt.as_deref(),
                                    current_video_id: self
                                        .player
                                        .current()
                                        .map(|c| c.video_id.as_str()),
                                    locale,
                                },
                            );
                            if let Some(act) = action {
                                self.handle_feed_action(ctx, true, act);
                            }
                        }
                        Nav::Explore => {
                            if self.explore.ticket == 0 {
                                self.load_explore(ctx);
                            }
                            let err_txt =
                                self.explore.error.as_ref().map(|e| tr_api_error(locale, e));
                            let action = pages::feed::show(
                                ui,
                                FeedProps {
                                    id: "explore_feed",
                                    feed: &self.explore.feed,
                                    loading: self.explore.loading,
                                    error: err_txt.as_deref(),
                                    current_video_id: self
                                        .player
                                        .current()
                                        .map(|c| c.video_id.as_str()),
                                    locale,
                                },
                            );
                            if let Some(act) = action {
                                self.handle_feed_action(ctx, false, act);
                            }
                        }
                        Nav::Search => {
                            let err_txt =
                                self.search.error.as_ref().map(|e| tr_api_error(locale, e));
                            let out = pages::search::show(
                                ui,
                                &mut self.filter,
                                self.search.ticket != 0,
                                &self.search.title,
                                &self.search.items,
                                self.search.loading,
                                err_txt.as_deref(),
                                self.player.current().map(|c| c.video_id.as_str()),
                                locale,
                            );
                            if out.filter_changed {
                                self.run_search(ctx);
                            }
                            self.apply_list_action(ctx, ListRef::Search, out.action);
                        }
                        Nav::Liked => {
                            if self.liked.ticket == 0 {
                                self.load_liked(ctx);
                            }
                            let err_txt =
                                self.liked.error.as_ref().map(|e| tr_api_error(locale, e));
                            let title = if self.liked.title.is_empty() {
                                tr(locale, Text::LikedTitle)
                            } else {
                                &self.liked.title
                            };
                            let action = list_page(
                                ui,
                                ListProps {
                                    title,
                                    items: &self.liked.items,
                                    loading: self.liked.loading,
                                    error: err_txt.as_deref(),
                                    current_video_id: self
                                        .player
                                        .current()
                                        .map(|c| c.video_id.as_str()),
                                    locale,
                                },
                            );
                            self.apply_list_action(ctx, ListRef::Liked, action);
                        }
                        Nav::Downloads => {
                            let action = pages::downloads::show(
                                ui,
                                &self.downloads,
                                self.player.current().map(|c| c.video_id.as_str()),
                                locale,
                            );
                            if let Some(act) = action {
                                let title = tr(locale, Text::DownloadsTitle).to_owned();
                                match act {
                                    DownloadsAction::PlayAll => {
                                        let items: Vec<Item> =
                                            self.downloads.iter().map(|d| d.item.clone()).collect();
                                        self.player.play_list(&items, 0, title);
                                    }
                                    DownloadsAction::PlayAt(i) => {
                                        let items: Vec<Item> =
                                            self.downloads.iter().map(|d| d.item.clone()).collect();
                                        self.player.play_list(&items, i, title);
                                    }
                                    DownloadsAction::PlayNext(i) => {
                                        if let Some(d) = self.downloads.get(i) {
                                            self.player.play_next(d.item.clone());
                                        }
                                    }
                                    DownloadsAction::Enqueue(i) => {
                                        if let Some(d) = self.downloads.get(i) {
                                            self.player.enqueue(d.item.clone());
                                        }
                                    }
                                    DownloadsAction::Remove(id) => self.remove_download(&id),
                                }
                            }
                        }
                        Nav::Queue => {
                            let action = pages::queue::show(
                                ui,
                                self.player.queue().items(),
                                self.player.queue().current_index(),
                                self.player.autoplay(),
                                locale,
                            );
                            match action {
                                Some(QueueAction::Clear) => self.player.clear(),
                                Some(QueueAction::Jump(i)) => self.player.jump(i),
                                Some(QueueAction::Remove(i)) => self.player.remove(i),
                                Some(QueueAction::MoveUp(i)) if i > 0 => {
                                    self.player.move_item(i, i - 1);
                                }
                                Some(QueueAction::MoveDown(i)) => {
                                    self.player.move_item(i, i + 1);
                                }
                                Some(QueueAction::SetAutoplay(on)) => self.player.set_autoplay(on),
                                Some(QueueAction::MoveUp(_)) | None => {}
                            }
                        }
                        Nav::Settings => {
                            let msg = match (&self.save_err, self.save_msg) {
                                (Some(e), _) => {
                                    format!("{}: {e}", tr(locale, Text::SaveFailedPrefix))
                                }
                                (None, Some(t)) => tr(locale, t).to_owned(),
                                (None, None) => String::new(),
                            };
                            let sleep_remaining_mins = self
                                .player
                                .sleep_remaining()
                                .map(|d| d.as_secs().div_ceil(60).max(1));
                            let sleep_end_of_track = self.player.sleep_end_of_track();
                            let action = pages::settings::show(
                                ui,
                                SettingsState {
                                    signed_in: self.api.signed_in(),
                                    language: &mut self.cfg.language,
                                    quality: &mut self.cfg.audio_quality,
                                    normalize_volume: &mut self.cfg.normalize_volume,
                                    playback_speed: &mut self.cfg.playback_speed,
                                    sleep_remaining_mins,
                                    sleep_end_of_track,
                                    eq_enabled: self.cfg.eq.enabled,
                                    cookie_edit: &mut self.cookie_edit,
                                    args_edit: &mut self.args_edit,
                                    save_msg: &msg,
                                    locale,
                                },
                            );
                            match action {
                                Some(SettingsAction::Save) => self.save_settings(ctx),
                                Some(SettingsAction::LanguageChanged) => {
                                    self.locale = self.cfg.language.resolve();
                                    self.api =
                                        Client::with_lang(&self.cfg.cookie, self.locale.hl_code());
                                    self.update_player_api();
                                    self.save_cfg_quiet();
                                    self.load_home(ctx, None);
                                    if self.explore.ticket != 0 {
                                        self.load_explore(ctx);
                                    }
                                }
                                Some(SettingsAction::QualityChanged) => {
                                    self.update_player_api();
                                    self.save_cfg_quiet();
                                }
                                Some(SettingsAction::NormalizeChanged) => {
                                    self.player.set_normalize_volume(self.cfg.normalize_volume);
                                    self.save_cfg_quiet();
                                }
                                Some(SettingsAction::SpeedChanged) => {
                                    self.player.set_speed(self.cfg.playback_speed);
                                    self.save_cfg_quiet();
                                }
                                Some(SettingsAction::SetSleepTimer(mode)) => {
                                    self.player.set_sleep_timer(mode);
                                }
                                Some(SettingsAction::OpenEq) => {
                                    self.eq_open = true;
                                }
                                Some(SettingsAction::OpenSignIn) => {
                                    self.sign_in_open = true;
                                    self.sign_in_err = None;
                                }
                                Some(SettingsAction::SignOut) => self.sign_out(ctx),
                                None => {}
                            }
                        }
                    }
                });
        }

        if self.eq_open
            && let Some(act) = panels::eq_modal::show(ctx, &mut self.cfg.eq, locale)
        {
            match act {
                EqModalAction::Changed => {
                    self.player.set_eq(self.cfg.eq.clone());
                    self.save_cfg_quiet();
                }
                EqModalAction::Close => self.eq_open = false,
            }
        }

        if self.sign_in_open {
            let modal_action = panels::sign_in_modal::show(
                ctx,
                SignInModalProps {
                    tab: &mut self.sign_in_tab,
                    browsers: &self.browsers,
                    importing: self.sign_in_busy,
                    error: self.sign_in_err.as_deref(),
                    cookie_edit: &mut self.cookie_edit,
                    locale,
                },
            );
            if let Some(act) = modal_action {
                match act {
                    SignInModalAction::Close => {
                        self.sign_in_open = false;
                        self.sign_in_err = None;
                    }
                    SignInModalAction::ImportBrowser(spec) => {
                        self.start_browser_import(ctx, spec);
                    }
                    SignInModalAction::SaveCookie => {
                        let raw = self.cookie_edit.trim().to_owned();
                        if !auth::has_sapisid(&raw) {
                            self.sign_in_err = Some(tr(locale, Text::SavedNoSapisid).to_owned());
                        } else {
                            self.sign_in_open = false;
                            self.sign_in_err = None;
                            self.apply_signed_in_session(ctx, raw, None);
                        }
                    }
                }
            }
        }

        if self.player.playing() {
            let interval = if show_expanded || show_right {
                Duration::from_millis(160)
            } else {
                Duration::from_millis(250)
            };
            ctx.request_repaint_after(interval);
        }
        self.persist_prefs();
    }
}
