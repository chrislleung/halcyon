# Engineering status · 2026-12-29

**Phase 02 is partial.** Explicit scope covers resource orchestration on phase/02-resource-orchestrator. The uncommitted foundation and its open blockers remain. No merge, release or next-phase approval. See [controls](PHASE_02.md), [ADR](adr/0003-orchestration.md), [R evidence](VERIFICATION_REPORT.md), [measurements](PERFORMANCE_BASELINE.md) and [defects](DEFECT_REGISTER.md).

[R9 remediation](VERIFICATION_REPORT.md) holds merge. Native offline CI passed 556 tests with four ignored, including the separately executed release driver. All 200 synthetic unloads across two runs and six abrupt mock-owner exit checks completed without observed survivors. Eco averaged less CPU and GPU on the matched synthetic workload. The actual minimized development manager exceeded 15 MB even without a renderer. The budget remains unchanged. See [release data](PERFORMANCE_BASELINE.md), [open items](DEFECT_REGISTER.md) and [disposable Windows steps](MANUAL_TESTING.md). No Phase 03 work.

### Historical R8

[Independent review](REVIEW_02.md) holds merge. R8 native Windows CI passed 552 tests with three ignored. Startup now samples the session lock state. Disabled pressure inputs release their gates and skip resource sampling. Development helpers start suspended until job assignment. Invalid performance settings now preserve the original field with modules disabled until explicit repair. Two R8 debug runs completed six synthetic unloads. R8b peaked at 21.55 MB suspended. Suspended GPU counters were unavailable. Physical power, live manager, release P2 and full process cleanup remain outstanding. See B02, B04 and B18-B34.

## Historical Phase 01 status · 2026-12-27

**Phase 01 is PARTIAL and not ready to merge.** The [independent review](REVIEW_01.md) supersedes the initial completion wording. The branch is phase/01-foundation, with uncommitted work on f06192b. [Native CI](VERIFICATION_REPORT.md) passed 530 tests. Sandbox parallel desktop-host failure B01 remains reproducible. [Component measurements](PERFORMANCE_BASELINE.md) do not establish full manager performance.

[Runbook](PHASE_01.md) · [decisions](adr/0002-development-profiles.md) · [traceability](REQUIREMENTS_TRACEABILITY.md) · [open items](DEFECT_REGISTER.md). Complete the disposable dual-manager, traffic, recovery, accessibility, Linux and P2 checks before approval. No Phase 02 work or release authorization.

## Historical Phase 00 status

Phase 00 has a pinned baseline, source audit, Windows builds, native CI evidence, synthetic renderer sample and proposed boundaries. See [verification](VERIFICATION_REPORT.md), [architecture](ARCHITECTURE.md), [decisions](adr/0001-boundaries.md), [limitations](DEFECT_REGISTER.md) and [traceability](REQUIREMENTS_TRACEABILITY.md).

**Conditional readiness for Phase 01 design and isolated development on authorization.** No application changes authorized here. Start with identity injection and side-by-side sentinel tests. Before live manager experiments provision a disposable Windows session per [security model](SECURITY_MODEL.md). Before performance comparisons capture a controlled manager baseline from the pinned build. Keep Phase 02+ out of the foundation change.

Still open are desktop lifecycle and real wallpaper parity, Linux and packaging checks, provider and shell feasibility, distribution review and repeatable performance runs. The sandbox failure and native pass both remain in the record. No release clearance.
