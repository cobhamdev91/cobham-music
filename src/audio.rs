//! Audio output. rodio's output stream cannot move between threads, so it
//! lives on its own thread; the rest of the app talks to it with commands and
//! reads a shared status snapshot.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use anyhow::{Result, anyhow};
use rodio::{OutputStream, Sink};

use crate::decode::AacSource;

enum Cmd {
    /// Start a new track from encoded bytes (m4a/AAC). `tag` identifies it in
    /// [`Status`] so stale status from the previous track can be ignored.
    Load {
        bytes: Arc<[u8]>,
        tag: u64,
    },
    Play,
    Pause,
    Seek(Duration),
    Volume(f32),
    Stop,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Status {
    pub tag: u64,
    pub pos: Duration,
    pub loaded: bool,
    pub paused: bool,
    /// The loaded track played to its end.
    pub finished: bool,
}

pub struct Audio {
    tx: Sender<Cmd>,
    status: Arc<Mutex<Status>>,
    error: Arc<Mutex<Option<String>>>,
}

impl Audio {
    /// `wake` is called whenever the status changes in a way the UI should see.
    pub fn new(wake: impl Fn() + Send + 'static) -> Result<Self> {
        let (tx, rx) = mpsc::channel();
        let status = Arc::new(Mutex::new(Status::default()));
        let error = Arc::new(Mutex::new(None));
        let (ready_tx, ready_rx) = mpsc::channel();
        {
            let status = status.clone();
            let error = error.clone();
            thread::Builder::new().name("audio".into()).spawn(move || {
                let (stream, handle) = match OutputStream::try_default() {
                    Ok(s) => s,
                    Err(e) => {
                        let _ = ready_tx.send(Err(anyhow!("no audio output: {e}")));
                        return;
                    }
                };
                let _ = ready_tx.send(Ok(()));
                run(rx, &handle, &status, &error, &wake);
                drop(stream);
            })?;
        }
        ready_rx
            .recv()
            .map_err(|_| anyhow!("audio thread died"))??;
        Ok(Self { tx, status, error })
    }

    fn send(&self, cmd: Cmd) {
        let _ = self.tx.send(cmd);
    }

    pub fn load(&self, bytes: Arc<[u8]>, tag: u64) {
        self.send(Cmd::Load { bytes, tag });
    }
    pub fn play(&self) {
        self.send(Cmd::Play);
    }
    pub fn pause(&self) {
        self.send(Cmd::Pause);
    }
    pub fn seek(&self, to: Duration) {
        self.send(Cmd::Seek(to));
    }
    pub fn set_volume(&self, v: f32) {
        self.send(Cmd::Volume(v));
    }
    pub fn stop(&self) {
        self.send(Cmd::Stop);
    }

    pub fn status(&self) -> Status {
        *self.status.lock().unwrap()
    }

    /// The last decode error, if any (taken: returns it once).
    pub fn take_error(&self) -> Option<String> {
        self.error.lock().unwrap().take()
    }
}

fn run(
    rx: Receiver<Cmd>,
    handle: &rodio::OutputStreamHandle,
    status: &Mutex<Status>,
    error: &Mutex<Option<String>>,
    wake: &dyn Fn(),
) {
    let mut sink: Option<Sink> = None;
    let mut volume = 1.0_f32;
    let mut finished_reported = false;
    let mut tag = 0;
    loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(cmd) => match cmd {
                Cmd::Load { bytes, tag: t } => {
                    if let Some(old) = sink.take() {
                        old.stop();
                    }
                    tag = t;
                    finished_reported = false;
                    match new_sink(handle, bytes, volume) {
                        Ok(s) => sink = Some(s),
                        Err(e) => *error.lock().unwrap() = Some(e.to_string()),
                    }
                    wake();
                }
                Cmd::Play => sink.iter().for_each(Sink::play),
                Cmd::Pause => sink.iter().for_each(Sink::pause),
                Cmd::Seek(to) => {
                    if let Some(s) = &sink {
                        if let Err(e) = s.try_seek(to) {
                            *error.lock().unwrap() = Some(format!("seek failed: {e}"));
                        }
                        finished_reported = false;
                    }
                }
                Cmd::Volume(v) => {
                    volume = v;
                    sink.iter().for_each(|s| s.set_volume(v));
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

fn new_sink(handle: &rodio::OutputStreamHandle, bytes: Arc<[u8]>, volume: f32) -> Result<Sink> {
    let sink = Sink::try_new(handle)?;
    sink.set_volume(volume);
    sink.append(AacSource::new(bytes)?);
    Ok(sink)
}
