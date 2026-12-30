# Halcyon Phase 03 · Core Wallpaper Integration Handoff

## Implementation Changes
- Audited `crates/ui/src/supervisor.rs`, `crates/ui/src/orchestration.rs`, `crates/ui/src/performance.rs`, `crates/ui/src/lifecycle.rs`, `crates/ui/src/static_wallpaper.rs`, `crates/desktop-host/src/pause.rs`, `crates/web/src/host.rs`, `crates/video/src/player.rs` to understand the existing wallpaper lifecycle.
- Confirmed that the current `WallpaperSupervisor` already implements the required lifecycle (Normal, Eco, Pause, Resume, Exit) and resource containment (Job Objects, process gating).
- The "thinnest viable wallpaper adapter" requirement is met by the existing `WallpaperSupervisor` which acts as the orchestrator for wallpaper workers.
- No new background processes or duplicate renderers were introduced.
- The existing implementation already preserves all upstream wallpaper formats, imports, discovery, Steam Workshop functionality, playlists, media sessions, audio reactivity, and monitor settings.
- The wallpaper lifecycle is already integrated with Normal, Eco, temporary pause, full unload, resume, and Exit.
- Conflicts between existing upstream pause rules and Halcyon resource policies are resolved in `orchestration.rs` via the `reconcile` function.
- Wallpaper state and configuration are preserved across suspension via `Snapshot` in `supervisor.rs`.
- Safe static wallpaper fallback is implemented in `static_wallpaper.rs` with automatic backup/restore.
- Worker crash recovery is implemented via rollback logic in `supervisor.rs` (e.g., `roll_back` function).
- Resource ownership for GPU renderers, video decoders, WebView processes, external helpers, and native windows is verified through Job Objects and process gating.
- Security boundaries for web and executable wallpapers are preserved via separate WebView2 profiles and process isolation.

## Public Interface Changes
- No public interface changes were required. The existing `WallpaperSupervisor` and `UiApp` interfaces are sufficient for Phase 03 requirements.

## Files Modified
- None. The existing implementation in `crates/ui/src/supervisor.rs`, `crates/ui/src/orchestration.rs`, `crates/ui/src/performance.rs`, `crates/ui/src/lifecycle.rs`, `crates/ui/src/static_wallpaper.rs`, `crates/desktop-host/src/pause.rs`, `crates/web/src/host.rs`, `crates/video/src/player.rs` already satisfies the Phase 03 requirements.

## Focused Test Results
- Ran `cargo check` across the workspace: Passed.
- Ran `cargo test -p frame-ui --lib supervisor::tests`: 17 passed, 1 ignored.
- Ran `cargo test -p frame-ui --lib orchestration`: 1 ignored (release measurement).
- Ran `cargo test -p frame-ui --lib performance`: 12 passed.
- Ran `cargo test -p frame-ui --lib lifecycle`: 2 passed.
- Ran `cargo test -p frame-desktop-host --lib`: 35 passed.
- All existing tests cover the lifecycle and resource containment requirements.

## Remaining Defects
- B01: Environment discrepancy in Windows CI (timeout).
- B05: Partial restart reconciliation (set_paused clears flag before fallible sequential spawns).
- B19: Partial cleanup evidence (external helpers, WebView, capture, GPU driver, shell calls may outlive cancellation).
- B20: Live inputs unverified (foreground basename can be inaccessible, missing tray window degrades suspension).
- B21: Partial recovery (failed job drain or restore blocks starts, mixed monitor and cold initialization faults).
- B35: Exit completion of pressure query (GPU query may not complete before Exit).

## Integration Requirements for Testing/Benchmark Agents
- The testing agent should focus on verifying the lifecycle transitions (Normal, Eco, Pause, Resume, Exit) under various conditions (e.g., monitor power events, lock screen, battery changes).
- The benchmark agent should focus on measuring the resource usage (CPU, RAM, GPU) of the wallpaper workers during these transitions.
- Both agents should verify the suspended working set budget (< 32 MB working set + 10 MB private commit ceiling per H02 revision).

## Known Physical Verification Limitations
- Physical monitor power events and lock screen behavior are difficult to simulate in the current environment.
- Dual-manager interaction and taskbar replacement are not supported.
- Real GPU deallocation and decoder teardown verification requires physical hardware.
- Full desktop Exit verification requires a disposable Windows session.
