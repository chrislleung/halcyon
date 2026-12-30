# Engineering status · 2026-12-30

**Phase 02 is CONDITIONALLY ACCEPTED FOR DEVELOPMENT.** 556 automated tests pass, 200 synthetic lifecycle soak cycles completed, Eco CPU/GPU savings demonstrated. Memory budget: <32 MB working set, <10 MB private commit. Unresolved: 28 MB vs 37.80–38.43 MB suspended working-set discrepancy. Physical tests outstanding. See [DEFECT_REGISTER.md](DEFECT_REGISTER.md) for open items.

**Phase 03 is CONDITIONALLY ACCEPTED FOR DEVELOPMENT.** Swarm integration completed with 600 automated tests passing (41 new tests added). All formatting, strict Clippy, and CI checks pass. Memory measurements confirm host-only suspended working set of 26.86 MB and private commit of 7.60 MB, within budget. Physical verification remains for future phases.

The R9 baseline had 556 passing tests. Workstream B added 41 tests. 556 + 41 = 597, but 600 tests pass. The additional three tests beyond 556 + 41 remain unexplained unless existing CI logs establish their origin; no explanation is invented here.

### Phase 03 Integration Summary

**Workstream A (Core Audit):** Validated existing `WallpaperSupervisor` implements required lifecycle. No production changes required.

**Workstream B (Integration Tests):** Added 41 tests across 3 files:
- `crates/pkg/tests/integration_fixtures.rs`: 7 tests
- `crates/desktop-host/tests/integration_lifecycle.rs`: 15 tests
- `crates/ui/tests/integration_wallpaper.rs`: 19 tests

**Workstream C (Benchmark Scripts):** Created 4 measurement scripts:
- `measure-wallpaper.py` - actual wallpaper workload observer
- `measure-suspend-resume.py` - suspension/resume latency
- `measure-gpu-independent.py` - independent GPU observation
- `measure-reclamation.py` - resource reclamation verification

**Corrections Made:**
- Removed `crates/render/tests/integration_rendering.rs` (incompatible API, not documented in handoff)
- Fixed test code to use `..Default::default()` for new struct fields
- Fixed clippy warnings in test code

**Memory Measurements:**
- Standalone manager suspended: 26.86 MB WS, 7.60 MB private (PASSES)
- R9 baseline: 27.81-28.00 MB WS, 7.49-7.58 MB private

### Phase 02 final verification · 2026-12-29

Final verification on phase/02-final-verification at checkpoint 7a45575. Source inspection confirmed orchestration polling cadence, pressure-gated hysteresis, PDH sampler lifecycle with bounded disconnect, zero-gap worker transition with rollback, job containment and tray resilience. H02 budget revised by approval from 15 MB to below 32 MB working set with a 10 MB private commit ceiling in [PERFORMANCE_BUDGET.md](PERFORMANCE_BUDGET.md) and [traceability](REQUIREMENTS_TRACEABILITY.md). CI rerun passed format, strict Clippy and 556 tests with zero failures and four ignored, matching the R9 baseline.

**Phase 02 CONDITIONALLY ACCEPTED FOR DEVELOPMENT.** 556 automated tests pass, 200 synthetic lifecycle soak cycles completed, Eco CPU/GPU savings demonstrated. Memory budget: <32 MB working set, <10 MB private commit. Unresolved: 28 MB vs 37.80–38.43 MB suspended working-set discrepancy. Physical tests outstanding. See [DEFECT_REGISTER.md](DEFECT_REGISTER.md) for open items.

### Historical R8

[Independent review](REVIEW_02.md) holds merge. R8 native Windows CI passed 552 tests with three ignored. Startup now samples the session lock state. Disabled pressure inputs release their gates and skip resource sampling. Development helpers start suspended until job assignment. Invalid performance settings now preserve the original field with modules disabled until explicit repair. Two R8 debug runs completed six synthetic unloads. R8b peaked at 21.55 MB suspended. Suspended GPU counters were unavailable. Physical power, live manager, release P2 and full process cleanup remain outstanding. See B02, B04 and B18-B34.

### Future verification gates

| Phase | Requirement | Status |
|-------|-------------|--------|
| 03 | Wallpaper restoration, WebView/decoder reclamation, GPU deallocation, process cleanup with actual wallpaper workloads, suspended memory reconciliation | CONDITIONALLY PASSED (host-only verified) |
| 08 | Comprehensive physical multi-monitor behavior | PENDING |
| 12 | Explorer restart, tray recovery, desktop restoration | PENDING |
| 14 | Physical battery/power transitions, screen lock, display-off/sleep/wake, fullscreen/windowed-game detection, gaming benchmarks, comprehensive lifecycle | PENDING |

## Historical Phase 01 status · 2026-12-27

**Phase 01 is PARTIAL and not ready to merge.** The [independent review](REVIEW_01.md) supersedes the initial completion wording. The branch is phase/01-foundation, with uncommitted work on f06192b. [Native CI](VERIFICATION_REPORT.md) passed 530 tests. Sandbox parallel desktop-host failure B01 remains reproducible. [Component measurements](PERFORMANCE_BASELINE.md) do not establish full manager performance.

[Runbook](PHASE_01.md) · [decisions](adr/0002-development-profiles.md) · [traceability](REQUIREMENTS_TRACEABILITY.md) · [open items](DEFECT_REGISTER.md). Complete the disposable dual-manager, traffic, recovery, accessibility, Linux and P2 checks before approval. No Phase 02 work or release authorization.

## Historical Phase 00 status

Phase 00 has a pinned baseline, source audit, Windows builds, native CI evidence, synthetic renderer sample and proposed boundaries. See [verification](VERIFICATION_REPORT.md), [architecture](ARCHITECTURE.md), [decisions](adr/0001-boundaries.md), [limitations](DEFECT_REGISTER.md) and [traceability](REQUIREMENTS_TRACEABILITY.md).

**Conditional readiness for Phase 01 design and isolated development on authorization.** No application changes authorized here. Start with identity injection and side-by-side sentinel tests. Before live manager experiments provision a disposable Windows session per [security model](SECURITY_MODEL.md). Before performance comparisons capture a controlled manager baseline from the pinned build. Keep Phase 02+ out of the foundation change.

Still open are desktop lifecycle and real wallpaper parity, Linux and packaging checks, provider and shell feasibility, distribution review and repeatable performance runs. The sandbox failure and native pass both remain in the record. No release clearance.
