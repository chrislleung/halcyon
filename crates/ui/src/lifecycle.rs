//! Synchronous module transitions on the manager thread. The service factory
//! supplies a platform resource only on demand. Its Drop cancels/releases it.
pub enum Command {
    SetEnabled(bool),
    Shutdown,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    Started,
    Stopped,
}

pub trait Service {
    type Resource;
    fn start(&self) -> Result<Self::Resource, String>;
}

impl<T, F: Fn() -> Result<T, String>> Service for F {
    type Resource = T;
    fn start(&self) -> Result<T, String> {
        self()
    }
}

pub trait Module {
    type Resource;
    fn dispatch(
        &mut self,
        command: Command,
        service: impl Service<Resource = Self::Resource>,
    ) -> Result<Option<Event>, String>;
}

impl<T> Module for Option<T> {
    type Resource = T;

    fn dispatch(
        &mut self,
        command: Command,
        service: impl Service<Resource = T>,
    ) -> Result<Option<Event>, String> {
        match command {
            Command::SetEnabled(true) if self.is_none() => {
                *self = Some(service.start()?);
                Ok(Some(Event::Started))
            }
            Command::SetEnabled(false) | Command::Shutdown if self.is_some() => {
                *self = None;
                Ok(Some(Event::Stopped))
            }
            _ => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn independent_resources_are_lazy_and_released() {
        let owner = Rc::new(());
        let start = || Ok(owner.clone());
        let (mut first, mut second) = (None, None);
        assert_eq!(first.dispatch(Command::SetEnabled(false), start), Ok(None));
        assert!(
            first
                .dispatch(Command::SetEnabled(true), || Err("denied".into()))
                .is_err()
        );
        assert!(first.is_none());
        assert_eq!(
            first.dispatch(Command::SetEnabled(true), start),
            Ok(Some(Event::Started))
        );
        assert_eq!(first.dispatch(Command::SetEnabled(true), start), Ok(None));
        second.dispatch(Command::SetEnabled(true), start).unwrap();
        assert_eq!(Rc::strong_count(&owner), 3);
        assert_eq!(
            first.dispatch(Command::SetEnabled(false), start),
            Ok(Some(Event::Stopped))
        );
        assert_eq!(Rc::strong_count(&owner), 2);
        second.dispatch(Command::Shutdown, start).unwrap();
        assert_eq!(Rc::strong_count(&owner), 1);
    }
}

/// The manager revokes producers before draining. Keep unfinished handles
/// across a timeout so the control loop can report incomplete cancellation.
#[derive(Default)]
pub(crate) struct Tasks {
    running: Vec<std::thread::JoinHandle<()>>,
}
impl Tasks {
    pub fn spawn(&mut self, work: impl FnOnce() + Send + 'static) {
        self.reap();
        self.running.push(std::thread::spawn(work));
    }
    #[cfg(windows)]
    pub(crate) fn track(&mut self, handle: std::thread::JoinHandle<()>) {
        self.reap();
        self.running.push(handle);
    }
    pub fn reap(&mut self) {
        let mut i = 0;
        while i < self.running.len() {
            if self.running[i].is_finished() {
                if self.running.swap_remove(i).join().is_err() {
                    tracing::warn!("Background task failed")
                }
            } else {
                i += 1
            }
        }
    }
    pub fn drain(&mut self, timeout: std::time::Duration) -> bool {
        let started = std::time::Instant::now();
        loop {
            self.reap();
            if self.running.is_empty() {
                return true;
            }
            if started.elapsed() >= timeout {
                return false;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }
}

#[cfg(test)]
#[test]
fn cancelling_old_work_does_not_commit_after_restart() {
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    };
    let mut tasks = Tasks::default();
    let token = Arc::new(AtomicBool::new(false));
    let cancel = token.clone();
    let (start, wait) = mpsc::channel();
    let (old, rx) = mpsc::channel();
    tasks.spawn(move || {
        wait.recv().unwrap();
        if !cancel.load(Ordering::Acquire) {
            let _ = old.send(1);
        }
    });
    assert!(!tasks.drain(std::time::Duration::ZERO));
    token.store(true, Ordering::Release);
    start.send(()).unwrap();
    assert!(tasks.drain(std::time::Duration::from_secs(2)));
    assert!(rx.try_recv().is_err());
}
