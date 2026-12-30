# Security model and development profile

## Phase 00 operating boundary

The exercised audit profile uses separate ignored CARGO_TARGET_DIR roots under target for release, static CRT and CI. Run only source checks, upstream tests and bounded synthetic frame-tools workloads here. See [commands](COMMANDS.md). This isolates build products only. Do not run another manager, installer, real wallpaper, registry writer or updater in an occupied session. No existing settings were needed for the color harness. A manager was already running from target/release.

For interactive upstream tests use a disposable Windows 11 x64 VM snapshot or dedicated test machine and fresh non-admin local account with no synced folders, shared credentials, real Steam library or installed Frame. Use representative physical hardware for final GPU measurements. Disable network in the test environment initially. Copy the pinned binaries to a clean private directory, verify hashes and place only licensed fixtures there. Capture registry, wallpaper, shell state and process inventory. In that environment only, run `.\frame-ui.exe --config .\audit-settings.json --no-resume --minimized --seconds 30`. Verify exit and compare inventory before enabling individual tests. Revert snapshot after each destructive test. No such isolated interactive account was established here.

## Collision inventory

- scene/src/config.rs defaults to %APPDATA%\frame-rust\settings.json with frame-rust-settings.json fallback. --config only overrides manager settings. Worker reads and caches require separate review. %LOCALAPPDATA%\frame-rust contains logs, downloads, catalog, wallpaper-cache, webview-ui and webview-wallpaper. Include backups, static desktop and lock-screen state, icons and preview caches in isolation tests.
- ui/src/instance.rs uses Local\frame-rust-ui-single-instance-v1 and Local\frame-rust-ui-activate-v1. A second launch can activate the other process. supervisor.rs uses Local\frame-rust-ready-{pid}-{seq}. Also isolate hotkeys, tray callbacks, browser origins/profiles, worker logs and media ownership. Never treat an event name as authorization.
- ui/src/autostart.rs uses HKCU\Software\Microsoft\Windows\CurrentVersion\Run value frame-rust. installer/frame-rust.wxs uses HKCU\Software\frame-rust markers, per-user Programs\frame-rust, shortcuts, UpgradeCode A8F4D6C1-3B92-4E75-9D1C-5E2A7F8B4109 and CloseApplication targeting frame-rust.exe and frame-tools.exe. An installer can stop unrelated matching processes.
- ui/src/updater.rs targets aliumutidiz/frame-rust on GitHub, tests installed paths, validates hosts and checksums, stages in %TEMP%\frame-rust-updates and uses a detached MSI helper. Startup checks default on in upstream settings. A fork must disable inherited update and registration paths before any coexistence trial. Keep automation publishing credentials absent.

## Required future controls

Inject a single immutable profile into manager and children before logging or storage. Derive unique app identity, private ACL-protected roots, schema, browser profile, named objects, worker names, installer GUIDs and update channel. Disable autostart, network and real shell mutations by default in development. Refuse ambiguous fallback paths. Migration reads only explicit copies. Test distinct and duplicate profile launches.

Keep trusted manager IPC origin-bound, allowlisted and typed. Validate payload size, paths, capability, user gesture and current generation in Rust. Deny arbitrary commands and remote navigation. Treat web content and workers as untrusted. If duplex IPC is required, use local user/session-restricted named pipes, reject remote clients, bind child identity and per-launch capability, negotiate versions and bound queues. Use absolute verified executables, no shell interpolation and job ownership. No secrets on CLI.

Use Credential Manager or per-user DPAPI for tokens, separate by provider/profile. No client secret shipped. External connections require explicit consent, bounded TLS requests, cancellation and revocation. Default clipboard and notification history off. Support app exclusions, expiry, size caps, pause, clear and lock redaction. Keep diagnostics local, rotated and scrubbed. Export only selected data, exclude credentials and sensitive history by default, validate imports before atomic restore and delete backups/caches on requested purge. Do not promise secure erasure of system backups.


## Phase 01 implementation boundary

See [development profile](PHASE_01.md) and [ADR 0002](adr/0002-development-profiles.md). Both development executables initialize a validated profile before file access. Frame retains its upstream behavior. Never use frame-ui.exe or the upstream installer as a development launcher. The manager takes a profile-specific session mutex, activation event and OS file lock before logging. Development has no inherited Run registration, installation or automated release check. An explicit settings copy stays local. Only four preferences plus version export. Treat the full settings, backup, import and diagnostic files as private.

The profile trusts the user's LOCALAPPDATA, its inherited permissions, installed runtime and build directory. Existing profile roots and designated subdirectories are checked for reparse points. These checks do not secure hostile concurrent filesystem swaps or compromised binaries. Use a disposable private local account. Never import from a synced or shared directory. Keep local testing disconnected. Optional remote sources, web and application wallpapers remain upstream capabilities and require separate review and explicit user action.

The development browser accepts manager messages only from https://halcyonui.localhost/index.html, caps payloads at 1 MiB and admits up to 64 queued browser requests. Remote navigation and new windows are denied. Separate browser data scopes storage per profile. No user secrets or privileged commands travel in activation events. Live WebView origin, capability, traffic, ACL and installation coexistence checks remain open.


## Review controls

Development show-config returns the same five keys as export including the format version. Standard output is unsuitable for full settings. The development proxy permits an HTTP host and nonzero port only. Unsupported values in old profiles stop loading, without logging raw values. Use a disposable copy when diagnosing startup errors. Preserve the original privately. The local configuration is still plaintext. Treat pasted URLs, the profile, import.json, logs, backups and quarantine as sensitive. Prior exports and files are outside automatic remediation.

One development WebView owns one queue generation. The size, source and typed policy filters are defense in depth. The existing allow-by-default match for other typed commands is not a per-command permission or user gesture system. Review new variants before enabling them. Test both navigation and dispatch in a disposable browser session before signoff.

## Phase 02 development boundary

Foreground executable basenames are local user preferences. Do not log or export them. Browser policy requests use the existing management origin, typed commands, bounded durations and validated profile extension. The startup pipe is a sequencing mechanism, not authentication. External helper jobs and browser descendants still require the B19 inventory. Never terminate Explorer, another profile or a process by matching an executable name.
