//! The player: owns the queue, asks worker threads for audio, feeds the audio
//! thread, and moves on when a song ends. Lives on the UI thread; call
//! [`Player::update`] every frame.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use crate::api::{Client, Item};
use crate::audio::Audio;
use crate::queue::Queue;
use crate::stream::{self, Track};

type Wake = Arc<dyn Fn() + Send + Sync>;

enum Event {
    Fetched {
        video_id: String,
        result: Result<Track, String>,
    },
    Radio {
        result: Result<Vec<Item>, String>,
        advance: bool,
    },
}

/// Recently fetched songs, so going back or replaying is instant and the next
/// song can be prefetched.
#[derive(Default)]
struct Cache {
    map: HashMap<String, (Arc<[u8]>, Duration)>,
    order: VecDeque<String>,
}

impl Cache {
    const MAX: usize = 6;

    fn get(&self, id: &str) -> Option<(Arc<[u8]>, Duration)> {
        self.map.get(id).cloned()
    }

    fn put(&mut self, id: String, track: Track) {
        if self
            .map
            .insert(id.clone(), (track.bytes, track.duration))
            .is_none()
        {
            self.order.push_back(id);
        }
        while self.order.len() > Self::MAX {
            if let Some(old) = self.order.pop_front() {
                self.map.remove(&old);
            }
        }
    }
}

pub struct Player {
    audio: Result<Audio, String>,
    queue: Queue,
    api: Client,
    http: reqwest::blocking::Client,
    ytdlp_args: Arc<Vec<String>>,
    wake: Wake,
    tx: Sender<Event>,
    rx: Receiver<Event>,

    cache: Cache,
    in_flight: Vec<String>,
    /// The song we want playing; it may still be downloading.
    want: Option<String>,
    /// Bumped on every load so the audio thread's status can be matched to it.
    tag: u64,
    duration: Duration,
    error: Option<String>,
    volume: f32,
    autoplay: bool,
    radio_pending: bool,
    radio_seed: String,
    ended_tag: u64,
}

impl Player {
    pub fn new(
        api: Client,
        ytdlp_args: Vec<String>,
        volume: f32,
        autoplay: bool,
        wake: Wake,
    ) -> Self {
        let audio = {
            let wake = wake.clone();
            Audio::new(move || wake()).map_err(|e| e.to_string())
        };
        if let Ok(a) = &audio {
            a.set_volume(volume * volume);
        }
        let (tx, rx) = mpsc::channel();
        Self {
            audio,
            queue: Queue::default(),
            api,
            http: stream::http_client(),
            ytdlp_args: Arc::new(ytdlp_args),
            wake,
            tx,
            rx,
            cache: Cache::default(),
            in_flight: Vec::new(),
            want: None,
            tag: 0,
            duration: Duration::ZERO,
            error: None,
            volume,
            autoplay,
            radio_pending: false,
            radio_seed: String::new(),
            ended_tag: 0,
        }
    }

    pub fn set_api(&mut self, api: Client, ytdlp_args: Vec<String>) {
        self.api = api;
        self.ytdlp_args = Arc::new(ytdlp_args);
    }

    // ---- state for the UI ------------------------------------------------------

    pub fn audio_error(&self) -> Option<&str> {
        self.audio.as_ref().err().map(String::as_str)
    }
    pub fn queue(&self) -> &Queue {
        &self.queue
    }
    pub fn current(&self) -> Option<&Item> {
        self.queue.current()
    }
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }
    pub fn loading(&self) -> bool {
        self.want.is_some()
    }
    pub fn duration(&self) -> Duration {
        self.duration
    }
    pub fn volume(&self) -> f32 {
        self.volume
    }
    pub fn autoplay(&self) -> bool {
        self.autoplay
    }
    fn status(&self) -> Option<crate::audio::Status> {
        self.audio
            .as_ref()
            .ok()
            .map(Audio::status)
            .filter(|s| s.tag == self.tag && s.loaded)
    }
    pub fn position(&self) -> Duration {
        self.status()
            .map(|s| s.pos.min(self.duration.max(s.pos)))
            .unwrap_or_default()
    }
    pub fn playing(&self) -> bool {
        self.status().is_some_and(|s| !s.paused && !s.finished)
    }

    // ---- queue actions ------------------------------------------------------------

    pub fn play_list(&mut self, items: &[Item], start: usize) {
        if self.queue.replace(items, start).is_some() {
            self.load_current();
        }
    }

    pub fn enqueue(&mut self, item: Item) {
        if self.queue.push(item) {
            self.load_current();
        } else {
            self.prefetch_next();
        }
    }

    pub fn play_next(&mut self, item: Item) {
        if self.queue.insert_next(item) {
            self.load_current();
        } else {
            self.prefetch_next();
        }
    }

    pub fn remove(&mut self, index: usize) {
        if self.queue.remove(index) {
            if self.queue.current().is_some() {
                self.load_current();
            } else {
                self.stop();
            }
        }
    }

    pub fn clear(&mut self) {
        self.stop();
        self.queue.clear();
    }

    pub fn jump(&mut self, index: usize) {
        if self.queue.jump(index).is_some() {
            self.load_current();
        }
    }

    pub fn next(&mut self) {
        if self.queue.advance().is_some() {
            self.load_current();
        } else if self.autoplay {
            self.fetch_radio(true);
        } else {
            self.stop();
        }
    }

    pub fn prev(&mut self) {
        if self.position() > Duration::from_secs(3) || self.queue.current_index() == Some(0) {
            self.seek(Duration::ZERO);
        } else if self.queue.back().is_some() {
            self.load_current();
        }
    }

    // ---- transport ------------------------------------------------------------------

    pub fn toggle_pause(&mut self) {
        let Ok(audio) = &self.audio else { return };
        match self.status() {
            Some(s) if s.finished => self.seek(Duration::ZERO),
            Some(s) if s.paused => audio.play(),
            Some(_) => audio.pause(),
            None if self.want.is_none() && self.queue.current().is_some() => self.load_current(),
            None => {}
        }
    }

    pub fn seek(&mut self, to: Duration) {
        if let (Ok(audio), Some(_)) = (&self.audio, self.status()) {
            audio.seek(to.min(self.duration.saturating_sub(Duration::from_millis(500))));
            if self.status().is_some_and(|s| s.finished) {
                audio.play();
            }
        }
    }

    pub fn set_volume(&mut self, v: f32) {
        self.volume = v.clamp(0.0, 1.0);
        if let Ok(a) = &self.audio {
            a.set_volume(self.volume * self.volume); // closer to how loudness is heard
        }
    }

    pub fn set_autoplay(&mut self, on: bool) {
        self.autoplay = on;
    }

    pub fn stop(&mut self) {
        self.want = None;
        self.tag += 1;
        if let Ok(a) = &self.audio {
            a.stop();
        }
    }

    // ---- loading ------------------------------------------------------------------

    fn load_current(&mut self) {
        let Some(item) = self.queue.current() else {
            return;
        };
        let id = item.video_id.clone();
        self.error = None;
        self.tag += 1;
        if let Ok(a) = &self.audio {
            a.stop();
        }
        if let Some((bytes, dur)) = self.cache.get(&id) {
            self.start(bytes, dur);
        } else {
            self.duration = Duration::ZERO;
            self.want = Some(id.clone());
            self.fetch(id);
        }
    }

    fn start(&mut self, bytes: Arc<[u8]>, duration: Duration) {
        self.want = None;
        self.duration = duration;
        if let Ok(a) = &self.audio {
            a.load(bytes, self.tag);
        }
        self.prefetch_next();
    }

    fn fetch(&mut self, video_id: String) {
        if self.in_flight.contains(&video_id) {
            return;
        }
        self.in_flight.push(video_id.clone());
        let (tx, http, args, wake) = (
            self.tx.clone(),
            self.http.clone(),
            self.ytdlp_args.clone(),
            self.wake.clone(),
        );
        thread::spawn(move || {
            let result = stream::fetch(&http, &video_id, &args).map_err(|e| format!("{e:#}"));
            let _ = tx.send(Event::Fetched { video_id, result });
            wake();
        });
    }

    fn prefetch_next(&mut self) {
        let next = self
            .queue
            .current_index()
            .and_then(|i| self.queue.items().get(i + 1));
        if let Some(id) = next.map(|n| n.video_id.clone())
            && self.cache.get(&id).is_none()
        {
            self.fetch(id);
        }
    }

    fn fetch_radio(&mut self, advance: bool) {
        if self.radio_pending {
            return;
        }
        let Some(seed) = self.queue.items().last().map(|i| i.video_id.clone()) else {
            return;
        };
        if !advance && seed == self.radio_seed {
            return; // already tried this seed
        }
        self.radio_seed.clone_from(&seed);
        self.radio_pending = true;
        let (tx, api, wake) = (self.tx.clone(), self.api.clone(), self.wake.clone());
        thread::spawn(move || {
            let result = api.radio(&seed).map_err(|e| format!("{e:#}"));
            let _ = tx.send(Event::Radio { result, advance });
            wake();
        });
    }

    /// Handles finished downloads and song endings. Call once per frame.
    pub fn update(&mut self) {
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                Event::Fetched { video_id, result } => {
                    self.in_flight.retain(|v| *v != video_id);
                    let wanted = self.want.as_deref() == Some(video_id.as_str());
                    match result {
                        Ok(track) => {
                            let (bytes, dur) = (track.bytes.clone(), track.duration);
                            self.cache.put(video_id, track);
                            if wanted {
                                self.start(bytes, dur);
                            }
                        }
                        Err(e) if wanted => {
                            self.want = None;
                            self.error = Some(e);
                        }
                        Err(e) => log::warn!("prefetch {video_id}: {e}"),
                    }
                }
                Event::Radio { result, advance } => {
                    self.radio_pending = false;
                    match result.map(|items| self.queue.extend_unique(items)) {
                        Ok(added) if added > 0 => {
                            if advance {
                                self.next();
                            } else {
                                self.prefetch_next();
                            }
                        }
                        Ok(_) if advance => self.stop(),
                        Ok(_) => {}
                        Err(e) => {
                            self.error = Some(format!("autoplay: {e}"));
                            if advance {
                                self.stop();
                            }
                        }
                    }
                }
            }
        }
        if let Ok(a) = &self.audio
            && let Some(e) = a.take_error()
        {
            self.error = Some(e);
        }
        if let Some(s) = self.status()
            && s.finished
            && self.ended_tag != self.tag
        {
            self.ended_tag = self.tag;
            self.next();
        }
        // Keep the autoplay queue topped up before the last song ends.
        if self.autoplay
            && let Some(i) = self.queue.current_index()
            && i + 1 == self.queue.len()
            && !self.radio_pending
            && self.want.is_none()
        {
            self.fetch_radio(false);
        }
    }
}
