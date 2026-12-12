//! The player: owns the queue, asks worker threads for audio, feeds the audio
//! output, and moves on when a song ends. Lives on the UI thread; call
//! [`Player::update`] every frame.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use crate::api::{Client, Item};
use crate::audio::{Audio, AudioOutput, Status};
use crate::downloads::DownloadStore;
use crate::eq::EqSettings;
use crate::error::{ApiError, AudioError, PlayerError, StreamError};
use crate::innertube_stream::normalization_gain;
use crate::queue::{Queue, RepeatMode};
use crate::session::SessionSnapshot;
use crate::stream::{self, AudioQuality, Track};

/// Sleep timer options.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SleepTimerMode {
    #[default]
    Off,
    Minutes(u64),
    EndOfTrack,
}

type Wake = Arc<dyn Fn() + Send + Sync>;

/// Narrow port for fetching track audio bytes.
pub trait TrackLoader: Send + Sync {
    fn fetch(&self, video_id: &str) -> Result<Track, StreamError>;
}

/// Narrow port for fetching autoplay recommendations.
pub trait RadioSource: Send + Sync {
    fn radio(&self, video_id: &str) -> Result<Vec<Item>, ApiError>;
}

struct StreamLoader {
    http: reqwest::blocking::Client,
    cookie: String,
    ytdlp_args: Vec<String>,
    quality: AudioQuality,
    downloads: DownloadStore,
}

impl TrackLoader for StreamLoader {
    fn fetch(&self, video_id: &str) -> Result<Track, StreamError> {
        if let Some(local) = self.downloads.load_track(video_id) {
            return Ok(local);
        }
        stream::fetch_with_cookie(
            &self.http,
            &self.cookie,
            video_id,
            &self.ytdlp_args,
            self.quality,
        )
    }
}

impl RadioSource for Client {
    fn radio(&self, video_id: &str) -> Result<Vec<Item>, ApiError> {
        Client::radio(self, video_id)
    }
}

enum Event {
    Fetched {
        video_id: String,
        result: Result<Track, StreamError>,
    },
    Radio {
        result: Result<Vec<Item>, ApiError>,
        advance: bool,
    },
}

/// Recently fetched songs, so going back or replaying is instant and the next
/// song can be prefetched.
#[derive(Default)]
struct Cache {
    map: HashMap<String, Track>,
    order: VecDeque<String>,
}

impl Cache {
    const MAX: usize = 6;

    fn get(&self, id: &str) -> Option<Track> {
        self.map.get(id).cloned()
    }

    fn put(&mut self, id: String, track: Track) {
        if self.map.insert(id.clone(), track).is_none() {
            self.order.push_back(id);
        }
        while self.order.len() > Self::MAX {
            if let Some(old) = self.order.pop_front() {
                self.map.remove(&old);
            }
        }
    }
}

/// Initial playback preferences restored from config.
#[derive(Clone)]
pub struct PlayerPrefs {
    pub volume: f32,
    pub autoplay: bool,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub quality: AudioQuality,
    pub eq: EqSettings,
    pub normalize_volume: bool,
    pub playback_speed: f32,
}

pub struct Player {
    audio: Result<Box<dyn AudioOutput>, AudioError>,
    queue: Queue,
    radio: Arc<dyn RadioSource>,
    loader: Arc<dyn TrackLoader>,
    http: reqwest::blocking::Client,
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
    error: Option<PlayerError>,
    volume: f32,
    speed: f32,
    normalize_volume: bool,
    track_loudness_db: Option<f32>,
    sleep_deadline: Option<Instant>,
    sleep_end_of_track: bool,
    autoplay: bool,
    context_title: String,
    radio_pending: bool,
    radio_seed: String,
    ended_tag: u64,
}

impl Player {
    pub fn new(
        api: Client,
        cookie: String,
        ytdlp_args: Vec<String>,
        downloads: DownloadStore,
        prefs: PlayerPrefs,
        wake: Wake,
    ) -> Self {
        let audio = {
            let wake = wake.clone();
            Audio::new(prefs.eq.clone(), move || wake())
                .map(|a| Box::new(a) as Box<dyn AudioOutput>)
        };
        let http = stream::http_client();
        let loader: Arc<dyn TrackLoader> = Arc::new(StreamLoader {
            http: http.clone(),
            cookie,
            ytdlp_args,
            quality: prefs.quality,
            downloads,
        });
        Self::with_deps(
            audio,
            Arc::new(api),
            loader,
            http,
            Queue::default(),
            prefs,
            wake,
        )
    }

    /// Dependency-injected constructor used by tests and [`Player::new`].
    pub fn with_deps(
        audio: Result<Box<dyn AudioOutput>, AudioError>,
        radio: Arc<dyn RadioSource>,
        loader: Arc<dyn TrackLoader>,
        http: reqwest::blocking::Client,
        mut queue: Queue,
        prefs: PlayerPrefs,
        wake: Wake,
    ) -> Self {
        let volume = prefs.volume.clamp(0.0, 1.0);
        let speed = prefs.playback_speed.clamp(0.5, 2.0);
        if let Ok(a) = &audio {
            a.set_volume(volume * volume);
            a.set_speed(speed);
        }
        queue.set_shuffle(prefs.shuffle);
        queue.set_repeat(prefs.repeat);
        let (tx, rx) = mpsc::channel();
        Self {
            audio,
            queue,
            radio,
            loader,
            http,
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
            speed,
            normalize_volume: prefs.normalize_volume,
            track_loudness_db: None,
            sleep_deadline: None,
            sleep_end_of_track: false,
            autoplay: prefs.autoplay,
            context_title: String::new(),
            radio_pending: false,
            radio_seed: String::new(),
            ended_tag: 0,
        }
    }

    pub fn set_api(
        &mut self,
        api: Client,
        cookie: String,
        ytdlp_args: Vec<String>,
        quality: AudioQuality,
        downloads: DownloadStore,
    ) {
        self.radio = Arc::new(api);
        self.loader = Arc::new(StreamLoader {
            http: self.http.clone(),
            cookie,
            ytdlp_args,
            quality,
            downloads,
        });
    }

    pub fn set_eq(&self, eq: EqSettings) {
        if let Ok(a) = &self.audio {
            a.set_eq(eq);
        }
    }

    /// Returns the already-downloaded audio buffer if `video_id` is in RAM cache.
    pub fn cached_track(&self, video_id: &str) -> Option<Track> {
        self.cache.get(video_id)
    }

    fn apply_effective_volume(&self) {
        let gain = if self.normalize_volume {
            normalization_gain(self.track_loudness_db)
        } else {
            1.0
        };
        let effective = (self.volume * self.volume * gain).clamp(0.0, 1.5);
        if let Ok(a) = &self.audio {
            a.set_volume(effective);
        }
    }

    #[cfg(test)]
    pub fn speed(&self) -> f32 {
        self.speed
    }

    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed.clamp(0.5, 2.0);
        if let Ok(a) = &self.audio {
            a.set_speed(self.speed);
        }
    }

    #[cfg(test)]
    pub fn normalize_volume(&self) -> bool {
        self.normalize_volume
    }

    pub fn set_normalize_volume(&mut self, on: bool) {
        self.normalize_volume = on;
        self.apply_effective_volume();
    }

    pub fn set_sleep_timer(&mut self, mode: SleepTimerMode) {
        match mode {
            SleepTimerMode::Off => {
                self.sleep_deadline = None;
                self.sleep_end_of_track = false;
            }
            SleepTimerMode::Minutes(mins) => {
                self.sleep_deadline = Some(Instant::now() + Duration::from_secs(mins.max(1) * 60));
                self.sleep_end_of_track = false;
            }
            SleepTimerMode::EndOfTrack => {
                self.sleep_deadline = None;
                self.sleep_end_of_track = true;
            }
        }
    }

    pub fn sleep_end_of_track(&self) -> bool {
        self.sleep_end_of_track
    }

    pub fn sleep_remaining(&self) -> Option<Duration> {
        self.sleep_deadline
            .map(|d| d.saturating_duration_since(Instant::now()))
    }

    #[cfg(test)]
    pub fn sleep_active(&self) -> bool {
        self.sleep_deadline.is_some() || self.sleep_end_of_track
    }

    pub fn session_snapshot(&self) -> SessionSnapshot {
        SessionSnapshot {
            items: self.queue.items().to_vec(),
            current_index: self.queue.current_index(),
            position_secs: self.position().as_secs_f64(),
            context_title: self.context_title.clone(),
        }
    }

    /// Restores a previously saved queue (paused on startup until user presses Play).
    pub fn restore_session(&mut self, snap: SessionSnapshot) {
        if snap.is_empty() {
            return;
        }
        self.context_title = snap.context_title;
        self.queue.restore(snap.items, snap.current_index);
    }

    pub fn move_item(&mut self, from: usize, to: usize) {
        if self.queue.move_item(from, to) {
            self.prefetch_next();
        }
    }

    pub fn set_playing(&mut self, play: bool) {
        let Ok(audio) = &self.audio else { return };
        match self.status() {
            Some(s) if play && s.finished => self.seek(Duration::ZERO),
            Some(_) if play => audio.play(),
            Some(_) => audio.pause(),
            None if play && self.want.is_none() && self.queue.current().is_some() => {
                self.load_current()
            }
            None => {}
        }
    }

    // ---- state for the UI ------------------------------------------------------

    pub fn audio_error(&self) -> Option<&AudioError> {
        self.audio.as_ref().err()
    }
    pub fn queue(&self) -> &Queue {
        &self.queue
    }
    pub fn current(&self) -> Option<&Item> {
        self.queue.current()
    }
    pub fn error(&self) -> Option<&PlayerError> {
        self.error.as_ref()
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
    pub fn shuffle(&self) -> bool {
        self.queue.shuffle()
    }
    pub fn repeat(&self) -> RepeatMode {
        self.queue.repeat()
    }
    pub fn context_title(&self) -> &str {
        &self.context_title
    }
    fn status(&self) -> Option<Status> {
        self.audio
            .as_ref()
            .ok()
            .map(|a| a.status())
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

    pub fn play_list(&mut self, items: &[Item], start: usize, context: impl Into<String>) {
        self.context_title = context.into();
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
        self.context_title.clear();
    }

    pub fn jump(&mut self, index: usize) {
        if self.queue.jump(index).is_some() {
            self.load_current();
        }
    }

    pub fn next(&mut self) {
        self.advance(false);
    }

    fn advance(&mut self, automatic: bool) {
        if self.queue.advance(automatic).is_some() {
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

    pub fn toggle_shuffle(&mut self) {
        self.set_shuffle(!self.queue.shuffle());
    }

    pub fn set_shuffle(&mut self, on: bool) {
        self.queue.set_shuffle(on);
        self.prefetch_next();
    }

    pub fn cycle_repeat(&mut self) {
        let next = self.queue.repeat().next();
        self.queue.set_repeat(next);
    }

    pub fn set_repeat(&mut self, mode: RepeatMode) {
        self.queue.set_repeat(mode);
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
        self.apply_effective_volume();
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

    /// Retries loading the currently selected queue track (e.g. after a transient stream error).
    pub fn retry_current(&mut self) {
        if self.queue.current().is_some() {
            self.load_current();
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
        if let Some(track) = self.cache.get(&id) {
            self.start(track);
        } else {
            self.duration = Duration::ZERO;
            self.want = Some(id.clone());
            self.fetch(id);
        }
    }

    fn start(&mut self, track: Track) {
        self.want = None;
        self.duration = track.duration;
        self.track_loudness_db = track.loudness_db;
        self.apply_effective_volume();
        if let Ok(a) = &self.audio {
            a.load(track.bytes, self.tag);
        }
        self.prefetch_next();
    }

    fn fetch(&mut self, video_id: String) {
        if self.in_flight.contains(&video_id) {
            return;
        }
        self.in_flight.push(video_id.clone());
        let (tx, loader, wake) = (self.tx.clone(), self.loader.clone(), self.wake.clone());
        thread::spawn(move || {
            let result = loader.fetch(&video_id);
            let _ = tx.send(Event::Fetched { video_id, result });
            wake();
        });
    }

    fn prefetch_next(&mut self) {
        if let Some(idx) = self.queue.peek_next_index()
            && let Some(item) = self.queue.items().get(idx)
            && self.cache.get(&item.video_id).is_none()
        {
            self.fetch(item.video_id.clone());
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
            return;
        }
        self.radio_seed.clone_from(&seed);
        self.radio_pending = true;
        let (tx, radio, wake) = (self.tx.clone(), self.radio.clone(), self.wake.clone());
        thread::spawn(move || {
            let result = radio.radio(&seed);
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
                            self.cache.put(video_id, track.clone());
                            if wanted {
                                self.start(track);
                            }
                        }
                        Err(e) if wanted => {
                            self.want = None;
                            self.error = Some(PlayerError::Stream(e));
                        }
                        Err(e) => log::warn!("prefetch {video_id}: {e}"),
                    }
                }
                Event::Radio { result, advance } => {
                    self.radio_pending = false;
                    match result.map(|items| self.queue.extend_unique(items)) {
                        Ok(added) if added > 0 => {
                            if advance {
                                self.advance(false);
                            } else {
                                self.prefetch_next();
                            }
                        }
                        Ok(_) if advance => self.stop(),
                        Ok(_) => {}
                        Err(e) => {
                            self.error = Some(PlayerError::Autoplay(e));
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
            self.error = Some(PlayerError::Audio(e));
        }
        if let Some(deadline) = self.sleep_deadline
            && Instant::now() >= deadline
        {
            self.sleep_deadline = None;
            self.set_playing(false);
        }
        if let Some(s) = self.status()
            && s.finished
            && self.ended_tag != self.tag
        {
            self.ended_tag = self.tag;
            if self.sleep_end_of_track {
                self.sleep_end_of_track = false;
                self.set_playing(false);
            } else {
                self.advance(true);
            }
        }
        if self.autoplay
            && self.error.is_none()
            && let Some(i) = self.queue.current_index()
            && i + 1 == self.queue.len()
            && !self.radio_pending
            && self.want.is_none()
        {
            self.fetch_radio(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    struct FakeAudio {
        state: Mutex<Status>,
        loads: Mutex<Vec<u64>>,
        next_err: Mutex<Option<AudioError>>,
    }

    impl FakeAudio {
        fn new() -> Self {
            Self {
                state: Mutex::new(Status::default()),
                loads: Mutex::new(Vec::new()),
                next_err: Mutex::new(None),
            }
        }
    }

    impl AudioOutput for FakeAudio {
        fn load(&self, _bytes: Arc<[u8]>, tag: u64) {
            self.loads.lock().unwrap().push(tag);
            *self.state.lock().unwrap() = Status {
                tag,
                pos: Duration::ZERO,
                loaded: true,
                paused: false,
                finished: false,
            };
        }
        fn play(&self) {
            self.state.lock().unwrap().paused = false;
        }
        fn pause(&self) {
            self.state.lock().unwrap().paused = true;
        }
        fn seek(&self, to: Duration) {
            let mut st = self.state.lock().unwrap();
            st.pos = to;
            st.finished = false;
        }
        fn set_volume(&self, _v: f32) {}
        fn set_speed(&self, _speed: f32) {}
        fn set_eq(&self, _eq: EqSettings) {}
        fn stop(&self) {
            let mut st = self.state.lock().unwrap();
            st.loaded = false;
        }
        fn status(&self) -> Status {
            *self.state.lock().unwrap()
        }
        fn take_error(&self) -> Option<AudioError> {
            self.next_err.lock().unwrap().take()
        }
    }

    struct FakeLoader {
        fail_id: Option<&'static str>,
    }

    impl TrackLoader for FakeLoader {
        fn fetch(&self, video_id: &str) -> Result<Track, StreamError> {
            if self.fail_id == Some(video_id) {
                return Err(StreamError::EmptyStream);
            }
            Ok(Track {
                bytes: Arc::from(vec![1, 2, 3]),
                duration: Duration::from_secs(180),
                loudness_db: None,
            })
        }
    }

    struct FakeRadio {
        result: Result<Vec<Item>, ApiError>,
    }

    impl RadioSource for FakeRadio {
        fn radio(&self, _video_id: &str) -> Result<Vec<Item>, ApiError> {
            self.result.clone()
        }
    }

    fn song(id: &str) -> Item {
        Item {
            video_id: id.into(),
            title: id.into(),
            ..Item::default()
        }
    }

    fn pump(p: &mut Player, expected_loaded_id: Option<&str>) {
        for _ in 0..50 {
            p.update();
            let done = match expected_loaded_id {
                Some(id) => p.current().map(|c| c.video_id.as_str()) == Some(id) && !p.loading(),
                None => !p.loading() && !p.radio_pending,
            };
            if done && p.in_flight.is_empty() {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn plays_list_prefetches_next_and_advances() {
        let audio = Arc::new(FakeAudio::new());
        struct SharedAudio(Arc<FakeAudio>);
        impl AudioOutput for SharedAudio {
            fn load(&self, b: Arc<[u8]>, t: u64) {
                self.0.load(b, t);
            }
            fn play(&self) {
                self.0.play();
            }
            fn pause(&self) {
                self.0.pause();
            }
            fn seek(&self, to: Duration) {
                self.0.seek(to);
            }
            fn set_volume(&self, v: f32) {
                self.0.set_volume(v);
            }
            fn set_speed(&self, sp: f32) {
                self.0.set_speed(sp);
            }
            fn set_eq(&self, eq: EqSettings) {
                self.0.set_eq(eq);
            }
            fn stop(&self) {
                self.0.stop();
            }
            fn status(&self) -> Status {
                self.0.status()
            }
            fn take_error(&self) -> Option<AudioError> {
                self.0.take_error()
            }
        }

        let prefs = PlayerPrefs {
            volume: 0.8,
            autoplay: false,
            shuffle: false,
            repeat: RepeatMode::Off,
            quality: AudioQuality::High,
            eq: EqSettings::default(),
            normalize_volume: true,
            playback_speed: 1.0,
        };
        let mut p = Player::with_deps(
            Ok(Box::new(SharedAudio(audio.clone()))),
            Arc::new(FakeRadio { result: Ok(vec![]) }),
            Arc::new(FakeLoader { fail_id: None }),
            stream::http_client(),
            Queue::with_seed(1),
            prefs,
            Arc::new(|| {}),
        );

        p.play_list(&[song("a"), song("b")], 0, "Test");
        pump(&mut p, Some("a"));
        assert!(p.playing());
        assert_eq!(p.context_title(), "Test");
        assert!(p.cache.get("b").is_some(), "next song should be prefetched");

        // Simulate track finishing.
        audio.state.lock().unwrap().finished = true;
        p.update();
        assert_eq!(p.current().unwrap().video_id, "b");
        assert!(!p.loading(), "prefetched track starts immediately");
    }

    #[test]
    fn surfaces_stream_and_autoplay_errors() {
        let prefs = PlayerPrefs {
            volume: 0.8,
            autoplay: true,
            shuffle: false,
            repeat: RepeatMode::Off,
            quality: AudioQuality::High,
            eq: EqSettings::default(),
            normalize_volume: true,
            playback_speed: 1.0,
        };
        let mut p = Player::with_deps(
            Ok(Box::new(FakeAudio::new())),
            Arc::new(FakeRadio {
                result: Err(ApiError::NotSignedIn),
            }),
            Arc::new(FakeLoader {
                fail_id: Some("bad"),
            }),
            stream::http_client(),
            Queue::with_seed(1),
            prefs,
            Arc::new(|| {}),
        );

        p.play_list(&[song("bad")], 0, "");
        pump(&mut p, None);
        assert_eq!(
            p.error(),
            Some(&PlayerError::Stream(StreamError::EmptyStream))
        );
        assert!(!p.loading());

        // Advancing past the end triggers autoplay radio and surfaces radio errors.
        p.next();
        pump(&mut p, None);
        assert_eq!(
            p.error(),
            Some(&PlayerError::Autoplay(ApiError::NotSignedIn))
        );
    }

    #[test]
    fn supports_speed_normalization_sleep_timer_and_queue_move() {
        let prefs = PlayerPrefs {
            volume: 0.8,
            autoplay: false,
            shuffle: false,
            repeat: RepeatMode::Off,
            quality: AudioQuality::High,
            eq: EqSettings::default(),
            normalize_volume: true,
            playback_speed: 1.0,
        };
        let mut p = Player::with_deps(
            Ok(Box::new(FakeAudio::new())),
            Arc::new(FakeRadio { result: Ok(vec![]) }),
            Arc::new(FakeLoader { fail_id: None }),
            stream::http_client(),
            Queue::with_seed(1),
            prefs,
            Arc::new(|| {}),
        );
        p.set_speed(1.5);
        assert!((p.speed() - 1.5).abs() < 0.01);
        p.set_normalize_volume(false);
        assert!(!p.normalize_volume());
        p.set_sleep_timer(SleepTimerMode::EndOfTrack);
        assert!(p.sleep_active());
        p.set_sleep_timer(SleepTimerMode::Off);
        assert!(!p.sleep_active());

        p.play_list(&[song("a"), song("b"), song("c")], 0, "Q");
        p.move_item(2, 1);
        assert_eq!(p.queue().items()[1].video_id, "c");
    }
}
