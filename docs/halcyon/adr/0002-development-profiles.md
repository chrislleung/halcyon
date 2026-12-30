# ADR 0002 · Isolate development at the entry points

Accepted for Phase 01 only. The upstream baseline is v3.5.0, f06192b2e2bab2151b9cd30eada92bef61f6a443.

Use two additional Cargo binary targets in the existing packages. Only one manager and its on-demand wallpaper workers run per profile. Cargo default-run keeps the upstream tools and manager. The worker shares the CLI source. Per-binary Windows resources retain contributor attribution and identify development artifacts. This costs extra build and link work and avoids runtime brokers or a second wallpaper implementation. No installer, update channel, Run value or publishing path is defined for development.

Install one immutable process profile before any settings, diagnostics or web access. The environment supplies only a validated identifier, inherited by the sibling worker. Frame entry points ignore it. Use frame-scene because every affected crate already consumes its settings. This trades explicit parameters at every cache call for a process lifetime choice. Changing profiles requires restarting. A test needing a fresh identity runs in a child process. No mutable environment or new dependency is needed.

Keep the existing manager as coordinator. A typed command delivered synchronously to a resource slot returns an event only on transition. The service factory is called once on demand. Dropping the slot releases the resource. Global hotkeys use this contract and retain the existing persisted preference. Factories can fail and be retried on the next explicit synchronization. Asynchronous cancellation and shared sampling belong to owners that actually need them. No new polling, render loop or module registry.

Platform code owns registration, desktop handles, worker jobs, single-instance activation and browser callbacks. The lifecycle contract uses Rust types only. Windows has a development profile adapter and existing Linux adapters keep their original behavior. A new platform must supply private paths, activation and native service implementations before accepting development launches.

The schema wraps wallpaper settings so Frame's JSON stays compatible. Atomic replacement and a validated previous version cost extra serialization and disk writes on changes. Limit profile inputs to 8 MiB. Keep only one backup plus separately quarantined damaged files. A file sync and same-directory rename cover interrupted writes. Storage hardware failure and full directory durability remain unverified. Retain unknown envelope and top-level wallpaper keys. Nested payloads follow Frame's typed serializers. Only explicit preference copies can cross profiles through the migration command.

The trusted manager page uses a separate HTTPS custom scheme and local WebView storage. Require the exact entry URL before deserialization. The typed handler rejects installation, update and registration commands for development. Activation, replay and readiness are hints with no configuration payload or authority to issue commands. The generated names prevent accidental overlap. They provide no protection from malicious processes with the same user rights. No new duplex IPC.


## Review amendment · 2026-12-27

Only GUI starts acquire an activation object. Create the development auto-reset event before the mutex, signal it directly on duplicates, and avoid the upstream process-wide foreground grant. The OS file lock is the common exclusion mechanism across sessions and offline transfers. Retain it through manager resource teardown. A failed CLI transfer must never signal the GUI. An event remains a wake hint, with no guaranteed delivery during owner failure or exit. Pending requests belong to the lifetime of one development WebView. Retiring that view disconnects its inbox.

Parse the UTF-8 BOM before looking at schema versions. Preserve original bytes for backup. Use the same preference allowlist for worker diagnostics and export. Reject embedded credentials and non-authority proxy values in development before persistence or child use. Legacy development files with unsupported proxy values require local correction before startup. The upstream CLI and proxy rules remain unchanged.

Create the development wallpaper job on first spawn and require assignment before accepting a worker. The manager attempts to terminate an unassigned child. Assignment still follows spawn, so this does not prove containment of early descendants. Limit status lines and the diagnostic tail to 64 KiB each. The reader discards oversized records through the next newline. There is no new timer or thread per idle module.
