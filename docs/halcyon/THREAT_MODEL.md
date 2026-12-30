# Threat model

Protect desktop availability, user content, process control, tokens, settings and update integrity. Boundaries include downloaded content, browser documents, local processes, OS APIs, provider responses and release automation. A compromised administrator or same-user malware can bypass many local controls. Minimize exposure and support recovery. These are design requirements, not penetration-test results.

Threat | Required mitigation | Verification
---|---|---
Untrusted archive or theme escapes root or exhausts memory | Reject traversal, links, reparse escapes and oversized expanded data. Limit nesting, image dimensions and shader/script budgets. Stage before replacement. | S malformed local fixtures leave sentinels intact
Web wallpaper invokes manager commands | Separate origins, profiles and message handlers, deny navigation and unknown requests. Never expose notes or clipboard to wallpapers. | S untrusted document receives no capabilities
Application wallpaper or substituted worker executes arbitrary code | Explicit executable consent, trusted paths, binary provenance, job cleanup. A worker process alone provides no sandbox. | W cancel launch and check no child
Stale readiness, spoofed events or crash during replacement | Bind state to launch generation, limit wait, retain known good layout, verify descendants | R stale messages ignored, exit inventory clean
Compromised download or release account | Pin dependencies and tool hashes, verify signed metadata, provenance and anti-rollback policy before installation. Same-origin checksum has limited independence. | G reject wrong publisher, hash or channel
Clipboard, notification, logs, artwork or OAuth data leak | Minimize storage, consent, per-user protection, redact exports, purge on request, short-lived browser flow | S and E inspect exports and revoked state
Broken shell or inaccessible controls | Default coexistence, reversible owned changes only, independent resume gesture and accessible recovery | K crash and restart with user changes preserved
Resource storms, display churn or partial migration | Bounded queues, cooldowns, cancellation, atomic backups and fail-closed incompatible version | I and R repeated events and interrupted writes

Report upstream vulnerabilities privately under SECURITY.md. Before distributing the fork, define its own private intake and supported versions. Do not include personal data in reproducers.
