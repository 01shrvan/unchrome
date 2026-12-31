param(
  [Parameter(Mandatory)] [string]$Gpuix,
  [Parameter(Mandatory)] [string]$Gitify,
  [Parameter(Mandatory)] [string]$GitifyData,
  [Parameter(Mandatory)] [string]$GitifyConfig,
  [Parameter(Mandatory)] [string]$Results,
  [int]$Runs = 7,
  [int]$SettleSeconds = 30
)

$ErrorActionPreference = 'Stop'
Add-Type -Path "$PSScriptRoot\windows.cs"
[void][Windows]::SetProcessDPIAware()
$env:GITIFY_CONFIG_PATH = $GitifyConfig

function Start-App($name) {
  if ($name -eq 'gpuix') {
    return Start-Process $Gpuix -PassThru
  }
  $flag = "--user-data-dir=$GitifyData"
  $app = Start-Process $Gitify -ArgumentList $flag -PassThru
  Start-Sleep -Milliseconds 500
  [void](Start-Process $Gitify -ArgumentList $flag -PassThru)
  return $app
}

function Wait-Window($app) {
  $deadline = (Get-Date).AddSeconds(30)
  while ((Get-Date) -lt $deadline) {
    $window = [Windows]::FindVisible($app.Id)
    if ($window -ne [IntPtr]::Zero) {
      return @{ Handle = $window; Milliseconds = [math]::Round(((Get-Date) - $app.StartTime).TotalMilliseconds) }
    }
    Start-Sleep -Milliseconds 5
  }
  throw "no visible window from process $($app.Id)"
}

function Get-ProcessTree($app) {
  $all = @(Get-CimInstance Win32_Process)
  $root = $all | Where-Object { $_.ProcessId -eq $app.Id -and [math]::Abs(($_.CreationDate - $app.StartTime).TotalSeconds) -lt 1 }
  if (-not $root) { return @() }
  $tree = @($root)
  $parents = @($root)
  while ($parents.Count -gt 0) {
    $children = @(foreach ($parent in $parents) {
      $all | Where-Object { $_.ParentProcessId -eq $parent.ProcessId -and $_.CreationDate -ge $parent.CreationDate -and $_.ProcessId -ne $parent.ProcessId }
    })
    $tree += $children
    $parents = $children
  }
  return $tree
}

function Stop-App($app) {
  foreach ($process in @(Get-ProcessTree $app)) {
    Stop-Process -Id $process.ProcessId -Force -ErrorAction SilentlyContinue
  }
}

function Measure-App($name, $run) {
  $app = Start-App $name
  try {
    $window = Wait-Window $app
    Start-Sleep -Seconds $SettleSeconds
    $tree = @(Get-ProcessTree $app)
    $memory = @($tree | ForEach-Object { [Windows]::ReadMemory((Get-Process -Id $_.ProcessId).Handle) })
    $privateWorkingSet = ($memory | ForEach-Object { [double]$_.PrivateWorkingSet } | Measure-Object -Sum).Sum
    $commit = ($memory | ForEach-Object { [double]$_.PrivateCommit } | Measure-Object -Sum).Sum
    return [pscustomobject]@{
      app = $name
      run = $run
      startup_ms = $window.Milliseconds
      private_working_set_mb = [math]::Round($privateWorkingSet / 1MB, 1)
      commit_mb = [math]::Round($commit / 1MB, 1)
      processes = $tree.Count
      visible = [Windows]::FindVisible($app.Id) -ne [IntPtr]::Zero
      uncovered = [Windows]::IsUncovered($window.Handle)
      client_size = [Windows]::ClientSize($window.Handle)
      free_ram_mb = [math]::Round((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1KB)
    }
  }
  finally {
    Stop-App $app
    Start-Sleep -Seconds 2
  }
}

for ($run = 1; $run -le $Runs; $run++) {
  foreach ($name in 'gpuix', 'gitify') {
    $result = Measure-App $name $run
    $result | Export-Csv $Results -Append -NoTypeInformation -Encoding utf8
    "$name run $run | $($result.private_working_set_mb) MB | commit $($result.commit_mb) MB | $($result.startup_ms) ms | $($result.processes) processes | visible $($result.visible) | uncovered $($result.uncovered)"
  }
}
