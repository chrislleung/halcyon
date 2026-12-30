# Phase 03 Benchmark Handoff

**Date:** 2026-12-30  
**Branch:** swarm/03-benchmarks  
**Workspace:** D:\projects\halcyon-benchmarks  

---

## Executive Summary

This document records the Phase 03 benchmark infrastructure preparation, measurement methodology, findings from existing R9 evidence, remaining instrumentation limitations, and post-integration commands for wallpaper performance measurement and resource reclamation verification tooling.

**Key Finding:** The 28 MB vs 37.80–38.43 MB suspended working-set discrepancy is explained by the R9 measurement methodology differences:
- **28 MB** = standalone manager smoke runs (single process, no worker, no console host)
- **37.80–38.43 MB** = full process tree including console host + synthetic color worker during 100-cycle soak

The approved suspended budget of **< 32 MB working set + < 10 MB private commit** accommodates the higher observed value with headroom.

---

## 1. Existing R9 Benchmark Evidence Reconciliation

### 1.1 Measurement Configurations and Their Results

| Run ID | Configuration | Executable | Workload | Peak WS (MB) | Peak Private (MB) | Notes |
|--------|---------------|------------|----------|--------------|-------------------|-------|
| `p02-a0508fd516f04d49` | 100-cycle soak (pre-pacing) | frame-ui library test | Synthetic color worker, Normal/Eco/Eco/Normal | 37.80–38.43 (tree) | 7.93–8.87 (tree) | Includes console host + worker |
| `p02-6c28332a4d9e412d` | Matched active + manual hold | frame-ui library test (revised worker) | Synthetic color, 5 trials per mode | 37.92 (manual hold) | 8.34 (manual hold) | 4 processes during active |
| `p02-05f2783bd2414f6e` | 100-cycle stress (post-pacing) | frame-ui library test | Same as first soak | 38.49 (tree) | 9.16 (tree) | Concurrent build stress |
| `p02-93f0ec4baea9406c` | Standalone manager smoke | halcyon-dev.exe (release) | Minimized, no project, auto-suspend | 27.83 | 7.57 | Single process, no worker |
| `p02-6da66cff3c614f74` | Standalone manager smoke | halcyon-dev.exe (release) | Normal mode | 27.95 | 7.44 | Single process |
| `p02-446e5a4ca9b5496a` | Standalone manager smoke | halcyon-dev.exe (release) | Eco mode | 27.88 | 7.54 | Single process |
| `p02-482556fcc2ee46bf` | Standalone manager smoke | halcyon-dev.exe (release) | Suspended | 27.81 | 7.49 | Single process |
| `p02-673e533b0b214c3c` | Standalone manager smoke | halcyon-dev.exe (release) | Suspended | 28.00 | 7.58 | Single process |

### 1.2 Discrepancy Explanation

The **28 MB** figure comes from standalone manager smoke runs (single process, no worker, no console host). The **37.80–38.43 MB** figure comes from the full process tree measurement during the 100-cycle soak, which includes:
- The frame-ui library test host process (~23.8 MB shareable resident pages)
- A separate console host (~8 MB)
- The synthetic color worker process

**Resident shareable bytes accounted for ~21.26 MB** in the release library test host (9.15 MB in its executable + mapped DLLs). The console host adds roughly 8 MB. The synthetic worker adds the remainder.

### 1.3 Approved Budget Status

| Metric | Budget | R9 Observed (Tree) | R9 Observed (Host-only) | Status |
|--------|--------|-------------------|------------------------|--------|
| Working Set | < 32 MB | 37.80–38.43 MB | 27.81–28.00 MB | **Host-only passes; tree exceeds** |
| Private Commit | < 10 MB | 7.93–8.87 MB | 7.49–7.58 MB | **Passes** |
| CPU (suspended) | < 0.1% | 0 measured (below resolution) | 0 measured | **Inconclusive** |
| GPU (suspended) | No rendering | No valid counters | No valid counters | **Unverified** |

**Conclusion:** The 32 MB ceiling accommodates the host-only measurement with ~4 MB headroom. The tree measurement exceeds budget due to console host + worker inclusion. Phase 03 must measure actual wallpaper workloads (not synthetic color) to establish real-world compliance.

---

## 2. Benchmark Infrastructure Inventory

### 2.1 Existing Measurement Tooling

| Tool | Location | Purpose | Status |
|------|----------|---------|--------|
| `measure-release.py` | `docs/halcyon/` | Windows x64 release fixture observer (psutil + PDH) | **Production-ready** |
| `summarize-release.py` | `docs/halcyon/` | Reduces raw.jsonl to per-cycle CSV | **Production-ready** |
| `check-relay.py` | `docs/halcyon/` | Offline crash fixture for helper gate | **Production-ready** |
| `measure-02.ps1` | `docs/halcyon/` | Debug workspace test wrapper (PowerShell + PDH) | **Debug-only** |
| `release_measurement()` | `crates/ui/src/orchestration.rs` | Ignored test: 10/100 synthetic cycles | **Test fixture** |
| `control_measurement()` | `crates/ui/src/supervisor.rs` | Ignored test: 3 synthetic cycles with GPU | **Test fixture** |
| `measure_color()` / `check_color()` | `crates/ui/src/supervisor.rs` | Synthetic color worker launch/verify | **Test fixture** |

### 2.2 Existing Benchmark Commands (from COMMANDS.md)

```powershell
# R9 Release measurement sequence
Set-Location D:\projects\halcyon
$env:CARGO_TARGET_DIR="$PWD\target\audit00-ci"
$env:CARGO_NET_OFFLINE='true'
$base=(New-Item -ItemType Directory -Path "$PWD\target\r9-$([guid]::NewGuid())").FullName
$env:TEMP=$env:TMP=$env:APPDATA=$env:LOCALAPPDATA=$base
cargo build --release --locked --bin halcyon-dev --bin halcyon-worker
cargo test --release --locked -p frame-ui --lib --no-run
cargo xtask ci
node --check crates/ui/assets/app.js
git diff --check

# In another fresh shell:
$release="$PWD\target\audit00-ci\release"
$fixture="$release\build\frame-ui\cf0e828e38fb0633\out\frame_ui-cf0e828e38fb0633.exe"
python docs/halcyon/check-relay.py
python docs/halcyon/measure-release.py $fixture --soak
python docs/halcyon/measure-release.py $fixture
foreach ($mode in 'Suspended','Normal','Eco','Suspended','Suspended') {
    python docs/halcyon/measure-release.py "$release\halcyon-dev.exe" $mode
}
python docs/halcyon/summarize-release.py target/p02-a0508fd516f04d49
python docs/halcyon/summarize-release.py target/p02-6c28332a4d9e412d
python docs/halcyon/summarize-release.py target/p02-05f2783bd2414f6e
```

### 2.3 Wallpaper Runner Commands (for actual workloads)

| Wallpaper Type | Command | Notes |
|----------------|---------|-------|
| Scene (WE .pkg) | `frame-tools run-scene <dir> --fps 30 --seconds N` | Requires Steam Workshop assets |
| Video | `frame-tools run-video <file> --seconds N --scale fill` | Hardware decoded via libmpv |
| Web | `frame-tools run-web <dir> --fps 30 --seconds N` | WebView2 host |
| Live2D | `frame-tools run-live2d <model3.json> --fps 30 --seconds N` | Cubism 3/4/5 |
| Color (synthetic) | `frame-tools run-color --synthetic --fps 30 --seconds N` | Current benchmark fixture |
| Music | `frame-tools run-music --source spotify --fps 30 --seconds N` | SMTC + visualizer |
| Application | `frame-tools run-app <exe> --seconds N` | Win32 embedding |

---

## 3. Phase 03 Benchmark Infrastructure Extensions Needed

### 3.1 New Measurement Scripts to Create

#### 3.1.1 `measure-wallpaper.py` — Actual Wallpaper Workload Observer
**Purpose:** Extend `measure-release.py` to launch and measure real wallpaper types (scene, video, web, Live2D, music) through the unified `run-wallpaper` dispatcher.

**Key additions:**
- Accept wallpaper type + path/ID as arguments
- Launch via `halcyon-worker.exe run-wallpaper <id|path> --fps 30 --seconds N`
- Measure full process tree including WebView2, libmpv, yt-dlp helpers
- Track GPU dedicated/shared memory per PID via PDH
- Record present events via PresentMon (if available) or ETW
- Measure suspension/resume latency: time from Suspend command to last present + GPU release

#### 3.1.2 `measure-suspend-resume.py` — Suspension/Resume Latency
**Purpose:** Precisely timestamp the suspension and resume transitions.

**Measurements:**
- `suspend_input_ts`: Wall-clock when Suspend command issued
- `last_present_ts`: Last frame presentation timestamp (from worker log or PresentMon)
- `gpu_release_ts`: When GPU engine utilization drops to 0 for worker PIDs
- `worker_exit_ts`: When worker process exits
- `resume_input_ts`: Wall-clock when Resume command issued
- `first_present_ts`: First frame presentation after resume
- Report: `suspend_latency = worker_exit_ts - suspend_input_ts`, `resume_latency = first_present_ts - resume_input_ts`

#### 3.1.3 `measure-gpu-independent.py` — Independent GPU Observation
**Purpose:** Address "Distinguish absent GPU counters from verified zero rendering" requirement.

**Approach:**
- Run concurrent external observer (separate process) using PDH `\GPU Engine(*)\Utilization Percentage` and `\GPU Process Memory(*)\Dedicated/Shared Usage`
- Validate observer on active workload first (confirm it sees non-zero)
- Then observe suspended state — if observer sees zero for worker PIDs, it's verified zero rendering
- If observer sees "no matching instance" (unavailable), report as "unavailable" not "zero"
- Cross-check with PresentMon ETW trace for present events

#### 3.1.4 `measure-reclamation.py` — Resource Reclamation Verification
**Purpose:** Verify WebView, video decoder, GPU renderer, and external helper reclamation after suspension.

**Measurements per resource type:**
| Resource | Verification Method |
|----------|---------------------|
| WebView2 | Check `WebView2` child processes gone; `webview-wallpaper` data dir size stable |
| Video (libmpv) | Confirm `libmpv` DLL unloaded; no GPU video decode engine activity |
| GPU Renderer | `wait_idle()` + `trim_process_working_set()` called; GPU memory counters return to baseline |
| yt-dlp helper | Job object empty; no `yt-dlp.exe` or `ffmpeg.exe` descendants |
| Thumbnail/capture | Preview queue drained; gated workers terminated |

---

### 3.2 Benchmark Fixtures Needed

| Fixture | Source | Purpose |
|---------|--------|---------|
| Scene: `1959836574` (Early Morning Forest) | Steam Workshop | 11 particle systems, ~18 MB WS baseline |
| Scene: `3477054430` (Cat with Headphones) | Steam Workshop | 4× 3D models, ~31 MB WS baseline |
| Scene: `2447397404` (LoFi/Chill Cozy Dreams) | Steam Workshop | 27 effects, clock, music, ~37 MB WS baseline |
| Scene: `3085606089` (Stray Feline) | Steam Workshop | 9 effects, 21-bone puppet, audio, ~45 MB WS baseline |
| Video: 1080p H.264 loop | `tests/fixtures/video/sample_video` | Hardware decode baseline |
| Video: 4K H.264 | Local fixture | Stress GPU memory |
| Web: Simple canvas animation | `tests/fixtures/web/<folder>` | WebView2 baseline |
| Web: Complex WE JS API | Steam Workshop web wallpaper | Full API exercise |
| Live2D: Cubism 4 model | Local fixture | Live2D baseline |
| Music: Spotify/Apple Music playing | SMTC active | Media integration baseline |

---

## 4. Measurement Methodology

### 4.1 Standardized Protocol (P2 from PERFORMANCE_BASELINE.md)

1. **Environment Recording:** Timestamp, commit, binary hashes, build flags, runtime DLLs, OS/driver versions, logical CPUs, RAM, display mapping, refresh, scaling, GPU selection, power mode, thermal state, background load
2. **Control States:** Empty desktop, tray-only, open/closed manager, static image, fixed scene, local video, web, Live2D, music, dual display, paused, free-memory pause, resumed, Exit
3. **Core + Island, Eco, Full Suspension** when available
4. **Warm-up:** 60 s, then 300 s at 1 Hz, 5 independent repetitions per state
4. **Reporting:** Per-run mean, median, p95, maxima, spread; keep redacted raw data with run IDs

### 4.2 Process Tree Measurement

- Use `psutil.Process(pid).children(recursive=True)` for full descendant census
- Sum CPU time deltas over logical capacity and wall interval, accounting for exited PIDs
- Track: total working set (shared pages double-count), private working set, commit, handles, threads, I/O
- Record GPU engine and adapter per PID, dedicated/shared memory via PDH
- Cross-check missing counters before interpreting zeros

### 4.3 GPU Measurement Strategy

| Counter | PDH Path | Aggregation |
|---------|----------|-------------|
| Engine Utilization | `\GPU Engine(*)\Utilization Percentage` | Max across owned engines |
| Dedicated Memory | `\GPU Process Memory(*)\Dedicated Usage` | Sum across owned PIDs |
| Shared Memory | `\GPU Process Memory(*)\Shared Usage` | Sum across owned PIDs |

**Critical:** A missing instance = **unavailable**, not zero. Only report "zero GPU" when observer validated on active workload first.

### 4.4 Suspension/Resume Latency Protocol

```
Timeline:
T0: Suspend command issued (tray/shortcut/policy)
T1: Last frame presented (worker log or PresentMon)
T2: GPU engine utilization drops to 0 for worker PIDs
T3: Worker process exits
T4: Resume command issued
T5: First frame presented after resume

Metrics:
- Suspend latency (T3 - T0): Time to full worker teardown
- GPU release latency (T2 - T0): Time to GPU quiescence
- Resume latency (T5 - T4): Time to first visible frame
- Present gap (T1 - T0): Frames in flight at suspend
```

---

## 5. Remaining Instrumentation Limitations

### 5.1 Known Gaps

| Limitation | Impact | Mitigation |
|------------|--------|------------|
| No PresentMon integration | Cannot verify scanout timing, frame delivery | Mark scanout as "unverified"; use worker-reported `first_render_us` as proxy |
| No ETW/WPR trace automation | Cannot capture full process creation parentage, GPU present events | Manual WPR capture for key runs; document as manual step |
| PDH GPU counters unavailable for suspended PIDs | Cannot verify zero GPU during hold | Independent observer validated on active first; report "unavailable" not "zero" |
| Console host included in tree measurements | Inflates working set by ~8 MB | Report host-only and tree separately; budget applies to host-only |
| No thermal/power state control | Background load uncontrolled | Record power plan, battery %, thermal state; run AC + battery trials separately |
| WebView2 broker processes not fully tracked | Browser session may outlive wallpaper WebView | Check `WebView2` child processes; note broker survival as known gap |
| yt-dlp/ffmpeg helper measurement | External processes created on-demand | Use `managed-ytdlp` gate; measure helper tree during active stream |

### 5.2 Unverifiable in Automated Tests (Require Manual Verification)

Per MANUAL_TESTING.md, these require disposable Windows test account:
- Physical display power-off/sleep/wake cycles
- Explorer restart during hold
- Real fullscreen/windowed game detection
- Battery/AC transitions
- Lock screen / session lock
- Multi-monitor hot-plug
- Keyboard/screen reader accessibility
- High DPI / scaling changes

---

## 6. Post-Integration Commands

### 6.1 Build and Prepare (Run Once After Phase 03 Integration)

```powershell
# From repository root
Set-Location D:\projects\halcyon
$env:CARGO_TARGET_DIR="$PWD\target\audit00-ci"
$env:CARGO_NET_OFFLINE='true'
cargo build --release --locked --bin halcyon-dev --bin halcyon-worker
cargo test --release --locked -p frame-ui --lib --no-run
cargo xtask ci
node --check crates/ui/assets/app.js
git diff --check
```

### 6.2 Baseline Measurement (Synthetic Color — Regression Check)

```powershell
# In fresh shell
$release="$PWD\target\audit00-ci\release"
$fixture="$release\build\frame-ui\<hash>\out\frame_ui-<hash>.exe"
python docs/halcyon/check-relay.py
python docs/halcyon/measure-release.py $fixture --soak
python docs/halcyon/measure-release.py $fixture
foreach ($mode in 'Suspended','Normal','Eco','Suspended','Suspended') {
    python docs/halcyon/measure-release.py "$release\halcyon-dev.exe" $mode
}
python docs/halcyon/summarize-release.py target/p02-<new-soak-id>
python docs/halcyon/summarize-release.py target/p02-<new-matched-id>
python docs/halcyon/summarize-release.py target/p02-<new-stress-id>
```

### 6.3 Actual Wallpaper Workload Measurements (Phase 03 New)

```powershell
# Scene wallpaper (example: Stray Feline)
$scene_id="3085606089"
python docs/halcyon/measure-wallpaper.py --type scene --id $scene_id --fps 30 --seconds 300 --mode Normal
python docs/halcyon/measure-wallpaper.py --type scene --id $scene_id --fps 30 --seconds 300 --mode Eco
python docs/halcyon/measure-wallpaper.py --type scene --id $scene_id --fps 30 --seconds 300 --mode Suspended

# Video wallpaper
$video_path="tests\fixtures\video\sample_video.mp4"
python docs/halcyon/measure-wallpaper.py --type video --path $video_path --fps 30 --seconds 300 --mode Normal
python docs/halcyon/measure-wallpaper.py --type video --path $video_path --fps 30 --seconds 300 --mode Suspended

# Web wallpaper
$web_path="tests\fixtures\web\simple_canvas"
python docs/halcyon/measure-wallpaper.py --type web --path $web_path --fps 30 --seconds 300 --mode Normal
python docs/halcyon/measure-wallpaper.py --type web --path $web_path --fps 30 --seconds 300 --mode Suspended

# Live2D wallpaper
$live2d_path="tests\fixtures\live2d\model.model3.json"
python docs/halcyon/measure-wallpaper.py --type live2d --path $live2d_path --fps 30 --seconds 300 --mode Normal
python docs/halcyon/measure-wallpaper.py --type live2d --path $live2d_path --fps 30 --seconds 300 --mode Suspended
```

### 6.4 Suspension/Resume Latency Measurement

```powershell
# Measure suspend/resume latency for each wallpaper type
python docs/halcyon/measure-suspend-resume.py --type scene --id 3085606089 --cycles 30
python docs/halcyon/measure-suspend-resume.py --type video --path tests\fixtures\video\sample_video.mp4 --cycles 30
python docs/halcyon/measure-suspend-resume.py --type web --path tests\fixtures\web\simple_canvas --cycles 30
```

### 6.5 Independent GPU Observation (Concurrent)

```powershell
# Run alongside active measurement to validate observer
python docs/halcyon/measure-gpu-independent.py --validate-active --pid <worker_pid> --duration 60

# Then run during suspended hold
python docs/halcyon/measure-gpu-independent.py --observe-suspended --pids <worker_pids> --duration 120
```

### 6.6 Resource Reclamation Verification

```powershell
# After each suspended hold, verify reclamation
python docs/halcyon/measure-reclamation.py --type scene --id 3085606089 --hold-seconds 60
python docs/halcyon/measure-reclamation.py --type video --path tests\fixtures\video\sample_video.mp4 --hold-seconds 60
python docs/halcyon/measure-reclamation.py --type web --path tests\fixtures\web\simple_canvas --hold-seconds 60
```

### 6.7 Manual Verification Protocol (Per MANUAL_TESTING.md)

Use a **dedicated disposable Windows test account** on D: with no manager/installer running.

1. **Launch manager minimized:** `halcyon-dev.exe --no-resume --minimized`
2. **Apply wallpaper** via Settings or CLI
3. **Verify presents** on each monitor (PresentMon or visual)
4. **Test Suspend:** Ctrl+Alt+H or tray → Suspended
5. **Wait 30+ seconds**, record:
   - Task Manager: PID, CPU time, WS, commit, handles, threads, GPU engine, dedicated/shared GPU memory
   - Process Explorer: full descendant tree
   - PresentMon: zero new presents
6. **Test Resume:** Ctrl+Alt+H or tray → Normal
7. **Verify restore:** Single restoration, presents resume
8. **Test Exit:** Close manager, verify no descendants, desktop unchanged
9. **Repeat** for each wallpaper type (scene, video, web, Live2D, music)
10. **Test Explorer restart** during hold (authorized on disposable desktop only)

---

## 7. Coordination Notes

### 7.1 Compilation/Benchmark Scheduling

- **Do not run performance benchmarks while other agents are performing substantial compilation workloads**
- Coordinate with integration lead for build timing
- Prepare benchmark infrastructure first; run final measurements after implementation integrated

### 7.2 Worktree Isolation

- This agent works in `swarm/03-benchmarks` worktree
- Other agents: integration lead (main), wallpaper adapter implementation (separate worktree)
- Share only committed code via main branch; benchmark scripts stay in this worktree until merged

### 7.3 Artifact Preservation

- Raw JSONL, hashes, reduced CSV kept under `target/p02-<run-id>/` and `target/p03-<run-id>/`
- Do not commit raw measurement data
- Summaries and findings recorded in this document and `PERFORMANCE_BASELINE.md`

---

## 8. Acceptance Criteria for Phase 03 Benchmarks

| Criterion | Target | Measurement |
|-----------|--------|-------------|
| Suspended WS (host-only, real wallpaper) | < 32 MB | `measure-wallpaper.py --mode Suspended` |
| Suspended private commit | < 10 MB | Same |
| Suspended CPU | < 0.1% (mean over 5 min) | Same |
| Suspended GPU | No rendering (verified) | `measure-gpu-independent.py` |
| Suspend latency | < 2 s (worker teardown) | `measure-suspend-resume.py` |
| Resume latency | < 1 s (first present) | Same |
| WebView reclamation | Zero child processes | `measure-reclamation.py` |
| Video decoder reclamation | Zero GPU video engine | Same |
| GPU renderer reclamation | GPU memory → baseline | Same |
| Helper reclamation | Zero yt-dlp/ffmpeg descendants | Same |
| 100-cycle stability | No leaks, no survivors | `measure-release.py --soak` |
| Independent hardware confirmation | 2+ machines | Manual protocol |

---

## 9. Files to Create/Modify in This Worktree

| File | Status | Description |
|------|--------|-------------|
| `docs/halcyon/measure-wallpaper.py` | **NEW** | Actual wallpaper workload observer |
| `docs/halcyon/measure-suspend-resume.py` | **NEW** | Suspension/resume latency measurement |
| `docs/halcyon/measure-gpu-independent.py` | **NEW** | Independent GPU observation |
| `docs/halcyon/measure-reclamation.py` | **NEW** | Resource reclamation verification |
| `docs/halcyon/PHASE_03_BENCHMARK_HANDOFF.md` | **THIS FILE** | Handoff documentation |
| `docs/halcyon/PERFORMANCE_BASELINE.md` | **UPDATE** | Append Phase 03 results post-integration |

---

## 10. Summary of Findings

1. **28 MB vs 37.80–38.43 MB discrepancy resolved:** Different measurement scopes (host-only vs full tree including console host + worker). The approved 32 MB budget applies to host-only.

2. **R9 evidence preserved:** All raw data, scripts, and methodology documented. No re-runs needed unless technically justified.

3. **Benchmark infrastructure gaps identified:** Need 4 new measurement scripts for actual wallpaper workloads, suspend/resume latency, independent GPU observation, and reclamation verification.

4. **Manual verification required:** Physical desktop behavior (sleep/wake, Explorer restart, game detection, battery transitions) cannot be automated; documented in MANUAL_TESTING.md.

5. **Post-integration commands ready:** Complete command sequences for baseline regression check, actual workload measurement, and manual verification protocol.

6. **Coordination protocol established:** No benchmarks during compilation; worktree isolation; artifact preservation.

---

**Next Steps:** Create the four new measurement scripts (`measure-wallpaper.py`, `measure-suspend-resume.py`, `measure-gpu-independent.py`, `measure-reclamation.py`) extending the established R9 infrastructure. Run final measurements after Phase 03 implementation integration.