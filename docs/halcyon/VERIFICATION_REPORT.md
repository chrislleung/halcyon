# Phase 00 verification · 2026-12-27

See [PowerShell command ledger](COMMANDS.md), [pinned source](UPSTREAM_STRATEGY.md), [performance evidence](PERFORMANCE_BASELINE.md) and [open items](DEFECT_REGISTER.md). No functional source changes. Original checkout clean, v3.5.0 f06192b2e2bab2151b9cd30eada92bef61f6a443. Stable rustc 1.101.0 (4fe83d837), Cargo 1.101.0 (6b5fa4792), LLVM 23.1.8, x86_64-pc-windows-msvc. Toolchain file floats stable. Cargo.lock SHA-256 00060034BEC63D64B0CF3A5B19D413F502E6F19A1568218B91BEAB0378477A75.

Run | Outcome | Local ignored log under target/
---|---|---
V1 README release build | Passed, optimized in 3m 53s | audit00-build.log
V2 sandbox cargo xtask ci | Formatting and strict Clippy passed. Tests stopped after audio 34 passed and desktop host 32 passed, 1 failed. Exit 1. | audit00-ci.log
V3 sandbox workspace --no-fail-fast | 519 passed, 1 failed, 1 ignored. Exit 101. Same host timeout. | audit00-tests.log
V4 native isolated host test then full native cargo xtask ci | Exact single-threaded test passed in 0.15 s. Full formatting, strict Clippy and workspace tests passed with 520 passed, zero failed, one ignored. | audit00-native.log for full run
V5 locked static CRT release build | Passed in 3m 34s using Windows release flags | audit00-static-build.log
P1 native synthetic renderer | Worker reported clean stop. See sample table and caveats. | audit00-color.log and audit00-color.err

V1 SHA-256 frame-ui.exe 2BDE185D2CFE8166DC69C179D49C7B1B8876A07FBBDF18A63E41CFE5269CE792 and frame-tools.exe A692537D80E626C570A1519B2773CD9849A9A220968751538583F0CDC29CFB66. Existing target/release/frame-ui.exe ED50A8A0CA09952BB900EDD32752346DF9002B86A7F3D963F28C93B2B790EDBA excluded.

V4 nonempty test counts in execution order were 34, 33, 25, 151, 58, 34, 24, 138, 13 and 10. The ignored test was updater::tests::live_updater_downloads_and_verifies_latest_release_msi. No live download requested. Linux-specific integration binaries and empty doc-test targets provide no Windows feature coverage. Workspace tests include synthetic and placeholder cases. The desktop failure was host::tests::a_window_lost_with_its_desktop_is_made_again_in_the_next_one at crates/desktop-host/src/host.rs:778 waiting for a synthetic window to disappear. The native pass does not identify cause.

Not executed here are real manager lifecycle, personal desktop and fixture tests, Windows WiX installer/test-update.ps1, release staging, Linux container and desktop jobs, provider consent and future feature tests. Existing host and shared installer identities make live install tests inappropriate. No packaging or distribution claim. CIM required access outside the sandbox. Initial PowerShell quoting, glob and range errors in exploratory reads were followed by targeted reads. Only explicit Cargo outcomes above count as build evidence.

Root AGENTS.md exists locally but upstream .gitignore line 36 excludes it. [Tracked-candidate copy](SESSION_INSTRUCTIONS.md) preserves the text for review. Keep both synchronized until an authorized tracking decision. No staging, ignore edits, commits or pushes.

## Phase 01 · 2026-12-27

Branch phase/01-foundation began at f06192b2e2bab2151b9cd30eada92bef61f6a443 matching local upstream/main, with only the untracked docs/halcyon tree. No fetch performed. Same lockfile hash as V1. See [commands](COMMANDS.md), [sample](PERFORMANCE_BASELINE.md), [implementation](PHASE_01.md) and [decisions](adr/0002-development-profiles.md).

ID | Result | Evidence
---|---|---
I1 | Passed, native isolated processes | tests/foundation.rs used temporary APPDATA and LOCALAPPDATA, named Win32 objects and a real file lock. A different profile left activation clear. A duplicate signaled the primary. Release allowed reacquisition. The manager rejected config, installer and probe flags and exported preferences without opening a window. Frame sentinel survived.
I2 | Passed, disposable files | profile::tests::migration_recovery_and_isolation verified two-way Frame/profile write isolation, explicit preferences migration, denied paths and IDs, bounds, secret exclusion, persisted enablement, schema 0, unknown fields, incompatible versions, wrong identity, invalid types, interrupted stage, failed commit preparation, quarantine, missing primary and backup recovery. Synthetic files, no power interruption.
I3 | Passed, contract and unit tests | Independent resource slots, failed start, repeated enable, disable, shutdown and reference release used a test service. Existing native global hotkey tests also passed. IPC tests exercised exact source, lookalike and wallpaper origins, size, typed command and identity policy. A mocked Node DOM confirmed the development toggle sends the typed command, hides startup and update controls and leaves the Frame form unchanged. No live WebView dispatch.
I4 | Passed, built executables | halcyon-dev imported a disposable preferences file. halcyon-worker show-config returned target_fps 43. Both report Halcyon Development and distinct original filenames. Frame binaries retain their resource identity. Synthetic run-color stopped cleanly. See target/p01-38188.
V6 | Failed then corrected | target/p01-ci.log failed strict Clippy on nested IPC guards. After correction target/p01-ci2.log passed formatting and lint then hit B01 after audio 34 and desktop-host 32 passes, one failure.
V7 | Passed native | target/p01-native.log, p01-final.log, p01-verified.log and p01-recheck.log passed cargo xtask ci. Final suite totals 525 passed, zero failed, two ignored, excluding nested helper test output. Counts 34, 33, 25, 151, 59, 34, 24, 140, 2, 13 and 10. Integrated opt-in measurement ran separately. Live updater intentionally skipped. Locked debug builds, cargo check and node syntax check passed.

Unexecuted are simultaneous live managers, graphical settings, registry sentinel and traffic capture, real wallpaper formats and handoff, full profile removal, controlled manager startup and idle, release and Linux builds, packaging and installer. No disposable desktop account was available. Synthetic and contract evidence cannot close these gates. No Phase 02 work.


## Independent Phase 01 review · 2026-12-27

[Review and gate](REVIEW_01.md) · [commands](COMMANDS.md) · [performance](PERFORMANCE_BASELINE.md)

ID | Observed result
---|---
V8 | Initial sandbox cargo xtask ci passed format and strict Clippy, then failed the five-second synthetic window test after 34 audio and 32 desktop-host passes. See target/review01-ci.log.
V9 | Final native offline cargo xtask ci passed format, strict Clippy and workspace tests. target/review01-native.log has 530 passes, 0 failures and 2 ignored across top-level harnesses. Counts 34, 33, 25, 151, 61, 34, 24, 143, 2, 13 and 10. Three child summaries excluded. The child helper itself returns immediately when invoked without its test environment. Benchmark executed separately. Live updater skipped. Locked debug build, PE identity check, node syntax and git diff whitespace checks passed.
V10 | Same desktop-host test binary SHA-256 C56798A297C3C2747DFA435FA025F71EF098E8E3D5DE8AB7C08E31BDF453A284 passed the exact test serially in sandbox 1.13 s and natively 0.24 s. Sandbox full serial 33/33 in 8.99 s. Sandbox default parallel 32/33 in 5.13 s. Native full CI 33/33 in 2.20 s. See target/review01-serial.log and review01-parallel.log. Scheduling correlates with the failure. Cause unresolved.
I5 | Native tests module_releases_native_window_and_shortcut and closing_job_stops_assigned_process observed real Windows resources. Releasing a module destroyed its HWND and allowed competing registration after disable and shutdown. Dropping a job terminated the owned loopback ping fixture within the bounded wait. No actual renderer descendants in that test.
I6 | Disposable isolated_processes exercised file lock, duplicate signaling and busy export without GUI activation. Executable checks under target/p01-18392 read 89 FPS using Frame and exported 43 from development with unchanged Frame file hash. target/review-52368 reproduced BOM import failure and synthetic diagnostic exposure before the fixes. target/review-44708 checked refusal without echo or mutation and a BOM-prefixed valid profile with private proxy excluded from output. Profile tests covered oversized input, backup selection, future-version preservation and invalid proxy authorities.
I7 | Typed IPC tests include installer denial. Oversized worker line test resynchronized at newline. No WebView interaction, remote traffic inspection or real tray failure injection. Synthetic worker and paired measurements recorded separately.

## Phase 02 · 2026-12-28

ID | Result | Scope
---|---|---
R1 | Passed native Windows | cargo xtask ci, target/02final.log, formatting, strict workspace Clippy and 539 passed, 3 ignored excluding nested process output. node --check crates/ui/assets/app.js and git diff --check passed. Ignored live updater stayed offline, Phase 01 measure skipped, Phase 02 measure run separately.
R2 | Passed deterministic and mocked | performance::tests covers application precedence, invalid config, missing GPU samples, DC, low charge, competing holds, noisy CPU/GPU/RAM, 100 timer and panel cycles. lifecycle tests include factory failure and blocked task revocation. No real power transition.
R3 | Passed Windows components | resource_notifications_and_shortcut_release registers a real chord, rejects a second owner and reacquires after destruction. Lock, unlock, sleep, resume and shortcut messages are synthetic. unload_drains_owned_tree_only verifies two active job members, root signal and unrelated control survival. The first test relied on immediate try_wait and failed. Production now checks both job accounting and bounded root waits. The control child from that failed run was time-limited.
R4 | Passed synthetic execution, memory target missed | target/p02-17888, actual Windows worker and GPU, two stop cycles, 32.88 s. See [raw result summary](PERFORMANCE_BASELINE.md). No per-process suspended GPU claim.

Earlier sandbox CI passed once, then B01 recurred in target/02ci2.log. The first native pass attempt rejected manual_inspect, corrected. Native2 passed. Overlapping rebuilds caused sharing violation 32 during native3, so that run is incomplete. Native4 completed the full suite. The final native rerun additionally passed sleep_is_not_pressure_dwell and failed_restore_is_reclaimable_and_retryable. The latter uses a missing binary and then rebuilds a paused slot. It does not establish live recovery after a partial multi-display launch. No timeout relaxation. Live WebView interaction, real game, screen lock and sleep, power, release P2 and Linux remain unexecuted. [Acceptance runbook](PHASE_02.md).

R5 passed the isolated synthetic measurement on the final build using measure-02.ps1. Two clean worker exits in 29.57 seconds. [Repeat data](PERFORMANCE_BASELINE.md) again missed the memory target.

## Independent Phase 02 review (2026-12-28)

[Review, grades and commands](REVIEW_02.md). Native Windows CI passed before and after the tray queue change. Final target/02review-final.log contains 544 passed and three ignored, excluding three repeated nested child results. The registration test now injects nine shortcut messages, checks eight retained and overflow, then checks reset. Real keyboard dispatch remains pending. JavaScript syntax and git diff whitespace checks passed. Untracked sources were included in the workspace build.

R6 passed separately before the queue change. [Component measurements](PERFORMANCE_BASELINE.md) show three clean worker stops, one Normal and two effective Eco runs. R4/R5 passed a fixed 30 FPS to the renderer regardless of policy. Do not use them as Eco evidence. R6 misses the working set target. No complete Exit, physical trigger, suspended GPU or accessibility certification. B18-B28 track follow-up.

## R7 Phase 02 follow-up (2026-12-29)

Native cargo xtask ci passed with 548 tests and three ignored, excluding nested foundation child output. See target/02containment-final.log. The initial run stopped in Clippy because the safety comment preceded the assertion macro instead of the unsafe expression. Corrected in place. JavaScript syntax and tracked whitespace checks passed.

* target/02contained.log passed both contained_helper tests on Windows. A suspended root was cancelled before resume. A separate cmd.exe immediately ran a loopback ping, verified two active job members, drained to zero and confirmed root signal.
* The first capture test failed to remove a nonempty profile directory. Corrected teardown and removed both empty directories left by that attempt. target/02helper2.log passed an isolated development child using the production command capture path, expected stdout and timeout with inherited pipes. No public network, real download or third-party executable tested.
* invalid_extension_preserves_data_and_disables_modules passed for absent, invalid, unknown, null and older configuration values in memory. No live repair or on-disk malformed extension test. R11 and R12 remain PARTIAL pending B19 inventory and desktop evidence. No change to the R6 suspended budget result.

## R8 independent verification (2026-12-29)

Native Windows target/02r8tray.log passed six tray tests including a successful current-session WTS query. R8 did not physically lock the session. The registration-loss case alters an internal availability flag. Native target/02r8ci.log passed formatting, strict Clippy and 552 workspace tests with three ignored excluding nested fixture output. The same count method yields 548 for target/02containment-final.log. The network updater and Phase 01 microbenchmark remained skipped. Phase 02 control_measurement runs separately. See [audit](REVIEW_02.md) for commands and [performance](PERFORMANCE_BASELINE.md) for measurement scope.

The isolated foundation process saved an invalid performance field, reopened the profile, changed an unrelated setting and confirmed preservation and export exclusion before saving valid preferences. No live repair claim. New tests cover disabled input sampling, discarded dwell on re-enable, zero delays, custom boundaries and full charge recovery. Upstream desktop host, renderer, worker, UI, scene, video, audio and web regressions ran in the workspace suite. Linux execution, installed manager, keyboard and screen reader workflows remain outstanding.

R8a and R8b passed the ignored synthetic worker fixture separately with three clean stops each. R8a returned no matching GPU instance in nine suspended observations. R8b used uninterrupted process sampling. Its 21.55 MB suspended peak exceeds budget. The short zero-delta CPU readings are inconclusive for product acceptance. Node syntax and tracked Git whitespace checks passed. The review and trace tables each contain twelve R IDs with the same grades.

## R9 · Windows Phase 02 remediation · 2026-12-29

**Hold merge.** Native Windows on D:, branch phase/02-resource-orchestrator at f06192b with inherited noncommitted work. [Commands](COMMANDS.md), [timings](PERFORMANCE_BASELINE.md), [remaining checks](MANUAL_TESTING.md). The historical R8 process conflict was absent when queried natively. The shared session still excludes disruptive desktop tests.

Native `target/r9-verified-ci.log` passed format, strict all-target workspace Clippy and **556 tests, zero failures, four ignored** excluding three nested filtered summaries. R8 and relocation recorded 552/0/3. Two new UI tests and two relay test entries account for the increase. One relay entry serves as the child fixture. The new opt-in release driver was executed separately. Legacy control_measurement, foundation measure and live updater stayed skipped. Node syntax and Git diff whitespace passed. No installer, production data, live downloader, app wallpaper, private game, Linux execution or physical power actions.

Focused regressions in CI include stalled_preview_bounds_admission_and_releases_queue, partial_layout_failure_drains_before_retry_on_remaining_display, relay_waits_for_assignment_and_forwards_offline_output, session_snapshot_and_recovery_deadline, bom_and_missing_primary_preserve_versions_and_preferences, the helper cancellation, immediate descendant, isolated capture/timeout, retiring PDH and unrelated process controls. The stalled callback is a channel barrier. The two-display test preserves one running surrogate, fails the second executable three times, unloads each time and replays a paused snapshot after removal. It does not exercise display hardware. Shell retry forces the registration flag false with the real icon present. Existing tests cover ordered bounded controls, denied shortcut conflict, policy replay, worker failure rollback and malformed extension preservation. An interrupted write stages invalid bytes before the next successful import.

The isolated release relay test `target/p02-c164f05fd95d48e0/relay.jsonl` exited three mock owners before assignment and three after gate release. The first group had no external payload. The second confirmed inherited membership with IsProcessInJob and received output from a local Python stand-in. Zero observed survivors in six trials, 8.6-11.2 ms from triggering owner exit through observed cleanup. The old suspended helper tests remain test-only. The actual manager crashing inside a native callback, a real downloader and all decoder trees remain unverified.

Initial setup failures were corrected. A wrong bin name, an overlapping edit during compilation, a missing test Path import, the old deps layout assumption and missing psutil imports under redirected APPDATA for both the relay child and the final observer launch interrupted early attempts. Cargo 1.101 reports release/build/frame-ui/<hash>/out here. Only completed runs count. No old repository data was needed.

### Acceptance matrix

ID | R9 grade | Evidence and remaining demonstration
---|---|---
R01 | Partial | Matched synthetic real GPU submissions and unload. Check actual animated projects, pause and restoration
R02 | Partial | Native chord conflict, tray re-add and stale input. Exercise physical keys and shell restart
R03 | Partial | Repeated indefinite holds with explicit base change and fake deadlines. Real expiry over sleep outstanding
R04 | Partial | Saved settings and policy replay. Foreground conflict matrix outstanding
R05 | Unverified | Physical fullscreen on one and multiple displays outstanding
R06 | Partial | Explicit games only. Windowed game outstanding
R07 | Partial | PDH observations and boundary tests. Independent pressure loads outstanding
R08 | Partial | Saver and battery replay. Physical AC and saver outstanding
R09 | Partial | Native WTS snapshot. Actual locked start, panel-off and unlock outstanding
R10 | Partial | Boundary, re-enable and hysteresis regression. Hardware calibration outstanding
R11 | Partial | Two runs of 100 synthetic job drains, preview admission and retired sampler tests. Full WebView, external codecs and GPU deallocation outstanding
R12 | Partial | Isolated timed Exit, crash fixture and unrelated process control. Full desktop Exit outstanding
H02 | Failed memory, incomplete GPU | Original budget retained. See R9 baseline
H03/H04 | Incomplete | No Island, paired game or end-to-end desktop startup claim

### Files touched in this pass

* crates/desktop-host/src/tray.rs, crates/render/src/animated_color.rs, crates/scene/src/profile.rs
* crates/tools/src/main.rs, crates/tools/tests/managed_helper.rs
* crates/ui/src/app.rs, archive.rs, orchestration.rs, performance/native.rs, static_wallpaper.rs, supervisor.rs and youtube.rs in that directory
* docs/halcyon/COMMANDS.md, DEFECT_REGISTER.md, MANUAL_TESTING.md, PERFORMANCE_BASELINE.md, PERFORMANCE_BUDGET.md, PHASE_02.md, PROGRESS.md, REQUIREMENTS_TRACEABILITY.md, VERIFICATION_REPORT.md and adr/0003-orchestration.md
* docs/halcyon/check-relay.py, measure-release.py and summarize-release.py

Ignored local results remain under target. The historical independent review and relocation records remain intact.

### Process creation inventory

Path | Development ownership and limits
---|---
ui/supervisor, tools/main | Sibling wallpaper roots wait for the byte. One private job covers active and retiring renderers. Grace period and job termination precede replacement. Reader completion remains a separate condition
ui/protocol, ui/static_wallpaper, ui/archive | Preview and capture roots use short-lived jobs and gated workers. Archive import now uses this path for Live2D. Check actual slow devices and callback cancellation
ui/youtube, tools/main, tools/stream | Manager probes and downloads use a gated root, with external executable creation inside the job. Worker-launched probes, encoders and streams inherit containment. Verify actual optional binaries separately
desktop-host/app_embed, tools/still_picture, video | Worker subtrees inherit the worker job on Windows. In-process media and native decoders end with the worker. External application and vendor media workflows remain excluded from these trials
ui/app, web/host, web/media_host | Worker web children inherit the worker job if created directly. Manager WebView2 lifetime depends on the browser session and runtime, which can use brokered processes. A PID snapshot alone cannot prove release. No browser opened in these trials
ui/icons | Independent icon guard deliberately observes manager death and must restore icons before exiting. Normal show releases it. Not exercised against the shared shell
ui/app, update_helper, updater | User Explorer actions transfer to the shell. Never target Explorer or an unrelated process for job teardown. Development autostart reconciliation and online updater launch are disabled. Installation and legacy update paths were not run
ui/performance/native, lifecycle, tray | GPU pressure and other tracked tasks are threads. WTS, power, tray, shortcut, activation and deadline resources are controls. Manual suspension disconnects sampling. Automatic pressure recovery needs a sampler. No standalone telemetry service

The final native `target/r9-drain-ci.log` confirmed the same 556/0/4 count after the Exit join. The stalled query test holds a synthetic callback through the 250 ms timeout, checks continued ownership and releases it before a successful join. The final change is restricted to development manager Exit after normal worker teardown. The release library driver exercises the earlier manager core, which bypasses the standalone event-loop Exit sequence. Its results cannot verify that join.

All five post-join [standalone runs](PERFORMANCE_BASELINE.md) recorded sampler completion within four milliseconds of the event loop ending. The final release build succeeded in target/r9-drain-build.log. Redirected APPDATA hid the observer's per-user psutil installation in that shell. The observer was rerun separately with disposable child roots as documented. Both 100-cycle stress runs, the matched trial and all ten instrumented standalone runs produced local raw.jsonl and cycles.csv. The earlier eight-second manager smoke at target/r9-9ad61c35-84ae-43b4-ac1d-b07f7c1c09af/manager.txt was a separate launch check.
