# Product scope

Halcyon is a working name pending clearance. Build an independent, free and open-source Rust-first desktop productivity platform for Windows 11 x64 derived from aliumutidiz/frame-rust. Retain the management experience, upstream formats, controls and Linux functionality where practical. Use an original visual implementation. Ember and other product references convey aesthetics only. No proprietary code, branding, art or reverse-engineered implementation.

The [requirements register](REQUIREMENTS_TRACEABILITY.md) is the normative feature list. IDs remain stable when phases move. Retire IDs with an explanation. Each row defines a separately testable outcome, including all listed variants. The [roadmap](DEVELOPMENT_ROADMAP.md) constrains sequencing. [Deferred work](FUTURE_BACKLOG.md) is excluded from initial delivery.

An ordinary user can keep the native desktop, run only selected features offline, control resource costs, suspend indefinitely and recover safely. Preserve optional online capabilities behind consent. No mandatory account, telemetry, Halcyon backend or ordinary administrator requirement. Support safe deletion, local recovery and export. Respect content and provider rights. No external integration may become a core dependency.

Efficiency is a design constraint from the first change. Avoid Electron, per-widget browsers, continuous idle rendering, duplicate polling, invasive hooks and redundant processes. Use [proposed budgets](PERFORMANCE_BUDGET.md) to drive measured changes. Record inaccessible capabilities explicitly and seek scope review before counting degraded behavior as delivered.
