#Requires -Version 7
# Samples only the process that the native test starts. No system-wide settings.
[CmdletBinding()]
param(
    [ValidateRange(2, 86400)][int]$Seconds = 7200,
    [ValidateRange(1, 10000)][int]$Cycles = 200,
    [string]$Example = "$PSScriptRoot/../target/release/examples/desktop_metrics.exe",
    [string]$OutputDirectory = "$PSScriptRoot/../target/perf/native-$(Get-Date -Format yyyyMMdd-HHmmss)"
)
$ErrorActionPreference = 'Stop'
if ($Seconds -lt 2 * $Cycles) { throw 'Use at least two seconds per test window.' }
$exe = (Resolve-Path -LiteralPath $Example).Path
$folder = (New-Item -ItemType Directory -Path $OutputDirectory -ErrorAction Stop).FullName
$log = Join-Path $folder 'progress.log'
$csv = Join-Path $folder 'samples.csv'

# Initialize the performance provider before starting the timed process.
# These three counters are instantaneous byte counts (NumberOfItems64).
$category = $null
try {
    $category = [Diagnostics.PerformanceCounterCategory]::new('GPU Process Memory')
    $null = $category.ReadCategory()
} catch {
    $category = $null
    Write-Verbose 'Using the language-independent GPU CIM provider.'
}

function Get-NativeProcessGpuBytes([int]$ProcessId) {
    $prefix = "pid_${ProcessId}_"
    if ($null -ne $category) {
        try {
            $snapshot = $category.ReadCategory()
            $instances = @($snapshot['Total Committed'].Keys | Where-Object { $_.StartsWith($prefix) })
            if ($instances.Count) {
                $dedicated = $shared = $committed = 0L
                foreach ($instance in $instances) {
                    foreach ($key in 'Dedicated Usage', 'Shared Usage', 'Total Committed') {
                        if ($null -eq $snapshot[$key][$instance].RawValue) { throw "Missing GPU counter $key" }
                    }
                    $dedicated += $snapshot['Dedicated Usage'][$instance].RawValue
                    $shared += $snapshot['Shared Usage'][$instance].RawValue
                    $committed += $snapshot['Total Committed'][$instance].RawValue
                }
                return @{ dedicated = $dedicated; shared = $shared; committed = $committed; source = 'perflib' }
            }
        } catch {
            Write-Verbose "GPU performance counters unavailable for this sample. $_"
        }
    }
    $gpu = @(Get-CimInstance -ClassName Win32_PerfFormattedData_GPUPerformanceCounters_GPUProcessMemory -Filter "Name LIKE 'pid_${ProcessId}_%'" -OperationTimeoutSec 4 |
        Where-Object { $_.Name.StartsWith($prefix) })
    if ($gpu.Count) {
        return @{
            dedicated = ($gpu | Measure-Object DedicatedUsage -Sum).Sum
            shared = ($gpu | Measure-Object SharedUsage -Sum).Sum
            committed = ($gpu | Measure-Object TotalCommitted -Sum).Sum
            source = 'cim'
        }
    }
}

$watch = [Diagnostics.Stopwatch]::StartNew()
$closed = 0
$knownPid = $null
$summary = $false
$gpuMissing = 0
$lastSample = $null
& $exe --soak $Seconds $Cycles | ForEach-Object {
    $line = $_
    Add-Content -LiteralPath $log -Value $line -Encoding utf8NoBOM
    if ($line -match '^SAMPLE (\d+) (\d+) (active|closed) (\d+)$') {
        $processId = [int]$Matches[1]
        $round = [int]$Matches[2]
        $phase = $Matches[3]
        $ticks = [long]$Matches[4]
        if (!$knownPid) { $knownPid = $processId }
        if ($knownPid -ne $processId -or $round -ne $closed + 1) { throw "Unexpected cycle $line" }
        $process = Get-Process -Id $processId
        try {
            if ($process.Path -ne $exe) { throw 'Unexpected process path' }
            $elapsed = $watch.Elapsed.TotalSeconds
            $cpu = $process.TotalProcessorTime.TotalSeconds
            $sample = [ordered]@{
                seconds = [math]::Round($elapsed, 3)
                cycle = $round
                phase = $phase
                readings = $ticks
                cpu_seconds = [math]::Round($cpu, 4)
                cpu_one_core_percent = if ($lastSample -and $elapsed -gt $lastSample.time) {
                    [math]::Round(100 * ($cpu - $lastSample.cpu) / ($elapsed - $lastSample.time), 3)
                }
                rss_bytes = $process.WorkingSet64
                private_bytes = $process.PrivateMemorySize64
                handles = $process.HandleCount
                threads = $process.Threads.Count
                gpu_dedicated_bytes = $null
                gpu_shared_bytes = $null
                gpu_committed_bytes = $null
                gpu_source = $null
                gpu_query_ms = $null
            }
            $lastSample = @{time = $elapsed; cpu = $cpu}
        } finally { $process.Dispose() }
        try {
            $gpu = Get-NativeProcessGpuBytes $processId
            if ($gpu) {
                $sample.gpu_dedicated_bytes = $gpu.dedicated
                $sample.gpu_shared_bytes = $gpu.shared
                $sample.gpu_committed_bytes = $gpu.committed
                $sample.gpu_source = $gpu.source
            }
        } catch {
            Write-Verbose "Transient GPU sample failure. $_"
        }
        $sample.gpu_query_ms = [math]::Round(($watch.Elapsed.TotalSeconds - $elapsed) * 1000, 3)
        if (!$sample.gpu_source) {
            $gpuMissing++
            if ($gpuMissing -eq 1) {
                Write-Warning 'GPU sample missing. Keeping it empty and retrying at the next marker.'
            }
        }
        [PSCustomObject]$sample | Export-Csv -LiteralPath $csv -Encoding utf8NoBOM -Append
        if ($phase -eq 'closed') {
            $closed++
            if ($closed % 10 -eq 0 -or $closed -eq $Cycles) {
                Write-Output "Closed $closed of $Cycles, $([math]::Round($elapsed,1)) seconds"
            }
        }
    } elseif ($line -match "^SOAK native cycles=$Cycles elapsed_s=([\d.]+) retained=0 callbacks_after_close=0 tasks=0$") {
        $summary = [double]::Parse($Matches[1], [CultureInfo]::InvariantCulture) -ge ($Seconds - 0.1)
    }
}
if ($LASTEXITCODE -ne 0 -or !$summary -or $closed -ne $Cycles) {
    throw "Incomplete native run. See $log"
}
Write-Output "Verified $closed native windows. Missing GPU samples: $gpuMissing. Samples in $csv"
