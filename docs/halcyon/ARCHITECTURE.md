# Architecture audit · v3.5.0

Paths below are relative to crates/ unless indicated. Findings describe inspected source. Runtime evidence is narrower and listed in [verification](VERIFICATION_REPORT.md).

## Execution and reuse

Workspace resolver 3, Rust 2024, 11 members. Release uses thin LTO, one codegen unit, abort on panic and stripped symbols. Plan recovery outside destructors for abnormal exit.

Member | Upstream role and reuse point
---|---
frame-ui | ui/src/main.rs dispatches CLI, update helper, logging and UiApp. app.rs owns OLE STA, Win32 window, tray, hotkeys, icon visibility, library, playlists, trials, update scheduling and supervisor. Keep this control surface.
frame-scene | config.rs AppSettings, atomic writes and recovery, project/scene/material/particle parsing, library, Steam roots, music, streams and wallpaper_cache. Keep wallpaper settings authoritative here.
frame-desktop-host | embed.rs probes Progman/WorkerW and raised desktops. host.rs owns observer, topology and embedded monitor windows. monitor, pause, tray, input, icons, app_embed and RAII wrappers already isolate much native work.
frame-tools | Worker and diagnostics CLI. main.rs dispatches color, video, scene, Live2D, music and web paths. Reuse stall guards, transitions, shared display and audio ownership logic. Keep heavy dependencies on this side.
frame-pkg | reader/pkg, TEX, DXT and MDL decoding with image and LZ4. Keep format parsing away from privileged actions.
frame-render | wgpu 31, Naga and shader translation, adapter/context, D3D11 blit, shared presentation, scene renderer, particles, text, video textures, puppets, music palette and mocari Live2D. Reuse engine, avoid importing the graph into the idle controller.
frame-script | rquickjs SceneScript runtime, module and preamble. lib.rs sets memory and interrupt limits. Preserve limits across reload.
frame-video | player and dynamic mpv FFI, scaling and stream options. Package replaceable DLL separately. Exercise web media fallback without DLL.
frame-web | wry wallpaper host, protocol, preload compatibility shim and media host. Keep untrusted wallpaper content separate from management authority.
frame-audio | WASAPI loopback, FFT, rodio/Symphonia sound, cover and SmtcMediaMonitor transport and revision snapshots. Subscribe to changes once per domain.
xtask | Root xtask/src/main.rs delegates formatting, Clippy and tests through .cargo/config.toml alias. No new task runner needed.

Management assets in ui/assets include index.html, app.js, styles, picker, preview, music, YouTube and translations. UiSession builds WebView2 on demand with a separate profile. protocol.rs embeds resources and maintains preview mappings. app.rs checks trusted navigation and IPC origin (Windows https://frameui.localhost), drains messages and dispatches ipc.rs types. Extend typed requests and localization. Keep browser code out of policy decisions. Trace discovery through app_browse, browse, catalog, workshop, sources, archive, we_import and youtube. Distinguish local scanning from downloads, probes and external executables. static_wallpaper handles OS state beyond the worker lifetime.

Linux uses cfg-specific paths throughout, including desktop-host/src/linux (Wayland, GNOME extension, Hyprland and D-Bus), GTK/WebKitGTK management, Linux audio/media and mpv/EGL paths, XDG state and Linux packaging. Keep shared policy independent of HWND, COM and GLib. Do not infer platform parity from unsupported stubs. See upstream docs/linux.md.

## Wallpaper lifecycle

1. UiApp::start resolves config, loads or recovers settings, initializes desktop controls and optionally restores wallpapers. The supervisor chooses executable, paths, monitor key and CLI options. Supervisor slots represent display assignments, including the shared default key. Duplicate sound is suppressed. Trials use snapshots. Distinguish saved intent from live children.
2. Windows spawn uses null stdin, conditional piped stdout for stream statistics, stderr log and job assignment. A per-process sequence names first-frame events. A previous child can retire while its successors load. poll handles ready titles, split dependencies and rollback. RETIRING_WORKER_MAX_WAIT is 60 seconds. Budget transient overlap. Monitor changes and Explorer loss require reattachment and re-evaluation.
3. host.rs pumps WM_DISPLAYCHANGE, DPI, TaskbarCreated, raw input, WTS lock/unlock and power broadcasts including GUID_POWER_SAVING_STATUS. pause.rs combines live foreground bounds, DWM cloaking, work areas, shell presentation state, executable rules, maximized windows, battery and energy signals. Evaluation checks lock, saver, battery, then app pause before screen coverage. KeepRunning is scoped and mute is separate. Respect Show Desktop and per-monitor versus all-display scope. Display topology alone cannot signal panel power.
4. Automatic pause happens inside workers. Video calls player.set_paused, web applies JS and a memory hint, music gates audio and drawing. phase4b.rs checks pause on a 500 ms interval in the scene loop. With pause_free_memory (default false), after two seconds of all-paused state it can keep last frames, drop the GPU bundle, trim working set and rebuild on resume. The host survives. Neither dropping a bundle nor trimming proves VRAM recovery.
5. Manager set_paused(true) terminates active and retiring children, retains slots and resets ready handles. Windows terminate_child calls kill then wait, ignoring errors. Resume recreates slots sequentially with duplicate-audio checks and assumes ready without a new first-frame signal. A spawn error can interrupt the sequence after paused was cleared. stop clears slots and pause state. Job kill-on-close is another cleanup layer. Test assignment failure, descendants and partial restart.
6. app.rs shutdown requests cancellation of external probes/downloads, drops session, hotkeys and tray, shows icons, ends trial, stops supervisor, processes pending deletions and releases singleton before optional detached updater. No verified system-wide suspended state or taskbar replacement. Existing manager housekeeping and browser resources need independent accounting.

## Proposed application contracts

Keep a single controller in the existing manager initially. A pure Rust reducer takes timestamped facts and user commands, emits desired state and reasons per module and monitor. Windows adapters own callbacks and handles. A coordinator serializes transitions, assigns generation IDs, cancels stale requests and verifies observed state. No extra daemon. [ADR 0001](adr/0001-boundaries.md) records trade-offs.

- Module descriptors provide stable ID, dependencies, capabilities, cost class and supported states. Validate acyclic dependencies. Start lazily in dependency order, stop in reverse. Disabled → unloaded → starting → active or eco → paused → unloading → unloaded. Failed retains diagnostic and bounded retry. Idempotent operations return observed resources and errors. Never mark suspended on timeout.
- Providers expose capabilities, a timestamped snapshot with freshness and availability, bounded latest-value subscriptions and typed commands. Share sampling at the fastest justified active demand, reduce in Eco, unregister on last release. Coalesce metrics, preserve ordered commands with backpressure. Use change events for media, topology and power. Use slow adaptive samples only for counters without events.
- Exit dominates everything. A manual indefinite hold can be cleared only by explicit resume. A timed hold expires into re-evaluation. Lock/display safety restrictions precede explicit active preferences, then selected app profiles and automatic limits. Most restrictive wins among equal priorities, with stable reason ordering by ID. Preserve upstream wallpaper-specific restrictions inside the resulting ceiling. Resume clears manual hold without bypassing active safety constraints.
- Validate separate enter/leave thresholds, sustained windows and minimum cooldown per signal using monotonic time. Invert comparisons for low resources. Reset dwell on stale samples and resample on wake. Keep only tray/hotkey resume, necessary OS notifications and a one-shot timed wake in full suspension. If a sampled trigger must self-clear, explicitly budget a sparse one-shot recheck or keep it at Eco until approved. Never poll through an indefinite hold.
- Freeze starts, snapshot desired layout, restore shell, cancel providers and timers, close UI and overlay surfaces, stop workers and check handles, descendant exits and GPU inactivity. Reconcile monitors and permissions on resume. Reuse supervisor initially via an in-process adapter with apply, pause, unload, restore and status. Track first-frame and failure separately. Version any later IPC with size limits, deadlines and capability negotiation.
- Separate Halcyon schemaVersion, profileId, modules, policies, monitor overrides, layouts, theme references and consent records from upstream AppSettings. Global defaults → profile → stable display identity → temporary override. Use connector/device identity plus collision handling, normalized coordinates and DPI-aware clamping. Retain missing monitor entries. Validate bounds, version migrations and unknown fields, refuse newer incompatible writes, atomically replace after backup and verify recovery. Secrets live outside config. Never migrate upstream in place.
- Test reducers with injected clock and event sequences, contract-test adapters with temporary roots, then exercise real workers, Explorer and devices. Keep Linux CI and the upstream manual matrix. See [test protocols](MANUAL_TESTING.md) and [platform review](PLATFORM_REVIEW.md).


## Phase 01 implementation

[ADR 0002](adr/0002-development-profiles.md) adopts only the process identity, storage and synchronous resource ownership boundaries. [Source map and operational model](PHASE_01.md). The existing tray loop, supervisor, worker rendering and platform backends continue to own their resources. No additional resident service, timer or renderer. The broader policy and provider proposals above remain deferred.

## Phase 02 development adapter

[ADR 0003](adr/0003-orchestration.md) records the decision. [Phase 02](PHASE_02.md) maps the reducer, native inputs, process lifetime, module controls, cancellation and scheduling. The earlier architectural proposals remain design guidance.
