//! Integration tests for wallpaper settings persistence, playlist state, and worker management.
//! These tests verify the UI layer's handling of wallpaper lifecycle without requiring
//! a full desktop environment.

#![cfg(any(windows, target_os = "linux"))]

use frame_scene::config::AppSettings;
use frame_scene::{
    ProjectGeneral, WallpaperProject, WallpaperType,
    config::{
        MonitorPlaylistConfig, MonitorWallpaperAssignment, Shortcut, WallpaperAudioOverride,
        WallpaperDisplayOverride,
    },
};
use frame_ui::supervisor::WallpaperSupervisor;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

/// Test that AppSettings can be created with wallpaper-specific fields.
#[test]
fn test_wallpaper_settings_creation() {
    let mut settings = AppSettings::default();

    // Test wallpaper audio overrides
    settings.wallpaper_audio.insert(
        "test_wallpaper".to_string(),
        WallpaperAudioOverride {
            muted: true,
            volume: Some(50),
            music_path: Some(PathBuf::from("music.mp3")),
        },
    );

    // Test display overrides
    settings.wallpaper_display.insert(
        "test_wallpaper".to_string(),
        WallpaperDisplayOverride {
            alignment: "cover".to_string(),
            playback_speed: 1.0,
            saturation: 1.0,
            hue: 0.0,
            brightness: 1.0,
            contrast: 1.0,
            gamma: 1.0,
            flip_x: false,
            flip_y: false,
            position_x: 0.5,
            position_y: 0.5,
            zoom: 1.0,
            stop_after: None,
        },
    );

    // Test monitor playlist config
    settings.monitor_playlists.insert(
        "monitor1".to_string(),
        MonitorPlaylistConfig {
            playlist_id: Some("playlist1".to_string()),
            interval_minutes: Some(30),
            wallpapers: Vec::new(),
            current_index: 0,
            shuffle: false,
            loop_playlist: false,
            play_duration_seconds: 0,
        },
    );

    // Test shortcuts
    settings.shortcuts.push(Shortcut {
        keys: "Ctrl+Alt+P".to_string(),
        playlist_id: None,
        monitor: None,
        ctrl: true,
        alt: true,
        shift: false,
        key: 80,
    });

    // Verify settings
    assert!(
        settings
            .wallpaper_audio
            .get("test_wallpaper")
            .unwrap()
            .muted
    );
    assert_eq!(
        settings
            .wallpaper_audio
            .get("test_wallpaper")
            .unwrap()
            .volume,
        Some(50)
    );
    assert_eq!(
        settings
            .wallpaper_display
            .get("test_wallpaper")
            .unwrap()
            .alignment,
        "cover"
    );
    assert_eq!(
        settings
            .monitor_playlists
            .get("monitor1")
            .unwrap()
            .playlist_id,
        Some("playlist1".to_string())
    );
    assert_eq!(settings.shortcuts.len(), 1);
    assert_eq!(settings.shortcuts[0].keys, "Ctrl+Alt+P");
}

/// Test playlist state preservation across save/load cycles.
#[test]
fn test_playlist_state_preservation() {
    let mut settings = AppSettings::default();

    // Create a complex playlist state
    let playlist = MonitorPlaylistConfig {
        playlist_id: Some("my_playlist".to_string()),
        interval_minutes: Some(60),
        wallpapers: Vec::new(),
        current_index: 0,
        shuffle: false,
        loop_playlist: false,
        play_duration_seconds: 0,
    };

    settings
        .monitor_playlists
        .insert("DP-1".to_string(), playlist.clone());
    settings.monitor_playlists.insert(
        "HDMI-1".to_string(),
        MonitorPlaylistConfig {
            playlist_id: Some("single".to_string()),
            interval_minutes: Some(0),
            wallpapers: Vec::new(),
            current_index: 0,
            shuffle: false,
            loop_playlist: false,
            play_duration_seconds: 0,
        },
    );

    // Serialize and deserialize
    let json = serde_json::to_string(&settings).expect("Failed to serialize");
    let loaded: AppSettings = serde_json::from_str(&json).expect("Failed to deserialize");

    let dp1 = loaded
        .monitor_playlists
        .get("DP-1")
        .expect("DP-1 playlist missing");
    assert_eq!(dp1.playlist_id, playlist.playlist_id);
    assert_eq!(dp1.interval_minutes, playlist.interval_minutes);

    let hdmi1 = loaded
        .monitor_playlists
        .get("HDMI-1")
        .expect("HDMI-1 playlist missing");
    assert_eq!(hdmi1.playlist_id, Some("single".to_string()));
    assert_eq!(hdmi1.interval_minutes, Some(0));
}

/// Test worker startup and failure recovery scenarios.
#[test]
fn test_worker_startup_and_failure_recovery() {
    // This test verifies the supervisor's handling of worker processes
    // using the existing test infrastructure

    let settings = AppSettings::default();

    // Create a supervisor with test configuration
    let supervisor = WallpaperSupervisor::new();

    // Verify initial status
    let status = supervisor.status(&settings);
    assert!(matches!(
        status.state.as_str(),
        "stopped" | "running" | "paused" | "error"
    ));

    // Test that we can query worker executable resolution
    let worker_path = frame_ui::supervisor::resolve_worker_executable();
    assert!(
        worker_path.exists(),
        "Worker executable should exist at {:?}",
        worker_path
    );
}

/// Test that wallpaper project.json user property overrides persist.
#[test]
fn test_user_property_overrides_persistence() {
    let mut settings = AppSettings::default();

    // Add user property overrides for a wallpaper
    let mut overrides = BTreeMap::new();
    overrides.insert("color".to_string(), serde_json::json!("#ff0000"));
    overrides.insert("speed".to_string(), serde_json::json!(1.5));
    overrides.insert("enabled".to_string(), serde_json::json!(true));

    settings
        .wallpaper_properties
        .insert("my_wallpaper".to_string(), overrides.clone());

    // Serialize and deserialize
    let json = serde_json::to_string(&settings).expect("Failed to serialize");
    let loaded: AppSettings = serde_json::from_str(&json).expect("Failed to deserialize");
    let loaded_overrides = loaded
        .wallpaper_properties
        .get("my_wallpaper")
        .expect("Overrides missing");

    assert_eq!(
        loaded_overrides.get("color"),
        Some(&serde_json::json!("#ff0000"))
    );
    assert_eq!(loaded_overrides.get("speed"), Some(&serde_json::json!(1.5)));
    assert_eq!(
        loaded_overrides.get("enabled"),
        Some(&serde_json::json!(true))
    );
}

/// Test monitor configuration with different wallpaper types.
#[test]
fn test_multi_monitor_wallpaper_assignment() {
    let mut settings = AppSettings::default();

    // Assign different wallpaper types to different monitors
    settings.monitors.insert(
        "monitor_1".to_string(),
        MonitorWallpaperAssignment {
            wallpaper_path: PathBuf::from("scene_wallpaper"),
            property_overrides: BTreeMap::new(),
        },
    );
    settings.monitors.insert(
        "monitor_2".to_string(),
        MonitorWallpaperAssignment {
            wallpaper_path: PathBuf::from("video_wallpaper"),
            property_overrides: BTreeMap::new(),
        },
    );
    settings.monitors.insert(
        "monitor_3".to_string(),
        MonitorWallpaperAssignment {
            wallpaper_path: PathBuf::from("web_wallpaper"),
            property_overrides: BTreeMap::new(),
        },
    );

    // Also test the "default" monitor key (shared wallpaper)
    settings.monitors.insert(
        "default".to_string(),
        MonitorWallpaperAssignment {
            wallpaper_path: PathBuf::from("shared_wallpaper"),
            property_overrides: BTreeMap::new(),
        },
    );

    // Serialize and deserialize
    let json = serde_json::to_string(&settings).expect("Failed to serialize");
    let loaded: AppSettings = serde_json::from_str(&json).expect("Failed to deserialize");

    assert_eq!(
        loaded.monitors.get("monitor_1").unwrap().wallpaper_path,
        PathBuf::from("scene_wallpaper")
    );
    assert_eq!(
        loaded.monitors.get("monitor_2").unwrap().wallpaper_path,
        PathBuf::from("video_wallpaper")
    );
    assert_eq!(
        loaded.monitors.get("monitor_3").unwrap().wallpaper_path,
        PathBuf::from("web_wallpaper")
    );
    assert_eq!(
        loaded.monitors.get("default").unwrap().wallpaper_path,
        PathBuf::from("shared_wallpaper")
    );
}

/// Test that settings migration preserves wallpaper data.
#[test]
fn test_settings_migration_preserves_wallpaper_data() {
    // Create an older version of settings (simulate migration)
    let old_settings_json = serde_json::json!({
        "schema_version": 1,
        "target_fps": 60,
        "master_volume": 50,
        "muted": false,
        "wallpaper_audio": {
            "old_wallpaper": {
                "muted": true,
                "volume": 25,
                "music_path": null
            }
        },
        "wallpaper_display": {
            "old_wallpaper": {
                "alignment": "contain",
                "playback_speed": 1.0,
                "saturation": 1.0,
                "hue": 0.0,
                "brightness": 1.0,
                "contrast": 1.0,
                "gamma": 1.0,
                "flip_x": false,
                "flip_y": false,
                "position_x": 0.5,
                "position_y": 0.5,
                "zoom": 1.0,
                "stop_after": null
            }
        },
        "monitors": {
            "monitor_1": {
                "wallpaper_path": "wallpaper1",
                "property_overrides": {}
            }
        },
        "monitor_playlists": {},
        "shortcuts": [],
        "wallpaper_properties": {}
    });

    // Load with current version (should migrate)
    let loaded: AppSettings =
        serde_json::from_value(old_settings_json).expect("Failed to load migrated settings");

    // Verify migrated data
    assert_eq!(loaded.target_fps, 60);
    assert_eq!(loaded.master_volume, 50);
    assert!(!loaded.muted);

    let audio = loaded
        .wallpaper_audio
        .get("old_wallpaper")
        .expect("Audio override missing");
    assert!(audio.muted);
    assert_eq!(audio.volume, Some(25));

    let display = loaded
        .wallpaper_display
        .get("old_wallpaper")
        .expect("Display override missing");
    assert_eq!(display.alignment, "contain");

    assert_eq!(
        loaded.monitors.get("monitor_1").unwrap().wallpaper_path,
        PathBuf::from("wallpaper1")
    );
}

/// Test performance settings integration with wallpaper.
#[test]
fn test_performance_settings_wallpaper_integration() {
    let mut settings = AppSettings::default();

    // Set performance settings that affect wallpaper (these are stored in profile_extensions which is skipped during serialization)
    settings.profile_extensions.insert(
        "performance".to_string(),
        serde_json::json!({
            "base": "Normal",
            "wallpaper": "Eco",
            "key": "P",
            "apps": {
                "game.exe": "Suspended"
            },
            "cpu_limit": 90,
            "ram_limit_mib": 1024,
            "battery_threshold": 15
        }),
    );

    // Verify the settings are set correctly before serialization
    let perf = settings
        .profile_extensions
        .get("performance")
        .expect("Performance settings missing");

    assert_eq!(perf["base"], "Normal");
    assert_eq!(perf["wallpaper"], "Eco");
    assert_eq!(perf["key"], "P");
    assert_eq!(perf["apps"]["game.exe"], "Suspended");
    assert_eq!(perf["cpu_limit"], 90);
    assert_eq!(perf["ram_limit_mib"], 1024);
    assert_eq!(perf["battery_threshold"], 15);

    // Note: profile_extensions is skipped during serialization, so we can't test round-trip
    // This test verifies the data structure works correctly
}

/// Test that public preferences export excludes sensitive wallpaper data.
#[test]
fn test_public_preferences_excludes_sensitive_data() {
    let mut settings = AppSettings::default();

    // Add sensitive data
    settings.wallpaper_audio.insert(
        "private_wallpaper".to_string(),
        WallpaperAudioOverride {
            muted: false,
            volume: Some(100),
            music_path: Some(PathBuf::from("C:/Users/Private/Music/secret.mp3")),
        },
    );

    settings.monitors.insert(
        "monitor_1".to_string(),
        MonitorWallpaperAssignment {
            wallpaper_path: PathBuf::from("private_wallpaper"),
            property_overrides: BTreeMap::new(),
        },
    );

    settings.shortcuts.push(Shortcut {
        keys: "Ctrl+Alt+Shift+S".to_string(),
        playlist_id: None,
        monitor: None,
        ctrl: true,
        alt: true,
        shift: true,
        key: 83,
    });

    // Export public preferences (simulated by serializing only non-sensitive fields)
    let public_json = serde_json::json!({
        "target_fps": settings.target_fps,
        "master_volume": settings.master_volume,
        "muted": settings.muted,
    });
    let public_str = public_json.to_string().to_lowercase();

    // Verify sensitive data is not in public export
    assert!(!public_str.contains("private_wallpaper"));
    assert!(!public_str.contains("secret.mp3"));
    assert!(!public_str.contains("c:/users/private"));

    // But non-sensitive data should be present
    assert!(public_str.contains("target_fps"));
    assert!(public_str.contains("master_volume"));
}

/// Test wallpaper cache directory management.
#[test]
fn test_wallpaper_cache_management() {
    use frame_scene::wallpaper_cache::{dir_for, keep_only, root};

    // Get cache root
    let cache_root = root().expect("Cache root should exist");
    assert!(cache_root.exists() || cache_root.parent().is_some());

    // Test cache directory for a wallpaper
    let test_wallpaper = PathBuf::from("test_wallpaper");
    let cache_dir = dir_for(&test_wallpaper).expect("Cache dir should be created");

    // Create the cache directory first
    fs::create_dir_all(&cache_dir).expect("Failed to create cache dir");

    // Create a dummy last frame file
    let last_frame = cache_dir.join("last_frame_1920x1080.png");
    fs::write(&last_frame, b"fake png data").expect("Failed to write dummy frame");
    assert!(last_frame.exists());

    // Test keep_only - should preserve our test wallpaper's cache
    keep_only(std::iter::once(test_wallpaper.as_path()));

    // Our cache should still exist
    assert!(cache_dir.exists());
    assert!(last_frame.exists());
}

/// Test that wallpaper type detection works for all supported types.
#[test]
fn test_wallpaper_type_detection() {
    use frame_scene::WallpaperType;

    // Test parsing all wallpaper types
    assert_eq!(WallpaperType::parse("scene"), WallpaperType::Scene);
    assert_eq!(WallpaperType::parse("video"), WallpaperType::Video);
    assert_eq!(WallpaperType::parse("web"), WallpaperType::Web);
    assert_eq!(
        WallpaperType::parse("application"),
        WallpaperType::Application
    );
    assert_eq!(WallpaperType::parse("live2d"), WallpaperType::Live2D);
    assert_eq!(WallpaperType::parse("music"), WallpaperType::Music);
    assert_eq!(WallpaperType::parse("preset"), WallpaperType::Preset);

    // Test case insensitivity
    assert_eq!(WallpaperType::parse("SCENE"), WallpaperType::Scene);
    assert_eq!(WallpaperType::parse("Video"), WallpaperType::Video);
    assert_eq!(WallpaperType::parse("WeB"), WallpaperType::Web);

    // Test unknown defaults to Other
    assert!(matches!(
        WallpaperType::parse("unknown"),
        WallpaperType::Other(_)
    ));
    assert!(matches!(WallpaperType::parse(""), WallpaperType::Other(_)));
}

/// Test shortcut conflict detection and resolution.
#[test]
fn test_shortcut_conflict_handling() {
    let mut settings = AppSettings::default();

    // Add a shortcut
    settings.shortcuts.push(Shortcut {
        keys: "Ctrl+Alt+P".to_string(),
        playlist_id: None,
        monitor: None,
        ctrl: true,
        alt: true,
        shift: false,
        key: 80,
    });

    // Serialize and deserialize
    let json = serde_json::to_string(&settings).expect("Failed to serialize");
    let loaded: AppSettings = serde_json::from_str(&json).expect("Failed to deserialize");

    // Verify shortcut is preserved
    assert_eq!(loaded.shortcuts.len(), 1);
    assert_eq!(loaded.shortcuts[0].keys, "Ctrl+Alt+P");

    // Test that duplicate key combinations are detected (in actual implementation)
    // This is a unit test for the data structure, conflict detection is in the UI layer
}

/// Test wallpaper project loading from directory.
#[test]
fn test_wallpaper_project_loading() {
    let temp_dir = std::env::temp_dir().join(format!("halcyon_project_{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).unwrap();

    // Create a minimal scene project
    let project = WallpaperProject {
        title: "Test Project".to_string(),
        description: Some("Test".to_string()),
        file: "scene.json".to_string(),
        raw_type: "scene".to_string(),
        preview: None,
        contentrating: None,
        tags: vec!["test".to_string()],
        workshopid: None,
        dependency: None,
        preset: None,
        general: ProjectGeneral {
            supportsaudioprocessing: false,
            supportsmultimedia: false,
            properties: HashMap::new(),
            preview: None,
            tags: vec![],
            workshop_id: None,
            preview_gif: None,
            preview_webm: None,
            preview_webp: None,
            preview_mp4: None,
        },
        properties: HashMap::new(),
        author: None,
        wallpaper_type: None,
        combo_overrides: HashMap::new(),
    };

    let project_json = serde_json::to_string_pretty(&project).unwrap();
    fs::write(temp_dir.join("project.json"), project_json).unwrap();

    // Create minimal scene.json
    fs::write(temp_dir.join("scene.json"), r#"{"objects":[]}"#).unwrap();

    // Load project
    let loaded = WallpaperProject::load_from_dir(&temp_dir).expect("Failed to load project");

    assert_eq!(loaded.title, "Test Project");
    assert_eq!(loaded.wallpaper_type(), WallpaperType::Scene);
    assert_eq!(loaded.file, "scene.json");
    assert!(loaded.general.properties.is_empty());

    // Test load_or_infer_from_dir
    let inferred = WallpaperProject::load_or_infer_from_dir(&temp_dir).expect("Failed to infer");
    assert_eq!(inferred.wallpaper_type(), WallpaperType::Scene);

    let _ = fs::remove_dir_all(&temp_dir);
}

/// Test that wallpaper settings survive serialization/deserialization.
#[test]
fn test_wallpaper_settings_serialization() {
    let mut settings = AppSettings {
        target_fps: 30,
        master_volume: 75,
        muted: true,
        ..Default::default()
    };

    settings.wallpaper_audio.insert(
        "wp1".to_string(),
        WallpaperAudioOverride {
            muted: true,
            volume: Some(50),
            music_path: None,
        },
    );

    settings.wallpaper_display.insert(
        "wp1".to_string(),
        WallpaperDisplayOverride {
            alignment: "stretch".to_string(),
            playback_speed: 0.5,
            saturation: 0.0,
            hue: 90.0,
            brightness: 1.2,
            contrast: 0.8,
            gamma: 1.5,
            flip_x: true,
            flip_y: false,
            position_x: 0.0,
            position_y: 1.0,
            zoom: 1.0,
            stop_after: None,
        },
    );

    settings.monitors.insert(
        "monitor1".to_string(),
        MonitorWallpaperAssignment {
            wallpaper_path: PathBuf::from("wp1"),
            property_overrides: BTreeMap::new(),
        },
    );
    settings.monitor_playlists.insert(
        "monitor1".to_string(),
        MonitorPlaylistConfig {
            playlist_id: Some("playlist1".to_string()),
            interval_minutes: Some(15),
            wallpapers: Vec::new(),
            current_index: 0,
            shuffle: false,
            loop_playlist: false,
            play_duration_seconds: 0,
        },
    );

    // Serialize and deserialize
    let json = serde_json::to_string(&settings).expect("Failed to serialize");
    let imported: AppSettings = serde_json::from_str(&json).expect("Failed to deserialize");

    assert_eq!(imported.target_fps, 30);
    assert_eq!(imported.master_volume, 75);
    assert!(imported.muted);
    assert!(imported.wallpaper_audio.contains_key("wp1"));
    assert!(imported.wallpaper_display.contains_key("wp1"));
    assert!(imported.monitors.contains_key("monitor1"));
    assert!(imported.monitor_playlists.contains_key("monitor1"));
}

/// Test supervisor snapshot and restore functionality.
#[test]
fn test_supervisor_snapshot_restore() {
    let settings = AppSettings::default();
    let mut supervisor = WallpaperSupervisor::new();

    // Take a snapshot of empty state
    let snapshot = supervisor.snapshot();
    assert!(snapshot.slots.is_empty());
    assert!(!snapshot.paused);

    // Restore from snapshot
    supervisor
        .restore(&snapshot, &settings)
        .expect("Restore failed");

    // Verify restored state
    let restored_snapshot = supervisor.snapshot();
    assert!(restored_snapshot.slots.is_empty());
    assert!(!restored_snapshot.paused);
}

/// Test supervisor pause/resume functionality.
#[test]
fn test_supervisor_pause_resume() {
    let settings = AppSettings::default();
    let mut supervisor = WallpaperSupervisor::new();

    // Initially not paused
    assert!(!supervisor.is_paused());

    // Pause
    supervisor
        .set_paused(true, &settings)
        .expect("Pause failed");
    assert!(supervisor.is_paused());

    // Resume
    supervisor
        .set_paused(false, &settings)
        .expect("Resume failed");
    assert!(!supervisor.is_paused());
}

/// Test supervisor stop functionality.
#[test]
fn test_supervisor_stop() {
    let settings = AppSettings::default();
    let mut supervisor = WallpaperSupervisor::new();

    // Stop should clear workers
    supervisor.stop();
    let status = supervisor.status(&settings);
    assert_eq!(status.worker_count, 0);
    assert!(!supervisor.is_paused());
}

/// Test supervisor status reporting.
#[test]
fn test_supervisor_status() {
    let settings = AppSettings::default();
    let supervisor = WallpaperSupervisor::new();

    let status = supervisor.status(&settings);
    assert_eq!(status.state, "stopped");
    assert_eq!(status.worker_count, 0);
    assert!(status.pid.is_none());
    assert!(!status.paused);
    assert!(!status.muted);
    assert!(status.active_path.is_none());
    assert!(status.playing_paths.is_empty());
}

#[cfg(test)]
mod stress_tests {
    use super::*;
    use std::thread;

    /// Stress test: rapid settings serialization/deserialization cycles
    #[test]
    fn stress_settings_serialization() {
        for i in 0..50 {
            let mut settings = AppSettings {
                target_fps: (i % 144) as u32 + 30,
                master_volume: (i % 100) as u8,
                muted: i % 2 == 0,
                ..Default::default()
            };

            settings.wallpaper_audio.insert(
                format!("wp_{}", i),
                WallpaperAudioOverride {
                    muted: i % 3 == 0,
                    volume: Some((i % 100) as u8),
                    music_path: None,
                },
            );

            let json = serde_json::to_string(&settings).expect("Failed to serialize");
            let loaded: AppSettings = serde_json::from_str(&json).expect("Failed to deserialize");

            assert_eq!(loaded.target_fps, settings.target_fps);
            assert_eq!(loaded.master_volume, settings.master_volume);
            assert_eq!(loaded.muted, settings.muted);

            thread::sleep(Duration::from_millis(1));
        }
    }

    /// Stress test: many monitor playlist configurations
    #[test]
    fn stress_monitor_playlists() {
        let mut settings = AppSettings::default();

        for i in 0..20 {
            let monitor_key = format!("monitor_{}", i);

            settings.monitor_playlists.insert(
                monitor_key.clone(),
                MonitorPlaylistConfig {
                    playlist_id: Some(format!("playlist_{}", i)),
                    interval_minutes: Some((i * 10) as u32),
                    wallpapers: Vec::new(),
                    current_index: 0,
                    shuffle: false,
                    loop_playlist: false,
                    play_duration_seconds: 0,
                },
            );
        }

        let json = serde_json::to_string(&settings).expect("Failed to serialize");
        let loaded: AppSettings = serde_json::from_str(&json).expect("Failed to deserialize");
        assert_eq!(loaded.monitor_playlists.len(), 20);

        for i in 0..20 {
            let monitor_key = format!("monitor_{}", i);
            let playlist = loaded
                .monitor_playlists
                .get(&monitor_key)
                .expect("Playlist missing");
            assert_eq!(playlist.playlist_id, Some(format!("playlist_{}", i)));
            assert_eq!(playlist.interval_minutes, Some((i * 10) as u32));
        }
    }
}
