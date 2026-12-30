# PowerShell audit ledger

Commands from repository root in separate PowerShell invocations. Listed by purpose. This is an execution record, not a script. PID, paths, output redirections and exit statements are run-specific. Use fresh output roots on repeat. The first two attachment reads are excluded from the repository ledger. Initial directory and status checks used `Get-ChildItem -Force -Name` and `git status --short`. Documentation writes used apply_patch. Web references are linked in PLATFORM_REVIEW.

## Build, tests and performance

The xtask CI alias invokes cargo fmt --all -- --check, cargo clippy --workspace --all-targets -- -D warnings and cargo test --workspace. The first CI and no-fail-fast runs used sandbox defaults. CIM, synthetic renderer, exact single test and native CI used approved execution outside the sandbox.

```powershell
$env:CARGO_TARGET_DIR="$PWD\target\audit00"; cargo build --release -p frame-ui -p frame-tools *> target/audit00-build.log; $code=$LASTEXITCODE; Get-Content target/audit00-build.log -Tail 15; exit $code

$env:CARGO_TARGET_DIR="$PWD\target\audit00-ci"; cargo xtask ci *> target/audit00-ci.log; $code=$LASTEXITCODE; Get-Content target/audit00-ci.log -Tail 15; exit $code

$env:CARGO_TARGET_DIR="$PWD\target\audit00-ci"; cargo test --workspace --no-fail-fast *> target/audit00-tests.log; $code=$LASTEXITCODE; Select-String -Path target/audit00-tests.log -Pattern 'FAILED|^error|ignored,|^failures:'; exit $code

Get-CimInstance Win32_OperatingSystem | Format-List Caption,BuildNumber,TotalVisibleMemorySize; Get-CimInstance Win32_Processor | Format-List Name,NumberOfLogicalProcessors; Get-CimInstance Win32_VideoController | Format-List Name,DriverVersion,CurrentHorizontalResolution,CurrentVerticalResolution; Get-CimInstance Win32_Process -Filter "ParentProcessId=55168" | Select-Object Name,ProcessId

$timer=[Diagnostics.Stopwatch]::StartNew(); $p=Start-Process -WindowStyle Hidden -PassThru -FilePath "$PWD\target\audit00\release\frame-tools.exe" -ArgumentList 'run-color --synthetic --seconds 20 --fps 30' -RedirectStandardOutput "$PWD\target\audit00-color.log" -RedirectStandardError "$PWD\target\audit00-color.err"; $p.Id; while(!$p.HasExited -and $timer.Elapsed.TotalSeconds -lt 30){$p.Refresh(); "$($timer.ElapsedMilliseconds) $($p.CPU) $($p.WorkingSet64) $($p.PrivateMemorySize64)"; if($timer.Elapsed.TotalSeconds -gt 5 -and $timer.Elapsed.TotalSeconds -lt 7){(Get-Counter '\GPU Engine(*)\Utilization Percentage').CounterSamples | Where-Object {$_.InstanceName -like "pid_$($p.Id)_*"} | Select-Object InstanceName,CookedValue}; Start-Sleep -Milliseconds 1000}; $p.Refresh(); $p.HasExited; $p.ExitCode; $timer.ElapsedMilliseconds; Get-Content target/audit00-color.log,target/audit00-color.err -Tail 10

$env:CARGO_TARGET_DIR="$PWD\target\audit00-ci"; cargo test -p frame-desktop-host --lib host::tests::a_window_lost_with_its_desktop_is_made_again_in_the_next_one -- --exact --test-threads=1

$env:CARGO_TARGET_DIR="$PWD\target\audit00-ci"; cargo xtask ci *> target/audit00-native.log; $code=$LASTEXITCODE; Get-Content target/audit00-native.log -Tail 15; exit $code

$env:RUSTFLAGS='-C target-feature=+crt-static'; $env:CARGO_TARGET_DIR="$PWD\target\audit00-static"; cargo build --release --locked -p frame-ui -p frame-tools *> target/audit00-static-build.log; $code=$LASTEXITCODE; Get-Content target/audit00-static-build.log -Tail 15; exit $code
```

## Inspection and document checks

Includes exploratory commands that produced errors. The quoted Git tree expression supersedes the initial unquoted attempt. A glob in braces failed in PowerShell, and a combined range failed before the separate source reads. An early status check preceded documentation creation.

```powershell
git remote -v; git branch -avv; git log -5 --oneline; git rev-parse HEAD HEAD^{tree}; git status --short --branch; git ls-files '*AGENTS.md' '.github/workflows/*' 'docs/*.md'; Get-Content CONTRIBUTING.md,Cargo.toml,rust-toolchain.toml,.cargo/config.toml; Select-String -Path README.md -Pattern 'cargo|build|windows|license'; cargo -V; rustc -Vv; Get-PSDrive C; $env:SESSIONNAME; Get-Process explorer,frame* -ErrorAction SilentlyContinue

git rev-parse HEAD 'HEAD^{tree}' upstream/main origin/main; git tag --points-at HEAD; Get-Process frame* | Select-Object Id,Path,StartTime; Get-Content .github/workflows/ci.yml; rg -n 'cargo |run:|uses:' .github/workflows/release.yml; rg --files crates | Where-Object {$_ -match 'src\\[^\\]+\.rs$'}; Get-Content SECURITY.md -TotalCount 15; Get-Content THIRD_PARTY_NOTICES.txt -TotalCount 25; Get-ChildItem target -Name

Get-Content target/audit00-build.log -Tail 4; rg -n 'LOCALAPPDATA|APPDATA|FrameRust|Local\\|frame-rust|github.com' crates/ui/src/{instance,autostart,updater,window}.rs crates/scene/src/config.rs installer/*.wxs; rg -n 'fn |const ' crates/ui/src/supervisor.rs crates/desktop-host/src/pause.rs | Select-Object -First 105; rg -n '^\d+\.' THIRD_PARTY_NOTICES.txt; Get-CimInstance Win32_OperatingSystem | Select-Object Caption,BuildNumber,TotalVisibleMemorySize; Get-CimInstance Win32_Processor | Select-Object Name,NumberOfLogicalProcessors; Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion,CurrentHorizontalResolution,CurrentVerticalResolution; Get-FileHash target/release/frame-ui.exe; Get-ChildItem crates/ui -Name; Get-ChildItem installer -Name

Get-Content target/audit00-build.log -Tail 4; rg -n 'LOCALAPPDATA|APPDATA|FrameRust|Local\\|frame-rust|github.com' crates/ui/src/instance.rs crates/ui/src/autostart.rs crates/ui/src/updater.rs crates/ui/src/window.rs crates/scene/src/config.rs installer -g '*.wxs' -g '*.rs'; rg -n 'fn |const ' crates/ui/src/supervisor.rs crates/desktop-host/src/pause.rs | Select-Object -First 105; rg -n '^\d+\.' THIRD_PARTY_NOTICES.txt; Get-CimInstance Win32_OperatingSystem | Format-List Caption,BuildNumber,TotalVisibleMemorySize; Get-CimInstance Win32_Processor | Format-List Name,NumberOfLogicalProcessors; Get-CimInstance Win32_VideoController | Format-List Name,DriverVersion,CurrentHorizontalResolution,CurrentVerticalResolution; Get-FileHash target/release/frame-ui.exe; Get-ChildItem crates/ui -Name; Get-ChildItem installer -Name

$s=Get-Content crates/ui/src/supervisor.rs; $s[846..909]; $s[2011..2030]; $s[2115..2152]; rg -n 'Local\\|stderr.log|Stdio|stdin' crates/ui/src/supervisor.rs; rg -n 'pub |const |Get[A-Z]|SHQuery' crates/desktop-host/src/pause.rs | Select-Object -First 65; rg -n 'pause|lock|power|display' crates/ui/src/app_upkeep.rs | Select-Object -First 42; Get-Content installer/frame-rust.wxs -TotalCount 34; Get-ChildItem crates/ui/assets -Name; rg -n '^(name|[a-z0-9_-]+) =' crates/*/Cargo.toml -g '*.toml'

Get-FileHash target/audit00/release/frame*.exe | Format-List; Get-Process frame* | Select-Object Id,CPU,WorkingSet64; Get-Content target/audit00-tests.log -Tail 5; Select-String -Path target/audit00-ci.log -Pattern 'Finished|test result|^>'; (Get-Content crates/desktop-host/src/host.rs)[739..791]; (Get-Content crates/desktop-host/src/pause.rs)[203..263]; rg -n 'pause|WTS|DISPLAY|POWER' crates/desktop-host/src/host.rs | Select-Object -First 25; rg -n 'data_directory|LOCALAPPDATA|set_paused|WebView|shutdown|on_timer' crates/ui/src/app.rs | Select-Object -First 38; rg -n 'Local\\\\|frame-rust.*log' crates -g '*.rs' | Select-Object -First 24; cargo metadata --no-deps --format-version 1 | ConvertFrom-Json | ForEach-Object {$_.packages | ForEach-Object {"$($_.name) $($_.dependencies.name -join ',')"}}

rg -n 'synthetic|bench|usage|Usage|--seconds|--duration' crates/tools/src/main.rs | Select-Object -First 45; (Get-Content crates/ui/src/app.rs)[167..175,1500..1520]; Get-Content target/audit00-tests.log -Tail 8; rg 'Finished|test result|Running .cargo' target/audit00-ci.log; rg -n 'pause_states|all_paused|set_pause|set_paused' crates/tools/src -g '*.rs' | Select-Object -First 26; rg -n 'libmpv|sha256|SHA256' .github/workflows/release.yml; git ls-files '*tests/*.rs' | Select-Object -First 55; Get-ChildItem scripts -Name

$a=Get-Content crates/ui/src/app.rs; $a[167..175]; $a[1498..1524]; (Get-Content crates/tools/src/main.rs)[658..702]; rg 'test result|ignored$|FAILED' target/audit00-tests.log; Get-Content LICENSE -TotalCount 5; rg -n 'ci|clippy|test' xtask/src/main.rs | Select-Object -First 20; Get-Content target/audit00-ci.log -TotalCount 8

rg 'ignored,|\.\.\. ignored|Running (unit|tests)' target/audit00-tests.log | Where-Object {$_ -notmatch 'test result'}; (Get-Content crates/tools/src/main.rs)[724..744]; rg -n 'pause|drop\(' crates/tools/src/phase4b.rs | Select-Object -First 20; rg -n 'pause|suspend' crates/web/src/host.rs | Select-Object -First 12; rg -n 'include|origin|protocol|ipc_handler' crates/ui/src/app.rs | Select-Object -First 18; Get-Content crates/desktop-host/src/embed.rs -TotalCount 22; Get-Content THIRD_PARTY_NOTICES.txt | Select-Object -Skip 45 -First 40; rg -n 'Local\\\\|frame-rust-' crates/tools/src/main.rs crates/desktop-host/src/tray.rs; git status --short

rg -n 'free_vram|paused_since|VRAM|rebuild' crates/tools/src/phase4b.rs; rg -n '1280|720' crates/desktop-host/src/host.rs; rg -n 'pause_free_memory|auto_check' crates/scene/src/config.rs; rg -n 'rendered_frames|frame_interval' crates/tools/src/main.rs | Select-Object -First 12; rg -n 'is_trusted_ui_url|with_ipc' crates/ui/src/app.rs; $m=cargo metadata --locked --offline --format-version 1 --filter-platform x86_64-pc-windows-msvc | ConvertFrom-Json; $m.packages.Count; $m.packages | Group-Object license | Format-Table Count,Name; (Get-Content target/audit00-tests.log | Select-String '^test .*\.\.\. ok$').Count; Get-Process frame* | Select-Object Name,Id; git diff --stat; git diff --cached --stat

$t=Get-Content target/audit00-native.log; ($t | Select-String '^test .*\.\.\. ok$').Count; $t | Select-String 'ignored, live|a_window_lost|^test result: ok. [1-9]'; Get-Content tests/fixtures/README.md -TotalCount 12; (Get-Content crates/ui/src/supervisor.rs)[1916..1925]; rg -n 'settings|appdata|config' crates/ui/src/app.rs | Select-Object -First 15; rg -n 'pause_free_memory|free_vram|free_memory' crates/tools/src; rg -n '^(pub )?(struct|enum)|fn ' crates/audio/src/media.rs | Select-Object -First 13; rg -n 'thread|limit|interrupt' crates/script/src/lib.rs | Select-Object -First 10; Get-Content .github/workflows/release.yml -TotalCount 42; Get-Content docs/releases/v3.5.0.md -TotalCount 12

git status --short -uall; Get-ChildItem docs/halcyon -Name; Get-Date

git check-ignore -v AGENTS.md; Get-Item AGENTS.md | Select-Object Name,Length; Get-Content .gitignore | Select-String 'AGENT|codex'; Get-Content target/audit00-native.log | Select-String 'frame_.*\.exe' | Select-Object -First 12

git status --short -uall; Get-ChildItem docs/halcyon -Name

rg -n 'pub |fn ' crates/ui/src/app_upkeep.rs | Select-Object -First 14; rg -n 'auto_update|check_for_updates|check_updates|update_check' crates/scene/src/config.rs; rg -n 'frame-rust|env::|config' crates/ui/src/supervisor.rs | Select-Object -First 18; rg -n 'class|tray|TaskbarCreated' crates/desktop-host/src/tray.rs | Select-Object -First 12; rg -n 'libmpv|download|update' scripts/build-release.ps1 | Select-Object -First 10; rg 'name = "frame_' target/audit00-native.log; rg -n 'CurrentReading|Corresponding Source|prominent notices' LICENSE | Select-Object -First 9

$docs=Get-ChildItem docs/halcyon -Recurse -File; $docs.Count; foreach($doc in $docs){foreach($link in (Select-String -Path $doc.FullName -Pattern '\]\((?!https?://)([^)]+)\)' -AllMatches).Matches){if(!(Test-Path -LiteralPath (Join-Path $doc.DirectoryName $link.Groups[1].Value))){throw $link.Value}}}; $ids=(Select-String -Path docs/halcyon/REQUIREMENTS_TRACEABILITY.md,docs/halcyon/FUTURE_BACKLOG.md -Pattern '^[A-Z][0-9]{2} \|').Line | ForEach-Object {$_.Substring(0,3)}; $ids.Count; if(($ids | Sort-Object -Unique).Count -ne $ids.Count){throw 'Duplicate ID'}; if((Get-FileHash AGENTS.md).Hash -ne (Get-FileHash docs/halcyon/SESSION_INSTRUCTIONS.md).Hash){throw 'Instructions differ'}; git diff --check; git diff --cached --check; git status --short -uall; git diff --stat; git diff --cached --stat
```

## Phase 01 · Windows PowerShell

Shared environment for offline Cargo commands. The native runs used the same target root as sandbox CI. Run from the repository root. No network or registry setup required.

```powershell
git status -sb
git remote -v
git branch -avv
git rev-parse HEAD upstream/main
Get-FileHash Cargo.lock
$env:CARGO_TARGET_DIR="$PWD\target\audit00-ci"
$env:CARGO_NET_OFFLINE="true"
cargo check --locked -p frame-ui -p frame-tools
node --check crates/ui/assets/app.js
cargo fmt --all
cargo build --locked -p frame-tools -p frame-ui
cargo xtask ci *> target/p01-ci.log
cargo xtask ci *> target/p01-ci2.log
# Native Windows runs after the sandbox timeout
cargo xtask ci *> target/p01-native.log
cargo xtask ci *> target/p01-final.log
cargo xtask ci *> target/p01-verified.log
cargo xtask ci *> target/p01-recheck.log
cargo build --locked -p frame-tools -p frame-ui
Get-ChildItem target/audit00-ci/debug/*.exe | ForEach-Object { "$($_.Name) $($_.VersionInfo.ProductName) $($_.VersionInfo.OriginalFilename)" }
git diff --check
```

Paired harness and synthetic check. Run in a fresh PowerShell process after CI. Environment overrides are process scoped. The harness uses synthetic profile data only. Raw console measurements are transcribed in PERFORMANCE_BASELINE.

```powershell
$ErrorActionPreference="Stop"
$exe=(Get-ChildItem target/audit00-ci/debug -Recurse -Filter 'foundation-*.exe' | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName
$root="$PWD\target\p01-$PID"
$env:HALCYON_PROFILE="bench-$PID"
$dev="$root\halcyon-dev-$env:HALCYON_PROFILE"
New-Item -ItemType Directory -Path "$root\frame-rust",$dev | Out-Null
$env:APPDATA=$root
$env:LOCALAPPDATA=$root
$env:HALCYON_MEASURE="dev"
$worker="$PWD\target\audit00-ci\debug\halcyon-worker.exe"
$manager="$PWD\target\audit00-ci\debug\halcyon-dev.exe"
'{"version":1,"target_fps":43,"master_volume":31,"language":"en","muted":false}' | Set-Content "$dev\import.json" -Encoding ascii
& $manager --import-preferences
if ($LASTEXITCODE) {throw "import"}
& $worker show-config > "$root\show.log"
if ($LASTEXITCODE) {throw "worker"}
Select-String target_fps "$root\show.log"
$doc=Get-Content "$dev\profile.json" -Raw | ConvertFrom-Json
$doc.wallpaper | ConvertTo-Json -Depth 30 | Set-Content "$root\frame-rust\settings.json" -Encoding ascii
foreach($i in 1..3){
foreach($mode in "baseline","dev"){
$env:HALCYON_MEASURE=$mode
$log="$root\$mode-$i.txt"
$p=Start-Process -FilePath $exe -ArgumentList '--exact measure --ignored --nocapture' -WindowStyle Hidden -PassThru -RedirectStandardOutput $log
Start-Sleep -Milliseconds 900
$p.Refresh()
$cpu=$p.TotalProcessorTime.TotalMilliseconds
Start-Sleep -Milliseconds 2200
$p.Refresh()
"$mode WS=$($p.WorkingSet64) private=$($p.PrivateMemorySize64) CPUms=$($p.TotalProcessorTime.TotalMilliseconds-$cpu)"
$p.WaitForExit()
if ($p.ExitCode){throw "benchmark"}
Select-String load_us $log
}}
$root
$proc=Start-Process -WindowStyle Hidden -PassThru -FilePath $worker -ArgumentList 'run-color --synthetic --seconds 10 --fps 30' -RedirectStandardOutput "$root\color.log" -RedirectStandardError "$root\color.err"
$proc.WaitForExit()
$proc.ExitCode
Get-Content "$root\color.log","$root\color.err" -Tail 10
```

### Embedded development setting

Mocked DOM only. Run from the repository root.

```powershell
@'
const fs = require("node:fs"), assert = require("node:assert/strict");
const js = fs.readFileSync("crates/ui/assets/app.js","utf8");
const html = fs.readFileSync("crates/ui/assets/index.html","utf8");
const block = js.slice(js.indexOf("if (state.settings.developmentProfile)"), js.indexOf('document.getElementById("set-start-windows").checked'));
const fields = {};
const document = {getElementById(id) {
    assert(html.includes('id="'+id+'"'));
    return fields[id] ??= {style:{},closest(){return this;}};
}};
const draw = new Function("document","state","post",block);
draw(document,{settings:{}},assert.fail);
assert.deepEqual(fields,{});
let sent;
draw(document,{settings:{developmentProfile:"lab",resumeOnLaunch:false}},p=>sent=p);
assert.equal(fields["set-start-windows"].style.display,"none");
assert.equal(fields["set-check-updates"].style.display,"none");
assert.equal(fields["ob-start-windows"].style.display,"none");
assert.equal(fields["dev-resume"].checked,false);
fields["dev-resume"].checked=true;
fields["dev-resume"].onchange();
assert.deepEqual(sent,{cmd:"setResumeOnLaunch",enabled:true});
console.log("mocked settings binding passed");
'@ | node
```


## Independent Phase 01 review

The first probe used artificial input only, before corrections. It printed a synthetic marker and rejected the BOM import. The last PowerShell process status alone would miss the failed import.

```powershell
$ErrorActionPreference='Stop'
$base="$PWD\target\review-$PID"
$env:LOCALAPPDATA=$base
$env:APPDATA=$base
$env:HALCYON_PROFILE="probe-$PID"
$dir="$base\halcyon-dev-$env:HALCYON_PROFILE"
New-Item -ItemType Directory -Path $dir | Out-Null
$bin="$PWD\target\audit00-ci\debug"
'{"schemaVersion":0,"profileId":"PROFILE","wallpaper":{"version":1,"youtube_proxy":"fake-review-marker"}}'.Replace("PROFILE",$env:HALCYON_PROFILE) | Set-Content "$dir\profile.json" -Encoding ascii
& "$bin\halcyon-worker.exe" show-config | Select-String 'sync_windows_wallpaper|fake-review-marker'
'{"version":1,"language":"en","target_fps":47,"master_volume":9,"muted":false}' | Set-Content "$dir\import.json" -Encoding utf8
& "$bin\halcyon-dev.exe" --import-preferences
"import=$LASTEXITCODE"
$base
```

Developer commands executed from the root. The first CI command ran in the sandbox before the last reader changes. Native CI verified the final source and the locked debug build. PowerShell NativeCommandError metadata around redirected Cargo stderr is not a test verdict. Check the process exit and the final summaries.

```powershell
git status -sb
git rev-parse HEAD upstream/main
git diff --stat
git diff --check
rustup target list --installed
node --check crates/ui/assets/app.js
cargo fmt --all; $env:CARGO_TARGET_DIR="$PWD\target\audit00-ci"; $env:CARGO_NET_OFFLINE="true"; cargo xtask ci *> target/review01-ci.log; $code=$LASTEXITCODE; Get-Content target/review01-ci.log -Tail 27; if($code){exit $code}; cargo build --locked -p frame-tools -p frame-ui; Get-ChildItem target/audit00-ci/debug/*.exe | ForEach-Object { "$($_.Name) $($_.VersionInfo.ProductName) $($_.VersionInfo.OriginalFilename)" }
# Native Windows
cargo fmt --all; $env:CARGO_TARGET_DIR="$PWD\target\audit00-ci"; $env:CARGO_NET_OFFLINE="true"; cargo xtask ci *> target/review01-native.log; $code=$LASTEXITCODE; Get-Content target/review01-native.log -Tail 27; if($code){exit $code}; cargo build --locked -p frame-tools -p frame-ui; Get-ChildItem target/audit00-ci/debug/*.exe | ForEach-Object { "$($_.Name) $($_.VersionInfo.ProductName) $($_.VersionInfo.OriginalFilename)" }
```

Native Windows CLI check and four alternating harness pairs. Use a fresh shell. Each run creates new disposable roots under target. The synthetic color check runs after the pairs.

```powershell
$ErrorActionPreference="Stop"
$exe=(Get-ChildItem target/audit00-ci/debug -Recurse -Filter 'foundation-*.exe' | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName
$root="$PWD\target\p01-$PID"
$env:HALCYON_PROFILE="bench-$PID"
$dev="$root\halcyon-dev-$env:HALCYON_PROFILE"
New-Item -ItemType Directory -Path "$root\frame-rust",$dev | Out-Null
$env:APPDATA=$root
$env:LOCALAPPDATA=$root
$env:HALCYON_MEASURE="dev"
$worker="$PWD\target\audit00-ci\debug\halcyon-worker.exe"
$manager="$PWD\target\audit00-ci\debug\halcyon-dev.exe"
'{"version":1,"target_fps":43,"master_volume":31,"language":"en","muted":false}' | Set-Content "$dev\import.json" -Encoding utf8
& $manager --import-preferences
if ($LASTEXITCODE) {throw "import"}
& $worker show-config > "$root\show.log"
if ($LASTEXITCODE) {throw "worker"}
Select-String target_fps "$root\show.log"
$doc=Get-Content "$dev\profile.json" -Raw | ConvertFrom-Json
$doc.wallpaper | ConvertTo-Json -Depth 30 | Set-Content "$root\frame-rust\settings.json" -Encoding ascii
$frame="$PWD\target\audit00-ci\debug\frame-tools.exe"
$sentinel="$root\frame-rust\settings.json"
$doc.wallpaper.target_fps=89
$doc.wallpaper | ConvertTo-Json -Depth 30 | Set-Content $sentinel -Encoding ascii
$hash=(Get-FileHash $sentinel).Hash
& $frame show-config > "$root\control.log"
if ($LASTEXITCODE -or !(Select-String -Path "$root\control.log" -Pattern '"target_fps": 89')){throw "control"}
& $manager --export-preferences
if ($LASTEXITCODE -or (Get-FileHash $sentinel).Hash -ne $hash){throw "sentinel"}
$export=Get-Content "$dev\export.json" -Raw | ConvertFrom-Json
if($export.target_fps -ne 43){throw "profile"}
$doc.wallpaper.target_fps=43
$doc.wallpaper | ConvertTo-Json -Depth 30 | Set-Content $sentinel -Encoding ascii
foreach($i in 1..4){
$order=@("baseline","dev")
if($i%2 -eq 0){[array]::Reverse($order)}
foreach($mode in $order){
$env:HALCYON_MEASURE=$mode
$log="$root\$mode-$i.txt"
$p=Start-Process -FilePath $exe -ArgumentList '--exact measure --ignored --nocapture' -WindowStyle Hidden -PassThru -RedirectStandardOutput $log
Start-Sleep -Milliseconds 900
$p.Refresh()
$cpu=$p.TotalProcessorTime.TotalMilliseconds
Start-Sleep -Milliseconds 2200
$p.Refresh()
"$mode handles=$($p.HandleCount) threads=$($p.Threads.Count) WS=$($p.WorkingSet64) private=$($p.PrivateMemorySize64) CPUms=$($p.TotalProcessorTime.TotalMilliseconds-$cpu)"
$p.WaitForExit()
if ($p.ExitCode -or !(Select-String load_us $log)){throw "benchmark"}
Select-String load_us $log
}}
$root
$proc=Start-Process -WindowStyle Hidden -PassThru -FilePath $worker -ArgumentList 'run-color --synthetic --seconds 10 --fps 30' -RedirectStandardOutput "$root\color.log" -RedirectStandardError "$root\color.err"
$proc.WaitForExit()
if($proc.ExitCode){throw "color"}
$proc.ExitCode
Get-Content "$root\color.log","$root\color.err" -Tail 10
```


### Same-binary desktop and diagnostic rechecks

Run the first line in both sandbox and native contexts. The second ran inside the sandbox. The path includes the observed local Cargo build hash. The last block uses synthetic markers only. The first attempt stopped on the expected native stderr because PowerShell treated it as terminating. The version below captures the expected failure and checks its output.

```powershell
$test="$PWD\target\audit00-ci\debug\build\frame-desktop-host\a36025190a95b359\out\frame_desktop_host-a36025190a95b359.exe"; (Get-FileHash $test).Hash; & $test --exact host::tests::a_window_lost_with_its_desktop_is_made_again_in_the_next_one --test-threads=1; exit $LASTEXITCODE
```

```powershell
$test="$PWD\target\audit00-ci\debug\build\frame-desktop-host\a36025190a95b359\out\frame_desktop_host-a36025190a95b359.exe"; (Get-FileHash $test).Hash; & $test --test-threads=1 *> target/review01-serial.log; $serial=$LASTEXITCODE; & $test *> target/review01-parallel.log; $parallel=$LASTEXITCODE; Get-Content target/review01-serial.log,target/review01-parallel.log -Tail 6; "serial=$serial parallel=$parallel"
```

```powershell
$ErrorActionPreference='Stop'
$base="$PWD\target\review-$PID"
$env:LOCALAPPDATA=$base
$env:APPDATA=$base
$env:HALCYON_PROFILE="probe-$PID"
$dir="$base\halcyon-dev-$env:HALCYON_PROFILE"
New-Item -ItemType Directory -Path $dir | Out-Null
$bin="$PWD\target\audit00-ci\debug"
'{"schemaVersion":0,"profileId":"PROFILE","wallpaper":{"version":1,"youtube_proxy":"fake-review-marker"}}'.Replace("PROFILE",$env:HALCYON_PROFILE) | Set-Content "$dir\profile.json" -Encoding ascii
$before=(Get-FileHash "$dir\profile.json").Hash
$ErrorActionPreference="Continue"
$msg= & "$bin\halcyon-worker.exe" show-config 2> "$base\err.txt"
$ErrorActionPreference="Stop"
$msg=@($msg)+(Get-Content "$base\err.txt")
if(!$LASTEXITCODE -or "$msg" -match 'fake-review-marker'){throw 'invalid proxy disclosure'}
if((Get-FileHash "$dir\profile.json").Hash -ne $before){throw 'unexpected write'}
'{"schemaVersion":1,"resume":false,"profileId":"PROFILE","wallpaper":{"version":1,"youtube_proxy":"http://private-marker:8080","target_fps":59}}'.Replace("PROFILE",$env:HALCYON_PROFILE) | Set-Content "$dir\profile.json" -Encoding utf8
$printed=& "$bin\halcyon-worker.exe" show-config
if($LASTEXITCODE -or "$printed" -match 'private-marker' -or ($printed | ConvertFrom-Json).target_fps -ne 59){throw 'diagnostic output'}
"verified $base"
```

## R9 · native Windows x64 release

Run from a new non-elevated shell in the disposable environment of [Manual testing](MANUAL_TESTING.md). The Python 3.14 observer uses the existing psutil 7.2.2 outside the application. Keep the observer's normal Python import path. The scripts redirect the child environment independently. Use offline Cargo, standard workspace release settings and a fresh target subdirectory for temporary data. Close other benchmark and compiler jobs before matched trials.

```powershell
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
```

Check each exit code. In another fresh shell, use the exact test executable Cargo just reported. On this run the following paths applied. Run the commands serially, record each printed directory and repeat the summary for every completed run.

```powershell
Set-Location D:\projects\halcyon
$release="$PWD\target\audit00-ci\release"
$fixture="$release\build\frame-ui\cf0e828e38fb0633\out\frame_ui-cf0e828e38fb0633.exe"
python docs/halcyon/check-relay.py
python docs/halcyon/measure-release.py $fixture --soak
python docs/halcyon/measure-release.py $fixture
foreach ($mode in 'Suspended','Normal','Eco','Suspended','Suspended') {
    python docs/halcyon/measure-release.py "$release\halcyon-dev.exe" $mode
    if ($LASTEXITCODE) { throw 'Review profile log and raw.jsonl' }
}
python docs/halcyon/summarize-release.py target/p02-a0508fd516f04d49
python docs/halcyon/summarize-release.py target/p02-6c28332a4d9e412d
python docs/halcyon/summarize-release.py target/p02-05f2783bd2414f6e
```

The observer pins executables in each ignored run directory, never uses the old copied release cache and never launches an upstream manager. Keep raw data local. The relay check deliberately exits a mock owner with status 17. It does not kill processes by name. The console test fixture uses the production manager startup, mode selection and teardown APIs. The synthetic slot is injected after control dispatch. A test-only pump replaces the normal event loop and forgets the synthetic snapshot before restoration. The standalone runs use the actual event loop without wallpaper projects.
