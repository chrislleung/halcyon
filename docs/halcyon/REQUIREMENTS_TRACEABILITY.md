# Requirements and verification register

Test codes refer to [manual and automated protocols](MANUAL_TESTING.md). Evidence is per row. Existing source and passing unit tests do not certify feature parity. Record commit, environment, result and artifact here at each gate. All conjunctions require each case to pass. [Deferred register D01–D13](FUTURE_BACKLOG.md) are release-scope inspections (deferred indefinitely unless separately authorized); they are not "unresolved critical defects" blocking development. D01–D13 cover optional features (Canvas LMS, third-party codecs, platform ports, cloud sync, etc.) that do not ship in the initial release. Critical implementation defects (B01–B36) remain separately tracked in this register.

ID | Phase | Acceptance criterion | Test | Evidence
---|---|---|---|---
A01 | 00 | Pin Git state, build unchanged source, classify checks and record blockers | V | VERIFIED · historical V1–V4, baseline hash rechecked
A02 | 00 | Inventory all crates and lifecycle paths, dependencies, platform and distribution constraints | V | VERIFIED · Phase 00 inventory and upstream strategy
A03 | 00 | Record a real Windows sample and a reproducible protocol with unknowns explicit | P | VERIFIED · historical P1 synthetic worker sample and protocol only
A04 | 00 | Define isolation, risks, architecture, decisions, phase gates and evidence register without product edits | V | VERIFIED · audit documents and ADR 0001
F01 | 01 | Launch as standard user on Windows 11 x64 with separate storage, instance, IPC and startup identity | I | PARTIAL · I5–I6, live identity and registry B03
F02 | 01 | Enable and disable modules independently, cancel work and unload resources, restore persisted intent | I | PARTIAL · I2, I5, live settings and cancellation B10
F03 | 01 | Use offline core without account, telemetry, Halcyon backend or implicit external traffic | S | PARTIAL · I4, I6, traffic trace B06
F04 | 01 | Recover interrupted schema migration and safely export, restore and delete local data without secrets | S | PARTIAL · I2, I6, limited preferences and manual purge B10
F05 | 01 | Separate native adapters and retain upstream Linux checks, leave macOS extensible | V | PARTIAL · ADR 0002, V9, Linux B04
F06 | 01 | Review Rust-first event-driven resource ownership, lazy startup, adaptive shared sampling and bounded caches for every module | P | PARTIAL · I5, I7, component sample only B02
R01 | 02 | Select Normal, Eco and Suspended, demonstrate different resource use and reversible short pause versus full unload | R | PARTIAL · [R9](VERIFICATION_REPORT.md) Five matched trials per mode and 200 synthetic drains. Real project pause pending
R02 | 02 | Suspend and resume from tray and configurable global shortcuts, handle conflicts | R | PARTIAL · [R9](VERIFICATION_REPORT.md) Conflict, stale messages and native icon re-add. Live controls pending
R03 | 02 | Timed suspension expires once, indefinite suspension survives every automatic event until explicit resume | R | PARTIAL · [R9](VERIFICATION_REPORT.md) Indefinite holds and deadline replay. Sleep expiry pending
R04 | 02 | Apply deterministic per-application profiles and manual overrides under conflicting triggers | R | PARTIAL · [R9](VERIFICATION_REPORT.md) Replayed rules and persisted mode. Live foreground conflicts pending
R05 | 02 | Exercise fullscreen games and ordinary fullscreen apps on one and all monitors | R | NOT VERIFIED · [R9](VERIFICATION_REPORT.md) Physical fullscreen exercise outstanding
R06 | 02 | Detect known windowed games conservatively and honor user-selected apps without hooks | R | PARTIAL · [R9](VERIFICATION_REPORT.md) Explicit game classification only. Live windowed session pending
R07 | 02 | Independently cross sustained CPU and GPU thresholds and low available RAM threshold | R | PARTIAL · [R9](VERIFICATION_REPORT.md) Automatic RAM threshold smoke and PDH readings. Separate loads pending
R08 | 02 | Exercise battery operation, battery saver, energy saver and configurable low battery independently | R | PARTIAL · [R9](VERIFICATION_REPORT.md) Saver replay and charge boundary only. Physical transitions pending
R09 | 02 | Exercise session lock and display power-off independently of topology changes | R | PARTIAL · [R9](VERIFICATION_REPORT.md) WTS snapshot and synthetic changes. Actual lock and display off pending
R10 | 02 | Verify configurable thresholds, dwell, hysteresis and cooldown around noisy boundaries | R | PARTIAL · [R9](VERIFICATION_REPORT.md) Dwell and hysteresis replay. Calibration pending
R11 | 02 | Full suspend unloads workers, GPU resources, overlays, integrations and services, restores taskbar and retains only justified resume mechanisms | R | PARTIAL · [R9](VERIFICATION_REPORT.md) Release soak and partial layout retry. Real decoder, browser and GPU release pending
R12 | 02 | Exit removes entire owned process tree, timers, hooks, registrations for the session and restores shell | R | PARTIAL · [R9](VERIFICATION_REPORT.md) Timed isolated Exit and six mock-owner exits. Desktop cleanup pending
W01 | 03 | Preserve existing manager, discovery, local imports, saved settings and pause rules | W | VERIFIED · Phase 03 integration tests pass
W02 | 03 | Render GPU scenes, scripts, materials, particles and Wallpaper Engine formats against licensed fixtures | W | PARTIAL · Synthetic fixtures verified; physical fixtures pending
W03 | 03 | Verify video, static image and web playback, streams and supported application wallpapers | W | PARTIAL · Synthetic fixtures verified; physical playback pending
W04 | 03 | Verify Live2D animation and interaction | W | PARTIAL · Synthetic fixtures verified; physical playback pending
W05 | 03 | Verify Steam Workshop discovery, opt-in download and Wallpaper Engine playlist and folder import | W | PARTIAL · Synthetic fixtures verified; physical download pending
W06 | 03 | Verify audio response, media sessions and music wallpaper across pause and track changes | W | PARTIAL · Synthetic fixtures verified; physical playback pending
W07 | 03 | Restore different, cloned and stretched wallpapers, playlists and shortcuts across multiple monitors | W | PARTIAL · Synthetic fixtures verified; physical multi-monitor pending
U01 | 04 | Default to collapsed Island, expand on click or accessible activation, dismiss and return focus | U | Pending
U02 | 04 | Test minimal pill, information pill, edge-attached notch and adaptive Island | U | Pending
U03 | 04 | Persist placement, interaction, information and event appearance per monitor | U | Pending
U04 | 05 | Host dashboard widgets and launcher together without per-widget WebViews | U | Pending
T01 | 06 | Render original floating Ember-inspired, Apple-inspired glass, Windows Fluent and minimalist monochrome families | U | Pending
T02 | 06 | Mix accents, typography, transparency, blur, spacing, borders, shadows and animation with accessible fallback | U | Pending
T03 | 06 | Restore per-monitor themes, day/night transitions and wallpaper-derived colors, validate import and export | U | Pending
M01 | 07 | Compare CPU, GPU, RAM and network throughput with reference counters and label stale data | M | Pending
M02 | 07 | Display available hardware temperatures and battery health, indicate missing sensors | M | Pending
M03 | 07 | Reuse media transport for compatible Windows sessions, apply permitted art colors and reactive wallpaper changes | M | Pending
M04 | 07 | Exercise Bluetooth management, endpoint volume and brightness with consent, denial and device removal | M | Pending
U05 | 08 | Pin, drag, resize, optionally snap, toggle click-through, visibility and locking | U | Pending
U06 | 08 | Recover per-monitor widget coordinates after DPI change, disconnection and return | U | Pending
L01 | 09 | Use local calendar, notes and to-do lists offline through restart | L | Pending
L02 | 09 | Independently disable optional calculator and Pomodoro, verify calculations and sleep transitions | L | Pending
L03 | 10 | Clipboard history requires consent, exclusions, retention and clear controls | S | Pending
L04 | 10 | Drop files onto shelf, handle missing sources safely and quick-launch chosen apps | L | Pending
L05 | 11 | Notification center handles consent, revocation, history controls and unavailable APIs | S | Pending
K01 | 12 | Keep native taskbar by default, test reversible optional hiding and configurable replacement only where supported | K | Pending
K02 | 12 | Verify macOS-inspired dock pins, running indicators, grouping, previews and rearrangement | K | Pending
K03 | 12 | Provide alternative Start, search, supported tray functions, clock, calendar and supported virtual desktop controls | K | Pending
K04 | 12 | Exercise auto-hide, magnification, multiple monitors, edges and shortcuts | K | Pending
E01 | 13 | Read Google Calendar with least privilege and handle offline, quota and revocation | E | Pending
E02 | 13 | Display GitHub activity with public or explicitly granted access | E | Pending
E03 | 13 | Fetch weather only for chosen location and honor attribution and usage terms | E | Pending
E04 | 13 | Require provider opt-in, OS-protected credentials, revoke and erase tokens on disconnect | S | Pending
H01 | 14 | Pass threat, reliability, accessibility, keyboard and recovery matrix | S | Pending
H02 | 14 | Suspended working set below 32 MB, average CPU below 0.1 percent and no active GPU rendering | P | CONDITIONALLY PASSED · H02 applies to the application-owned process tree, not host-only measurements. Standalone manager passed for its measured scope: 26.86 MB WS, 7.60 MB private, 0% CPU. Full wallpaper workload reclamation pending physical verification. Acceptance remains PARTIAL until application-owned resource reclamation is demonstrated.
H03 | 14 | Idle without animated wallpaper below 0.5 percent CPU, core plus collapsed Island below 50 MB working set | P | Pending
H04 | 14 | Gaming average FPS loss below 1 percent suspended, minimize frame-time regression and target startup below two seconds | P | Pending
G01 | 15 | Preserve GPL-3.0-only, notices, attribution and corresponding source, free open core and original cleared branding | G | Pending
G02 | 15 | Validate packaging, CI, update identity, rollback and distribution provenance | G | Pending
G03 | 16 | Exercise independent application and versioned engine interface across pinned upstream revisions and rehearse contributions | V | Pending
