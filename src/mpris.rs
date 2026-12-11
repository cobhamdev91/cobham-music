//! System media controls & hardware media keys via MPRIS2 D-Bus on Linux.
//!
//! Registers `org.mpris.MediaPlayer2.cobham_music` on the session bus so KDE
//! Plasma / GNOME taskbar widgets, lock-screen controls, and keyboard
//! Play/Pause/Next/Prev keys control Cobham Music natively. Degrades silently
//! to a no-op if the session bus is unavailable or on non-Linux platforms.

use std::time::Duration;

use crate::queue::RepeatMode;

/// Commands emitted by the desktop environment / media keys.
#[derive(Debug, Clone)]
pub enum MediaCommand {
    Play,
    Pause,
    PlayPause,
    Stop,
    Next,
    Previous,
    SeekOffset(i64),
    SetPosition(Duration),
    SetVolume(f32),
    SetShuffle(bool),
    SetLoop(RepeatMode),
    Raise,
    Quit,
}

/// Playback metadata & state published to the desktop media controller.
#[derive(Clone, Default, PartialEq)]
pub struct MediaSnapshot {
    pub video_id: String,
    pub title: String,
    pub artists: String,
    pub album: String,
    pub art_url: String,
    pub playing: bool,
    pub has_track: bool,
    pub position: Duration,
    pub duration: Duration,
    pub volume: f32,
    pub shuffle: bool,
    pub repeat: RepeatMode,
}

#[cfg(target_os = "linux")]
mod platform {
    use std::collections::HashMap;
    use std::sync::mpsc::{self, Receiver, Sender};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    use zbus::interface;
    use zbus::zvariant::{ObjectPath, OwnedValue, Value};

    use super::{MediaCommand, MediaSnapshot};
    use crate::queue::RepeatMode;

    const BUS_NAME: &str = "org.mpris.MediaPlayer2.cobham_music";
    const OBJ_PATH: &str = "/org/mpris/MediaPlayer2";

    struct Shared {
        state: Mutex<MediaSnapshot>,
        cmd_tx: Sender<MediaCommand>,
        wake: Arc<dyn Fn() + Send + Sync>,
    }

    impl Shared {
        fn emit(&self, cmd: MediaCommand) {
            let _ = self.cmd_tx.send(cmd);
            (self.wake)();
        }
    }

    struct RootIface {
        shared: Arc<Shared>,
    }

    #[interface(name = "org.mpris.MediaPlayer2")]
    impl RootIface {
        fn raise(&self) {
            self.shared.emit(MediaCommand::Raise);
        }

        fn quit(&self) {
            self.shared.emit(MediaCommand::Quit);
        }

        #[zbus(property)]
        fn can_quit(&self) -> bool {
            true
        }

        #[zbus(property)]
        fn can_raise(&self) -> bool {
            true
        }

        #[zbus(property)]
        fn has_track_list(&self) -> bool {
            false
        }

        #[zbus(property)]
        fn identity(&self) -> String {
            "Cobham Music".into()
        }

        #[zbus(property)]
        fn desktop_entry(&self) -> String {
            "cobham-music".into()
        }

        #[zbus(property)]
        fn supported_uri_schemes(&self) -> Vec<String> {
            Vec::new()
        }

        #[zbus(property)]
        fn supported_mime_types(&self) -> Vec<String> {
            Vec::new()
        }
    }

    struct PlayerIface {
        shared: Arc<Shared>,
    }

    #[interface(name = "org.mpris.MediaPlayer2.Player")]
    impl PlayerIface {
        fn next(&self) {
            self.shared.emit(MediaCommand::Next);
        }

        fn previous(&self) {
            self.shared.emit(MediaCommand::Previous);
        }

        fn pause(&self) {
            self.shared.emit(MediaCommand::Pause);
        }

        fn play_pause(&self) {
            self.shared.emit(MediaCommand::PlayPause);
        }

        fn stop(&self) {
            self.shared.emit(MediaCommand::Stop);
        }

        fn play(&self) {
            self.shared.emit(MediaCommand::Play);
        }

        fn seek(&self, offset: i64) {
            self.shared.emit(MediaCommand::SeekOffset(offset));
        }

        fn set_position(&self, _track_id: ObjectPath<'_>, position: i64) {
            if position >= 0 {
                self.shared
                    .emit(MediaCommand::SetPosition(Duration::from_micros(
                        position as u64,
                    )));
            }
        }

        fn open_uri(&self, _uri: String) {}

        #[zbus(property)]
        fn playback_status(&self) -> String {
            let st = self.shared.state.lock().unwrap();
            if !st.has_track {
                "Stopped".into()
            } else if st.playing {
                "Playing".into()
            } else {
                "Paused".into()
            }
        }

        #[zbus(property)]
        fn loop_status(&self) -> String {
            let st = self.shared.state.lock().unwrap();
            match st.repeat {
                RepeatMode::Off => "None".into(),
                RepeatMode::All => "Playlist".into(),
                RepeatMode::One => "Track".into(),
            }
        }

        #[zbus(property)]
        fn set_loop_status(&self, status: String) {
            let mode = match status.as_str() {
                "Track" => RepeatMode::One,
                "Playlist" => RepeatMode::All,
                _ => RepeatMode::Off,
            };
            self.shared.emit(MediaCommand::SetLoop(mode));
        }

        #[zbus(property)]
        fn rate(&self) -> f64 {
            1.0
        }

        #[zbus(property)]
        fn set_rate(&self, _rate: f64) {}

        #[zbus(property)]
        fn shuffle(&self) -> bool {
            self.shared.state.lock().unwrap().shuffle
        }

        #[zbus(property)]
        fn set_shuffle(&self, on: bool) {
            self.shared.emit(MediaCommand::SetShuffle(on));
        }

        #[zbus(property)]
        fn metadata(&self) -> HashMap<String, OwnedValue> {
            let st = self.shared.state.lock().unwrap();
            let mut map = HashMap::new();
            if !st.has_track {
                return map;
            }
            let safe_id: String = st
                .video_id
                .chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .collect();
            let path_str = if safe_id.is_empty() {
                "/org/cobham/music/track/0".to_owned()
            } else {
                format!("/org/cobham/music/track/{safe_id}")
            };
            if let Ok(obj_path) = ObjectPath::try_from(path_str)
                && let Ok(v) = OwnedValue::try_from(Value::from(obj_path))
            {
                map.insert("mpris:trackid".into(), v);
            }
            if st.duration > Duration::ZERO {
                map.insert(
                    "mpris:length".into(),
                    OwnedValue::from(st.duration.as_micros() as i64),
                );
            }
            if !st.art_url.is_empty()
                && let Ok(v) = OwnedValue::try_from(Value::from(st.art_url.clone()))
            {
                map.insert("mpris:artUrl".into(), v);
            }
            if !st.title.is_empty()
                && let Ok(v) = OwnedValue::try_from(Value::from(st.title.clone()))
            {
                map.insert("xesam:title".into(), v);
            }
            if !st.artists.is_empty() {
                let artists: Vec<String> = st
                    .artists
                    .split(',')
                    .map(|s| s.trim().to_owned())
                    .filter(|s| !s.is_empty())
                    .collect();
                if let Ok(v) = OwnedValue::try_from(Value::from(artists)) {
                    map.insert("xesam:artist".into(), v);
                }
            }
            if !st.album.is_empty()
                && let Ok(v) = OwnedValue::try_from(Value::from(st.album.clone()))
            {
                map.insert("xesam:album".into(), v);
            }
            map
        }

        #[zbus(property)]
        fn volume(&self) -> f64 {
            f64::from(self.shared.state.lock().unwrap().volume)
        }

        #[zbus(property)]
        fn set_volume(&self, vol: f64) {
            self.shared
                .emit(MediaCommand::SetVolume((vol as f32).clamp(0.0, 1.0)));
        }

        #[zbus(property)]
        fn position(&self) -> i64 {
            self.shared.state.lock().unwrap().position.as_micros() as i64
        }

        #[zbus(property)]
        fn minimum_rate(&self) -> f64 {
            1.0
        }

        #[zbus(property)]
        fn maximum_rate(&self) -> f64 {
            1.0
        }

        #[zbus(property)]
        fn can_go_next(&self) -> bool {
            true
        }

        #[zbus(property)]
        fn can_go_previous(&self) -> bool {
            true
        }

        #[zbus(property)]
        fn can_play(&self) -> bool {
            true
        }

        #[zbus(property)]
        fn can_pause(&self) -> bool {
            true
        }

        #[zbus(property)]
        fn can_seek(&self) -> bool {
            true
        }

        #[zbus(property)]
        fn can_control(&self) -> bool {
            true
        }
    }

    #[derive(Clone, Copy)]
    struct ChangeFlags {
        status: bool,
        metadata: bool,
        volume: bool,
        shuffle: bool,
        repeat: bool,
    }

    pub struct MediaController {
        shared: Arc<Shared>,
        cmd_rx: Receiver<MediaCommand>,
        notify_tx: Sender<ChangeFlags>,
        last: MediaSnapshot,
    }

    impl MediaController {
        pub fn new(wake: Arc<dyn Fn() + Send + Sync>) -> Self {
            let (cmd_tx, cmd_rx) = mpsc::channel();
            let (notify_tx, notify_rx) = mpsc::channel::<ChangeFlags>();
            let shared = Arc::new(Shared {
                state: Mutex::new(MediaSnapshot::default()),
                cmd_tx,
                wake,
            });
            let bg_shared = shared.clone();
            let _ = thread::Builder::new()
                .name("mpris".into())
                .spawn(move || run_mpris_thread(bg_shared, notify_rx));
            Self {
                shared,
                cmd_rx,
                notify_tx,
                last: MediaSnapshot::default(),
            }
        }

        pub fn poll(&self) -> Vec<MediaCommand> {
            let mut out = Vec::new();
            while let Ok(cmd) = self.cmd_rx.try_recv() {
                out.push(cmd);
            }
            out
        }

        pub fn sync(&mut self, snap: MediaSnapshot) {
            let flags = ChangeFlags {
                status: snap.playing != self.last.playing || snap.has_track != self.last.has_track,
                metadata: snap.video_id != self.last.video_id
                    || snap.title != self.last.title
                    || snap.artists != self.last.artists
                    || snap.album != self.last.album
                    || snap.art_url != self.last.art_url
                    || snap.duration != self.last.duration
                    || snap.has_track != self.last.has_track,
                volume: (snap.volume - self.last.volume).abs() > 0.01,
                shuffle: snap.shuffle != self.last.shuffle,
                repeat: snap.repeat != self.last.repeat,
            };
            let pos_moved =
                snap.position.abs_diff(self.last.position) >= Duration::from_millis(500);
            if flags.status
                || flags.metadata
                || flags.volume
                || flags.shuffle
                || flags.repeat
                || pos_moved
            {
                *self.shared.state.lock().unwrap() = snap.clone();
                self.last = snap;
                if flags.status || flags.metadata || flags.volume || flags.shuffle || flags.repeat {
                    let _ = self.notify_tx.send(flags);
                }
            }
        }
    }

    fn run_mpris_thread(shared: Arc<Shared>, notify_rx: Receiver<ChangeFlags>) {
        let conn = match zbus::blocking::connection::Builder::session()
            .and_then(|b| b.name(BUS_NAME))
            .and_then(|b| {
                b.serve_at(
                    OBJ_PATH,
                    RootIface {
                        shared: shared.clone(),
                    },
                )
            })
            .and_then(|b| b.serve_at(OBJ_PATH, PlayerIface { shared }))
            .and_then(|b| b.build())
        {
            Ok(c) => c,
            Err(e) => {
                log::warn!("MPRIS2 unavailable: {e}");
                return;
            }
        };
        let Ok(iface_ref) = conn.object_server().interface::<_, PlayerIface>(OBJ_PATH) else {
            return;
        };
        while let Ok(flags) = notify_rx.recv() {
            let emitter = iface_ref.signal_emitter();
            let iface = iface_ref.get();
            let _ = zbus::block_on(async {
                if flags.status {
                    let _ = iface.playback_status_changed(emitter).await;
                }
                if flags.metadata {
                    let _ = iface.metadata_changed(emitter).await;
                }
                if flags.volume {
                    let _ = iface.volume_changed(emitter).await;
                }
                if flags.shuffle {
                    let _ = iface.shuffle_changed(emitter).await;
                }
                if flags.repeat {
                    let _ = iface.loop_status_changed(emitter).await;
                }
                Ok::<(), zbus::Error>(())
            });
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod platform {
    use std::sync::Arc;

    use super::{MediaCommand, MediaSnapshot};

    pub struct MediaController;

    impl MediaController {
        pub fn new(_wake: Arc<dyn Fn() + Send + Sync>) -> Self {
            Self
        }

        pub fn poll(&self) -> Vec<MediaCommand> {
            Vec::new()
        }

        pub fn sync(&mut self, _snap: MediaSnapshot) {}
    }
}

pub use platform::MediaController;
