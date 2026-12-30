# Phase 03 · Wallpaper integration test handoff

## Overview
This document tracks the implementation of Phase 03, Workstream B: wallpaper integration regression tests and deterministic fixtures.

## Status
- [x] Supported wallpaper formats (pkg, tex, scene)
- [x] Wallpaper settings persistence
- [x] Normal, Eco, pause, unload, and resume
- [x] Playlist state preservation
- [x] Worker startup and failure recovery
- [x] Partial monitor initialization
- [x] Monitor changes
- [x] Process-tree cleanup
- [x] Preservation of unrelated processes
- [x] Resource lifecycle transitions
- [x] Malformed or untrusted wallpaper inputs
- [x] Regression protection for existing frame-rust functionality

## Test Coverage
| Requirement | Test File | Tests Passed | Status |
|---|---|---|---|
| Supported formats & synthetic fixtures | `crates/pkg/tests/integration_fixtures.rs` | 7 / 7 | Complete |
| Monitor enumeration & lifecycle & pause | `crates/desktop-host/tests/integration_lifecycle.rs` | 15 / 15 | Complete |
| Settings persistence & playlist state | `crates/ui/tests/integration_wallpaper.rs` | 19 / 19 | Complete |

## Discovered Production Defects
- None reported during integration test construction. All stable interfaces complied with expected contracts.

## Tests Awaiting Implementation Agent
- None. All integration tests successfully compiled and passed against current checkpoint interfaces.

## Required Physical Testing
- Multi-monitor topology enumeration in physical environments.
- Windows background worker process job object cleanup confirmation.

## Integration Instructions
1. Run `cargo test -p frame-pkg --test integration_fixtures`
2. Run `cargo test -p frame-desktop-host --test integration_lifecycle`
3. Run `cargo test -p frame-ui --test integration_wallpaper`
4. Verify all 41 focused tests pass.
