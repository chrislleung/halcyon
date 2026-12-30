# Upstream performance record

## P1 · Windows synthetic worker · 2026-12-27

Source and binary hashes in [verification](VERIFICATION_REPORT.md). Windows 11 Home build 26300, i7-13700HX, 24 logical processors, 31,143,416 KiB visible memory. CIM reported RTX 4060 Laptop driver 32.0.16.1692 at 1920×1080, Intel UHD 32.0.101.6790 at 1600×900 and LuminonCore IDDCX 1.0.2018.1204. Refresh, battery and power plan uncontrolled. Existing manager PID 55168 present. Background activity uncontrolled.

One optimized README build of frame-tools, PID 14700, run-color --synthetic --seconds 20 --fps 30. Synthetic 1280×720 raised desktop child per desktop-host/src/host.rs, Intel UHD selected, pause policy disabled by the harness. PowerShell stopwatch, Process CPU seconds, working set and private bytes with a nominal one-second sleep. GPU Engine counter collection caused a sampling gap. [Exact invocation](COMMANDS.md).

Elapsed ms from wrapper start | CPU s | Working set bytes | Private bytes
---|---|---|---
1241 | 0 | 3244032 | 1064960
2325 | 0.671875 | 87011328 | 72286208
3346 | 0.6875 | 87011328 | 72286208
4368 | 0.703125 | 87011328 | 72286208
5375 | 0.703125 | 87011328 | 72265728
12462 | 0.953125 | 81862656 | 65507328
13474 | 0.96875 | 81862656 | 65507328
14496 | 1.09375 | 81862656 | 65507328
15510 | 1.140625 | 81862656 | 65507328
16531 | 1.234375 | 81862656 | 65507328
17540 | 1.359375 | 81862656 | 65507328
18556 | 1.4375 | 81870848 | 65507328
19576 | 1.5 | 81870848 | 65507328
20599 | 1.53125 | 81870848 | 65507328
21608 | 1.625 | 81879040 | 65507328

Across 2.325–21.608 s, 100 × (1.625 − 0.671875) / (19.283 × 24) ≈ **0.206% machine CPU** for this worker. Sampled working set after startup ranged 81.86–87.01 MB decimal. One PID-specific 3D engine reading was 1.368%, other returned engines zero. No time average or VRAM trace. Worker reported 20.07 s and 1,055 loop ticks. Ticks are not verified presentations. HasExited was true by 22.621 s and subsequent Frame process enumeration showed only the original manager. No numeric exit code captured. No independent verification of shell restoration or descendant cleanup.

A passive snapshot of the existing manager showed 19,628,032 working-set bytes. Its file hash differed from the audit build and workload was unknown. Exclude it from comparisons. No controlled manager startup, first present, pause/resume, full-tree exit, gaming, real wallpaper or suspended measurements. A second manager would share singleton, settings and shell with that session. The upstream README's earlier 2.x figures are historical only.

## P2 · Required controlled protocol

1. Use the isolated profile in SECURITY_MODEL. Record timestamp, commit, binary hashes, build flags, runtime DLLs, OS and driver versions, logical CPUs, RAM, display mapping, refresh, scaling, GPU selection, power mode, thermal state and background load. Fix fixture hashes, resolution and FPS. Separate AC and battery trials.
2. Record an empty desktop control, tray-only, open and closed manager, static image, fixed scene, local video, web, Live2D, music, dual display, paused, free-memory pause, resumed and Exit. Add core plus Island, Eco and full suspension when available. Use 60 s warm-up then 300 s at 1 Hz, five independent repetitions per state. Report per-run mean, median, p95, maxima and spread. Keep redacted raw data with run IDs.
3. Capture process creation and parentage with WPR/ETW including WebView2, external players and helper descendants. Sum CPU time deltas over logical capacity and wall interval, accounting for exited PIDs. Track total working set (shared pages can double count), private working set, commit, handles, threads and I/O. Record GPU engine and adapter per PID, dedicated/shared memory and present events via WPA/PresentMon. Cross-check missing counters before interpreting zeros.
4. Time cold and warm process creation to usable tray, interactive manager and first visible frame separately. Timestamp pause input, last present, GPU release, resume input and next visible frame. Run 30 cycles, check leaks, taskbar, icons, hotkeys and descendants immediately and 5 and 30 seconds after Exit. Repeat with display loss and Explorer recreation.
5. Pair randomized identical game replays with app absent and suspended. Fix settings, frame cap, power and other overlays. Compare mean FPS loss as 100 × (control − suspended) / control, 1% lows, p95/p99 frame time and stutters. Report paired spread and uncertainty. If noise spans target, collect more runs and leave result inconclusive.

## Phase 01 component sample · 2026-12-27

Windows x64 debug binaries, existing audit00-ci build root. [Exact commands](COMMANDS.md). Three sequential baseline/development pairs in target/p01-38188. Each fresh Rust test process timed identity, instance claim and existing settings load from inside the test. Control used Frame's settings and a test mutex/event. Development included root checks, file lock and schema handling. Same wallpaper preferences. Each held the objects for four seconds with the thread sleeping. External process CPU deltas span approximately 2.2 s after a 0.9 s delay. Memory is a single endpoint sample per process.

Pair | Control / dev load µs | Control / dev working bytes | Control / dev private bytes | CPU ms
---|---|---|---|---
1 | 514 / 1024 | 7598080 / 7798784 | 1175552 / 1208320 | 0 / 0
2 | 779 / 1105 | 7602176 / 7794688 | 1175552 / 1200128 | 0 / 0
3 | 844 / 1707 | 7606272 / 7806976 | 1179648 / 1228800 | 0 / 0

Differences of medians were +326 µs, +196608 working bytes and +32768 private bytes. CPU was below resolution. The earlier exploratory run under target/p01-47028 preceded the final storage and lock implementation. Neither series includes process creation, GUI, WebView, tray, worker, hotkeys, shell or real manager idle. No P2 or budget verdict.

Synthetic development worker, Intel UHD integrated GPU, one synthetic display, target 30 FPS. Clean stop at 10.09 s with 704 loop ticks. This extends P1 compatibility evidence only. Debug build and run duration differ. B09 remains open.


## Independent review · 2026-12-27

Windows x64 debug MSVC, offline Cargo target audit00-ci. Four pairs under target/p01-18392 in alternating order. Each test process loads an existing configuration, holds its instance objects and sleeps four seconds. Control is the modified tree's Frame path with test names. The timed region begins inside the harness and includes the path existence check. At approximately 3.1 s record working set, private bytes, process handles and threads. CPU deltas cover approximately 2.2 s. [Exact commands](COMMANDS.md).

Pair | Control / development µs | Working bytes | Private bytes
---|---|---|---
1 | 1066 / 1902 | 7659520 / 7856128 | 1167360 / 1200128
2 | 796 / 2367 | 7659520 / 7860224 | 1179648 / 1204224
3 | 677 / 1662 | 7659520 / 7860224 | 1175552 / 1208320
4 | 1309 / 2862 | 7655424 / 7856128 | 1175552 / 1200128

Control median 931 µs, development 2134.5 µs. Differences of medians +1203.5 µs, +198656 working bytes and +26624 private bytes. Each pair reported 109 / 110 handles, 5 / 5 threads and 0 / 0 ms process CPU change. One extra handle is consistent with the open profile lock. No leak conclusion from a single sample per process. Previous +326 µs was not reproduced. The harness and schedule changed and launch times vary. No controlled causal comparison to the earlier run.

Synthetic development color worker on Intel UHD Graphics with a single synthetic display and a target of 30 FPS exited cleanly after 10.25 s with 218 loop ticks. No present trace, GPU counters or live desktop measurement. None of these observations closes P2 or proves an idle CPU budget.

## Phase 02 · 2026-12-28 · component measurements R4

Windows debug workspace test executable, 24 logical CPUs, Intel UHD Graphics, one synthetic color display at requested 30 FPS. Disposable profile under target/p02-17888. The harness owns the profile guard, reducer, sampler and actual supervisor unload. It spawns the sibling worker directly with the gate and private job. No real desktop, browser, tray, shell mutation, stream, decoder or game. The harness waits for a successful render call on each synthetic surface. This measures neither compositor presentation nor live wallpaper readiness.

PowerShell refreshed the test PID and the printed child PID about twice per second. Each row uses the highest simultaneous sums of working and private bytes separately, and CPU seconds delta divided by elapsed seconds. 100% here is one logical CPU. Whole-machine percentages divide by 24. GPU is the peak engine across those two PIDs per two-second PDH interval, rounded to whole percent. The fixture disconnected the query on unload. No independent suspended GPU trace was captured.

Interval ms | Samples | Working bytes | Private bytes | CPU one core | CPU machine | Tree GPU %
---|---|---|---|---|---|---
3825–9169 active | 11 | 130973696 | 91512832 | 10.23% | 0.426% | 1, 2, 2
10218–16903 suspended | 14 | 17244160 | 5918720 | 0 measured | 0 measured | unavailable
19001–24281 resumed | 11 | 131588096 | 89407488 | 3.85% | 0.160% | 2, 1, 1
25351–32076 suspended | 14 | 17432576 | 6287360 | 0 measured | 0 measured | unavailable

First dispatch 2166.995 ms, first successful render 3517.655 ms. Warm Resume to dispatch 11.324 ms and to first render 988.263 ms. Unload 73.740 and 103.295 ms. Both workers reported clean shutdown, 132 and 131 loop ticks. No working-set trim in the measurement. The peak suspended working set exceeded the decimal 15 MB proposal by 2432576 bytes. The 0.1% CPU proposal is unresolved. Cumulative CPU time was unchanged at 0.34375 and 0.359375 seconds respectively during short holds. One 15.625 ms increment would exceed 0.1% of one core over either interval. Repeat P2 over minutes on a disposable desktop with independent ETW GPU and decoder accounting.

Earlier target/p02-33300 recorded a 1954.966 ms synchronous dispatch. External Get-Counter returned invalid samples and delayed collection. target/p02-49484 repeated without that query, 515.480 and 10.399 ms dispatch. After isolating PDH, target/p02-12740 measured 10.884 and 4.964 ms dispatch and 94.068 and 72.828 ms unload. R4 subsequently observed slow initial dispatch again. No causal startup improvement established. Active GPU instrumentation also has a cost. These are debug observations outside controlled P2.

For repetition build the matching workspace and run the ignored supervisor::tests::control_measurement test alone with --exact --ignored --nocapture. Set CARGO_TARGET_DIR to the absolute build target, HALCYON_PROFILE to a unique disposable ID, and APPDATA and LOCALAPPDATA to the same new absolute target/p02-<unique> directory only for the test process. Sample from a separate process. Local samples.txt columns are elapsed milliseconds, harness PID, CPU seconds, working and private bytes, followed by the same four process fields for the active child if present. See out.txt and err.txt in the same ignored directory.

### R5 repeat on the final build

[Measurement wrapper](measure-02.ps1) passed under native Windows permissions after script execution was disabled inside the sandbox. Execution policy unchanged. Invoke from the repository with -TargetDirectory target/audit00-ci and -TestExecutable pointing at the frame-ui library test executable printed by workspace CI. The wrapper gives the fixture fresh child-only environment variables. It does not build or launch a manager. The worker process can exit between samples. Cross-check worker identity and teardown against out.txt.

Run target/p02-2b6face8cfac4c41 lasted 29.57 s. First render 650.450 ms. Resume to first render 567.808 ms. Unload 144.866 and 72.793 ms. All six active tree GPU samples rounded to 1%. Both workers stopped cleanly. Same CPU and byte definitions as R4.

Interval ms | Samples | Working bytes | Private bytes | CPU one core
---|---|---|---|---
1161-6443 active | 11 | 102170624 | 80711680 | 2.662%
8013-14206 suspended | 13 | 17399808 | 5922816 | 0 measured
16312-21027 resumed | 10 | 102608896 | 81092608 | 0.663%
23111-29267 suspended | 13 | 17539072 | 6873088 | 0 measured

The peak suspended working set was 17.54 decimal MB, again above target. The two short zero-delta CPU windows and unmeasured suspended GPU activity leave H02 open.

## R6 independent Phase 02 review (2026-12-28)

Windows debug x86_64 MSVC, 24 logical processors, Intel UHD integrated GPU, isolated profile target/p02-20202defb19d4be0. See [commands and scope](REVIEW_02.md). 82.32 s including three 20 s manual holds. Real tray window, policy, sampler, job and synthetic single-monitor color renderer. No live manager WebView, real wallpaper, decoder, shell replacement or sustained power exercise. Measured before the subsequent tray queue fix. Different fixture and timing from R4/R5. No causal regression attribution.

Process samples roughly every 500 ms. Group samples.txt by presence of the advertised child after startup, drop first and last two rows of each group to exclude transitions. Join counts.txt by row. Peaks sum test host and observed child at each sample. CPU is the difference in cumulative CPU seconds divided by elapsed seconds times 100. Divide by 24 for machine percentage. No recursive transient process census.

Interval ms | Observed mode | Samples | Peak working bytes | Peak private bytes | CPU one core % | Peak handles | Peak threads
---|---|---|---|---|---|---|---
3760-7456 | Normal | 8 | 105283584 | 79933440 | 2.9593 | 687 | 23
10084-27530 | Suspended | 35 | 20791296 | 6324224 | 0 measured | 254 | 7
30140-34350 | Eco | 9 | 106123264 | 81670144 | 2.9691 | 686 | 21
36976-54455 | Suspended | 35 | 20938752 | 6680576 | 0 measured | 255 | 6
57037-61237 | Eco | 9 | 106299392 | 80510976 | 0.3720 | 684 | 21
63860-81308 | Suspended | 35 | 21217280 | 7274496 | 0 measured | 255 | 6

Normal, Eco and Normal were requested. The last effective mode was Eco. The log lacks the determining trigger. Worker caps were 30, 15 and 15 FPS with 130, 78 and 78 frame ticks in 6.07, 6.12 and 6.08 seconds. All nine active PDH samples rounded to 1% on the busiest matching engine. Suspended GPU activity and resident allocations were unmeasured. Dispatch took 2260.658, 8.077 and 14.104 ms. First successful render took 2853.574 ms cold and 537.395 and 561.122 ms after resume, measured from command start. No compositor presentation timestamp. Clean unload took 62.382, 123.546 and 82.432 ms.

Suspended peak 21.21728 decimal MB fails the proposed 15 MB threshold. Private bytes increased by 950272 across suspended peaks. Three cycles cannot distinguish retention from a leak. Zero recorded CPU deltas over 52.373 s combined fall below 0.1% at observed precision. Short windows and a test host preclude a product pass. No consistent active CPU or GPU savings demonstrated. Repeat release P2 with external GPU recording, recorded trigger reasons, full process ancestry and longer holds.

## R7 helper timing (2026-12-29)

Windows debug isolated child on the same workspace. One successful capture of local cmd.exe echo took 68 ms. A 150 ms timeout with cmd.exe running a loopback ping returned after 187 ms including tree cleanup. The capture loop checks at 40 ms intervals. Source target/02helper2.log. These are single component timings. No fresh process-tree performance run or revision of R6 budgets.

## R8 independent Windows runs (2026-12-29)

Both runs used the workspace debug library test, isolated profile, real tray and sampler, gated synthetic color worker on one synthetic monitor, Intel UHD integrated graphics and 24 logical processors. Same R6 definitions. Peak working and private bytes sum host and advertised child per row. CPU is the change in combined CPU seconds divided by elapsed time times 100 for one core. Split samples.txt by child presence and drop the startup group and two rows at each end of each interval. Align counts.txt by row. The process series does not inventory unknown descendants. The harness calls policy and supervisor directly. It omits WebView, production dispatch, codecs, desktop placement and idle scheduling after a real power event. First render is worker readiness rather than compositor presentation.

### R8a external observer

target/p02-01337e16e98a4016 ran 81.52 s. Effective Normal, Eco and Normal at 30, 15 and 30 FPS. First render took 1970.486, 591.340 and 538.240 ms. Unload took 104.192, 134.181 and 92.517 ms. Eight active GPU samples rounded to 1% and one to 2%. All nine external GPU samples returned zero matching host instances. No valid suspended GPU value and no GPU allocation measurement. The external Get-Counter observer blocked the process sampler for 14.512, 16.821 and 12.351 s respectively. Use R8b for continuous process sampling.

Window ms | Effective | Rows | Peak working bytes | Peak private bytes | CPU one core % | Handles | Threads
---|---|---|---|---|---|---|---
2762-6967 | Normal | 9 | 105168896 | 80076800 | 1.4863 | 687 | 23
9598-27210 | Suspended | 8 | 21008384 | 6328320 | 0 measured | 254 | 7
29829-33498 | Eco | 8 | 106950656 | 83632128 | 2.5552 | 686 | 23
36117-38167 | Suspended | 5 | 21127168 | 6598656 | 0 measured | 255 | 7
57104-60261 | Normal | 7 | 106434560 | 82407424 | 1.4848 | 684 | 23
62906-80389 | Suspended | 12 | 21192704 | 6737920 | 0 measured | 255 | 6

The largest untrimmed host-only observation was 22589440 bytes immediately before the next child appeared in the sampling log. Transition rows can include launch work. The 21.19 MB steady window peak already misses the target.

### R8b continuous process series

target/p02-c9a707abc46547aa ran 79.88 s, maximum gap 633 ms. No external GPU observer. Worker targeting 30, 15 and 30 FPS logged 131, 78 and 130 frame ticks over 6.11, 6.08 and 6.09 s. Initial successful render took 552.660 ms. Resume took 481.030 and 463.213 ms. Unloads took 112.655, 84.140 and 93.294 ms. Eight active tree GPU engine maxima rounded to 1% and one to 2%. The fixture sampled the system during rendering but evaluated policy at cycle boundaries. It did not drive automatic transitions from those intermediate samples.

Window ms | Effective | Rows | Peak working bytes | Peak private bytes | CPU one core % | Handles | Threads
---|---|---|---|---|---|---|---
2283-5425 | Normal | 7 | 106307584 | 82468864 | 1.4919 | 687 | 24
8080-26033 | Suspended | 36 | 21082112 | 6438912 | 0 measured | 256 | 7
28630-31780 | Eco | 7 | 107106304 | 83165184 | 2.4802 | 686 | 23
34414-52354 | Suspended | 36 | 21196800 | 6705152 | 0 measured | 257 | 7
54955-58613 | Normal | 8 | 105734144 | 81063936 | 1.7086 | 688 | 22
61259-78693 | Suspended | 35 | 21553152 | 7938048 | 0 measured | 257 | 6

Peak steady suspended working set 21.55 decimal MB fails 15 MB. Untrimmed parent-only peak after first launch 22.23 MB includes possible transitions. Private peaks rose by 1499136 bytes across the three holds. No positive CPU delta over 53.327 s of trimmed holds, below 0.1% at measured precision. Duration, process CPU resolution and fixture scope leave the product target open. Eco produced fewer ticks but used more measured CPU and peak memory than either Normal interval in both runs. Recheck with matched longer release workloads and resident allocation tracing. No causal attribution to a particular code change or confirmed leak.

## R9 · native Windows x64 release · 2026-12-29

[Reproduction](COMMANDS.md). Intel UHD integrated GPU, 24 logical processors. Offline release builds on D: with no working-set trim on the tested paths. Observer runs outside the tree and records PID-level bytes, CPU seconds, threads, handles, monotonic event times, errors and independent PDH results. Aggregate working set sums process resident bytes, so shared mappings can count more than once. Private bytes and pagefile commit are overlapping metrics and matched here. Never add them. GPU engine is the maximum of summed valid owned readings grouped by adapter/engine. Memory is the sum of matching dedicated and shared counters reported separately. A missing instance is unavailable. Samples are nominally 100 ms plus collection time and GPU 500 ms plus collection time. Sampling can miss very short descendants. Keep JSONL, hashes and reduced CSV under the run IDs below.

### Short hold soak

`target/p02-a0508fd516f04d49` completed 100/100 synthetic cycles with the first instrumented release worker, before the pacing revision. The fixture used the production manager core, a single synthetic surface, the real job and supervisor and repeated Normal/Eco/Eco/Normal selection. A compiler was active. Treat latencies as stress observations. Each cycle waited for first render, ran another 100 ms and held 400 ms after verified teardown. The reducer excludes the first 40 ms of each hold. It found two or three observations per hold. 27 transition sampling gaps were recorded. Every hold had the fixture and console host only. Exit left no observed descendant.

* Median launch through first ready signal 714.4 ms, range 539.8-3668.0 ms. Median unload 135.5 ms, range 83.8-489.5 ms. These are dispatch-to-ready and suspend-to-drained, not display scanout. First cold-in-process transition 2118.5 ms. Repeated settings writes, pressure query startup and job creation are included.
* Suspended tree working set 37.80-38.43 MB, private/commit 7.93-8.87 MB, 345-350 handles, 4-10 threads. Host-only working peak 30.46 MB. Host private first three peaks 6.967, 6.689 and 6.676 MB. Last three 7.422, 7.434 and 7.213 MB. Successive 20-cycle median private peaks for the host were 7.336, 7.432, 7.424, 7.457 and 7.395 MB. Host handles started at 248 and ended at 245. Threads fell from seven to two. These data fit bounded warm-up and retention. They cannot distinguish every cached allocation from heap slack or exclude a slow leak. No valid held GPU rows.
* R8 debug sampled a reduced component and omitted console hosts. Its 21.55 MB peak and 6.44 to 7.94 MB private rise cannot be read as a like-for-like release regression. In R9, mapped file ranges intersected with resident pages via QueryWorkingSet account for about 24.25 MB in the release library test host, including 9.15 MB in its executable, plus roughly 8 MB in its separate console host. The fixture reaches these values without opening WebView. The policy, empty channels, configuration, activation event, tray, COM and shell registrations survive. Cancellation drops the picker, preview generation, library contents, watcher, static synchronizer, jobs and readers. The manager retains a restart snapshot in normal use. The synthetic driver discards its snapshot since there is no project on disk. The GPU sampling thread must drain on manual hold. Essential shell and recovery handles were retained.

### Matched active and manual hold trials

`target/p02-6c28332a4d9e412d` used the revised worker and same release library test, with builds finished. N E E N N E E N N E order gives five trials per mode and alternating pair order. One synthetic Intel UHD surface, application-selected 30/15 caps verified in worker logs, same external observer, identical 2 s warm-up after ready, sample [2,10) s, stop at 11 s, manual hold 5.5 s with [1,5) s measured. Disabled wallpaper shortcuts and foreground/battery overrides, pressure dwell 3600 s, active sampling follows the actual Normal/Eco policy. The fixture pumps messages at most 200 ms apart during rendering. No WebView, network, real desktop project, video, audio or game load. Three transient process read gaps, no observed survivor. Raw maximum tree working set including transitions 124.38 MB.

State | Processes | Peak WS MB | Peak private/commit MB | Mean CPU one core / system % | Peak handles / threads | Mean busiest engine % | Draws/s
---|---|---|---|---|---|---|---
Normal | 4 | 124.23 | 84.55 | 1.986 / 0.0828 | 862 / 28 | 3.740 | 29.682
Eco | 4 | 122.42 | 84.34 | 1.401 / 0.0584 | 853 / 28 | 1.852 | 14.916
Manual hold | 2 | 37.92 | 8.34 | 0 measured / 0 measured | 349 / 10 | unavailable | worker gone

Arithmetic means of trial rates. Per-trial one-core CPU was 2.775, 0.810, 1.785, 2.175, 2.386 in Normal and 1.205, 1.178, 1.402, 1.002, 2.219 in Eco. Eco averaged 29.5% less CPU and 50.5% less GPU utilization. CPU fell in four of five adjacent pairs and GPU in all five. Mean occupied graphics bytes remained approximately 4.46 MB dedicated and 26.93 MB shared in both modes. No matching valid GPU counter in manual hold. CPU accumulated no measurable delta across 38.79 sampled hold seconds. Windows console hosts are included. The manager test executable had 23.81-23.84 MB shareable resident pages on the final hold samples.

First observed ready signal 1.924 s from the observer launch clock, including process startup, 70 ms in-fixture startup and 970 ms for initial dispatch through ready. Subsequent explicit restore with synthetic slot injection took 416-645 ms (median 456 ms). Unload median 93.8 ms, range 72.7-135.9 ms. Separate worker-reported monotonic draw deltas count successful submission and presentation API return within the stable window, excluding skipped draws. No scanout or per-display ETW timing. No repeated cold-cache claim.

R8 used roughly three seconds of active CPU deltas and an extra in-process GPU query. Here a concurrent external observer collected 15-16 usable engine samples per active interval. The old wait truncated fractional milliseconds and resumed drawing on any early message. The revised Windows development color loop processes input while retaining the deadline on the existing frame timer. Sampling cadence is two seconds versus five, with a single gated start and stop pipe per worker and no per-frame manager IPC. Reduced actual submission rate and lower measured GPU activity are consistent across pairs. The experiment cannot isolate the cause of the R8 CPU inversion, prove a causal improvement from pacing alone or generalize to other renderer paths.

### Standalone manager samples before Exit join

Actual release halcyon-dev with the normal message loop, fresh profiles, no projects, minimized, no automatic wallpaper resume and no chord. Observer clock includes process launch. Each 16-second smoke run measured [4,14) seconds after launch. For automatic suspension use zero dwell and an available-RAM threshold of 1048576 MiB, without applying a system load. Restore tests use disposable profiles. Smoke logs confirmed all intended modes, no transition failure or pending cancellation. The automatic mode still needs policy sampling to recover. The smoke deadline adds a one-second maximum wait. All five runs had one process, no observed children, seven peak threads, no matching graphics counters and code 0. The appearance of the smoke log is an upper bound on initial mode confirmation, not browser or renderer readiness.

Run ID under target | Mode | Observed startup s | Peak working / private MB | Handles | CPU one core / system %
---|---|---|---|---|---
p02-bc5d151fe02448b6 | Suspended | 0.946 | 27.88 / 8.14 | 245 | 0 / 0
p02-52332dd3c65849e7 | Normal | 0.923 | 27.86 / 7.98 | 247 | 0.316 / 0.0132
p02-9571fec61dc04c41 | Eco | 1.450 | 27.91 / 7.78 | 247 | 0 / 0
p02-029b5e09d2c64c3d | Suspended | 1.458 | 27.94 / 7.41 | 245 | 0 / 0
p02-df6e243c948b494b | Suspended | 0.923 | 27.96 / 7.52 | 247 | 0 / 0

Zero means below process CPU time resolution. The standalone pressure hold used roughly 21.26 MB shareable working pages. Resident image ranges accounted for 21.66 MB, including 6.84 MB in the GUI executable, 2.54 in ntdll, 1.02 in kernelbase, 0.88 in windows.storage, 0.86 in shell32 and 0.70 in combase. Image and shareable counts overlap. This explains much of the miss even before browser or renderer use. The 15 MB gate fails. See [unapproved alternative](PERFORMANCE_BUDGET.md). The GPU thread was still retiring at the first shutdown check, motivating the bounded Exit join.

### Second 100-cycle stress run

`target/p02-05f2783bd2414f6e` used the same released fixture and paced worker hashes as the matched runs. A concurrent build and the next independent smoke launch near the end make this a stress result only. All 100 cycles passed again. Median first ready 594 ms, range 463-1465 ms. Median unload 104 ms, range 63-515 ms. 24 transition sampling gaps. The 100 holds had two or three process observations each. No observed survivor. Held tree peak 38.49 MB working and 9.16 MB private/commit, 348-349 handles and 8-10 threads. No matching held GPU rows. Host-only peak 30.52 MB working and 7.93 MB private. Successive twenty-cycle medians of the host private peaks were 7.389, 7.565, 7.551, 7.588 and 7.569 MB. Host handles 248 initially and 249 finally. The single extra handle appears early and does not grow with cycle count. No continuing per-cycle growth demonstrated. The driver injects the first slot and explicitly restores after 99 intermediate holds, then exits suspended.

### Final release manager after bounded Exit join

Same [4,14) s protocol as above. Initial transition log shows the requested mode and no failure or drain in every run. Each exited 0 with no observed descendants. Logs record sampler completion 1.941-3.969 ms after the event loop ended, including concurrent teardown work. No timeout. One process and seven peak threads in all five. No valid GPU counters for these PIDs. The first suspended run overlapped the tail of the independent paced soak. Use the last two as the uncontended repeats.

Run ID under target | Mode | Transition observed s | Peak WS / private commit MB | Handles | CPU one core / system % | Exit to sampler confirmation ms
---|---|---|---|---|---|---
p02-93f0ec4baea9406c | Suspended | 1.301 | 27.83 / 7.57 | 245 | 0.1575 / 0.00656 | 3.381
p02-6da66cff3c614f74 | Normal | 1.343 | 27.95 / 7.44 | 247 | 0.1577 / 0.00657 | 1.941
p02-446e5a4ca9b5496a | Eco | 1.420 | 27.88 / 7.54 | 247 | 0 / 0 | 2.096
p02-482556fcc2ee46bf | Suspended | 0.984 | 27.81 / 7.49 | 245 | 0 / 0 | 3.060
p02-673e533b0b214c3c | Suspended | 0.899 | 28.00 / 7.58 | 247 | 0 / 0 | 3.969

Mean automatic hold CPU 0.0525% of one core or 0.00219% system. One 15.625 ms increment in the first trial exceeded 0.1% in that interval. Two runs were below resolution. These short observations do not certify sustained CPU compliance. Suspended peak 27,996,160 bytes working and 7,577,600 bytes private. Resident shareable bytes 21.26 MB. The extra wait is confined to Exit. No evidence of a suspended memory improvement from that change.
