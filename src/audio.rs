//! Audio output.
//!
//! `AudioOutput` is a narrow capability trait so `Player` can be unit-tested
//! without opening a real sound device. `Audio` implements it by owning
//! rodio's non-`Send` `OutputStream` on a dedicated thread.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use rodio::{OutputStream, Sink};

use crate::decode::AacSource;
use crate::eq::{EqHandle, EqSettings, EqSource};
use crate::error::AudioError;

/// Snapshot of the audio device's playback state.
#[derive(Clone, Copy, Default, Debug)]
pub struct Status {
    pub tag: u64,
    pub pos: Duration,
    pub loaded: bool,
    pub paused: bool,
    /// The loaded track played to its end.
    pub finished: bool,
}

/// Narrow interface between [`crate::player::Player`] and the audio backend.
pub trait AudioOutput {
    fn load(&self, bytes: Arc<[u8]>, tag: u64);
    fn play(&self);
    fn pause(&self);
    fn seek(&self, to: Duration);
    fn set_volume(&self, v: f32);
    fn set_speed(&self, speed: f32);
    fn set_eq(&self, eq: EqSettings);
    fn stop(&self);
    fn status(&self) -> Status;
    fn take_error(&self) -> Option<AudioError>;
}

enum Cmd {
    Load { bytes: Arc<[u8]>, tag: u64 },
    Play,
    Pause,
    Seek(Duration),
    Volume(f32),
    Speed(f32),
    Stop,
}

/// Rodio-backed audio output thread.
pub struct Audio {
    tx: Sender<Cmd>,
    status: Arc<Mutex<Status>>,
    error: Arc<Mutex<Option<AudioError>>>,
    eq: EqHandle,
}

impl Audio {
    /// Opens the default output device and calls `wake` when a track loads or ends.
    pub fn new(eq: EqSettings, wake: impl Fn() + Send + 'static) -> Result<Self, AudioError> {
        let (tx, rx) = mpsc::channel();
        let status = Arc::new(Mutex::new(Status::default()));
        let error = Arc::new(Mutex::new(None));
        let eq_handle = EqHandle::new(eq);
        let (ready_tx, ready_rx) = mpsc::channel();
        {
            let status = status.clone();
            let error = error.clone();
            let eq_handle = eq_handle.clone();
            thread::Builder::new()
                .name("audio".into())
                .spawn(move || {
                    let (stream, handle) = match OutputStream::try_default() {
                        Ok(s) => s,
                        Err(e) => {
                            let _ =
                                ready_tx.send(Err(AudioError::DeviceUnavailable(e.to_string())));
                            return;
                        }
                    };
                    let _ = ready_tx.send(Ok(()));
                    run(rx, &handle, &status, &error, &eq_handle, &wake);
                    drop(stream);
                })
                .map_err(|e| AudioError::DeviceUnavailable(e.to_string()))?;
        }
        ready_rx.recv().map_err(|_| AudioError::ThreadDied)??;
        Ok(Self {
            tx,
            status,
            error,
            eq: eq_handle,
        })
    }

    fn send(&self, cmd: Cmd) {
        let _ = self.tx.send(cmd);
    }
}

impl AudioOutput for Audio {
    fn load(&self, bytes: Arc<[u8]>, tag: u64) {
        self.send(Cmd::Load { bytes, tag });
    }
    fn play(&self) {
        self.send(Cmd::Play);
    }
    fn pause(&self) {
        self.send(Cmd::Pause);
    }
    fn seek(&self, to: Duration) {
        self.send(Cmd::Seek(to));
    }
    fn set_volume(&self, v: f32) {
        self.send(Cmd::Volume(v));
    }
    fn set_speed(&self, speed: f32) {
        self.send(Cmd::Speed(speed));
    }
    fn set_eq(&self, eq: EqSettings) {
        self.eq.update(eq);
    }
    fn stop(&self) {
        self.send(Cmd::Stop);
    }

    fn status(&self) -> Status {
        *self.status.lock().unwrap()
    }

    fn take_error(&self) -> Option<AudioError> {
        self.error.lock().unwrap().take()
    }
}

fn run(
    rx: Receiver<Cmd>,
    handle: &rodio::OutputStreamHandle,
    status: &Mutex<Status>,
    error: &Mutex<Option<AudioError>>,
    eq: &EqHandle,
    wake: &dyn Fn(),
) {
    let mut sink: Option<Sink> = None;
    let mut volume = 1.0_f32;
    let mut speed = 1.0_f32;
    let mut finished_reported = false;
    let mut tag = 0;
    loop {
        match rx.recv_timeout(Duration::from_millis(40)) {
            Ok(cmd) => match cmd {
                Cmd::Load { bytes, tag: t } => {
                    if let Some(old) = sink.take() {
                        old.stop();
                    }
                    tag = t;
                    finished_reported = false;
                    match new_sink(handle, bytes, volume, speed, eq.clone()) {
                        Ok(s) => sink = Some(s),
                        Err(e) => *error.lock().unwrap() = Some(e),
                    }
                    wake();
                }
                Cmd::Play => sink.iter().for_each(Sink::play),
                Cmd::Pause => sink.iter().for_each(Sink::pause),
                Cmd::Seek(to) => {
                    if let Some(s) = &sink {
                        if let Err(e) = s.try_seek(to) {
                            *error.lock().unwrap() = Some(AudioError::SeekFailed(e.to_string()));
                        }
                        finished_reported = false;
                    }
                }
                Cmd::Volume(v) => {
                    volume = v;
                    sink.iter().for_each(|s| s.set_volume(v));
                }
                Cmd::Speed(sp) => {
                    speed = sp.clamp(0.5, 2.0);
                    sink.iter().for_each(|s| s.set_speed(speed));
                }
                Cmd::Stop => {
                    if let Some(old) = sink.take() {
                        old.stop();
                    }
                }
            },
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }

        let st = match &sink {
            Some(s) => Status {
                tag,
                pos: s.get_pos(),
                loaded: true,
                paused: s.is_paused(),
                finished: s.empty(),
            },
            None => Status {
                tag,
                ..Status::default()
            },
        };
        *status.lock().unwrap() = st;
        if st.finished && !finished_reported {
            finished_reported = true;
            wake();
        }
    }
}

fn new_sink(
    handle: &rodio::OutputStreamHandle,
    bytes: Arc<[u8]>,
    volume: f32,
    speed: f32,
    eq: EqHandle,
) -> Result<Sink, AudioError> {
    let sink = Sink::try_new(handle).map_err(|e| AudioError::DeviceUnavailable(e.to_string()))?;
    sink.set_volume(volume);
    sink.set_speed(speed);
    sink.append(EqSource::new(AacSource::new(bytes)?, eq));
    Ok(sink)
}
