# Phase 01 independent review · 2026-12-27

**Merge decision — hold.** The branch phase/01-foundation and local upstream/main resolve to f06192b2e2bab2151b9cd30eada92bef61f6a443. Review includes the existing tracked diff, untracked Rust files and local engineering documents. The working copy has no new commit. Preserve those untracked inputs in any later authorized submission. No remote refresh. The current Windows desktop already hosts frame-ui PID 55168. No live GUI, installation, update or registry mutation trial was authorized in that occupied account.

## Findings by severity

Severity | Finding and disposition
---|---
High | BOM-prefixed JSON could bypass version recognition and enter corruption recovery. Recognize UTF-8 BOM before parsing primary, backup and imports. Future-version preservation, backup fallback and bounded reads covered in I6.
High | Development diagnostics disclosed more settings than the approved transfer format. The worker now emits only version, language, FPS, volume and mute. Unsupported proxy values are refused. Malformed IPC logs use positions only. Review historical files privately. No broader credential audit signoff.
High | Job setup and assignment errors were ignored. Development now creates the job on demand and checks both operations before accepting a wallpaper worker. Setup failure blocks the launch. Assignment failure requests termination. Native closure test passed. Early descendant creation, failed cleanup and asynchronous teardown remain open.
Medium | An offline transfer could wake a running GUI. Duplicate activation could race event creation. Transfers now contend only on the file lock. GUI starts publish the event first and propagate signaling errors. Live focus behavior remains open.
Medium | A shared queue could outlive its browser. Development now disconnects retired inboxes, and closing to exit skips pending commands. The existing typed policy denies known inherited commands but admits other typed variants by default. No live browser or stale callback test.
Medium | Worker stdout records and error-log reads could allocate without a size limit. Reads are bounded. Status reader creation failure requests child termination. Disk growth during long sessions, detached reader lifetime and inherited external task cancellation need observation.
Medium | Failure to create a tray could leave a minimized development manager unreachable. Fallback requests a visible window. Registration failures now reach the UI. Individual key conflicts still follow upstream best-effort handling. The development switch has a linked name, description and visible focus indicator. Real accessibility remains open.
Medium | Existing tests can pass without taking the native hotkey path. A required test now checks conflict, HWND destruction and key reacquisition. The old test totals are accurate as harness totals. They overstate coverage if interpreted as unique end-user behaviors.

## Acceptance assessment

Criterion | Status | Basis
---|---|---
F01 standard-user launch and identity | PARTIAL | I1, I4, I6. Separate storage, binaries and activation observed. Standard-user dual GUI launch, registry and shell inventory pending.
F02 independent modules | PARTIAL | Native resource release and synthetic independent slots passed. Persisted intent round-trip tested. Actual GUI synchronization, cancellation and conflicts pending.
F03 local offline core | PARTIAL | Local CLI transfers and synthetic worker ran without account setup. No complete traffic trace or real startup proof.
F04 recovery, export, restore and deletion | PARTIAL | Bounded migration, failed writes, recovery and preference transfer exercised. Four transferable preferences only. Full local purge is manual and unverified.
F05 adapters and platform compatibility | PARTIAL | Existing adapters and platform-independent lifecycle retained. Only the Windows MSVC target is installed. Linux execution pending.
F06 ownership and incremental costs | PARTIAL | Event-driven slot, scoped handles, bounded status input, lazy development job and component measurements. No evidence for full manager or long-session budgets.
Roadmap disposable migration and disjoint file sentinels | VERIFIED | I2 and I6 with disposable files and real CLI processes.
Roadmap unload a test module | VERIFIED | I3 and I5, including native resource reacquisition.
Roadmap simultaneous interactive managers | BLOCKED | B02 and B03 require a disposable desktop.
Automated whole-profile purge | NOT IMPLEMENTED | Current runbook uses manual removal. No destructive CLI introduced.
Live WebView dispatch, assistive technology, power-loss durability | NOT VERIFIED | See B10 and manual checks.

The Phase 00 audit deliverables A01–A04 are historical. Their evidence is preserved in the [trace register](REQUIREMENTS_TRACEABILITY.md). No later implementation gates were reclassified.

## Engineering judgment

The in-process manager and per-worker architecture match ADR 0002. No new dependency, idle loop, resident daemon or parallel renderer was introduced. The entry point still trusts inherited local environment and sibling executable provenance. Conditional platform code retains Frame behavior where possible. Shared hotkey initialization, error reporting, line buffering and per-binary resource linking require continued upstream regression checks.

Review covered handle ownership, native callback data lifetime, lock ordering, settings boundaries, startup and exit, browser routing and supervisor paths. The guard owns new native handles and the file lock. The native test checks a real window destroy, without establishing all error paths or long-term handle stability. Failures to unregister individual shortcuts or destroy a window remain best effort. Worker kill errors are logged and the failed-kill wait is bounded. No assurance that all workers, grandchildren, network tasks, WebView subprocesses or GPU allocations are gone in real desktop scenarios. No evidence of fabricated measurements was found. The former component timing was not reproduced exactly and should not be used as a startup promise.

See [verification](VERIFICATION_REPORT.md), [commands](COMMANDS.md), [measurements](PERFORMANCE_BASELINE.md), [defects](DEFECT_REGISTER.md) and [manual checks](MANUAL_TESTING.md).
