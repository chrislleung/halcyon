//! Real Win32 objects, disposable local data, no shell, registry or GUI.
#![cfg(windows)]
use frame_scene::{AppSettings, profile};
use frame_ui::instance::SingleInstanceGuard;
use std::{
    env, fs,
    process::Command,
    time::{Duration, Instant},
};
use windows::Win32::{Foundation::WAIT_OBJECT_0, System::Threading::WaitForSingleObject};

#[test]
fn isolated_processes() {
    let id = format!("test-{}", std::process::id());
    let base = env::temp_dir().join(format!(
        "halcyon-{id}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&base).unwrap();
    let run = |mode: &str, profile: &str| {
        Command::new(env::current_exe().unwrap())
            .args(["--exact", "child", "--nocapture"])
            .env("HALCYON_TEST_MODE", mode)
            .env("HALCYON_PROFILE", profile)
            .env("LOCALAPPDATA", &base)
            .env("APPDATA", &base)
            .status()
            .unwrap()
            .success()
    };
    assert!(run("owner", &id));
    let sentinel = base.join("frame-rust/settings.json");
    let old = fs::read(&sentinel).unwrap();
    let dev = |flag: &str| {
        Command::new(env!("CARGO_BIN_EXE_halcyon-dev"))
            .env("HALCYON_PROFILE", &id)
            .env("LOCALAPPDATA", &base)
            .env("APPDATA", &base)
            .arg(flag)
            .output()
            .unwrap()
            .status
            .success()
    };
    for arg in ["--config", "--install-update", "--probe-sources"] {
        assert!(!dev(arg));
    }
    let profile = base.join(format!("halcyon-dev-{id}"));
    fs::write(profile.join("import.json"),b"\xef\xbb\xbf{\"version\":1,\"target_fps\":44,\"language\":\"en\",\"master_volume\":7,\"muted\":true}").unwrap();
    assert!(dev("--import-preferences"));
    assert!(dev("--export-preferences"));
    let prefs: serde_json::Value =
        serde_json::from_slice(&fs::read(profile.join("export.json")).unwrap()).unwrap();
    assert_eq!(prefs["target_fps"], 44);
    assert_eq!(prefs.as_object().unwrap().len(), 5);
    assert_eq!(fs::read(&sentinel).unwrap(), old);
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn child() {
    let Ok(mode) = env::var("HALCYON_TEST_MODE") else {
        return;
    };
    let base = std::path::PathBuf::from(env::var_os("LOCALAPPDATA").unwrap());
    assert_eq!(base.parent(), Some(env::temp_dir().as_path()));
    assert!(
        base.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("halcyon-test-")
    );
    let p = profile::initialize().unwrap();
    let guard = SingleInstanceGuard::acquire().unwrap();
    if mode == "duplicate" {
        assert!(guard.is_none());
        return;
    }
    let primary = guard.unwrap();
    if mode == "other" {
        p.open().unwrap();
        return;
    }
    assert_eq!(mode, "owner");
    let sentinel = p.root.parent().unwrap().join("frame-rust/settings.json");
    fs::create_dir(sentinel.parent().unwrap()).unwrap();
    fs::File::create_new(&sentinel).unwrap();
    fs::write(&sentinel, b"frame").unwrap();
    assert!(AppSettings::default().save(&sentinel).is_err());
    assert_eq!(AppSettings::default_path(), p.settings());
    assert!(frame_ui::logs_dir().starts_with(&p.root));
    assert_eq!(frame_ui::supervisor::resolve_worker_executable(), p.worker);
    let (mut settings, _) = p.open().unwrap();
    let invalid = serde_json::json!({"cpu":0,"apps":{"sensitive-local.exe":"Eco"}});
    settings
        .profile_extensions
        .insert("performance".into(), invalid.clone());
    settings.save(&p.settings()).unwrap();
    let (mut settings, _) = p.open().unwrap();
    assert!(frame_ui::performance::Settings::load(&settings).is_err());
    settings.resume_on_launch = !settings.resume_on_launch;
    settings.save(&p.settings()).unwrap();
    assert_eq!(p.read().unwrap().profile_extensions["performance"], invalid);
    assert!(!p.public_preferences().unwrap().contains("sensitive-local"));
    settings.resume_on_launch = !settings.resume_on_launch;
    settings.profile_extensions.insert(
        "performance".into(),
        serde_json::json!({
            "base":"Eco","wallpaper":"Disabled","key":"P","apps":{"private-game.exe":"Suspended"}
        }),
    );
    settings.save(&p.settings()).unwrap();
    let loaded = frame_ui::performance::Settings::load(&p.read().unwrap()).unwrap();
    assert_eq!(loaded.wallpaper, frame_ui::performance::Intent::Disabled);
    assert_eq!(loaded.base, frame_ui::performance::Mode::Eco);
    assert_eq!(loaded.key, "P");
    assert_eq!(
        loaded.apps["private-game.exe"],
        frame_ui::performance::Mode::Suspended
    );
    assert!(!p.public_preferences().unwrap().contains("private-game"));
    let lock = fs::File::open(p.root.join("manager.lock")).unwrap();
    assert!(lock.try_lock().is_err());
    let launch = |mode: &str, id: &str| {
        Command::new(env::current_exe().unwrap())
            .args(["--exact", "child"])
            .env("HALCYON_TEST_MODE", mode)
            .env("HALCYON_PROFILE", id)
            .status()
            .unwrap()
            .success()
    };
    assert!(launch("other", &format!("{}-other", p.id)));
    let signaled = || {
        // SAFETY: The primary guard owns the event for this entire call.
        unsafe { WaitForSingleObject(primary.activate_event(), 0) == WAIT_OBJECT_0 }
    };
    assert!(!signaled());
    let export = Command::new(env!("CARGO_BIN_EXE_halcyon-dev"))
        .arg("--export-preferences")
        .output()
        .unwrap();
    assert!(!export.status.success());
    assert!(!signaled(), "offline export must not wake the GUI");
    assert!(!p.root.join("export.json").exists());
    assert!(launch("duplicate", &p.id));
    assert!(signaled());
    drop(primary);
    lock.try_lock().unwrap();
    drop(lock);
    assert!(SingleInstanceGuard::acquire().unwrap().is_some());
    assert_eq!(fs::read(sentinel).unwrap(), b"frame");
}

/// Opt-in paired microbenchmark. Supply disposable APPDATA and LOCALAPPDATA.
#[test]
#[ignore = "requires disposable environment and external resource sampling"]
fn measure() {
    let mode = env::var("HALCYON_MEASURE").unwrap();
    let root = std::path::PathBuf::from(env::var_os("LOCALAPPDATA").unwrap());
    assert_eq!(env::var_os("APPDATA").as_deref(), Some(root.as_os_str()));
    assert_eq!(
        root.parent(),
        Some(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .parent()
                .unwrap()
                .join("target")
                .as_path()
        )
    );
    assert!(
        root.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("p01-")
    );
    let start = Instant::now();
    let guard = if mode == "dev" {
        profile::initialize().unwrap();
        SingleInstanceGuard::acquire()
    } else {
        assert_eq!(mode, "baseline");
        SingleInstanceGuard::acquire_named(
            r"Local\frame-rust-test-control-mtx",
            r"Local\frame-rust-test-control-activate",
        )
    }
    .unwrap()
    .unwrap();
    let path = AppSettings::default_path();
    assert!(path.is_file());
    let settings = AppSettings::load_or_recover(&path).unwrap().0;
    println!("load_us={}", start.elapsed().as_micros());
    std::thread::sleep(Duration::from_secs(4));
    std::hint::black_box((&guard, &settings));
}
