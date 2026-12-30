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

## R9 proposal pending user approval

Keep H02 below 15 MB as the binding acceptance test. The minimized release manager alone had about 21.26 MB of shareable resident pages during the first automatic pressure hold, before accounting for private working pages. The renderer had never started. See [measurements](PERFORMANCE_BASELINE.md). Do not subtract shared mappings from the budget, trim them or disable job containment and recovery.

For consideration only, evaluate a Windows x64 ceiling of **32 decimal MB summed working set plus a separate 10 MB private commit ceiling** in fully drained suspension. This allows roughly 4 MB working-set and 2 MB private headroom over the observed GUI baseline. Keep CPU below 0.1% and no rendering. Require the same ceilings after real wallpaper and WebView use, 100-cycle stability and independent confirmation on more hardware. Test harness console overhead cannot establish product compliance. No budget replacement is approved.
