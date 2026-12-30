# Defects and blockers · 2026-12-27

ID | Status and impact | Reproduction or evidence | Next gate
---|---|---|---
B01 | Open environment discrepancy, Windows CI | Synthetic desktop destruction exceeded 5 s at host.rs:778 twice under sandbox. Native isolated and full suite passed. Cause unproven. | Repeat serial and parallel with identical feature graph and window access. Preserve timeout.
B02 | Blocked live lifecycle and benchmarks | Existing manager occupies release directory and session. Different file hash. Synthetic P1 cannot certify real desktop. | Disposable session, W and P2 before parity or performance claims
B03 | Open collision risk | Shared singleton, updater, data, Run value and MSI close targets in SECURITY_MODEL | Phase 01 sentinel matrix before coexistence
B04 | Open verification gaps | Linux, installer, ignored live update, provider and physical device paths unexecuted | Run in isolated environments before relevant gate
B05 | Design risk, partial restart | set_paused clears flag before fallible sequential spawns, kill and wait errors discarded. No observed live failure. | Inject second spawn failure and check reconciliation and Exit in 03
B06 | Open privacy mismatch | Upstream startup update checks enabled by default | Verify no unsolicited network in 01
B07 | Open distribution risk | SECURITY.md names 2.x while current tag is 3.5.0. Third-party summary needs artifact-level confirmation. | Define support, intake, signing and licensing before release
B08 | Feasibility unresolved | Public APIs do not establish full tray mirroring, arbitrary desktop switching, reliable taskbar hiding or universal sensors | Platform experiments before claims in 07, 11 and 12
B09 | Measurement ambiguity | P1 logged 1,055 loop ticks in 20.07 s at target 30 FPS | Compare ETW presents and pacing before diagnosing any rendering defect


## Phase 01 review

ID | Status and evidence | Next check
---|---|---
B01 | Reproduced sandbox host.rs:778 at five seconds in V6. Native full runs passed unchanged timeout. | Compare identical desktop access and serial scheduling.
B02 | Open. Component sample excludes the actual manager. Existing desktop is unsuitable for dual interactive tests. | Capture P2 on a clean session with a pinned baseline.
B03 | Partially mitigated. Initial development PE metadata still identified Frame. Per-target resources corrected and inspected in I4. I1–I2 protect disposable settings and activation. | Compare registry, browser storage, live focus, global actions and cleanup with both managers on disposable Windows.
B04 | Linux, installer, real hardware and live update still untested. | Run supported Linux jobs separately. Keep installer and update testing isolated.
B06 | Development skips automatic update and startup registration. No traffic trace. | Capture clean launch, optional source consent and shutdown traffic.
B10 | Open live verification. Contract tests omit WebView delivery, native shell interactions, actual profile purge and desktop ACL checks. Migration/export covers only four preferences. | Execute Phase 01 manual protocol. Inspect all remaining files and verify UI state after restart.

B05 and B07–B09 remain open. Synthetic ticks differ from the requested FPS again. The initial Clippy failure was corrected before V7.


## Independent Phase 01 review

ID | Severity and status | Reproduction, impact and next check
---|---|---
B11 | High · corrected | A UTF-8 BOM made valid profile JSON look corrupt before version checks. The Windows PowerShell import probe also failed. Regression covers preserving a future version byte for byte, a valid primary, import, missing primary and oversized input. Repeat on a disposable forced interruption.
B12 | High · corrected development diagnostics and proxy validation | A synthetic private marker appeared in worker configuration output. Exercise allowlisted diagnostic output and refusal of credential-bearing input. Review historical local files privately. No product-wide claim about other URL or log fields.
B13 | High · mitigated | Supervisor ignored job creation and assignment failures. Development now requires a job on demand and checks assignment before accepting the child. Job closure killed a real assigned test process. Force assignment failure and verify early descendants in an isolated environment. B05 remains open for complete stop and restart reconciliation.
B14 | Medium · corrected | Export while a profile was busy followed the GUI activation path. The old creation order could also lose a concurrent signal. Test denied export with a clear event, normal duplicate signaling and reacquisition. Simultaneous startup and foreground behavior still need live testing.
B15 | Medium · mitigated | Oversized status lines and whole-file error reads allowed unbounded temporary allocations. Test an oversized record followed by valid data. Check long-run disk growth and cancellation with real streaming workers.
B16 | Medium · partially verified | Stale UI queue lifetime, absent tray fallback, shortcut failure reporting and keyboard focus. Code corrected. Native window and chord release verified. Live WebView, tray failure and assistive technology still need B10.
B17 | Medium · test quality | Existing hotkey tests can silently skip work. New module test requires a real conflict, window destruction and reacquisition. The old benchmark did not guard against non-disposable roots. Recheck the new fixture path assertions on alternate checkouts.


B01 follow-up · V10 reproduced the failure with the same executable in sandbox default parallel execution only. Serial and exact sandbox tests passed, as did native CI. Keep the timeout intact. Next isolate concurrent synthetic window and tray tests and capture destruction timing on a disposable session before changing host behavior.

## Phase 02 · 2026-12-28

ID | Status and impact | Reproduction or evidence | Next gate
---|---|---|---
B18 | Open budget miss | R5 suspended maximum 17539072 working bytes, R4 maximum 17432576 and first launch 3517.655 ms. CPU granularity too coarse. | Attribute resident DLLs and PDH startup, repeat release P2 with live controller and Eco.
B19 | Partial cleanup evidence | R3 private job passed. R7 contains external probes and downloads before their primary thread runs. Abrupt parent death between suspended creation and assignment remains untested. Blocking browser, provider, capture, GPU driver and shell calls may outlive cancellation. Static image preferences remain. | Exercise early helper children, stalled reads, active WebView, capture and owned icon guard. Verify full handle, GPU, decoder, window and descendant inventory after suspension and Exit.
B35 | Open | Exit completion of pressure query | GPU query may not complete before Exit. Record warning and driver conditions in dedicated test environment.
B20 | Live inputs unverified | R2 and R3 replay only. Foreground basename can be inaccessible. A missing tray window degrades suspension to Eco. Missed WTS or power notification could delay recovery. | Disposable live chord, timer, multiple monitors, denied registration, session starting locked, saver, display off and real wake checks.
B21 | Partial recovery | A failed job drain or restore blocks starts and allows explicit retry. B05 remains open for mixed monitor and cold initialization faults. | Force failure at the second worker, disconnect a monitor during suspension, retry and verify no stale launch. Check disabled modules, UI state and task cancellation under rapid changes.

B01 recurred under parallel sandbox execution. R1 passed natively. Keep separate Cargo build outputs or serialize rebuild and test execution after the observed native3 sharing failure.

## Independent review of Phase 02 (2026-12-28)

ID | Status and impact | Reproduction or evidence | Next gate
---|---|---|---
B22 | High, corrected in components | Deliver Energy Saver with AC power. Manager previously ignored it. A short or invalid broadcast pointer also reached unchecked reads. | Native message tests cover invalid payloads and saver routing. Repeat on hardware under B20.
B23 | High, corrected in reducer | Change an unrelated setting during pressure dwell or cooldown. Previously reset pressure and allowed premature recovery. | Reconfiguration regression passes. Repeat through Settings.
B24 | Medium, corrected in components | Deliver a stale toggle after disabling the chord. Old identifier range still matched. | Chord ownership and stale message regression passes. Exercise denied rollback and tray recovery.
B25 | High, partial | Disconnect during PDH or close a browser full of previews. Detached tasks and uncontained thumbnail workers previously escaped tracking. | Retain retiring handles, bound preview queue and gate helper startup. Saturate queue and stall a decoder, check B19 including external helpers.
B26 | Medium, corrected fixture | R4/R5 always requested 30 FPS. The mode field alone could not establish Eco. | Compare command with actual FPS log and repeat on release workloads.
B27 | Medium, partial | Rapid actions overwrote the previous pending command. Now drain up to eight in order and notify on overflow. See R8 B29/B32 for the locked startup and Explorer recovery changes. | Verify live ordered delivery, initial state and recovery with keyboard and tray separately.
B28 | Medium, component corrected | Invalid persisted performance extension formerly blocked initialization. R7 preserves the field and disables modules pending explicit repair. | Exercise startup, unrelated saves and explicit repair in a disposable manager including user notification and restart.

## R8 audit (2026-12-29)

ID | Status and impact | Reproduction or evidence | Next gate
---|---|---|---
B29 | High, partial | Starting locked previously allowed an initial worker launch. R8 obtained a live current-session snapshot and injected lock messages separately. Unknown initial state still defaults to unlocked. | Start locked in isolation. Deny WTS temporarily and check bounded fallback and unlock. Check registration failures under B20.
B30 | Medium, corrected in reducer and sampler | Switch pressure to Normal and re-enable under load. Old limits could fire immediately, CPU and RAM acquisition continued. | R8 discarded stale readings and required fresh dwell. Repeat under hardware load.
B31 | Medium, corrected in reducer | With 95% low battery and 5 points margin, no DC charge could exceed the recovery band. | R8 now allows recovery at 100. Verify physical behavior on battery.
B32 | High, partial | Missing icon during indefinite hold could prevent the next registration attempt. R8 wakes for recovery and handles an already registered icon. | Test live Explorer restart and unavailable shell without chord. See B27.
B33 | Medium, open | R8b suspended private peaks rose from 6438912 to 7938048 bytes. R8a and R8b Eco intervals had fewer frame ticks but higher short-window CPU than Normal. | Repeat matched release runs over many cycles, track resident allocations, handles and decoder teardown. No leak established.

## Phase 03 · 2026-12-30

ID | Status and impact | Reproduction or evidence | Next gate
---|---|---|---
B34 | Open | Integration rendering test file removal | `crates/render/tests/integration_rendering.rs` used outdated API incompatible with current implementation. Synthetic rendering coverage lost; tracked as requirement W02 partial until physical fixtures available. **Note**: B34 also appears in R9 dispositions (2026-12-29) as a measurement limitation about concurrent GPU observer coverage — these are separate entries from different review periods; do not conflate.
B35 | Open | Full workload memory reclamation | Application-owned suspended process-tree resource reclamation with real wallpaper workloads not yet demonstrated. Host-only measurements pass budget; full-tree measurements exceed 32 MB due to console host and worker inclusion.
B36 | Open | GPU counter interpretation during suspension | Absent GPU counters during suspension cannot be interpreted as verified zero GPU activity. Requires independent observer validated on active workload first.

## R9 dispositions · 2026-12-29

Earlier entries describe historical builds. Use [R9 evidence](VERIFICATION_REPORT.md) and [manual checks](MANUAL_TESTING.md) for current disposition.

ID | Evidence and impact | Next gate
---|---|---
B02/B10 | Native process identity query returned no frame-ui or frame-tools. Minimized dev manager timed Exit succeeded. Shared desktop still excludes dual-manager interaction | Dedicated test account for WebView, sentinels, desktop and accessibility
B09/B26 | A message could end pacing early and an occluded frame could count as a tick. Development color runner now keeps a deadline and reports draws | Confirm scanout with PresentMon for real formats
B19 | Partial. Pre-assignment owner death can no longer strand a suspended downloader in the development launcher. Live2D preview formerly waited without containment, now uses bounded gated capture. The guard for hidden icons must outlive manager failure long enough to restore icons | Exercise actual shell guard, driver hangs, WebView, codecs, inherited writers and Exit during import
B20/B29 | Partial. Successful current-session query does not cover denial, starting locked or missing power notifications. Initial unknown still permits launch | Deny WTS in isolation, test lock and panel separately, verify fallback deadline and recovery
B21 | Partial. Repeated retained-first-slot and missing-second-worker failures drain. Removed display omitted on paused retry | Disconnect during active restoration and force a pre-ready crash, check retry and no stale launch
B25 | Partial. Saturation admits 64 pending and rejects the next. Blocked callback remains tracked until released. An archive thumbnail can still block its caller up to timeout plus cleanup | Stall actual native decoder and browser callbacks, measure responsiveness
B27/B32 | Partial. Ordered actions, stale rejection, conflict and re-adding a registered icon pass. Without the shell and chord a user can remain without controls | Restart Explorer under hold, verify retry and explicit resumption after recovery
B28 | Partial. Interrupted staging ignored, damaged performance field preserved and explicit valid save covered in isolation | Verify user warning, repair from Settings and restart in dedicated account
B33 | Memory target missed. Private peaks level off in two 100-cycle release soaks. No demonstrated monotonic leak. Prior short Eco result cannot establish causality | Repeat matched real wallpaper trials with allocation stacks, compare H02 proposal with user
B34 | Concurrent observer gets active PID utilization and memory. Held PIDs lack matching GPU instances | Record driver allocation releases and presents with GPUView or equivalent, distinguish absent rows from zero

### B35 ? Exit completion of pressure query

The first five timed release logs reported an unfinished GPU query immediately after disconnect. That observation alone could not distinguish ordinary thread scheduling from a stalled provider. Disconnect before teardown, then try a bounded join after worker shutdown. A simulated stalled callback exceeded the 250 ms deadline, stayed tracked, and joined after release. [R9 standalone runs](PERFORMANCE_BASELINE.md) measure normal shutdown. A real blocked driver may still exceed the deadline. Record the warning and driver conditions in the dedicated test environment. Never hide an incomplete drain or hold the UI indefinitely.
