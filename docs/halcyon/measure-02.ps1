# Invoke after the Windows debug workspace build. Supply the frame-ui *library*
# test executable from cargo test --workspace, not the application binary.
param(
    [Parameter(Mandatory)][string]$TestExecutable,
    [Parameter(Mandatory)][string]$TargetDirectory,
    [switch]$ObserveGpu
)
$ErrorActionPreference = "Stop"
$repo = (Resolve-Path -LiteralPath "$PSScriptRoot\..\..").Path
$target = (Resolve-Path -LiteralPath $TargetDirectory).Path
$test = (Resolve-Path -LiteralPath $TestExecutable).Path
if (!$target.StartsWith("$repo\target\", [StringComparison]::OrdinalIgnoreCase) -or
    !$test.StartsWith("$target\debug\", [StringComparison]::OrdinalIgnoreCase) -or
    [IO.Path]::GetFileName($test) -notmatch '^frame_ui-[a-f0-9]+\.exe$' -or
    !(Test-Path -LiteralPath "$target\debug\halcyon-worker.exe" -PathType Leaf)) {
    throw "Expected the matching workspace debug library test and worker under target"
}
$id = "p02-" + [guid]::NewGuid().ToString("N").Substring(0,16)
$root = (New-Item -ItemType Directory -Path "$repo\target\$id").FullName
$start = [Diagnostics.ProcessStartInfo]::new()
$start.FileName = $test
$start.Arguments = "--ignored --exact supervisor::tests::control_measurement --nocapture"
$start.UseShellExecute = $false
$start.CreateNoWindow = $true
$start.RedirectStandardOutput = $true
$start.RedirectStandardError = $true
$start.EnvironmentVariables["APPDATA"] = $root
$start.EnvironmentVariables["LOCALAPPDATA"] = $root
$start.EnvironmentVariables["HALCYON_PROFILE"] = $id
$start.EnvironmentVariables["CARGO_TARGET_DIR"] = $target
$process = [Diagnostics.Process]::Start($start)
$clock = [Diagnostics.Stopwatch]::StartNew()
$errors = $process.StandardError.ReadToEndAsync()
$line = $process.StandardOutput.ReadLineAsync()
$child = $null
$observeAt = $null
try {
    while (!$process.HasExited) {
        while ($line.IsCompleted -and $null -ne $line.Result) {
            $line.Result | Add-Content -LiteralPath "$root\out.txt"
            if ($ObserveGpu -and $line.Result -match '^suspended cycle=(\d+)') {
                $observeAt = $clock.ElapsedMilliseconds + 3000
            }
            if ($line.Result -match 'child=(\d+)') {
                $observeAt = $null
                if ($child) { $child.Dispose() }
                $child = Get-Process -Id $Matches[1] -ErrorAction SilentlyContinue
            }
            $line = $process.StandardOutput.ReadLineAsync()
        }
        if ($null -ne $observeAt -and $clock.ElapsedMilliseconds -ge $observeAt) {
            $observeAt = $null
            # External PDH query. Only store counts and aggregate metrics for this host.
            # Sampling here introduces a gap in the separate process time series.
            try {
                Get-Counter '\GPU Engine(*)\Utilization Percentage' -SampleInterval 1 -MaxSamples 3 | ForEach-Object {
                    $instances = @($_.CounterSamples | Where-Object { $_.InstanceName -like "pid_$($process.Id)_*" })
                    $valid = @($instances | Where-Object { $_.Status -in 0,1 })
                    $peak = if ($valid.Count) { ($valid | Measure-Object CookedValue -Maximum).Maximum } else { "NA" }
                    "$($clock.ElapsedMilliseconds) instances=$($instances.Count) valid=$($valid.Count) peak=$peak" | Add-Content -LiteralPath "$root\gpu.txt"
                }
            } catch {
                "$($clock.ElapsedMilliseconds) unavailable=$($_.Exception.GetType().Name)" | Add-Content -LiteralPath "$root\gpu.txt"
            }
        }
        $process.Refresh()
        $counts = "$($clock.ElapsedMilliseconds) $($process.Id) $($process.HandleCount) $($process.Threads.Count)"
        $row = "$($clock.ElapsedMilliseconds) $($process.Id) $($process.CPU) $($process.WorkingSet64) $($process.PrivateMemorySize64)"
        if ($child -and !$child.HasExited) {
            $child.Refresh()
            $counts += " $($child.Id) $($child.HandleCount) $($child.Threads.Count)"
            $row += " $($child.Id) $($child.CPU) $($child.WorkingSet64) $($child.PrivateMemorySize64)"
        }
        $counts | Add-Content -LiteralPath "$root\counts.txt"
        $row | Add-Content -LiteralPath "$root\samples.txt"
        Start-Sleep -Milliseconds 500
    }
    $line.Result | Add-Content -LiteralPath "$root\out.txt"
    $process.StandardOutput.ReadToEnd() | Add-Content -LiteralPath "$root\out.txt"
    $errors.Result | Set-Content -LiteralPath "$root\err.txt"
    Write-Output $root
    if ($process.ExitCode -ne 0 -or !(Select-String -Path "$root\out.txt" -Pattern '1 passed')) {
        throw "Measurement did not pass. Inspect $root"
    }
} finally {
    if ($child) { $child.Dispose() }
    $process.Dispose()
}
