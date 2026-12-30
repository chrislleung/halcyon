# Halcyon Development Instructions

**READ FIRST:** This file and [@AGENTS.md](AGENTS.md) authorize development work. AGENTS.md contains the engineering instructions; this file preserves key requirements and references AGENTS.md for detailed guidance.

## Current Context

- **Branch:** Current HEAD — inspect via `git branch` and `git log`
- **Starting commit:** Current HEAD at this session's start
- **Phase:** Inspect [PROGRESS.md](docs/halcyon/PROGRESS.md) at task start

## Development Infrastructure

### Multi-Agent Development

This repository is configured for persistent multi-agent development using Claude Code with isolated Git worktrees and the FreeLLMAPI gateway.

**Subagents are available at** `.claude/agents/` — use custom names as delegate targets, not slash commands:

- `rust-implementer` — Rust and native Windows implementation
- `regression-tester` — Automated tests and acceptance verification
- `performance-engineer` — Measurement tooling and benchmark methodology
- `security-reviewer` — Read-only security reviews
- `documentation-engineer` — Engineering documentation maintenance

### Worktree Policy

- Worktrees branch from current local HEAD, NOT from remote default `main`
- Halcyon's `main` branch is intentionally maintained as an upstream mirror
- Use isolated worktrees for modifying code
- Preserve all uncommitted work
- Do not commit, push, merge, or delete worktrees without authorization
- Each writing agent must report: starting commit, worktree path, modified files, verification results

### Orchestration Rules

1. Verify current phase and starting commit before delegation
2. Assign exclusive file ownership per worker
3. Establish shared interface contracts before parallel implementation
4. Avoid duplicate architectural exploration
5. Avoid simultaneous edits to the same production files
6. Avoid concurrent full workspace builds
7. Never run performance benchmarks during compilation or application workloads
8. Use separate development profiles
9. Consolidate worker handoffs through the lead agent
10. Run cumulative verification after integrating changes

### Model Configuration

Subagent models use `inherit` — delegate to the lead model unless an explicitly configured alternative is available.

## Architecture Preservation

### Core Requirements

- Preserve the manager and wallpaper suite
- Prefer small upstream-compatible adapters, modular event-driven Rust, shared providers
- Maintain bounded memory and lazy resources
- Follow workspace lints
- Document unsafe invariants with `// SAFETY:` comments
- Own native handles through RAII

### Module Ownership Map

See `AGENTS.md` for current module ownership assignments.

### Wallpaper Lifecycle

See `AGENTS.md` for current wallpaper lifecycle patterns.

## Security Model

- Inspect [SECURITY_MODEL.md](docs/halcyon/SECURITY_MODEL.md) at task start
- Report issues privately per [SECURITY.md](SECURITY.md)
- Use disposable environments for interactive testing

## Testing Requirements

- Run `cargo xtask ci` (format, strict Clippy, full test suite)
- Memory budget: <32 MB working set, <10 MB private commit
- Pass automated tests — label synthetic vs physical separately
- Report open defects in [DEFECT_REGISTER.md](docs/halcyon/DEFECT_REGISTER.md)

## Git Workflow

- Fork and branch: `fix/...` or `feat/...` in your fork
- Stay up to date: rebase/merge `main`, run `cargo xtask ci` before PR
- Allow maintainer edits for clean merge conflicts
- One fix or feature per PR
- End commits with: `Co-Authored-By: Claude Code <noreply@anthropic.com>`

## License

`GPL-3.0-only`. Contributions will be licensed under GPL-3.0-only. Preserve notices, attribution, and clean-room boundaries.

## Quick Reference Commands

```powershell
# Run all CI checks
cargo xtask ci

# Build release
cargo build --release

# Run specific tests
cargo test --workspace

# Format check
cargo fmt --all -- --check

# Clippy strict lint
cargo clippy --workspace --all-targets -- -D warnings
```

See [AGENTS.md](AGENTS.md) for complete engineering instructions, [ARCHITECTURE.md](docs/halcyon/ARCHITECTURE.md) for technical details, and [CONTRIBUTING.md](CONTRIBUTING.md) for development setup.

## Phase Verification — Inspect at Task Start

Before each task, inspect:
- Current branch: `git branch --show-current`
- Starting commit: `git rev-parse HEAD`
- Phase status: [PROGRESS.md](docs/halcyon/PROGRESS.md)
- Requirements traceability: [REQUIREMENTS_TRACEABILITY.md](docs/halcyon/REQUIREMENTS_TRACEABILITY.md)
- Open defects: [DEFECT_REGISTER.md](docs/halcyon/DEFECT_REGISTER.md)