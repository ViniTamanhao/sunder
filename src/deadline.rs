use std::{
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};
use wasmtime::{Engine, Result, error::Context};

pub(crate) struct Deadline {
    pub(crate) end: Instant,
    cancel: mpsc::Sender<()>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Deadline {
    pub fn start(engine: Engine, ms: u64) -> Result<Self> {
        let (cancel, rx) = mpsc::channel();
        let end = Instant::now()
            .checked_add(Duration::from_millis(ms))
            .context("invalid deadline")?;
        let worker = thread::Builder::new()
            .name("sunder-deadline".into())
            .spawn(move || {
                if matches!(
                    rx.recv_timeout(end.saturating_duration_since(Instant::now())),
                    Err(mpsc::RecvTimeoutError::Timeout)
                ) {
                    engine.increment_epoch();
                }
            })?;
        Ok(Self {
            cancel,
            end,
            worker: Some(worker),
        })
    }
    pub fn check(&self) -> Result<()> {
        Self::check_at(self.end)
    }
    pub fn check_at(end: Instant) -> Result<()> {
        if Instant::now() >= end {
            return Err(wasmtime::Error::new(crate::limits::Exhausted(
                "deadline_ms",
            )));
        }
        Ok(())
    }
}
impl Drop for Deadline {
    fn drop(&mut self) {
        let _ = self.cancel.send(());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
