# Windows workspace relocation verification · 2026-12-29

Scope was local verification on `phase/02-resource-orchestrator`. Phase 02 implementation remains paused. The [R8 review](REVIEW_02.md) and [open defects](DEFECT_REGISTER.md) still govern merge readiness.

## Repository and preservation

* `D:\projects\halcyon` is the sole registered worktree. Git metadata lives under its own `.git`. Full fsck passed. HEAD is `f06192b2e2bab2151b9cd30eada92bef61f6a443` (v3.5.0), with 971 reachable commits and a non-shallow history. The local Phase 00 and 01 refs point to the same commit. Phase 02 has no tracking branch.
* Fetch and push URLs point to GitHub repositories `chrislleung/halcyon` (origin) and `aliumutidiz/frame-rust` (upstream) over HTTPS. No remote access was attempted.
* The supplied OneDrive Desktop path was absent. The matching checkout was at `C:\Users\CL\projects\halcyon`. Its branch, HEAD, history count and untracked file list matched. All 372 tracked, non-ignored untracked and instruction files checked before edits matched by SHA-256. Initial state was 40 modified, 35 untracked, nothing staged. Preserve the working tree including untracked files. Git history alone lacks this work.
* The 42 original top-level target files and 58 text, log, CSV and error files in phase and review directories matched the C: copies. Historical reports and measurements were left intact.

## Paths and corrections

No source or configuration edits were needed. Checked both old roots across the working tree including hidden configuration, scripts, fixtures, profiles and benchmark tooling. Checked Cargo configuration, environment overrides and available VS Code settings. VS Code retains separate historical C: and current D: workspace records. There is no repository-local VS Code override. The benchmark script resolves the repo from its own directory and validates target and executable paths.

Cargo metadata resolved both default output directories to the repository's `target`. For this run, both resolved to `target/audit00-ci` under D: using the existing PowerShell convention. No persistent environment changes. Rust and Cargo 1.101.0, stable x86_64-pc-windows-msvc, rustfmt 1.12.0, Clippy 0.1.101, VS 2022 Build Tools (MSVC 14.44.35207) and Windows SDK resource compilers 22621 and 26100 were present.

* Copied foundation and UI library test executables embedded the old checkout, including the development executable path. Set aside the stale variants under ignored `target/relocation-check` and rebuilt the selected tests. Only use newly selected Cargo executables. The same directory retains an extra copy of a regenerated UI binary test.
* Cached build-script output still emitted ten C: resource and native link directives. Set aside six run fingerprints for frame-ui, frame-tools, rquickjs-sys and webview2-com-sys in the CI cache. Rebuilt with Cargo and rechecked the generated directives. All ten now resolve on D:. No full clean.
* Some dependency dep-info and 28 other build-script root records retain old paths. No old workspace path remained in CI build-script Cargo directives. Inactive release, audit00 and static caches also contain historical paths. Before reusing those caches, check their build-script link directives and embedded executable paths, refresh affected packages and verify the release build separately. No release or performance claims here.

## Verification and disposition

From the repository root, use a fresh PowerShell process with the following process-local settings. The recorded run used `target/relocation-check` for disposable data. Use a fresh directory for repeats.

```powershell
$env:CARGO_TARGET_DIR = "$PWD\target\audit00-ci"
$env:CARGO_NET_OFFLINE = "true"
$base = (New-Item -ItemType Directory -Path "$PWD\target\relocation-$([guid]::NewGuid())").FullName
$env:TEMP = $env:TMP = $env:APPDATA = $env:LOCALAPPDATA = $base
cargo metadata --locked --offline --no-deps --format-version 1
cargo build --workspace --locked
cargo test --locked --workspace --no-run
cargo xtask ci
```

The locked build, test compilation, JS syntax check (`node --check crates/ui/assets/app.js`) and `git diff --check` passed. Native Windows CI passed before and after the native cache refresh, including format check, strict all-target workspace Clippy and workspace tests. The final log is `target/relocation-final-ci.log`. Both it and `target/02r8ci.log` give **552 passed, 0 failed, 3 ignored** when excluding the three nested filtered child summaries. The ignored cases are two opt-in measurements and the live updater. The final CI debug executable scan found no old checkout string.

The isolated process fixture passed with its own development profile, disposable settings, import/export and unchanged Frame sentinel. No interactive manager, installer, production profile, live updater, Linux run or physical power transition was exercised. The prior 75 changed and untracked files retained their initial hashes. This report is the only new non-ignored file. The Windows development workspace is ready for Phase 02 to resume when authorized.
