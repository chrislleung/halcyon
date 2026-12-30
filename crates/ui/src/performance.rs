//! Single-writer policy. Time is elapsed seconds including sleep (GetTickCount64).
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[cfg(windows)]
pub mod native;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Normal,
    Eco,
    Suspended,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Intent {
    #[default]
    Enabled,
    Paused,
    Disabled,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub base: Mode,
    pub wallpaper: Intent,
    pub shortcuts: Intent,
    pub background: Intent,
    pub key: String,
    pub apps: BTreeMap<String, Mode>,
    pub games: Vec<String>,
    pub fullscreen: Mode,
    pub game: Mode,
    pub battery: Mode,
    pub saver: Mode,
    pub pressure: Mode,
    pub cpu: u32,
    pub gpu: u32,
    pub ram_mb: u32,
    pub low_battery: u32,
    pub margin: u32,
    pub ram_margin_mb: u32,
    pub dwell: u64,
    pub cooldown: u64,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            base: Mode::Normal,
            wallpaper: Intent::Enabled,
            shortcuts: Intent::Enabled,
            background: Intent::Enabled,
            key: "".into(),
            apps: BTreeMap::new(),
            games: vec![],
            fullscreen: Mode::Eco,
            game: Mode::Suspended,
            battery: Mode::Eco,
            saver: Mode::Eco,
            pressure: Mode::Eco,
            cpu: 90,
            gpu: 90,
            ram_mb: 1024,
            low_battery: 15,
            margin: 5,
            ram_margin_mb: 512,
            dwell: 8,
            cooldown: 15,
        }
    }
}
impl Settings {
    pub fn valid(&self) -> bool {
        let exe = |s: &String| {
            s.len() > 4
                && s.len() <= 255
                && s.trim() == s
                && !s.chars().any(char::is_control)
                && s.ends_with(".exe")
                && !s.contains(['/', '\\', ':'])
                && s.to_lowercase() == *s
        };
        self.base != Mode::Suspended
            && (self.key.is_empty()
                || (self.key.len() == 1 && self.key.as_bytes()[0].is_ascii_uppercase()))
            && self.apps.len() + self.games.len() <= 128
            && self.apps.keys().chain(&self.games).all(exe)
            && self.margin < 100
            && [self.cpu, self.gpu]
                .iter()
                .all(|v| *v <= 100 && *v > self.margin)
            && self.low_battery <= 100 - self.margin
            && self.ram_mb <= 1_048_576
            && self.ram_margin_mb <= 1_048_576
            && self.dwell <= 3600
            && self.cooldown <= 3600
    }
    /// Keep an unreadable extension intact until the user explicitly saves
    /// corrected settings. Never infer permission to start modules on error.
    pub(crate) fn for_startup(s: &frame_scene::AppSettings) -> (Self, bool) {
        match Self::load(s) {
            Ok(value) => (value, false),
            Err(_) => (
                Self {
                    wallpaper: Intent::Disabled,
                    shortcuts: Intent::Disabled,
                    background: Intent::Disabled,
                    pressure: Mode::Normal,
                    ..Self::default()
                },
                true,
            ),
        }
    }

    pub fn load(s: &frame_scene::AppSettings) -> Result<Self, String> {
        let Some(v) = s.profile_extensions.get("performance") else {
            return Ok(Self::default());
        };
        serde_json::from_value::<Self>(v.clone())
            .ok()
            .filter(Self::valid)
            .ok_or_else(|| "Invalid performance settings".into())
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "action")]
pub enum Command {
    Normal,
    Eco,
    Resume,
    Toggle,
    Suspend { minutes: Option<u32> },
    Configure { settings: Box<Settings> },
}

#[derive(Default, Debug)]
pub struct Facts {
    pub locked: bool,
    pub off: bool,
    pub sleeping: bool,
    pub fullscreen: bool,
    pub exe: Option<String>,
    pub cpu: Option<u32>,
    pub gpu: Option<u32>,
    pub ram_mb: Option<u32>,
    pub charge: Option<u32>,
    pub battery: bool,
    pub saver: bool,
    pub energy_saver: bool,
}
#[derive(Default)]
struct Gate {
    active: bool,
    since: Option<u64>,
    missing: Option<u64>,
}
impl Gate {
    fn update(&mut self, now: u64, value: Option<i64>, margin: u32, dwell: u64, cool: u64) -> bool {
        if value.is_none() {
            self.since = None;
            if now.saturating_sub(*self.missing.get_or_insert(now)) >= cool.max(15) {
                self.active = false
            }
            return self.active;
        }
        self.missing = None;
        let change = value.is_some_and(|v| {
            if self.active {
                v < -i64::from(margin)
            } else {
                v >= 0
            }
        });
        if !change {
            self.since = None
        } else if now.saturating_sub(*self.since.get_or_insert(now))
            >= if self.active { cool } else { dwell }
        {
            self.active = !self.active;
            self.since = None;
        }
        self.active
    }
}
#[derive(Default)]
pub struct Policy {
    pub settings: Settings,
    hold: Option<u64>,
    gates: [Gate; 4],
}
impl Policy {
    pub fn held(&self) -> bool {
        self.hold.is_some()
    }
    pub fn remaining(&self, now: u64) -> Option<u64> {
        self.hold.map(|t| t.saturating_sub(now))
    }
    pub fn command(&mut self, c: Command, now: u64) -> Result<(), String> {
        match c {
            Command::Toggle if self.held() => self.hold = None,
            Command::Toggle | Command::Suspend { minutes: None } => self.hold = Some(u64::MAX),
            Command::Suspend {
                minutes: Some(m @ 1..=525600),
            } => self.hold = Some(now.saturating_add(u64::from(m) * 60)),
            Command::Resume => self.hold = None,
            Command::Normal | Command::Eco => {
                self.hold = None;
                self.settings.base = if matches!(c, Command::Eco) {
                    Mode::Eco
                } else {
                    Mode::Normal
                }
            }
            Command::Configure { settings } if settings.valid() => {
                // An unrelated shortcut or app edit must not clear an active
                // pressure limit or restart the other resources' dwell times.
                let old = &self.settings;
                let changed = [
                    old.cpu != settings.cpu,
                    old.gpu != settings.gpu,
                    old.ram_mb != settings.ram_mb,
                    old.low_battery != settings.low_battery,
                ];
                for (i, gate) in self.gates.iter_mut().enumerate() {
                    if i < 3 && (old.pressure == Mode::Normal || settings.pressure == Mode::Normal)
                    {
                        *gate = Gate::default();
                        continue;
                    }
                    if changed[i]
                        || (i == 2 && old.ram_margin_mb != settings.ram_margin_mb)
                        || (i != 2 && old.margin != settings.margin)
                        || (i != 3 && old.dwell != settings.dwell)
                        || old.cooldown != settings.cooldown
                    {
                        gate.since = None;
                        gate.missing = None;
                    }
                }
                self.settings = *settings;
            }
            _ => return Err("Invalid performance settings or duration".into()),
        }
        Ok(())
    }
    pub fn evaluate(&mut self, now: u64, f: &Facts) -> Mode {
        if self.hold.is_some_and(|t| now >= t) {
            self.hold = None
        }
        if self.held() || f.locked || f.off || f.sleeping {
            // Unsampled time cannot prove sustained pressure or sustained recovery.
            for gate in &mut self.gates {
                gate.since = None;
                gate.missing = None;
            }
            return Mode::Suspended;
        }
        let s = &self.settings;
        let mut mode = s.base;
        let app = f.exe.as_ref().and_then(|name| s.apps.get(name).copied());
        let game = f.exe.as_ref().is_some_and(|name| s.games.contains(name));
        mode = mode.max(app.unwrap_or_else(|| {
            let mut m = if game { s.game } else { Mode::Normal };
            if f.fullscreen {
                m = m.max(s.fullscreen)
            }
            m
        }));
        if f.battery {
            mode = mode.max(s.battery)
        }
        if f.saver || f.energy_saver {
            mode = mode.max(s.saver)
        }
        let high = |v: Option<u32>, limit: u32| v.map(|v| i64::from(v) - i64::from(limit));
        let low = |v, limit| high(v, limit).map(|x| -x);
        for (i, v) in [
            high(f.cpu, s.cpu),
            high(f.gpu, s.gpu),
            low(f.ram_mb, s.ram_mb),
            low(f.charge, s.low_battery),
        ]
        .into_iter()
        .enumerate()
        {
            if (i < 3 && s.pressure == Mode::Normal) || (i == 3 && !f.battery) {
                self.gates[i] = Gate::default();
                continue;
            }
            if self.gates[i].update(
                now,
                v,
                match i {
                    2 => s.ram_margin_mb,
                    // Permit recovery at full charge when the configured band
                    // reaches 100. A threshold of 100 still requires AC.
                    3 => s.margin.min(99u32.saturating_sub(s.low_battery)),
                    _ => s.margin,
                },
                if i == 3 { 0 } else { s.dwell },
                s.cooldown,
            ) {
                mode = mode.max(if i == 3 { Mode::Suspended } else { s.pressure });
            }
        }
        mode
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_extension_preserves_data_and_disables_modules() {
        let mut app = frame_scene::AppSettings::default();
        let (defaults, invalid) = Settings::for_startup(&app);
        assert!(!invalid);
        assert_eq!(defaults.wallpaper, Intent::Enabled);
        for value in [
            serde_json::json!({"cpu":0}),
            serde_json::json!({"future":true}),
            serde_json::Value::Null,
        ] {
            app.profile_extensions
                .insert("performance".into(), value.clone());
            let (safe, invalid) = Settings::for_startup(&app);
            assert!(invalid && safe.valid());
            assert_eq!(safe.wallpaper, Intent::Disabled);
            assert_eq!(safe.shortcuts, Intent::Disabled);
            assert_eq!(safe.background, Intent::Disabled);
            assert!(safe.key.is_empty());
            assert_eq!(app.profile_extensions["performance"], value);
        }
        app.profile_extensions
            .insert("performance".into(), serde_json::json!({"base":"Eco"}));
        let (old, invalid) = Settings::for_startup(&app);
        assert!(!invalid);
        assert_eq!(old.base, Mode::Eco);
    }

    #[test]
    fn command_validation_and_reconfiguration() {
        let request = serde_json::json!({"cmd":"performance","command":{"action":"Configure","settings":{"games":["game.exe"],"apps":{"editor.exe":"Eco"},"key":"Q"}}});
        let req = serde_json::from_value::<crate::ipc::UiRequest>(request).unwrap();
        assert!(!crate::ipc::allowed(&req, false));
        let crate::ipc::UiRequest::Performance { command } = req else {
            panic!()
        };
        let mut p = Policy::default();
        p.command(command, 0).unwrap();
        let mut f = Facts {
            exe: Some("game.exe".into()),
            ..Default::default()
        };
        assert_eq!(p.evaluate(0, &f), Mode::Suspended);
        f.exe = Some("editor.exe".into());
        assert_eq!(p.evaluate(1, &f), Mode::Eco);
        let mut bad = p.settings.clone();
        bad.margin = 120;
        assert!(
            p.command(
                Command::Configure {
                    settings: Box::new(bad)
                },
                1
            )
            .is_err()
        );
        assert_eq!(p.settings.margin, 5);
        let mut next = p.settings.clone();
        next.pressure = Mode::Suspended;
        p.command(
            Command::Configure {
                settings: Box::new(next),
            },
            2,
        )
        .unwrap();
        f.gpu = Some(99);
        assert_eq!(p.evaluate(2, &f), Mode::Eco);
        assert_eq!(p.evaluate(10, &f), Mode::Suspended);
        f.gpu = None;
        assert_eq!(p.evaluate(11, &f), Mode::Suspended);
        assert_eq!(p.evaluate(26, &f), Mode::Eco);
    }

    #[test]
    fn reconfigure_preserves_pressure_and_dwell() {
        let mut p = Policy::default();
        let mut f = Facts {
            cpu: Some(99),
            ..Default::default()
        };
        assert_eq!(p.evaluate(0, &f), Mode::Normal);
        let mut next = p.settings.clone();
        next.key = "A".into();
        p.command(
            Command::Configure {
                settings: Box::new(next),
            },
            6,
        )
        .unwrap();
        assert_eq!(p.evaluate(8, &f), Mode::Eco);
        let mut next = p.settings.clone();
        next.pressure = Mode::Suspended;
        p.command(
            Command::Configure {
                settings: Box::new(next),
            },
            9,
        )
        .unwrap();
        assert_eq!(p.evaluate(9, &f), Mode::Suspended);
        f.cpu = Some(30);
        assert_eq!(p.evaluate(10, &f), Mode::Suspended);
        assert_eq!(p.evaluate(25, &f), Mode::Normal);
    }

    #[test]
    fn energy_saver_survives_timer_and_is_independent_of_battery() {
        let mut p = Policy::default();
        let mut f = Facts {
            energy_saver: true,
            ..Default::default()
        };
        p.command(Command::Suspend { minutes: Some(1) }, 0).unwrap();
        assert_eq!(p.evaluate(59, &f), Mode::Suspended);
        assert_eq!(p.evaluate(60, &f), Mode::Eco);
        f.saver = true;
        f.energy_saver = false;
        assert_eq!(p.evaluate(61, &f), Mode::Eco);
        f.saver = false;
        assert_eq!(p.evaluate(62, &f), Mode::Normal);
        let mut invalid = p.settings.clone();
        invalid.games.push("name\nsecond.exe".into());
        assert!(!invalid.valid());
    }

    #[test]
    fn competing() {
        let mut p = Policy::default();
        let mut f = Facts {
            fullscreen: true,
            exe: Some("a.exe".into()),
            ..Default::default()
        };
        p.settings.games.push("a.exe".into());
        assert_eq!(p.evaluate(0, &f), Mode::Suspended);
        p.settings.apps.insert("a.exe".into(), Mode::Normal);
        assert_eq!(p.evaluate(1, &f), Mode::Normal);
        p.command(Command::Suspend { minutes: Some(15) }, 2)
            .unwrap();
        assert_eq!(p.evaluate(901, &f), Mode::Suspended);
        f.locked = true;
        assert_eq!(p.evaluate(902, &f), Mode::Suspended);
        assert!(!p.held());
        f.locked = false;
        f.saver = true;
        assert_eq!(p.evaluate(903, &f), Mode::Eco);
        p.command(Command::Toggle, 904).unwrap();
        f.sleeping = true;
        assert_eq!(p.evaluate(905, &f), Mode::Suspended);
        f = Facts::default();
        assert_eq!(p.evaluate(99999, &f), Mode::Suspended);
        p.command(Command::Resume, 99999).unwrap();
        assert_eq!(p.evaluate(99999, &f), Mode::Normal);
    }
    #[test]
    fn battery_display_and_manual_replay() {
        let mut p = Policy::default();
        let mut f = Facts {
            battery: true,
            charge: Some(15),
            ..Default::default()
        };
        assert_eq!(p.evaluate(0, &f), Mode::Suspended);
        f.charge = Some(21);
        assert_eq!(p.evaluate(1, &f), Mode::Suspended);
        assert_eq!(p.evaluate(16, &f), Mode::Eco);
        f.battery = false;
        for i in 1..=100 {
            let t = i * 100;
            p.command(Command::Suspend { minutes: Some(1) }, t).unwrap();
            f.off = true;
            assert_eq!(p.evaluate(t + 60, &f), Mode::Suspended);
            f.off = false;
            assert_eq!(p.evaluate(t + 61, &f), Mode::Normal);
        }
        assert!(
            p.command(Command::Suspend { minutes: Some(0) }, 11000)
                .is_err()
        );
    }
    #[test]
    fn sleep_is_not_pressure_dwell() {
        let mut p = Policy::default();
        let mut f = Facts {
            cpu: Some(99),
            ..Default::default()
        };
        assert_eq!(p.evaluate(0, &f), Mode::Normal);
        f.sleeping = true;
        assert_eq!(p.evaluate(1, &f), Mode::Suspended);
        f.sleeping = false;
        assert_eq!(p.evaluate(600, &f), Mode::Normal);
        assert_eq!(p.evaluate(608, &f), Mode::Eco);
        f.cpu = Some(10);
        assert_eq!(p.evaluate(609, &f), Mode::Eco);
        p.command(Command::Suspend { minutes: Some(1) }, 610)
            .unwrap();
        assert_eq!(p.evaluate(610, &f), Mode::Suspended);
        assert_eq!(p.evaluate(670, &f), Mode::Eco);
        assert_eq!(p.evaluate(685, &f), Mode::Normal);
    }
    #[test]
    fn disabling_pressure_discards_old_dwell_and_active_limits() {
        let mut p = Policy::default();
        let f = Facts {
            cpu: Some(99),
            ..Default::default()
        };
        assert_eq!(p.evaluate(0, &f), Mode::Normal);
        assert_eq!(p.evaluate(8, &f), Mode::Eco);
        for (t, pressure) in [(9, Mode::Normal), (120, Mode::Suspended)] {
            let mut settings = p.settings.clone();
            settings.pressure = pressure;
            p.command(
                Command::Configure {
                    settings: Box::new(settings),
                },
                t,
            )
            .unwrap();
            assert_eq!(p.evaluate(t, &f), Mode::Normal);
        }
        assert_eq!(p.evaluate(127, &f), Mode::Normal);
        assert_eq!(p.evaluate(128, &f), Mode::Suspended);
    }

    #[test]
    fn custom_margins_and_zero_delay_are_reachable() {
        let mut p = Policy::default();
        p.settings.low_battery = 96;
        assert!(!p.settings.valid());
        p.settings.low_battery = 95;
        p.settings.dwell = 0;
        p.settings.cooldown = 0;
        p.settings.cpu = 70;
        assert!(p.settings.valid());
        let mut f = Facts {
            cpu: Some(70),
            ..Default::default()
        };
        assert_eq!(p.evaluate(0, &f), Mode::Eco);
        f.cpu = Some(65);
        assert_eq!(p.evaluate(1, &f), Mode::Eco);
        f.cpu = Some(64);
        assert_eq!(p.evaluate(2, &f), Mode::Normal);
        f.battery = true;
        f.charge = Some(95);
        assert_eq!(p.evaluate(3, &f), Mode::Suspended);
        f.charge = Some(99);
        assert_eq!(p.evaluate(4, &f), Mode::Suspended);
        f.charge = Some(100);
        assert_eq!(p.evaluate(5, &f), Mode::Eco);
    }

    #[test]
    fn pressure() {
        for i in 0..3 {
            let mut p = Policy::default();
            let mut f = Facts::default();
            for (t, x, m) in [
                (0, 91, false),
                (7, 89, false),
                (8, 95, false),
                (16, 90, true),
                (17, 86, true),
                (20, 80, true),
                (33, 86, true),
                (34, 80, true),
                (49, 80, false),
            ] {
                match i {
                    0 => f.cpu = Some(x),
                    1 => f.gpu = Some(x),
                    _ => f.ram_mb = Some(1024 + (90_i32 - x as i32) * 100).map(|x| x as u32),
                }
                assert_eq!(p.evaluate(t, &f) == Mode::Eco, m)
            }
        }
    }
}
