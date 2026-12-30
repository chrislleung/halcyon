//! Process identity shared by the development manager and its worker.
//! Only the dedicated entry points install a profile. Frame ignores the environment.
use crate::AppSettings;
use serde_json::{Map, Value};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::OnceLock,
};

static ACTIVE: OnceLock<Profile> = OnceLock::new();
const LIMIT: u64 = 8 * 1024 * 1024;

#[derive(serde::Deserialize, serde::Serialize)]
struct Preferences {
    version: u32,
    language: String,
    target_fps: u32,
    master_volume: u8,
    muted: bool,
}

#[derive(serde::Deserialize)]
struct Wallpaper {
    #[serde(flatten)]
    settings: AppSettings,
    #[serde(flatten)]
    extensions: Map<String, Value>,
}

pub struct Profile {
    pub id: String,
    pub namespace: String,
    pub root: PathBuf,
    pub worker: PathBuf,
}

pub fn active() -> Option<&'static Profile> {
    ACTIVE.get()
}
pub fn namespace() -> &'static str {
    active().map_or("frame-rust", |p| &p.namespace)
}
pub fn data_dir() -> &'static Path {
    active().map_or(Path::new("frame-rust"), |p| &p.root)
}

pub fn initialize() -> Result<&'static Profile, String> {
    if !cfg!(windows) {
        return Err("Development profiles currently require Windows".into());
    }
    let base = std::env::var_os("LOCALAPPDATA").ok_or("Missing LOCALAPPDATA")?;
    let id = match std::env::var("HALCYON_PROFILE") {
        Ok(id) => id,
        Err(std::env::VarError::NotPresent) => "dev".into(),
        Err(_) => return Err("Invalid profile name".into()),
    };
    let worker = std::env::current_exe()
        .map_err(err)?
        .with_file_name("halcyon-worker.exe");
    let p = Profile::new(Path::new(&base), id, worker)?;
    ACTIVE.set(p).map_err(|_| "Profile already initialized")?;
    ACTIVE.get().ok_or_else(|| "Missing profile".into())
}

/// Development may pass a plain proxy authority to a child process, never credentials.
pub fn valid_proxy(value: &str) -> bool {
    if value.is_empty() {
        return true;
    }
    let Some(address) = value.strip_prefix("http://") else {
        return false;
    };
    let Some((host, port)) = address.rsplit_once(':') else {
        return false;
    };
    let host_ok = if let Some(ip) = host.strip_prefix('[').and_then(|h| h.strip_suffix(']')) {
        ip.parse::<std::net::Ipv6Addr>().is_ok()
    } else {
        host.len() <= 253
            && host.split('.').all(|label| {
                (1..=63).contains(&label.len())
                    && !label.starts_with('-')
                    && !label.ends_with('-')
                    && label
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || c == b'-')
            })
    };
    host_ok && port.bytes().all(|c| c.is_ascii_digit()) && port.parse::<u16>().is_ok_and(|n| n != 0)
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn check_path(path: &Path) -> Result<(), String> {
    match path.symlink_metadata() {
        Ok(meta) => {
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if meta.file_attributes() & 0x400 != 0 {
                    return Err("Profile reparse point refused".into());
                }
            }
            if meta.is_symlink() {
                return Err("Profile link refused".into());
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
        Err(e) => return Err(err(e)),
    }
    Ok(())
}

impl Profile {
    /// Hold the same exclusive writer lock across sessions and offline CLI transfers.
    pub fn lock_writer(&self) -> Result<fs::File, String> {
        let file = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(self.root.join("manager.lock"))
            .map_err(err)?;
        file.try_lock()
            .map_err(|e| format!("Cannot lock development profile: {e}"))?;
        Ok(file)
    }

    fn new(base: &Path, id: String, worker: PathBuf) -> Result<Self, String> {
        if !base.is_absolute()
            || id.is_empty()
            || id.len() > 32
            || !id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return Err(
                "Expected an absolute data root and 1–32 lowercase letters, digits or hyphens"
                    .into(),
            );
        }
        let namespace = format!("halcyon-dev-{id}");
        let root = base.join(&namespace);
        check_path(&root)?;
        fs::create_dir_all(&root).map_err(err)?;
        for dir in [
            "manager.lock",
            "logs",
            "webview-ui",
            "webview-media",
            "webview-wallpaper",
            "downloads",
            "catalog",
            "cache",
            "static-sync",
            "music",
            "thumbs",
            "shader-cache",
            "wallpaper-cache",
        ] {
            check_path(&root.join(dir))?;
        }
        Ok(Self {
            id,
            namespace,
            root,
            worker,
        })
    }

    pub fn settings(&self) -> PathBuf {
        self.root.join("profile.json")
    }

    fn defaults(&self) -> AppSettings {
        AppSettings {
            global_hotkeys_enabled: false,
            check_for_updates: false,
            sync_windows_wallpaper: false,
            sync_windows_lockscreen: false,
            hide_desktop_icons_minutes: 0,
            ..AppSettings::default()
        }
    }

    /// Migrate only local display preferences from an explicit, disposable copy.
    /// No paths, commands, proxy, registrations or account data cross profiles.
    pub fn import_preferences(&self) -> Result<(), String> {
        let bytes = read(&self.root.join("import.json"))?.ok_or("Missing import.json")?;
        let prefs: Preferences = serde_json::from_slice(json_bytes(&bytes))
            .map_err(|_| "Invalid preferences file".to_string())?;
        if prefs.version > crate::config::SETTINGS_SCHEMA_VERSION {
            return Err("Unsupported import".into());
        }
        let (mut settings, _) = self.open()?;
        settings.target_fps = prefs.target_fps;
        settings.master_volume = prefs.master_volume;
        settings.muted = prefs.muted;
        settings.language = prefs.language;
        settings.sanitize();
        self.save(&settings)
    }

    /// Only export the approved preference subset, including in worker diagnostics.
    pub fn public_preferences(&self) -> Result<String, String> {
        let settings = self.read()?;
        let prefs = Preferences {
            version: settings.version,
            language: settings.language,
            target_fps: settings.target_fps,
            master_volume: settings.master_volume,
            muted: settings.muted,
        };
        serde_json::to_string_pretty(&prefs).map_err(err)
    }

    pub fn export_preferences(&self) -> Result<(), String> {
        atomic(
            &self.root.join("export.json"),
            self.public_preferences()?.as_bytes(),
        )
    }

    fn decode(&self, bytes: &[u8]) -> Result<AppSettings, String> {
        self.decode_document(
            serde_json::from_slice(json_bytes(bytes))
                .map_err(|_| "Invalid profile JSON".to_string())?,
        )
    }

    fn decode_document(&self, mut doc: Map<String, Value>) -> Result<AppSettings, String> {
        if doc.remove("profileId").as_ref().and_then(Value::as_str) != Some(&self.id) {
            return Err("Profile identity mismatch".into());
        }
        let resume = match doc.remove("schemaVersion").and_then(|v| v.as_u64()) {
            Some(0) => false,
            Some(1) => doc
                .remove("resume")
                .and_then(|v| v.as_bool())
                .ok_or("Invalid resume preference")?,
            _ => return Err("Unsupported profile version".into()),
        };
        let mut wallpaper = doc
            .remove("wallpaper")
            .ok_or("Missing wallpaper settings")?;
        let fields = wallpaper
            .as_object_mut()
            .ok_or("Expected wallpaper settings")?;
        fields
            .entry("global_hotkeys_enabled")
            .or_insert(false.into());
        let Wallpaper {
            mut settings,
            extensions,
        } = serde_json::from_value(wallpaper)
            .map_err(|_| "Invalid wallpaper settings".to_string())?;
        if !valid_proxy(&settings.youtube_proxy) {
            return Err(
                "Remove invalid proxy or embedded credentials from the development profile".into(),
            );
        }
        settings.wallpaper_extensions = extensions;
        if settings.version > crate::config::SETTINGS_SCHEMA_VERSION {
            return Err("Unsupported wallpaper version".into());
        }
        settings.sanitize();
        settings.check_for_updates = false;
        settings.start_with_windows = false;
        settings.resume_on_launch = resume;
        settings.profile_extensions = doc;
        Ok(settings)
    }

    pub fn read(&self) -> Result<AppSettings, String> {
        match read(&self.settings())? {
            Some(bytes) => self.decode(&bytes),
            None => match read(&self.settings().with_extension("bak"))? {
                Some(bytes) => self.decode(&bytes),
                None => Ok(self.defaults()),
            },
        }
    }

    /// Only the manager, under the instance lock, may recover or migrate.
    pub fn open(&self) -> Result<(AppSettings, Option<PathBuf>), String> {
        let path = self.settings();
        let raw = read(&path)?;
        if let Some(bytes) = &raw
            && let Ok(json) = serde_json::from_slice::<Map<String, Value>>(json_bytes(bytes))
        {
            // Never reinterpret an incompatible document as a fresh install.
            let migrate = json.get("schemaVersion").and_then(Value::as_u64) == Some(0);
            let settings = self.decode_document(json)?;
            if migrate {
                self.save(&settings)?;
            }
            return Ok((settings, None));
        }
        let backup = read(&path.with_extension("bak"))?;
        let settings = match backup {
            Some(bytes) => self.decode(&bytes)?,
            None => self.defaults(),
        };
        let damaged = if let Some(bytes) = raw {
            let bad = crate::config::unused_backup_path(&path);
            atomic(&bad, &bytes)?;
            Some(bad)
        } else {
            None
        };
        atomic(&path, &self.encode(&settings)?)?;
        Ok((settings, damaged))
    }

    fn encode(&self, s: &AppSettings) -> Result<Vec<u8>, String> {
        if !valid_proxy(&s.youtube_proxy) {
            return Err("Expected a proxy without credentials".into());
        }
        if s.version > crate::config::SETTINGS_SCHEMA_VERSION {
            return Err("Unsupported wallpaper version".into());
        }
        let mut doc = s.profile_extensions.clone();
        doc.insert("schemaVersion".into(), 1.into());
        doc.insert("profileId".into(), self.id.clone().into());
        doc.insert("resume".into(), s.resume_on_launch.into());
        let mut wallpaper = serde_json::to_value(s).map_err(err)?;
        if let Some(fields) = wallpaper.as_object_mut() {
            fields.extend(s.wallpaper_extensions.clone());
        }
        wallpaper["check_for_updates"] = false.into();
        wallpaper["start_with_windows"] = false.into();
        doc.insert("wallpaper".into(), wallpaper);
        let bytes = serde_json::to_vec_pretty(&doc).map_err(err)?;
        if bytes.len() as u64 > LIMIT {
            return Err("Profile too large".into());
        }
        Ok(bytes)
    }

    pub fn save(&self, s: &AppSettings) -> Result<(), String> {
        let path = self.settings();
        let bytes = self.encode(s)?;
        if let Some(old) = read(&path)? {
            self.decode(&old)?;
            atomic(&path.with_extension("bak"), &old)?;
        }
        atomic(&path, &bytes)
    }
}

// Match Frame's UTF-8 BOM handling before classifying data as corrupt.
fn json_bytes(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes)
}

fn read(path: &Path) -> Result<Option<Vec<u8>>, String> {
    check_path(path)?;
    let file = match fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(err(e)),
    };
    let mut buf = Vec::new();
    file.take(LIMIT + 1).read_to_end(&mut buf).map_err(err)?;
    if buf.len() as u64 > LIMIT {
        return Err("Profile too large".into());
    }
    Ok(Some(buf))
}

fn atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = path.with_added_extension("tmp");
    // The instance guard excludes concurrent writers. Unlink stale staging files
    // instead of truncating a possible hard link left by a previous run.
    if tmp.try_exists().map_err(err)? {
        fs::remove_file(&tmp).map_err(err)?;
    }
    let mut f = fs::File::create_new(&tmp).map_err(err)?;
    f.write_all(bytes)
        .and_then(|()| f.sync_all())
        .map_err(err)?;
    drop(f);
    fs::rename(tmp, path).map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn development_proxy_is_an_authority_only() {
        for value in [
            "",
            "http://localhost:80",
            "http://[::1]:8080",
            "http://a.example:3128",
        ] {
            assert!(valid_proxy(value));
        }
        for value in [
            "http://user:password@host:80",
            "http://bad/path:80",
            "http://a:0",
            "http://b:99999",
            "http://x?query:80",
            "http://a%40b:80",
        ] {
            assert!(!valid_proxy(value));
        }
    }

    #[test]
    fn bom_and_missing_primary_preserve_versions_and_preferences() {
        let base = std::env::temp_dir().join(format!(
            "halcyon-bom-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&base).unwrap();
        let profile = Profile::new(&base, "test".into(), base.join("worker")).unwrap();
        let path = profile.settings();
        let doc = |v| {
            format!(
                "\u{feff}{}",
                json!({"schemaVersion":v,"profileId":"test","resume":false,"wallpaper":{"version":1,"target_fps":49,"youtube_proxy":"http://private-marker:80"}})
            )
        };
        fs::write(&path, doc(2)).unwrap();
        assert!(profile.open().is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), doc(2));
        fs::write(&path, doc(1)).unwrap();
        let (s, damage) = profile.open().unwrap();
        assert!(damage.is_none());
        assert_eq!(s.target_fps, 49);
        assert!(!s.sync_windows_wallpaper && !s.global_hotkeys_enabled);
        let exported = profile.public_preferences().unwrap();
        assert!(!exported.contains("private-marker"));
        fs::write(
            profile.root.join("import.json"),
            format!("\u{feff}{}", exported.replace("49", "51")),
        )
        .unwrap();
        // A crash before rename leaves staging bytes beside the valid primary.
        let stage = path.with_added_extension("tmp");
        fs::write(&stage, b"{").unwrap();
        assert_eq!(profile.read().unwrap().target_fps, 49);
        profile.import_preferences().unwrap();
        assert!(!stage.exists());
        assert_eq!(profile.read().unwrap().target_fps, 51);
        fs::remove_file(path).unwrap();
        assert_eq!(profile.read().unwrap().target_fps, 49);
        fs::File::create(profile.settings())
            .unwrap()
            .set_len(LIMIT + 1)
            .unwrap();
        assert!(profile.open().is_err());
        assert_eq!(fs::metadata(profile.settings()).unwrap().len(), LIMIT + 1);
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn migration_recovery_and_isolation() {
        let base = std::env::temp_dir().join(format!(
            "profile-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&base).unwrap();
        let create = |id: &str| Profile::new(&base, id.into(), base.join("halcyon-worker.exe"));
        for invalid in ["", "..", "DEV", "a/b", "c:\\frame-rust", "a.", "a:stream"] {
            assert!(create(invalid).is_err());
        }
        let a = create("a").unwrap();
        let b = create("b").unwrap();
        assert_ne!(a.namespace, b.namespace);
        let upstream = base.join("frame-rust/settings.json");
        let frame = AppSettings {
            target_fps: 50,
            check_for_updates: true,
            start_with_windows: true,
            youtube_proxy: "private".into(),
            ..Default::default()
        };
        frame.save(&upstream).unwrap();
        let sentinel = fs::read(&upstream).unwrap();
        fs::copy(&upstream, a.root.join("import.json")).unwrap();
        a.import_preferences().unwrap();
        let mut s = a.read().unwrap();
        let original = fs::read(a.settings()).unwrap();
        let staging = a.settings().with_added_extension("tmp");
        fs::create_dir(&staging).unwrap();
        assert!(a.save(&s).is_err());
        assert_eq!(fs::read(a.settings()).unwrap(), original);
        fs::remove_dir(staging).unwrap();
        assert_eq!(s.target_fps, 50);
        assert!(
            !s.check_for_updates
                && !s.start_with_windows
                && !s.global_hotkeys_enabled
                && !s.resume_on_launch
        );
        assert!(s.youtube_proxy.is_empty());
        s.youtube_proxy = "http://private:80".into();
        s.global_hotkeys_enabled = true;
        a.save(&s).unwrap();
        assert!(a.read().unwrap().global_hotkeys_enabled);
        a.export_preferences().unwrap();
        assert!(
            !fs::read_to_string(a.root.join("export.json"))
                .unwrap()
                .contains("private")
        );
        let path = b.settings();
        fs::write(&path, b"").unwrap();
        let (fresh, damaged) = b.open().unwrap();
        assert!(damaged.is_some());
        assert!(
            !fresh.global_hotkeys_enabled && !fresh.resume_on_launch && !fresh.check_for_updates
        );
        let legacy = json!({"schemaVersion":0,"profileId":"b","extra":42,"wallpaper":{"version":0,"master_volume":220,"extension":17}});
        fs::write(&path, legacy.to_string()).unwrap();
        fs::write(path.with_added_extension("tmp"), b"incomplete").unwrap();
        let (mut migrated, _) = b.open().unwrap();
        assert_eq!(migrated.master_volume, 100);
        assert_eq!(migrated.profile_extensions["extra"], 42);
        let doc: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(doc["schemaVersion"], 1);
        assert_eq!(doc["extra"], 42);
        assert_eq!(doc["wallpaper"]["extension"], 17);
        assert!(!migrated.global_hotkeys_enabled);
        migrated.resume_on_launch = true;
        b.save(&migrated).unwrap();
        assert!(b.read().unwrap().resume_on_launch);
        fs::write(&path, b"{").unwrap();
        let (recovered, bad) = b.open().unwrap();
        assert_eq!(fs::read(bad.unwrap()).unwrap(), b"{");
        assert!(!recovered.resume_on_launch);
        assert_eq!(b.read().unwrap(), recovered);
        fs::remove_file(&path).unwrap();
        assert_eq!(b.open().unwrap().0, recovered);
        for (key, value) in [
            ("schemaVersion", json!(2)),
            ("profileId", json!("a")),
            ("resume", json!("yes")),
            ("wallpaper", json!({"version":2})),
        ] {
            let mut invalid = doc.clone();
            invalid[key] = value;
            fs::write(&path, invalid.to_string()).unwrap();
            assert!(b.open().is_err());
            assert!(b.save(&migrated).is_err());
            assert_eq!(fs::read_to_string(&path).unwrap(), invalid.to_string());
        }
        assert_eq!(fs::read(&upstream).unwrap(), sentinel);
        let unchanged = fs::read(a.settings()).unwrap();
        AppSettings::default().save(&upstream).unwrap();
        assert_eq!(fs::read(a.settings()).unwrap(), unchanged);
        fs::remove_dir_all(base).unwrap();
    }
}
