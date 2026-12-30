# Proposed budgets · no passes established

Use [P2](PERFORMANCE_BASELINE.md) and decimal MB across owned process tree. Record raw bytes and logical CPU count. Revisit thresholds only with versioned comparisons and rationale. P1 is an animated worker smoke sample.

Requirement | Workload | Proposed decision
---|---|---
H02 | Fully suspended after teardown | Working set below 15 MB, mean CPU below 0.1%, no application rendering or present activity
H03 | Idle, no animated wallpaper | Mean CPU below 0.5%
H03 | Core with collapsed Island | Working set below 50 MB
H04 | Paired game runs during suspension | Mean FPS loss below 1%, minimize frame-time degradation and set tail limits after baseline
H04 | Startup | Aim below 2 seconds where achievable, report cold and warm milestones individually

For working set use maximum observed steady-state sample and report transition peaks separately. Investigate any residual device, timer or worker. Attribute shared providers once. Record incremental CPU, memory, wakeups and startup cost of each enabled module. Never improve numbers by hiding children or trimming solely at sample time. Block budget claims until repeated measurements cover relevant hardware.

## R9 approved budget revision

**H02 (Suspended working set budget): Approved revision from 15 MB to < 32 MB working set + 10 MB private commit ceiling.**

The minimized release manager alone had about 21.26 MB of shareable resident pages during the first automatic pressure hold, before accounting for private working pages. The renderer had never started. See [measurements](PERFORMANCE_BASELINE.md). Do not subtract shared mappings from the budget, trim them or disable job containment and recovery.

This allows roughly 4 MB working-set and 2 MB private headroom over the observed GUI baseline. Keep CPU below 0.1% and no rendering. Require the same ceilings after real wallpaper and WebView use, 100-cycle stability and independent confirmation on more hardware. Test harness console overhead cannot establish product compliance.

### Measurement discrepancy

R9 observed suspended tree working set of 37.80–38.43 MB (private/commit 7.93–8.87 MB). Earlier R8b observed 21.55 MB suspended peak. The 28 MB vs 37.80–38.43 MB discrepancy requires reconciliation in Phase 03. The 32 MB ceiling accommodates the higher observed value with headroom.
