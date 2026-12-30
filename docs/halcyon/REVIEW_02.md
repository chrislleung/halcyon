# Independent Phase 02 review (2026-12-28)

**Hold merge.** Reviewed the uncommitted Windows development path over f06192b, including inherited foundation changes and untracked sources. The roadmap requires real power transitions and control-only suspension. Both remain BLOCKED for a full desktop by B02/B10. The [manual protocol](MANUAL_TESTING.md) requires a disposable interactive session. The shared desktop already has a manager. No installer, live profile, private game, credential or network fixture was required for these checks.

## Findings in severity order

1. **High, open B19/B21.** The renderer job test exercises an owned descendant and a surviving unrelated process. It cannot certify complete Exit. The early child race in youtube.rs was corrected in R7. A crash before assignment could leave a suspended root. Do not kill by name or PID search. WebView, shell and blocking provider callbacks can outlast cancellation. A bounded wait limits caller delay. It does not prove a blocked thread exited. The restore regression uses a missing binary and paused slot. Partial multi-monitor initialization and actual desktop restoration remain unproven.
2. **High, corrected in components B22/B23/B25.** The tray previously passed Energy Saver only to worker state. Route saver into policy independently, support both saver notifications and validate the broadcast DWORD using a checked local copy before use. Preserve pressure gates and unaffected dwell on unrelated configuration edits. Track retiring GPU and stream reader handles. Session-owned preview work replaces detached per-request work, with cancellation and bounded admission. Use gated child creation for managed thumbnails and captures and bounded termination for helper cleanup. Stress with stalled drivers and overflowing queues remains outstanding. See [Windows power notifications](https://learn.microsoft.com/en-us/windows/win32/power/power-setting-guids).
3. **Medium, open B18.** [R6](PERFORMANCE_BASELINE.md) exceeds suspended memory budget. CPU sampling lacks duration and suspended GPU counters. R4/R5 had a fixed 30 FPS argument, so their mode field could not substantiate Eco. R6 reuses production FPS selection. The final Normal request ran Eco. Trace the determining inputs before treating that as a defect. No evidence that prior raw samples were fabricated. Removed unsupported absolute memory savings from UI copy.
4. **Medium, partial B20/B24/B27.** Reject stale shortcut identifiers, surface rollback errors and queue ordered input with a bounded overflow warning. Service tray and power before pending WebView work. Loss of the notification icon, launch already locked, foreground access failure, shell recreation and keyboard-only recovery remain risks. The user-maintained game classification uses executable basenames. Same-name applications can match. No automatic game catalog, injection or anti-cheat hooks.
5. **Medium, partial B10/B28.** Settings validation and the development-only typed command boundary have automated coverage. The isolated child reloads preferences and checks that private application rules stay out of public export. No new credential store or network command endpoint identified. R7 adds a disabled fallback for unreadable performance data. Live repair is outstanding. Migration, full filesystem privacy, live WebView origin enforcement, localization, keyboard and screen reader use remain unverified. No Linux runtime, release packaging or upstream interactive parity claim.

## Acceptance

ID | Requirement | Status | Evidence and gap
---|---|---|---
R01 | Select Normal, Eco and Suspended, demonstrate different resource use and reversible short pause versus full unload | PARTIAL | Three synthetic renders and drains, live pause and Eco pending
R02 | Suspend and resume from tray and configurable global shortcuts, handle conflicts | PARTIAL | R8 registration, conflict, stale messages and retry flag. Live controls pending
R03 | Timed suspension expires once, indefinite suspension survives every automatic event until explicit resume | PARTIAL | Fake time, 100 cycles and wake replay. Real sleep pending
R04 | Apply deterministic per-application profiles and manual overrides under conflicting triggers | PARTIAL | R8 private rule and damaged extension persistence. Live foreground pending
R05 | Exercise fullscreen games and ordinary fullscreen apps on one and all monitors | NOT VERIFIED | Single and multi-monitor fullscreen exercise outstanding
R06 | Detect known windowed games conservatively and honor user-selected apps without hooks | PARTIAL | Explicit foreground game classification only. No game session
R07 | Independently cross sustained CPU and GPU thresholds and low available RAM threshold | PARTIAL | R8 disabled sampler and replayed crossings. Independent loads pending
R08 | Exercise battery operation, battery saver, energy saver and configurable low battery independently | PARTIAL | R8 full charge boundary and saver replay. Physical transitions pending
R09 | Exercise session lock and display power-off independently of topology changes | PARTIAL | R8 real WTS snapshot, synthetic changes. Live lock and panel pending
R10 | Verify configurable thresholds, dwell, hysteresis and cooldown around noisy boundaries | PARTIAL | R8 custom boundary and re-enable dwell replay. Hardware calibration pending
R11 | Full suspend unloads workers, GPU resources, overlays, integrations and services, restores taskbar and retains only justified resume mechanisms | PARTIAL | R8 synthetic teardown and R7 helper timeout. B18, B19 and B21 remain
R12 | Exit removes entire owned process tree, timers, hooks, registrations for the session and restores shell | PARTIAL | R7 immediate descendant, R3 unrelated control. Full desktop Exit pending

H02 is PARTIAL as an early budget evaluation. The reduced debug fixture failed the memory target. Full release P2 is BLOCKED. Real application, game, panel and battery exercises remain outstanding even where the corresponding policy has deterministic tests.

## Review command ledger

PowerShell at repository root. The same target directory was used across builds. Log redirection is omitted below.

~~~powershell
git status --short --branch
git log -1 --oneline
git diff --stat
git diff -- crates/desktop-host/src/tray.rs
git diff -- crates/ui/src/ipc.rs crates/ui/src/app.rs
git diff -- crates/ui/src/youtube.rs
$env:CARGO_TARGET_DIR="$PWD\target\audit00-ci"
cargo test -p frame-desktop-host --lib tray::tests::resource_notifications_and_shortcut_release -- --exact --test-threads=1
cargo fmt --all
cargo test -p frame-ui --lib
cargo xtask ci
cargo xtask ci
.\docs\halcyon\measure-02.ps1 -TargetDirectory target/audit00-ci -TestExecutable target/audit00-ci/debug/build/frame-ui/bfe964f2eb812ecd/out/frame_ui-bfe964f2eb812ecd.exe
cargo fmt --all
cargo xtask ci
node --check crates/ui/assets/app.js
git diff --check
~~~

The first CI run was sandboxed. Subsequent CI and R6 ran with native Windows access. CI includes formatting check, workspace all-target Clippy with warnings denied and cargo test --workspace. The executable hash belongs to this build. The script runs --ignored --exact supervisor::tests::control_measurement --nocapture. Local raw logs under target are machine evidence outside version control.

* Intermediate 02reviewtray.log passed one test and 02reviewui.log passed 151 with two ignored. 02reviewci.log passed 543. 02review-native.log passed 544 with three ignored. Exclude repeated nested foundation child output. Live network updater and Phase 01 measurement stayed skipped. Phase 02 measurement passed separately.
* Native registration, conflict and release are real Win32 operations. resource_notifications_and_shortcut_release injects messages for WTS, sleep, saver, display, malformed payloads and hotkeys. unload_drains_owned_tree_only exercises an actual private job. The foundation child exercises isolated persistence. control_measurement runs a synthetic renderer. No physical power or live menu event is implied.
* Deterministic or simulated regressions include competing, pressure, sleep_is_not_pressure_dwell, battery_display_and_manual_replay, command_validation_and_reconfiguration, reconfigure_preserves_pressure_and_dwell, energy_saver_survives_timer_and_is_independent_of_battery, retiring_query_remains_owned_until_completion, cancelled_thumbnail_skips_valid_input, eco_preserves_preferences_and_respects_lower_caps and failed_restore_is_reclaimable_and_retryable. See [verification history](VERIFICATION_REPORT.md).

Final 02review-final.log after bounded input queuing passed 544 with three ignored. The burst test verifies capacity and overflow reset using synthetic messages. JavaScript syntax and Git whitespace checks passed. Git diff excludes untracked files.

## R7 follow-up (2026-12-29)

**Hold merge.** Native CI passed 548 tests with three ignored. [R7 evidence](VERIFICATION_REPORT.md) covers B19 launch containment and B28 degraded startup. The remaining grades above stand. Windows builds now rely on Rust 1.100 or newer for ChildExt. See [the decision](adr/0003-orchestration.md).

~~~powershell
$env:CARGO_TARGET_DIR="$PWD\target\audit00-ci"
cargo fmt --all
cargo test -p frame-ui --lib supervisor::tests::contained_helper -- --test-threads=1
cargo fmt --all
cargo test -p frame-ui --lib youtube::tests::isolated_external_helper_capture_and_timeout -- --exact --nocapture
cargo test -p frame-ui --lib youtube::tests::isolated_external_helper_capture_and_timeout -- --exact --nocapture
cargo xtask ci
node --check crates/ui/assets/app.js
cargo xtask ci
git diff --check
~~~

## R8 independent audit (2026-12-29)

**Hold merge.** Reviewed the tracked diff and untracked policy, lifecycle, orchestration and fixture sources against the R rows above. The profile-only Windows command path remains gated. The module trait covers enablement and shutdown of optional resources. Pause, Eco and restoration are separate manager and supervisor paths. Factory tests cannot establish independent live recovery. No additional credential persistence, game injection or remote command endpoint identified. This review found no evidence of fabricated readings. R6 lacks the trigger trace needed to explain its last mode. R8 records non-identifying decision inputs in the fixture. Numeric labels and native form validation are inspectable. Screen reader behavior and accessible tray recovery require the disposable desktop.

* **High** B19/B21 still prevent full lifecycle sign-off. Blocking shell, driver and WebView calls, the external process create-to-assign interval and partial multi-display restoration remain open. Task ownership does not establish a hard completion deadline. Reader joins can still depend on pipe closure. B29/B32 previously allowed unlocked startup assumptions and a lost tray recovery wake. R8 adds WTS initial state and recovery scheduling. Snapshot failure and real shell loss still need live checks.
* **Medium** B30/B31 corrected stale pressure after disabling controls, unnecessary CPU and RAM acquisition, avoidable window sampling and unreachable DC cooldown. B28 now has a disk preservation test. B18 remains a failed component memory budget. R8 did not establish release performance.
* **Lower** The custom duration field now requires input. Live accessibility, localization of Phase 02 controls and unavailable desktop cases remain outstanding.

Exact test and measurement commands from the repository root, omitting log redirections and repeated whitespace checks.

~~~powershell
git status --short --branch
git log -1 --oneline
git diff --stat
git diff -- crates/desktop-host/src/pause.rs
git diff -- crates/ui/src/ipc.rs
$env:CARGO_TARGET_DIR="$PWD\target\audit00-ci"
cargo fmt --all
cargo test -p frame-desktop-host --lib tray::tests:: -- --test-threads=1 --nocapture
cargo fmt --all
git diff --check
node --check crates/ui/assets/app.js
cargo xtask ci
.\docs\halcyon\measure-02.ps1 -TargetDirectory target/audit00-ci -TestExecutable target/audit00-ci/debug/build/frame-ui/bfe964f2eb812ecd/out/frame_ui-bfe964f2eb812ecd.exe -ObserveGpu
.\docs\halcyon\measure-02.ps1 -TargetDirectory target/audit00-ci -TestExecutable target/audit00-ci/debug/build/frame-ui/bfe964f2eb812ecd/out/frame_ui-bfe964f2eb812ecd.exe
~~~

New tests are session_snapshot_and_recovery_deadline, disabled_inputs_clear_stale_results_and_skip_query, disabling_pressure_discards_old_dwell_and_active_limits and custom_margins_and_zero_delay_are_reachable. Extended resource_notifications_and_shortcut_release and the isolated foundation child. [Results](VERIFICATION_REPORT.md) and [conditions](PERFORMANCE_BASELINE.md). All grades remain as tabulated. R05 is NOT VERIFIED and the full desktop gate is BLOCKED. The existing frame-ui process was observed in the shared session. No installer or interactive manager launch.
