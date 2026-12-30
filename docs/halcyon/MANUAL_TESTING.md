# Test protocols

These are planned procedures unless [verification](VERIFICATION_REPORT.md) records execution. Run live tests in [isolation](SECURITY_MODEL.md). Use approved fixtures and upstream [manual tests](../MANUAL_TESTS.md) plus [Linux tests](../linux/MANUAL_TESTS.md). Record commit, hardware, profile, inputs, expected and observed state, logs, screenshots with consent, cleanup and defect ID for every trace row and variant.

Code | Exercise | Pass evidence
---|---|---
V | Compare Git tree, metadata and release workflows, run locked builds, cargo xtask ci and applicable Linux jobs. Rehearse interface upgrade and downgrade. | No unexplained diff or failed target. Compare worker flags, settings and manager behavior.
I | Seed separate fake upstream and development roots, Run values and singletons. Launch both, duplicate and restart. Toggle each module, interrupt migration, load newer schema and corrupt primary. | Only matching instance activates, no fallback writes, backup recovers, unknown fields preserved, registrations untouched
W | Import permitted local projects and opt-in Workshop fixtures. Apply every W row, alter settings, use playlist shortcuts, switch during load and fail replacement. Test audio ownership, DLL fallback, Show Desktop, Explorer restart, monitor removal and repeated pauses. | Compare screenshots, audio, settings, child tree and first-frame events with pinned upstream. No loss, duplicate sound or orphan.
R | Replay each trigger alone and in conflict, boundary jitter and stale samples with fake clock. Repeat on hardware with lock, sleep, unplug and real games. Suspend indefinitely, clear triggers and advance time, explicitly resume. Test timed expiry during sleep, repeated Exit and spawn failure. | Deterministic reasons, no flapping, no automatic escape from indefinite hold. Confirm GPU, timers, processes and shell via P2.
U | Exercise each style, theme, widget and interaction at 100/150/200% DPI, keyboard and screen reader, reduced motion, RTL and high contrast. Disconnect, reorder, reconnect and restart. | Reachable controls, no unintended focus theft or off-screen state, correct independent layouts, no idle drawing
M | Compare sensors against reference tools under load, test unsupported device, track change, permission denial and hot removal. | Accurate timestamps, no invented zeros, bounded updates, explicit fallback
L | Offline restart, DST and sleep transitions, timer cancellation, calculator errors, duplicate drops, moved files and ambiguous launch results | Correct persistence, no silent execution, loss or source mutation
S | Inspect traffic on clean start and controls disabled. Deny and revoke each permission. Try malformed imports, excluded content and stale IPC. Inspect local logs, exports, backups and deletion. | No unsolicited traffic, secrets or unauthorized actions. Accessible recovery and verified purge.
K | Test default shell, optional modes, user edits, secondary taskbar, crash, Explorer restart, suspend and uninstall | Native controls remain reachable, original owned state restored, unsupported features visibly unavailable
E | Test opt-in, browser cancel, wrong state, revoked grant, quota, offline cached data and disconnect with a test account | Least scope, bounded retries, correct stale label, no credentials in files or logs
P | Run P1 for worker smoke and P2 for decisions | Attach raw traces and comparisons per budget, separate unavailable fields
G | Follow RELEASE_CHECKLIST in snapshot environments including invalid artifacts and coexistence | No wrong-channel updates or leftover owned resources. Verify corresponding source and notices.


## Phase 01 remaining desktop protocol

In the disposable account described in SECURITY_MODEL run the pinned upstream manager first with local fixtures and disabled updates. Snapshot the fake Frame settings, logs, browser state, Run key, shortcuts, processes and shell state. Record before and after hashes. Run the development commands in [PHASE_01](PHASE_01.md) for lab-a and lab-b. Repeat lab-a while minimized and check only lab-a restores. Check each manager sees its own library and defaults. Trace traffic with networking blocked.

Change resume and global shortcuts independently. Confirm native unregister on disable, persisted intent, a failed registration diagnostic and clean release on exit. Confirm disabled resume prevents saved wallpaper and timer launch. Test a local wallpaper manually, pause, stop and quit. Verify no orphan workers or desktop changes. Check the settings page hides registration and update controls and the real WebView accepts only the development document. Restart after damage, failed save and unsupported version. Verify the backup and warning. Export, restore into the second profile, then remove that closed profile per the runbook. Compare remaining files and registry snapshots. Repeat P2 independently. Preserve failures and revert the disposable snapshot.


### Review follow-up

1. Use only the disconnected disposable session. Record Windows build, token privileges, directory ACLs, registry and startup inventory. Keep the real installation and personal desktop out of the experiment.
2. Save a profile with resume disabled, a local assignment and timer. Restart minimized. Wait past the timer, exercise duplicate launch, close and reopen, and verify no earlier window commands execute. Check that export during ownership returns failure without focus change. Force tray creation failure in a test environment and verify a reachable window.
3. Tab to the resume preference. Verify focus visibility, accessible name and description in Narrator, Space activation, restart persistence and error feedback on a denied save. Repeat at high DPI and contrast. Test shortcut conflicts and release. A window handle test alone does not verify keyboard accessibility.
4. Repeat with a BOM-prefixed disposable file, then a future schema. Confirm the future file hash is unchanged. Test a synthetic credential marker in a proxy field. The manager must refuse it without echoing it. Capture network activity on a clean startup. Test optional network actions separately with explicit consent.
5. Exercise denied job creation and assignment and abnormal exit with a local fixture. Check descendant inventory, handle counts, reader shutdown and desktop restoration. Remove the closed test profile per PHASE_01 and verify the other profile and Frame sentinels. Run P2 before any full-manager budget claim.

## Phase 02 review follow-up

Use the [disposable session](PHASE_01.md) only. Preserve clean and migrated profiles separately. Record timestamps and effective settings as well as visible behavior. See the [criterion matrix](REVIEW_02.md).

* R01-R04. Tab through Settings at high DPI with Narrator. Check labels, focus, invalid durations and conflicting shortcuts, then remove a binding and confirm it stays inactive. Reload the profile and inspect export for private names. Pause and disable each module separately. Compare retained resources with full unload. Queue two rapid actions and Exit while opening Settings. Recreate Explorer during a hold and verify the tray returns.
* R03-R10. Exercise 15, 30, 60 and custom minutes plus indefinite through sleep and lock. Start locked. Expire with display off, then unlock with a separate trigger active. Toggle DC, saver on AC, saver on DC and low charge independently. Repeat on each monitor with fullscreen apps, spanning games, a classified windowed game and a Normal exception. Ramp CPU, GPU and RAM independently through both margins and change the chord mid-dwell. Check actual trigger timestamps against configured delays.
* R11-R12. Flood over 64 preview requests, close during decode and suspend during a capture, telemetry read and local helper startup. Use an offline test helper that creates an immediate descendant. Deny second launch, remove a display and retry. Track job members and independent process creation, handles, windows, threads, GPU allocations, decoder activity and native shell state across reloads and Exit. Confirm an unrelated control survives and the chord is reusable. Repeat P2 with an external GPU observer through the entire hold.

### R7 follow-up

On an isolated profile with the manager closed, keep a copy of the settings document. Set the performance CPU limit to zero and restart. Check the tray and accessible startup warning, inactive wallpaper, background work and shortcuts. Try Normal and an unrelated preference change, then verify the rejected extension is intact. Save a corrected Performance configuration, restart and verify only requested modules start. Repeat with an unknown performance key and an older document missing optional keys. Keep incompatible schema tests separate.

Exercise the external probe and download paths with controlled local fixtures producing immediate descendants and inherited pipe handles. Cancel during startup, during output and during Exit. Check the job empties, readers finish and an unrelated process survives. Record stalls separately from confirmed termination. Use an isolated crash harness to check the create-to-assign interval.

### R8 acceptance checks

Use a fresh dedicated Windows test account. Start the manager while locked with saved wallpapers enabled. Capture worker creation from before launch through unlock. Expect no initial renderer and only one restoration when all holds clear. Repeat with failed WTS registration. During indefinite hold, with shortcut disabled, simulate shell registration loss in the disposable desktop and restore Explorer. Expect tray recovery without resuming workers. Measure idle wakeups again after successful recovery. Verify announcements and keyboard access to numeric validation including an empty custom duration.

Set CPU dwell to eight seconds and force sustained pressure. Disable the action, wait at least one dwell, enable Suspended under continued load and verify a full new dwell. Compare with a chord-only edit that preserves dwell. Check charge 95, 99 and 100 on DC with margin five and configured cooldown. Verify no automatic recovery under manual hold.

## R9 Windows release handoff

Use a **dedicated disposable Windows test account** on D: with no manager or installer running. Disconnect networking. Do not restart Explorer or change power on a shared desktop. Use a cleared local animated wallpaper and a second local project. Keep all paths inside the disposable test tree. Use a fresh non-elevated PowerShell window.

```powershell
Set-Location D:\projects\halcyon
Get-CimInstance Win32_Process -Filter "Name='frame-ui.exe' OR Name='halcyon-dev.exe' OR Name='halcyon-worker.exe'" |
    Select-Object ProcessId,SessionId,ExecutablePath
$env:CARGO_NET_OFFLINE='true'
$env:CARGO_TARGET_DIR="$PWD\target\audit00-ci"
$env:HALCYON_PROFILE='p02-'+[guid]::NewGuid().ToString('N').Substring(0,16)
$base=(New-Item -ItemType Directory -Path "$PWD\target\$env:HALCYON_PROFILE").FullName
$env:TEMP=$env:TMP=$env:APPDATA=$env:LOCALAPPDATA=$base
cargo build --release --locked --bin halcyon-dev --bin halcyon-worker
if ($LASTEXITCODE) { throw 'Build failed' }
$dir="$env:CARGO_TARGET_DIR\release"
$profileFile="$base\halcyon-dev-$env:HALCYON_PROFILE\profile.json"
$manager=Start-Process -PassThru -FilePath "$dir\halcyon-dev.exe" -ArgumentList '--no-resume'
$manager.Id
```

Stop before launch if an existing instance has unknown ownership. Record only test PIDs, display topology, elapsed times and resource totals. Leave unrelated apps running. Do not import a production profile. Disable Windows wallpaper and lock-screen sync, icon hiding, autostart and remote sources. Never open a remote or application wallpaper for this check.

1. In Settings open Performance and suspension. Enable wallpaper, choose a free Ctrl+Alt letter such as H and save. Apply the local animation. Right-click the development tray and select Normal, Eco, Normal. Verify each tooltip, saved base after restart, and actual presents on each monitor. Compare short Pause retaining slot metadata with Suspend dropping workers. Watch Task Manager Details with PID, CPU time, working set, commit, handles, threads, GPU engine and dedicated/shared GPU memory columns. Include children in Process Explorer or a process-start trace. Use an already available PresentMon capture by PID for frame delivery and time to first present. If unavailable mark scanout unverified.
2. Press Ctrl+Alt+H twice. Verify release then restore once. Reserve another letter in a test utility, request that chord and verify rejection and continued operation of H. Disable it and confirm stale presses do nothing. Send rapid tray actions and check order for eight, overflow notice for excess, and Exit priority. Close the UI and repeat from the tray. Test keyboard-only and screen reader announcements.
3. Select indefinite Suspend. Reopen the same binary with the same environment. Expect only the tray notice. Clear automatic triggers, wait, lock and unlock, then confirm the hold survives until Resume or explicit Normal/Eco. Select custom one minute, then test the tray 15-minute preset. Resume early once, let a second hold expire normally and let a third expire in sleep. Check one restore only when all mandatory holds clear.
4. Set fullscreen to Eco, mark a local game executable as Suspended, and choose an exact lowercase executable rule of Normal for a test editor. Exercise windowed, maximized and fullscreen on each display and across both. Move focus away and back. Test the game windowed. A matching app replaces game/fullscreen rules only. Verify explicit Resume cannot defeat lock or ongoing pressure. Repeat independent CPU, RAM and GPU threshold checks by moving thresholds around measured local readings. Restore defaults after testing dwell, hysteresis and cooldown.
5. Press Win+L, unlock and check one restore. On the disposable account temporarily set display-off before sleep, wait for panel-off with topology unchanged, then wake by input. Separately use Start > Power > Sleep and wake. Record wall time across sleep. Unplug AC, toggle Energy Saver and Battery Saver where available and vary the low-charge setting across current charge without draining the device. Restore AC, thresholds and power settings. Repeat under indefinite hold. Test cold locked startup via a preconfigured disposable login test harness only.
6. Use two displays with separate local projects. Unplug the second during restore, reconnect in reverse order and check assignment by display. Repeat with the second project temporarily unavailable. Confirm failed transition warning, no duplicate or stale child, and explicit Resume after repair. Restore the project. Under indefinite hold with the shortcut disabled, use Task Manager > Windows Explorer > Restart **only on that disposable desktop with authorization**. Check tray return within the recovery retries, no unsolicited resume, and successful tray Resume.
7. In each state include at least 30 s after transitions. Record WebView, helper, renderer, job and GPU allocation disappearance and zero new presents under manual hold. Repeat while closing a browser with queued thumbnails. Select Exit during restoration and again from a fresh held instance. Confirm the manager, descendants, hotkeys and tray disappear, unrelated control survives and the desktop is unchanged. Compare the fresh profile and upstream sentinels. Never infer GPU idle from missing counters.

## Phase 03 Manual Testing Requirements

The following additional physical verification steps are required for Phase 03 acceptance:

8. **Scene wallpaper suspension/resume:** Apply a licensed Steam Workshop scene wallpaper. Test suspend (Ctrl+Alt+H), verify working set drops below 32 MB in Task Manager, resume and verify wallpaper restoration. Repeat for Eco and Normal modes.
9. **Video wallpaper suspension/resume:** Apply a video wallpaper. Test suspend/resume cycle. Verify GPU decoder unload and resource reclamation.
10. **Web wallpaper suspension/resume:** Apply a WebView2 wallpaper. Test suspend/resume cycle. Verify WebView2 child process reclamation and zero new presents.
11. **Live2D wallpaper suspension/resume:** Apply a Live2D model wallpaper. Test suspend/resume cycle. Verify GPU renderer unload.
12. **Music wallpaper suspension/resume:** Apply a Spotify/Apple Music wallpaper. Test suspend/resume cycle. Verify audio session state preservation.
13. **Multi-monitor wallpaper restoration:** Apply wallpapers across multiple monitors. Test suspend/resume. Verify per-monitor restoration and unrelated process preservation.
14. **Worker crash recovery:** Force a worker crash during suspended hold. Verify recovery and no stale descendants.
15. **Complete Exit:** From suspended state, execute Exit. Verify no descendants remain, unrelated processes preserved, and desktop is unchanged.
16. **Battery/AC transitions:** Unplug/plug AC during suspended hold. Verify working set stability and no unexpected process creation.
17. **Session lock/unlock:** Lock workstation during suspended hold. Unlock and verify resume and state restoration.
18. **Fullscreen game detection:** Launch a fullscreen game or borderless fullscreen app during wallpaper hold. Verify pause/resume behavior and resource reclamation.

Record unsupported hardware as unexecuted. Restore the original test account power and display configuration. Close the test PowerShell window to clear its process-local environment.
