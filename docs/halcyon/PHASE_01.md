# Development foundation · Windows x64

Status and scope are in [progress](PROGRESS.md). See [ADR 0002](adr/0002-development-profiles.md), [verification](VERIFICATION_REPORT.md) and [defects](DEFECT_REGISTER.md).

## Run in a disposable desktop session

Follow [the isolation protocol](SECURITY_MODEL.md) before opening either manager. The two applications can still compete for global shortcuts, desktop surfaces and third-party content. Keep the network disconnected during local checks. Never point an installer at these artifacts.

```powershell
$env:CARGO_TARGET_DIR="$PWD\target\audit00-ci"
cargo build --locked -p frame-ui -p frame-tools
$env:HALCYON_PROFILE="lab-a"
& "$env:CARGO_TARGET_DIR\debug\halcyon-dev.exe" --no-resume
```

Only halcyon-dev and halcyon-worker select the development profile. The optional HALCYON_PROFILE defaults to dev. Use 1–32 lowercase ASCII letters, digits or hyphens. The manager accepts --minimized, --no-resume and --seconds N. All launches take the same profile lock. Settings shows the profile and offers an immediate resume preference for the next launch. Leave it off during coexistence tests. Global hotkeys use the existing settings form and start disabled. The development manager bypasses the inherited installer helper, startup repair and update scheduling, including when opening old settings. The upstream UI, CLI and packaging remain upstream tools.

## Storage and recovery

The root is `%LOCALAPPDATA%\halcyon-dev-<id>`. Keep it in a private, local account directory. Logs, browser profiles, downloaded libraries, thumbnails, trial state, synchronization backups, music and caches follow this root. An OS file lock protects against a second session writing while the manager is alive. A same-session duplicate requests activation. Workers inherit the profile name and use read-only settings paths. Only the sibling halcyon-worker.exe is selected.

profile.json contains schemaVersion 1, profileId, resume and a wallpaper object with Frame version 1. Schema 0 migrates with resume disabled. A compatible write stages a synced file and preserves the previous valid primary as profile.bak. An interrupted staging file does not override a valid primary. Missing or malformed JSON restores from the backup or safe defaults and damaged bytes are copied to an unused .bad name. Incompatible versions, mismatched profiles, invalid typed preferences, oversized input or an unreadable required backup stop loading. Preserve the files and investigate before retrying. The backup, imports and damaged files can contain sensitive data.

For explicit migration place a disposable copy of Frame settings or a previously exported preferences file in the destination root as import.json. Close the profile first. Run halcyon-dev.exe --import-preferences to apply language, FPS, master volume and mute. Version and all four fields are required. No library paths, accounts, proxy, startup or module permissions transfer. Use --export-preferences to replace export.json with only those fields and version. Remove the input copy after the check. Full profile backup and import are outside this interface.

For manual removal close the manager, verify all its workers exited, restore any explicitly enabled shell changes, identify the exact profile directory and remove only that directory including its backups. Retain independent exports only by choice. This procedure has no verified secure-erasure guarantee.

## Changed source inventory

- crates/scene/src/{profile,config,lib,library,music,wallpaper_cache}.rs owns identity, schema, storage and discovery.
- crates/ui and crates/tools each change Cargo.toml, build.rs and src/{main,halcyon}.rs for separate targets and resources. tools/src/own_music.rs scopes temporary audio.
- crates/ui/src/{app,instance,ipc,lib,lifecycle,logging,protocol,supervisor}.rs handles manager policy, settings, activation, worker selection and callbacks. assets/{app.js,index.html} extends the existing form. tests/foundation.rs runs subprocess checks and paired measurements.
- crates/ui/src/{archive,catalog,sources,static_wallpaper,trial}.rs, crates/render/src/we_shader.rs and crates/web/src/{host,media_host}.rs select private storage. crates/desktop-host/src/lib.rs adds a scoped replay event.
- Engineering evidence lives under docs/halcyon. No changes to Cargo.lock, upstream licenses, notices, release workflows or installer identities.


## Review changes

The offline commands now use the writer lock without activating the GUI. UTF-8 input with a BOM is accepted. Development worker show-config lists only the transferable preferences and version. A development proxy must be an HTTP host and port without user information, path or query. If an older private file contains an unsupported value, clear that field on a disposable copy before migration. Recovery files remain private.

Additional reviewed changes include crates/ui/assets/styles.css for keyboard focus, crates/ui/src/hotkeys.rs for native lifecycle tests and crates/tools/src/phase5.rs for scoped diagnostic output. See [review evidence](REVIEW_01.md).
