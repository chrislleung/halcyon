//! Serialized on the UI thread. Worker starts are fenced before any teardown.
use super::*;
use crate::performance::{
    Command as Action, Facts, Intent, Mode, Policy, Settings,
    native::{Sampler, now},
};
use frame_desktop_host::tray::Control;

#[derive(Default)]
pub(super) struct Resources {
    policy: Policy,
    facts: Facts,
    sampler: Sampler,
    due: u64,
    pub(super) mode: Mode,
    pub(super) failed: bool,
    pub(super) draining: bool,
    saved: Option<crate::trial::Snapshot>,
    deferred: bool,
    wallpaper: Intent,
    watching: bool,
}
impl UiApp {
    pub(super) fn init_resources(&mut self) {
        if profile::active().is_none() {
            return;
        }
        let (settings, invalid) = Settings::for_startup(&self.settings);
        self.resources.policy.settings = settings;
        if invalid {
            let message = "Performance settings are unreadable. Modules are disabled. Review and save Performance settings to replace the invalid data.";
            tracing::warn!("{message}");
            self.startup_toast = Some(UiToast {
                kind: "error".into(),
                message: message.into(),
            });
            if let Some(tray) = &self.tray {
                tray.notify("Performance settings", message);
            }
        }
        if let Some(tray) = self.tray.as_mut() {
            tray.enable_controls();
            self.resources.facts.locked = tray.initially_locked();
            if let Err(e) = tray.set_chord(self.resources.policy.settings.key.bytes().next()) {
                tray.notify("Halcyon", &e);
            }
        }
        self.resources.deferred =
            self.config.auto_resume && self.resources.policy.settings.wallpaper != Intent::Enabled;
        self.reconcile(true);
        self.resources.deferred |= self.config.auto_resume && self.suspended();
    }
    pub(super) fn background_enabled(&self) -> bool {
        self.resources.mode == Mode::Normal
            && self.resources.policy.settings.background == Intent::Enabled
    }
    pub(super) fn shortcuts_enabled(&self) -> bool {
        !self.suspended() && self.resources.policy.settings.shortcuts == Intent::Enabled
    }
    pub(super) fn suspended(&self) -> bool {
        self.resources.mode == Mode::Suspended
    }
    pub(super) fn forget_layout(&mut self) {
        self.resources.saved = None;
        self.resources.deferred = false;
    }
    pub(super) fn control(&mut self, cmd: Action) {
        let persist = matches!(cmd, Action::Normal | Action::Eco | Action::Configure { .. });
        let mut next = self.resources.policy.settings.clone();
        let result = (|| -> Result<(), String> {
            if persist {
                if !matches!(cmd, Action::Configure { .. })
                    && Settings::load(&self.settings).is_err()
                {
                    return Err("Repair Performance settings before changing the base mode".into());
                }
                match &cmd {
                    Action::Configure { settings } => next = (**settings).clone(),
                    Action::Normal => next.base = Mode::Normal,
                    _ => next.base = Mode::Eco,
                }
                if !next.valid() {
                    return Err("Invalid performance settings".into());
                }
                let mut settings = self.settings.clone();
                settings.profile_extensions.insert(
                    "performance".into(),
                    serde_json::to_value(&next).map_err(|e| e.to_string())?,
                );
                let tray = self.tray.as_mut().ok_or("Tray unavailable")?;
                tray.set_chord(next.key.bytes().next())?;
                if let Err(e) = settings.save(&self.config_path) {
                    if let Err(rollback) =
                        tray.set_chord(self.resources.policy.settings.key.bytes().next())
                    {
                        return Err(format!("{e}. Could not restore shortcut: {rollback}"));
                    }
                    return Err(e);
                }
                self.settings = settings;
            }
            self.resources.policy.command(cmd, now())
        })();
        if let Err(message) = result {
            if self.session.is_none()
                && let Some(tray) = &self.tray
            {
                tray.notify("Performance change failed", &message);
            }
            self.push_state_to_ui(Some(UiToast {
                kind: "error".into(),
                message,
            }));
            return;
        }
        self.reconcile(true);
        self.push_state_to_ui(None);
    }
    pub(super) fn poll_policy(&mut self) {
        if profile::active().is_none() {
            return;
        }
        if let Some(s) = self.tray.as_ref().and_then(SystemTrayIcon::take_signals) {
            let r = &mut self.resources;
            r.facts.locked = s.locked;
            r.facts.sleeping = s.sleeping;
            r.facts.off = s.off;
            r.facts.energy_saver = s.energy_saver;
            if s.changed {
                r.due = 0
            }
            if s.overflow
                && let Some(tray) = &self.tray
            {
                tray.notify(
                    "Performance controls",
                    "Too many pending actions. Check the current mode before retrying.",
                );
            }
            for c in s.pending {
                self.control(match c {
                    Control::Normal => Action::Normal,
                    Control::Eco => Action::Eco,
                    Control::Suspend(minutes) => Action::Suspend { minutes },
                    Control::Resume => Action::Resume,
                    Control::Toggle => Action::Toggle,
                });
            }
        }
        if now() >= self.resources.due || self.resources.policy.remaining(now()) == Some(0) {
            self.reconcile(false)
        }
    }
    fn reconcile(&mut self, explicit: bool) {
        let t = now();
        let r = &mut self.resources;
        let old = r.mode;
        if r.policy.remaining(t).is_some_and(|left| left > 0)
            || r.facts.locked
            || r.facts.sleeping
            || r.facts.off
        {
            r.sampler.disconnect();
        } else {
            r.sampler.sample(&mut r.facts, &r.policy.settings)
        }
        let mut mode = r.policy.evaluate(t, &r.facts);
        if self.tray.is_none() && mode == Mode::Suspended {
            tracing::warn!("Suspension unavailable without a recovery control");
            mode = Mode::Eco;
        }
        r.due = t + if mode == Mode::Normal { 2 } else { 5 };
        if !explicit && mode == old {
            return;
        }
        r.mode = mode;
        let intent = r.policy.settings.wallpaper;
        let changed_intent = intent != r.wallpaper;
        r.wallpaper = intent;
        let inactive = intent != Intent::Enabled;
        let blocked = inactive || mode == Mode::Suspended;
        let change = mode != old
            || changed_intent
            || self.supervisor.blocked != blocked
            || self.supervisor.eco != (mode == Mode::Eco)
            || r.failed;
        if !self.background_enabled() {
            self.cancel_tasks();
            if self.resources.policy.settings.background != Intent::Paused || mode != Mode::Normal {
                self.watcher = WorkshopFolderWatcher::new(None);
                self.resources.watching = false;
            }
        } else if !self.resources.watching {
            self.resources.watching = true;
            self.watcher = WorkshopFolderWatcher::new(detect_workshop_dir(
                self.settings.we_assets_override.as_deref(),
            ));
        }
        if blocked {
            self.pending_auto_resume = None;
        }
        if mode == Mode::Suspended {
            self.session = None;
            self.ipc_inbox = Arc::default();
            self.icons.show();
            self.picker = Default::default();
        }
        self.resources.draining = mode == Mode::Suspended
            && (!self.tasks.drain(Duration::from_millis(250)) || !self.resources.sampler.drained());
        if self.resources.draining {
            tracing::warn!("Background cancellation incomplete")
        }
        self.sync_global_hotkeys();
        if change {
            if self.trying() {
                if let Some(s) = self.trial.original() {
                    self.resources.saved = Some(s)
                }
                self.drop_trial()
            }
            if self.resources.saved.is_none() {
                self.resources.saved = Some(self.supervisor.snapshot())
            }
            self.supervisor.eco = mode == Mode::Eco;
            // A short pause keeps slot metadata. Suspension and disable also
            // release the job, static sync thread and pending frame events.
            let pause =
                mode != Mode::Suspended && intent == Intent::Paused && !self.resources.failed;
            let stop = if pause {
                self.supervisor.blocked = true;
                self.supervisor.set_paused(true, &self.settings)
            } else {
                self.supervisor.unload()
            };
            let result = stop.and_then(|()| {
                if !blocked {
                    self.supervisor.blocked = false;
                    if self.resources.deferred {
                        if !self.settings.monitors.is_empty() && !self.try_auto_resume() {
                            return Err("Could not restore saved wallpapers".into());
                        }
                        self.resources.deferred = false;
                    } else if let Some(s) = &self.resources.saved {
                        self.supervisor.restore(s, &self.settings)?;
                    }
                    self.resources.saved = None;
                }
                Ok(())
            });
            self.resources.failed = result.is_err();
            if let Err(e) = result {
                tracing::error!("Resource transition failed: {e}");
                if let Err(e) = self.supervisor.unload() {
                    tracing::error!("Cleanup failed: {e}")
                }
                if let Some(tray) = &self.tray {
                    tray.notify("Resource transition failed", "Choose Resume to retry");
                }
            }
        }
        if mode == Mode::Suspended {
            self.library = Vec::new();
            self.scanned_roots = Vec::new();
            self.previews = Default::default();
        } else if old == Mode::Suspended {
            self.rescan_library()
        }
        self.sync_tray_tooltip();
        if self.config.max_seconds.is_some() {
            tracing::info!(
                ?mode,
                failed = self.resources.failed,
                draining = self.resources.draining,
                "development smoke transition"
            );
        }
    }
    pub(super) fn stop_sampler(&mut self) {
        self.resources.sampler.disconnect();
    }
    pub(super) fn finish_sampler_shutdown(&mut self) {
        if !self.resources.sampler.finish_shutdown() {
            tracing::warn!("GPU query still draining at Exit");
        } else if self.config.max_seconds.is_some() {
            tracing::info!("GPU sampler drained at Exit");
        }
    }
    pub(super) fn cancel_tasks(&mut self) {
        self.yt_probe_cancel.store(true, Ordering::Release);
        self.yt_dl_cancel.store(true, Ordering::Release);
        self.download_cancel.store(true, Ordering::Release);
        self.download_cancel = Arc::default();
        self.yt_task_active = false;
        self.active_external_downloads.clear();
        if self.trial_downloading() {
            self.drop_trial()
        }
        // A late result from a cancelled generation can never apply a wallpaper.
        (self.external_tx, self.external_rx) = mpsc::channel();
        (self.external_dl_tx, self.external_dl_rx) = mpsc::channel();
        (self.external_dl_prog_tx, self.external_dl_prog_rx) = mpsc::channel();
        (self.workshop_tx, self.workshop_rx) = mpsc::channel();
        (self.yt_status_tx, self.yt_status_rx) = mpsc::channel();
        (self.yt_probe_tx, self.yt_probe_rx) = mpsc::channel();
        (self.yt_dl_tx, self.yt_dl_rx) = mpsc::channel();
        (self.yt_dl_prog_tx, self.yt_dl_prog_rx) = mpsc::channel();
    }
    pub(super) fn wait_suspended(&mut self) {
        if self.resources.draining
            && self.tasks.drain(Duration::ZERO)
            && self.resources.sampler.drained()
        {
            self.resources.draining = false;
            self.sync_tray_tooltip()
        }
        let r = &self.resources;
        let t = now();
        let mut seconds = r.policy.remaining(t).unwrap_or_else(|| {
            if r.facts.locked || r.facts.sleeping || r.facts.off {
                u64::MAX
            } else {
                r.due.saturating_sub(t)
            }
        });
        if self
            .tray
            .as_ref()
            .is_some_and(SystemTrayIcon::needs_control_retry)
        {
            seconds = seconds.min(5);
        }
        if self.config.max_seconds.is_some() || r.draining {
            seconds = seconds.min(1)
        }
        let timeout = seconds.saturating_mul(1000).min(u64::from(u32::MAX - 1)) as u32;
        if wait_for_ui_messages_or_event(
            timeout,
            self.single_instance
                .as_ref()
                .map(SingleInstanceGuard::activate_event),
        ) && let Some(tray) = &self.tray
        {
            tray.notify(
                "Halcyon suspended",
                "Choose Resume from the tray to continue",
            );
        }
    }
}

#[cfg(test)]
#[test]
#[ignore = "native synthetic release measurement via measure-release.py"]
fn release_measurement() {
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap());
    assert_eq!(
        base.parent(),
        Some(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .ancestors()
                .nth(2)
                .unwrap()
                .join("target")
                .as_path()
        )
    );
    assert!(
        base.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("p02-")
    );
    assert_eq!(std::env::var_os("APPDATA").unwrap(), base.as_os_str());
    let start = Instant::now();
    let profile = profile::initialize().unwrap();
    assert!(!profile.settings().exists());
    let guard = crate::instance::SingleInstanceGuard::acquire()
        .unwrap()
        .unwrap();
    let mut settings = profile.open().unwrap().0;
    let options = Settings {
        shortcuts: Intent::Disabled,
        fullscreen: Mode::Normal,
        battery: Mode::Normal,
        saver: Mode::Normal,
        cpu: 100,
        gpu: 100,
        ram_mb: 0,
        dwell: 3600,
        ..Default::default()
    };
    settings
        .profile_extensions
        .insert("performance".into(), serde_json::to_value(options).unwrap());
    profile.save(&settings).unwrap();
    let mut app = UiApp::start(UiAppConfig {
        start_minimized: true,
        auto_resume: false,
        ..Default::default()
    })
    .unwrap()
    .with_single_instance(guard);
    assert!(app.tray.is_some() && app.session.is_none());
    println!("startup_us={}", start.elapsed().as_micros());
    let soak = std::env::var_os("HALCYON_SOAK").is_some();
    for n in 0..if soak { 100 } else { 10 } {
        let eco = matches!(n % 4, 1 | 2);
        let begin = Instant::now();
        app.control(if eco { Action::Eco } else { Action::Normal });
        let mode = if eco { Mode::Eco } else { Mode::Normal };
        assert_eq!(app.resources.mode, mode);
        assert!(!app.resources.failed);
        app.supervisor.measure_color(&app.settings, n, begin);
        let active = Instant::now();
        let limit = if soak { 100 } else { 11000 };
        while active.elapsed().as_millis() < limit {
            pump_thread_messages();
            app.poll_policy();
            assert_eq!(app.resources.mode, mode);
            crate::window::wait_for_ui_messages_or_event(
                (limit - active.elapsed().as_millis().min(limit)).min(200) as u32,
                None,
            );
        }
        app.supervisor.check_color();
        println!("stopping={n}");
        let stop = Instant::now();
        app.control(Action::Suspend { minutes: None });
        assert!(app.suspended() && !app.resources.failed);
        while app.resources.draining {
            assert!(stop.elapsed() < Duration::from_secs(10));
            app.resources.draining =
                !app.tasks.drain(Duration::from_millis(10)) || !app.resources.sampler.drained();
            std::thread::sleep(Duration::from_millis(10));
        }
        // The synthetic slot has no saved wallpaper project. Inject it again on resume.
        app.forget_layout();
        println!(
            "suspended cycle={n} unload_us={}",
            stop.elapsed().as_micros()
        );
        let hold = Instant::now();
        let limit = if soak { 400 } else { 5500 };
        while hold.elapsed().as_millis() < limit {
            pump_thread_messages();
            let _ = app.tray.as_mut().unwrap().poll_commands();
            crate::window::wait_for_ui_messages_or_event(
                limit.saturating_sub(hold.elapsed().as_millis()) as u32,
                None,
            );
        }
        println!("end={n}");
    }
}
