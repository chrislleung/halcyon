#![cfg(windows)]

use std::io::Write;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};

#[test]
fn relay_waits_for_assignment_and_forwards_offline_output() {
    let dir = std::env::temp_dir().join(format!("relay-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let marker = dir.join("started");
    let start = || {
        Command::new(env!("CARGO_BIN_EXE_halcyon-worker"))
            .args(["managed-ytdlp", "--exact", "offline_tool", "--nocapture"])
            .env("HALCYON_MANAGED", "helper")
            .env("FRAME_YTDLP_PATH", std::env::current_exe().unwrap())
            .env("RELAY_TEST_MARKER", &marker)
            .env("APPDATA", &dir)
            .env("LOCALAPPDATA", &dir)
            .env("HALCYON_PROFILE", "relay")
            .creation_flags(0x0800_0000)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap()
    };
    let mut child = start();
    // Parent death closes the only writer prior to job assignment.
    drop(child.stdin.take());
    assert!(!child.wait().unwrap().success());
    assert!(!marker.exists());
    let mut child = start();
    child.stdin.take().unwrap().write_all(&[1]).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("relay-output"));
    assert_eq!(std::fs::read(&marker).unwrap(), b"ok");
    std::fs::remove_file(marker).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn offline_tool() {
    if let Some(path) = std::env::var_os("RELAY_TEST_MARKER") {
        assert!(std::env::var_os("HALCYON_MANAGED").is_none());
        let mut file = std::fs::File::create_new(path).unwrap();
        file.write_all(b"ok").unwrap();
        println!("relay-output");
    }
}
